// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The modded vehicles installed beside the game, for the spawn menu to
//! offer. No mod is switched off, and VISE and the launchers stay in charge
//! of them, but for one: VISE's own menu (`vise-menu.asi`), a second trainer
//! that clashes with this one, is set aside. No game in here: files.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Vehicle {
    pub name: String,
    /// What the spawn asks the game for: a model's name, or `0x` and its key.
    pub model: String,
    /// The game's vehicle it takes the place of, when it adds none.
    pub replaces: Option<&'static str>,
}

/// The game's folder, and the one above it for a runner kept in `bin`.
fn roots() -> Vec<PathBuf> {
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

/// Moves VISE's menu into `plugins/.disabled`, where the launchers keep what
/// they switched off, and notes that it was this trainer: an uninstall brings
/// it back. A menu VISE has already loaded leaves at the game's next start.
fn set_aside(roots: &[PathBuf]) -> Vec<std::io::Result<PathBuf>> {
    let mut done = Vec::new();
    for root in roots {
        let plugins = root.join("plugins");
        let from = plugins.join("vise-menu.asi");
        if !from.is_file() {
            continue;
        }
        let off = plugins.join(".disabled");
        let to = off.join("vise-menu.asi");
        done.push(
            std::fs::create_dir_all(&off)
                .and_then(|()| std::fs::write(off.join("vise-menu.asi.by-cptntrainer"), ""))
                // Replaces the copy an earlier VISE install left there.
                .and_then(|()| std::fs::rename(&from, &to))
                .map(|()| to),
        );
    }
    done
}

/// [`set_aside`] for this game, each outcome as a log line.
pub fn set_vise_menu_aside() -> Vec<String> {
    set_aside(&roots())
        .into_iter()
        .map(|r| match r {
            Ok(to) => format!("vise-menu.asi set aside in {}", to.display()),
            Err(e) => format!("vise-menu.asi could not be set aside: {e}"),
        })
        .collect()
}

/// The vehicles under `roots`: the added ones (`mods/stream/vehicles`), and
/// the game's vehicles a script dresses, which only the script tells of.
pub fn scan(roots: &[PathBuf]) -> Vec<Vehicle> {
    let mut found: Vec<(u64, Vehicle)> = Vec::new();
    let entries = |dir: PathBuf| std::fs::read_dir(dir).into_iter().flatten().flatten();
    for root in roots {
        for entry in entries(root.join("mods").join("stream").join("vehicles")) {
            let name = entry.file_name().to_string_lossy().into_owned();
            // A dot folder is where a launcher keeps what it switched off.
            if !entry.path().is_dir() || name.starts_with('.') {
                continue;
            }
            let (model, key) = package(&entry.path(), &name);
            if !found.iter().any(|f| f.0 == key) {
                found.push((key, Vehicle { name, model, replaces: None }));
            }
        }
    }
    for root in roots {
        for entry in entries(root.join("scripts")) {
            let path = entry.path();
            if !path.extension().is_some_and(|x| x.eq_ignore_ascii_case("luau")) {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let Some(key) = declared(&text).into_iter().next() else { continue };
            if found.iter().any(|f| f.0 == key) {
                continue;
            }
            let game = crate::vehicles::find(key);
            let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let model = game.map_or_else(|| format!("0x{key:016x}"), |v| v.model.to_owned());
            found.push((key, Vehicle { name, model, replaces: game.map(|v| v.name) }));
        }
    }
    let mut found: Vec<Vehicle> = found.into_iter().map(|f| f.1).collect();
    found.sort_by_key(|v| v.name.to_lowercase());
    found
}

/// The key of the model `name`: the name's hash, or the key itself written
/// as `0x` and sixteen digits.
pub fn key_of(name: &str) -> u64 {
    name.strip_prefix("0x")
        .filter(|h| h.len() == 16)
        .and_then(|h| u64::from_str_radix(h, 16).ok())
        .unwrap_or_else(|| crate::peds::model_key(name))
}

/// The added vehicle of the folder `path`: its model's name and key.
fn package(path: &Path, folder: &str) -> (String, u64) {
    let text = std::fs::read_to_string(path.join("rvr-package.ini")).unwrap_or_default();
    let field = |wanted: &str| {
        text.lines().find_map(|l| {
            let (key, value) = l.split_once('=')?;
            (key.trim() == wanted && !value.trim().is_empty()).then(|| value.trim().to_owned())
        })
    };
    let name = field("name").unwrap_or_else(|| folder.to_owned());
    let key = field("model_hash64")
        .and_then(|h| u64::from_str_radix(&h, 16).ok())
        .unwrap_or_else(|| crate::peds::model_key(&name));
    (name, key)
}

/// The model keys a script declares as its vehicle: `MODEL = "0x…"`.
fn declared(script: &str) -> Vec<u64> {
    script
        .lines()
        .filter_map(|line| {
            let line = line.trim_start();
            let line = line.strip_prefix("local ").unwrap_or(line);
            if !line.starts_with("MODEL") && !line.contains("vise-validate: model-hash") {
                return None;
            }
            let hex = &line[line.find("0x")? + 2..];
            let digits = &hex[..hex.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(hex.len())];
            (digits.len() == 16).then(|| u64::from_str_radix(digits, 16).ok())?
        })
        .collect()
}

/// The vehicles of this game, as found when the menu was first built.
pub fn list() -> &'static [Vehicle] {
    static LIST: OnceLock<Vec<Vehicle>> = OnceLock::new();
    LIST.get_or_init(|| {
        let found = scan(&roots());
        let models: Vec<&str> = found.iter().map(|v| v.model.as_str()).collect();
        crate::logfile::note("mods: ", &format!("{} modded vehicle(s) found: {}", found.len(), models.join(", ")));
        found
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_vise_menu_is_set_aside() {
        let root = std::env::temp_dir().join(format!("cptn-aside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let plugins = root.join("plugins");
        std::fs::create_dir_all(&plugins).unwrap();
        for file in ["vise-menu.asi", "vise-luau.asi"] {
            std::fs::write(plugins.join(file), "x").unwrap();
        }
        let roots = [root.clone()];
        assert_eq!(set_aside(&roots).len(), 1);
        assert!(!plugins.join("vise-menu.asi").exists() && plugins.join("vise-luau.asi").is_file());
        assert!(plugins.join(".disabled/vise-menu.asi").is_file());
        assert!(set_aside(&roots).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn added_and_dressed_vehicles_are_listed_and_nothing_moves() {
        let root = std::env::temp_dir().join(format!("cptn-installed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for file in ["scripts/grip.luau", "mods/stream/vehicles/bike_folder/rvr-package.ini", "mods/stream/vehicles/.disabled/x"] {
            let p = root.join(file);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "name = tnr700\n").unwrap();
        }
        let alvino = crate::peds::model_key("alvinov1");
        std::fs::write(
            root.join("scripts/bmw.luau"),
            format!("local MODEL = \"0x{alvino:016x}\" -- vise-validate: model-hash\n"),
        )
        .unwrap();
        let found = scan(std::slice::from_ref(&root));
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].name.as_str(), found[0].model.as_str()), ("bike_folder", "tnr700"));
        assert_eq!((found[1].model.as_str(), found[1].replaces), ("alvinov1", Some("Principe Alvino V1")));
        assert_eq!(key_of("0x303fce14bf767611"), alvino);
        assert!(root.join("scripts/bmw.luau").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
