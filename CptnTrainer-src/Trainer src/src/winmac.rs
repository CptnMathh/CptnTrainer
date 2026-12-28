// CptnTrainer - Copyright (C) 2025-2026 CptnMath
// GNU Affero General Public License v3 with additional terms; see LICENSE.
//! ASI entry points and CPU-layer submission to the existing WinMac Metal renderer.
#![allow(non_snake_case)]

use std::sync::Mutex;
use cptn_trainer_menu::{self as menu, winmac::Input};
use menu::paint::Layers;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex { pub x: f32, pub y: f32, pub u: f32, pub v: f32, pub color: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Command {
    pub clip: [f32; 4], pub count: u32, pub index_offset: u32, pub vertex_offset: u32, pub texture: u32,
}
#[repr(C)]
pub struct Texture { pub id: u32, pub width: u32, pub height: u32, pub destroy: u32, pub pixels: *const u8 }
#[repr(C)]
pub struct Frame {
    pub size: u32, pub flags: u32, pub vertex_count: u32, pub index_count: u32,
    pub command_count: u32, pub texture_count: u32,
    pub vertices: *const Vertex, pub indices: *const u32, pub commands: *const Command, pub textures: *const Texture,
    pub error: [u8; 160],
}
impl Default for Frame {
    fn default() -> Self {
        Self { size: size_of::<Self>() as u32, flags: 0, vertex_count: 0, index_count: 0,
            command_count: 0, texture_count: 0, vertices: std::ptr::null(), indices: std::ptr::null(),
            commands: std::ptr::null(), textures: std::ptr::null(), error: [0; 160] }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capture {
    pub size: u32,
    pub flags: u32,
    pub pad_buttons: u32,
    pub pad_axes: u32,
    pub mouse_buttons: u32,
    pub mouse_motion: u32,
    pub keys: [u8; 256],
}
impl Default for Capture {
    fn default() -> Self {
        Self { size: size_of::<Self>() as u32, flags: 0, pad_buttons: 0, pad_axes: 0,
            mouse_buttons: 0, mouse_motion: 0, keys: [0; 256] }
    }
}

#[derive(Default)]
struct Cached {
    version: Option<u64>,
    pixels: Vec<u8>,
}
#[derive(Default)]
struct Painter {
    cache: [Cached; 4],
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    commands: Vec<Command>,
    textures: Vec<Texture>,
}
// SAFETY: these pointers refer only to the owned cache buffers. The host serializes
// callbacks and finishes copying every buffer before permitting another callback.
unsafe impl Send for Painter {}
static PAINTER: Mutex<Option<Painter>> = Mutex::new(None);

fn straight_pixels(layers: &Layers) -> Result<Vec<u8>, &'static str> {
    let (width, height) = (layers.width as usize, layers.height as usize);
    if width == 0 || height == 0 || width > 4096 || height > 4096 ||
        layers.normal.len() != width * height * 4 || layers.selected.len() != width * height * 4 {
        return Err("CptnTrainer painted an invalid layer");
    }
    let mut pixels = layers.normal.as_ref().clone();
    if layers.rows > 0 {
        let top = (layers.band_top() as usize).min(height);
        let bottom = (top + layers.row_height as usize).min(height);
        pixels[top * width * 4..bottom * width * 4]
            .copy_from_slice(&layers.selected[top * width * 4..bottom * width * 4]);
    }
    for pixel in pixels.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = if alpha == 0 { 0 } else {
                ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8
            };
        }
    }
    Ok(pixels)
}

impl Painter {
    fn layer(&mut self, index: usize, version: u64, layers: &Layers, at: (f32, f32), input: &Input)
        -> Result<(), &'static str>
    {
        let cache = &mut self.cache[index];
        if cache.version != Some(version) {
            cache.pixels = straight_pixels(layers)?;
            cache.version = Some(version);
            self.textures.push(Texture { id: index as u32 + 1, width: layers.width,
                height: layers.height, destroy: 0, pixels: cache.pixels.as_ptr() });
        }
        let base = self.vertices.len() as u32;
        let start = self.indices.len() as u32;
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            self.vertices.push(Vertex { x: at.0 + u * layers.width as f32,
                y: at.1 + v * layers.height as f32, u, v, color: u32::MAX });
        }
        self.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        self.commands.push(Command { clip: [0., 0., input.width, input.height], count: 6,
            index_offset: start, vertex_offset: 0, texture: index as u32 + 1 });
        Ok(())
    }

    fn frame(&mut self, input: &Input, out: &mut Frame) -> Result<(), &'static str> {
        self.vertices.clear();
        self.indices.clear();
        self.commands.clear();
        self.textures.clear();
        if input.flags & 7 != 5 {
            menu::knobs::set_menu_at(None);
            return Ok(());
        }
        if let Some(frame) = menu::overlay::frame() {
            let at = frame.origin.unwrap_or((0, 0));
            self.layer(1, frame.version, &frame.layers, (at.0 as f32, at.1 as f32), input)?;
        }
        if let Some(frame) = menu::frame(input.height as u32) {
            let (left, top) = menu::paint::origin();
            let at = ((left * frame.layers.scale).round(), (top * frame.layers.scale).round());
            menu::knobs::set_menu_at(Some((at.0 as i32, at.1 as i32)));
            self.layer(0, frame.version, &frame.layers, at, input)?;
        } else {
            menu::knobs::set_menu_at(None);
        }
        if let Some(frame) = menu::overlay::notes_frame() {
            let at = frame.origin.unwrap_or((0, 0));
            self.layer(3, frame.version, &frame.layers, (at.0 as f32, at.1 as f32), input)?;
        }
        if menu::knobs::mouse_ours() && input.mouse_x >= 0. && input.mouse_y >= 0. {
            let scale = (input.height / 1080.).max(1.);
            let (layers, tip) = menu::paint::pointer(scale);
            self.layer(2, u64::from(scale.to_bits()), &layers,
                (input.mouse_x - tip as f32, input.mouse_y - tip as f32), input)?;
        }
        out.flags = u32::from(!self.commands.is_empty());
        out.vertex_count = self.vertices.len() as u32;
        out.index_count = self.indices.len() as u32;
        out.command_count = self.commands.len() as u32;
        out.texture_count = self.textures.len() as u32;
        out.vertices = self.vertices.as_ptr();
        out.indices = self.indices.as_ptr();
        out.commands = self.commands.as_ptr();
        out.textures = self.textures.as_ptr();
        Ok(())
    }
}

fn captures(input: &Input, open: bool, typing: bool, mouse: bool, wheel: bool, locker: bool) -> Capture {
    let mut capture = Capture::default();
    if input.flags & 3 != 1 { return capture; }
    capture.flags = u32::from(mouse);
    capture.mouse_buttons = if mouse { 31 } else { 0 };
    capture.mouse_motion = u32::from(mouse);
    capture.keys[0x73] = 1;
    capture.keys[0x2d] = 1;
    capture.keys[0x77] = u8::from(menu::waiting_activation());
    if !open && input.keys[0x75] != 0 && input.keys[0x31..=0x33].iter().any(|&key| key != 0) {
        capture.keys[0x75] = 1;
        capture.keys[0x31..=0x33].copy_from_slice(&input.keys[0x31..=0x33]);
    }
    let chord = input.pad_buttons & 0x1200 == 0x1200;
    if open { capture.pad_buttons = u32::from(menu::input::PAD_MENU); }
    if chord { capture.pad_buttons |= 0x1200; }
    if wheel || locker {
        capture.pad_buttons = 0xffff;
        capture.pad_axes = 15;
    }
    for key in 0..256 {
        let writing = matches!(key, 0x10 | 0x11 | 0x1b | 0x20 | 0x30..=0x39 | 0x41..=0x5a | 0xa0..=0xa3 | 0xbd);
        let menu_key = menu::input::KEYS.iter().any(|&(vk, _)| key == vk as usize)
            || matches!(key, 0x2e | 0x48 | 0x4a | 0x71)
            || (key == 0x46 && input.keys[0x11] != 0);
        let wheel_key = matches!(key, 0x09 | 0x1b | 0x21 | 0x22 | 0x31..=0x38 | 0x45 | 0x46 | 0x51 | 0x52 | 0x59 | 0x5a | 0xbc | 0xbe);
        let locker_key = writing || matches!(key, 0x08 | 0x09 | 0x0d | 0x21..=0x28 | 0xbc | 0xbe);
        if (open && menu_key) || (typing && writing) || (wheel && wheel_key) || (locker && locker_key)
            || (!open && menu::spooner::editor_blocks(key as i32)) {
            capture.keys[key] = 1;
        }
    }
    capture
}

/// # Safety
/// Input and output are live, correctly sized host ABI buffers.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn WinMacModUiV1(input: *const Input, out: *mut Frame) -> i32 {
    if input.is_null() || out.is_null() { return 0; }
    // SAFETY: guaranteed by this entry point's host contract.
    let (input, out) = unsafe { (&*input, &mut *out) };
    *out = Frame::default();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if input.size != size_of::<Input>() as u32 { return Err("Unsupported WinMac input ABI"); }
        if input.flags & 8 == 0 { return Err("Install the matched CptnTrainer WinMac host: selective input ABI missing"); }
        menu::winmac::submit(*input);
        PAINTER.lock().map_err(|_| "CptnTrainer renderer lock poisoned")?
            .get_or_insert_with(Painter::default).frame(input, out)
    }));
    match result {
        Ok(Ok(())) => 1,
        failure => {
            let message = match failure {
                Ok(Err(message)) => message,
                _ => "CptnTrainer native UI panicked; restart the game",
            };
            *out = Frame::default();
            let count = message.len().min(out.error.len() - 1);
            out.error[..count].copy_from_slice(&message.as_bytes()[..count]);
            eprintln!("CptnTrainer: {message}");
            0
        }
    }
}

/// # Safety
/// Called synchronously after the UI callback with valid ABI buffers.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn WinMacModCaptureV1(input: *const Input, out: *mut Capture) -> i32 {
    if input.is_null() || out.is_null() { return 0; }
    // SAFETY: guaranteed by the host ABI; no pointer escapes.
    let (input, out) = unsafe { (&*input, &mut *out) };
    if input.size != size_of::<Input>() as u32 { return 0; }
    match std::panic::catch_unwind(|| captures(input, menu::is_open(), menu::knobs::typing(),
        menu::knobs::mouse_ours(), menu::emotewheel::wheel_open(), menu::emotewheel::locker_open())) {
        Ok(capture) => { *out = capture; 1 }
        Err(_) => { eprintln!("CptnTrainer: input capture panicked"); 0 }
    }
}

/// # Safety
/// The host supplies its live title mapping and relocated static TLS index.
#[cfg(windows)]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn WinMacModInitializeV2(base: *mut std::ffi::c_void, tls: u32) -> i32 {
    let result = std::panic::catch_unwind(|| {
        // SAFETY: the host owns this mapping for the process lifetime.
        unsafe { menu::winmac::initialize(base as usize, tls) }
    });
    match result {
        Ok(Ok(())) => { eprintln!("CptnTrainer: native Metal ASI ready; F4 / Insert / RB+A"); 1 }
        failure => {
            eprintln!("CptnTrainer: initialization failed: {failure:?}");
            // SAFETY: setting this thread's Win32 error for the loader.
            unsafe { windows_sys::Win32::Foundation::SetLastError(1114) };
            0
        }
    }
}

#[cfg(windows)]
#[unsafe(no_mangle)]
pub extern "system" fn DllMain(_: *mut std::ffi::c_void, _: u32, _: *mut std::ffi::c_void) -> i32 { 1 }

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn dpad_menu_leaves_sticks_triggers_and_unrelated_keys_alone() {
        let input = Input { flags: 13, left_x: 0.9, left_y: -0.8, right_x: 0.5,
            left_trigger: 1., right_trigger: 0.7, ..Input::default() };
        let mask = captures(&input, true, false, false, false, false);
        assert_eq!(mask.pad_axes, 0);
        assert_eq!(mask.pad_buttons & 0xc100, 0);
        assert_eq!(mask.keys[b'W' as usize], 0);
        assert_eq!(mask.keys[b'F' as usize], 0);
        assert_eq!(mask.keys[0x26], 1);
        assert_eq!(mask.flags | mask.mouse_buttons | mask.mouse_motion, 0);
        menu::winmac::submit(input);
        let mut pad = menu::poll::Pads::default();
        assert_eq!(pad.sticks().unwrap().0, 0.9);
        let held = menu::input::Held::of_pad(pad.buttons());
        assert!(!held.has(menu::model::Input::Up) && !held.has(menu::model::Input::Left));
        menu::winmac::submit(Input { pad_buttons: 1, ..input });
        assert!(menu::input::Held::of_pad(pad.buttons()).has(menu::model::Input::Up));
        menu::winmac::submit(Input::default());
    }

    #[test]
    fn opening_chord_typing_and_host_settings_have_correct_ownership() {
        let mut input = Input { flags: 13, pad_buttons: 0x1200, ..Input::default() };
        assert_eq!(captures(&input, false, false, false, false, false).pad_buttons, 0x1200);
        input.keys[0x75] = 1;
        input.keys[b'2' as usize] = 1;
        let preset = captures(&input, false, false, false, false, false);
        assert_eq!(preset.keys[0x75], 1);
        assert_eq!(preset.keys[b'2' as usize], 1);
        assert_eq!(preset.keys[b'1' as usize], 0);
        input.keys[0x11] = 1;
        let search = captures(&input, true, true, false, false, false);
        assert_eq!(search.keys[b'F' as usize], 1);
        assert_eq!(search.keys[b'W' as usize], 1);
        assert_eq!(search.keys[0x79], 0);
        input.flags |= 2;
        let suspended = captures(&input, true, true, true, true, true);
        assert!(suspended.keys.iter().all(|&key| key == 0));
        assert_eq!(suspended.pad_buttons | suspended.pad_axes | suspended.flags, 0);
    }

    #[test]
    fn highlight_and_premultiplied_alpha_reach_metal_correctly() {
        let layers = Layers { width: 1, height: 2,
            normal: Arc::new(vec![64, 32, 0, 128, 1, 2, 3, 0]),
            selected: Arc::new(vec![0; 4].into_iter().chain([10, 20, 30, 255]).collect()),
            rows_top: 1, rows: 1, row_height: 1, ..Layers::default() };
        assert_eq!(straight_pixels(&layers).unwrap(), [128, 64, 0, 128, 10, 20, 30, 255]);
        let mut painter = Painter::default();
        let input = Input { width: 1920., height: 1080., ..Input::default() };
        painter.layer(0, 1, &layers, (28., 28.), &input).unwrap();
        assert_eq!(painter.textures.len(), 1);
        painter.textures.clear();
        painter.layer(0, 1, &layers, (30., 28.), &input).unwrap();
        assert!(painter.textures.is_empty());
        assert_eq!(painter.vertices[4].x, 30.);
    }
}
