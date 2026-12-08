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

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetWindowThreadProcessId,
};

use crate::input::KEYS;

/// The real `GetAsyncKeyState`/`XInputGetState` addresses, told by the
/// DLL's input hooks: the game's import slots are detoured while the
/// menu is open, so the menu must call the real functions itself.
static REAL_GAKS: AtomicUsize = AtomicUsize::new(0);
static REAL_XINPUT: AtomicUsize = AtomicUsize::new(0);

/// Remembers the real input functions (0: none yet).
pub fn set_real_inputs(gaks: usize, xinput: usize) {
    REAL_GAKS.store(gaks, Ordering::Relaxed);
    REAL_XINPUT.store(xinput, Ordering::Relaxed);
}

/// `GetAsyncKeyState`'s real address when the hooks gave it, else the
/// import (unhooked).
/// # Safety
/// A plain query, like `GetAsyncKeyState` itself.
unsafe fn gak(vk: i32) -> i16 {
    let real = REAL_GAKS.load(Ordering::Relaxed);
    unsafe {
        if real != 0 {
            let f: unsafe extern "system" fn(i32) -> i16 = std::mem::transmute(real);
            return f(vk);
        }
        GetAsyncKeyState(vk)
    }
}

/// `XInputGetState`'s real address when the hooks gave it, else the
/// import (unhooked).
/// # Safety
/// `state` must hold an `XINPUT_STATE`, as for `XInputGetState`.
unsafe fn xinput(index: u32, state: *mut XINPUT_STATE) -> u32 {
    let real = REAL_XINPUT.load(Ordering::Relaxed);
    unsafe {
        if real != 0 {
            let f: unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32 =
                std::mem::transmute(real);
            return f(index, state);
        }
        XInputGetState(index, state)
    }
}

/// Whether the window in front is one of this process's.
pub fn focused() -> bool {
    let mut process = 0;
    // SAFETY: plain queries; a null window gives process 0.
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut process);
        process == GetCurrentProcessId()
    }
}

/// Whether virtual key `vk` is down.
pub fn down(vk: u8) -> bool {
    // SAFETY: a plain query.
    unsafe { gak(i32::from(vk)) < 0 }
}

/// The mouse pointer's place on the screen.
pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut at = POINT { x: 0, y: 0 };
    // SAFETY: a plain query into a local.
    (unsafe { GetCursorPos(&mut at) } != 0).then_some((at.x, at.y))
}

/// The menu's keys that are down.
pub fn held_keys() -> impl Iterator<Item = u8> {
    KEYS.iter().map(|(vk, _)| *vk).filter(|&vk| down(vk))
}

/// The Windows.Gaming.Input backend. WinRT is initialised lazily on
/// the first poll of each thread that reads pads, and only while the
/// mode is selected — an XInput user's session never touches it.
/// Every failure (the runtime missing, no pad, a dead one) reads as
/// "no pad": nothing here may panic inside the game.
mod wgi {
    use std::cell::Cell;

    use windows::Gaming::Input::{Gamepad, GamepadButtons};
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};

    thread_local! {
        /// Whether this thread's COM/WinRT init was tried and how it
        /// ended (tried always — a failure is not retried every frame).
        static COM: Cell<Option<bool>> = const { Cell::new(None) };
    }

    /// COM/WinRT ready on this thread. `RPC_E_CHANGED_MODE` — the game
    /// already made the thread single-threaded — is fine: the gamepad
    /// classes activate from either apartment.
    fn ready() -> bool {
        COM.with(|com| {
            if let Some(ok) = com.get() {
                return ok;
            }
            // SAFETY: a plain per-thread initialisation; no balancing
            // uninit — Windows reclaims it with the thread.
            const RPC_E_CHANGED_MODE: i32 = -2147417850;
            let ok = match unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
                Ok(()) => true,
                Err(e) => e.code().0 == RPC_E_CHANGED_MODE,
            };
            com.set(Some(ok));
            ok
        })
    }

    /// The XInput-layout button bits (`XINPUT_GAMEPAD_*` values) for a
    /// WinRT reading's buttons — the menu speaks one button language.
    pub fn map_buttons(b: GamepadButtons) -> u16 {
        let mut out = 0u16;
        let pairs = [
            (GamepadButtons::DPadUp, 0x0001),
            (GamepadButtons::DPadDown, 0x0002),
            (GamepadButtons::DPadLeft, 0x0004),
            (GamepadButtons::DPadRight, 0x0008),
            (GamepadButtons::Menu, 0x0010),
            (GamepadButtons::View, 0x0020),
            (GamepadButtons::LeftThumbstick, 0x0040),
            (GamepadButtons::RightThumbstick, 0x0080),
            (GamepadButtons::LeftShoulder, 0x0100),
            (GamepadButtons::RightShoulder, 0x0200),
            (GamepadButtons::A, 0x1000),
            (GamepadButtons::B, 0x2000),
            (GamepadButtons::X, 0x4000),
            (GamepadButtons::Y, 0x8000),
        ];
        for (flag, bit) in pairs {
            if b.contains(flag) {
                out |= bit;
            }
        }
        out
    }

    /// A stick or trigger's value reshaped like XInput's deadzone
    /// handling: inside the zone zero, beyond it rescaled over what
    /// is left — the menu behaves the same whatever the backend.
    /// `zone` is the fraction (XInput's stick zone is about 0.24,
    /// the triggers' about 0.12).
    pub fn deadzone(v: f64, zone: f64) -> f32 {
        let a = v.abs();
        if a <= zone {
            return 0.0;
        }
        let scaled = ((a - zone) / (1.0 - zone)).min(1.0);
        (if v < 0.0 { -scaled } else { scaled }) as f32
    }

    /// Every connected pad's buttons OR-ed. `None` when the runtime
    /// or the enumeration itself failed — the caller falls back to
    /// silence, not to the other backend.
    pub fn buttons() -> Option<u16> {
        if !ready() {
            return None;
        }
        let pads = Gamepad::Gamepads().ok()?;
        let mut all = 0u16;
        for i in 0..pads.Size().unwrap_or(0) {
            if let Ok(pad) = pads.GetAt(i) {
                if let Ok(reading) = pad.GetCurrentReading() {
                    all |= map_buttons(reading.Buttons);
                }
            }
        }
        Some(all)
    }

    /// The first connected pad's sticks and triggers, normalized like
    /// the XInput path's. `None` while no pad answers.
    pub fn sticks() -> Option<(f32, f32, f32, f32, f32, f32)> {
        if !ready() {
            return None;
        }
        let pads = Gamepad::Gamepads().ok()?;
        for i in 0..pads.Size().unwrap_or(0) {
            if let Ok(pad) = pads.GetAt(i) {
                if let Ok(r) = pad.GetCurrentReading() {
                    // The XInput stick deadzone is 7849/32767, the
                    // triggers' 30/255 — the same feel as XInput.
                    return Some((
                        deadzone(r.LeftThumbstickX, 0.24),
                        deadzone(r.LeftThumbstickY, 0.24),
                        deadzone(r.RightThumbstickX, 0.24),
                        deadzone(r.RightThumbstickY, 0.24),
                        deadzone(r.LeftTrigger, 0.1176),
                        deadzone(r.RightTrigger, 0.1176),
                    ));
                }
            }
        }
        None
    }
}

/// Asking XInput about an empty slot is slow: looked at again this often.
const EMPTY_RECHECK: Duration = Duration::from_secs(1);

/// The pads' buttons, all slots together.
#[derive(Default)]
pub struct Pads {
    empty_until: [Option<Instant>; 4],
}

impl Pads {
    pub fn buttons(&mut self) -> u16 {
        if crate::knobs::pad_backend() == 1 {
            // The WinRT mode: its silence is "no pad", never a fall
            // back into XInput — the choice is exclusive.
            return wgi::buttons().unwrap_or(0);
        }
        let mut all = 0;
        for slot in 0..4 {
            if self.empty_until[slot].is_some_and(|t| Instant::now() < t) {
                continue;
            }
            let mut state: XINPUT_STATE = XINPUT_STATE::default();
            // SAFETY: room for the state.
            if unsafe { xinput(slot as u32, &mut state) } != 0 {
                self.empty_until[slot] = Some(Instant::now() + EMPTY_RECHECK);
                continue;
            }
            all |= state.Gamepad.wButtons;
        }
        all
    }

    /// The first connected pad's sticks and triggers, normalized:
    /// (left x, left y, right x, right y, left trigger, right trigger),
    /// each -1..1 (triggers 0..1) with the XInput deadzones taken out.
    /// `None` while no pad is connected.
    pub fn sticks(&mut self) -> Option<(f32, f32, f32, f32, f32, f32)> {
        if crate::knobs::pad_backend() == 1 {
            return wgi::sticks();
        }
        let axis = |v: i16, dz: i16| -> f32 {
            let over = v.unsigned_abs().saturating_sub(dz as u16) as f32;
            let scale = (i16::MAX as u16 - dz as u16) as f32;
            let d = if scale > 0.0 { over / scale } else { 0.0 };
            if v < 0 { -d } else { d }
        };
        for slot in 0..4 {
            if self.empty_until[slot].is_some_and(|t| Instant::now() < t) {
                continue;
            }
            let mut state: XINPUT_STATE = XINPUT_STATE::default();
            // SAFETY: room for the state.
            if unsafe { xinput(slot as u32, &mut state) } != 0 {
                self.empty_until[slot] = Some(Instant::now() + EMPTY_RECHECK);
                continue;
            }
            let pad = &state.Gamepad;
            // XINPUT_GAMEPAD_*_THUMB_DEADZONE is 7849; triggers 30.
            return Some((
                axis(pad.sThumbLX, 7849),
                axis(pad.sThumbLY, 7849),
                axis(pad.sThumbRX, 7849),
                axis(pad.sThumbRY, 7849),
                (u16::from(pad.bLeftTrigger).saturating_sub(30) as f32) / 225.0,
                (u16::from(pad.bRightTrigger).saturating_sub(30) as f32) / 225.0,
            ));
        }
        None
    }
}


#[cfg(test)]
mod tests {
    use super::wgi;
    use windows::Gaming::Input::GamepadButtons;

    #[test]
    fn winrt_buttons_map_to_xinput_bits() {
        // A and RB together: the menu's open chord must land on the
        // XInput bits input.rs watches (0x1000 | 0x0200).
        let both = GamepadButtons(GamepadButtons::A.0 | GamepadButtons::RightShoulder.0);
        assert_eq!(wgi::map_buttons(both), 0x1000 | 0x0200);
        // The d-pad keeps its XInput places.
        assert_eq!(wgi::map_buttons(GamepadButtons::DPadUp), 0x0001);
        assert_eq!(wgi::map_buttons(GamepadButtons::DPadLeft), 0x0004);
        // Nothing pressed: nothing mapped.
        assert_eq!(wgi::map_buttons(GamepadButtons::None), 0);
        // Paddles and the rest the menu does not use stay unmapped.
        assert_eq!(wgi::map_buttons(GamepadButtons::Paddle1), 0);
    }

    #[test]
    fn deadzone_matches_xinput_feel() {
        // Inside the zone: silence.
        assert_eq!(wgi::deadzone(0.1, 0.24), 0.0);
        assert_eq!(wgi::deadzone(-0.2, 0.24), 0.0);
        // Full deflection stays full.
        assert_eq!(wgi::deadzone(1.0, 0.24), 1.0);
        assert_eq!(wgi::deadzone(-1.0, 0.24), -1.0);
        // Just past the zone rescales from zero, keeping the sign.
        let v = wgi::deadzone(0.5, 0.24);
        assert!(v > 0.0 && v < 0.5, "mid stick rescales, got {v}");
        assert!(wgi::deadzone(-0.5, 0.24) < 0.0);
    }
}
