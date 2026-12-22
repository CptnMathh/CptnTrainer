// CptnTrainer - Copyright (C) 2025-2026 CptnMath
// GNU Affero General Public License v3 with additional terms; see LICENSE.
//! Loads the real ASI against an inert PE fixture; never executes or modifies a game.
use std::{io::Write, time::{Duration, Instant}};
use CptnTrainer::winmac::{Capture, Frame};
use cptn_trainer_menu::winmac::Input;
use windows_sys::Win32::System::LibraryLoader::{LoadLibraryW, GetProcAddress};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 4, "winmac-smoke ASI FRAME_OUTPUT SCRATCH_APPDATA");
    // SAFETY: single-threaded, before loading the ASI or spawning any threads.
    unsafe {
        std::env::set_var("CPTNTRAINER_GAME_ACTIONS", "0");
        std::env::set_var("CPTNTRAINER_MENU", "1");
        std::env::set_var("CPTNTRAINER_MENU_OPEN", "0");
        std::env::set_var("LOCALAPPDATA", &args[3]);
    }
    let wide: Vec<u16> = args[1].encode_utf16().chain([0]).collect();
    // SAFETY: the tested local ASI path is NUL-terminated and remains loaded until process exit.
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    assert!(!module.is_null(), "LoadLibraryW failed: {}", unsafe { windows_sys::Win32::Foundation::GetLastError() });
    // SAFETY: the named versioned exports have these signatures.
    let init: unsafe extern "system" fn(*mut std::ffi::c_void, u32) -> i32 = unsafe {
        std::mem::transmute(GetProcAddress(module, c"WinMacModInitializeV2".as_ptr().cast()).expect("initializer export"))
    };
    let ui: unsafe extern "system" fn(*const Input, *mut Frame) -> i32 = unsafe {
        std::mem::transmute(GetProcAddress(module, c"WinMacModUiV1".as_ptr().cast()).expect("UI export"))
    };
    let capture: unsafe extern "system" fn(*const Input, *mut Capture) -> i32 = unsafe {
        std::mem::transmute(GetProcAddress(module, c"WinMacModCaptureV1".as_ptr().cast()).expect("capture export"))
    };
    let mut image = vec![0u8; 8192].into_boxed_slice();
    image[..2].copy_from_slice(b"MZ");
    image[0x3c..0x40].copy_from_slice(&0x100u32.to_le_bytes());
    image[0x100..0x104].copy_from_slice(b"PE\0\0");
    image[0x104..0x106].copy_from_slice(&0x8664u16.to_le_bytes());
    image[0x114..0x116].copy_from_slice(&240u16.to_le_bytes());
    image[0x118..0x11a].copy_from_slice(&0x20bu16.to_le_bytes());
    image[0x150..0x154].copy_from_slice(&8192u32.to_le_bytes());
    // SAFETY: this inert fixture is readable and deliberately has no sections, entry point,
    // imports or TLS callbacks. Game actions are disabled; nothing from it is ever executed.
    assert_eq!(unsafe { init(image.as_mut_ptr().cast(), 7) }, 1);
    std::mem::forget(image);
    let mut input = Input { flags: 13, width: 1280., height: 720., ..Input::default() };
    let mut frame = Frame::default();
    let poll = |input: &Input, frame: &mut Frame| {
        // SAFETY: live ABI buffers; each returned draw buffer is consumed before the next call.
        assert_eq!(unsafe { ui(input, frame) }, 1, "{}", String::from_utf8_lossy(&frame.error));
    };
    let menu_drawn = |frame: &Frame| {
        if frame.command_count == 0 { return false; }
        // SAFETY: called before the next UI callback invalidates the draw buffer.
        unsafe { std::slice::from_raw_parts(frame.commands, frame.command_count as usize) }
            .iter().any(|command| command.texture == 1)
    };
    poll(&input, &mut frame);
    std::thread::sleep(Duration::from_millis(100));
    input.keys[0x73] = 1;
    let start = Instant::now();
    loop {
        poll(&input, &mut frame);
        if menu_drawn(&frame) && frame.texture_count != 0 { break; }
        assert!(start.elapsed() < Duration::from_secs(10), "F4 did not produce the menu");
        std::thread::sleep(Duration::from_millis(15));
    }
    let mut file = std::fs::File::create(&args[2]).unwrap();
    for n in [1280u32, 720, frame.vertex_count, frame.index_count, frame.command_count, frame.texture_count] {
        file.write_all(&n.to_le_bytes()).unwrap();
    }
    // SAFETY: the successful callback's buffers stay live until the next UI call.
    unsafe {
        file.write_all(std::slice::from_raw_parts(frame.vertices.cast::<u8>(), frame.vertex_count as usize * 20)).unwrap();
        file.write_all(std::slice::from_raw_parts(frame.indices.cast::<u8>(), frame.index_count as usize * 4)).unwrap();
        file.write_all(std::slice::from_raw_parts(frame.commands.cast::<u8>(), frame.command_count as usize * 32)).unwrap();
        for texture in std::slice::from_raw_parts(frame.textures, frame.texture_count as usize) {
            for n in [texture.id, texture.width, texture.height, texture.destroy] { file.write_all(&n.to_le_bytes()).unwrap(); }
            file.write_all(std::slice::from_raw_parts(texture.pixels, texture.width as usize * texture.height as usize * 4)).unwrap();
        }
    }
    let mut mask = Capture::default();
    // SAFETY: valid capture buffers matching the export.
    assert_eq!(unsafe { capture(&input, &mut mask) }, 1);
    assert_ne!(mask.pad_buttons & 0xf, 0, "open menu owns the D-pad");
    assert_eq!(mask.pad_axes, 0);
    assert_eq!(mask.keys[b'W' as usize], 0);
    input.keys[0x73] = 0;
    for _ in 0..25 { poll(&input, &mut frame); std::thread::sleep(Duration::from_millis(15)); }
    input.keys[0x73] = 1;
    for _ in 0..15 { poll(&input, &mut frame); std::thread::sleep(Duration::from_millis(15)); }
    assert!(!menu_drawn(&frame), "F4 must close the menu (independent HUDs can remain)");
    // SAFETY: valid capture buffers matching the export.
    assert_eq!(unsafe { capture(&input, &mut mask) }, 1);
    assert_eq!(mask.pad_buttons, 0, "closing releases menu button ownership");
    input.keys[0x73] = 0;
    poll(&input, &mut frame);
    std::thread::sleep(Duration::from_millis(220));
    input.pad_buttons = 0x1200;
    for _ in 0..20 { poll(&input, &mut frame); std::thread::sleep(Duration::from_millis(15)); }
    assert!(menu_drawn(&frame), "RB+A must open the menu");
    input.flags |= 2;
    poll(&input, &mut frame);
    assert_eq!(frame.flags & 1, 0, "host settings must hide the trainer");
    println!("ASI smoke passed: real DLL load, inert-title initialization, F4 open/close, RB+A, selective input and settings priority.");
}
