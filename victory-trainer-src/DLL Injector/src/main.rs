//! `trainer.exe`: puts `victory_trainer.dll` into the running title.
//!
//! The DLL is embedded in this exe — trainer.exe alone is enough, whatever
//! the game's exe is called. With no argument it looks for the process that
//! has the title's image mapped (`*-image-*.dll`, the module the
//! loader gives the game's own executable — independent of the exe's file
//! name) and offers an interactive pick; with a process id or an
//! executable's path it goes straight to it. The DLL does the rest — the
//! menu appears in the game, F5 or a long D-pad LEFT press opens it.

// The Win32 surface is unsafe end to end.
#![allow(unsafe_op_in_unsafe_fn)]

// Forces the cdylib to build before this bin so the include below finds it.
use victory_trainer as _;

use std::collections::HashSet;
use std::ffi::c_void;
use std::io::{BufRead, Write};
use std::path::PathBuf;

use windows_sys::Win32::Foundation::{CloseHandle, FALSE, HWND, INVALID_HANDLE_VALUE, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Module32FirstW, Module32NextW, Process32FirstW, Process32NextW,
    MODULEENTRY32W, PROCESSENTRY32W, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows_sys::Win32::System::Memory::{
    VirtualAllocEx, VirtualFreeEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE,
};
use windows_sys::Win32::System::Threading::{
    CreateRemoteThread, GetExitCodeThread, OpenProcess, WaitForSingleObject, PROCESS_CREATE_THREAD,
    PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
};

fn main() {
    let code = run();
    // Double-clicked, the console would close before the result is read.
    println!("Appuyez sur Entree pour fermer.");
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    std::process::exit(code);
}

/// The trainer DLL, compiled into this exe — trainer.exe needs no file
/// beside it. Written to the temp dir at run time for LoadLibraryW.
static DLL_BYTES: &[u8] =
    include_bytes!("../../Trainer src/target/release/victory_trainer.dll");

fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dll = match stage_dll() {
        Ok(path) => path,
        Err(why) => {
            eprintln!("cannot stage CptnTrainer.dll: {why}");
            return 2;
        }
    };
    let pid = match args.first() {
        Some(arg) => match target(arg) {
            Ok(pid) => pid,
            Err(why) => {
                eprintln!("{why}");
                return 2;
            }
        },
        None => match pick() {
            Ok(pid) => pid,
            Err(why) => {
                eprintln!("{why}");
                return 1;
            }
        },
    };
    match inject(pid, &dll) {
        Ok(()) => {
            println!("CptnTrainer.dll is in process {pid}.");
            println!("In the game: F5 or a long D-pad LEFT press opens the trainer.");
            println!("Its log: {}", log_path().display());
            0
        }
        Err(why) => {
            eprintln!("injection into {pid} failed: {why}");
            1
        }
    }
}

/// Writes the embedded DLL next to the log and returns its path.
fn stage_dll() -> std::io::Result<PathBuf> {
    let dir = log_path().parent().unwrap().to_path_buf();
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("CptnTrainer.dll");
    std::fs::write(&path, DLL_BYTES)?;
    Ok(path)
}

/// `CptnTrainer.log` in the trainer's folder
/// (`%LOCALAPPDATA%\victory\CptnTrainer\`) — where the DLL reports, and
/// where the DLL itself is staged for LoadLibraryW. Same path the DLL's
/// `victory_menu::settings::log_file()` writes to.
fn log_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(|dir| {
            PathBuf::from(dir)
                .join("victory")
                .join("CptnTrainer")
                .join("CptnTrainer.log")
        })
        .unwrap_or_else(|| {
            std::env::temp_dir()
                .join("victory-actions")
                .join("CptnTrainer.log")
        })
}

/// The pid `arg` names: a number, an exe's file name, or its full path.
fn target(arg: &str) -> Result<u32, String> {
    if let Ok(pid) = arg.parse::<u32>() {
        return processes()
            .iter()
            .any(|p| p.pid == pid)
            .then_some(pid)
            .ok_or_else(|| format!("no process {pid}"));
    }
    let want = PathBuf::from(arg);
    let name = want
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let found: Vec<u32> = processes()
        .into_iter()
        .filter(|p| {
            p.exe.to_lowercase() == name
                || (!want.is_absolute() && p.exe.to_lowercase().ends_with(&name))
        })
        .map(|p| p.pid)
        .collect();
    match found.len() {
        0 => Err(format!("no running process named {arg}")),
        1 => Ok(found[0]),
        _ => Err(format!("{arg} is running as {} processes; give a pid", found.len())),
    }
}

/// With no argument the user picks the process among the "Applications"
/// — the processes that own a visible window, like Task Manager's list —
/// never the background ones (svchost, system…). The detected game
/// candidates come first whatever their windows; a pid or an exe name
/// typed at the prompt still reaches any process through `target`.
fn pick() -> Result<u32, String> {
    let all = processes();
    let apps = app_pids();
    let mut shown_pids: Vec<u32> = all
        .iter()
        .filter(|p| has_title_image(p.pid) || is_game_exe(&p.exe))
        .map(|p| p.pid)
        .collect();
    for p in &all {
        if apps.contains(&p.pid) && !shown_pids.contains(&p.pid) {
            shown_pids.push(p.pid);
        }
    }
    if shown_pids.is_empty() {
        return Err("no application window found (a pid or exe name still works)".into());
    }
    println!("Applications — pick one (number, pid or exe name):");
    let shown: Vec<&Proc> = shown_pids
        .iter()
        .filter_map(|pid| all.iter().find(|p| p.pid == *pid))
        .collect();
    for (i, p) in shown.iter().enumerate() {
        println!("  {:>2}. {:>7}  {}", i + 1, p.pid, p.exe);
    }
    choose(&shown)
}

/// The pids owning at least one visible top-level window.
fn app_pids() -> HashSet<u32> {
    let mut pids = HashSet::new();
    // SAFETY: the callback only inserts into the set it is handed.
    unsafe extern "system" fn each(hwnd: HWND, lp: LPARAM) -> i32 {
        if IsWindowVisible(hwnd) != 0 {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != 0 {
                (*(lp as *mut HashSet<u32>)).insert(pid);
            }
        }
        1
    }
    // SAFETY: a plain enumeration; `each` keeps the walk going (nonzero).
    unsafe {
        EnumWindows(Some(each), &mut pids as *mut HashSet<u32> as LPARAM);
    }
    pids
}

/// Reads a line and resolves it to a pid: a list number, or a pid / exe
/// name (same matching as the command-line argument).
fn choose(shown: &[&Proc]) -> Result<u32, String> {
    print!("Choice [1-{} or pid or exe name]: ", shown.len());
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    if std::io::stdin().lock().read_line(&mut line).is_err() {
        return Err("no input".into());
    }
    let answer = line.trim();
    if let Ok(n) = answer.parse::<usize>() {
        // A small number is a list index; anything else is tried as a pid
        // or an exe name by `target`.
        if n >= 1 && n <= shown.len() {
            return Ok(shown[n - 1].pid);
        }
    }
    if answer.is_empty() {
        return Err("nothing chosen".into());
    }
    target(answer)
}

/// Exe names the title is known to run under — a fallback for when the
/// image module is not (yet) mapped or is named differently.
fn is_game_exe(exe: &str) -> bool {
    let exe = exe.to_lowercase();
    exe == "victory.exe"
        || exe.contains("scarlett")
        || exe.contains("gta6")
        || exe.contains("darner")
        || exe.contains("foxhound")
}

struct Proc {
    pid: u32,
    exe: String,
}

/// Every process's pid and exe file name.
fn processes() -> Vec<Proc> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut out = Vec::new();
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let exe = String::from_utf16_lossy(
                    &entry.szExeFile[..entry
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExeFile.len())],
                );
                out.push(Proc {
                    pid: entry.th32ProcessID,
                    exe,
                });
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        out
    }
}

/// Whether `pid`'s module list has a `*-image-*.dll` (the game's
/// executable, mapped by the loader under that name).
fn has_title_image(pid: u32) -> bool {
    unsafe {
        let process = OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
            FALSE,
            pid,
        );
        if process.is_null() {
            return false;
        }
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid);
        let mut found = false;
        if snap != INVALID_HANDLE_VALUE {
            let mut entry: MODULEENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<MODULEENTRY32W>() as u32;
            if Module32FirstW(snap, &mut entry) != 0 {
                loop {
                    let name = String::from_utf16_lossy(
                        &entry.szModule[..entry
                            .szModule
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(entry.szModule.len())],
                    )
                    .to_lowercase();
                    // Any port's image: `*-image-*.dll`,
                    // `darner-image-*.dll`, `foxhound-image-*.dll`…
                    if name.contains("-image-") && name.ends_with(".dll") {
                        found = true;
                        break;
                    }
                    if Module32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        CloseHandle(process);
        found
    }
}

/// `LoadLibraryW` of `dll` into `pid`, the classic remote thread.
fn inject(pid: u32, dll: &std::path::Path) -> Result<(), String> {
    let path: Vec<u16> = dll
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let process = OpenProcess(
            PROCESS_CREATE_THREAD | PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION
                | PROCESS_VM_WRITE | PROCESS_VM_READ,
            FALSE,
            pid,
        );
        if process.is_null() {
            return Err(format!("OpenProcess: {}", std::io::Error::last_os_error()));
        }
        let size = path.len() * 2;
        let remote = VirtualAllocEx(
            process,
            std::ptr::null(),
            size,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        );
        if remote.is_null() {
            CloseHandle(process);
            return Err("VirtualAllocEx failed".into());
        }
        let written = WriteProcessMemory(
            process,
            remote,
            path.as_ptr() as *const c_void,
            size,
            std::ptr::null_mut(),
        );
        if written == 0 {
            VirtualFreeEx(process, remote, 0, MEM_RELEASE);
            CloseHandle(process);
            return Err("WriteProcessMemory failed".into());
        }
        let kernel32 = GetModuleHandleW(wide("kernel32.dll").as_ptr());
        let load_library = GetProcAddress(kernel32, b"LoadLibraryW\0".as_ptr());
        let Some(load_library) = load_library else {
            VirtualFreeEx(process, remote, 0, MEM_RELEASE);
            CloseHandle(process);
            return Err("LoadLibraryW not found".into());
        };
        let thread = CreateRemoteThread(
            process,
            std::ptr::null(),
            0,
            Some(std::mem::transmute::<
                usize,
                unsafe extern "system" fn(*mut c_void) -> u32,
            >(load_library as usize)),
            remote,
            0,
            std::ptr::null_mut(),
        );
        if thread.is_null() {
            VirtualFreeEx(process, remote, 0, MEM_RELEASE);
            CloseHandle(process);
            return Err(format!("CreateRemoteThread: {}", std::io::Error::last_os_error()));
        }
        WaitForSingleObject(thread, 10_000);
        let mut code: u32 = 0;
        GetExitCodeThread(thread, &mut code);
        CloseHandle(thread);
        VirtualFreeEx(process, remote, 0, MEM_RELEASE);
        CloseHandle(process);
        if code == 0 {
            return Err("LoadLibraryW returned null in the target".into());
        }
        Ok(())
    }
}

/// `text` as a null-terminated UTF-16 string.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

