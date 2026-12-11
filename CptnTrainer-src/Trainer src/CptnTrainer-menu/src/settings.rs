// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! ============================================================================
//! CptnTrainer
//! Created by CptnMath
//!
//! Created by CptnMath for CptnTrainer.
//!
//! You are welcome to learn from, reference, and build upon this project.
//! If you use, modify, redistribute, or include any part of this code in
//! your own project, please give proper credit.
//!
//! Attribution is appreciated:
//! - Credit: CptnMath
//! - Original project: CptnTrainer
//! - GitHub: https://github.com/CptnMathh/CptnTrainer
//!
//! Please do not claim this project or its original code as your own.
//!
//! If you share a project based on CptnTrainer, please mention the original
//! author and link back to the original repository.
//!
//! Thanks for respecting the work behind this project.
//!
//! ============================================================================
//! Copyright (c) 2026 CptnMath
//! ============================================================================

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// `%LOCALAPPDATA%\CptnTrainer\` — the trainer's whole folder.
pub fn dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("victory").join("CptnTrainer"))
        .unwrap_or_else(|| std::env::temp_dir().join("CptnTrainer-actions"))
}

/// `CptnTrainer-Setting.txt` inside [`dir`].
pub fn settings_file() -> PathBuf {
    dir().join("CptnTrainer-Setting.txt")
}

/// `CptnTrainer.log` inside [`dir`].
pub fn log_file() -> PathBuf {
    dir().join("CptnTrainer.log")
}

/// Whether the trainer writes its log at all (the Logs toggle; on until
/// the settings file says otherwise).
static LOGS: AtomicBool = AtomicBool::new(true);

/// The Logs toggle's state.
pub fn logs_on() -> bool {
    LOGS.load(Ordering::Relaxed)
}

/// Sets the Logs toggle (the caller saves).
pub fn set_logs(on: bool) {
    LOGS.store(on, Ordering::Relaxed);
}

/// The settings file's `key=value` pairs, or none while unreadable.
/// Comment lines (`# …`, including commented-out `key=value` examples)
/// are skipped.
pub fn load() -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(settings_file()) else {
        return Vec::new();
    };
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            Some((key.trim().to_owned(), value.trim().to_owned()))
        })
        .collect()
}

/// One setting's value, if the file has it.
pub fn get<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

/// A boolean setting's value: "1", "true" or "on" are on; anything else
/// (or nothing) is off — except `logs`, whose absent value stays on
/// ([`logs_on`]'s default).
pub fn flag(pairs: &[(String, String)], key: &str) -> bool {
    get(pairs, key).is_some_and(|v| matches!(v, "1" | "true" | "on"))
}

/// A numeric setting that used to be a boolean: the number wins when it
/// parses, while the old `1/true/on` values migrate to index 1.
pub fn index_or_flag(pairs: &[(String, String)], key: &str) -> usize {
    get(pairs, key)
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or_else(|| usize::from(flag(pairs, key)))
}

/// Writes the whole settings file from the live values: the menu's
/// position and the three toggles. Called whenever one of them changes.
pub fn save_current() {
    let (top, side) = crate::knobs::menu_pos();
    let on = |b: bool| if b { "1".to_owned() } else { "0".to_owned() };
    let look = crate::knobs::ui_look();
    let mut lines = vec![
        ("menu_top".into(), format!("{top}")),
        ("menu_side".into(), format!("{side}")),
        (
            "details_panel".into(),
            on(crate::knobs::DETAILS_HUD.get().unwrap_or(false)),
        ),
        ("logs".into(), on(logs_on())),
    ];
    #[cfg(windows)]
    {
        lines.push(("speedo".into(), crate::game::speedo_mode().to_string()));
        lines.push(("speedo_style".into(), crate::game::speedo_style().to_string()));
        lines.push(("speedo_colour".into(), crate::game::speedo_colour().to_string()));
        lines.push((
            "speedo_text_colour".into(),
            crate::game::speedo_text_colour().to_string(),
        ));
        lines.push(("speedo_units".into(), crate::game::speedo_units().to_string()));
        lines.push((
            "speedo_refresh".into(),
            crate::game::speedo_refresh().to_string(),
        ));
    }
    #[cfg(windows)]
    {
        let (esp_mode, esp_range) = crate::game::esp_state();
        lines.push(("esp_mode".into(), esp_mode.to_string()));
        lines.push(("esp_range".into(), esp_range.to_string()));
    }
    for (key, i) in [
        ("ui_layout", 0),
        ("ui_toggle", 1),
        ("ui_palette", 2),
        ("ui_banner", 3),
        ("ui_opacity", 4),
        ("ui_density", 5),
    ] {
        lines.push((key.into(), look[i].to_string()));
    }
    lines.push((
        "pad_input".into(),
        crate::knobs::pad_backend().to_string(),
    ));
    lines.push((
        "ui_preview_size".into(),
        ((crate::knobs::preview_size() * 100.0) as usize).to_string(),
    ));
    lines.push((
        "menu_scale".into(),
        format!("{:.2}", crate::knobs::MENU_SCALE.get()),
    ));
    #[cfg(windows)]
    {
        // Only the black bars off-switch persists: the other cheats
        // (fast run, super strength, the skips, hiding the hud) are
        // session-only — no surprises at the next start.
        let on = crate::game::kept_toggles()[5];
        lines.push(("no_bars".into(), if on { "1".into() } else { "0".into() }));
    }
    #[cfg(windows)]
    lines.extend(crate::game::extra_saves());
    lines.push(("rec_fps".into(), crate::knobs::rec_fps().to_string()));
    // Keys this writer does not manage (the saved teleport's place)
    // keep their values: the file is rewritten whole, so they are
    // carried over from what it already holds.
    // Keys removed from the save set drop out of the file instead of
    // riding the carry-over forever.
    const PURGED: [&str; 15] = [
        "fast_run",
        "super_strength",
        "auto_skip",
        "skip_cutscenes",
        "hide_hud",
        "auto_repair",
        "always_clean",
        "fly_speed",
        "guards_count",
        "ui_pc_anims",
        "restore_switchedbodyNPC",
        // The retired body shape macro keys: they migrate into the
        // per-control keys once at restore — carried over they would
        // bring the group write back every session, reset or not.
        "bodyfat_j",
        "bodyfat_l",
        "bodymuscle_j",
        "bodymuscle_l",
    ];
    for (key, value) in load() {
        if PURGED.contains(&key.as_str()) {
            continue;
        }
        if !lines.iter().any(|(k, _)| *k == key) {
            lines.push((key, value));
        }
    }
    save(&lines);
}

/// One `key=value` written through (an empty value takes the key out),
/// the rest of the file kept.
pub fn write(key: &str, value: &str) {
    let mut lines = load();
    lines.retain(|(k, _)| k != key);
    if !value.is_empty() {
        lines.push((key.to_owned(), value.to_owned()));
    }
    save(&lines);
}

/// Writes the settings file whole: the caller gathers the current values
/// (the menu position, the toggles) — a missing key keeps its default.
/// The file's own comment lines are kept, ahead of the values.
pub fn save(lines: &[(String, String)]) {
    use std::io::Write as _;
    let path = settings_file();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut comments: Vec<String> = Vec::new();
    if let Ok(old) = std::fs::read_to_string(&path) {
        comments = old
            .lines()
            .filter(|line| line.trim_start().starts_with('#'))
            .map(|line| line.trim_end().to_owned())
            .collect();
    }
    let mut text = String::new();
    if comments.is_empty() {
        text.push_str("# CptnTrainer settings\n");
    } else {
        for comment in &comments {
            text.push_str(comment);
            text.push('\n');
        }
    }
    for (key, value) in lines {
        text.push_str(&format!("{key}={value}\n"));
    }
    if let Ok(mut file) = std::fs::File::create(&path) {
        let _ = file.write_all(text.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::index_or_flag;

    #[test]
    fn numeric_settings_migrate_their_old_boolean_values() {
        let pairs = |v: &str| vec![("speedo".to_owned(), v.to_owned())];
        assert_eq!(index_or_flag(&pairs("0"), "speedo"), 0);
        assert_eq!(index_or_flag(&pairs("1"), "speedo"), 1);
        assert_eq!(index_or_flag(&pairs("2"), "speedo"), 2);
        assert_eq!(index_or_flag(&pairs("true"), "speedo"), 1);
        assert_eq!(index_or_flag(&pairs("on"), "speedo"), 1);
        assert_eq!(index_or_flag(&pairs("off"), "speedo"), 0);
        assert_eq!(index_or_flag(&[], "speedo"), 0);
    }
}
