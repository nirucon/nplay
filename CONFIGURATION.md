# NPLAY configuration

NPLAY stores normal configuration in `~/.config/nplay/config.ini` and Navidrome credentials in `~/.config/nplay/secrets.ini` with mode `0600`. Existing files are preserved by upgrades.

## Sources

All source switches default to enabled. Change them live in **Browse → Settings → Sources**.

- `navidrome_enabled = true` — show/use Navidrome. Turning it off does **not** delete server credentials.
- `sr_enabled = true` — show/use Sveriges Radio live, programmes and episodes.
- `youtube_enabled = true` — show/use YouTube audio via yt-dlp.
- `custom_radio_enabled = true` — show/use user-defined radio streams.

Disabled sources disappear from Browse and are excluded from global Quick Play/Search.

## Local music

`music_dirs` defaults to `~/Music`. Multiple roots are separated with `:` on Linux. Scanning is recursive, ignores hidden directories, reads common audio tags, detects common folder-cover names and extracts embedded artwork without modifying the audio file.

Change roots in **Settings → Library → Music folders**, then rescan with `u` or **Rescan library**.

## Appearance

`theme = niru-noir` is the default. Niru Noir follows the terminal foreground/background instead of painting an opaque background. `t` changes theme live. Other built-ins are Satie, C. Larsson, Hackerman, Commodore 64 and Omarchy-follow mode.

`now_playing_view` can be `normal`, `artwork` or `visualizer`. `kitty_artwork = true` enables Kitty graphics when supported. Other terminals use the text/media fallback.

`icons` picks the status marks of the terminal UI (the playing and live marks, the radio song, the chosen theme and visualizer style, the statistics period and the Spotify devices). `auto` (default) uses the Nirufont icons when fontconfig has Nirufont Mono (NIRUX installs it) and NPLAY is not running over SSH, `nirufont` always uses them and `unicode` keeps the plain marks (▶ ● ♪ ✓ ◆) that were used before and stay the fallback. A terminal cannot tell NPLAY which font it draws with: choose `unicode` if the terminal shows boxes. Each mark keeps its width either way. The rating stars and the progress bar stay plain Unicode.

## Local library persistence

`music_dirs` is a colon-separated list of roots and defaults to `~/Music`. Scans recurse into subdirectories. `auto_library_refresh = true` performs an incremental background refresh at startup; unchanged files are skipped using their modification time.

The local index, playlists, favorites, history, resume positions and custom radio stations are stored in the XDG data directory (`~/.local/share/nplay/library.db` by default). Application upgrades must not replace this database.

NPLAY 0.4.3 introduces database schema version 2. The migration is additive and creates a one-time `library.pre-0.4.3.db` safety copy before altering an older tracks table.

## Session state

The XDG state directory stores the current resume candidate, playback position, volume, queue and playback context. NPLAY does not autoplay on startup. Navidrome authenticated media URLs are not written into new session state; they are regenerated when needed.


## Playback quality (0.5.1)

NPLAY enables ReplayGain-based volume normalization by default. Audio files/streams are never modified. `normalization_mode = auto` uses album gain when the active playback context is a single album and track gain for mixed contexts, random play and playlists. If ReplayGain metadata is absent, mpv leaves the programme level unchanged. Peak protection is enabled by default and preamp defaults to 0 dB.

```ini
normalization = true
normalization_mode = auto
replaygain_preamp = 0
replaygain_clip = true
gapless = false
shuffle_mode = off
repeat_mode = off
```

Gapless is deliberately **off by default**. Enabling it passes mpv's gapless audio mode to playback. It is most useful for local/Navidrome albums; remote-provider latency can still affect transitions because the next remote item may need resolving.

Shuffle modes are Off, Shuffle and Smart. Smart Shuffle uses recent history and artist separation to reduce immediate repeats. Repeat modes are Off, Track and Context. Settings are available live under **Settings → Playback**.


## Discovery / sorting

`youtube_sort` defaults to `relevance`. Supported runtime sort modes for dated result lists are `relevance`, `newest`, and `oldest`; use `S` to cycle without another network request.

## Spotify (optional, Premium)

Spotify is disabled by default. NPLAY uses Spotify's official Web API and Spotify Connect. It does not extract Spotify audio and does not require a client secret.

1. Create an app in the Spotify Developer Dashboard and enable Web API.
2. Add this exact Redirect URI to the app: `http://127.0.0.1:43821/callback`
3. In NPLAY open `Settings → Sources`, enable Spotify, then choose `Configure Spotify`.
4. Paste the app's **Client ID**. NPLAY opens the browser for authorization and receives the callback on the loopback interface only.
5. Open Spotify on at least one device. `Spotify → Devices` can select an available Spotify Connect target.

The Client ID is stored in `config.ini`. OAuth access/refresh tokens are stored in `secrets.ini`, which NPLAY writes with mode `0600`. NPLAY never asks for or stores your Spotify password or a Spotify client secret.

Relevant config keys:

```ini
[general]
spotify_enabled = false
spotify_client_id =
spotify_playback = local
spotify_local_engine = auto
spotify_local_name = NPLAY
spotify_local_name_host = true
spotify_local_backend = pulseaudio
spotify_local_bitrate = 320
spotify_local_volume = 70
spotify_local_sleep_after = 10
spotify_local_output_buffer = 40
spotify_normalization_pregain = 0
```

`spotify_local_name` is the Spotify Connect name of the local receiver. With
`spotify_local_name_host = true` (default, since 2.2.0) the machine's host
name is added (`NPLAY othala`), so every machine is its own device: two
machines never share one device id, a handoff can move playback between
them, and the Spotify app lists them apart. `false` uses the name alone.

Spotify volume normalization follows the same `normalization` switch as
local files (default on): `normalization_mode = auto` uses album gain while
an album plays in order and track gain for playlists, shuffle and radio;
`track` and `album` force one. `spotify_normalization_pregain` (-10 to 10 dB,
default 0) adds to Spotify's gain. NIRUSPOT caps each track's gain by its
peak, so a loud master is never pushed into clipping. librespot gets the same
flags.

`spotify_local_sleep_after` (minutes, default 10, `0` = never) lets NIRUSPOT
sleep after that long without playback: it leaves Spotify and closes its
connection, so it uses no network and no wakeups. NPLAY wakes it when you
press play (about a second to reconnect, then playback goes on where it
was). While it sleeps the device is not in other Spotify apps' device lists;
use `0` if you want to start playback on it from a phone at any time.
NIRUSPOT also closes the audio output while paused, so the sound card can
suspend.

With NIRUSPOT 0.3.0 or newer NPLAY reads the position from the receiver
itself while it is the active Spotify device: what you hear, corrected for
the sound server's buffer, also right after a seek, a pause, a resume or a
new track (NIRUSPOT's docs/STATUS.md). The Web API's position, which lags and
jumps with every poll, is used only for other devices (a phone, a speaker)
and for older receivers. A pause or a resume on the receiver also shows at
once instead of at the next poll. `spotify_local_output_buffer` (ms, default
40, 10 to 500; 0 = the sound server's default) is NIRUSPOT's output buffer:
raise it only if Spotify crackles on a very busy machine.

`spotify_playback` accepts:

- `local`: NPLAY manages a local receiver, NIRUSPOT (`niruspot`) or `librespot`, which plays through PulseAudio/PipeWire (NIRUSPOT falls back to ALSA).
- `connect` — use an external Spotify Connect device such as a phone, speaker, browser player or an independently managed `go-librespot` daemon.

`spotify_local_engine` chooses that receiver: `auto` (default) prefers `niruspot` and falls back to `librespot`; `niruspot` or `librespot` use only that one; a path names a binary. Both take the same flags and share the credentials, so switching needs no new authorization.

If `local` is selected but no engine is installed, NPLAY tries an available external Connect device for that playback request without rewriting the saved preference. If no external device exists either, the error explains both options. `go-librespot` is an external Connect receiver, not a replacement for NPLAY's managed Local Playback engine, and does not require Rust tooling when a prebuilt binary is available.

Spotify Development Mode has account/app limits controlled by Spotify. A Premium account is required. If Spotify changes API availability or scopes, NPLAY reports the provider error without affecting Local/Navidrome/SR/YouTube.


## Spotify local authorization persistence (1.1.3)
Local engine authorization is a one-time step under normal operation: the engine stores Spotify's reusable login (not a short-lived token) in `~/.local/share/nplay/spotify-local/system-cache/credentials.json` (0600) and reuses it at every start, so reboots, suspend, network loss and updates of NPLAY, NIRUSPOT or NIRUX need no new sign-in. `nplay --doctor` shows whether it is stored (never its content). Credentials are stored in NPLAY's persistent XDG data directory and are reused across NPLAY restarts and code upgrades. Reauthorization is only expected if credentials are removed/revoked, Spotify invalidates them, or the user explicitly disconnects/resets Spotify.

Since 1.8.1 NPLAY checks for the engine's cached `credentials.json` before starting the local receiver. Without it, local playback fails immediately with "Local Spotify playback is not authorized yet · choose Spotify → Local playback → AUTHORIZE" (in NIRUAMP: Settings → Sources → Spotify → AUTHORIZE LOCAL). REAUTHORIZE keeps the previous credentials if the new authorization fails. The receiver is shared between a terminal NPLAY and the NPLAY service and always stops with the NPLAY process that started it; see ARCHITECTURE.md, "Local receiver lifecycle and ownership".


## One Spotify login for all your machines (2.2.0)

Authorize local playback on one machine, then copy that login to your other
machines instead of authorizing on each:

```sh
nplay --share-spotify-login void3 niruxwork     # over SSH, as you
nplay --share-spotify-login --force void3       # replace void3's own login
nplay --unshare-spotify-login void3             # remove it there again
```

The login (`system-cache/credentials.json`) is as sensitive as your Spotify
password, so NPLAY treats it that way: it is only copied when you run the
command, only to the hosts you name, and only inside SSH (BatchMode, no agent
or port forwarding), on standard input, never in process arguments, logs or a
temporary file here. On the target it is written with mode 0600 into a
private folder and kept only after NIRUSPOT signed in with it under that
machine's own device id (`niruspot --check-login`); if Spotify refuses it
there, it is deleted again and NPLAY says so. A machine that already has its
own login keeps it unless you add `--force` (the old one stays beside it as
`credentials.json.before-share`). NIRUSPOT must be installed on the target
(`nirux update` installs it with NPLAY). `nirux sync` and NIRUX snapshots
never copy it; a NIRUX backup of the whole home folder holds it only inside
its age-encrypted copy.

To invalidate every copy at once, also on a machine you cannot reach: on
Spotify's account page choose **Sign out everywhere** (and change your
password if a machine was lost or stolen); then AUTHORIZE again on one
machine and share anew.

## Spotify and session handoff (2.2.0)

`nirux handoff HOST` moves Spotify playback with Spotify Connect: the target
wakes its own local receiver and transfers the live Spotify session to it,
mid-track, without starting the track again, so there is no gap beyond
Spotify's own switch. The source then shows the track paused and sends no
pause of its own (that would stop the music on the target). When Spotify is
not on the handed-over track, or the target's device does not show up or the
transfer is not confirmed within 4 seconds, the target starts the track at
the handed-over second instead, as for local files; if the target does not
take over within 10 seconds, the source pauses as before. Both machines need
Spotify set up in NPLAY (Web API) and local playback authorized
(`--share-spotify-login` helps).

## Large local libraries (1.1.3)

`music_dirs` may point directly at a symlinked library root such as `~/Music/mp3`; NPLAY resolves and follows that configured root. Nested symlink directories are not followed by default, preventing loops and accidental traversal of unrelated disks.

`music_excludes` is a colon-separated set of names/globs ignored by the scanner. The default includes `Reaper-projects`. Example: `Reaper-projects:stems:exports`.

`library_scan_batch` defaults to `250`. Scans write metadata in short WAL transactions so playback state, history and playlists remain responsive even with very large libraries. Missing/offline roots are retained in the index rather than interpreted as deleted media.

## Music from a NIRUX media server (2.5.0)

NIRUX can mount a home server's music read-only (NFSv4 automount) and describes it in `~/.config/nirux/media.toml`:

```toml
[media]
server = "nifelheim"        # empty or missing: off
mount = "/mnt/nifelheim"    # optional
music = ["music", "mp3"]    # optional, folders below the mount; default ["music"]
```

With `nirux_media = auto` (the default) NPLAY adds `<mount>/<entry>` for every `music` entry to the library roots, after `music_dirs`. A folder that `music_dirs` already lists (or a folder below a listed root) is not added twice. Without `mount` the mount point is `/mnt/` plus the server's first DNS label (`nifelheim.example.net` gives `/mnt/nifelheim`), or `/mnt/media` when the server is an IP address. `nirux_media = off` ignores the file.

A root is **offline** when it does not resolve, cannot be listed, or is empty while the index holds tracks below it (an unmounted mount point, a failed automount). A network error (EIO, ETIMEDOUT, ESTALE, ENODEV, EHOSTUNREACH and similar) anywhere below a root makes the whole root offline for that scan. Offline roots keep all their tracks; the scan report names them (for example "music on nifelheim offline (tracks kept)") and the next scan picks them up again. A folder that cannot be listed for another reason (permissions) keeps its tracks too: only files that a complete listing no longer shows are removed.

Tracks on an offline root stay in every view. Views do not touch their files (no cover lookups), and playing one says "music on nifelheim is offline" at once instead of waiting on the mount. NPLAY checks a root at most every 30 seconds and waits under a second for an answer; a server that does not answer counts as offline until it does. On a network root, cover lookups of one view stop after half a second, and a file known to have no embedded picture is not read again until it changes.

## Desktop track notifications (1.1.3)

Linux desktop notifications are enabled by default. `track_notifications = false` disables them and `notification_artwork = false` keeps text notifications while suppressing cover art. NPLAY uses the freedesktop notification stack through `notify-send`; playback remains fully functional if no notification daemon is available. Configure or test this under Settings → Playback.

## NPLAY 1.0 settings

`mpris_enabled=true` enables the optional Linux MPRIS2 service. If no D-Bus session is available NPLAY starts normally and Diagnostics reports MPRIS as unavailable.

`preferred_source=local` controls which source is surfaced first when Universal Quick Find identifies the same artist/title across multiple providers. Provider-specific results are always retained.
