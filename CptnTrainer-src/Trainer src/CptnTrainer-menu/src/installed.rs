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
    /// For a vehicle: what the spawn asks the game for (a model's name, or
    /// `0x` and its key).
    pub model: Option<String>,
    /// The game's vehicle it takes the place of, when it adds none.
    pub replaces: Option<&'static str>,
    /// Scripts that go with a vehicle and are switched with it.
    companions: Vec<(PathBuf, PathBuf)>,
}

impl Mod {
    pub fn on(&self) -> bool {
        self.root.join(&self.rel).exists()
    }

    /// Where it is now, on or off.
    pub fn path(&self) -> PathBuf {
        let here = self.root.join(&self.rel);
        if here.exists() { here } else { self.root.join(OFF).join(&self.rel) }
    }

    /// Its path from the game's folder, for the player.
    pub fn place(&self) -> String {
        self.rel.to_string_lossy().replace('\\', "/")
    }

    /// The names of the scripts that go with it.
    pub fn scripts(&self) -> Vec<String> {
        self.companions
            .iter()
            .filter_map(|(_, rel)| rel.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .collect()
    }

    /// Switches it (and a vehicle's scripts) on or off, for the game's next
    /// start.
    pub fn set(&self, on: bool) -> std::io::Result<()> {
        Self::move_one(&self.root, &self.rel, on)?;
        for (root, rel) in &self.companions {
            Self::move_one(root, rel, on)?;
        }
        Ok(())
    }

    fn move_one(root: &Path, rel: &Path, on: bool) -> std::io::Result<()> {
        let here = root.join(rel);
        let away = root.join(OFF).join(rel);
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
                    // VISE's own parts are not the player's mods, nor is what
                    // the launcher generates.
                    let low = file.to_ascii_lowercase();
                    if !wanted || low.starts_with("vise-") || (kind == Kind::Stream && low == "rvr_generated") {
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
                    found.push(Mod {
                        kind,
                        name,
                        root: root.clone(),
                        rel,
                        model: None,
                        replaces: None,
                        companions: Vec::new(),
                    });
                }
            }
        }
    }
    vehicles(&mut found);
    found.sort_by_key(|m| (m.kind as u8, m.name.to_lowercase()));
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

/// Gives each added vehicle its model and its scripts, and makes a vehicle
/// of a script that dresses one of the game's: such a mod adds no model, so
/// only its script tells it is there.
fn vehicles(found: &mut Vec<Mod>) {
    let mut added: Vec<(usize, u64)> = Vec::new();
    for (i, m) in found.iter_mut().enumerate() {
        if m.kind == Kind::Vehicle {
            let (name, key) = package(&m.path(), &m.name);
            m.model = Some(name);
            added.push((i, key));
        }
    }
    let scripts: Vec<(usize, String)> = found
        .iter()
        .enumerate()
        .filter(|(_, m)| m.kind == Kind::Script)
        .map(|(i, m)| (i, std::fs::read_to_string(m.path()).unwrap_or_default().to_ascii_lowercase()))
        .collect();
    for (i, text) in &scripts {
        let file = (found[*i].root.clone(), found[*i].rel.clone());
        for (vehicle, key) in &added {
            if text.contains(&format!("0x{key:016x}")) {
                found[*vehicle].companions.push(file.clone());
            }
        }
    }
    let mut dressed: Vec<(usize, u64)> = Vec::new();
    for i in scripts.iter().map(|s| s.0) {
        let text = std::fs::read_to_string(found[i].path()).unwrap_or_default();
        let Some(key) = declared(&text).into_iter().next() else { continue };
        if added.iter().any(|a| a.1 == key) {
            continue;
        }
        if let Some((first, _)) = dressed.iter().find(|d| d.1 == key) {
            let file = (found[i].root.clone(), found[i].rel.clone());
            found[*first].companions.push(file);
            continue;
        }
        let game = crate::vehicles::find(key);
        found[i].kind = Kind::Vehicle;
        found[i].model = Some(game.map_or_else(|| format!("0x{key:016x}"), |v| v.model.to_owned()));
        found[i].replaces = game.map(|v| v.name);
        dressed.push((i, key));
    }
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
            "mods/stream/rvr_generated/rvr-generated.txt",
        ] {
            let p = root.join(file);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "name = tnr700\n").unwrap();
        }
        // A script of the added vehicle, and one that dresses a game one.
        let key = crate::peds::model_key("tnr700");
        std::fs::write(root.join("scripts/tnr-grip.luau"), format!("return v == \"0x{key:016x}\"\n")).unwrap();
        let alvino = crate::peds::model_key("alvinov1");
        std::fs::write(
            root.join("scripts/bmw.luau"),
            format!("local MODEL = \"0x{alvino:016x}\" -- vise-validate: model-hash\n"),
        )
        .unwrap();
        let roots = vec![root.clone()];
        let mods = scan(&roots);
        let names: Vec<_> = mods.iter().map(|m| (m.kind, m.name.as_str())).collect();
        assert_eq!(
            names,
            [
                (Kind::Script, "grip"),
                (Kind::Script, "tnr-grip"),
                (Kind::Plugin, "traffic"),
                (Kind::Textures, "real-brands"),
                (Kind::Vehicle, "bike_folder"),
                (Kind::Vehicle, "bmw"),
            ]
        );
        assert_eq!(mods[4].model.as_deref(), Some("tnr700"));
        assert_eq!(mods[4].scripts(), ["tnr-grip"]);
        assert_eq!(mods[5].model.as_deref(), Some("alvinov1"));
        assert_eq!(mods[5].replaces, Some("Principe Alvino V1"));
        assert_eq!(key_of("0x303fce14bf767611"), alvino);
        for m in &mods {
            m.set(false).unwrap();
            assert!(!m.on());
            m.set(false).unwrap();
        }
        // Switched off, they are still listed.
        assert_eq!(scan(&roots).len(), 6);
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
