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

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

use crate::actions::Player;
use crate::font::FontSource;
use crate::input::{Held, Keys};
use crate::knobs;
use crate::model::{Backend, Input, Menu, Value, View};
use crate::paint::{Fonts, Layers, paint};
use crate::tree::{CptnTrainer, MODS, pages_with_mods};

/// Rows shown at once.
pub const VISIBLE: usize = 11;

/// Maps the three closed-menu preset chords. Requiring exactly one number
/// avoids choosing a preset when a second number key is held accidentally.
fn preset_for_chord(f6: bool, digits: [bool; 3]) -> Option<&'static str> {
    if !f6 || digits.into_iter().filter(|down| *down).count() != 1 {
        return None;
    }
    match digits {
        [true, false, false] => Some("preset.drive"),
        [false, true, false] => Some("preset.chaos"),
        [false, false, true] => Some("preset.calm"),
        _ => None,
    }
}

/// Whether the menu is on: unless `CPTNTRAINER_MENU=0`.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("CPTNTRAINER_MENU").is_none_or(|v| v != "0") && trainer_env()
    })
}

/// `CPTNTRAINER_TRAINER` as the environment gives it, read live each time:
/// on unless set to `0`, `OFF`, `false` or `no` (any case). Reading it
/// per call is cheap and keeps the check honest.
fn trainer_env() -> bool {
    std::env::var_os("CPTNTRAINER_TRAINER").is_none_or(|v| {
        !matches!(
            v.to_string_lossy().to_ascii_lowercase().as_str(),
            "0" | "off" | "false" | "no"
        )
    })
}

/// The Settings page's own switch for this run (the env var cannot
/// change under a running process; this can).
static TRAINER_ON: AtomicBool = AtomicBool::new(true);

/// The FPS panel's switch (`display.panel`): the menu's own, always there.
static FPS_HUD_ON: AtomicBool = AtomicBool::new(false);

/// Whether the trainer's cheats may run this instant: `CPTNTRAINER_TRAINER`
/// allows it and the Settings switch is on. The menu itself stays
/// reachable either way, so the switch can be flipped back.
pub fn trainer_enabled() -> bool {
    trainer_env() && TRAINER_ON.load(Ordering::Relaxed)
}

/// Flips the Settings switch (`settings.trainer`).
pub fn set_trainer(on: bool) {
    TRAINER_ON.store(on, Ordering::Relaxed);
}

/// Whether the menu starts open on its first page: `CPTNTRAINER_MENU_OPEN=1`
/// (a test that cannot press the toggle keys sees it, and what it keeps from the title,
/// from the first present).
fn opens_at_start(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|v| v == "1")
}

/// The height of the picture presented, for the menu's scale.
static HEIGHT: AtomicU32 = AtomicU32::new(1080);
/// The details panel's switch (`display.details`).
static DETAILS_HUD_ON: AtomicBool = AtomicBool::new(false);
/// The presented picture's size in pixels (w << 32 | h), told by the
/// presenter each tick — the details panel's output resolution.
static OUTPUT: AtomicU64 = AtomicU64::new(0);

/// The presented picture's size, for the details panel's output line.
pub fn set_output(width: u32, height: u32) {
    if width != 0 && height != 0 {
        OUTPUT.store(
            (u64::from(width) << 32) | u64::from(height),
            Ordering::Relaxed,
        );
    }
}

/// The presented picture's size last told to [`set_output`].
pub(crate) fn output_size() -> Option<(u32, u32)> {
    let packed = OUTPUT.load(Ordering::Relaxed);
    (packed != 0).then(|| ((packed >> 32) as u32, packed as u32))
}

/// The newest picture of the menu and its number.
static PAINTED: Mutex<(u64, Option<Arc<Layers>>)> = Mutex::new((0, None));

/// Whether the menu is open.
pub fn is_open() -> bool {
    knobs::work() & knobs::DRAW != 0
}

/// What a present draws.
pub struct Frame {
    /// Changes whenever the picture does.
    pub version: u64,
    pub layers: Arc<Layers>,
    /// Where its top-left corner goes on the picture, for an overlay that
    /// has its own place (the Lua mods'); `None`: the menu's corner.
    pub origin: Option<(i32, i32)>,
}

/// The height of the picture presented: the menu is painted for it. Told
/// when the presenter is made or its size changes, and by [`frame`].
pub fn set_height(height: u32) {
    if HEIGHT.load(Ordering::Relaxed) != height {
        HEIGHT.store(height, Ordering::Relaxed);
    }
}

/// The menu's picture while it is open, for a present of a picture
/// `height` lines high. A present asks [`knobs::work`] first and comes here
/// only when that says [`knobs::DRAW`].
pub fn frame(height: u32) -> Option<Frame> {
    set_height(height);
    if !is_open() {
        return None;
    }
    let painted = PAINTED.lock().unwrap_or_else(|e| e.into_inner());
    let layers = painted.1.clone()?;
    Some(Frame {
        version: painted.0,
        layers,
        origin: None,
    })
}

/// Set by [`shutdown`]: the menu's and the panel's loops see it at their
/// next tick and return — the injected build's way out.
static QUIT: AtomicBool = AtomicBool::new(false);

/// The threads [`start`] made, kept so [`shutdown`] can wait on them.
static THREADS: Mutex<Vec<std::thread::JoinHandle<()>>> = Mutex::new(Vec::new());

/// Whether the shutdown was asked for (the game actions' thread reads it
/// too, to stop queueing work).
pub(crate) fn quit_requested() -> bool {
    QUIT.load(Ordering::Relaxed)
}

/// Stops the menu's and the FPS panel's threads and waits for them: the
/// injected build calls it before it restores the title and unloads.
/// The game actions' side is [`crate::game::shutdown`]'s.
pub fn shutdown() {
    QUIT.store(true, Ordering::Relaxed);
    let threads = std::mem::take(&mut *THREADS.lock().unwrap_or_else(|e| e.into_inner()));
    for thread in threads {
        let _ = thread.join();
    }
}

/// The height of the picture presented last told to [`set_height`].
pub(crate) fn height() -> u32 {
    HEIGHT.load(Ordering::Relaxed)
}

/// The scale for a picture `height` lines high.
pub fn scale_for(height: u32) -> f32 {
    (height.max(1) as f32 / 1080.0 * knobs::MENU_SCALE.get()).max(0.25)
}

/// Starts the menu's thread (once; nothing when disabled or off Windows).
/// The presenter calls it when it is made.
pub fn start() {
    static STARTED: Once = Once::new();
    if !enabled() {
        return;
    }
    STARTED.call_once(|| {
        knobs::FPS_HUD.provide(
            || FPS_HUD_ON.load(Ordering::Relaxed),
            |on| {
                FPS_HUD_ON.store(on, Ordering::Relaxed);
                Ok(())
            },
        );
        knobs::DETAILS_HUD.provide(
            || DETAILS_HUD_ON.load(Ordering::Relaxed),
            |on| {
                DETAILS_HUD_ON.store(on, Ordering::Relaxed);
                Ok(())
            },
        );
        // The saved settings (`CptnTrainer-Setting.txt`): the panels and
        // the log toggle back on as they were left; the menu's position
        // loads on its first read.
        let saved = crate::settings::load();
        let _ = knobs::FPS_HUD.set(crate::settings::flag(&saved, "fps_panel"));
        let _ = knobs::DETAILS_HUD.set(crate::settings::flag(&saved, "details_panel"));
        #[cfg(windows)]
        crate::game::set_speedo(crate::settings::flag(&saved, "speedo"));
        #[cfg(windows)]
        crate::game::set_esp(
            crate::settings::get(&saved, "esp_mode")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0),
            crate::settings::get(&saved, "esp_range")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1),
        );
        {
            // Only the black bars off-switch persists across sessions;
            // the other cheats always start off.
            let mut on = [false; 6];
            on[5] = crate::settings::flag(&saved, "no_bars");
            crate::game::set_kept_toggles(on);
            crate::game::restore_pos_slots(&saved);
            crate::game::restore_extras(&saved);
        }
        // Logs default on; only an explicit 0/false/off turns them off.
        crate::settings::set_logs(
            !crate::settings::get(&saved, "logs")
                .is_some_and(|v| matches!(v, "0" | "false" | "off")),
        );
        crate::knobs::set_pad_backend(
            crate::settings::get(&saved, "pad_input")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0),
        );
        #[cfg(windows)]
        {
            crate::game::start();
            for spawned in [
                std::thread::Builder::new()
                    .name("CptnTrainer-menu".into())
                    .spawn(run),
                std::thread::Builder::new()
                    .name("CptnTrainer-fps-hud".into())
                    .spawn(hud),
            ] {
                if let Ok(thread) = spawned {
                    THREADS
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(thread);
                }
            }
        }
    });
}

/// The system's RAM in use and installed, GB (0, 0 when unreadable).
#[cfg(windows)]
fn system_ram_gb() -> (f64, f64) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: a valid struct of its declared size.
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 || m.ullTotalPhys == 0 {
        return (0.0, 0.0);
    }
    (
        (m.ullTotalPhys - m.ullAvailPhys) as f64 / 1e9,
        m.ullTotalPhys as f64 / 1e9,
    )
}

/// One value of the game's own saved settings
/// (`%LOCALAPPDATA%\victory\victory-settings.txt`, `KEY=VALUE` lines,
/// `#` comments, an empty value unset) — re-read on every call: the
/// file is small and the panel asks twice a second, so a change the
/// F1 menu just wrote shows at once. The process's own environment
/// wins when it carries the key (what the engine was launched with).
#[cfg(windows)]
fn game_setting(key: &str) -> Option<String> {
    if let Ok(v) = std::env::var(key) {
        let v = v.trim().to_owned();
        if !v.is_empty() {
            return Some(v);
        }
    }
    let path = crate::settings::dir()
        .parent()
        .map(|d| d.join("victory").join("victory-settings.txt"))?;
    let text = std::fs::read_to_string(path).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            let v = v.trim();
            if !v.is_empty() {
                return Some(v.to_owned());
            }
        }
    }
    None
}

/// The processor's share of the system's time, 0 to 100 (from the last
/// sample; the first is 0).
#[cfg(windows)]
fn cpu_percent() -> f32 {
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    let mut idle = std::mem::MaybeUninit::<windows_sys::Win32::Foundation::FILETIME>::uninit();
    let mut kern = std::mem::MaybeUninit::<windows_sys::Win32::Foundation::FILETIME>::uninit();
    let mut user = std::mem::MaybeUninit::<windows_sys::Win32::Foundation::FILETIME>::uninit();
    // SAFETY: three out-pointers to FILETIMEs.
    if unsafe { GetSystemTimes(idle.as_mut_ptr(), kern.as_mut_ptr(), user.as_mut_ptr()) } == 0 {
        return 0.0;
    }
    let t = |ft: std::mem::MaybeUninit<windows_sys::Win32::Foundation::FILETIME>| -> u64 {
        let ft = unsafe { ft.assume_init() };
        (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
    };
    let (idle, kern, user) = (t(idle), t(kern), t(user));
    static LAST: std::sync::Mutex<Option<(u64, u64, u64)>> = std::sync::Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let busy = kern + user - idle;
    let total = kern + user;
    let pct = match *last {
        Some((_, pb, pt)) if total > pt => {
            let d_busy = busy - pb;
            let d_total = total - pt;
            if d_total > 0 {
                (d_busy as f64 / d_total as f64 * 100.0) as f32
            } else {
                0.0
            }
        }
        _ => 0.0,
    };
    *last = Some((idle, busy, total));
    pct
}

/// A labelled row of the details panel: the name dim at `x`, the value
/// bright at `vx` — the columns the panel measured.
#[cfg(windows)]
fn row(cmds: &mut Vec<crate::overlay::Cmd>, x: f32, y: f32, vx: f32, label: &str, value: &str) {
    use crate::overlay::Cmd;
    cmds.push(Cmd::Text {
        x,
        y,
        text: label.into(),
        size: 14.0,
        colour: [150, 145, 165, 255],
    });
    cmds.push(Cmd::Text {
        x: vx,
        y,
        text: value.into(),
        size: 14.0,
        colour: [238, 230, 244, 255],
    });
}

/// A separator between the details panel's sections: a thin orange line.
#[cfg(windows)]
fn separator(cmds: &mut Vec<crate::overlay::Cmd>, x: f32, y: f32, w: f32) {
    cmds.push(crate::overlay::Cmd::Rect {
        x,
        y,
        w,
        h: 1.0,
        colour: [255, 140, 40, 160],
    });
}

/// The FPS panel's thread: twice a second it publishes the corner drawing
/// ([`crate::overlay`]) while `display.panel` is on, and clears it when
/// off; `display.details` adds the big diagnostic readout under it.
#[cfg(windows)]
fn hud() {
    use crate::overlay::{Cmd, publish};
    use crate::probe;
    // The boot note: once per launch, a dozen seconds — how to open the
    // trainer, in plain white at the top left like the FPS panel.
    let mut boot_until = Some(Instant::now() + Duration::from_secs(17));
    let mut last = Instant::now();
    let mut seen = knobs::frames();
    let mut seen_fg = knobs::fg_frames();
    let mut was_on = false;
    let mut was_fps = false;
    let mut was_details = false;
    let mut last_diag = Instant::now();
    let mut pads = crate::poll::Pads::default();
    let mut smooth_speed: Option<f32> = None;
    let mut needle_fill = 0.0_f32;
    let animation_start = Instant::now();
    loop {
        if quit_requested() {
            return;
        }
        // Keep the dashboard animation at display-like cadence while it
        // is visible; the game sample itself is refreshed by the game loop.
        let speedo = crate::game::speedo();
        let esp = crate::game::esp_marks();
        std::thread::sleep(Duration::from_millis(
            if speedo.is_some() {
                33
            } else if !esp.is_empty() {
                50
            } else {
                500
            },
        ));
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().max(0.001);
        let rt = if speedo.is_some() {
            pads.sticks().map(|axes| axes.5).unwrap_or(0.0).clamp(0.0, 1.0)
        } else {
            smooth_speed = None;
            0.0
        };
        let speedo_draw = speedo.map(|(target, top)| {
            let current = smooth_speed.get_or_insert(target);
            // Exponential smoothing removes native sampling steps without
            // making the needle feel disconnected from the accelerator.
            let blend = 1.0 - (-dt * 14.0).exp();
            *current += (target - *current) * blend;
            (*current, top, rt)
        });
        let fps_on = FPS_HUD_ON.load(Ordering::Relaxed);
        let details_on = DETAILS_HUD_ON.load(Ordering::Relaxed);
        if fps_on != was_fps || details_on != was_details {
            diag(&format!(
                "hud: fps_panel={fps_on} details_panel={details_on}"
            ));
            was_fps = fps_on;
            was_details = details_on;
        }
        // The wire only while a panel is on: the producer refreshes its
        // slow fields for `wanted`, nothing otherwise.
        probe::want(fps_on || details_on);
        let wire = if fps_on || details_on {
            probe::snapshot()
        } else {
            None
        };
        // Native FPS: the wire's present count across modules (the DLL's
        // own counters are fed by nothing), else this module's.
        let (frames, fg_frames) = wire
            .map(|w| (w.frames, w.fg_frames))
            .unwrap_or_else(|| (knobs::frames(), knobs::fg_frames()));
        let fps = (frames - seen) as f32 / dt;
        let fg_fps = (fg_frames - seen_fg) as f32 / dt;
        last = now;
        seen = frames;
        seen_fg = fg_frames;
        // Once in a while: what the FPS panel is actually fed, so a
        // stuck counter shows in the log instead of guessing.
        if now.duration_since(last_diag) > Duration::from_secs(10) {
            last_diag = now;
            diag(&format!(
                "hud: fps={fps:.0} fg={fg_fps:.0} frames={frames} fg_frames={fg_frames} wire={}",
                wire.is_some()
            ));
        }
        let boot = boot_until.is_some_and(|t| now < t);
        if boot_until.is_some_and(|t| now >= t) {
            boot_until = None;
        }
        // The noclip hints stay up while it flies, menu closed or not.
        let noclip = crate::game::noclip_on();
        let note = knobs::notice();
        if !fps_on
            && !details_on
            && !boot
            && !noclip
            && note.is_none()
            && speedo_draw.is_none()
            && esp.is_empty()
        {
            if was_on {
                publish(&[]);
                was_on = false;
            }
            continue;
        }
        was_on = true;
        let mut cmds = Vec::new();
        if boot {
            // Plain white, top left — no banner, nothing in the way.
            cmds.push(Cmd::Text {
                x: 16.0,
                y: 14.0,
                text: "Press F4 or Insert; controller RB + A".into(),
                size: 18.0,
                colour: [255, 255, 255, 255],
            });
        }
        if fps_on {
            // Only the rates: native FPS, and the generated one while
            // frame generation puts more frames on screen. The box hugs
            // its text, measured on the glyph atlas.
            let fps_text = if frames == 0 {
                // No frame counter reaches a bare injected DLL: « - »
                // rather than a misleading 0.
                "- FPS".to_owned()
            } else {
                format!("{fps:.0} FPS")
            };
            let fg = (fg_fps > 1.0).then(|| format!("FG {fg_fps:.0} FPS"));
            let w = (text_w(&fps_text, 22.0) + 18.0)
                .max(fg.as_deref().map_or(0.0, |t| text_w(t, 15.0) + 18.0))
                .max(64.0);
            let h = if fg.is_some() { 68.0 } else { 46.0 };
            cmds.extend([
                Cmd::Rect {
                    x: 24.0,
                    y: 48.0,
                    w,
                    h,
                    colour: [12, 10, 18, 165],
                },
                Cmd::Text {
                    x: 32.0,
                    y: 56.0,
                    text: fps_text,
                    size: 22.0,
                    colour: [255, 190, 110, 255],
                },
            ]);
            if let Some(text) = fg {
                cmds.push(Cmd::Text {
                    x: 32.0,
                    y: 84.0,
                    text,
                    size: 15.0,
                    colour: [140, 220, 255, 255],
                });
            }
        }
        if noclip {
            // Plain white box under the FPS panel: the fly controls,
            // PC and pad, for as long as noclip is on.
            cmds.extend([
                Cmd::Rect {
                    x: 24.0,
                    y: 130.0,
                    w: 590.0,
                    h: 80.0,
                    colour: [12, 10, 18, 165],
                },
                Cmd::Text {
                    x: 32.0,
                    y: 139.0,
                    text: "NOCLIP - move: WASD / left stick | up/down: Space/Ctrl or LT/RT".into(),
                    size: 15.0,
                    colour: [255, 255, 255, 255],
                },
                Cmd::Text {
                    x: 32.0,
                    y: 161.0,
                    text: "camera: right stick | speed: Shift x3 | A x10 | B x20 | X x5".into(),
                    size: 15.0,
                    colour: [255, 255, 255, 255],
                },
            ]);
        }
        if let Some(note) = note {
            // A game-side note (a weapon grant that ended): top centre,
            // title-sized — the outcome must read at a glance — and
            // gone after a few seconds.
            let (w, h) = output_size().unwrap_or((1920, 1080));
            let wide = 1080.0 * (w as f32 / h.max(1) as f32);
            let nw = text_w(&note, 44.0);
            let nx = ((wide - nw) / 2.0).max(24.0);
            let ny = 120.0;
            // A black outline under the letters so the note reads on
            // any background: the same text a couple of pixels out on
            // each side, the fill drawn last on top.
            for (ox, oy) in [
                (-2.5, -2.5),
                (0.0, -2.5),
                (2.5, -2.5),
                (-2.5, 0.0),
                (2.5, 0.0),
                (-2.5, 2.5),
                (0.0, 2.5),
                (2.5, 2.5),
            ] {
                cmds.push(Cmd::Text {
                    x: nx + ox,
                    y: ny + oy,
                    text: note.clone(),
                    size: 44.0,
                    colour: [6, 6, 10, 255],
                });
            }
            cmds.push(Cmd::Text {
                x: nx,
                y: ny,
                text: note,
                size: 44.0,
                colour: [255, 200, 120, 255],
            });
        }
        if details_on {
            // A panic here must not kill this thread: the FPS panel and
            // the rest of the HUD share it — it is skipped, logged once.
            let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                details_panel(&mut cmds, wire.as_ref());
            }));
            if built.is_err() {
                static PANICKED: std::sync::atomic::AtomicBool =
                    std::sync::atomic::AtomicBool::new(false);
                if !PANICKED.swap(true, Ordering::Relaxed) {
                    diag("hud: the details panel panicked — skipped, the rest goes on");
                }
            }
        }
        for m in &esp {
            // palmline's ESP frame: a 2 px box in the entity's colour,
            // the distance centred under it, the vehicle's name below.
            let x = m.x * 1920.0;
            let y = m.y * 1080.0;
            let w = m.w * 1920.0;
            let h = m.h * 1080.0;
            let c = [m.colour[0], m.colour[1], m.colour[2], 235];
            let k = 2.0_f32;
            cmds.extend([
                Cmd::Rect {
                    x,
                    y,
                    w,
                    h: k,
                    colour: c,
                },
                Cmd::Rect {
                    x,
                    y: y + h - k,
                    w,
                    h: k,
                    colour: c,
                },
                Cmd::Rect {
                    x,
                    y,
                    w: k,
                    h,
                    colour: c,
                },
                Cmd::Rect {
                    x: x + w - k,
                    y,
                    w: k,
                    h,
                    colour: c,
                },
            ]);
            let cx = x + w / 2.0;
            let tw = text_w(&m.label, 13.0);
            cmds.push(Cmd::Text {
                x: cx - tw / 2.0,
                y: y + h + 2.0,
                text: m.label.clone(),
                size: 13.0,
                colour: c,
            });
            if !m.sub.is_empty() {
                let sw = text_w(&m.sub, 12.0);
                cmds.push(Cmd::Text {
                    x: cx - sw / 2.0,
                    y: y + h + 17.0,
                    text: m.sub.clone(),
                    size: 12.0,
                    colour: c,
                });
            }
        }
        if let Some((kmh, top, rt)) = speedo_draw {
            // A compact analogue instrument with a round dark dial,
            // continuous stroked arc, instrument ticks, and a proper needle.
            let cx = 960.0_f32;
            let pivot_y = 1037.0_f32;
            let radius = 76.0_f32;
            cmds.push(Cmd::SemiCircle {
                x: cx,
                y: pivot_y,
                radius: 91.0,
                colour: [8, 12, 18, 205],
            });
            let speed_text = format!("{kmh:.0}");
            let units = format!("km/h — {:.0} mph", kmh / 1.609_344);
            let pivot_x = cx;
            let actual_fill = (kmh / top).clamp(0.0, 1.0);
            // RT adds a restrained throttle response to the needle. It rises
            // smoothly while held, then returns quickly to the real speed on
            // release and eases into a stable position.
            let needle_target = (actual_fill + rt * 0.105).clamp(0.0, 1.0);
            let response = if rt > 0.025 {
                6.0
            } else if needle_target < needle_fill {
                18.0
            } else {
                3.5
            };
            needle_fill += (needle_target - needle_fill) * (1.0 - (-dt * response).exp());
            let fill = needle_fill.clamp(0.0, 1.0);
            let point = |f: f32, r: f32| {
                let a = std::f32::consts::PI * (1.0 - f);
                (pivot_x + a.cos() * r, pivot_y - a.sin() * r)
            };
            let tint = |f: f32| {
                if f < 0.68 {
                    let t = f / 0.68;
                    [(48.0 + 34.0*t) as u8, (190.0 + 25.0*t) as u8, (178.0 - 45.0*t) as u8, 255]
                } else {
                    let t = ((f - 0.68) / 0.32).clamp(0.0, 1.0);
                    [(82.0 + 157.0*t) as u8, (215.0 - 151.0*t) as u8, (133.0 - 100.0*t) as u8, 255]
                }
            };
            const ARC_STEPS: usize = 96;
            for i in 0..ARC_STEPS {
                let a = i as f32 / ARC_STEPS as f32;
                let b = (i + 1) as f32 / ARC_STEPS as f32;
                let (x1, y1) = point(a, radius);
                let (x2, y2) = point(b, radius);
                let colour = if b <= fill { tint((a + b) * 0.5) } else { [54, 68, 78, 210] };
                cmds.push(Cmd::Line { x1, y1, x2, y2, width: 4.0, colour });
            }

            // Fine divisions every 20 km/h; longer, brighter marks each 100.
            let divisions = (top / 20.0).round().clamp(1.0, 20.0) as usize;
            for i in 0..=divisions {
                let f = i as f32 / divisions as f32;
                let major = i.is_multiple_of(5) || i == divisions;
                let (x1, y1) = point(f, if major { 91.0 } else { 88.0 });
                let (x2, y2) = point(f, if major { 75.0 } else { 81.0 });
                cmds.push(Cmd::Line {
                    x1, y1, x2, y2, width: if major { 2.0 } else { 1.0 },
                    colour: if major { [210, 220, 224, 240] } else { [135, 153, 165, 190] },
                });
            }
            let tw = text_w(&speed_text, 29.0);
            cmds.push(Cmd::Text { x: cx - tw/2.0, y: pivot_y - 51.0, text: speed_text, size: 29.0, colour: [245, 249, 250, 255] });
            let uw = text_w(&units, 12.0);
            cmds.push(Cmd::Text { x: cx - uw/2.0, y: pivot_y - 22.0, text: units, size: 12.0, colour: [153, 176, 187, 255] });

            // Continuous, round-capped needle. Vibration stays subtle and
            // grows with road speed plus the analog RT trigger pressure.
            let t = animation_start.elapsed().as_secs_f32();
            let phase = t * (2.5 + fill * 3.0 + rt * 2.0);
            let amplitude = 0.001 + fill * 0.008 + rt * 0.004;
            let tremble = (phase.sin() + (phase * 1.73).sin() * 0.28) * amplitude;
            let needle_ang = std::f32::consts::PI * (1.0 - fill) + tremble;
            let (sn, cn) = needle_ang.sin_cos();
            let tip_x = pivot_x + cn * 65.0;
            let tip_y = pivot_y - sn * 65.0;
            cmds.push(Cmd::Line { x1: pivot_x, y1: pivot_y, x2: tip_x, y2: tip_y, width: 3.2, colour: [241, 95, 74, 255] });
            cmds.push(Cmd::Circle { x: pivot_x, y: pivot_y, radius: 7.0, width: 0.0, colour: [229, 239, 241, 255] });
            cmds.push(Cmd::Circle { x: pivot_x, y: pivot_y, radius: 8.5, width: 1.5, colour: [35, 54, 63, 255] });
        }

        publish(&cmds);
    }
}

/// `text`'s width in 1080-line units at `size`, measured on the body
/// glyph atlas (built once per pixel size, then cached).
#[cfg(windows)]
fn text_w(text: &str, size: f32) -> f32 {
    use crate::font::{Atlas, Face};
    use std::collections::HashMap;
    use std::sync::Mutex;
    static ATLASES: Mutex<Option<HashMap<u32, Atlas>>> = Mutex::new(None);
    let scale = (height() as f32 / 1080.0).clamp(0.25, 8.0);
    let px = (size.clamp(6.0, 200.0) * scale).round().max(6.0) as u32;
    let mut atlases = ATLASES.lock().unwrap_or_else(|e| e.into_inner());
    let map = atlases.get_or_insert_with(HashMap::new);
    let atlas = map
        .entry(px)
        .or_insert_with(|| system_fonts().atlas(Face::Body, px));
    atlas.measure(text) as f32 / scale
}

/// The big diagnostic readout: components once, the live shares, the
/// console/build (once ever), the picture's treatment, the GPU's counters
/// and the panel's own cost — sections of `label | value` rows sized to
/// their content, from the wire and this machine's own queries, at the
/// HUD thread's twice-a-second tick and nothing more.
#[cfg(windows)]
fn details_panel(cmds: &mut Vec<crate::overlay::Cmd>, wire: Option<&crate::probe::Wire>) {
    use crate::overlay::Cmd;
    let p0 = Instant::now();
    let comp = crate::sysinfo::components();
    let env = |key: &str| {
        std::env::var(key)
            .ok()
            .filter(|v| !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("off"))
    };
    let mut sections: Vec<Vec<(String, String)>> = Vec::new();

    // Section 1 — the machine's components (once).
    let mut s = Vec::new();
    if !comp.cpu_name.is_empty() {
        s.push((
            "CPU".into(),
            format!("{} - {}c", comp.cpu_name, comp.cpu_cores),
        ));
    }
    if !comp.gpu_name.is_empty() {
        s.push((
            "GPU".into(),
            if comp.gpu_vram_gb > 0.0 {
                format!("{} - {:.0} GB", comp.gpu_name, comp.gpu_vram_gb)
            } else {
                comp.gpu_name.clone()
            },
        ));
    }
    if comp.ram_total_gb > 0.0 {
        let kind = if comp.ram_kind.is_empty() {
            String::new()
        } else {
            format!(" {}", comp.ram_kind)
        };
        let mts = if comp.ram_mts != 0 {
            format!(" {} MT/s", comp.ram_mts)
        } else {
            String::new()
        };
        s.push((
            "RAM".into(),
            format!("{:.0} GB{}{}", comp.ram_total_gb, kind, mts),
        ));
    }
    sections.push(s);

    // Section 2 — the live shares (per tick).
    let mut s = vec![("CPU load".to_owned(), format!("{:.0} %", cpu_percent()))];
    s.push((
        "GPU 3D render".into(),
        crate::sysinfo::gpu3d_percent()
            .map(|v| format!("{v:.0} %"))
            .unwrap_or_else(|| "-".into()),
    ));
    let used_gb = crate::sysinfo::gpu_vram_used_gb();
    let vram = if let Some(w) = wire {
        if w.vram_budget_gb > 0.0 {
            format!("{:.1} / {:.1} GB", w.vram_used_gb, w.vram_budget_gb)
        } else if let Some(u) = used_gb {
            match comp.gpu_vram_gb {
                g if g > 0.0 => format!("{u:.1} / {g:.0} GB"),
                _ => format!("{u:.1} GB"),
            }
        } else if comp.gpu_vram_gb > 0.0 {
            format!("- / {:.0} GB", comp.gpu_vram_gb)
        } else {
            "-".into()
        }
    } else if let Some(u) = used_gb {
        match comp.gpu_vram_gb {
            g if g > 0.0 => format!("{u:.1} / {g:.0} GB"),
            _ => format!("{u:.1} GB"),
        }
    } else if comp.gpu_vram_gb > 0.0 {
        format!("- / {:.0} GB", comp.gpu_vram_gb)
    } else {
        "-".into()
    };
    s.push(("GPU VRAM".into(), vram));
    let (ram_used, ram_total) = system_ram_gb();
    s.push((
        "RAM used".into(),
        if ram_total > 0.0 {
            format!("{ram_used:.1} / {ram_total:.1} GB")
        } else {
            "-".into()
        },
    ));
    sections.push(s);

    // Section 3 — console and build: once ever. The console comes from
    // the wire's producer when there is one, else the game's saved
    // settings file, else the engine's own environment variable.
    let mut s = Vec::new();
    let console = wire
        .and_then(|w| w.console())
        .or_else(|| {
            game_setting("VICTORY_MENU_CONSOLE").map(|v| match v.as_str() {
                "series-s" => "Series S".to_owned(),
                "series-x" => "Series X".to_owned(),
                _ => v,
            })
        })
        .or_else(|| env("VICTORY_CONSOLE"))
        .unwrap_or_else(|| "-".into());
    s.push(("Console".into(), console));
    if let Some(build) = crate::game::title_build() {
        s.push(("Build".into(), build));
    }
    sections.push(s);

    // Section 4 — misc: the window's size and the trainer's own logs.
    let mut s = Vec::new();
    let window = output_size();
    s.push((
        "Window res".into(),
        window
            .map(|(a, b)| format!("{a}x{b}"))
            .unwrap_or_else(|| "-".into()),
    ));
    s.push((
        "Logs from Trainer".into(),
        if crate::settings::logs_on() {
            "ON".into()
        } else {
            "OFF".into()
        },
    ));
    sections.push(s);

    // Section 6 — the panel's own cost, timed as it was built.
    sections.push(vec![(
        "Panel".into(),
        format!("{:.1} ms", p0.elapsed().as_secs_f32() * 1e3),
    )]);

    // The panel hugs its content: the widest label and value measured on
    // the real glyph atlas, the height the rows and separators exactly.
    let x = 24.0;
    let pad = 14.0;
    let gap = 22.0;
    let line = 21.0;
    let mut label_w = 0.0f32;
    let mut value_w = 0.0f32;
    for section in &sections {
        for (label, value) in section {
            label_w = label_w.max(text_w(label, 14.0));
            value_w = value_w.max(text_w(value, 14.0));
        }
    }
    let title_w = text_w("CptnTrainer Details", 15.0) * 1.15;
    let w = (pad + label_w + gap + value_w + pad).max(20.0 + title_w);
    let value_x = x + pad + label_w + gap;
    let inner_w = w - 2.0 * pad;
    let rows: usize = sections.iter().map(Vec::len).sum();
    let seps = sections.len().saturating_sub(1) as f32;
    let h = 38.0 + line * rows as f32 + 19.0 * seps + 12.0;

    let mut y = 160.0;
    cmds.push(Cmd::Rect {
        x,
        y,
        w,
        h,
        colour: [10, 8, 16, 150],
    });
    // the title violet header band.
    cmds.push(Cmd::Rect {
        x,
        y,
        w,
        h: 30.0,
        colour: [88, 36, 150, 190],
    });
    cmds.push(Cmd::Text {
        x: x + 12.0,
        y: y + 7.0,
        text: "CptnTrainer Details".into(),
        size: 15.0,
        colour: [255, 220, 190, 255],
    });
    y += 38.0;
    for (si, section) in sections.iter().enumerate() {
        for (label, value) in section {
            row(cmds, x + pad, y, value_x, label, value);
            y += line;
        }
        if si + 1 < sections.len() {
            y += 6.0;
            separator(cmds, x + pad, y, inner_w);
            y += 13.0;
        }
    }
}

/// The first time the menu opens it says how to open it next time; a
/// marker in the actions folder keeps the note to once, ever.
fn welcome_once(menu: &mut crate::model::Menu) {
    let marker = crate::settings::dir().join("welcomed");
    if marker.exists() {
        return;
    }
    if let Some(dir) = marker.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::write(&marker, b"seen").is_ok() {
        menu.set_notice(Some("F4 / Insert - or RB + A - trainer".into()));
    }
}

/// The menu, its backend and the fonts at the scale painted last.
pub struct App {
    pub menu: Menu,
    pub backend: CptnTrainer,
    fonts: Option<Fonts>,
    source: Box<dyn FontSource + Send>,
    last: Option<(View, f32, u32)>,
    painted_at: Option<Instant>,
    /// What the New PC mouse hovers (the sidebar, the back button, the
    /// page arrows — the parts the view does not carry): a change
    /// repaints.
    hover: u32,
    /// The generation of the Lua mods' pages the menu was made from.
    mods_seen: u64,
}

impl App {
    pub fn new(source: Box<dyn FontSource + Send>) -> App {
        // The menu's tongue first: the pages build translated.
        #[cfg(not(test))]
        {
            let saved = crate::settings::load();
            if let Some(key) = crate::settings::get(&saved, "language") {
                crate::lang::set_index(crate::lang::from_key(&key));
            }
        }
        #[allow(unused_mut)]
        let mut menu = Menu::new(pages_with_mods(), VISIBLE);
        // The favourites the settings file kept (not under `cargo test`).
        #[cfg(not(test))]
        {
            let saved = crate::settings::load();
            if let Some(list) = crate::settings::get(&saved, "favourites") {
                menu.set_favourites(&list.split(',').map(str::trim).collect::<Vec<_>>());
            }
        }
        App {
            mods_seen: crate::mods::generation(),
            menu,
            backend: CptnTrainer::new(Box::new(Player::default())),
            fonts: None,
            source,
            last: None,
            painted_at: None,
            hover: 0,
        }
    }

    /// Takes in the Lua mods' pages if they changed; whether they did.
    pub fn refresh_mods(&mut self) -> bool {
        let now = crate::mods::generation();
        if now == self.mods_seen {
            return false;
        }
        self.mods_seen = now;
        self.menu.replace_pages(pages_with_mods(), MODS + 1);
        true
    }

    /// Applies `input`; whether something changed.
    pub fn handle(&mut self, input: Input) -> bool {
        self.menu.handle(input, &mut self.backend)
    }

    /// A new picture if the view or the scale changed since the last.
    pub fn repaint(&mut self, scale: f32) -> Option<Layers> {
        let view = self.menu.view(&self.backend);
        // The New PC picture still moving paints again though nothing changed.
        if !(knobs::pc_layout() && crate::paint::pc_animating())
            && self
                .last
                .as_ref()
                .is_some_and(|(v, s, h)| *v == view && *s == scale && *h == self.hover)
        {
            return None;
        }
        if self.fonts.as_ref().is_none_or(|f| f.scale != scale) {
            self.fonts = Some(Fonts::new(&*self.source, scale));
        }
        let layers = paint(&view, self.fonts.as_ref()?);
        self.last = Some((view, scale, self.hover));
        self.painted_at = Some(Instant::now());
        Some(layers)
    }
}

/// The system's fonts where there are, else the dot font.
pub fn system_fonts() -> Box<dyn FontSource + Send> {
    #[cfg(windows)]
    return Box::new(crate::gdi::Gdi);
    #[cfg(not(windows))]
    Box::new(crate::font::Dots)
}

/// A picture of the menu after `inputs` (it is opened first), at `scale`:
/// for previews.
pub fn preview(inputs: &[Input], scale: f32) -> Layers {
    let mut app = App::new(system_fonts());
    app.handle(Input::Toggle);
    for &i in inputs {
        app.handle(i);
    }
    app.repaint(scale).expect("a first picture")
}

/// A diagnostic line in `CptnTrainer.log` (menu thread events),
/// only while the Logs toggle is on.
#[cfg(windows)]
fn diag(line: &str) {
    if !crate::settings::logs_on() {
        return;
    }
    use std::io::Write as _;
    let path = crate::settings::log_file();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let s = t.as_secs();
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(
            f,
            "{:02}:{:02}:{:02}.{:03} menu: {line}",
            s / 3600 % 24,
            s / 60 % 60,
            s % 60,
            t.subsec_millis()
        );
    }
}

/// Once per run: every `VICTORY_*` (and a few renderer-ish) variable of
/// this process's environment, and the config-looking files next to the
/// injected exe — the live sources the details panel can read, dumped so
/// the log shows what is actually there.
#[cfg(windows)]
fn diag_env() {
    let mut vars: Vec<(String, String)> = std::env::vars()
        .filter(|(k, _)| {
            let k = k.to_ascii_uppercase();
            k.contains("CPTNTRAINER")
                || k.contains("VICTORY")
                || k.contains("DLSS")
                || k.contains("FSR")
                || k.contains("RES")
        })
        .collect();
    vars.sort();
    for (k, v) in vars {
        diag(&format!("env {k}={v}"));
    }
    // The injected exe's own folder: config files the game may keep.
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if let Some(dir) = exe.parent() {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_lowercase();
                if [".ini", ".cfg", ".json", ".txt", ".yaml", ".toml"]
                    .iter()
                    .any(|ext| name.ends_with(ext))
                {
                    diag(&format!(
                        "game dir file: {}",
                        e.file_name().to_string_lossy()
                    ));
                }
            }
        }
    }
}

/// The OS's name, version and build from the registry
/// (`SOFTWARE\Microsoft\Windows NT\CurrentVersion`).
#[cfg(windows)]
fn os_version() -> String {
    use windows_sys::Win32::System::Registry::{
        HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegOpenKeyExW, RegQueryValueExW,
    };
    let path: Vec<u16> = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let query = |key: windows_sys::Win32::System::Registry::HKEY, name: &str| -> String {
        let name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let mut buf = [0u16; 128];
        let mut len = (buf.len() * 2) as u32;
        // SAFETY: plain registry queries on an open key.
        unsafe {
            if RegQueryValueExW(
                key,
                name.as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut len,
            ) != 0
            {
                return String::new();
            }
        }
        let n = (len as usize / 2).min(buf.len());
        String::from_utf16_lossy(&buf[..n])
            .trim_matches('\0')
            .trim()
            .to_owned()
    };
    // SAFETY: opens the key read-only.
    let mut key = std::ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, path.as_ptr(), 0, KEY_READ, &mut key) } != 0 {
        return String::new();
    }
    let product = query(key, "ProductName");
    let display = query(key, "DisplayVersion");
    let build = query(key, "CurrentBuild");
    // SAFETY: closes the key opened above.
    unsafe { RegCloseKey(key) };
    let mut os = product;
    if !display.is_empty() {
        os.push(' ');
        os.push_str(&display);
    }
    if !build.is_empty() {
        os.push_str(&format!(" ({build})"));
    }
    os
}

/// Once per run: the machine's components for the log — the same
/// figures the details panel shows, so every log carries what it ran on.
#[cfg(windows)]
fn diag_hw() {
    let c = crate::sysinfo::components();
    let mut parts = Vec::new();
    let os = os_version();
    if !os.is_empty() {
        parts.push(os);
    }
    if !c.cpu_name.is_empty() {
        parts.push(format!("CPU {} ({}c)", c.cpu_name, c.cpu_cores));
    }
    if !c.gpu_name.is_empty() {
        parts.push(format!("GPU {} ({:.0} GB VRAM)", c.gpu_name, c.gpu_vram_gb));
    }
    if c.ram_total_gb > 0.0 {
        let kind = if c.ram_kind.is_empty() {
            String::new()
        } else {
            format!(" {}", c.ram_kind)
        };
        let mts = if c.ram_mts != 0 {
            format!(" {} MT/s", c.ram_mts)
        } else {
            String::new()
        };
        parts.push(format!(
            "RAM {:.0} GB{}{} ({:.1} GB used)",
            c.ram_total_gb, kind, mts, c.ram_used_gb
        ));
    }
    if !parts.is_empty() {
        diag(&format!("hw: {}", parts.join(" | ")));
    }
}

/// The New PC layout's mouse: where it was, which buttons were down,
/// and the slider row a drag holds.
#[cfg(windows)]
#[derive(Default)]
struct PcMouse {
    last: Option<(i32, i32)>,
    left: bool,
    right: bool,
    middle: bool,
    /// The slider row a drag holds and the track position it shows.
    drag: Option<(usize, f64)>,
}

#[cfg(windows)]
impl PcMouse {
    /// Forgets everything: the menu closed or left the PC layout. A
    /// drag cut short sends nothing.
    fn reset(&mut self, app: &mut App) {
        if self.drag.is_some() {
            app.menu.cancel_preview();
        }
        *self = PcMouse::default();
        knobs::set_cursor(None);
    }

    /// One sample: hover, clicks, drags and the wheel, answered on the
    /// menu. Whether anything changed (a repaint is due).
    fn step(&mut self, app: &mut App) -> bool {
        use crate::input::{VK_LBUTTON, VK_RBUTTON};
        use crate::model::PcHit;
        let (Some(at), Some((sx, sy)), Some((w, h))) = (
            knobs::menu_at(),
            crate::poll::cursor_pos(),
            crate::paint::pc_size(),
        ) else {
            knobs::set_cursor(None);
            return false;
        };
        let (x, y) = (sx - at.0, sy - at.1);
        let over = x >= 0 && y >= 0 && x < w && y < h;
        knobs::set_cursor(over.then_some((x, y)));
        let moved = self.last != Some((x, y));
        self.last = Some((x, y));
        // The hook's view first: the presses it keeps from the title
        // never reach the key state.
        let on_title = knobs::title_under_mouse();
        let left = knobs::ll_button(0).unwrap_or_else(|| crate::poll::down(VK_LBUTTON));
        let right = knobs::ll_button(1).unwrap_or_else(|| crate::poll::down(VK_RBUTTON));
        let middle = crate::poll::down(0x04);
        let pressed = on_title && left && !self.left;
        let right_pressed = on_title && right && !self.right;
        let middle_pressed = on_title && middle && !self.middle;
        self.left = left;
        self.right = right;
        self.middle = middle;
        let mut changed = false;
        // A slider drag follows the mouse anywhere and only shows its
        // number; letting go sends it, once.
        if let Some((row, f)) = self.drag {
            if !left {
                self.drag = None;
                changed |= app.menu.mouse_slider(row, f, &mut app.backend);
            } else if moved && let Some(f) = crate::paint::pc_track(row, x) {
                self.drag = Some((row, f));
                changed |= app.menu.mouse_slider_preview(row, f);
            }
            knobs::take_wheel();
            return changed;
        }
        let hit = if over {
            crate::paint::pc_hit(x, y)
        } else {
            PcHit::Nothing
        };
        let hover = match hit {
            PcHit::Back => 1,
            PcHit::Page(down) => 2 + u32::from(down),
            PcHit::Rail(i) => 100 + i as u32,
            PcHit::Search => 4,
            _ => 0,
        };
        if hover != app.hover {
            app.hover = hover;
            changed = true;
        }
        if moved && let PcHit::Row(i) | PcHit::Slider(i, _) = hit {
            changed |= app.menu.mouse_hover(i);
        }
        if pressed {
            changed |= match hit {
                PcHit::Back => app.handle(Input::Back),
                PcHit::Rail(i) => app.menu.mouse_category(i, &mut app.backend),
                PcHit::Row(i) => app.menu.mouse_click(i, &mut app.backend),
                PcHit::Slider(i, f) => {
                    self.drag = Some((i, f));
                    app.menu.mouse_slider_preview(i, f)
                }
                PcHit::Page(down) => app.menu.mouse_page(down),
                PcHit::Search => app.menu.search_open(),
                PcHit::Nothing => false,
            };
        }
        // A right click goes back a page — never closes the menu.
        if right_pressed && over && app.menu.depth() > 0 {
            changed |= app.handle(Input::Back);
        }
        // The middle click stars the row under the pointer.
        if middle_pressed && let PcHit::Row(i) = hit {
            changed |= app.menu.mouse_hover(i);
            changed |= app.menu.toggle_favourite();
        }
        // The wheel steps the selection wherever the pointer is: the
        // title never sees it while this menu is open. It stops at the
        // page's ends — the arrows wrap, the wheel does not.
        let notches = knobs::take_wheel();
        for _ in 0..notches.unsigned_abs().min(10) {
            if !app.menu.mouse_wheel(notches < 0) {
                break;
            }
            changed = true;
        }
        changed
    }
}

/// The text entry's keys, as presses: letters, digits, space, Backspace
/// and Escape on the keyboard; Ctrl+F opens the search, F2 renames the
/// row; on the pad LB/RB pick a letter, X types it, Y deletes.
#[cfg(windows)]
struct TextKeys {
    down: [bool; 256],
    pad: u16,
}

#[cfg(windows)]
impl Default for TextKeys {
    fn default() -> Self {
        TextKeys {
            down: [false; 256],
            pad: 0,
        }
    }
}

#[cfg(windows)]
impl TextKeys {
    const VK_ESCAPE: u8 = 0x1B;
    const VK_SPACE: u8 = 0x20;
    const VK_CONTROL: u8 = 0x11;
    const VK_F2: u8 = 0x71;
    const VK_F3: u8 = 0x72;
    const VK_MINUS: u8 = 0xBD;

    fn edge(&mut self, vk: u8) -> bool {
        let now = crate::poll::down(vk);
        let was = std::mem::replace(&mut self.down[vk as usize], now);
        now && !was
    }

    fn step(&mut self, app: &mut App, focused: bool, pad: u16) -> bool {
        let mut changed = false;
        let pressed = pad & !self.pad;
        self.pad = pad;
        let typing = app.menu.entry_typing();
        if !typing && pressed & crate::input::PAD_Y != 0 {
            changed |= app.menu.toggle_favourite();
        }
        // Typing is the keyboard's: the pad writes nothing. Its B backs
        // out of an entry through the usual input path.
        if !focused {
            return changed;
        }
        let ctrl = crate::poll::down(Self::VK_CONTROL);
        if ctrl && self.edge(b'F') {
            return app.menu.search_open() | changed;
        }
        // A bare F stars the row — the edge is not consumed while typing,
        // so the letter still writes into a rename or the search.
        if !typing && self.edge(b'F') {
            changed |= app.menu.toggle_favourite();
        }
        if self.edge(Self::VK_F2) {
            changed |= app.menu.rename_selected(&app.backend);
        }
        if self.edge(Self::VK_F3) {
            changed |= app.menu.toggle_favourite();
        }
        if !typing {
            // Keep the edges current so a held key does not type at once.
            for vk in (b'0'..=b'9').chain(b'A'..=b'Z').chain([
                Self::VK_SPACE,
                Self::VK_MINUS,
                Self::VK_ESCAPE,
                crate::input::VK_BACK,
            ]) {
                self.edge(vk);
            }
            return changed;
        }
        let shift = crate::poll::down(0x10);
        for vk in (b'0'..=b'9').chain(b'A'..=b'Z') {
            if self.edge(vk) && !ctrl {
                let c = vk as char;
                changed |= app
                    .menu
                    .entry_char(if shift { c } else { c.to_ascii_lowercase() });
            }
        }
        if self.edge(Self::VK_SPACE) {
            changed |= app.menu.entry_char(' ');
        }
        if self.edge(Self::VK_MINUS) {
            changed |= app.menu.entry_char(if shift { '_' } else { '-' });
        }
        if self.edge(crate::input::VK_BACK) && !app.menu.entry_backspace() {
            changed |= app.handle(Input::Back);
        } else {
            changed |= app.menu.entry_typing() != typing;
        }
        if self.edge(Self::VK_ESCAPE) {
            changed |= app.menu.entry_cancel();
        }
        changed
    }
}

/// The thread: samples, moves, paints.
#[cfg(windows)]
fn run() {
    diag("menu thread up");
    diag_env();
    diag_hw();
    let mut app = App::new(system_fonts());
    if opens_at_start(std::env::var_os("CPTNTRAINER_MENU_OPEN").as_deref()) {
        app.handle(Input::Toggle);
    }
    let mut keys = Keys::default();
    let mut pads = crate::poll::Pads::default();
    let mut version = 0u64;
    let mut was_open = false;
    let mut last_preset_chord = None;
    let mut mouse = PcMouse::default();
    let mut text = TextKeys::default();
    loop {
        if quit_requested() {
            return;
        }
        let now = Instant::now();
        // The keyboard is read with one of our windows in front, and not
        // while something else of ours has it (the F1 settings menu).
        let focused = crate::poll::focused() && !knobs::keyboard_elsewhere();
        let pad = pads.buttons();
        let mut changed = false;
        // The text entry (search, rename): its keys first, kept from the
        // menu's own navigation — Backspace deletes instead of going back.
        if app.menu.is_open() {
            changed |= text.step(&mut app, focused, pad);
        }
        let preset_chord = focused
            .then(|| {
                preset_for_chord(
                    crate::poll::down(0x75), // F6
                    [
                        crate::poll::down(b'1'),
                        crate::poll::down(b'2'),
                        crate::poll::down(b'3'),
                    ],
                )
            })
            .flatten();
        if preset_chord != last_preset_chord {
            if !app.menu.is_open() && !knobs::keyboard_elsewhere() {
                if let Some(id) = preset_chord {
                    let notice = match app.backend.set(id, Value::None) {
                        Ok(Some(notice)) => notice,
                        Ok(None) => format!("{} preset applied.", &id[7..]),
                        Err(error) => error,
                    };
                    knobs::show_notice(notice);
                }
            }
            last_preset_chord = preset_chord;
        }
        let typing = app.menu.entry_typing();
        knobs::set_typing(typing);
        let held = if focused {
            Held::of_keys(
                crate::poll::held_keys().filter(|&vk| !(typing && vk == crate::input::VK_BACK)),
            )
        } else if app.menu.is_open()
            && crate::poll::cursor_pos().is_some_and(|(cx, cy)| {
                knobs::in_game_rect(cx, cy).unwrap_or(false)
            })
        {
            // Another window has the keyboard, but the cursor is back on
            // the title: the toggle keys alone still answer, so F4 closes
            // the menu — everything else stays the foreign window's, so
            // typing there never navigates here.
            Held::of_keys(
                crate::poll::held_keys()
                    .filter(|&vk| vk == crate::input::VK_F4 || vk == crate::input::VK_INSERT),
            )
        } else {
            Held::default()
        };
        let held = held.union(Held::of_pad(pad));
        for input in keys.step(held, now) {
            changed |= app.handle(input);
        }
        changed |= app.refresh_mods();
        if let Some(favs) = app.menu.take_favourites_changed() {
            crate::settings::write("favourites", &favs.join(","));
        }
        // The visual changed: the tree's conditional items are rebuilt.
        if knobs::take_tree_stale() {
            app.menu
                .replace_pages(crate::tree::pages_with_mods(), MODS + 1);
            changed = true;
        }
        // The New PC layout's mouse, while it is open and the cursor is
        // on the title's window. The foreground focus does not matter:
        // the overlay is topmost, so hovering it always answers — even
        // after clicking another window and coming back, which never
        // returns the focus by itself. A click meant for a foreign
        // window covering the point is filtered inside the step by the
        // hook's z-order verdict.
        let mouse_here = crate::poll::cursor_pos().is_some_and(|(cx, cy)| {
            knobs::in_game_rect(cx, cy).unwrap_or(false)
        });
        if app.menu.is_open() && knobs::pc_layout() && mouse_here {
            changed |= mouse.step(&mut app);
        } else {
            mouse.reset(&mut app);
            knobs::take_wheel();
        }
        let open = app.menu.is_open();
        if open && !was_open {
            welcome_once(&mut app.menu);
            diag("menu open");
        } else if !open && was_open {
            diag("menu closed");
            // The pad buttons still down — RB + A — stay hidden
            // from the title until let go: the press that closed the
            // menu must not reach the game.
            crate::input::pad_closed(pad);
        }
        was_open = open;
        if !open {
            crate::input::pad_linger_tick(pad);
        }
        // Closed: presents stop drawing at once. Opened: once its picture
        // is painted (below), so no present shows the one from last time.
        if !open && is_open() {
            knobs::set_work(knobs::DRAW, false);
        }
        if open {
            // Things change behind the menu too (F3, a screenshot saved):
            // looked at twice a second.
            let stale = app
                .painted_at
                .is_none_or(|t| t.elapsed() >= Duration::from_millis(500));
            if changed
                || stale
                || (knobs::pc_layout() && crate::paint::pc_animating())
                || app
                    .last
                    .as_ref()
                    .is_some_and(|(_, s, _)| *s != scale_for(HEIGHT.load(Ordering::Relaxed)))
            {
                if let Some(layers) = app.repaint(scale_for(HEIGHT.load(Ordering::Relaxed))) {
                    version += 1;
                    *PAINTED.lock().unwrap_or_else(|e| e.into_inner()) =
                        (version, Some(Arc::new(layers)));
                } else {
                    app.painted_at = Some(Instant::now());
                }
            }
            if !is_open() {
                knobs::set_work(knobs::DRAW, true);
            }
        }
        // The New PC menu follows the mouse: a faster beat while it is up.
        let beat = match (open, knobs::pc_layout()) {
            (true, true) => 4,
            (true, false) => 8,
            _ => 16,
        };
        std::thread::sleep(Duration::from_millis(beat));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_preview_is_painted_and_repaints_only_on_change() {
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        assert!(app.repaint(1.0).is_some());
        assert!(app.repaint(1.0).is_none());
        app.handle(Input::Down);
        let l = app.repaint(1.0).unwrap();
        assert_eq!((l.highlight, l.rows), (1, 11));
        assert!(app.repaint(1.5).is_some(), "a new scale paints again");
    }

    #[test]
    fn only_one_asks_for_the_menu_open_at_start() {
        use std::ffi::OsStr;
        assert!(opens_at_start(Some(OsStr::new("1"))));
        assert!(!opens_at_start(Some(OsStr::new("0"))));
        assert!(!opens_at_start(Some(OsStr::new(""))));
        assert!(!opens_at_start(None));
        // What the thread does then: the first page, open, painted.
        let mut app = App::new(Box::new(crate::font::Dots));
        app.handle(Input::Toggle);
        assert!(app.menu.is_open() && app.menu.depth() == 0);
        assert_eq!(app.repaint(1.0).map(|l| l.page), Some(0));
    }

    #[test]
    fn closed_menu_preset_chords_require_f6_and_one_number() {
        assert_eq!(
            preset_for_chord(true, [true, false, false]),
            Some("preset.drive")
        );
        assert_eq!(
            preset_for_chord(true, [false, true, false]),
            Some("preset.chaos")
        );
        assert_eq!(
            preset_for_chord(true, [false, false, true]),
            Some("preset.calm")
        );
        assert_eq!(preset_for_chord(false, [true, false, false]), None);
        assert_eq!(preset_for_chord(true, [true, true, false]), None);
        assert_eq!(preset_for_chord(true, [false, false, false]), None);
    }

    #[test]
    fn scale_follows_the_picture() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        assert_eq!(scale_for(2160), 2.0);
        assert_eq!(scale_for(1080), 1.0);
    }
}
