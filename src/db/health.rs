//! Library root health: is a root (an automounted NFS share, a USB disk)
//! reachable right now? Views and playback ask before they touch a track's
//! file system, so a server that is down costs a bounded wait instead of a
//! hung UI.
//!
//! The answer is cached (`TTL`). A stale answer starts one probe thread per
//! root (stat + first directory entry); the caller waits at most
//! `PROBE_WAIT` and otherwise treats the root as offline while the probe
//! finishes in the background (an automount of a dead server can block for
//! about 15 s; only one such probe runs at a time per root). Scans record
//! what they saw (`record`).

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const TTL: Duration = Duration::from_secs(30);
const PROBE_WAIT: Duration = Duration::from_millis(800);

#[derive(Clone, Debug, Default)]
struct Root {
    /// The configured root (normalized).
    root: String,
    /// The resolved root, when a scan resolved it.
    real: Option<PathBuf>,
    /// On a network file system (or a NIRUX media root).
    remote: bool,
    online: Option<bool>,
    checked: Option<Instant>,
    probing: bool,
}

impl Root {
    fn contains(&self, p: &Path) -> bool {
        p.starts_with(&self.root) || self.real.as_ref().is_some_and(|r| p.starts_with(r))
    }
    fn depth(&self) -> usize {
        self.root.len()
    }
}

/// What a lookup learned about the root of a path.
#[derive(Clone, Debug, PartialEq)]
pub struct RootVerdict {
    pub root: String,
    pub online: bool,
    pub remote: bool,
}

#[derive(Default)]
pub struct Health {
    roots: Arc<Mutex<Vec<Root>>>,
}

/// A root is usable when it resolves to a directory with at least one entry
/// (an unmounted mount point or a failed automount is empty or an error).
pub fn probe(root: &Path) -> bool {
    match std::fs::read_dir(root) {
        Ok(mut rd) => matches!(rd.next(), Some(Ok(_))),
        Err(_) => false,
    }
}

/// On NFS, SMB/CIFS, FUSE, Ceph, AFS, 9P, Coda or NCP?
#[allow(clippy::unnecessary_cast)]
pub fn is_remote_fs(p: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c) = std::ffi::CString::new(p.as_os_str().as_bytes()) else {
        return false;
    };
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: a valid NUL-terminated path and a zeroed out-buffer.
    if unsafe { libc::statfs(c.as_ptr(), &mut st) } != 0 {
        return false;
    }
    let magic = (st.f_type as i64 & 0xffff_ffff) as u32;
    matches!(
        magic,
        0x6969 // NFS
            | 0x517b // SMB
            | 0xff53_4d42 // CIFS
            | 0xfe53_4d42 // SMB2
            | 0x6573_5546 // FUSE
            | 0x00c3_6400 // Ceph
            | 0x5346_414f // AFS
            | 0x0102_1997 // 9P
            | 0x7375_7245 // Coda
            | 0x564c // NCP
    )
}

impl Health {
    /// Register the configured roots (keeps what is known about roots that
    /// stay; `remote` marks NIRUX media roots).
    pub fn set_roots(&self, roots: &[(String, bool)]) {
        let mut g = self.roots.lock().unwrap_or_else(|e| e.into_inner());
        let old = std::mem::take(&mut *g);
        for (r, remote) in roots {
            let mut e = old
                .iter()
                .find(|o| &o.root == r)
                .cloned()
                .unwrap_or_else(|| Root {
                    root: r.clone(),
                    ..Default::default()
                });
            e.remote |= *remote;
            if !g.iter().any(|x| x.root == e.root) {
                g.push(e);
            }
        }
    }

    /// A scan's finding for `root` (`real` = the resolved path when online).
    pub fn record(&self, root: &str, real: Option<&Path>, online: bool) {
        let mut g = self.roots.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(e) = g.iter_mut().find(|x| x.root == root) {
            if let Some(r) = real {
                e.remote |= is_remote_fs(r);
                e.real = Some(r.to_path_buf());
            }
            e.online = Some(online);
            e.checked = Some(Instant::now());
        }
    }

    /// The last known state of a configured root (`None` = never checked).
    pub fn known(&self, root: &str) -> Option<bool> {
        let g = self.roots.lock().unwrap_or_else(|e| e.into_inner());
        g.iter().find(|x| x.root == root).and_then(|x| x.online)
    }

    /// The root that holds `path` and whether it is reachable now; `None`
    /// when no registered root holds it. Waits at most `PROBE_WAIT`.
    pub fn verdict(&self, path: &Path) -> Option<RootVerdict> {
        let (root, probe_path) = {
            let mut g = self.roots.lock().unwrap_or_else(|e| e.into_inner());
            let e = g
                .iter_mut()
                .filter(|x| x.contains(path))
                .max_by_key(|x| x.depth())?;
            let fresh = e.checked.is_some_and(|c| c.elapsed() < TTL);
            if let (true, Some(online)) = (fresh, e.online) {
                return Some(RootVerdict {
                    root: e.root.clone(),
                    online,
                    remote: e.remote,
                });
            }
            if e.probing {
                // A probe is already stuck on this root: it is not usable now.
                return Some(RootVerdict {
                    root: e.root.clone(),
                    online: false,
                    remote: e.remote,
                });
            }
            e.probing = true;
            let p = e.real.clone().unwrap_or_else(|| PathBuf::from(&e.root));
            (e.root.clone(), p)
        };
        let (tx, rx) = mpsc::channel();
        let shared = self.roots.clone();
        let r2 = root.clone();
        let spawned = std::thread::Builder::new()
            .name("nplay-root-probe".into())
            .spawn(move || {
                let ok = probe(&probe_path);
                let mut g = shared.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(e) = g.iter_mut().find(|x| x.root == r2) {
                    e.online = Some(ok);
                    e.checked = Some(Instant::now());
                    e.probing = false;
                }
                drop(g);
                let _ = tx.send(ok);
            });
        let online = if spawned.is_ok() {
            rx.recv_timeout(PROBE_WAIT).unwrap_or(false)
        } else {
            let mut g = self.roots.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(e) = g.iter_mut().find(|x| x.root == root) {
                e.probing = false;
            }
            true
        };
        let remote = {
            let g = self.roots.lock().unwrap_or_else(|e| e.into_inner());
            g.iter().find(|x| x.root == root).is_some_and(|x| x.remote)
        };
        Some(RootVerdict {
            root,
            online,
            remote,
        })
    }
}
