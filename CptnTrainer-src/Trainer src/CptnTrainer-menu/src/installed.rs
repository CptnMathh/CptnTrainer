// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The mods installed beside the game: what Settings lists and switches off,
//! and the added vehicles the spawn menu offers. No game in here: files.
//!
//! A mod switched off is moved, path and all, into `CptnTrainer-disabled`
//! beside it, where no loader looks; switching it on moves it back.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const OFF: &str = "CptnTrainer-disabled";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Script,
    Plugin,
    Textures,
    Stream,
    Vehicle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mod {
    pub kind: Kind,
    pub name: String,
    /// The folder it is installed under, and its path from there.
    root: PathBuf,
    rel: PathBuf,
}

impl Mod {
    pub fn on(&self) -> bool {
        self.root.join(&self.rel).exists()
    }

    /// Switches it on or off, for the game's next start.
    pub fn set(&self, on: bool) -> std::io::Result<()> {
        let here = self.root.join(&self.rel);
        let away = self.root.join(OFF).join(&self.rel);
        let (from, to) = if on { (away, here) } else { (here, away) };
        if !from.exists() && to.exists() {
            return Ok(());
        }
        if to.exists() {
            return Err(std::io::ErrorKind::AlreadyExists.into());
        }
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(from, to)
    }

    /// The model to ask the game for, for an added vehicle.
    pub fn model(&self) -> String {
        let folder = [self.root.join(&self.rel), self.root.join(OFF).join(&self.rel)];
        folder
            .iter()
            .find_map(|f| std::fs::read_to_string(f.join("rvr-package.ini")).ok())
            .and_then(|text| {
                text.lines().find_map(|l| {
                    let (key, value) = l.split_once('=')?;
                    (key.trim() == "name").then(|| value.trim().to_owned())
                })
            })
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| self.name.clone())
    }
}

/// The game's folder, and the one above it for a runner kept in `bin`.
pub fn roots() -> Vec<PathBuf> {
    let Some(game) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) else {
        return Vec::new();
    };
    let mut roots = vec![game.clone()];
    if game.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin"))
        && let Some(parent) = game.parent()
    {
        roots.push(parent.to_path_buf());
    }
    roots
}

/// Where each kind lives: the folder, the kind, and the file extension
/// wanted (none: every folder in it).
const PLACES: [(&str, Kind, Option<&str>); 6] = [
    ("scripts", Kind::Script, Some("luau")),
    ("plugins", Kind::Plugin, Some("asi")),
    ("mods", Kind::Plugin, Some("asi")),
    ("mods/textures", Kind::Textures, None),
    ("mods/stream", Kind::Stream, None),
    ("mods/stream/vehicles", Kind::Vehicle, None),
];

/// The mods under `roots`, on or off.
pub fn scan(roots: &[PathBuf]) -> Vec<Mod> {
    let mut found: Vec<Mod> = Vec::new();
    for root in roots {
        for (folder, kind, extension) in PLACES {
            for base in [root.clone(), root.join(OFF)] {
                let Ok(entries) = std::fs::read_dir(base.join(folder)) else { continue };
                for entry in entries.flatten() {
                    let path = entry.path();
                    let file = entry.file_name().to_string_lossy().into_owned();
                    let wanted = match extension {
                        Some(x) => path.is_file() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case(x)),
                        None => path.is_dir() && !(kind == Kind::Stream && file.eq_ignore_ascii_case("vehicles")),
                    };
                    // VISE's own parts are not the player's mods.
                    if !wanted || file.to_ascii_lowercase().starts_with("vise-") {
                        continue;
                    }
                    let rel: PathBuf = folder.split('/').chain([file.as_str()]).collect();
                    if found.iter().any(|m| m.root == *root && m.rel == rel) {
                        continue;
                    }
                    let name = match extension {
                        Some(_) => path.file_stem().map_or(file.clone(), |s| s.to_string_lossy().into_owned()),
                        None => file,
                    };
                    found.push(Mod { kind, name, root: root.clone(), rel });
                }
            }
        }
    }
    found.sort_by_key(|m| (m.kind as u8, m.name.to_lowercase()));
    found
}

/// The mods of this game, as found when the menu was first built.
pub fn list() -> &'static [Mod] {
    static LIST: OnceLock<Vec<Mod>> = OnceLock::new();
    LIST.get_or_init(|| scan(&roots()))
}

/// What the last start of VISE says about itself, in one line.
pub fn vise_report(log: &str) -> &'static str {
    // Only the last session: each begins with the loader's banner.
    let last = log.rfind("vise_core bootstrap started").map_or(log, |i| &log[i..]);
    if last.contains("hooks set late") {
        "VISE started too late: textures are not applied. Run the injector's Install again."
    } else if last.contains("hooks set on the game's first") {
        "VISE started in time: textures are applied."
    } else {
        "VISE is loaded; its log says nothing about textures yet."
    }
}

pub fn status() -> &'static str {
    for root in roots() {
        if let Ok(bytes) = std::fs::read(root.join("vise.log")) {
            return vise_report(&String::from_utf8_lossy(&bytes));
        }
    }
    "No vise.log yet: VISE has not run in this game folder."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mods_are_listed_switched_off_and_back() {
        let root = std::env::temp_dir().join(format!("cptn-installed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for file in [
            "scripts/grip.luau",
            "scripts/lib/ui.luau",
            "plugins/vise-vfs.asi",
            "mods/traffic.asi",
            "mods/CptnTrainer.dll",
            "mods/textures/real-brands/a.dgtex",
            "mods/stream/vehicles/bike_folder/rvr-package.ini",
        ] {
            let p = root.join(file);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "name = tnr700\n").unwrap();
        }
        let roots = vec![root.clone()];
        let mods = scan(&roots);
        let names: Vec<_> = mods.iter().map(|m| (m.kind, m.name.as_str())).collect();
        assert_eq!(
            names,
            [
                (Kind::Script, "grip"),
                (Kind::Plugin, "traffic"),
                (Kind::Textures, "real-brands"),
                (Kind::Vehicle, "bike_folder"),
            ]
        );
        assert_eq!(mods[3].model(), "tnr700");
        for m in &mods {
            m.set(false).unwrap();
            assert!(!m.on());
            m.set(false).unwrap();
        }
        // Switched off, they are still listed.
        assert_eq!(scan(&roots).len(), 4);
        for m in &mods {
            m.set(true).unwrap();
            assert!(m.on());
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_report_reads_the_last_session_only() {
        let log = "vise_core bootstrap started\nhooks set late: x\nvise_core bootstrap started\nhooks set on the game's first DirectStorage call\n";
        assert_eq!(vise_report(log), "VISE started in time: textures are applied.");
    }
}
