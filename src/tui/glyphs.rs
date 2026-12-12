//! The TUI's status marks: Nirufont icons when the terminal can show them,
//! else the Unicode glyphs NPLAY always used (▶ ● ♪ ✓ ◆).
//!
//! A terminal program cannot ask which font the terminal draws with, so the
//! choice is made once at start from `icons` in `config.ini`:
//! `auto` (default) uses the icons when fontconfig has Nirufont Mono and
//! NPLAY is not running over SSH (the terminal's fonts are then on another
//! computer); `nirufont` always, `unicode` never. Terminals give a
//! private-use character one column, so a 2-cell icon is followed by a
//! space it draws into; every mark keeps the same width on and off.
//! Only the interactive TUI turns the icons on: the service and the rows
//! it hands to other programs keep the Unicode glyphs.
use nirufont_icons as nf;
#[cfg(not(test))]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(not(test))]
static NIRUFONT: AtomicBool = AtomicBool::new(false);

// Tests run in parallel threads: each has its own switch, so a test that
// turns the icons on cannot change what another one renders.
#[cfg(test)]
thread_local! {
    static NIRUFONT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Decide from the `icons` setting (`auto`, `nirufont`, `unicode`).
pub fn init(setting: &str) {
    let on = match setting.trim().to_ascii_lowercase().as_str() {
        "nirufont" | "on" | "true" => true,
        "unicode" | "off" | "false" => false,
        _ => auto(),
    };
    set(on);
}

pub fn set(on: bool) {
    #[cfg(not(test))]
    NIRUFONT.store(on, Ordering::Relaxed);
    #[cfg(test)]
    NIRUFONT.with(|c| c.set(on));
}

pub fn nirufont() -> bool {
    #[cfg(not(test))]
    return NIRUFONT.load(Ordering::Relaxed);
    #[cfg(test)]
    NIRUFONT.with(|c| c.get())
}

fn over_ssh() -> bool {
    ["SSH_CONNECTION", "SSH_TTY", "SSH_CLIENT"]
        .iter()
        .any(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()))
}

/// Nirufont Mono installed (one `fc-list`, a few milliseconds) and the
/// terminal on this computer.
fn auto() -> bool {
    if over_ssh() {
        return false;
    }
    std::process::Command::new("fc-list")
        .args(["-f", "%{file}\n", "Nirufont Mono"])
        .stderr(std::process::Stdio::null())
        .output()
        .map(|o| o.status.success() && !o.stdout.iter().all(u8::is_ascii_whitespace))
        .unwrap_or(false)
}

/// `icon` padded to its cells (a 2-cell icon gets the space it draws into).
fn icon(c: char) -> String {
    match nf::cells(c) {
        Some(2) => format!("{c} "),
        _ => c.to_string(),
    }
}

/// Playing (before the artist in the footer).
pub fn play() -> String {
    if nirufont() {
        icon(nf::PLAY)
    } else {
        "▶".into()
    }
}

/// Live radio.
pub fn live() -> String {
    if nirufont() {
        icon(nf::solid(nf::LIVE))
    } else {
        "●".into()
    }
}

/// The song now on the radio.
pub fn note() -> String {
    if nirufont() {
        icon(nf::MUSIC_NOTE)
    } else {
        "♪".into()
    }
}

/// The prefix of a choice row: the chosen one is marked, the others get
/// blanks of the same width.
pub fn chosen(on: bool) -> String {
    match (nirufont(), on) {
        (true, true) => format!("{} ", icon(nf::CHECK)),
        (true, false) => "   ".into(),
        (false, true) => "✓ ".into(),
        (false, false) => "  ".into(),
    }
}

/// The prefix of a period row in the statistics (a radio choice).
pub fn selected(on: bool) -> String {
    match (nirufont(), on) {
        (true, true) => format!("{} ", icon(nf::solid(nf::RADIO_ON))),
        (true, false) => format!("{} ", icon(nf::RADIO_OFF)),
        (false, true) => "● ".into(),
        (false, false) => "  ".into(),
    }
}

/// The active Spotify Connect device.
pub fn active_device() -> String {
    if nirufont() {
        format!("{} ", icon(nf::solid(nf::CONNECT_SPEAKER)))
    } else {
        "● ".into()
    }
}

/// The preferred Spotify Connect device.
pub fn preferred_device() -> String {
    if nirufont() {
        format!("{} ", icon(nf::STAR))
    } else {
        "◆ ".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr;

    #[test]
    fn marks_keep_their_width_with_and_without_icons() {
        set(false);
        assert_eq!(play(), "▶");
        assert_eq!(chosen(true), "✓ ");
        assert_eq!(selected(true), "● ");
        set(true);
        assert_eq!(play(), nf::PLAY.to_string());
        assert!(live().starts_with(nf::solid(nf::LIVE)));
        for on in [true, false] {
            assert_eq!(chosen(on).width(), chosen(!on).width());
            assert_eq!(selected(on).width(), selected(!on).width());
        }
        assert_eq!(note().width(), 2, "a 2-cell icon has its space");
        set(false);
    }

    #[test]
    fn the_setting_decides() {
        init("unicode");
        assert!(!nirufont());
        init("nirufont");
        assert!(nirufont());
        set(false);
    }
}
