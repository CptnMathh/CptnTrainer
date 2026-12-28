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

use std::io::{Read, Seek, SeekFrom, Write};
use std::time::Duration;

use crate::log_path;

#[cfg(windows)]
use windows_sys::Win32::System::Console::{
    GetConsoleMode, GetConsoleScreenBufferInfo, GetStdHandle, INPUT_RECORD, KEY_EVENT,
    ReadConsoleInputW, SetConsoleMode, CONSOLE_SCREEN_BUFFER_INFO, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
    STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};

/// The filters, in the order the arrows walk them: (label, colour of the
/// lines it keeps).
const FILTERS: [(&str, &str); 5] = [
    ("ALL", "\x1b[97m"),
    ("MENU", "\x1b[36m"),
    ("CHEATS", "\x1b[33m"),
    ("HUD", "\x1b[35m"),
    ("INJECTION", "\x1b[32m"),
];

const RESET: &str = "\x1b[0m";
const DIM: &str = "\x1b[90m";
const BOLD: &str = "\x1b[1m";
/// A line that reports a failure reads red whatever its category.
const ERR: &str = "\x1b[31m";
/// The pinned header's height in rows: the title, then a hint line.
const HEADER_ROWS: usize = 2;
/// The pinned footer's height in rows: the filter bar, last line.
const FOOTER_ROWS: usize = 1;
/// How many recent lines are kept for re-filtering: changing the filter
/// repaints the screen from them, so the view answers the filter at
/// once instead of only colouring what arrives next.
const HISTORY: usize = 800;

/// What a line is about, for the filters.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cat {
    Menu,
    Cheats,
    Hud,
    Injection,
    Other,
}

/// The category of a log line, from its prefixes: `menu:` the menu's
/// presses, `update N:`/`spawn`/`native`/`try` the calls on the title's
/// thread, `inject`/`config:`/`trainer-dll:` the injection side, `hud`/
/// `fps`/`panel` the panels.
fn classify(line: &str) -> Cat {
    let l = line.to_ascii_lowercase();
    // `menu: hud:` lines are the panels' own: HUD before Menu.
    if l.contains("hud:") || l.contains("fps=") || l.contains("panel") || l.contains("details:") {
        return Cat::Hud;
    }
    if l.contains("menu:") {
        return Cat::Menu;
    }
    if l.contains("inject")
        || l.contains("config:")
        || l.contains("trainer-dll")
        || l.contains("module")
        || l.contains("hw:")
        || l.contains("sites")
        || l.contains("natives:")
        || l.contains("game window")
        || l.contains("input hooks")
        || l.contains("process")
        || l.contains("dll")
    {
        return Cat::Injection;
    }
    if l.contains("update ")
        || l.contains("spawn ")
        || l.contains("native ")
        || l.contains("cheat")
        || l.contains("teleport")
        || l.contains("wanted")
        || l.contains("weather")
        || l.contains("time ")
        || l.contains("try (")
        || l.contains("strip ")
        || l.contains("money at")
        || (l.contains(" at ") && l.contains(" s:"))
    {
        return Cat::Cheats;
    }
    Cat::Other
}

/// The colour a category's lines print in; `Other` stays dim.
fn colour(cat: Cat) -> &'static str {
    match cat {
        Cat::Menu => FILTERS[1].1,
        Cat::Cheats => FILTERS[2].1,
        Cat::Hud => FILTERS[3].1,
        Cat::Injection => FILTERS[4].1,
        Cat::Other => DIM,
    }
}

/// Whether a failed-looking line should read red.
fn is_error(line: &str) -> bool {
    let l = line.to_ascii_lowercase();
    ["fail", "error", "not found", "crash", "denied", "cannot"].iter().any(|w| l.contains(w))
}

/// One printed line, coloured by its category (red when it reports a
/// failure), only when the filter keeps it. `width` is the console's
/// cell count — a longer line would wrap and break the pinned header's
/// scroll region, so it is cut with an ellipsis (0: no limit).
fn show(line: &str, filter: usize, width: usize, out: &mut impl Write) {
    // A session's mark shows under every filter.
    if line.starts_with("=====") {
        let cut: String = line.chars().take(if width > 2 { width - 1 } else { usize::MAX }).collect();
        let _ = writeln!(out, "{BOLD}{cut}{RESET}");
        return;
    }
    let cat = classify(line);
    let index = match cat {
        Cat::Menu => 1,
        Cat::Cheats => 2,
        Cat::Hud => 3,
        Cat::Injection => 4,
        Cat::Other => usize::MAX,
    };
    if filter != 0 && index != filter {
        return;
    }
    let owned;
    let line = if width > 2 && line.chars().count() > width - 1 {
        owned = format!("{}…", line.chars().take(width - 2).collect::<String>());
        owned.as_str()
    } else {
        line
    };
    let c = if is_error(line) { ERR } else { colour(cat) };
    let _ = writeln!(out, "{c}{line}{RESET}");
}

/// The filter line's styled text, without the newline; it starts by
/// clearing the row it lands on.
fn banner_text(filter: usize) -> String {
    use std::fmt::Write as _;
    let mut s = String::from("\x1b[2K");
    let _ = write!(s, "{DIM}Filter: ");
    for (i, (name, colour)) in FILTERS.iter().enumerate() {
        if i == filter {
            let _ = write!(s, "{BOLD}{colour}[{name}]{RESET}{DIM}  ");
        } else {
            let _ = write!(s, "{name}  ");
        }
    }
    let _ = write!(
        s,
        " — \x1b[4m↑/↓ or ←/→\x1b[0m{DIM} change, \x1b[4mC\x1b[0m{DIM} clears, Q quits{RESET}"
    );
    s
}

/// The filter line, for a console without a pinned header: rewritten in
/// place on every change.
fn banner(filter: usize, out: &mut impl Write) {
    let _ = writeln!(out, "{}", banner_text(filter));
    let _ = out.flush();
}

/// The console window's (width, height) in cells, when there is a console
/// to ask.
#[cfg(windows)]
fn console_size() -> Option<(usize, usize)> {
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        if h.is_null() || h as isize == -1 {
            return None;
        }
        let mut info: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        if GetConsoleScreenBufferInfo(h, &mut info) == 0 {
            return None;
        }
        let w = i32::from(info.srWindow.Right) - i32::from(info.srWindow.Left) + 1;
        let h = i32::from(info.srWindow.Bottom) - i32::from(info.srWindow.Top) + 1;
        (w > 0 && h > 0).then_some((w as usize, h as usize))
    }
}

#[cfg(not(windows))]
fn console_size() -> Option<(usize, usize)> {
    None
}

/// A key press from the console, as a virtual-key code; `None` on a
/// key-up, a non-key event or nothing waiting. Arrow keys, Q and Esc are
/// the ones that matter here.
#[cfg(windows)]
fn key() -> Option<u16> {
    unsafe {
        let input = GetStdHandle(STD_INPUT_HANDLE);
        if input.is_null() || input as isize == -1 {
            return None;
        }
        let mut rec: INPUT_RECORD = std::mem::zeroed();
        let mut got = 0u32;
        if ReadConsoleInputW(input, &mut rec, 1, &mut got) == 0 || got == 0 {
            return None;
        }
        if u32::from(rec.EventType) != KEY_EVENT {
            return None;
        }
        let event = rec.Event.KeyEvent;
        if event.bKeyDown == 0 {
            return None;
        }
        Some(event.wVirtualKeyCode)
    }
}

#[cfg(not(windows))]
fn key() -> Option<u16> {
    None
}

/// `trainer.exe logs`: tails `CptnTrainer.log` live until Q.
pub fn run() -> i32 {
    let path = log_path();
    // ANSI colours, when the console allows them.
    #[cfg(windows)]
    unsafe {
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0u32;
        if GetConsoleMode(out, &mut mode) != 0 {
            SetConsoleMode(out, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
    }
    let size = console_size();
    // The header stays on rows 1-2 and the filter bar on the last row
    // while the log scrolls in the region between them (DECSTBM, rows
    // are 1-based): the footer is pinned for real and the wheel still
    // scrolls the log — and its scrollback — freely. Without a console
    // size — a pipe, an old terminal — the banner just scrolls with the
    // lines.
    let (width, height) = size.unwrap_or((0, 0));
    let pinned = height > HEADER_ROWS + FOOTER_ROWS + 3;
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut filter = 0usize;
    let _ = writeln!(
        out,
        "{BOLD}CptnTrainer logs{RESET} — {}",
        path.display()
    );
    if pinned {
        let _ = writeln!(out, "{DIM}(new lines arrive on their own){RESET}");
        // The scroll region is everything between header and footer.
        let _ = write!(
            out,
            "\x1b[{};{}r\x1b[{};1H",
            HEADER_ROWS + 1,
            height - FOOTER_ROWS,
            HEADER_ROWS + 1
        );
        footer(filter, height, &mut out);
        let _ = out.flush();
    } else {
        let _ = writeln!(out, "{DIM}(new lines arrive on their own){RESET}");
        banner(filter, &mut out);
    }

    let mut file = match std::fs::File::open(&path) {
        Ok(f) => f,
        Err(why) => {
            let _ = writeln!(out, "{ERR}cannot open {}: {why}{RESET}", path.display());
            leave(pinned, height, &mut out);
            return 1;
        }
    };
    // Start near the end: the last lines, not the whole history.
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut pos = len.saturating_sub(256 * 1024);
    if pos > 0 {
        // Do not start mid-line.
        let mut probe = [0u8; 1];
        while pos < len {
            if file.seek(SeekFrom::Start(pos)).is_err() {
                break;
            }
            if file.read(&mut probe).is_err() || probe[0] == b'\n' {
                break;
            }
            pos += 1;
        }
    }
    if file.seek(SeekFrom::Start(pos)).is_err() {
        leave(pinned, height, &mut out);
        return 1;
    }

    let mut pending = String::new();
    let mut history: std::collections::VecDeque<String> =
        std::collections::VecDeque::with_capacity(HISTORY);
    let mut chunk = [0u8; 8192];
    loop {
        // The trainer cuts old sessions from the file at a start: read it
        // over when it shrank under the reader.
        if let Ok(at) = file.stream_position()
            && file.metadata().is_ok_and(|m| m.len() < at)
            && file.seek(SeekFrom::Start(0)).is_ok()
        {
            pending.clear();
            history.clear();
            repaint(filter, pinned, height, width, &path, &history, &mut out);
        }
        // New bytes since the last read.
        match file.read(&mut chunk) {
            Ok(0) => {}
            Ok(n) => {
                let text = String::from_utf8_lossy(&chunk[..n]);
                pending.push_str(&text);
                while let Some(nl) = pending.find('\n') {
                    let line = pending[..nl].trim_end_matches('\r').to_owned();
                    pending.drain(..=nl);
                    if !line.is_empty() {
                        history.push_back(line.clone());
                        while history.len() > HISTORY {
                            history.pop_front();
                        }
                        show(&line, filter, width, &mut out);
                    }
                }
                let _ = out.flush();
            }
            Err(_) => break,
        }
        // Keys: the filter walks on the arrows, Q and Esc leave.
        loop {
            let step = match key() {
                Some(0x26 | 0x25) => FILTERS.len() - 1,
                Some(0x28 | 0x27) => 1,
                Some(0x43) => {
                    // C: the log is emptied and the view starts over —
                    // the writers append, so their next line lands at
                    // the fresh end and the tail reads it from 0.
                    if let Ok(w) =
                        std::fs::OpenOptions::new().write(true).open(&path)
                    {
                        let _ = w.set_len(0);
                    }
                    let _ = file.seek(SeekFrom::Start(0));
                    pending.clear();
                    history.clear();
                    history.push_back("—— CptnTrainer.log cleared ——".into());
                    repaint(filter, pinned, height, width, &path, &history, &mut out);
                    continue;
                }
                Some(0x51 | 0x1B) => {
                    leave(pinned, height, &mut out);
                    return 0;
                }
                Some(_) => continue,
                None => break,
            };
            filter = (filter + step) % FILTERS.len();
            repaint(filter, pinned, height, width, &path, &history, &mut out);
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    leave(pinned, height, &mut out);
    0
}

/// The filter bar on the footer row, then the cursor back inside the
/// scroll region so the next line scrolls it — the footer itself never
/// moves.
fn footer(filter: usize, height: usize, out: &mut impl Write) {
    let _ = write!(
        out,
        "\x1b[{height};1H{}\x1b[{};1H",
        banner_text(filter),
        height - FOOTER_ROWS
    );
    let _ = out.flush();
}

/// Leaving: the scroll region is given back to the whole screen and the
/// footer row erased, so the shell's prompt lands on a clean line.
fn leave(pinned: bool, height: usize, out: &mut impl Write) {
    if pinned {
        let _ = write!(out, "\x1b[r\x1b[{height};1H\x1b[2K");
        let _ = out.flush();
    }
}

/// The whole view again after a filter change: screen cleared, the
/// pinned header rewritten, the scroll region set once more and the
/// kept lines replayed through the new filter, the footer last. Without
/// a pinned layout only the banner line can be redone — printed lines
/// cannot be taken back.
#[allow(clippy::too_many_arguments)]
fn repaint(
    filter: usize,
    pinned: bool,
    height: usize,
    width: usize,
    path: &std::path::Path,
    history: &std::collections::VecDeque<String>,
    out: &mut impl Write,
) {
    if !pinned {
        redraw_banner(filter, pinned, height, out);
        return;
    }
    // `\x1b[3J` empties the scrollback too: without it every repaint
    // would leave another copy of the history above, and scrolling up
    // would show the same lines under older footers and titles.
    let _ = write!(
        out,
        "\x1b[3J\x1b[2J\x1b[H{BOLD}CptnTrainer logs{RESET} — {}\n{DIM}(new lines arrive on their own){RESET}\n\x1b[{};{}r\x1b[{};1H",
        path.display(),
        HEADER_ROWS + 1,
        height - FOOTER_ROWS,
        HEADER_ROWS + 1
    );
    for line in history {
        show(line, filter, width, out);
    }
    footer(filter, height, out);
}

/// The filter line again after a change: on the footer row when pinned,
/// rewritten in place otherwise.
fn redraw_banner(filter: usize, pinned: bool, height: usize, out: &mut impl Write) {
    if pinned {
        footer(filter, height, out);
    } else {
        banner(filter, out);
    }
}
