// CptnTrainer - Copyright (C) 2025-2026 CptnMath
// GNU Affero General Public License v3 with additional terms; see LICENSE.
//! Native Metal input and the host-provided title identity. No Win32 overlay hooks.

use std::sync::{Mutex, atomic::{AtomicU32, AtomicUsize, Ordering}};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Input {
    pub size: u32,
    pub flags: u32,
    pub width: f32,
    pub height: f32,
    pub dt: f32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub wheel_x: f32,
    pub wheel_y: f32,
    pub pad_buttons: u32,
    pub left_x: f32,
    pub left_y: f32,
    pub right_x: f32,
    pub right_y: f32,
    pub left_trigger: f32,
    pub right_trigger: f32,
    pub mouse_buttons: u32,
    pub text_count: u32,
    pub keys: [u8; 256],
    pub text: [u32; 32],
}

impl Default for Input {
    fn default() -> Self {
        Self { size: size_of::<Self>() as u32, flags: 0, width: 0., height: 0., dt: 0.016,
            mouse_x: -1., mouse_y: -1., wheel_x: 0., wheel_y: 0., pad_buttons: 0,
            left_x: 0., left_y: 0., right_x: 0., right_y: 0., left_trigger: 0., right_trigger: 0.,
            mouse_buttons: 0, text_count: 0, keys: [0; 256], text: [0; 32] }
    }
}

static INPUT: Mutex<Option<Input>> = Mutex::new(None);
static BASE: AtomicUsize = AtomicUsize::new(0);
static TLS: AtomicU32 = AtomicU32::new(u32::MAX);

pub fn input() -> Input {
    INPUT.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or_default()
}

pub fn focused() -> bool { input().flags & 3 == 1 }

pub fn down(key: u8) -> bool {
    let input = input();
    if input.flags & 3 != 1 { return false; }
    let button = match key { 1 => Some(0), 2 => Some(1), 4 => Some(2), 5 => Some(3), 6 => Some(4), _ => None };
    button.map_or(input.keys[key as usize] != 0, |bit| input.mouse_buttons & (1 << bit) != 0)
}

pub fn submit(input: Input) {
    *INPUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(input);
    let focused = input.flags & 3 == 1;
    for (key, value) in input.keys.iter().enumerate() {
        crate::knobs::set_ll_key(key as u8, focused && *value != 0);
    }
    for bit in 0..5 {
        crate::knobs::set_ll_button(bit, focused && input.mouse_buttons & (1 << bit) != 0);
    }
    crate::knobs::set_title_under_mouse(focused);
    if focused && input.wheel_y != 0. {
        crate::knobs::add_wheel((input.wheel_y * 120.).round() as i32);
    }
    crate::set_output(input.width as u32, input.height as u32);
    crate::set_height(input.height as u32);
    crate::knobs::set_game_rect(focused.then_some((0, 0, input.width as i32, input.height as i32)));
}

pub fn title_base() -> Option<usize> {
    let base = BASE.load(Ordering::Acquire);
    (base != 0).then_some(base)
}

pub fn title_tls() -> Option<u32> {
    let tls = TLS.load(Ordering::Acquire);
    (tls != u32::MAX).then_some(tls)
}

/// # Safety
/// The host guarantees a live mapped title and its relocated static TLS index.
#[cfg(windows)]
pub unsafe fn initialize(base: usize, tls: u32) -> Result<(), &'static str> {
    if base == 0 || tls == u32::MAX { return Err("WinMac did not provide the title image and TLS index"); }
    if BASE.load(Ordering::Acquire) != 0 { return Err("CptnTrainer has already been initialized"); }
    crate::game::set_native_title(base)?;
    TLS.store(tls, Ordering::Release);
    BASE.store(base, Ordering::Release);
    crate::knobs::provide_keyboard_elsewhere(|| input().flags & 2 != 0);
    crate::start();
    Ok(())
}
