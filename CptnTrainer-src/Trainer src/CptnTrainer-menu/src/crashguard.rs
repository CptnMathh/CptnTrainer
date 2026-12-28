// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The crash guard. What was switched on last is written down and crossed
//! out a few seconds later. A note still there at the next start means the
//! game closed right after it: that row goes into quarantine, and nothing
//! switches it on by itself again (pins, kept switches) until the player
//! does. A crash inside the title cannot be caught from here; this only
//! keeps one from coming back at every launch.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::cell::Cell;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How long a row has to stay harmless to be crossed out.
const WINDOW: Duration = Duration::from_secs(8);

struct State {
    /// The row written down, and when.
    armed: Option<(String, Instant)>,
    quarantine: BTreeSet<String>,
    /// The row the message at the next menu opening names.
    notice: Option<String>,
}

static STATE: Mutex<State> = Mutex::new(State {
    armed: None,
    quarantine: BTreeSet::new(),
    notice: None,
});
/// Whether a row is written down: the frame's cheap read.
static ARMED: AtomicBool = AtomicBool::new(false);

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn last_file() -> PathBuf {
    crate::settings::dir().join("CptnTrainer-lastaction.txt")
}

fn quarantine_file() -> PathBuf {
    crate::settings::dir().join("CptnTrainer-quarantine.txt")
}

fn save(list: &BTreeSet<String>) {
    let text: String = list.iter().map(|id| format!("{id}\n")).collect();
    let _ = std::fs::write(quarantine_file(), text);
}

/// Rows that only draw or navigate: nothing in them reaches the title.
fn harmless(id: &str) -> bool {
    ["menu.", "settings.", "display.", "go.", "misc.screenshot"]
        .iter()
        .any(|p| id.starts_with(p))
}

/// Once at startup, before anything is restored. The row of a session that
/// ended inside its window, if any.
pub fn boot() -> Option<String> {
    let mut s = state();
    s.quarantine = std::fs::read_to_string(quarantine_file())
        .map(|t| t.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default();
    let culprit = std::fs::read_to_string(last_file())
        .ok()
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())?;
    let _ = std::fs::remove_file(last_file());
    if s.quarantine.insert(culprit.clone()) {
        save(&s.quarantine);
    }
    s.notice = Some(culprit.clone());
    Some(culprit)
}

/// Who asks for a row on this thread right now.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Asker {
    Player,
    /// The boot's restore of the pins: guarded, but its failures are
    /// retried, not shown.
    Restore,
    /// The locked pins' keeper: the same values again and again, nothing a
    /// crash could be blamed on.
    Keeper,
}

thread_local! {
    static ASKER: Cell<Asker> = const { Cell::new(Asker::Player) };
}

/// Runs `job` with its rows asked for by `who`.
pub fn on_behalf<T>(who: Asker, job: impl FnOnce() -> T) -> T {
    struct Back(Asker);
    impl Drop for Back {
        fn drop(&mut self) {
            ASKER.with(|a| a.set(self.0));
        }
    }
    let _back = Back(ASKER.with(|a| a.replace(who)));
    job()
}

/// Whether the player asks, not one of the trainer's own rounds.
pub fn by_player() -> bool {
    ASKER.with(Cell::get) == Asker::Player
}

/// The player (or a pin) switches `id` on: written down until [`tick`]
/// crosses it out.
pub fn arm(id: &str) {
    if harmless(id) || ASKER.with(Cell::get) == Asker::Keeper {
        return;
    }
    remember_path();
    let mut s = state();
    let same = ARMED.load(Ordering::Relaxed) && s.armed.as_ref().is_some_and(|(a, _)| a == id);
    s.armed = Some((id.to_owned(), Instant::now()));
    ARMED.store(true, Ordering::Relaxed);
    // A held arrow asks many times a second: one write is enough.
    if !same {
        let _ = std::fs::create_dir_all(crate::settings::dir());
        let _ = std::fs::write(last_file(), id);
    }
}

/// Every frame of the title: the row written down survived its window.
pub fn tick() {
    if !ARMED.load(Ordering::Relaxed) {
        return;
    }
    let Ok(mut s) = STATE.try_lock() else { return };
    if s.armed.as_ref().is_some_and(|(_, at)| at.elapsed() >= WINDOW) {
        s.armed = None;
        ARMED.store(false, Ordering::Relaxed);
        let _ = std::fs::remove_file(last_file());
    }
}

/// The trainer leaves cleanly: nothing to blame.
pub fn disarm() {
    state().armed = None;
    ARMED.store(false, Ordering::Relaxed);
    let _ = std::fs::remove_file(last_file());
}

/// The note's path ready for [`leaving`], which may not allocate.
static LAST_PATH: OnceLock<Vec<u16>> = OnceLock::new();

fn remember_path() {
    #[cfg(windows)]
    LAST_PATH.get_or_init(|| {
        use std::os::windows::ffi::OsStrExt;
        last_file().as_os_str().encode_wide().chain(Some(0)).collect()
    });
}

/// When the title last faulted, in the system's milliseconds; 0 never.
static FAULT_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn clock_ms() -> u64 {
    #[cfg(windows)]
    // SAFETY: takes nothing, answers a number.
    return unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    #[cfg(not(windows))]
    0
}

/// A fault was seen on its way through: an end right after it is no clean one.
pub fn faulted() {
    FAULT_AT.store(clock_ms().max(1), Ordering::Relaxed);
}

/// The process ends on its own terms (the title's way out, not a crash):
/// nothing to blame. Called while the process goes down, so it takes no
/// lock and allocates nothing.
pub fn leaving() {
    let fault = FAULT_AT.load(Ordering::Relaxed);
    if fault != 0 && clock_ms().saturating_sub(fault) < 15_000 {
        return;
    }
    if !ARMED.swap(false, Ordering::Relaxed) {
        return;
    }
    #[cfg(windows)]
    if let Some(path) = LAST_PATH.get() {
        // SAFETY: a null-terminated path that lives as long as the module.
        unsafe { windows_sys::Win32::Storage::FileSystem::DeleteFileW(path.as_ptr()) };
    }
}

/// Whether `id` must not be switched on by itself.
pub fn quarantined(id: &str) -> bool {
    state().quarantine.contains(id)
}

/// The player switches `id` on themselves: it gets its chance back.
pub fn forgive(id: &str) {
    let mut s = state();
    if s.quarantine.remove(id) {
        save(&s.quarantine);
    }
}

/// Empties the quarantine; how many rows it held.
pub fn clear() -> usize {
    let mut s = state();
    let n = s.quarantine.len();
    s.quarantine.clear();
    save(&s.quarantine);
    n
}

/// The row the player is owed a message about, once.
pub fn take_notice() -> Option<String> {
    state().notice.take()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_that_dies_inside_the_window_quarantines_its_last_row() {
        arm("sbx.gun");
        assert_eq!(boot().as_deref(), Some("sbx.gun"));
        assert!(quarantined("sbx.gun"));
        forgive("sbx.gun");
        assert!(!quarantined("sbx.gun"));
        arm("menu.scale");
        assert_eq!(boot(), None);
        // The keeper's rounds are never blamed, a clean exit neither.
        on_behalf(Asker::Keeper, || arm("gm.relationship"));
        assert_eq!(boot(), None);
        assert!(by_player());
        arm("sbx.gun");
        disarm();
        assert_eq!(boot(), None);
    }
}
