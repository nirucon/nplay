//! `nplay --share-spotify-login HOST...`: sign in once, play on all your own
//! machines. Copies the local receiver's reusable Spotify login
//! (`system-cache/credentials.json`) to other machines over SSH, and
//! `--unshare-spotify-login HOST...` removes it there again.
//!
//! The login is as sensitive as a password, so:
//! - nothing happens unless you run the command, and only for the hosts you
//!   name (no "all", no automatic sync, never part of a backup);
//! - it travels only inside SSH (BatchMode, no agent or port forwarding),
//!   on stdin: never in argv, the environment, a log or a temporary file on
//!   this machine;
//! - on the target it is written with umask 077 (file 0600, folders 0700)
//!   into a private check folder first, and only installed after
//!   `niruspot --check-login` signed in with it under that machine's own
//!   device id. A login Spotify refuses there is deleted again, so a shared
//!   login that does not work across devices is never left behind;
//! - a target that already has its own login keeps it unless `--force`
//!   (then the old one stays beside it as `credentials.json.before-share`).
//!
//! To invalidate every copy: Spotify account page → "Sign out everywhere"
//! (and change the password if a machine was lost), then AUTHORIZE again on
//! one machine and share anew.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// What the remote script reports through its exit status.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Shared,
    Removed,
    /// The target has its own login (share without `--force`).
    Exists,
    /// Spotify could not be reached from the target: nothing installed.
    Unchecked,
    /// NIRUSPOT is not installed on the target: nothing written.
    NoReceiver,
    /// Spotify refused the login on the target's device id: deleted again.
    Refused,
    /// SSH or the script failed.
    Failed(String),
}

impl Outcome {
    pub fn ok(&self) -> bool {
        matches!(self, Outcome::Shared | Outcome::Removed)
    }

    pub fn line(&self, host: &str) -> String {
        match self {
            Outcome::Shared => format!(
                "{host}: shared · Spotify accepted the login there (checked with its own device id)"
            ),
            Outcome::Removed => format!("{host}: login removed"),
            Outcome::Exists => format!(
                "{host}: already has its own Spotify login · kept (use --force to replace it)"
            ),
            Outcome::Unchecked => format!(
                "{host}: Spotify could not be reached from there to check the login · nothing installed, try again"
            ),
            Outcome::NoReceiver => format!(
                "{host}: NIRUSPOT is not installed there (nirux update installs it with NPLAY) · nothing written"
            ),
            Outcome::Refused => format!(
                "{host}: Spotify refused this login on that machine · deleted there again; AUTHORIZE on {host} instead"
            ),
            Outcome::Failed(e) => format!("{host}: failed · {e}"),
        }
    }
}

/// Host names as SSH takes them (`othala`, `niru@void3`, `100.1.2.3`); no
/// options, no shell characters.
pub fn valid_host(h: &str) -> bool {
    !h.is_empty()
        && !h.starts_with('-')
        && h.len() <= 253
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@' | ':'))
}

/// The remote side, run by `sh -c` (the login shell may be fish, so the
/// script has no single quotes). Reads the login from stdin.
pub fn share_script(force: bool) -> String {
    format!(
        "umask 077; FORCE={force}; \
d=\"${{XDG_DATA_HOME:-$HOME/.local/share}}/nplay/spotify-local\"; s=\"$d/system-cache\"; f=\"$s/credentials.json\"; \
if [ -s \"$f\" ] && [ \"$FORCE\" != 1 ]; then cat >/dev/null; exit 10; fi; \
PATH=\"$HOME/.local/bin:$PATH\"; \
if ! command -v niruspot >/dev/null 2>&1; then cat >/dev/null; exit 12; fi; \
mkdir -p \"$s\" && chmod 700 \"$d\" \"$s\" || exit 1; \
c=$(mktemp -d \"$s/.share-check.XXXXXX\") || exit 1; \
trap \"rm -rf \\\"$c\\\"\" EXIT; \
cat > \"$c/credentials.json\" && chmod 600 \"$c/credentials.json\" || exit 1; \
[ -s \"$c/credentials.json\" ] || exit 1; \
niruspot --system-cache \"$c\" --name \"NIRUSPOT check $(cat /proc/sys/kernel/hostname)\" --check-login --quiet >/dev/null 2>&1; rc=$?; \
if [ $rc = 3 ]; then exit 13; fi; if [ $rc != 0 ]; then exit 11; fi; \
if [ -s \"$f\" ]; then cp -p \"$f\" \"$s/credentials.json.before-share\"; fi; \
mv -f \"$c/credentials.json\" \"$f\" && chmod 600 \"$f\" || exit 1; \
exit 0",
        force = if force { 1 } else { 0 }
    )
}

pub fn unshare_script() -> String {
    "s=\"${XDG_DATA_HOME:-$HOME/.local/share}/nplay/spotify-local/system-cache\"; \
rm -f \"$s/credentials.json\" \"$s/credentials.json.before-share\"; exit 0"
        .to_string()
}

fn outcome(code: Option<i32>, stderr: &str, unshare: bool) -> Outcome {
    match code {
        Some(0) if unshare => Outcome::Removed,
        Some(0) => Outcome::Shared,
        Some(10) => Outcome::Exists,
        Some(11) => Outcome::Unchecked,
        Some(12) => Outcome::NoReceiver,
        Some(13) => Outcome::Refused,
        Some(255) => Outcome::Failed(format!(
            "ssh: {}",
            stderr.lines().last().unwrap_or("connection failed").trim()
        )),
        Some(n) => Outcome::Failed(format!("remote step failed (exit {n})")),
        None => Outcome::Failed("ssh was killed".into()),
    }
}

/// Run `script` on `host` over SSH with `input` on stdin.
fn ssh(ssh_bin: &str, host: &str, script: &str, input: &[u8], unshare: bool) -> Outcome {
    let child = Command::new(ssh_bin)
        .args([
            "-o",
            "BatchMode=yes",
            "-o",
            "ConnectTimeout=10",
            "-o",
            "ClearAllForwardings=yes",
            "-o",
            "ForwardAgent=no",
            "-o",
            "ForwardX11=no",
            "-T",
            "--",
            host,
            &format!("sh -c '{script}'"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return Outcome::Failed(format!("cannot run ssh: {e}")),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input);
    }
    match child.wait_with_output() {
        Ok(o) => outcome(
            o.status.code(),
            &String::from_utf8_lossy(&o.stderr),
            unshare,
        ),
        Err(e) => Outcome::Failed(e.to_string()),
    }
}

/// Share (or with `unshare` remove) the login on each host; one line per
/// host on stdout. Exit status 0 when every host succeeded.
pub fn run(credentials: &Path, hosts: &[String], force: bool, unshare: bool) -> i32 {
    run_with("ssh", credentials, hosts, force, unshare)
}

pub fn run_with(
    ssh_bin: &str,
    credentials: &Path,
    hosts: &[String],
    force: bool,
    unshare: bool,
) -> i32 {
    if hosts.is_empty() {
        eprintln!(
            "usage: nplay --share-spotify-login [--force] HOST... | nplay --unshare-spotify-login HOST..."
        );
        return 2;
    }
    if let Some(bad) = hosts.iter().find(|h| !valid_host(h)) {
        eprintln!("nplay: not a host name: {bad:?}");
        return 2;
    }
    let login = if unshare {
        Vec::new()
    } else {
        match std::fs::read(credentials) {
            Ok(b) if !b.is_empty() => b,
            _ => {
                eprintln!(
                    "nplay: no Spotify login on this machine to share · authorize first: Spotify → Local playback → AUTHORIZE"
                );
                return 1;
            }
        }
    };
    let script = if unshare {
        unshare_script()
    } else {
        share_script(force)
    };
    let mut all_ok = true;
    for h in hosts {
        let o = ssh(ssh_bin, h, &script, &login, unshare);
        all_ok &= o.ok();
        println!("{}", o.line(h));
    }
    if unshare && all_ok {
        println!(
            "To cut off every copy at once (also on machines you cannot reach): Spotify account page → Sign out everywhere."
        );
    }
    if all_ok {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_are_plain_names() {
        for h in [
            "othala",
            "void3",
            "niru@void3",
            "100.104.40.84",
            "a.tail.ts.net",
        ] {
            assert!(valid_host(h), "{h}");
        }
        for h in ["", "-oProxyCommand=x", "a b", "a;b", "a'b", "$(x)", "a`b`"] {
            assert!(!valid_host(h), "{h}");
        }
    }

    #[test]
    fn scripts_survive_fish_and_never_hold_the_login() {
        for s in [share_script(false), share_script(true), unshare_script()] {
            assert!(!s.contains('\''), "single quote breaks sh -c '...': {s}");
        }
        let s = share_script(false);
        assert!(s.contains("umask 077"));
        assert!(s.contains("--check-login"));
        assert!(s.contains("FORCE=0"));
        assert!(share_script(true).contains("FORCE=1"));
    }

    #[test]
    fn exit_codes_map_to_outcomes() {
        assert_eq!(outcome(Some(0), "", false), Outcome::Shared);
        assert_eq!(outcome(Some(0), "", true), Outcome::Removed);
        assert_eq!(outcome(Some(10), "", false), Outcome::Exists);
        assert_eq!(outcome(Some(11), "", false), Outcome::Unchecked);
        assert_eq!(outcome(Some(12), "", false), Outcome::NoReceiver);
        assert_eq!(outcome(Some(13), "", false), Outcome::Refused);
        assert!(matches!(
            outcome(Some(255), "x\nssh: connect to host q: refused\n", false),
            Outcome::Failed(m) if m.contains("refused")
        ));
    }

    /// The whole path against a fake `ssh` that runs the script locally in
    /// a private HOME with a fake `niruspot`: the login arrives 0600 only
    /// after the check, is refused and deleted on exit 3, an existing login
    /// is kept without --force, and unshare removes it.
    #[test]
    fn share_and_unshare_with_a_fake_ssh() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!(
            "nplay-share-{}-{:x}",
            std::process::id(),
            fastrand::u64(..)
        ));
        let home = root.join("home");
        let bin = home.join(".local/bin");
        std::fs::create_dir_all(&bin).unwrap();
        // ssh -o .. -T -- HOST "sh -c '...'" → run the last argument with sh.
        let fake_ssh = root.join("ssh");
        std::fs::write(
            &fake_ssh,
            format!(
                "#!/bin/sh\nfor a; do last=$a; done\nexport HOME={h} XDG_DATA_HOME=\nexec sh -c \"$last\"\n",
                h = home.display()
            ),
        )
        .unwrap();
        // niruspot --check-login: accepts the login "good", refuses others.
        std::fs::write(
            bin.join("niruspot"),
            "#!/bin/sh\nwhile [ $# -gt 0 ]; do [ \"$1\" = --system-cache ] && d=$2; shift; done\n\
             [ \"$(stat -c %a \"$d/credentials.json\")\" = 600 ] || exit 9\n\
             grep -q good \"$d/credentials.json\" && exit 0; exit 3\n",
        )
        .unwrap();
        for f in [&fake_ssh, &bin.join("niruspot")] {
            std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let ssh = fake_ssh.to_string_lossy().into_owned();
        let local = root.join("credentials.json");
        let target = home.join(".local/share/nplay/spotify-local/system-cache/credentials.json");
        let hosts = vec!["box".to_string()];

        std::fs::write(&local, "{\"auth_data\":\"bad\"}").unwrap();
        assert_eq!(run_with(&ssh, &local, &hosts, false, false), 1);
        assert!(!target.exists(), "a refused login must not stay");
        let s = target.parent().unwrap();
        assert_eq!(
            std::fs::read_dir(s).unwrap().count(),
            0,
            "check folder left"
        );

        std::fs::write(&local, "{\"auth_data\":\"good\"}").unwrap();
        assert_eq!(run_with(&ssh, &local, &hosts, false, false), 0);
        assert_eq!(
            std::fs::read(&target).unwrap(),
            std::fs::read(&local).unwrap()
        );
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&target), 0o600);
        assert_eq!(mode(target.parent().unwrap()), 0o700);

        // An existing login is kept without --force, replaced with it.
        std::fs::write(&local, "{\"auth_data\":\"good2\"}").unwrap();
        assert_eq!(run_with(&ssh, &local, &hosts, false, false), 1);
        assert!(std::fs::read_to_string(&target)
            .unwrap()
            .contains("\"good\""));
        assert_eq!(run_with(&ssh, &local, &hosts, true, false), 0);
        assert!(std::fs::read_to_string(&target).unwrap().contains("good2"));
        assert!(s.join("credentials.json.before-share").exists());

        assert_eq!(run_with(&ssh, &local, &hosts, false, true), 0);
        assert!(!target.exists());
        assert!(!s.join("credentials.json.before-share").exists());

        // Bad host names never reach ssh.
        assert_eq!(
            run_with(&ssh, &local, &["-oProxyCommand=x".into()], false, false),
            2
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
