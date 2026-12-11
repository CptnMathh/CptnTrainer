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

//! The pins: rows the player marked to survive restarts. A pinned row's
//! value is written through to the settings file whenever it changes and
//! applied back once the player is in the world at the next launch. The
//! built-in persistence (the speedo, the kept flags) is untouched — pins
//! are the player's own additions, applied after it.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::model::Value;

/// One pinned row: its id and the value last written through.
#[derive(Clone, Debug)]
pub struct Pin {
    pub id: String,
    pub value: Value,
}

/// The pins in memory — the file's `[[pin]]` array, mirrored. Rows are
/// few (the player's own picks), a vec walked linearly is plenty.
static PINS: Mutex<Vec<Pin>> = Mutex::new(Vec::new());
/// A pinned value last changed at this unix-millis — 0 while clean:
/// the main loop writes once the row has sat still a moment, so a held
/// arrow's stream costs one write at the end, not one per repeat.
static DIRTY_SINCE: AtomicU64 = AtomicU64::new(0);

/// Now in unix-millis for the debounce clock.
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The rows a pin would endanger or mean nothing on, beyond the kinds
/// ruled out in the menu (parents carry no value; actions have no state
/// to keep — a spawn at boot is exactly the crash risk the pin is not
/// for). Here: the stateful rows whose boot-time apply is destructive,
/// disruptive or pointless — saving over a teleport slot, sweeping the
/// area, guards spawning out of thin air, the recorder writing files,
/// the camera machines engaging before the world is even there. The
/// already-persisted classes are kept out too: the menu's own rows and
/// the bodyshape mods restore through their own machinery, a pin would
/// only double it.
const DENIED: &[&str] = &[
    "misc.record",
    "camera.freecam",
    "gm.noclip",
    "people.guards",
    "people.slot_save",
    "teleport.slot_save",
    "world.clear_area",
];

/// Whether a pin on `id` is ruled out by class or name — the menu adds
/// the kind check (no parents, no actions) on top.
pub fn denied(id: &str) -> bool {
    DENIED.contains(&id)
        || id.starts_with("settings.")
        || id.starts_with("menu.")
        || id.starts_with("mod.")
        || id.starts_with("go.")
        || id.starts_with("weather.")
}

/// Restore-time exclusion, on top of [`denied`]: a hand-edited file can
/// pin what the menu never would — any row whose apply performs an act
/// rather than keeps a setting. Checked again as the rows drip back,
/// so a forged entry is skipped, never run.
pub fn restore_denied(id: &str) -> bool {
    denied(id)
        || id.starts_with("spawn.")
        || id.starts_with("people.model_")
        || id.starts_with("people.spawnped_")
        || id.starts_with("people.guards")
        || id.starts_with("people.slot_")
        || id.starts_with("gm.weapon_")
        || id.starts_with("teleport.")
        || id.starts_with("code.")
        || matches!(
            id,
            "player.heal"
                | "player.drunk"
                | "vehicle.repair"
                | "world.clear_area"
                | "world.reveal_map"
                | "world.nuke"
        )
}

/// The rows a pin locks rather than merely restores: values the game
/// itself drifts — money spent or earned, the relationship moving with
/// the story, the criminal record rewriting itself. Everything else is
/// restore-only: the cheat flags and the engine power are re-asserted
/// by their own keepers already, and the rest is static once set.
pub fn locked(id: &str) -> bool {
    matches!(
        id,
        "gm.relationship" | "player.bank" | "player.cash" | "gm.crim_status"
    )
}

/// Whether any pinned row is a locked one — the work_waits mirror's
/// cheap read, kept in step by every mutation.
static HAS_LOCKED: AtomicBool = AtomicBool::new(false);

/// Whether any pinned row is locked.
pub fn has_locked() -> bool {
    HAS_LOCKED.load(Ordering::Relaxed)
}

/// HAS_LOCKED back in step with the list — after a load, a pin or an
/// unpin.
fn recount_locked(pins: &[Pin]) {
    HAS_LOCKED.store(pins.iter().any(|p| locked(&p.id)), Ordering::Relaxed);
}

/// A file value back as a row value: booleans are toggles, integers are
/// choices, floats are numbers.
fn decode(v: &toml::Value) -> Option<Value> {
    match v {
        toml::Value::Boolean(b) => Some(Value::Bool(*b)),
        toml::Value::Integer(i) => (*i >= 0).then_some(Value::Index(*i as usize)),
        toml::Value::Float(f) => Some(Value::Number(*f)),
        _ => None,
    }
}

/// A row value as the file keeps it.
fn encode(v: &Value) -> Option<toml::Value> {
    match v {
        Value::Bool(b) => Some(toml::Value::Boolean(*b)),
        Value::Index(i) => Some(toml::Value::Integer(*i as i64)),
        Value::Number(f) if f.is_finite() => Some(toml::Value::Float(*f)),
        _ => None,
    }
}

/// The settings file's pins into memory — once at startup.
pub fn load(saved: &crate::settings::Settings) {
    let mut out = Vec::new();
    if let Some(toml::Value::Array(rows)) = saved.get("pin") {
        for row in rows {
            let Some(table) = row.as_table() else { continue };
            let (Some(id), Some(value)) = (
                table.get("id").and_then(|v| v.as_str()),
                table.get("value").and_then(decode),
            ) else {
                continue;
            };
            out.push(Pin {
                id: id.to_owned(),
                value,
            });
        }
    }
    recount_locked(&out);
    *PINS.lock().unwrap_or_else(|e| e.into_inner()) = out;
}

/// Whether row `id` is pinned.
pub fn is_pinned(id: &str) -> bool {
    PINS.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|p| p.id == id)
}

/// Row `id`'s pinned value, when pinned.
pub fn get(id: &str) -> Option<Value> {
    PINS.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.value.clone())
}

/// The pins as (id, value) pairs — the restore's input at startup.
pub fn all() -> Vec<(String, Value)> {
    PINS.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .map(|p| (p.id.clone(), p.value.clone()))
        .collect()
}

/// The pins as the file's rows — the `[[pin]]` array's tables.
fn rows_toml(pins: &[Pin]) -> Vec<toml::Value> {
    pins.iter()
        .filter_map(|p| {
            let mut table = toml::map::Map::new();
            table.insert("id".into(), toml::Value::String(p.id.clone()));
            table.insert("value".into(), encode(&p.value)?);
            Some(toml::Value::Table(table))
        })
        .collect()
}

/// The whole array back into the settings file — in tests the file is
/// the settings tests' shared scratch, so the write is skipped and the
/// in-memory list is the whole truth (the round trip itself is covered
/// by its own serialized test).
fn write() {
    #[cfg(not(test))]
    {
        let rows = rows_toml(&PINS.lock().unwrap_or_else(|e| e.into_inner()));
        crate::settings::write_through(|doc| {
            doc.set("pin", toml::Value::Array(rows));
        });
    }
    DIRTY_SINCE.store(0, Ordering::Relaxed);
}

/// Row `id` pinned at `value` — written through at once: pinning is the
/// deliberate act, it must survive even a crash a second later.
pub fn pin(id: &str, value: Value) {
    {
        let mut pins = PINS.lock().unwrap_or_else(|e| e.into_inner());
        pins.retain(|p| p.id != id);
        pins.push(Pin {
            id: id.to_owned(),
            value,
        });
        recount_locked(&pins);
    }
    write();
}

/// Row `id` unpinned: the value leaves the file, nothing of it is
/// applied at the next start.
pub fn unpin(id: &str) {
    {
        let mut pins = PINS.lock().unwrap_or_else(|e| e.into_inner());
        pins.retain(|p| p.id != id);
        recount_locked(&pins);
    }
    write();
}

/// A pinned row's value moved: follow it. Debounced — the flush writes
/// once the change has settled, so a held arrow costs one file write
/// at the end, not one per repeat.
pub fn refresh(id: &str, value: &Value) {
    let mut pins = PINS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = pins.iter_mut().find(|p| p.id == id) {
        if p.value != *value {
            p.value = value.clone();
            DIRTY_SINCE.store(now_ms(), Ordering::Relaxed);
        }
    }
}

/// The debounced write, from the menu's loop: only once the last change
/// has sat still — a streamed value (a held slider) settles first.
pub fn flush() {
    let since = DIRTY_SINCE.load(Ordering::Relaxed);
    if since != 0 && now_ms().saturating_sub(since) >= 300 {
        write();
    }
}

/// The shutdown's write: whatever is still dirty goes out now — the
/// loop is leaving, there is no later settle.
pub fn flush_final() {
    if DIRTY_SINCE.load(Ordering::Relaxed) != 0 {
        write();
    }
}

/// The pins forgotten (tests; the file is the truth otherwise).
#[cfg(test)]
pub fn clear() {
    PINS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    DIRTY_SINCE.store(0, Ordering::Relaxed);
    HAS_LOCKED.store(false, Ordering::Relaxed);
}

/// The tests touching the shared pins list serialise on this — the file
/// round-trip one takes the settings scratch lock first, never the
/// other way around.
#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
mod tests {
    #[test]
    fn denylist_covers_the_destructive_rows() {
        for id in [
            "misc.record",
            "camera.freecam",
            "gm.noclip",
            "people.guards",
            "teleport.slot_save",
            "world.clear_area",
        ] {
            assert!(super::denied(id), "{id} must be denied");
        }
        for id in ["player.god", "vehicle.speedo", "time.hour"] {
            assert!(!super::denied(id), "{id} must be pinnable");
        }
        // The weather rows are the owner's call: never pinned.
        for id in ["weather.type", "weather.freeze"] {
            assert!(super::denied(id), "{id} must be denied");
        }
        // The system classes are out too.
        for id in ["settings.logs", "menu.scale", "go.people", "mod.bodyfat"] {
            assert!(super::denied(id), "{id} is a system row");
        }
    }

    #[test]
    fn the_pins_round_trip_through_a_real_file() {
        let _file = crate::settings::FILE_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _pins = super::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        super::clear();
        let scratch = crate::settings::settings_file();
        let _ = std::fs::remove_file(&scratch);
        // The real write path's pieces: the rows as the file keeps them,
        // written through, loaded back.
        let rows = super::rows_toml(&[
            super::Pin {
                id: "player.god".into(),
                value: crate::model::Value::Bool(true),
            },
            super::Pin {
                id: "vehicle.speedo_units".into(),
                value: crate::model::Value::Index(1),
            },
            super::Pin {
                id: "time.hour".into(),
                value: crate::model::Value::Number(13.5),
            },
        ]);
        crate::settings::write_through(|doc| {
            doc.set("pin", toml::Value::Array(rows));
        });
        let saved = crate::settings::Settings::load();
        super::load(&saved);
        assert_eq!(super::get("player.god"), Some(crate::model::Value::Bool(true)));
        assert_eq!(
            super::get("vehicle.speedo_units"),
            Some(crate::model::Value::Index(1))
        );
        assert_eq!(super::get("time.hour"), Some(crate::model::Value::Number(13.5)));
        assert_eq!(super::all().len(), 3);
        let _ = std::fs::remove_file(&scratch);
        super::clear();
    }

    #[test]
    fn the_locked_rows_are_exactly_the_drifted_ones() {
        // Money, the relationship, the criminal record: what the game
        // rewrites behind the player's back.
        for id in [
            "gm.relationship",
            "player.bank",
            "player.cash",
            "gm.crim_status",
        ] {
            assert!(super::locked(id), "{id} must be locked");
        }
        // Kept already or static once set: restore-only.
        for id in [
            "vehicle.boost",
            "vehicle.top_speed",
            "player.god",
            "time.hour",
            "player.wanted",
            "weapons.dmg_mult",
            "gm.attr_0_0",
            "player.bodyfat",
        ] {
            assert!(!super::locked(id), "{id} is restore-only");
        }
        // The flag follows the list through pin and unpin.
        let _pins = super::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        super::clear();
        assert!(!super::has_locked());
        super::pin("player.cash", crate::model::Value::Number(5000.0));
        assert!(super::has_locked());
        super::unpin("player.cash");
        assert!(!super::has_locked());
        super::clear();
    }

    #[test]
    fn forged_action_rows_are_denied_at_restore() {
        // A hand-edited file could pin what the menu never would: every
        // action family is skipped when the rows drip back.
        for id in [
            "spawn.model.adder",
            "people.model_0000000000000001",
            "people.spawnped_0000000000000001",
            "people.guards_dismiss",
            "people.slot_save",
            "gm.weapon_12345678",
            "teleport.slot2",
            "teleport.city_ambrosia",
            "code.0",
            "world.clear_area",
            "player.heal",
            "player.drunk",
            "vehicle.repair",
        ] {
            assert!(super::restore_denied(id), "{id} must be restore-denied");
        }
        // The stateful rows the menu does allow stay restorable — the
        // world toggles too: only the world's acts are forged-proof,
        // pinning "No traffic" is a legitimate keep.
        for id in [
            "player.god",
            "vehicle.speedo",
            "time.hour",
            "player.cash",
            "world.no_traffic",
            "world.slow_motion",
        ] {
            assert!(!super::restore_denied(id), "{id} stays restorable");
        }
        // The weather rows are denied at pin time already, and stay so here.
        assert!(super::restore_denied("weather.type"));
    }

    #[test]
    fn values_round_trip_through_the_file_encoding() {
        for v in [
            crate::model::Value::Bool(true),
            crate::model::Value::Index(3),
            crate::model::Value::Number(14.5),
        ] {
            let encoded = super::encode(&v).expect("a value encodes");
            assert_eq!(super::decode(&encoded), Some(v));
        }
        // An action's nothing never encodes — it has no state to keep.
        assert_eq!(super::encode(&crate::model::Value::None), None);
    }
}
