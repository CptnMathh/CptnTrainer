//! Starts VISE, the MIT-licensed mod loader of letilav0
//! (<https://github.com/letilav0/VISE>), so that VISE mods run with CptnTrainer
//! alone. The injector puts its files in the `vise` folder; without them this
//! does nothing. VISE then stays loaded until the game exits: an uninject
//! leaves it running, and the next inject finds it there.

use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleHandleW, GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
    LoadLibraryExW,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::Shell::{FOLDERID_ProgramFiles, SHGetKnownFolderPath};

use crate::overlay::log;

const CORE: &str = "vise_core.dll";

/// Loads VISE Core and hands it its folder. Once per game process.
pub fn start() {
    let name: Vec<u16> = wide(Path::new(CORE));
    // SAFETY: a null-terminated name; the handle is only compared to null.
    if !unsafe { GetModuleHandleW(name.as_ptr()) }.is_null() {
        log("vise: already running in this game, left as is");
        return;
    }
    let Some(root) = roots().into_iter().find(|r| r.join(CORE).is_file()) else {
        return;
    };
    let core = wide(&root.join(CORE));
    // SAFETY: a full, null-terminated path; the module is never freed, VISE
    // owns threads and hooks inside it.
    let module = unsafe {
        LoadLibraryExW(
            core.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if module.is_null() {
        // SAFETY: no preconditions.
        let error = unsafe { GetLastError() };
        log(&format!("vise: {CORE} did not load (error {error})"));
        return;
    }
    // SAFETY: the module is loaded and the name is null-terminated.
    let Some(bootstrap) = (unsafe { GetProcAddress(module, c"vise_core_bootstrap".as_ptr().cast()) }) else {
        log("vise: vise_core.dll has no vise_core_bootstrap, not started");
        return;
    };
    // SAFETY: VISE declares `int vise_core_bootstrap(const wchar_t* root_dir)`.
    let bootstrap: unsafe extern "C" fn(*const u16) -> i32 = unsafe { std::mem::transmute(bootstrap) };
    let dir = wide(&root);
    // SAFETY: a null-terminated path that outlives the call.
    let result = unsafe { bootstrap(dir.as_ptr()) };
    if result == 1 {
        log(&format!("vise: started from {}", root.display()));
    } else {
        log(&format!("vise: bootstrap refused ({result}), see vise.log"));
    }
}

/// Where VISE may be. An Administrator game only takes the Program Files copy:
/// VISE loads whatever plugins its folder holds, and any program of the user
/// can write to the other one.
fn roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if !is_elevated() {
        roots.push(cptn_trainer_menu::settings::dir().join("vise"));
    }
    if let Some(files) = program_files() {
        roots.push(files.join("CptnTrainer").join("vise"));
    }
    roots
}

/// Whether the game runs as Administrator; a token that cannot be read counts
/// as yes, the careful answer.
fn is_elevated() -> bool {
    let mut token: HANDLE = std::ptr::null_mut();
    let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut size = 0;
    // SAFETY: the out pointers are ours and sized honestly; the token is closed.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return true;
        }
        let read = GetTokenInformation(
            token,
            TokenElevation,
            (&raw mut elevation).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        );
        CloseHandle(token);
        read == 0 || elevation.TokenIsElevated != 0
    }
}

fn program_files() -> Option<PathBuf> {
    let mut raw: *mut u16 = std::ptr::null_mut();
    // SAFETY: on success `raw` is a null-terminated string, freed below.
    unsafe {
        let hr = SHGetKnownFolderPath(&FOLDERID_ProgramFiles, 0, std::ptr::null_mut(), &mut raw);
        let path = (hr >= 0 && !raw.is_null()).then(|| {
            let len = (0..).take_while(|&i| *raw.add(i) != 0).count();
            PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(raw, len)))
        });
        CoTaskMemFree(raw.cast());
        path
    }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}
