//! Music from a NIRUX media server (`$XDG_CONFIG_HOME/nirux/media.toml`).
//!
//! NIRUX mounts a home server's export read-only (NFSv4, a systemd or autofs
//! automount of `server:/`) and describes it in `media.toml`:
//!
//! ```toml
//! [media]
//! server = "nifelheim"        # empty or missing = off
//! mount = "/mnt/nifelheim"    # optional
//! music = ["music", "mp3"]    # optional, folders below the mount; default ["music"]
//! ```
//!
//! When a server is set, NPLAY adds `<mount>/<entry>` for every `music` entry
//! as an extra library root (`nirux_media = auto`, the default; `off` ignores
//! the file). The default mount is `/mnt/` plus the server's first DNS label,
//! or `/mnt/media` when the server is an IP address.
//!
//! Public API: `Media` (`server`, `mount`, `music`), `Media::parse(text)`,
//! `Media::load()`, `Media::roots()`, `Media::label(root)`, `config_path()`,
//! `default_mount(server)`, `merge_roots(dirs, media)`, `enabled(&Config)`,
//! `label_for(root)` (`"music on nifelheim"` for a media root, else the path).
//! Nothing here touches the mount itself: reading the file is local and cheap.

use crate::config::Config;
use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Media {
    pub server: String,
    pub mount: PathBuf,
    /// Folders below `mount` (relative, already checked).
    pub music: Vec<String>,
}

/// `$XDG_CONFIG_HOME/nirux/media.toml`.
pub fn config_path() -> PathBuf {
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => crate::paths::home_dir().join(".config"),
    };
    base.join("nirux").join("media.toml")
}

fn is_ip(server: &str) -> bool {
    server
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .is_ok()
}

/// The server's short name: the first DNS label, or the IP address as given.
fn short_name(server: &str) -> String {
    if is_ip(server) {
        return server.to_string();
    }
    server.split('.').next().unwrap_or(server).to_string()
}

/// `/mnt/<first DNS label>`, or `/mnt/media` for an IP address (or a name
/// that would not make a single safe path component).
pub fn default_mount(server: &str) -> PathBuf {
    let label = short_name(server);
    let safe = !label.is_empty()
        && label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if is_ip(server) || !safe {
        PathBuf::from("/mnt/media")
    } else {
        PathBuf::from("/mnt").join(label)
    }
}

/// A `music` entry as a relative path below the mount; `None` for an empty
/// entry or one that climbs out of the mount (`..`).
fn clean_entry(e: &str) -> Option<String> {
    let rel: PathBuf = Path::new(e.trim())
        .components()
        .filter(|c| !matches!(c, Component::RootDir | Component::CurDir))
        .map(|c| match c {
            Component::Normal(s) => Some(PathBuf::from(s)),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .collect();
    let s = rel.to_string_lossy().to_string();
    (!s.is_empty()).then_some(s)
}

fn norm(p: &str) -> String {
    let pb: PathBuf = Path::new(p).components().collect();
    pb.to_string_lossy().to_string()
}

impl Media {
    /// Parse `media.toml`; `None` when the server is empty or missing (off)
    /// or the file is not valid TOML.
    pub fn parse(text: &str) -> Option<Media> {
        let v: toml::Table = text.parse().ok()?;
        let m = v.get("media")?.as_table()?;
        let server = m
            .get("server")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if server.is_empty() {
            return None;
        }
        let mount = m
            .get("mount")
            .and_then(|s| s.as_str())
            .map(str::trim)
            .filter(|s| s.starts_with('/'))
            .map(|s| PathBuf::from(norm(s)))
            .unwrap_or_else(|| default_mount(&server));
        let music: Vec<String> = match m.get("music") {
            None => vec!["music".to_string()],
            Some(toml::Value::String(s)) => clean_entry(s).into_iter().collect(),
            Some(toml::Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str())
                .filter_map(clean_entry)
                .collect(),
            Some(_) => vec!["music".to_string()],
        };
        let mut uniq: Vec<String> = Vec::new();
        for e in music {
            if !uniq.contains(&e) {
                uniq.push(e);
            }
        }
        Some(Media {
            server,
            mount,
            music: uniq,
        })
    }

    /// Read `config_path()`; `None` when it is absent, unreadable or off.
    pub fn load() -> Option<Media> {
        let text = std::fs::read_to_string(config_path()).ok()?;
        Media::parse(&text)
    }

    /// `<mount>/<entry>` for every music entry.
    pub fn roots(&self) -> Vec<String> {
        self.music
            .iter()
            .map(|e| self.mount.join(e).to_string_lossy().to_string())
            .collect()
    }

    /// `"music on nifelheim"` when `root` is one of this server's roots.
    pub fn label(&self, root: &str) -> Option<String> {
        let root = norm(root);
        self.music
            .iter()
            .find(|e| self.mount.join(e).to_string_lossy() == root)
            .map(|e| format!("{e} on {}", short_name(&self.server)))
    }
}

/// `nirux_media` in config.ini: `auto` (default) reads media.toml, `off`
/// (or false/no/0) ignores it.
pub fn enabled(cfg: &Config) -> bool {
    !matches!(
        cfg.get("nirux_media", "auto")
            .trim()
            .to_lowercase()
            .as_str(),
        "off" | "false" | "no" | "0" | "disabled"
    )
}

/// `dirs` followed by the media roots that are not already covered: equal
/// to, or below, a root in `dirs`.
pub fn merge_roots(dirs: Vec<String>, media: Option<&Media>) -> Vec<String> {
    let mut out = dirs;
    let Some(m) = media else {
        return out;
    };
    for r in m.roots() {
        let covered = out.iter().any(|d| Path::new(&r).starts_with(Path::new(d)));
        if !covered {
            out.push(r);
        }
    }
    out
}

/// A short name for a library root in messages: `"music on nifelheim"` for
/// a NIRUX media root, else the path itself.
pub fn label_for(root: &str) -> String {
    Media::load()
        .and_then(|m| m.label(root))
        .unwrap_or_else(|| root.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_defaults_and_mount_rules() {
        let m = Media::parse("[media]\nserver = \"nifelheim\"\n").unwrap();
        assert_eq!(m.mount, PathBuf::from("/mnt/nifelheim"));
        assert_eq!(m.music, vec!["music"]);
        assert_eq!(m.roots(), vec!["/mnt/nifelheim/music"]);
        let m = Media::parse("[media]\nserver = \"nifelheim.tail1234.ts.net\"\n").unwrap();
        assert_eq!(m.mount, PathBuf::from("/mnt/nifelheim"));
        let m = Media::parse("[media]\nserver = \"192.168.1.20\"\n").unwrap();
        assert_eq!(m.mount, PathBuf::from("/mnt/media"));
        let m = Media::parse("[media]\nserver = \"fd7a:115c:a1e0::1\"\n").unwrap();
        assert_eq!(m.mount, PathBuf::from("/mnt/media"));
        let m = Media::parse(
            "[media]\nserver = \"nifelheim\"\nmount = \"/srv/nas/\"\nphotos = [\"photos\"]\nmusic = [\"music\", \"/mp3/\", \"../etc\", \"\", \"music\"]\n",
        )
        .unwrap();
        assert_eq!(m.mount, PathBuf::from("/srv/nas"));
        assert_eq!(m.music, vec!["music", "mp3"]);
        assert_eq!(m.roots(), vec!["/srv/nas/music", "/srv/nas/mp3"]);
        assert_eq!(
            m.label("/srv/nas/mp3/").as_deref(),
            Some("mp3 on nifelheim")
        );
        assert_eq!(m.label("/home/x/Music"), None);
        // An explicit empty list adds no roots.
        let m = Media::parse("[media]\nserver = \"n\"\nmusic = []\n").unwrap();
        assert!(m.roots().is_empty());
    }

    #[test]
    fn off_when_server_missing_or_broken() {
        assert_eq!(Media::parse(""), None);
        assert_eq!(Media::parse("[media]\nserver = \"\"\n"), None);
        assert_eq!(Media::parse("[media]\nmount = \"/mnt/x\"\n"), None);
        assert_eq!(Media::parse("not toml ["), None);
        assert_eq!(default_mount("we/ird"), PathBuf::from("/mnt/media"));
    }

    #[test]
    fn merge_skips_roots_already_listed() {
        let m = Media::parse("[media]\nserver = \"nifelheim\"\nmusic = [\"music\", \"mp3\"]\n")
            .unwrap();
        let out = merge_roots(
            vec!["/home/u/Music".into(), "/mnt/nifelheim/music".into()],
            Some(&m),
        );
        assert_eq!(
            out,
            vec![
                "/home/u/Music",
                "/mnt/nifelheim/music",
                "/mnt/nifelheim/mp3"
            ]
        );
        // A parent root already covers both.
        let out = merge_roots(vec!["/mnt/nifelheim".into()], Some(&m));
        assert_eq!(out, vec!["/mnt/nifelheim"]);
        assert_eq!(merge_roots(vec!["/a".into()], None), vec!["/a"]);
    }
}
