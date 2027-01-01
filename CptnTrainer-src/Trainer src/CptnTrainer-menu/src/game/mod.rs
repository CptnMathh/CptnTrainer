// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The game side: finds the title's image, runs the boot (dormant until the player ped has
//! settled), installs the hook, and holds the state the actions share.
//!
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

mod actions;
pub(crate) mod bodyshape;
mod boost;
mod crashtrap;
mod mem;
mod metaped;
mod natives;
mod pattern;
mod pe;
mod presence;
mod scriptthread;
pub(crate) mod vehguard;
pub(crate) mod vehmods;
mod sites;
mod wallet;

pub(crate) use actions::{
    broken, frames, SPEEDO_GEAR_DRIVE, WEATHER_LABELS, esp_marks, esp_state, extra_saves,
    flush_npc_shape, flush_npc_shape_final, kept_toggles, menu_visibility, noclip_on, renamable,
    rename_slot, WEATHER_EXTRA, WEATHER_GROUPS,
    drop_quarantined, kept_live, trainer_switched, restore_extras, restore_pos_slots, set_esp, set_kept_toggles, set_speedo_colour,
    set_speedo_mode, set_speedo_refresh, set_speedo_size, set_speedo_style, set_speedo_text_colour, set_speedo_units,
    heading, position, race_poll, race_toggle, slot_suffix, speedo, speedo_colour, speedo_dash, speedo_mode, speedo_refresh, speedo_size, speedo_style,
    speedo_text_colour, speedo_units, trainer_cost, trainer_cost_regions, Speedo, weapon_catalog,
    reset_vipose_for_reload,
};

/// The boot's outcome: 0 while the title or the player is waited for (the
/// menu stays shut), then the game actions fully in, or failed for good.
static BOOT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
const BOOT_READY: u8 = 1;
const BOOT_FAILED: u8 = 2;

/// Whether the world was reached — the player ped seen at least once.
/// The dormant trainer's wake signal: in play already, or the loading's
/// tail end that already wires the ped (the ped is created before the
/// fade-in hands over control, so in practice this fires in the loading,
/// not after it).
pub(crate) fn world_reached() -> bool {
    actions::world_reached()
}

/// Whether the game side's boot failed (so far) — the dormancy's
/// wake of last resort: the interface comes up degraded rather than
/// never.
pub(crate) fn boot_failed() -> bool {
    BOOT.load(std::sync::atomic::Ordering::Relaxed) == BOOT_FAILED
}

/// Whether the game side is up but holds its work until the loading is over.
fn entering() -> bool {
    BOOT.load(std::sync::atomic::Ordering::Relaxed) == BOOT_READY && !actions::entered()
}

/// Whether the menu stays shut: the game side is still waiting for the
/// title or for the player. A boot that failed for good opens it, so the
/// player is not left with a trainer that never answers.
pub(crate) fn menu_locked() -> bool {
    BOOT.load(std::sync::atomic::Ordering::Relaxed) == 0 || entering()
}

/// The title module's base in this process, once the driver found it
/// (`*-image-*.dll`, the largest: the game's own executable).
static MODULE_BASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The title module's path on disk, once the driver found it: the
/// details panel reads its version resource for the build string.
#[cfg(windows)]
static MODULE_PATH: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

/// The title build's file version ("V2026.12.01.21-34"), read once from
/// the image's version resource; `None` while the module is not mapped
/// or it has no version info.
#[cfg(windows)]
pub fn title_build() -> Option<String> {
    use std::sync::OnceLock;
    static BUILD: OnceLock<Option<String>> = OnceLock::new();
    let path = MODULE_PATH
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()?;
    BUILD.get_or_init(|| version_string(&path)).clone()
}

#[cfg(not(windows))]
pub fn title_build() -> Option<String> {
    None
}

/// `FileVersion` of the version resource of the file at `path`, through
/// version.dll (GetFileVersionInfo + VerQueryValue on the translation's
/// StringFileInfo block).
#[cfg(windows)]
fn version_string(path: &std::path::Path) -> Option<String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
    };
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: plain Win32 version queries on a null-terminated path.
    unsafe {
        let mut handle = 0u32;
        let size = GetFileVersionInfoSizeW(wide.as_ptr(), &mut handle);
        if size == 0 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        if GetFileVersionInfoW(wide.as_ptr(), 0, size, buf.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let mut trans: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut tlen = 0u32;
        let query = |sub: &str| -> Option<String> {
            let sub: Vec<u16> = OsStr::new(sub)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut len = 0u32;
            if VerQueryValueW(buf.as_ptr().cast(), sub.as_ptr(), &mut ptr, &mut len) == 0
                || ptr.is_null()
                || len < 2
            {
                return None;
            }
            let words = std::slice::from_raw_parts(ptr.cast::<u16>(), (len as usize) / 2);
            let end = words.iter().position(|&c| c == 0).unwrap_or(words.len());
            let text = String::from_utf16_lossy(&words[..end]);
            let text = text.trim_matches('\0').trim().to_owned();
            (!text.is_empty()).then_some(text)
        };
        let trans_name: Vec<u16> = "\\VarFileInfo\\Translation"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        if VerQueryValueW(
            buf.as_ptr().cast(),
            trans_name.as_ptr(),
            &mut trans,
            &mut tlen,
        ) == 0
            || trans.is_null()
            || tlen < 4
        {
            return None;
        }
        let pair = std::slice::from_raw_parts(trans.cast::<u16>(), 2);
        let block = format!(
            "\\StringFileInfo\\{:04x}{:04x}\\FileVersion",
            pair[0], pair[1]
        );
        query(&block).or_else(|| query("\\StringFileInfo\\040904b0\\FileVersion"))
    }
}

/// The title module's file name, once the driver found it: which port's
/// image this is (`darner-image-*.dll`, `victory-image-*.dll`…).
#[cfg(windows)]
pub(crate) fn module_name() -> Option<String> {
    MODULE_PATH
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
}

#[cfg(not(windows))]
pub(crate) fn module_name() -> Option<String> {
    None
}

/// The title module's base, or `None` before the driver found it.
pub(crate) fn module_base() -> Option<usize> {
    match MODULE_BASE.load(std::sync::atomic::Ordering::Relaxed) {
        0 => None,
        base => Some(base),
    }
}

/// A line for the console and the actions' log file.
#[cfg(windows)]
pub(crate) fn log(line: &str) {
    actions::log_pub(line);
}

#[cfg(not(windows))]
pub(crate) fn log(_line: &str) {}

/// Holds every other thread of this process still while it lives: used for
/// the one write to the title's code, which must not be seen half changed.
/// A snapshot of the thread list, so a thread that starts meanwhile is not
/// held (it cannot be inside the title's update before the module exists
/// anyway).
#[cfg(windows)]
pub(crate) struct HeldThreads(Vec<u32>);

#[cfg(windows)]
impl Drop for HeldThreads {
    fn drop(&mut self) {
        resume_all(&self.0);
    }
}

#[cfg(windows)]
fn resume_all(ids: &[u32]) {
    use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};
    for &id in ids {
        // SAFETY: opens the thread of this process for resume only.
        let t = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, id) };
        if !t.is_null() {
            // SAFETY: resumes the suspended thread once.
            unsafe {
                ResumeThread(t);
                windows_sys::Win32::Foundation::CloseHandle(t);
            }
        }
    }
}

/// Suspends every thread but the caller's; the returned guard resumes them.
///
/// Two passes, on purpose: the first counts so the vector's memory is
/// reserved before anything is frozen. An allocation while threads are
/// suspended could need the heap lock one of them holds — the hold
/// would then never lift, and the whole title with it. (Threads born
/// between the passes escape the hold; that window existed either way.)
#[cfg(windows)]
pub(crate) fn hold_threads() -> HeldThreads {
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentThreadId, OpenThread, ResumeThread, SuspendThread, THREAD_SUSPEND_RESUME,
    };
    unsafe extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    // SAFETY: a snapshot of this process's threads; the entry is ours.
    unsafe {
        let me = GetCurrentThreadId();
        let process = GetCurrentProcessId();
        let mut count = 0usize;
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap as isize == -1 {
            return HeldThreads(Vec::new());
        }
        let mut entry: THREADENTRY32 = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        if Thread32First(snap, &mut entry) != 0 {
            loop {
                if entry.th32OwnerProcessID == process && entry.th32ThreadID != me {
                    count += 1;
                }
                if Thread32Next(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        windows_sys::Win32::Foundation::CloseHandle(snap);
        // Sized before the first suspension: no growth can happen while
        // threads are frozen.
        let mut ids = Vec::with_capacity(count + 8);
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap as isize != -1 {
            let mut entry: THREADENTRY32 = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
            if Thread32First(snap, &mut entry) != 0 {
                loop {
                    if entry.th32OwnerProcessID == process && entry.th32ThreadID != me {
                        // SAFETY: opens the thread for suspend only.
                        let t = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                        if !t.is_null() {
                            SuspendThread(t);
                            windows_sys::Win32::Foundation::CloseHandle(t);
                            // The capacity was reserved above; a spurious
                            // extra thread id must never grow the vector
                            // inside the hold.
                            if ids.len() < ids.capacity() {
                                ids.push(entry.th32ThreadID);
                            } else {
                                // SAFETY: not tracked, so not resumed by
                                // the guard: undo the suspension at once.
                                let t = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                                if !t.is_null() {
                                    ResumeThread(t);
                                    windows_sys::Win32::Foundation::CloseHandle(t);
                                }
                            }
                        }
                    }
                    if Thread32Next(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            windows_sys::Win32::Foundation::CloseHandle(snap);
        }
        HeldThreads(ids)
    }
}

/// An executable at least this large carries the title itself. Since
/// LarpMoreBetter links the game into `larp.exe` (about 180 MB mapped)
/// there is no `*-image-*.dll` any more; the hosts that still load one are
/// a few tens of MB.
const GAME_EXE_MIN: usize = 96 * 1024 * 1024;

/// The base of the title's module in this process: the largest of the
/// `*-image-*.dll`s (the game's own executable; the others are its
/// libraries), else the process's own executable when it is large enough
/// to be the title ([`GAME_EXE_MIN`]). From a Toolhelp module snapshot.
#[cfg(windows)]
fn find_module() -> Option<usize> {
    #[cfg(feature = "winmac-native")]
    if let Some(base) = crate::winmac::title_base() { return Some(base); }
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, TH32CS_SNAPMODULE,
        TH32CS_SNAPMODULE32,
    };
    // SAFETY: a snapshot of this process's modules.
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, 0) };
    if snap as isize == -1 {
        return None;
    }
    let mut entry: MODULEENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of::<MODULEENTRY32W>() as u32;
    let mut found = None;
    // The snapshot lists the process's executable first.
    let mut exe = None;
    let mut first = true;
    // SAFETY: filled by the snapshot calls.
    unsafe {
        if Module32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .szModule
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szModule.len());
                let name = String::from_utf16_lossy(&entry.szModule[..len]).to_ascii_lowercase();
                if std::mem::take(&mut first) && entry.modBaseSize as usize >= GAME_EXE_MIN {
                    let plen = entry
                        .szExePath
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExePath.len());
                    exe = Some((
                        entry.modBaseAddr as usize,
                        entry.modBaseSize as usize,
                        String::from_utf16_lossy(&entry.szExePath[..plen]),
                    ));
                }
                // Any port's image: `*-image-*.dll`, `darner-image-*.dll`,
                // `foxhound-image-*.dll`… the game's executable is always the
                // largest of them.
                if name.contains("-image-")
                    && name.ends_with(".dll")
                    && found
                        .as_ref()
                        .is_none_or(|(_, size, _)| entry.modBaseSize as usize > *size)
                {
                    let plen = entry
                        .szExePath
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExePath.len());
                    found = Some((
                        entry.modBaseAddr as usize,
                        entry.modBaseSize as usize,
                        String::from_utf16_lossy(&entry.szExePath[..plen]),
                    ));
                }
                if Module32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
    }
    unsafe { CloseHandle(snap) };
    let found = found.or(exe);
    #[cfg(windows)]
    if let Some((_, _, path)) = &found {
        *MODULE_PATH.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(std::path::PathBuf::from(path));
    }
    found.map(|(base, _, _)| base)
}

/// The mapped title image, once it is there and parses as a PE32+.
#[cfg(windows)]
fn title_image() -> Option<(usize, pe::Image)> {
    let base = find_module()?;
    pe::parse(base).map(|info| (base, info))
}

#[cfg(feature = "winmac-native")]
pub(crate) fn set_native_title(base: usize) -> Result<(), &'static str> {
    if pe::parse(base).is_none() { return Err("WinMac title is not a readable PE32+ image"); }
    let mut args = std::env::args_os();
    if args.by_ref().any(|arg| arg == "--execute") {
        *MODULE_PATH.lock().unwrap_or_else(|e| e.into_inner()) = args.next().map(std::path::PathBuf::from);
    }
    Ok(())
}

/// The module-wait thread's handle, kept so the shutdown can wait it
/// out — it must not still run when this module unloads.
static WAIT_THREAD: std::sync::Mutex<Option<std::thread::JoinHandle<()>>> =
    std::sync::Mutex::new(None);

/// How long the title's module is looked for twice a second.
#[cfg(windows)]
const FAST_SEARCH: std::time::Duration = std::time::Duration::from_secs(120);

/// The wait between two tries once something was not found.
#[cfg(windows)]
const RETRY_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// Sleeps `pause` in short slices, so a shutdown never waits a whole
/// minute for this thread. `false` when the trainer is quitting.
#[cfg(windows)]
fn pause_unless_quitting(pause: std::time::Duration) -> bool {
    let until = std::time::Instant::now() + pause;
    loop {
        if actions::quit_requested() {
            return false;
        }
        let left = until.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return true;
        }
        std::thread::sleep(left.min(std::time::Duration::from_millis(250)));
    }
}

/// Starts the game actions: a thread that waits for the title's module,
/// finds the places of [`sites`], hooks the cheat update and starts the
/// actions. Returns at once; everything after is logged to
/// `%TEMP%\CptnTrainer-actions\log.txt`.
pub fn start() {
    if !sites::wanted() {
        // No game side at all: there is nothing for the dormancy to
        // wait on — the interface may come up at once.
        BOOT.store(BOOT_FAILED, std::sync::atomic::Ordering::Relaxed);
        return;
    }
    #[cfg(windows)]
    {
        let spawned = std::thread::Builder::new()
            .name("CptnTrainer-game-actions".into())
            .spawn(|| {
                // This whole boot sequence — scanning the title's image for
                // its sites and native handlers, patching the hook in —
                // is CPU-bound and runs on its own thread already, off the
                // game's, but a normal-priority scan still competes with
                // it for the core(s) it needs: on a modest CPU that showed
                // as the camera stuttering for a second or two right as
                // the trainer activated. Below normal priority, the game's
                // own threads are scheduled first whenever they want the
                // CPU, and this one just takes whatever is left over — a
                // little slower itself, never at the game's expense.
                {
                    use windows_sys::Win32::System::Threading::{
                        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
                    };
                    // SAFETY: a plain call on this thread's own handle.
                    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
                }
                // The module is mapped before the first frame: look twice a
                // second for two minutes, then once a minute for as long as
                // the game runs — giving up would leave the cheats asleep
                // for the whole session.
                let started = std::time::Instant::now();
                let mut late_tries = 0u32;
                while !actions::quit_requested() {
                    if let Some((base, info)) = title_image() {
                        MODULE_BASE.store(base, std::sync::atomic::Ordering::Relaxed);
                        // Nothing of the title is rewritten until the
                        // player says they are in game: no delay or frame
                        // count is right on every computer.
                        // SAFETY: `base`/`info` describe the mapped image.
                        let Some(mut sites) = (unsafe { wait_for_activation(base, &info) }) else {
                            return;
                        };
                        // The install happens once, so what the hook needs is
                        // checked first, again every minute until it is there.
                        // The scan made before the wait serves again: done over
                        // at the wake, it kept the memory busy for seconds just
                        // as the player began to play.
                        let mut checks = 1u32;
                        loop {
                            let needed = [sites::Site::HookCall, sites::Site::CheatsUpdate, sites::Site::Defer];
                            if needed.iter().all(|&site| sites.get(site).is_some()) || forced() {
                                break;
                            }
                            log(&format!(
                                "boot: the hook's places are not all there (check {checks}) — looking again in a minute"
                            ));
                            checks += 1;
                            if !pause_unless_quitting(RETRY_EVERY) {
                                return;
                            }
                            // SAFETY: a read-only scan of the mapped image.
                            sites = unsafe { sites::find(base, &info) };
                        }
                        // SAFETY: `base` is the mapped image `info` was parsed
                        // from; `install` holds every other thread for its one
                        // patch to the title's code.
                        let (found, hooked) = unsafe {
                            sites::install(base, sites, actions::frame_hook as *const () as usize)
                        };
                        // SAFETY: the sites were found in this image and the
                        // hook is in (or `start` says why not); the natives'
                        // scan only reads the image.
                        unsafe { actions::start(base, &info, found, hooked) };
                        BOOT.store(
                            if actions::game_on() {
                                BOOT_READY
                            } else {
                                BOOT_FAILED
                            },
                            std::sync::atomic::Ordering::Relaxed,
                        );
                        // The money scan is not started here: it runs only on
                        // demand, when the menu first asks about the money.
                        if actions::game_on() {
                            wait_for_entry();
                        }
                        return;
                    }
                    let pause = if started.elapsed() < FAST_SEARCH {
                        std::time::Duration::from_millis(500)
                    } else {
                        late_tries += 1;
                        log(&format!(
                            "the title's module was not found (try {late_tries}) — trying again in a minute"
                        ));
                        RETRY_EVERY
                    };
                    if !pause_unless_quitting(pause) {
                        return;
                    }
                }
            });
        match spawned {
            Ok(thread) => {
                *WAIT_THREAD.lock().unwrap_or_else(|e| e.into_inner()) = Some(thread);
            }
            Err(_) => {
                log("the game actions' thread could not be started");
                // No thread will ever publish the boot: without this the
                // dormancy sleeps forever — the degraded wake, as everywhere.
                BOOT.store(BOOT_FAILED, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = ();
}

/// The hook is given this long to run once.
#[cfg(windows)]
const HOOK_SILENT: std::time::Duration = std::time::Duration::from_secs(15);

/// Once hooked, until the player is in the game (the hook looks for it) or
/// asks for the cheats.
#[cfg(windows)]
fn wait_for_entry() {
    let hooked = std::time::Instant::now();
    let mut was_down = true;
    let mut told = false;
    while !actions::entered() && !actions::quit_requested() {
        let down = activation_key();
        let pressed = down && !was_down;
        was_down = down;
        if forced() || ACTIVATE.swap(false, std::sync::atomic::Ordering::Relaxed) || pressed {
            actions::enter("activation asked");
        }
        if !told && hooked.elapsed() >= HOOK_SILENT && actions::frames() == 0 {
            told = true;
            log("boot: the hook is in but the title's update has not come through it yet");
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
}

static ACTIVATE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static WAITING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The player's F8: once pressed, every boot gate gives way and the trainer
/// forces itself on with the detection bypassed -- "works blind", the player
/// taking the risk on a build the patterns do not fit. Never cleared, so one
/// press carries through all the waits that follow, and nothing wakes on its
/// own any more: only this does.
#[cfg(windows)]
static FORCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the player has forced the trainer on with F8.
#[cfg(windows)]
pub(super) fn forced() -> bool {
    FORCE.load(std::sync::atomic::Ordering::Relaxed)
}

/// How long the same player ped must stand before the cheats wake on
/// their own. A stability proof on the clock, not a frame count: any
/// change of ped, or its absence, starts it over.
#[cfg(windows)]
const SETTLE: std::time::Duration = std::time::Duration::from_secs(12);
/// The same for a ped whose place in the world cannot be read: it may still
/// be loading.
#[cfg(windows)]
const UNPLACED: std::time::Duration = std::time::Duration::from_secs(30);

/// Whether the ped has a place in the world yet (a memory read).
#[cfg(windows)]
fn placed(ped: u64) -> bool {
    mem::read_vec(ped as usize + sites::ENTITY_POSITION_AT, 12).is_some_and(|b| {
        let at = |i: usize| f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let (x, y, z) = (at(0), at(4), at(8));
        [x, y, z].iter().all(|v| v.is_finite() && v.abs() < 100_000.0) && (x, y) != (0.0, 0.0)
    })
}

/// The player's "now" (the menu row; F8 does the same), ahead of the
/// automatic wake.
pub(crate) fn request_activation() {
    #[cfg(windows)]
    FORCE.store(true, std::sync::atomic::Ordering::Relaxed);
    ACTIVATE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the game side is asleep, waiting for the player.
pub(crate) fn waiting_activation() -> bool {
    WAITING.load(std::sync::atomic::Ordering::Relaxed) || entering()
}

/// F8 down, with the game in front.
#[cfg(windows)]
fn activation_key() -> bool {
    #[cfg(feature = "winmac-native")]
    return crate::winmac::down(0x77);
    #[cfg(not(feature = "winmac-native"))]
    {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F8};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut front = 0u32;
    // SAFETY: plain window and key queries.
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut front);
        front == GetCurrentProcessId()
            && (GetAsyncKeyState(i32::from(VK_F8)) < 0 || crate::knobs::ll_key(VK_F8 as u8))
    }
    }
}

/// Sleeps until the player ped has stood unchanged in the world for
/// [`SETTLE`] ([`UNPLACED`] where its place cannot be read), or the
/// player asks for the cheats with a ped there (memory reads only).
/// Answers the places found in the image; `None` when the trainer is
/// quitting.
///
/// # Safety
/// `base` is the mapped image `info` describes.
#[cfg(windows)]
unsafe fn wait_for_activation(base: usize, info: &pe::Image) -> Option<sites::Sites> {
    use std::sync::atomic::Ordering::Relaxed;
    // SAFETY: a read-only scan of the image's code.
    let mut sites = unsafe { sites::find(base, info) };
    let mut place = sites.get(sites::Site::PlayerPed);
    let mut scanned = std::time::Instant::now();
    if place.is_none() {
        log("boot: the player ped's place was not found — looking again every minute (F8 wakes the cheats)");
    }
    log("boot: asleep — nothing of the game is touched until the player ped holds still");
    WAITING.store(true, Relaxed);
    let mut was_down = true;
    let mut seen: Option<(u64, std::time::Instant)> = None;
    // Since when that same ped has had a place in the world.
    let mut stands: Option<std::time::Instant> = None;
    loop {
        if actions::quit_requested() {
            return None;
        }
        let down = activation_key();
        let pressed = down && !was_down;
        was_down = down;
        if place.is_none() && scanned.elapsed() >= RETRY_EVERY {
            // SAFETY: as above, a read-only scan.
            sites = unsafe { sites::find(base, info) };
            place = sites.get(sites::Site::PlayerPed);
            scanned = std::time::Instant::now();
        }
        let ped = place
            .and_then(|at| mem::read_u64(base + at))
            .filter(|&p| mem::plausible_ptr(p as usize));
        if ped != seen.map(|(before, _)| before) {
            stands = None;
        }
        stands = ped
            .filter(|&p| placed(p))
            .map(|_| stands.unwrap_or_else(std::time::Instant::now));
        seen = match (ped, seen) {
            (Some(now), Some((before, since))) if now == before => Some((before, since)),
            (Some(now), _) => Some((now, std::time::Instant::now())),
            (None, _) => None,
        };
        let settled = stands.is_some_and(|since| since.elapsed() >= SETTLE)
            || seen.is_some_and(|(_, since)| since.elapsed() >= UNPLACED);
        let asked = ACTIVATE.swap(false, Relaxed) || pressed;
        if asked {
            FORCE.store(true, Relaxed);
        }
        // F8 is the player's own override and the one escape that must always
        // answer: it wakes even when no ped reads, so a build where the ped
        // pointer stays null cannot lock the menu for good. Nothing wakes on
        // its own after a delay any more -- only the player's F8 does.
        if settled || asked {
            WAITING.store(false, Relaxed);
            log(if settled {
                "boot: the player ped has settled — hooking now"
            } else {
                "boot: activation asked — hooking now"
            });
            if !settled {
                actions::enter("activation asked");
            }
            return Some(sites);
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
}

/// The injected build's way out for the game actions: the queue stops, the
/// title's call site is put back the way it was, and the threads already
/// inside the hook are outwaited — the hook's stub and closure pages are
/// never freed, so nothing a preempted thread can resume into is gone.
/// Answers whether the title is clean — `false` when the call site could
/// not be put back or a thread would not leave, in which case this
/// module must stay loaded.
pub fn shutdown() -> bool {
    actions::quit();
    // The module-wait thread, when it is still looking for the title:
    // it must not outlive the module it runs in.
    if let Some(thread) = WAIT_THREAD
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
    {
        let _ = thread.join();
    }
    #[cfg(windows)]
    unsafe {
        actions::shutdown_vipose();
        // The script-thread hook first: restored after the drain (the
        // drain's own natives need it), before the cheat-update hook —
        // an unrestored one jumps into this module's empty space every
        // frame once unloaded.
        let scripts_clear = scriptthread::uninstall();
        let clean = sites::uninstall();
        // Entries the title's deferred queue still holds must find a
        // `ret`, not this module's code, once it is gone.
        actions::quiet_closures();
        // The quiescence the unload stands on: the call sites are
        // restored, so no thread can newly enter — but a thread already
        // inside the frame hook or a running deferred says nothing
        // through the sites. Every one of them is counted, and the
        // module may only unmap once the last one left. Two seconds is
        // frames upon frames; a timeout means something is stuck and
        // the module stays loaded inert instead of unmapping under it.
        // No fixed sleep can replace this: a preempted thread does not
        // care about our delays.
        let hooks_clear = actions::wait_hooks_settled(2000);
        if !hooks_clear {
            crate::game::log(
                "game actions   shutdown: a thread is still inside the hook — staying loaded",
            );
        }
        // The presence thread is this module's code too: it leaves
        // before the unload, or the unload does not happen.
        let presence_gone = crate::discord::stop();
        // The crash trap's handler is this module's code as well.
        crashtrap::uninstall();
        // A job still inside the module when it unmapped was the
        // uninject crash: staying loaded inert beats taking the game
        // down — the hooks are restored either way, so nothing of the
        // trainer shows any more.
        return clean && scripts_clear && hooks_clear && presence_gone;
    }
    #[cfg(not(windows))]
    {
        let _ = ();
        true
    }
}
