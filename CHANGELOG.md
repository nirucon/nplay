# NPLAY 2.5.0: music from the NIRUX media server

- **Media server roots.** When NIRUX describes a home media server in
  `~/.config/nirux/media.toml` (`server`, optional `mount` and `music`),
  NPLAY adds its music folders (default `/mnt/<server>/music`) to the library
  roots by itself. A folder `music_dirs` already covers is not added twice.
  New `nirux_media` setting in `config.ini`: `auto` (default) or `off`.
- **Offline roots keep their tracks.** A root that cannot be listed, or is
  empty while the index holds tracks below it (an unmounted mount point, a
  failed automount), counts as offline. A network error (EIO, ETIMEDOUT,
  ESTALE, ENODEV, EHOSTUNREACH and similar) during a scan makes the whole
  root offline instead of removing what was not seen. Before, a folder that
  failed to list below an online root lost all its tracks.
- **A folder that cannot be listed keeps its tracks** (for example after a
  permission change); a file that cannot be read keeps its entry.
- **Scan messages name offline roots** ("music on nifelheim offline (tracks
  kept)"), and Settings, Library marks them. The next scan resumes normally.
- **No hangs on a server that is down.** Tracks on an offline root stay
  listed; views skip their cover lookups and playing one says "music on
  nifelheim is offline" at once. NPLAY checks a root at most every 30 s and
  waits under a second; a root that does not answer counts as offline until
  it does. On a network root the cover lookups of one view stop after half a
  second, a folder cover is looked up once per folder and view, and a file
  known to have no embedded picture is not read again until it changes.
- **Clients hear why a track does not start.** The service now sends a
  `service.error` ("Playback failed", for example "music on nifelheim is
  offline") when a local, radio or stream track fails to start, so NIRUAMP
  shows it; before, only the log had it.

# NPLAY 2.4.0: Nirufont icons in the terminal

- **Nirufont status marks.** With Nirufont installed (NIRUX installs it) the
  terminal UI shows Nirufont icons for the playing mark in the transport
  line, the live radio mark (Solid), the song now on the radio, the chosen
  theme and visualizer style (a check), the statistics period (radio
  buttons) and the active (Solid speaker) and preferred (star) Spotify
  device. Every mark keeps its width, so nothing shifts.
- **The old marks stay the fallback.** New `icons` setting in `config.ini`:
  `auto` (default) uses the icons only when fontconfig has Nirufont Mono and
  NPLAY is not running over SSH; `nirufont` always; `unicode` keeps the
  plain ▶ ● ♪ ✓ ◆ marks used before. A terminal cannot tell NPLAY its
  font, so choose `unicode` if a terminal shows boxes. The rating stars,
  the progress bar and the service (and the rows it hands to NIRUAMP) keep
  plain Unicode.

# NPLAY 2.3.0: the Spotify position you hear

- **Position from the local receiver.** While NIRUSPOT (0.3.0 or newer) is
  the active Spotify device, NPLAY takes the position from the receiver's
  status socket instead of interpolating the Web API's, which lagged behind,
  jumped with every poll and knew nothing of the local output buffer. The
  shown position now matches what is heard within a few milliseconds, also
  right after a seek, a pause, a resume and a change of track (measured in
  a private PipeWire: mean 2 to 3 ms, at most 20 ms on the first click after
  a start). Pauses and resumes on the receiver show at once, not at the next
  poll. Other devices and older receivers keep the Web API path.
- NIRUSPOT gets `--status-socket` (mode 0600, in NPLAY's private runtime
  directory) and `--output-buffer` from the new `spotify_local_output_buffer`
  (ms, default 40; 0 = the sound server's default). With the smaller buffer
  the Spotify stream asks PipeWire for a 10 ms quantum instead of 105 ms.
- The installer pins NIRUSPOT 0.3.0.

# NPLAY 2.2.1: NPLAY's audio streams are marked

- mpv's audio stream is now named `NPLAY` (it was `mpv`), and every player
  NPLAY starts (mpv, NIRUSPOT, librespot) tags its PipeWire/Pulse stream with
  `nplay.stream = true`. NIRUAMP's equalizer finds NPLAY's music by that tag
  instead of reading the process tree, and mixers show NPLAY by name.
  A `PIPEWIRE_PROPS` value of your own is kept (the tag is added to it).

# NPLAY 2.2.0: Spotify on every machine

- **Spotify handoff with Spotify Connect.** `nirux handoff HOST` now moves
  Spotify playback by transferring the live Spotify session to the target's
  own local receiver: mid-track, no restart, no seek. If Spotify is not on
  that track, or the transfer is not confirmed within 4 s, the target starts
  the track at the handed-over second as before. The source no longer sends
  a pause for Spotify once the session has left it (a pause there would have
  stopped the music on the target); it pauses only if the target did not take
  over within 10 s.
- **A device per machine.** The local receiver is named after the machine
  (`NPLAY othala`; `spotify_local_name_host = false` keeps the bare name), so
  two machines never share one Spotify Connect device id and can hand
  playback to each other.
- **One login for all your machines.** `nplay --share-spotify-login HOST...`
  copies the local playback login to your own machines over SSH (stdin only,
  0600, checked with `niruspot --check-login` under the target's own device
  id before it is kept, refused logins deleted again, an existing login kept
  unless `--force`); `--unshare-spotify-login HOST...` removes it. See
  CONFIGURATION.md for how to invalidate every copy (Sign out everywhere).
- **Volume normalization for Spotify.** The `normalization` switch and
  `normalization_mode` (auto, track, album) now also apply to local Spotify
  playback; `spotify_normalization_pregain` (default 0 dB) adds to Spotify's
  gain. Peak-capped, so loud masters never clip.
- **NIRUSPOT sleeps when nothing plays.** After `spotify_local_sleep_after`
  minutes without playback (default 10, 0 = never) NIRUSPOT 0.2 leaves
  Spotify and uses no network and no wakeups; NPLAY wakes it when you press
  play. The audio output is closed while paused.
- `nplay --doctor`: the local engine line names the device and says when the
  receiver sleeps; a `spotify tune` line shows normalization and sleep.
- `install.sh` installs NIRUSPOT 0.2.0.

# NPLAY 2.1.2: NIRUSPOT found without ~/.local/bin on PATH

- The local Spotify engine is also looked up beside NPLAY itself and in
  `~/.local/bin` after PATH, so NPLAY started by a launcher, a service or a
  shell whose PATH lacks `~/.local/bin` still finds the NIRUSPOT that
  `nirux update` installs with it (seen on Void).
- `install.sh` installs NIRUSPOT 0.1.1 (its `--version` line now ends in its
  own version, which NIRUX checks).

# NPLAY 2.1.1: NIRUSPOT, the local Spotify engine

- **NIRUSPOT.** Local Spotify playback now prefers `niruspot`
  ([nirucon/niruspot](https://github.com/nirucon/niruspot)), a lean receiver
  on the librespot crates that works the same on Arch, Debian and Void
  (Debian and Void have no librespot package, so local Spotify had no sound
  there). `librespot` is still used when NIRUSPOT is absent;
  `spotify_local_engine = auto|niruspot|librespot|PATH` chooses. Same flags,
  same cache: credentials authorized with librespot keep working.
- The login persists: the reusable credentials stay in
  `~/.local/share/nplay/spotify-local/` (0600) and are reused at every start;
  `nplay --doctor` adds a `spotify login` line (stored or not, never the
  content) and names the engine in use (`local engine niruspot ...`).
- Clearer errors: an engine that exits because Spotify wants a new
  authorization (NIRUSPOT exit status 3, also for "Premium required") shows
  the AUTHORIZE hint at once instead of a registration timeout; other exits
  show the engine's own error line.
- The installer installs NIRUSPOT 0.1.0 beside `nplay` (pinned, SHA-256
  checked; `--no-niruspot` skips it) and no longer suggests the distribution
  librespot package. NIRUX installs it with NPLAY.
- Texts say "local engine" instead of "librespot"; Now Playing shows
  `SPOTIFY · LOCAL`.

# NPLAY 2.1.0: session handoff

- **NIRUX session handoff** (`nirux handoff HOST`, NIRULINK 0.2): what plays
  comes over to the machine you sit at, at the same second, with the queue,
  the queue after the context, the context, shuffle, repeat and the volume.
  A paused track comes over paused, ready to resume with Space. The source
  pauses when the handoff is done (`--keep` leaves it playing); nothing is
  stopped or closed there.
- Tracks keep their stable identity (a Navidrome or Spotify id, a radio
  URL) and never an authenticated stream or cover URL, as in
  `session.json`. Local files are named `~`-relative and listed as file
  references for the later files layer; on the target `~` is the target's
  home. A track whose file is not there is reported, not guessed.
- The terminal player answers the NIRULINK app contract on
  `$XDG_RUNTIME_DIR/nirulink/app/PID.sock` (one thread blocked in `accept`,
  no wakeups) and takes a handed-over state at start from
  `NIRULINK_RESTORE`. The control service offers the same as
  `handoff.dump`, `handoff.restore` and `handoff.done` (docs/PROTOCOL.md),
  for NIRUAMP. Existing methods and answers are unchanged (protocol
  conformance golden passes).

# NPLAY 2.0.2: the position of a new track

- Fix: when a new track started, Now Playing changed before the position of
  the previous track was cleared. While a stream (Navidrome, radio) still
  buffered, mpv had no time yet, so the change carried the previous track's
  position, and NIRUAMP's clock started at, for example, 0:08 or 0:20 instead
  of 0:00. The new track's position (0, or the resume point) is now in place
  before the change is announced.

# NPLAY 2.0.1: installer fix

- Fix: `install.sh` read `/etc/os-release` into its own variables, so the
  distribution's `VERSION` replaced NPLAY's and the download of the release
  binary failed (seen on Debian 13). Nothing was changed on the system when it
  failed. The installer test now covers the download path.

# NPLAY 2.0.0: rewritten in Rust

NPLAY is now one static Rust binary (ratatui/crossterm, rusqlite, lofty,
ureq/rustls, zbus) instead of a Python program. Every feature, key, command,
config key, file and data location of 1.8.2 is kept.

Faster and lighter (othala, same sandbox)
- Control service idle: 7.6 MB RSS and 1 thread (1.8.2: 30.7 MB, 2 threads),
  0 % CPU and 0 wakeups; playing with a spectrum subscriber 9.7 MB (36.6 MB).
- Terminal UI: first frame in 2 to 5 ms (105 to 122 ms), 8.6 to 9 MB RSS,
  0 wakeups while idle. Background work (checkpoints, statistics, Spotify and
  radio polling) runs only while something plays.

Compatibility
- `library.db`, `statistics.sqlite3`, `session.json`, `config.ini`,
  `secrets.ini`, the librespot credentials and the artwork cache open
  unchanged (same schemas, names and formats).
- The control service speaks protocol 1.2 byte for byte like 1.8.2 (checked
  against a recorded 1.8.2 session in CI); NIRUAMP 0.5.2 and 0.6.0 pass their
  end-to-end tests against it.

Changes
- Artwork is drawn with the kitty graphics protocol directly (kitty and
  NIRUTERM), no `kitten` needed.
- Local tags and embedded covers are read by lofty (no Mutagen); MPRIS is
  built in (no Python D-Bus bindings). WAV files with RIFF INFO tags now show
  their tags.
- `[keys]` in config.ini is honoured by the terminal UI.
- A paused mpv no longer counts as playing for MPRIS and the statistics.
- Fixes found while porting: the service's `browse local artists`,
  favorites cleanup of old container rows and `spotify.devices` failed in 1.8.2.
- The doctor's first line is `runtime OK` instead of `python OK`.

Install
- `install.sh` downloads the release binary and verifies it with SHA-256
  (`--build` builds with cargo, `--prebuilt` uses a binary beside the script),
  backs up your data, removes the Python 1.x program code and stops a running
  1.x service. `uninstall.sh` keeps your data unless `--purge`.

# NPLAY 1.8.2 — a safe uninstaller and unattended installs

Install and uninstall
- Fix: `uninstall.sh` deleted `~/.local/share/nplay` (the library database,
  playlists, favorites, history, statistics and Spotify credentials) and left
  the program in `~/.local/lib/nplay` and its desktop entry behind. It now
  removes the program and keeps all data, configuration and state; `--purge`
  deletes those too. A running NPLAY service is stopped first.
- Fix: the installer stopped with "Cannot ask permission without an
  interactive terminal" when it ran unattended, for example from
  `nirux extras install`, even when only recommended packages were missing.
  `--yes`, `NPLAY_ASSUME_YES=1` or `NIRUX_ASSUME_YES=1` is now the consent;
  without it, missing recommended packages are skipped and only missing
  required ones stop the install. pacman, xbps and apt no longer ask a second
  time after you answered the installer's question.

# NPLAY 1.8.1 — one local Spotify receiver, and it stops with NPLAY

Local Spotify playback (librespot)
- Fix: librespot no longer outlives NPLAY. Quitting the terminal UI could
  leave it playing (a Spotify pause still in flight at exit respawned it, and
  the cleanup stopped at the first failing step); the service's NPLAY then
  started a second receiver with the same name and cache, so two "NPLAY"
  Connect devices played at once. Now every exit stops it: Q, Ctrl+C,
  SIGTERM, SIGHUP (terminal closed), `service.shutdown`, `--idle-exit`, and
  even a crash or SIGKILL of NPLAY (`PR_SET_PDEATHSIG`; spawns run on one
  long-lived thread because the death signal follows the forking thread).
- One receiver per cache directory: before starting, NPLAY finds librespot
  processes of the same user with the same `--cache` (verified in
  `/proc/<pid>/cmdline`) under a lock in `$XDG_RUNTIME_DIR/nplay`. A receiver
  owned by another live NPLAY (terminal UI or service) is adopted and shared;
  an orphan, e.g. left by NPLAY ≤ 1.8.0, is terminated. A pid file records
  the owner. `nplay --doctor` lists orphans; the diagnostics view shows the
  receiver pid and whether it is shared.
- Missing local authorization fails immediately with "Local Spotify playback
  is not authorized yet · choose Spotify → Local playback → AUTHORIZE"
  instead of a 20 s registration wait, a restart and a generic timeout.
- AUTHORIZE / REAUTHORIZE actually reauthorizes (librespot ignored
  `--enable-oauth` while credentials were cached; they are moved aside and
  restored if the new authorization fails), opens the consent page with
  NPLAY's browser candidates (now also `omarchy-launch-browser`) instead of
  librespot's own opener, and finishes when credentials are cached.
- Fix: the browser lookup for Spotify authorization raised a TypeError when
  the default browser's .desktop file was not in
  `~/.local/share/applications` (system directories were plain strings).

Control service (protocol 1.2, additive)
- `spotify.local_authorize` runs the same AUTHORIZE flow; the result arrives
  as a `spotify.local_auth` notification.
- `service.error` notifications report asynchronous failures (e.g. a Spotify
  play that fails after `playback.play` returned), with
  `code: "spotify_local_unauthorized"` for missing local authorization.
- Capabilities `spotify_local_authorize`, `spotify_local`,
  `spotify_local_authorized`; `settings.get` reports the local receiver state.
- The service also stops gracefully on SIGHUP.

Tests: `tools/fake-librespot` and `tests/test_librespot_lifecycle.py` cover
every exit path of the terminal UI and the service, orphan replacement,
adoption, the authorization gate and the OAuth flow.

No configuration or database migrations. Works with every NIRUAMP ≥ 0.3.2;
NIRUAMP 0.5.2 adds the authorize control.

# NPLAY 1.8.0 — privacy, pushed visualization and an idle-quiet service

Security
- The Subsonic/Navidrome token no longer appears in mpv's argv: mpv starts
  idle and receives the URL with `loadfile` over its IPC socket, which moved
  from `/tmp` to the private `$XDG_RUNTIME_DIR/nplay` (0700).
- One redaction helper (`nplay.redact`) removes `t`, `s`, `p`, `token`,
  `apiKey` and `access_token` values (and the account name; the query ends in
  `auth=REDACTED`) in every log path (player, providers,
  service, a logger-wide filter and formatter) and in mpv's own log, which is
  now piped through NPLAY.
- `nplay.log` (and rotations) and `mpv.log` are created 0600, the state
  directory 0700. Upgrade migration: existing logs are redacted in place
  (temp file + rename, idempotent, no unredacted backup) and old
  `/tmp/nplay-cava-*.conf` files are removed.
- MPRIS never publishes a credential-bearing artwork URL.

Visualization and energy
- Protocol 1.1 (additive; major stays 1): `visualization.subscribe`
  `{bars, fps≤30, encoding json|b64}` pushes `{"vis":[…]}` frames from CAVA's
  frame clock, skips frames identical to the last one (silence), and ends on
  `visualization.unsubscribe` or disconnect. `visualization.status` reports
  subscribers. Capabilities: `visualization_stream`, `protocol_minor`.
  `visualization.data` is unchanged for NIRUAMP 0.3.x.
- CAVA stops as soon as there are no subscribers and no recent `data` poll.
- The CAVA config moved from `/tmp` to the private runtime directory and is
  removed when CAVA stops.
- The idle service no longer wakes periodically (0.5 s accept/read/write/idle
  loops and the 5 s CAVA monitor are event-driven now; no fixed 0.2 s
  shutdown sleep).

Terminal UI
- Navidrome errors show the HTTP status and "check the URL and password in
  Settings → Navidrome", never the URL.
- `nplay --doctor` checks log/state/secrets permissions, credential-free logs,
  mpv argv and the CAVA config location, with a one-line fix per warning.
- The diagnostics view shows "VIS: CAVA, n subscribers".

No configuration or database migrations. Protocol 1.1; NIRUAMP 0.3.x keeps
working unchanged (polling); NIRUAMP 0.4.0 can use the stream.

# NPLAY 1.7.3 — CAVA recovery

- Report an accurate error when CAVA cannot start instead of claiming the
  visualizer is available with empty data.
- Detect CAVA process exit and restart it on the next visualization frame, so a
  transient audio-server/monitor-source failure no longer leaves the GUI stuck
  on “visualizer unavailable”.
- No configuration, credential or database migrations; protocol remains 1.

# NPLAY 1.7.2 — container safety and playlist bulk add

- Reject album, artist, playlist, programme, folder and device rows from
  `playback.play`, `queue.add`/`add_many`, `playlists.add` and favorites/ratings.
  Clients must expand containers into their playable tracks first.
- Add `playlists.add_many` for album/playlist/manual multi-track insertion.
- Sanitize legacy persisted queue/context rows that older frontends queued as
  container objects.
- No configuration or database migrations; protocol remains version 1.

# NPLAY 1.7.1 — queue reorder for NIRUAMP

- Add `queue.reorder` to the local control service for drag-and-drop queue
  reordering while preserving one authoritative queue.
- No configuration, credential or database migrations; protocol remains
  version 1 with an additive method. Minimum NIRUAMP version is 0.2.0.

# NPLAY 1.7.0 — headless control service for NIRUAMP

- Add `nplay --serve`, a versioned JSON-RPC 2.0 service over a private Unix
  socket with snapshot/revision state, ordered `state.changed` notifications,
  bounded queues, per-user locking and stale-socket recovery.
- Expose playback, seek, volume, mute, repeat/shuffle, queue editing, source
  browsing, federated search, playlists, favorites, ratings, custom radio,
  artwork, sanitised settings, library scans, CAVA visualization and the
  existing Spotify/Navidrome flows without forking playback or statistics.
- Keep terminal NPLAY, `--doctor`, themes, MPRIS, providers and existing data
  fully standalone; the service imports no GUI toolkit and needs no display.
- Redact stream URLs, secrets and arbitrary metadata from protocol responses;
  scope artwork to the bounded track catalogue and cap fetch/frame sizes.
- Add end-to-end service tests for handshake, live events, playlists, malformed
  and oversized frames, permissions, a second service, shutdown and idle exit.
- Document the contract in `docs/PROTOCOL.md`. No data or configuration
  migrations; minimum frontend protocol is version 1.

# NPLAY 1.6.0 — stability and Spotify resilience

- Add automatic external Spotify Connect fallback when `spotify_playback=local`
  but librespot is not installed; the saved preference is not changed.
- Make the local-librespot error actionable when no external device is available.
- Always close the Spotify OAuth loopback server, including browser-open failures
  and callback interruptions; report a busy callback port clearly.
- Accept OAuth callbacks only on the registered `/callback` path and separate
  timeout, state-mismatch, denial and missing-code errors.
- Add browser resolver and OAuth lifecycle regression tests for `$BROWSER`,
  `.desktop` Exec field codes, direct launch and failure cleanup.
- Report MPRIS accurately when another NPLAY instance already owns the D-Bus
  name, and wait briefly for the MPRIS worker instead of racing it.
- Make all statistics test fixtures relative and add a versioned statistics
  User-Agent assertion; the full test suite is green again.
- No configuration, credential or database migrations.

# NPLAY 1.5.9 — Spotify browser launch reliability

- Resolve the system default browser from `$BROWSER`, XDG desktop settings/mime
  associations, or common installed browsers before falling back to xdg-open.
- Support .desktop Exec field codes and browser names with arguments.
- Open Helium/other browsers directly on minimal X11 sessions where xdg-open
  cannot find an unregistered generic browser.
- Keep PKCE state validation and the loopback callback unchanged.
- Report a manual authorization URL if no browser can be launched.

# NPLAY 1.5.8 — mpv readiness stabilization

- Accept a correctly loaded, non-idle mpv track while the player is intentionally paused before UI commit.
- Preserve per-generation IPC isolation and exact loaded-path verification across source handoffs.
- Align installer and installation documentation version with the application.
- Debian verified: local playback and Local ↔ Navidrome switching. Spotify handoff awaits Omarchy testing.
- No database, configuration, or credential migrations.

# NPLAY 1.5.6 — Unicode prompt input

- Use curses wide-character input in interactive prompts (å, ä, ö and other Unicode).
- Preserve command history, completion, editing and terminal-width-aware cursor placement.
- No changes to playback, configuration, statistics or persistent data.

# NPLAY 1.5.5 — Local playback readiness

- Fix missed `file-loaded` events by reconciling IPC state (`path`, `idle-active`, `core-idle`) after mpv startup.
- Validate the loaded path matches the requested media before accepting playback.
- Preserve existing process lifecycle protections, Spotify fallback, statistics and synchronization.
- Add timeout state diagnostics for unresolved playback failures.
- No changes to user configuration, tokens, caches, or SQLite databases.

# NPLAY 1.5.5 — Statistics Sync & Optimization

- Verified n.rudolfsson.net 0.6.4 Statistics API v3 contract against the supplied PHP sources.
- Opt-in HTTPS statistics synchronization, 50-event batches, per-installation token, strict acknowledgment checks, timeout and exponential backoff.
- Non-blocking background worker, explicit manual sync, secure token entry and persistent last-success timestamp.
- Reduced new listening events to server-compatible ~5-second chunks; preserves all existing 1.5.2 events and outbox records without destructive migration.
- Flush on pause/stop/track transition/normal exit, with local-midnight splitting and conservative suspend handling.
- Statistics Settings & Sync shows server, privacy, state, pending count, errors and installation ID.
- Improved Spotify 403 restriction diagnostics; avoids unsafe blind retries. Spotify provider restrictions require account/device verification.
- Installer backs up statistics SQLite; adds Void xbps dependency installation path.

# NPLAY 1.5.5 — Statistics final polish

- Remove repeated period-help text; shorten ranking descriptions.
- Refresh visible Statistics overview, ranking and settings screens every ten seconds during playback.
- Preserve current selection and navigation history during automatic refresh.
- Avoid stacking menus when changing local statistics collection state or using Back to Overview.
- Document a transport-neutral event adapter contract for independent third-party integrations.
- No schema migration, no HTTP sync, no playback-engine changes.

# NPLAY 1.5.1 — Statistics UX and stability

- Display actual listening time and ranked listening durations directly in visible menu labels.
- Separate concise overview from dedicated Artists, Albums, Tracks and Sources rankings.
- Move local tracking toggle, offline sync status, pending outbox and installation ID into Settings & Sync.
- Add optional clipboard copy of the installation ID using available Linux clipboard utilities.
- Change period selection in-place instead of creating repeated navigation stack entries.
- No database migration, network synchronization, or changes to the playback engine.

# NPLAY 1.5.1 — Offline Statistics

- Separate, modular SQLite statistics with a stable per-installation UUID.
- Actual active listening intervals for Local, Navidrome, Spotify, YouTube and radio sources.
- Today, current week, month, year and all-time views in NPLAY TUI.
- Top artists, albums, tracks and sources ranked by time listened.
- Local collection toggle; persistent unsent event outbox with idempotent event IDs.
- No network synchronization until the Statistics API v2 contract is independently verified.
- Existing player database, playback pipeline, Spotify Connect recovery and themes retained.

# 1.5.1 — Spotify Connect self-recovery

- When a running NPLAY-owned librespot process does not appear in Spotify Connect, restart it once and retry device registration.
- Re-check visibility under a recovery lock to avoid redundant restarts.
- 90-second recovery cooldown prevents restart loops on blocked networks or invalid authorization.
- Reap stopped librespot children (including after SIGKILL fallback) and close parent-side log descriptors.
- Preserve cached credentials, external Connect mode, playback state and all user data.
- No automatic restart during successful playback.

# 1.5.1 — Custom theme installation UX

- Replace the technical in-app instructions with a short, actionable three-step guide.
- Display the actual XDG theme directory in the app.
- Add **Open theme directory**, using the desktop's `xdg-open` without executing theme content.
- Display **No custom themes installed** in the theme picker when appropriate.
- Keep **Reload custom themes** and all existing theme palettes.
- No playback, Spotify, database, or installer architecture changes.

# 1.4.0 — External theme support

- Load validated user TOML themes from XDG_CONFIG_HOME/nplay/themes.
- Theme picker includes installation guidance and a reload action.
- CLI: --list-themes and --check-theme FILE.
- No new bundled themes; existing built-in palettes and playback preserved.

# 1.3.5 — Installer path hotfix

- Fixes the 1.3.4 installer resolving the new application directory to `/nplay` when `~/.local/lib` did not already exist.
- Application code now installs deterministically to `~/.local/lib/nplay`; persistent data remains in `~/.local/share/nplay`.
- The failed 1.3.4 install occurs before code replacement, so existing NPLAY data/code is not intentionally removed by this failure path.
- No playback, Spotify state-machine, database or persistent-data changes.

# 1.3.4 — Upgrade-safe data layout & Spotify credential persistence

- Separates installed application code from persistent XDG data. Code now installs under `~/.local/lib/nplay`; `~/.local/share/nplay` is data only.
- Fixes a serious historical installer flaw where upgrading replaced `~/.local/share/nplay`, which could remove `library.db`, artwork caches and `spotify-local` librespot credentials.
- Creates a small pre-upgrade safety backup of library DB, Spotify local credentials and configuration under `~/.local/state/nplay/upgrades/<timestamp>/`.
- Existing 1.3.3 data is preserved in place; future upgrades no longer replace it.
- Spotify explicit AUTHORIZE / REAUTHORIZE now waits for the NPLAY Connect device to actually register before reporting success.
- Normal Spotify playback still never opens OAuth automatically. If credentials were already lost by an older upgrade, one explicit reauthorization is required once; credentials then survive future NPLAY upgrades.
- No database schema change.

# 1.3.4 — Spotify local engine lifecycle hardening

- Fixed the remaining 1.3.2 logger regression by restoring NPLAY's module logger in `spotify.py`; the librespot file handle remains separately named.
- Removed the unreliable `has_credentials()` preflight gate from normal Spotify playback. NPLAY now starts librespot without OAuth and lets librespot reuse its own persisted authentication state.
- Normal Spotify playback can never open an OAuth browser. Browser authorization is now a separate explicit `AUTHORIZE / REAUTHORIZE` action under Spotify → Local Playback.
- Split `START LOCAL ENGINE` (silent/no OAuth) from explicit authorization so diagnostics and recovery are predictable.
- Moved the managed librespot runtime log to the XDG state directory (`~/.local/state/nplay/librespot.log`) alongside `nplay.log` and `mpv.log`.
- Added librespot process-start, early-exit and device-registration diagnostics without logging credentials or tokens.
- Local diagnostics now show the engine log path and best-effort cached-file count. The cached-file count is diagnostic only and never blocks playback.
- No Spotify Web API state-machine, database, library, playlist or persistent-data migration.

# 1.3.2 — Spotify startup regression fix

- Fixed a Spotify local playback crash introduced in 1.3.1 where the librespot log file handle shadowed NPLAY's logger, causing `cannot access local variable 'log' where it is not associated with a value`.
- Spotify local startup logging now uses a distinct `log_file` handle and keeps the module logger intact.
- No database, library, playlist or persistent-data migration.

# 1.3.1 — Playback transition hardening

- mpv-backed Local, Navidrome, SR and YouTube startup now resolves media and waits for `file-loaded` off the curses/UI thread. Slow disks, network resolution or yt-dlp can no longer freeze navigation while a track starts.
- The previous authoritative Now Playing state remains intact until the replacement transport is actually ready, eliminating transient mixed states during source handoff.
- Added phase timing to `nplay.log` for source resolution and mpv `file-loaded`, making slow-start diagnosis deterministic.
- Stop now cancels in-flight playback requests as well as active transports, preventing a slow background load from starting after the user pressed Stop.
- Automatic Spotify playback never launches an OAuth browser. OAuth is now restricted to the explicit Spotify Local setup/start flow; missing local credentials produce an actionable error instead of surprising browser authorization.
- Added librespot credential/start diagnostics without logging secrets.
- Preserves database schema 5 and all 1.3.0 user data/configuration. No destructive migration.

# 1.3.0 — Modular runtime & stability

- Continued the 1.2 architecture work without rewriting the verified Spotify/SR playback paths.
- Split source/navigation orchestration out of `app.py`; the application core is substantially smaller and easier to evolve.
- Split curses rendering out of `ui.py`, keeping navigation/input separate from presentation.
- Added a small internal EventBus for playback/media/integration state changes.
- Added canonical `PlaybackState` and a stable `PlaybackController` façade used by MPRIS.
- Added a provider capability `SourceRegistry` so cross-source services can ask what a provider supports instead of growing source-name conditionals.
- Added atomic `SessionStore` for session persistence and future migrations.
- Added explicit error taxonomy for provider, network, authentication, playback, media and configuration failures.
- Browse now exposes a compact Continue section when a resumable/current session exists.
- Added regression tests around state, events, source capabilities, session persistence and stop semantics.
- Kept database schema 5 and persistent user data unchanged; no destructive migration is required.
- Preserved 1.2.0 features: real Stop, NPLAY Radio, federated Quick Find, bookmarks, queue-after-context, Othala/Ingwaz and selectable CAVA styles.

# 1.2.0 — Architecture, control & discovery

- Added a real user-facing Stop (`z` / `:stop` / MPRIS Stop) that stops transport and clears Now Playing instead of leaving a paused session behind.
- Split cross-source search and NPLAY Radio into dedicated service modules; App now delegates orchestration instead of owning every concern directly. This is the first behavior-preserving step away from the historical monolith.
- Universal Quick Find now queries connected remote providers concurrently and publishes results progressively; a slow provider no longer serially blocks the others.
- Added NPLAY Radio: build a provider-neutral discovery mix from a selected/current track using enabled Local, Navidrome and Spotify sources while avoiding duplicate identities and immediate artist repetition.
- Added long-form bookmarks with additive SQLite schema 5. Bookmarks persist track/episode + exact position and resume from that position.
- Added Othala and Ingwaz themes with deterministic xterm-256 palettes and portable fallbacks.
- Added selectable CAVA rendering styles: Classic (unchanged default), Gradient, Blocks and Dots. Styles are theme-aware and do not restart playback.
- Added CAVA style to Settings → Appearance and `C` as a quick cycle key.
- Preserved the verified Spotify 1.1.x state machine, 1.1.7 live-radio semantics, Local/Navidrome random tools, database contents and XDG configuration.
- Bandcamp and Spotify audiobooks intentionally remain out of scope for this release.

# 1.1.8 — Local crash fix & Random Play

- Fixed a SQLite syntax regression that crashed Local Music → All Tracks.
- Added Random 10, Random 50 and Random 100 songs to Local Music and Navidrome.
- Added artist-search shuffle: choose an artist and shuffle all indexed/server tracks by that artist.
- Added Random Artist: choose an artist at random and show that artist's catalogue in album/track order.
- Preserved the 1.1.7 live-radio model and all 1.1.x Spotify state fixes.
- Added regression smoke coverage for Local Music database queries and random helpers.

# 1.1.7 — Live Radio Polish

- Live radio is now a station, never a playback context: P1 no longer shows P2 as Up Next.
- SR Now Playing is programme-first and can show current programme times plus the next programme on the same channel when SR provides schedule data.
- ReplayGain, gapless, track counters and music Up Next are hidden for live streams.
- SR programme refresh is silent in normal UI; live status remains user-oriented.
- Custom radio uses the same LIVE model and polls mpv/ICY metadata for current artist/title when available.
- MPRIS no longer exposes a fake duration or seek capability for live radio and does not advertise station-list Next.
- Radio selection no longer creates a playlist context from neighboring stations.
- No Spotify, database, library or persistent-data changes.

# 1.1.6 — Light-theme contrast polish

- Satie now uses a darker aged-paper field with near-black graphite text, stronger secondary text and restrained sepia accents.
- C. Larsson now uses a darker linen/ochre Sundborn-inspired field instead of the bright lemon cast, retaining forest green, olive and restrained falun red.
- Built-in non-native themes no longer rely on terminal `A_DIM` for secondary information. They use their explicit semantic muted colour, fixing washed-out metadata, Up Next, footer/help text and timing information.
- Hackerman and Commodore 64 benefit from the same deterministic muted-text rendering; Niru Noir and Omarchy keep terminal-native dim behaviour.
- Fixed the Now Playing header version display to use the package version dynamically instead of a stale hard-coded `1.1.3`.
- No playback, Spotify, database, library or persistent-data changes from 1.1.5.

# 1.1.5 — Theme readability & retro palettes

- Reworked Satie for substantially stronger contrast: graphite typography on a restrained score-paper background with a warm brown accent.
- Reworked C. Larsson around Sundborn/home-watercolour tones: warm cream paper, deep green, olive and restrained falun-red accents. Removed the accidental pink cast caused by xterm-256 RGB rounding.
- Added Hackerman: a readable black/phosphor-green terminal theme with restrained accent use.
- Added Commodore 64: a readable C64-inspired deep-blue/light-blue palette without changing the terminal font or sacrificing artwork colour.
- Built-in themes now pin deliberate xterm-256 colour indices so Kitty/256-colour terminals render the intended palette instead of coarse RGB cube surprises.
- Added `:theme hackerman` and `:theme c64` aliases/completion; all themes remain available from the live Theme menu.
- Niru Noir behaviour is intentionally unchanged. No playback, Spotify, database, library or persistent-data changes.

# 1.1.4 — Spotify pending timeline & UI reconciliation polish

- Fixed Spotify pending playback position incorrectly falling back to the previous session position when the new track legitimately starts at `0.0`. Zero is now treated as a real position, not as a missing value.
- Pending Spotify playback now advances its timeline locally from the requested start position while the eventually-consistent Spotify Web API catches up.
- Stale progress from the previous Spotify resume session cannot drive the new track timeline.
- `syncing metadata…` is now a short transition hint only. Reconciliation continues silently in the background and remains fully logged; normal UI returns to `Playing · <track>` after the grace period.
- Spotify confirmation no longer exposes a technical `synced` status to the normal playback UI.
- No database, provider, authorization or persistent-data format changes.

# 1.1.3 — Spotify restart/resume state-machine fix

- Reworked Spotify startup around explicit `resume candidate`, `pending playback`, and `confirmed playback` semantics.
- A successful Spotify play command now commits the user's requested track as pending immediately; stale `/me/player` data can no longer flash the previous artwork/title back into Now Playing.
- Spotify Web API mismatch is treated as eventual consistency, never as a playback failure by itself.
- Added background reconciliation: stale observations are ignored until Spotify reports the requested track, then metadata/context are atomically confirmed and normal polling begins.
- An explicit new Spotify selection invalidates restored paused-session ownership before playback starts.
- `Spotify playback unavailable` is now reserved for real play/device/auth failures, not delayed Web API convergence.
- Expanded INFO diagnostics for pending commits, reconciliation observations, confirmations, and stale request termination.
- No database schema change; existing Spotify authorization, library, playlists, ratings, history and settings remain persistent.

# 1.1.2 — Spotify state ownership hotfix

- Fixed the reproduced Spotify → Spotify stale-context bug where Now Playing could show the newly requested track while Up Next/session state still belonged to a previous Spotify search/context.
- Added a Spotify track-generation token in addition to playback-generation ownership. A new Spotify play request immediately invalidates poll/start work belonging to the previous requested track.
- Spotify playback is now committed only after the Web API confirms the exact requested track ID (and local device when available). Eventual-consistency responses containing the previous track are waited out instead of being rendered or notified.
- Spotify discovery/search/top/recent result lists are no longer treated as native playback contexts. A directly selected result starts as a clean 1/1 context unless the track explicitly carries an album/playlist `context_uri`.
- Album/playlist context is frozen at request time and committed atomically with the confirmed current track. Async UI changes can no longer substitute a different context before Spotify startup completes.
- Native Spotify album/playlist advances keep their context metadata. A Spotify change outside the active owned context is accepted as an external change but resets NPLAY to a fresh single-track context instead of inheriting stale Up Next entries.
- Session state is saved only after the confirmed track and its matching context have been committed together.
- Added actionable INFO-level Spotify diagnostics for play request, confirmation observations, committed generation/context, external context resets and stale request rejection.
- Spotify OAuth/librespot persistent authorization, Local/Navidrome/SR/YouTube playback, SQLite schema 4 and user data are unchanged.

# 1.1.1 — Playback hardening & consistency

- mpv playback now waits for `file-loaded`; startup errors/timeouts are surfaced instead of silently committing a false Playing state.
- Added rotating NPLAY log plus mpv log under XDG state for actionable diagnostics.
- Previous uses a cross-source playback back stack; Spotify is no longer a special history island.
- Shuffle preserves original context, restores album order when disabled and Smart Shuffle uses source-aware identities.
- Listening statistics distinguish starts from substantial plays (>=30s or >=50%) and completed plays.
- One shared artwork cache instance is used by UI and notifications; runtime limit changes prune the same cache.
- MPRIS adds SetPosition and dynamic CanGoNext/CanGoPrevious.
- Local sorting and album grouping use album artist/year/disc/track metadata more consistently, improving compilations.
- Embedded artwork participates in cache pruning.

# 1.1.0 — Unified playback & stability

- Centralized stop/control semantics across mpv and Spotify; Sleep Timer and MPRIS Stop now work with both transports.
- Queue is NPLAY-owned across sources; cross-source Play Next/Queue no longer disappears into a separate Spotify queue.
- Spotify native auto-advance is reconciled with NPLAY Queue and sleep-at-track/context behavior.
- Playback handoff now prepares provider data before committing authoritative state, with rollback protection on failed starts.
- Cross-source handoff can preserve position into Spotify when track durations are compatible.
- MPRIS2 now emits PropertiesChanged and supports Play, Pause, Stop, Seek, volume, metadata and playback state updates.
- Listening telemetry stores actual elapsed listening time and completion separately from simple history starts.
- Ratings/history identities are source-qualified while legacy local records remain readable.
- Full Rescan uses an explicit force mode and no longer corrupts mtimes as a rescan marker.
- Local indexing schema 4 adds album artist, disc/track number, year, genre, duration, codec, sample rate, bit depth, channels and bitrate. Album order uses disc/track metadata.
- Unified artwork cache is shared by Kitty rendering and notifications, with configurable size, LRU pruning and cache clearing.
- SR live metadata refreshes continuously during playback and updates UI, MPRIS and notifications without restarting the stream.
- Command completion includes the 1.x commands; Track Info calls ratings NPLAY rating and exposes richer local technical metadata.
- Database migration is additive and creates `library.pre-1.1.0.db` before schema-4 migration.
- Lyrics remain intentionally out of scope.

# 1.0.1 — Playback state & desktop polish

- Fixed Spotify → Navidrome/local/YouTube handoff race: stale Spotify polling can no longer overwrite current track/artwork after another source takes ownership.
- Added generation-based authoritative playback session state shared by transport/UI integrations.
- Hardened Spotify/librespot credential reuse across code upgrades; persistent XDG cache/system-cache are both recognized.
- SR live notifications now become programme-first (`Ekonomiekot Extra` / `P1 · Sveriges Radio`) and refresh when programme metadata arrives.
- Desktop track notifications keep replacement semantics instead of intentionally stacking rapid track changes.
- Fixed Kitty artwork placement off-by-one so artwork and metadata begin on the same terminal row/column grid.
- Now Playing says `LIBRESPOT` instead of ambiguous `LOCAL` for Spotify's local engine.
- Playback context and Up Next labels are cleaner and de-duplicate common filename/tag noise.
- Cross-source Quick Find matches retain their alternatives and expose `Switch Source`; seekable handoffs continue near the current position.
- Configuration permissions are hardened to 0600 on save.
- No lyrics feature added.

# 1.0.0 — Integrated Linux music player

NPLAY 1.1.1 promotes the 0.9.x line to the first stable release. It preserves the verified Local, Navidrome, Spotify, Sveriges Radio, YouTube, CAVA, artwork, notification and large-library architecture and adds the missing player fundamentals around it.

- Optional MPRIS2 service (`org.mpris.MediaPlayer2.nplay`) for Linux media keys, `playerctl`, desktop metadata/artwork and play/pause/next/previous. NPLAY remains fully usable when D-Bus bindings are unavailable.
- Queue workflow completed: Play Next, append, reorder, remove, clear and save the current queue as a persistent local cross-source playlist.
- Local artist/album browsing remains first-class and album playback now preserves file/track order rather than alphabetizing song titles.
- Track information now includes file path, NPLAY rating, source availability and play count where known.
- Local 0–5 ratings, stored only in NPLAY's SQLite database; source files are never rewritten.
- Listening statistics are private/local and expose seven-day plays, top artists and source usage.
- Smart playlists: Recently Added, Most Played, Never Played, Unplayed Albums, Highly Rated and Random 50.
- Discoveries: save current radio metadata for later lookup without recording or copying the stream.
- Universal Quick Find detects exact artist/title matches across Local, Navidrome, Spotify and YouTube and surfaces a preferred-source match while retaining the provider-specific results below it.
- Incremental `Scan Changes` remains the default large-library operation; `Full Rescan` explicitly forces metadata re-reading. Offline-root retention and WAL/batched writes are preserved.
- Sleep timer commands: `:sleep MINUTES`, `:sleep track`, `:sleep album`, `:sleep off`.
- System notifications with artwork remain enabled by default and configurable.
- Lyrics are intentionally not included in 1.1.1.
- Additive DB schema migration to v3 adds ratings and discoveries without rebuilding or deleting the existing library, playlists, favorites or history.

# 0.9.4 — Desktop track notifications

- Adds Linux desktop Now Playing notifications through the freedesktop notification stack (`notify-send`).
- Track notifications are enabled by default and can be disabled under Settings → Playback.
- Artwork is enabled by default and reuses NPLAY artwork/cache semantics; missing artwork degrades cleanly to text.
- Notifications fire on actual track changes across Local, Navidrome, Spotify, YouTube and podcast playback, including Spotify native album/playlist continuation.
- Pause/resume, seek, volume changes and repeated Spotify polling do not generate duplicate notifications.
- Adds a Test Notification action and diagnostics/capability reporting.
- `notify-send` remains an optional desktop integration; NPLAY playback never depends on a notification daemon.
- Existing 0.9.3 YouTube, Spotify, large-library/SQLite and responsive artwork behaviour is preserved.

# 0.9.3 — Startup hotfix & compact artwork

- Fixed Debian/portable startup regression in 0.9.2: the YouTube provider now imports `os` before checking executable permissions for the preferred yt-dlp binary.
- Added an executable smoke test for the YouTube provider to catch runtime import/name errors that bytecode compilation alone cannot detect.
- Now Playing artwork now scales down on Kitty terminals instead of disappearing below 70 columns / 20 rows; it remains visible down to a practical 42×16 terminal.
- Browse/list artwork previews now scale down and can remain visible from roughly 76×17 when enough text space remains.
- Compact geometry reserves text and footer space so artwork never wins over transport usability.
- YouTube diagnostics use NPLAY's actually selected yt-dlp binary/version.
- No Spotify, Navidrome, SR, local-library, SQLite, playlists or persistent-data behaviour was intentionally changed.

# 0.9.2 — YouTube playback portability

- YouTube playback now hands the canonical YouTube webpage to mpv and explicitly points mpv's ytdl hook at the yt-dlp binary selected by NPLAY. This matches the verified Debian playback path and avoids fragile bare stream URLs.
- NPLAY prefers an executable `~/.local/bin/yt-dlp` over an older distribution copy in `/bin` or `/usr/bin`, while retaining normal PATH discovery for Arch/Omarchy and other systems.
- YouTube search and fallback resolving use the same selected yt-dlp binary.
- `nplay --doctor` reports the actual yt-dlp version and path.
- No Spotify, Navidrome, SR, local-library, SQLite or playback-control behaviour was intentionally changed.

# NPLAY 0.9.2

## 0.9.2 — Large library & SQLite robustness

- SQLite WAL mode, 10 s busy timeout and bounded write retry.
- Long recursive scans commit in short batches instead of holding a database write lock for the whole library.
- Playback checkpoints are best-effort and can never crash curses because a scan is writing.
- Large-library scan progress is reported while playback remains available.
- Configured root symlinks are resolved and followed; nested symlink traversal stays disabled by default to avoid loops and duplicate libraries.
- Offline/missing library roots retain indexed tracks and never trigger mass deletion.
- Canonical paths prevent duplicate indexing through alternate symlink paths.
- Exclusions support `music_excludes` (colon separated); `Reaper-projects` is the safe default.
- Built-in exclusions cover common VCS/cache/trash directories.

# NPLAY 0.9.2

## 0.9.2 — Spotify session, continuity & visualization

- Spotify local Connect device IDs are runtime-only and rediscovered after every engine/session start.
- Stale `Device not found` controls automatically rebind to the current NPLAY librespot receiver.
- Space now performs a true Spotify pause/resume without resending the track URI; paused position is preserved.
- Recovery resume can reconstruct the current track and seek back to the saved position if Spotify lost the session.
- Spotify album and playlist tracks carry their native context URI, so Spotify advances automatically in album/playlist order when a track ends.
- Full Spotify playlists are paged into NPLAY (up to 500 accessible tracks) instead of silently stopping at the first API page.
- NPLAY playback context follows Spotify native track changes so Up Next and context position remain synchronized.
- CAVA visualization is enabled for local Spotify playback. It observes the normal system/PulseAudio-compatible output used by librespot; Spotify audio is not routed through mpv or modified.
- Spotify Now Playing clearly shows PAUSED versus local bitrate.
- Existing Local, Navidrome, SR, YouTube, mpv, artwork, queue and persistent data paths are preserved.

# NPLAY 0.9.2

- Spotify transport hardening: successful HTTP 204/empty responses are handled without JSON decoding errors.
- Local librespot authorization is persistent: browser OAuth is requested only when reusable local credentials are missing. Upgrades preserve XDG Spotify credentials.
- Spotify search ranking favors exact/token matches and suppresses unrelated artist hits.
- Grouped Spotify search uses fair-share sections with Show all actions so tracks are not starved by artists/albums.
- Spotify Now Playing metadata is cleaner (`SPOTIFY · LOCAL · 320 KBPS`); development placeholder text removed.
- Existing Local, Navidrome, SR, YouTube, mpv, playlists and CAVA behavior preserved.

# NPLAY 0.9.2

## 0.9.2 — Local Spotify playback

- Added optional NPLAY-managed librespot playback backend.
- Spotify now defaults to **This computer** instead of requiring another Spotify client.
- First local start performs librespot OAuth when credentials are not cached; later starts are headless.
- Local receiver uses 320 kbps, a private XDG cache and the PulseAudio backend (PipeWire-compatible).
- Spotify → Local playback exposes mode selection, engine start/stop and diagnostics.
- External Spotify Connect remains available as an optional playback target.
- Playback is only committed in NPLAY after the local receiver appears and Spotify accepts the track.
- NPLAY owns and terminates the local engine on exit.
- Installer detects a distro-provided librespot package without breaking installation on repositories where it is unavailable.
- Existing Local, Navidrome, SR, YouTube, playlists, mpv, artwork and CAVA paths are preserved.

# NPLAY 0.7.1

- Spotify playback now requires and resolves a real Spotify Connect device before NPLAY changes playback state.
- Failed Spotify starts no longer stop mpv or falsely show the selected Spotify track as playing.
- Spotify Devices now supports active/preferred device state, refresh and Web Player launch.
- Spotify album tracks retain album artwork and album name.
- Spotify search results are grouped by artists, albums, tracks and playlists.
- Removed subscription detection via `/me.product`, which Spotify removed from Development Mode responses in 2026. Premium is enforced by Spotify's Player API.

# Changelog

## 0.6.1

- Fixed live playback time/progress in Browse and every non-Now-Playing view via a footer-only transport refresh.
- Added publication metadata for YouTube and Sveriges Radio when exposed by provider responses.
- SR episode/program episode views prefer newest-first ordering.
- Added `S` date sort cycle: Relevance / Newest / Oldest.
- Added `Ctrl+P` Universal Quick Find with source-grouped results.
- Changed `/` to instant in-view filtering for long album, artist, programme and search lists.
- Added result counts and responsive title/creator/date rendering.
- Preserved the established playback engine, normalization, CAVA rectangle renderer, artwork lifecycle, playlists, database and upgrade-safe XDG state.

## 0.6.1 — transport telemetry regression fix

- Fixed Now Playing progress position and elapsed time becoming visually frozen during active playback.
- Dynamic transport telemetry now invalidates Now Playing at a controlled 5 Hz cadence when values change.
- CAVA keeps its separate 30 fps rectangle-only rendering path, preserving the anti-flicker fix from 0.5.1.
- Pause naturally freezes the timeline; resume/playback continues updating it without redrawing artwork unnecessarily.
- No database, configuration or persistent-state migration is required; upgrades preserve the existing library, playlists, favorites, history and session state.

## 0.5.1 — playback quality

- ReplayGain normalization enabled by default; no audio files are modified.
- Auto/Track/Album normalization modes, 0 dB preamp and clipping protection.
- Gapless playback option added and deliberately disabled by default.
- Repeat Off/Track/Context.
- Shuffle Off/Shuffle/Smart; Smart mode avoids recent tracks and immediate same-artist runs where possible.
- Compact Up Next information in Now Playing.
- Active playback badges in Now Playing.
- Playback controls exposed in Settings, commands, Help and documentation.


## 0.4.3 — persistence & local-library polish

- Fixed restart/resume semantics. A restored track is now a **resume candidate**, not falsely treated as actively playing.
- `Space` or `Enter` on Now Playing resumes the restored track when mpv has no active media loaded.
- Playback position, volume, queue, playback context and context index are persisted. NPLAY never autoplays on startup.
- Navidrome session state no longer persists authenticated stream/cover URLs. URLs are regenerated from the current configuration when playback resumes.
- Added SQLite schema versioning (`user_version=2`) and an additive migration for local-library `added` timestamps.
- Before the 0.4.3 schema migration, NPLAY creates `library.pre-0.4.3.db` once as a safety backup.
- Existing playlists, playlist items, favorites, history, radio stations and indexed tracks are preserved.
- Local Music now has real Recently Added, Random Album and local Search in addition to tracks/artists/albums/folders/random tracks.
- Local library refresh runs in the background on startup by default. It is incremental: unchanged files do not have their metadata reparsed.
- Added Settings → Library → Auto Refresh. Manual `u` scan remains available.
- Local scans remain recursive across every configured music root.
- `nplay --doctor` reports the local database schema version.

## 0.4.2

- Added live source management and a clearer Settings structure.
- Navidrome, Sveriges Radio, YouTube and custom radio can be enabled/disabled without deleting configuration.
- Improved Browse grouping, Quick Play wording and diagnostics.
- Preserves configuration, database, playlists, favorites, history and session state across upgrades.

## 0.4.1

- Restored Niru Noir to terminal-native foreground/background behavior for good contrast on dark Omarchy themes.
- Selection uses reverse video and artwork remains in original colours.

## 0.4.0

- Added live themes: Niru Noir, Satie, C. Larsson and Omarchy-follow mode.
- Added responsive full-width visualizer, Local Music artist/album/folder browsing and contextual footer hints.

## 0.5.1 — interaction polish

- Fixed intermittent visualizer tearing by isolating CAVA animation redraws to its owned rectangle instead of erasing the complete curses screen at 30 fps.
- Command mode can now always be cancelled with Esc without executing a command.
- Added Tab completion and Up/Down command history to `:` command mode, with inline suggestions.
- Added direct `:local`, `:queue`, and `:help` commands and clearer unknown-command feedback.
- Navidrome resume artwork now persists by stable coverArt identity rather than authentication-bearing URLs.
- Artwork cache keys for Navidrome ignore changing authentication salt/token values, making cached covers reusable across sessions.
- Existing 0.5.0 sessions without a stored coverArt id are hydrated safely in the background after startup.
- Kept the distinction between stopped/resumable and actively playing state; startup never autoplays.

## 0.6.1 — navigation & discovery polish

- Browse and Quick Find section headings are structural and no longer receive keyboard focus.
- Home/End and PageUp/PageDown navigation added for long lists.
- YouTube search adds lightweight local token-aware reranking while retaining original provider relevance as a tie-breaker.
- Universal Quick Find now publishes results progressively: local results immediately, then Navidrome, SR and YouTube as each source completes.
- `.` opens a context-aware Actions menu for the selected or currently playing item.
- Navidrome track actions can jump directly to the corresponding artist or album.
- Help/footer documentation updated for the new interaction model.

## 0.7.1 — Spotify Preview

- Added Spotify as a fully optional source; disabled by default so existing installations are unchanged.
- Added Authorization Code with PKCE using a local loopback callback; no Spotify password or client secret is stored by NPLAY.
- Added Spotify search across artists, albums, tracks and playlists.
- Added personal Spotify playlists, recently played, top tracks and top artists.
- Added Spotify Connect device discovery/selection and remote playback controls: play/pause, previous/next, seek and volume.
- Added Spotify items to Universal Quick Find without delaying local/Navidrome results.
- Added Spotify context actions for Save to Spotify Library and Add to Spotify Playlist.
- Spotify tracks can still be saved in NPLAY cross-source playlists.
- Spotify queue actions use Spotify's own playback queue when the selected item is from Spotify.
- Spotify playback is deliberately separate from mpv, ReplayGain and gapless processing; Spotify content is not extracted or modified.
- CAVA visualization is disabled during Spotify playback; artwork and transport remain available.
- Added Spotify state to diagnostics and source settings.
- Existing Local, Navidrome, SR, YouTube, queue, playlist, artwork, CAVA and playback paths are otherwise preserved.
