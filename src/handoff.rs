//! NIRULINK session handoff (`nirux handoff HOST`): what is playing moves to
//! the machine you sit at, at the same second.
//!
//! The terminal player answers the app contract on its own socket
//! (`nirulink_contract`); the service (`nplay --serve`) offers the same as
//! the JSON-RPC methods `handoff.dump`, `handoff.restore` and `handoff.done`,
//! for its graphical client to pass on.
//!
//! The state is the session state (`session.json`): the current track, the
//! position, play or pause, the volume, the queue, the queue after the
//! context, the context and its index, shuffle and repeat. Tracks keep their
//! stable identity (a Navidrome or Spotify id, a radio URL) and never an
//! authenticated stream or cover URL. Local files are named `~`-relative and
//! listed as file references, so the files layer can bring them over; on
//! the target `~` is the target's home.
//!
//! On the source, `handoff.done` with `pause` pauses playback (the default;
//! `--keep` leaves it playing). Nothing is stopped or closed.
//!
//! Spotify moves with Spotify Connect: the target wakes its own receiver
//! (NIRUSPOT, a device per machine: `NPLAY othala`) and transfers the live
//! session to it, mid-track and without a restart. Only when Spotify is not
//! on the handed-over track (or the transfer is not confirmed within 4 s)
//! does the target start the track at the handed-over second, as for other
//! sources. The source then sends no pause of its own once the session has
//! left its device (a pause there would stop the music on the target); it
//! waits up to 10 s for that and pauses only when the session stayed.

use crate::app::{App, UiRef};
use crate::model::Track;
use crate::nirulink_contract::{self as contract, Done, Dump, Restore};
use serde_json::{json, Value};
use std::sync::{Arc, Weak};

pub const APP: &str = "nplay";
/// At most this many tracks per list are handed over (the dump stays far
/// below the contract's 1 MiB).
const MAX_LIST: usize = 500;
/// At most this many file references.
const MAX_PATHS: usize = 1000;

/// A track as the state carries it: no auth-bearing URLs (as in
/// `session.json`), local paths `~`-relative.
fn portable(t: &Track) -> Value {
    let mut v = App::state_track(Some(t));
    if t.source == "local" {
        if let Some(o) = v.as_object_mut() {
            for k in ["path", "url", "id", "cover"] {
                if let Some(Value::String(s)) = o.get_mut(k) {
                    *s = contract::tilde(s);
                }
            }
        }
    }
    v
}

/// A track from the state, its local paths made local again. A `~` path
/// that cannot be placed here makes the track unplayable (`None`).
fn local(v: &Value, r: &Restore) -> Option<Track> {
    let mut t = Track::from_value(v)?;
    if !t.is_track() {
        return None;
    }
    if t.source == "local" {
        for s in [&mut t.path, &mut t.url, &mut t.id, &mut t.cover] {
            if s.starts_with('~') {
                *s = r.path(s)?.to_string_lossy().into_owned();
            }
        }
    }
    Some(t)
}

fn list(xs: &[Track]) -> Vec<Value> {
    xs.iter().take(MAX_LIST).map(portable).collect()
}

/// The handoff state of the engine.
pub fn dump(app: &App) -> Dump {
    // Transport first: it takes the state lock itself.
    let position = app.playback_position();
    let playing = app.playback_playing();
    let st = app.state();
    let current = st.current.as_ref().filter(|t| t.is_track());
    let state = json!({
        "v": 1,
        "current": current.map(portable).unwrap_or(Value::Null),
        "position": if current.is_some() { position } else { 0.0 },
        "playing": playing && current.is_some(),
        "volume": st.volume,
        "queue": list(&st.queue),
        "later_queue": list(&st.later_queue),
        "play_context": list(&st.play_context),
        "context_index": st.context_index,
        "shuffle": st.shuffle_mode,
        "repeat": st.repeat_mode,
    });
    let mut paths: Vec<String> = Vec::new();
    for t in current
        .into_iter()
        .chain(st.queue.iter().take(MAX_LIST))
        .chain(st.later_queue.iter().take(MAX_LIST))
        .chain(st.play_context.iter().take(MAX_LIST))
    {
        if t.source != "local" || t.path.is_empty() {
            continue;
        }
        let p = contract::tilde(&t.path);
        if p.starts_with("~/") && !paths.contains(&p) {
            paths.push(p);
            if paths.len() >= MAX_PATHS {
                break;
            }
        }
    }
    Dump {
        app: APP.into(),
        windows: vec![contract::WindowState { wid: 0, state }],
        paths,
    }
}

/// Put a handed-over state in place: the lists, the volume, then the track
/// at its second (playing when it played on the source, else ready to
/// resume with Space).
pub fn restore(app: &App, r: &Restore, ui: Option<&UiRef>) -> Result<(), String> {
    let s = &r.state;
    if !s.is_object() {
        return Err("no NPLAY state".into());
    }
    let tracks = |k: &str| -> Vec<Track> {
        s.get(k)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|v| local(v, r)).collect())
            .unwrap_or_default()
    };
    let current = s.get("current").filter(|v| v.is_object());
    let track = current.and_then(|v| local(v, r));
    let position = s
        .get("position")
        .and_then(Value::as_f64)
        .filter(|p| p.is_finite() && *p >= 0.0)
        .unwrap_or(0.0);
    let playing = s.get("playing").and_then(Value::as_bool).unwrap_or(false);
    {
        let mut guard = app.state();
        let st = &mut *guard;
        st.queue = tracks("queue");
        st.later_queue = tracks("later_queue");
        st.play_context = tracks("play_context");
        st.original_context = st.play_context.clone();
        let len = st.play_context.len() as i64;
        st.context_index = s
            .get("context_index")
            .and_then(Value::as_i64)
            .filter(|i| (-1..len).contains(i))
            .unwrap_or(-1);
        if let Some(v) = s.get("volume").and_then(Value::as_f64) {
            if v.is_finite() {
                st.volume = v.clamp(0.0, 150.0);
            }
        }
        for (k, field, ok) in [
            (
                "shuffle",
                &mut st.shuffle_mode,
                &["off", "shuffle", "smart"][..],
            ),
            (
                "repeat",
                &mut st.repeat_mode,
                &["off", "track", "context"][..],
            ),
        ] {
            if let Some(m) = s.get(k).and_then(Value::as_str).filter(|m| ok.contains(m)) {
                *field = m.to_string();
            }
        }
        if !playing {
            if let Some(t) = &track {
                st.current = Some(t.clone());
                st.resume_candidate = true;
                st.resume_position = position;
            }
        }
    }
    app.save_state();
    app.state_changed(&["Metadata", "PlaybackStatus", "Volume"]);
    match (track, playing) {
        (Some(t), true) => {
            if t.source == "spotify" {
                app.state().spotify_handoff = true;
            }
            app.play_with(t, ui, true, position, false);
            Ok(())
        }
        (None, _) if current.is_some() => {
            Err("the track is not on this machine (its file is missing)".into())
        }
        _ => Ok(()),
    }
}

/// How long the source waits for Spotify Connect to move the session to
/// the target before it pauses by itself.
const SPOTIFY_MOVE_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// The source side of the end of a handoff: pause unless kept.
pub fn done(app: &App, d: &Done, ui: Option<&UiRef>) {
    if !d.pause || !app.playback_playing() {
        return;
    }
    if !app.state().is_spotify() {
        app.play_pause(ui);
        return;
    }
    // Spotify: the target moves the session with Connect (or starts the
    // track on its own device, which also takes the session). A pause sent
    // after that would stop the music on the target, so wait until the
    // session has left this device and only note it here.
    let did = app.spotify_device_id();
    let app = app.arc();
    let ui = ui.cloned();
    std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + SPOTIFY_MOVE_WAIT;
        loop {
            match app.spotify.playing_on(&did) {
                Ok(false) => {
                    app.spotify_moved_away();
                    return;
                }
                Ok(true) | Err(_) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
                _ => break,
            }
        }
        // The target did not take it over: pause here as for other sources.
        if app.playback_playing() {
            app.play_pause(ui.as_ref());
        }
    });
}

/// The terminal player's contract socket.
struct Contract {
    app: Weak<App>,
}

impl contract::Handler for Contract {
    fn dump(&self) -> Dump {
        match self.app.upgrade() {
            Some(app) => dump(&app),
            None => Dump::one(APP, Value::Null),
        }
    }

    fn restore(&self, r: Restore) -> Result<Vec<u32>, String> {
        let app = self.app.upgrade().ok_or("NPLAY is closing")?;
        let ui = app.ui();
        restore(&app, &r, ui.as_ref()).map(|_| Vec::new())
    }

    fn done(&self, d: &Done) {
        if let Some(app) = self.app.upgrade() {
            let ui = app.ui();
            done(&app, d, ui.as_ref());
        }
    }
}

/// Listen for handoff requests while the terminal player runs.
pub fn serve(app: &Arc<App>) -> Option<contract::Server> {
    contract::serve(Arc::new(Contract {
        app: Arc::downgrade(app),
    }))
    .ok()
}

/// What the service answers for `handoff.dump`.
pub fn dump_value(app: &App) -> Value {
    dump(app).to_value()
}

/// The service's `handoff.restore`: the params are the contract's request.
pub fn restore_value(app: &App, params: &Value, ui: Option<&UiRef>) -> Result<Value, String> {
    let r = Restore::from_value(params).ok_or("bad handoff state")?;
    restore(app, &r, ui).map(|_| json!({"ok": true, "wids": []}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local_track(path: &str) -> Track {
        let mut t = Track::new("local", path, "Song");
        t.path = path.into();
        t.url = path.into();
        t
    }

    #[test]
    fn tracks_travel_home_relative_and_without_stream_urls() {
        let home = std::env::var("HOME").unwrap();
        let t = local_track(&format!("{home}/Music/a.flac"));
        let v = portable(&t);
        assert_eq!(v["path"], "~/Music/a.flac");
        assert_eq!(v["url"], "~/Music/a.flac");
        assert_eq!(v["id"], "~/Music/a.flac");
        // Outside the home folder a path stays as it is.
        let v = portable(&local_track("/srv/music/b.flac"));
        assert_eq!(v["path"], "/srv/music/b.flac");
        // Navidrome keeps its id, never the authenticated URL.
        let mut n = Track::new("navidrome", "nd-1", "Song");
        n.url = "https://music.example/rest/stream?id=nd-1&t=secret".into();
        n.cover = "https://music.example/rest/getCoverArt?id=al-1&t=secret".into();
        let v = portable(&n);
        assert_eq!(v["id"], "nd-1");
        assert_eq!(v["url"], "");
        assert_eq!(v["cover"], "");
        assert!(!v.to_string().contains("secret"));

        // Back on a machine: ~ is that machine's home.
        let r = Restore::default();
        let back = local(&portable(&t), &r).unwrap();
        assert_eq!(back.path, format!("{home}/Music/a.flac"));
        assert_eq!(back.url, back.path);
        // The files layer's copy wins.
        let r = Restore {
            files: [("~/Music/a.flac".to_string(), "/run/in/a.flac".to_string())].into(),
            ..Default::default()
        };
        assert_eq!(local(&portable(&t), &r).unwrap().path, "/run/in/a.flac");
        // Containers are not tracks.
        let mut album = Track::new("local", "x", "Album");
        album.kind = "album".into();
        assert!(local(&album.to_value(), &Restore::default()).is_none());
    }
}
