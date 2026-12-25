//! Starts VISE, the MIT-licensed mod loader of letilav0
//! (<https://github.com/letilav0/VISE>), so that VISE mods run with CptnTrainer
//! alone. The injector puts its files in the `vise` folder; without them this
//! does nothing. When mods are installed beside the game, where VISE installers
//! put them, VISE is set up and started there instead. It then stays loaded
//! until the game exits: an uninject leaves it running, and the next inject
//! finds it there.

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

/// In a game folder: the files CptnTrainer wrote there, one per line. Only
/// those are ever updated; anything else in the folder is someone else's.
const OWNED: &str = "cptntrainer-vise.txt";

/// Loads VISE Core and hands it its folder. Once per game process.
pub fn start() {
    let name: Vec<u16> = wide(Path::new(CORE));
    // SAFETY: a null-terminated name; the handle is only compared to null.
    if !unsafe { GetModuleHandleW(name.as_ptr()) }.is_null() {
        log("vise: already running in this game, left as is");
        return;
    }
    let Some(mut root) = roots().into_iter().find(|r| r.join(CORE).is_file()) else {
        return;
    };
    // An Administrator game keeps to Program Files, see `roots`.
    if !is_elevated()
        && let Ok(exe) = std::env::current_exe()
        && let Some(game) = exe.parent()
        && has_mods(game)
    {
        match set_up(&root, game) {
            Ok(()) => root = game.to_path_buf(),
            Err(e) => log(&format!("vise: the game folder could not be set up ({e})")),
        }
    }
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

/// Whether VISE mods are installed beside the game: scripts or plugins next to
/// its exe, or streamed assets there or one folder up (a runner's `bin`).
fn has_mods(game: &Path) -> bool {
    let holds = |folder: &str, extension: &str| {
        std::fs::read_dir(game.join(folder)).is_ok_and(|entries| {
            entries.flatten().any(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case(extension)))
        })
    };
    holds("scripts", "luau")
        || holds("plugins", "asi")
        || game.join("mods").join("stream").is_dir()
        || parent_stream(game).is_some()
}

fn parent_stream(game: &Path) -> Option<PathBuf> {
    Some(game.parent()?.join("mods").join("stream")).filter(|p| p.is_dir())
}

/// Copies VISE from `source` into the game folder. A VISE the player installed
/// there themselves is left exactly as it is.
fn set_up(source: &Path, game: &Path) -> std::io::Result<()> {
    let owned = std::fs::read_to_string(game.join(OWNED)).ok();
    if owned.is_none() && game.join(CORE).is_file() {
        return Ok(());
    }
    let mut owned: Vec<String> = owned.unwrap_or_default().lines().map(str::to_owned).collect();
    let mut files = vec![CORE.to_owned(), "ViceHook.dll".to_owned()];
    for folder in ["profiles", "scripts/lib"] {
        list(source, folder, &mut files)?;
    }
    for plugin in ["vise-luau.asi", "vise-vfs.asi", "vise-textures.asi"] {
        files.push(format!("plugins/{plugin}"));
    }
    for name in files {
        let bytes = std::fs::read(source.join(&name))?;
        write_owned(game, &name, &bytes, &mut owned)?;
    }
    // Written once, then the player's to edit.
    let ini = game.join("vise.ini");
    if !ini.exists() {
        std::fs::copy(source.join("vise.ini"), ini)?;
    }
    let vfs = game.join("vise-vfs.ini");
    if !vfs.exists() && !game.join("mods").join("stream").is_dir() && parent_stream(game).is_some() {
        std::fs::write(vfs, "[vfs]\nstream_dir = ../mods/stream\n")?;
    }
    Ok(())
}

/// Writes `name` when it is missing, or ours and out of date, and records it.
fn write_owned(game: &Path, name: &str, bytes: &[u8], owned: &mut Vec<String>) -> std::io::Result<()> {
    let path = game.join(name);
    let ours = owned.iter().any(|o| o == name);
    if path.exists() && (!ours || std::fs::read(&path).is_ok_and(|b| b == bytes)) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, bytes)?;
    if !ours {
        owned.push(name.to_owned());
        std::fs::write(game.join(OWNED), owned.join("\n"))?;
    }
    Ok(())
}

/// Every file under `root/folder`, as `/`-separated names relative to `root`.
fn list(root: &Path, folder: &str, files: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(root.join(folder))? {
        let entry = entry?;
        let name = format!("{folder}/{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            list(root, &name, files)?;
        } else {
            files.push(name);
        }
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A runner laid out like the players': mods in `bin` and in `mods/stream`.
    #[test]
    fn a_game_folder_with_mods_gets_vise_and_keeps_its_files() {
        let base = std::env::temp_dir().join(format!("cptn-vise-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (source, game) = (base.join("source"), base.join("runner").join("bin"));
        for name in [
            CORE,
            "ViceHook.dll",
            "vise.ini",
            "profiles/1.0.2.1.json",
            "scripts/lib/ui_kit.luau",
            "plugins/vise-luau.asi",
            "plugins/vise-vfs.asi",
            "plugins/vise-textures.asi",
        ] {
            let path = source.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "v1").unwrap();
        }
        std::fs::create_dir_all(game.join("scripts")).unwrap();
        assert!(!has_mods(&game));
        std::fs::write(game.join("scripts").join("06-grip.luau"), "mine").unwrap();
        std::fs::create_dir_all(base.join("runner").join("mods").join("stream")).unwrap();
        std::fs::write(game.join("ViceHook.dll"), "someone else's").unwrap();
        assert!(has_mods(&game));

        set_up(&source, &game).unwrap();
        let read = |name: &str| std::fs::read_to_string(game.join(name)).unwrap();
        assert_eq!(read(CORE), "v1");
        assert_eq!(read("scripts/06-grip.luau"), "mine");
        assert_eq!(read("ViceHook.dll"), "someone else's");
        assert!(read("vise-vfs.ini").contains("stream_dir = ../mods/stream"));

        // An update replaces what CptnTrainer wrote, and only that.
        std::fs::write(source.join(CORE), "v2").unwrap();
        std::fs::write(source.join("vise.ini"), "v2").unwrap();
        set_up(&source, &game).unwrap();
        assert_eq!(read(CORE), "v2");
        assert_eq!(read("vise.ini"), "v1");
        assert_eq!(read("ViceHook.dll"), "someone else's");

        // Without our list, a VISE already there is the player's own.
        std::fs::remove_file(game.join(OWNED)).unwrap();
        std::fs::write(game.join(CORE), "theirs").unwrap();
        set_up(&source, &game).unwrap();
        assert_eq!(read(CORE), "theirs");
        let _ = std::fs::remove_dir_all(&base);
    }
}
