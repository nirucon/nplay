# NPLAY 2.0.0: installation

NPLAY is a custom application made for Nicklas Rudolfsson, but is fully functional for other users.

## Supported clean-install targets

- Arch Linux
- Omarchy and Arch-derived systems
- Debian
- Ubuntu and Debian-derived systems

Run, from a checkout or an extracted release:

```sh
./install.sh            # downloads the prebuilt static binary and verifies its SHA-256
./install.sh --build    # or: build from the checkout with cargo
```

The installer detects `pacman`, `xbps-install` or `apt`, shows missing dependencies, asks before using `sudo`, and installs the required/recommended runtime packages when available. Core playback requires mpv; NPLAY itself is one static binary with tags, artwork, MPRIS and HTTPS built in. CAVA enables visualization, yt-dlp enables YouTube audio and notify-send desktop notifications.

The installer replaces the binary atomically. Existing configuration, secrets, local library database, playlists, favorites, history and state under XDG config/data/state directories are not replaced.

## Upgrading from NPLAY 1.x (Python)

NPLAY 2.0.0 opens every 1.x file unchanged: `library.db` (same schema), `statistics.sqlite3`, `session.json`, `config.ini`, `secrets.ini`, the librespot credentials and the artwork cache. The installer backs these up to `~/.local/state/nplay/upgrades/TIMESTAMP/`, removes the 1.x program code in `~/.local/lib/nplay` and its launcher script, and stops a running 1.x control service (SIGTERM, which saves the session) so that NIRUAMP starts the new one. A terminal NPLAY 1.x that is still open keeps playing until you quit it. Python, Mutagen and the Python D-Bus bindings are no longer needed.

Local Spotify playback uses NIRUSPOT (`niruspot`), which the installer downloads beside `nplay` (pinned version, SHA-256 checked; `--no-niruspot` skips it) and NIRUX installs with NPLAY. A distribution `librespot` works too and is used when NIRUSPOT is absent. Without either, Spotify can use an external Spotify Connect device, including a separately managed `go-librespot` receiver.

After installation:

```sh
nplay --doctor
nplay
```

Kitty is not required. In kitty and NIRUTERM, NPLAY draws image artwork itself with the kitty graphics protocol. In other terminals the application remains usable and substitutes a compact source placeholder instead of leaving broken image space.

## Upgrade data safety

The installer replaces only the application code. Configuration, XDG state and `library.db` are preserved. This includes indexed Local Music, playlists, favorites, history and custom radio stations. The existing additive database migrations remain available when upgrading from older schemas; this UI-only release does not change the database schema.


## Privacy of logs and runtime files (1.8.0)

NPLAY 1.8.0 keeps credentials out of process arguments and logs. mpv receives
media URLs over its private IPC socket instead of on its command line, every
log line and mpv's own log are redacted (`t`, `s`, `p`, `token`, `apiKey`,
`access_token` query values and the Subsonic user name are removed and replaced by `auth=REDACTED`), log files are created `0600`
and the state directory `0700`. On the first start after the upgrade (and at
every later start, idempotently) NPLAY redacts existing `nplay.log`, its
rotations and `mpv.log` in place; no unredacted copy is kept. The mpv IPC
socket and the CAVA config live in `$XDG_RUNTIME_DIR/nplay` (`0700`) instead
of `/tmp`, and leftover `/tmp/nplay-cava-*.conf` files are removed.
`nplay --doctor` reports each of these as `privacy … OK|WARN` with a one-line fix.

A Subsonic token that was written to an older log can be replayed until the
Navidrome password changes. If such logs were ever copied elsewhere, change the
Navidrome password.

## Spotify local authorization persistence (1.1.3)
Local engine authorization is a one-time step under normal operation. Credentials are stored in NPLAY's persistent XDG data directory and are reused across NPLAY restarts and code upgrades. Reauthorization is only expected if credentials are removed/revoked, Spotify invalidates them, or the user explicitly disconnects/resets Spotify.

Upgrading from 1.8.0 or older: a librespot receiver that an older NPLAY left running (it kept playing after NPLAY quit) is stopped automatically the next time NPLAY starts local Spotify playback; `nplay --doctor` lists any such orphan.
