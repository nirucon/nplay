# NPLAY architecture

NPLAY 2.0 is one Rust binary. It separates the terminal UI, the engine,
playback transports, providers, local persistence, artwork, themes,
visualization and the control service. The 1.x design (Python) was kept
module for module, so the sections below still describe the behaviour; the
names in parentheses are the 1.x modules.

- `src/main.rs`: the argparse-compatible CLI (`--doctor`, `--scan`, `--serve`, ...).
- `src/app.rs`, `src/app/*` (`app.py`): the engine. Playback sessions with generation guards, contexts, queue, shuffle/repeat, resume (`session.json`), Spotify dispatch, statistics, sleep timer, the `:` commands, `doctor`. It talks to a front end through the `Ui` trait, implemented by the terminal UI and by the service. A ticker thread (checkpoints, listening tracker, sleep, sync) runs only while something plays.
- `src/navigation.rs` (`navigation.py`): source browsing, menus and provider actions.
- `src/services/` (`services/*.py`): federated search, settings, the serialized mpv start coordinator.
- `src/player.rs` (`player.py`): mpv IPC and end-of-track handling. mpv starts idle; media is sent with `loadfile` over the private IPC socket, never in argv. mpv's log is piped through redaction. mpv's audio stream is named `NPLAY` (`--audio-client-name`) and, like the local Spotify engine's stream, carries the property `nplay.stream = true` (`PIPEWIRE_PROPS` and `PULSE_PROP_nplay.stream` in the player's environment), so NIRUAMP's equalizer and mixers can tell NPLAY's music from other players.
- `src/redact.rs`, `src/log.rs`: the one credential redaction helper used by every log path; the private rotating log.
- `src/privacy.rs`: `--doctor` privacy checks.
- `src/db.rs`, `src/db/*` (`db.py`): SQLite local library (same schema and file), scanner with lofty tags and embedded art, playlists, favorites, history, ratings, discoveries, bookmarks and radio stations. `src/db/health.rs` keeps which library roots are reachable (bounded probes), so views and playback never hang on a media server that is down.
- `src/media.rs`: NIRUX media server roots from `~/.config/nirux/media.toml` (music folders on an NFS automount), added to `music_dirs`.
- `src/statistics/`: the statistics store, tracker and opt-in HTTPS sync.
- `src/providers.rs`, `src/providers/*` (`providers.py`, `services/radio.py`): Navidrome, Sveriges Radio, YouTube (yt-dlp) and NPLAY Radio.
- `src/spotify.rs`, `src/spotify/*` (`spotify.py`): Web API, OAuth PKCE, Connect devices, the librespot receiver lifecycle.
- `src/artwork_cache.rs`, `src/artwork.rs`: the bounded artwork cache and native kitty graphics protocol output (kitty and NIRUTERM; 1.x spawned `kitten icat`).
- `src/visualizer.rs` (`visualizer.py`): one persistent CAVA raw-output process; its frame callback drives the terminal visualizer and the service's pushed visualization stream. The config lives in the private runtime directory.
- `src/mpris.rs`, `src/notifications.rs`: MPRIS2 over D-Bus (zbus) and `notify-send` notifications.
- `src/theme.rs` (`theme.py`, `theme_actions.py`): palettes, TOML custom themes and Omarchy palette discovery.
- `src/tui/` (`ui.py`, `ui_render.py`): the ratatui/crossterm terminal UI. It blocks on one channel (input, signals, CAVA frames, engine wakes) and redraws only when something changed.
- `src/service/` (`service/*.py`): the JSON-RPC control service: protocol framing identical to 1.x, the Unix socket server, the backend over the engine.

The UI must remain functional without Kitty, CAVA, yt-dlp or a configured network provider. mpv is the core runtime dependency. Provider failures are contained so they do not terminate the player.

## Spotify boundary (1.1.3)

`src/spotify.rs` is an optional provider/control boundary. It owns Spotify OAuth PKCE, token refresh, Web API mapping and Spotify Connect commands. Spotify catalog objects are mapped into the existing `Track` model so list rendering, artwork, Quick Find and NPLAY cross-source playlists can reuse established UI paths.

Spotify is intentionally *not* routed through `Player`/mpv. `App` exposes small playback-dispatch helpers so the UI can operate either mpv-backed sources or Spotify Connect without destabilizing the established mpv path. Spotify state is polled in a background thread and interpolated locally for a smooth transport clock; network polling never runs at the UI frame rate.

Spotify OAuth tokens live only in the existing mode-0600 secrets file. PKCE means no client secret is required. The callback listener binds only to `127.0.0.1:43821` and exists only during authorization.

### Spotify local playback handshake (1.1.3)

Local librespot process startup, Spotify Connect registration and Player API activation are distinct states. NPLAY therefore never assumes that a running librespot process is immediately playable. The local path waits for the named device, transfers playback ownership, targets the concrete device ID on playback/transport calls and uses bounded retry/backoff for Spotify's eventually-consistent activation. Background control exceptions are marshalled back to the curses UI instead of reaching stderr.

### Local receiver lifecycle and ownership (1.8.1)

The managed receiver (NIRUSPOT, or librespot when NIRUSPOT is absent; both take the same flags and cache) never outlives NPLAY and there is never more than one per cache directory (`~/.local/share/nplay/spotify-local/cache`):

- **Dies with its owner.** librespot runs in its own process group and is started with `PR_SET_PDEATHSIG=SIGKILL` (Linux, `prctl` in `pre_exec`), so a crash or SIGKILL of NPLAY kills it too. The death signal is tied to the *thread* that forked, so every spawn goes through one long-lived spawner thread, never a short-lived worker. Normal quit, Ctrl+C, SIGTERM and SIGHUP (terminal closed) in the terminal UI, and SIGTERM, SIGINT, SIGHUP, `service.shutdown` and `--idle-exit` in the service, all run an orderly `close()` (SIGTERM, then SIGKILL after 3 s); `close()` also refuses later starts, so a Spotify pause still in flight at exit cannot respawn the receiver. An `atexit` hook closes any engine left open.
- **One receiver per cache.** Before spawning, NPLAY takes a flock (`$XDG_RUNTIME_DIR/nplay/librespot-<hash>.lock`) and scans `/proc` for librespot processes of the same user whose argv has the same `--cache` path (verified in `/proc/<pid>/cmdline`, not by pid alone). A pid file next to the lock (`librespot-<hash>.json`, 0600) records the current receiver and its owner.
- **Ownership between the terminal UI and the service.** The first NPLAY process that needs local playback owns the receiver. A second NPLAY (terminal or service) whose start finds a receiver whose parent is a live NPLAY process *adopts* it: it controls the same Connect device through the Web API, never spawns a second one, and never stops it on exit. When the owner exits the receiver dies with it, and the other NPLAY starts its own on its next Spotify action. A receiver without a live NPLAY parent (an orphan left by NPLAY ≤ 1.8.0, reparented to `systemd --user`) is terminated and replaced. AUTHORIZE (OAuth) and the one automatic recovery restart always replace the receiver, whoever owns it.
- **Authorization gate.** A normal start without librespot's cached `credentials.json` (in `--system-cache`) fails immediately with `LocalSpotifyNotAuthorized` ("Local Spotify playback is not authorized yet · choose Spotify → Local playback → AUTHORIZE") and spends no registration wait or automatic restart. AUTHORIZE (terminal menu, or the service's `spotify.local_authorize`) moves an existing `credentials.json` aside (librespot ignores `--enable-oauth` while it exists), starts librespot with `--enable-oauth`, opens the consent URL that librespot prints with NPLAY's own browser candidates (`$BROWSER`, `omarchy-launch-browser`, the desktop default, known browsers, `xdg-open`; librespot's own opener is disabled through a private no-op `xdg-open` on its PATH so only one tab opens), and succeeds when librespot caches fresh credentials. On failure or timeout the previous credentials are restored.

## Spotify session model (1.1.3)

`librespot` Connect device IDs are ephemeral runtime identifiers. NPLAY persists the user's playback preference and librespot credentials, but never relies on a device ID from a previous process. The local receiver is discovered and rebound before controls are issued; a stale-device response triggers one controlled rediscovery path. Album and playlist playback uses Spotify context URIs with a track offset, allowing Spotify itself to perform gapless/native context advancement while NPLAY synchronizes its context cursor from playback state.

Spotify CAVA visualization listens to the host audio stack through CAVA's normal capture path. The Spotify stream remains owned by librespot and is not passed through mpv, ReplayGain, EQ, or another DSP stage.

## Desktop notification boundary (1.1.3)

`src/notifications.rs` owns freedesktop notifications. Providers and transport code only signal a confirmed track change through the notifier. The notifier deduplicates by source/track identity, resolves artwork in a background thread and never participates in the critical playback path.

## 1.0 desktop and library model

MPRIS is an optional boundary in `src/mpris.rs`; a missing D-Bus session never prevents NPLAY from starting. Player state remains authoritative in `App`/`Player`. Ratings, discoveries and listening statistics live in the existing SQLite database and are migrated additively; NPLAY 1.1.4 uses schema 4. NPLAY never writes ratings back into audio tags.

The local scanner remains incremental, WAL-backed and batch-written. `Scan Changes` compares mtimes; `Full Rescan` invalidates scan mtimes and re-reads metadata. Offline roots remain non-destructive.

Universal Quick Find keeps provider results independent but may add a synthetic preferred-source section when normalized artist/title identities match across providers. It does not silently merge or delete provider results.


## Unified playback model (1.1.3)

NPLAY owns queue and authoritative media state across providers. mpv and Spotify are transports, not separate queue models. Playback changes are prepared before the new session is committed; generation guards reject stale asynchronous updates. UI, notifications and MPRIS consume the same current state.

SQLite schema 4 adds rich local technical metadata and `play_events` for actual listening time. Migration is additive and backed up before first schema-4 open. Artwork downloads are centralized through `ArtworkCache`, shared by terminal rendering and desktop notifications, with bounded cache size.

## 1.2 service boundary

`App` remains the compatibility façade for UI/MPRIS/provider integrations, but new orchestration is no longer added directly to the historical controller. `services/search.py` owns concurrent federated search and source-resolution aggregation. `services/radio.py` owns provider-neutral NPLAY Radio candidate generation. Future refactoring should continue this seam-by-seam extraction rather than rewriting verified playback state machines.

## 1.3 modular runtime

1.3 continues the seam-by-seam extraction while deliberately preserving the verified transport implementations.

- `core/playback.py`: stable playback façade consumed by integrations such as MPRIS.
- `core/state.py`: canonical transport-neutral playback snapshot.
- `core/events.py`: small synchronous event bus for media/playback/integration changes.
- `core/sources.py`: provider registry and declared capabilities (`search`, `browse`, `live`, `seek`, `radio-seed`, etc.).
- `core/session.py`: atomic session persistence boundary.
- `core/errors.py`: shared error taxonomy for future provider/transport hardening.
- `navigation.py`: source browsing, provider actions, queue/list navigation and asynchronous source loading extracted from the historical `App` class.
- `ui.py`: curses lifecycle, input, navigation state and commands.
- `ui_render.py`: terminal rendering and responsive Now Playing/list/diagnostics presentation.
- `ui_common.py`: UI-neutral labels/help and clipping helpers.

`App` remains a compatibility façade so existing providers and tested playback paths do not need a flag-day rewrite. New cross-source behavior should prefer `SourceRegistry`, `PlaybackController`, services and events instead of adding provider-specific branches to `App`.

The intended dependency direction is UI/integrations → controller/services → transports/providers/persistence. Provider-specific eventual-consistency state (notably Spotify) remains inside its verified boundary until it can be extracted with equivalent regression coverage.

## Playback startup hardening (1.3.5)

mpv-backed sources use `services/playback_start.py` as a serialized, asynchronous startup boundary. Provider resolution and the mpv `file-loaded` wait happen outside the curses thread. A monotonically increasing playback request id prevents stale work from taking ownership, while a startup lock prevents overlapping mpv launches from stopping a newer request. Stop invalidates pending requests. Spotify OAuth is intentionally excluded from ordinary playback and may only be initiated by the explicit Spotify Local setup flow.


## 1.7 headless service boundary

`nplay --serve` starts `nplay/service`, a bounded JSON-RPC 2.0 service over a
private Unix socket. It reuses the existing `App` controller, provider adapters,
queue, session, MPRIS and statistics paths; it does not start a second player,
scanner, Spotify receiver or statistics pipeline. The curses UI is not imported
by the service surface, so standalone terminal playback remains independent of
NIRUAMP and graphics libraries.

The service owns one per-user endpoint and lock. Snapshots carry a monotonic
revision; subscribed clients receive ordered `state.changed` notifications and
resynchronise with a full snapshot after reconnect. Track references are kept in
a bounded catalogue so clients can request playback and artwork without receiving
authenticated stream URLs or filesystem paths. Provider calls run off the event
dispatcher; client queues and frames are capped, and slow clients cannot stall
playback. See `docs/PROTOCOL.md` for the public contract.

Energy (1.8.0): an idle service sleeps in blocking calls (accept, recv,
queue get, condition waits) and has no periodic timer. Visualization frames
are pushed from CAVA's own reader thread to subscribed connections
(`visualization.subscribe`, protocol 1.1), unchanged frames are skipped, and
CAVA runs only while a subscriber or a recent `visualization.data` poller
exists.
