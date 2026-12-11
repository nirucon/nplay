//! The heard position from the local NIRUSPOT receiver.
//!
//! NIRUSPOT 0.3.0 and later serve their playback position on a Unix socket
//! (`--status-socket`, mode 0600 in NPLAY's private runtime directory): one
//! JSON line at connect and one per change, the position that is heard at a
//! CLOCK_MONOTONIC moment, already corrected for the output latency. While
//! the local receiver is the active Spotify device, NPLAY shows this
//! position instead of interpolating the Web API's, which lags, jumps with
//! every poll and knows nothing of the local output buffer.
//!
//! The reader thread blocks on the socket (no wake-ups between changes) and
//! ends when the receiver closes it; NPLAY starts a new one with the next
//! receiver.

use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// One status line.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalStatus {
    /// `playing`, `paused`, `loading` or `stopped`.
    pub state: String,
    /// `spotify:track:ID` (empty when stopped).
    pub track: String,
    /// Seconds into the track, heard at `at`.
    pub position: f64,
    /// Monotonic seconds (`paths::monotonic`); may lie slightly ahead (the
    /// position starts to run when it is heard).
    pub at: f64,
    /// Seconds, 0 when not known.
    pub duration: f64,
    pub latency_ms: f64,
}

impl LocalStatus {
    pub fn parse(line: &str) -> Option<LocalStatus> {
        let v: Value = serde_json::from_str(line.trim()).ok()?;
        if v.get("niruspot").and_then(Value::as_u64) != Some(1) {
            return None;
        }
        let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Some(LocalStatus {
            state: s("state"),
            track: s("track"),
            position: n("position_ms") / 1000.0,
            at: n("at_ns") / 1e9,
            duration: n("duration_ms") / 1000.0,
            latency_ms: n("latency_ms"),
        })
    }

    pub fn playing(&self) -> bool {
        self.state == "playing"
    }

    /// The bare track id (what NPLAY's Spotify tracks carry).
    pub fn track_id(&self) -> &str {
        self.track
            .strip_prefix("spotify:track:")
            .unwrap_or(&self.track)
    }

    /// The heard position at monotonic time `now` (seconds).
    pub fn position_at(&self, now: f64) -> f64 {
        let mut p = self.position;
        if self.playing() && now > self.at {
            p += now - self.at;
        }
        if self.duration > 0.0 {
            p = p.min(self.duration);
        }
        p.max(0.0)
    }
}

pub type Listener = Arc<dyn Fn(Option<&LocalStatus>) + Send + Sync>;

/// The latest status and the reader behind it.
#[derive(Default)]
pub struct StatusFeed {
    status: Mutex<Option<LocalStatus>>,
    listener: Mutex<Option<Listener>>,
    /// Bumped for every new reader; an older one stops quietly.
    generation: AtomicU64,
}

impl StatusFeed {
    pub fn latest(&self) -> Option<LocalStatus> {
        self.status.lock().ok()?.clone()
    }

    pub fn set_listener(&self, f: Option<Listener>) {
        if let Ok(mut g) = self.listener.lock() {
            *g = f;
        }
    }

    fn set(&self, s: Option<LocalStatus>) {
        let changed = match self.status.lock() {
            Ok(mut g) if *g != s => {
                *g = s.clone();
                true
            }
            _ => false,
        };
        if changed {
            let l = self.listener.lock().ok().and_then(|g| g.clone());
            if let Some(l) = l {
                l(s.as_ref());
            }
        }
    }

    /// Read `path` in a thread until the receiver closes it. The socket may
    /// not exist yet (the receiver is starting): it is tried for 5 s.
    pub fn follow(self: &Arc<Self>, path: PathBuf) {
        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let feed = self.clone();
        let _ = std::thread::Builder::new()
            .name("nplay-niruspot-status".into())
            .spawn(move || {
                let mut conn = None;
                for _ in 0..50 {
                    if feed.generation.load(Ordering::SeqCst) != gen {
                        return;
                    }
                    if let Ok(c) = UnixStream::connect(&path) {
                        conn = Some(c);
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                let Some(conn) = conn else {
                    warn!(
                        "niruspot status socket did not appear · {} · position from the Web API",
                        path.display()
                    );
                    return;
                };
                info!("niruspot status: following {}", path.display());
                for line in BufReader::new(conn).lines() {
                    let Ok(line) = line else { break };
                    if feed.generation.load(Ordering::SeqCst) != gen {
                        return;
                    }
                    if let Some(s) = LocalStatus::parse(&line) {
                        feed.set(Some(s));
                    }
                }
                if feed.generation.load(Ordering::SeqCst) == gen {
                    feed.set(None);
                }
            });
    }

    /// Forget the status (the receiver stopped); a running reader ends at
    /// its next line or when the socket closes.
    pub fn clear(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.set(None);
    }
}

/// NIRUSPOT versions that serve the status socket: 0.3.0 and later.
pub fn supports_status(version_line: &str) -> bool {
    let v = version_line.split_whitespace().last().unwrap_or("");
    let mut it = v.split('.').map(|x| x.parse::<u32>().unwrap_or(0));
    let (a, b) = (it.next().unwrap_or(0), it.next().unwrap_or(0));
    version_line.trim_start().starts_with("niruspot") && (a, b) >= (0, 3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::os::unix::net::UnixListener;

    const LINE: &str = r#"{"niruspot":1,"state":"playing","track":"spotify:track:4uLU6hMCjMI75M1A2tKUQC","position_ms":12000,"at_ns":5000000000,"latency_ms":22,"duration_ms":200000}"#;

    #[test]
    fn parses_and_runs_the_heard_position() {
        let s = LocalStatus::parse(LINE).unwrap();
        assert_eq!(s.track_id(), "4uLU6hMCjMI75M1A2tKUQC");
        assert_eq!(s.position, 12.0);
        assert_eq!(s.at, 5.0);
        // Before the anchor (the new audio is not heard yet): stays.
        assert_eq!(s.position_at(4.9), 12.0);
        assert!((s.position_at(6.5) - 13.5).abs() < 1e-9);
        assert_eq!(s.position_at(1e6), 200.0);
        let paused = LocalStatus {
            state: "paused".into(),
            ..s.clone()
        };
        assert_eq!(paused.position_at(100.0), 12.0);
        assert!(LocalStatus::parse("{}").is_none());
        assert!(LocalStatus::parse("not json").is_none());
    }

    #[test]
    fn version_gate() {
        assert!(supports_status("niruspot 0.3.0"));
        assert!(supports_status("niruspot 1.0.2\n"));
        assert!(!supports_status("niruspot 0.2.0"));
        assert!(!supports_status("librespot 0.8.0 abc"));
        assert!(!supports_status(""));
    }

    #[test]
    fn follows_a_socket_until_it_closes() {
        let d = std::env::temp_dir().join(format!("nplay-status-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("s.sock");
        let _ = std::fs::remove_file(&p);
        let feed = Arc::new(StatusFeed::default());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        feed.set_listener(Some(Arc::new(move |s: Option<&LocalStatus>| {
            s2.lock().unwrap().push(s.map(|s| s.position));
        })));
        // The reader starts before the receiver listens.
        feed.follow(p.clone());
        std::thread::sleep(Duration::from_millis(150));
        let l = UnixListener::bind(&p).unwrap();
        let (mut c, _) = l.accept().unwrap();
        writeln!(c, "{LINE}").unwrap();
        writeln!(c, "{}", LINE.replace("12000", "13000")).unwrap();
        drop(c);
        for _ in 0..100 {
            if seen.lock().unwrap().len() >= 3 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(*seen.lock().unwrap(), vec![Some(12.0), Some(13.0), None]);
        assert!(feed.latest().is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
