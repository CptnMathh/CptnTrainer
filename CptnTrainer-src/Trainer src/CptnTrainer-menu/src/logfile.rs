// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! `CptnTrainer.log`: the one place the trainer writes it from. The file
//! keeps the last four sessions (one per start of the trainer in the game),
//! each with a ceiling on its size, and a line said again and again is
//! written once, then counted.

use std::io::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The line a session starts with.
pub const SESSION_MARK: &str = "===== CptnTrainer session";
/// The line the injector writes before it injects: what follows belongs to
/// the session about to start.
pub const INJECTION_MARK: &str = "===== CptnTrainer injection";

/// Sessions the file holds, the running one included.
const SESSIONS_KEPT: usize = 4;
/// Of a session grown too long: how much of its start (the boot) and of its
/// end (what led up to now) are kept.
const HEAD: usize = 96 * 1024;
const TAIL: usize = 900 * 1024;
/// The file is cut down again once it passes this.
const FILE_MAX: u64 = 6 * 1024 * 1024;
/// How often, in bytes written, the file's size is looked at.
const LOOK_EVERY: u64 = 256 * 1024;
/// A line longer than this is cut.
const LINE_MAX: usize = 4096;
/// An injection mark this old no longer announces the session starting.
const INJECTION_FRESH: u64 = 180;

struct State {
    /// The last line written, without its stamp and frame number.
    last: String,
    /// How many times it was said again since.
    repeats: u32,
    /// Bytes written since the file's size was looked at.
    grown: u64,
}

static STATE: Mutex<State> = Mutex::new(State {
    last: String::new(),
    repeats: 0,
    grown: 0,
});

/// The state, without ever waiting for good: the panic hook logs too, and it
/// may run on a thread that holds the lock.
fn state() -> Option<MutexGuard<'static, State>> {
    for _ in 0..50 {
        match STATE.try_lock() {
            Ok(held) => return Some(held),
            Err(TryLockError::Poisoned(held)) => return Some(held.into_inner()),
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(1)),
        }
    }
    None
}

/// Whether the log is silenced for good by `CPTNTRAINER_LOG=off`.
pub fn silenced() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("CPTNTRAINER_LOG").is_ok_and(|v| v.eq_ignore_ascii_case("off")))
}

fn now() -> (u64, u32) {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    (t.as_secs(), t.subsec_millis())
}

/// `HH:MM:SS.mmm` of the wall clock (UTC).
fn stamp() -> String {
    let (s, ms) = now();
    format!("{:02}:{:02}:{:02}.{ms:03}", s / 3600 % 24, s / 60 % 60, s % 60)
}

/// `YYYY-MM-DD` of a Unix time (the days counted from 1970 turned into a
/// calendar date, by Hinnant's method).
fn date(secs: u64) -> String {
    let z = secs / 86_400 + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// A line without what changes on every frame, to tell repeats apart.
fn key(text: &str) -> &str {
    let Some(rest) = text.strip_prefix("update ") else { return text };
    rest.trim_start_matches(|c: char| c.is_ascii_digit())
}

/// `text` cut to what a line may hold, on a character's edge.
fn clipped(text: &str) -> &str {
    let mut end = text.len().min(LINE_MAX);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// [`line`] while the Logs toggle is on.
pub fn note(tag: &str, text: &str) {
    if crate::settings::logs_on() {
        line(tag, text);
    }
}

/// Appends one stamped line, `tag` saying who speaks (`"menu: "`, `""`…).
/// The caller has already checked the Logs toggle.
pub fn line(tag: &str, text: &str) {
    if silenced() {
        return;
    }
    // Logs switched on after the start: the session opens with its first line.
    if WANTED.load(Ordering::Relaxed) && !OPENED.load(Ordering::Relaxed) {
        open_session();
    }
    let text = clipped(text);
    // One line per line, whatever the text holds.
    let text = text.replace(['\r', '\n'], " ");
    let mine = format!("{tag}{}", key(&text));
    let mut held = state();
    let mut out = String::new();
    if let Some(state) = held.as_mut() {
        if state.last == mine {
            state.repeats += 1;
            // Said now and then all the same: a loop must stay visible.
            if !state.repeats.is_power_of_two() || state.repeats < 1024 {
                return;
            }
            out = format!("{} {tag}(the line above, {} times so far)\n", stamp(), state.repeats);
        } else {
            if state.repeats > 0 {
                out = format!("{} (the line above, {} more times)\n", stamp(), state.repeats);
            }
            state.repeats = 0;
            state.last = mine;
        }
    }
    if out.is_empty() || !out.ends_with("so far)\n") {
        out.push_str(&format!("{} {tag}{text}\n", stamp()));
    }
    let path = crate::settings::log_file();
    append(&path, &out);
    if let Some(state) = held.as_mut() {
        state.grown += out.len() as u64;
        if state.grown >= LOOK_EVERY {
            state.grown = 0;
            if std::fs::metadata(&path).is_ok_and(|m| m.len() > FILE_MAX) {
                // Megabytes read and written: not on the caller's thread.
                crate::later::run(move || cut_down(&path));
            }
        }
    }
}

/// The file as last opened, kept for the lines that follow: opening it for
/// each one was most of a line's cost, on the game's own thread. Every line
/// is still written before `append` returns, so a crash loses none.
struct Open {
    path: std::path::PathBuf,
    file: std::fs::File,
    at: Instant,
}

static FILE: Mutex<Option<Open>> = Mutex::new(None);
/// Opened again this often, should the file have been deleted or replaced.
const REOPEN: Duration = Duration::from_secs(2);

fn append(path: &std::path::Path, text: &str) {
    // Never waited for: the panic hook may log over a line being written.
    let Ok(mut kept) = FILE.try_lock() else {
        if let Some(mut f) = open_file(path) {
            let _ = f.write_all(text.as_bytes());
        }
        return;
    };
    if !kept.as_ref().is_some_and(|o| o.path == path && o.at.elapsed() < REOPEN) {
        *kept = open_file(path).map(|file| Open { path: path.to_owned(), file, at: Instant::now() });
    }
    if let Some(open) = kept.as_mut()
        // One write: pieces from two threads would interleave.
        && open.file.write_all(text.as_bytes()).is_err()
    {
        *kept = None;
    }
}

fn open_file(path: &std::path::Path) -> Option<std::fs::File> {
    let open = || std::fs::OpenOptions::new().create(true).append(true).open(path);
    // The folder is only made when it is missing: a line may come from the
    // game's own thread, and it is there on all but the first one.
    open()
        .or_else(|_| {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            open()
        })
        .ok()
}

/// Rewrites the file with its last sessions only, each within its ceiling.
fn cut_down(path: &std::path::Path) {
    let Ok(bytes) = std::fs::read(path) else { return };
    let text = String::from_utf8_lossy(&bytes);
    let kept = trimmed(&text, SESSIONS_KEPT);
    if kept.len() < text.len() {
        // Lines go on being written meanwhile: those come along.
        let _held = state();
        let Ok(now) = std::fs::read(path) else { return };
        let mut out = kept.into_bytes();
        out.extend_from_slice(now.get(bytes.len()..).unwrap_or_default());
        let _ = std::fs::write(path, out);
    }
}

/// Where each session starts; what comes before the first mark counts as one.
fn sessions(text: &str) -> Vec<&str> {
    let mut starts = vec![0];
    let mut at = 0;
    for piece in text.split_inclusive('\n') {
        if at > 0 && piece.starts_with(SESSION_MARK) {
            starts.push(at);
        }
        at += piece.len();
    }
    starts
        .iter()
        .enumerate()
        .map(|(i, &from)| &text[from..starts.get(i + 1).copied().unwrap_or(text.len())])
        .filter(|s| !s.is_empty())
        .collect()
}

/// One session within its ceiling: its start and its end, the middle left out.
fn capped(session: &str) -> String {
    if session.len() <= HEAD + TAIL {
        return session.to_owned();
    }
    let bytes = session.as_bytes();
    let head = bytes[..HEAD].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
    let from = session.len() - TAIL;
    let tail = bytes[from..].iter().position(|&b| b == b'\n').map_or(session.len(), |i| from + i + 1);
    format!(
        "{}----- {} KB of this session left out -----\n{}",
        &session[..head],
        (tail - head) / 1024,
        &session[tail..]
    )
}

/// The last `keep` sessions of `text`, each capped.
fn trimmed(text: &str, keep: usize) -> String {
    let all = sessions(text);
    all[all.len().saturating_sub(keep)..].iter().map(|s| capped(s)).collect()
}

/// The file's text at the start of a session: the earlier sessions that stay,
/// then this one's mark, ahead of the injector's lines that announced it.
fn opened(old: &str, mark: &str, secs: u64) -> String {
    let last = old
        .rfind(&format!("\n{SESSION_MARK}"))
        .map_or(0, |i| i + 1);
    let announced = old[last..]
        .match_indices(INJECTION_MARK)
        .find(|&(i, _)| {
            old[last + i + INJECTION_MARK.len()..]
                .trim_start()
                .strip_prefix("t=")
                .and_then(|t| t.split_whitespace().next())
                .and_then(|t| t.parse::<u64>().ok())
                .is_some_and(|t| secs.saturating_sub(t) <= INJECTION_FRESH)
        })
        .map(|(i, _)| last + i);
    let (earlier, injection) = old.split_at(announced.unwrap_or(old.len()));
    let mut out = trimmed(earlier, SESSIONS_KEPT - 1);
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(mark);
    // The mark taken in: it must not announce a second session.
    out.push_str(&injection.replace(INJECTION_MARK, "----- injection"));
    out
}

/// The trainer runs in the game: its log gets a session.
static WANTED: AtomicBool = AtomicBool::new(false);
static OPENED: AtomicBool = AtomicBool::new(false);

/// Starts a session: the file keeps the three before it. Once per run of
/// the trainer in the game, before its first line.
pub fn begin_session() {
    // The saved switch first: nothing is written with the logs off.
    let saved = crate::settings::Settings::load();
    if saved.get("input.logs").is_some() {
        crate::settings::set_logs(saved.boolean("input.logs"));
    }
    WANTED.store(true, Ordering::Relaxed);
    if crate::settings::logs_on() && !silenced() {
        open_session();
    }
}

fn open_session() {
    if OPENED.swap(true, Ordering::Relaxed) {
        return;
    }
    let _held = state();
    let path = crate::settings::log_file();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let old = std::fs::read(&path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let (secs, _) = now();
    let mark = format!(
        "{SESSION_MARK} {} {} UTC, v{} =====\n",
        date(secs),
        stamp(),
        env!("CARGO_PKG_VERSION")
    );
    // The crash reports are a file of their own: its recent end is enough.
    let crash = std::env::temp_dir().join("CptnTrainer-actions").join("crash.txt");
    if std::fs::metadata(&crash).is_ok_and(|m| m.len() > 512 * 1024)
        && let Ok(bytes) = std::fs::read(&crash)
    {
        let _ = std::fs::write(&crash, &bytes[bytes.len().saturating_sub(256 * 1024)..]);
    }
    let new = opened(&old, &mark, secs);
    if new.starts_with(&old) {
        append(&path, &new[old.len()..]);
    } else {
        let _ = std::fs::write(&path, new.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(n: u32) -> String {
        format!("{SESSION_MARK} {n} =====\n00:00:00.000 menu: line of session {n}\n")
    }

    #[test]
    fn a_new_session_keeps_the_three_before_it() {
        let old: String = (1..=6).map(session).collect();
        let new = opened(&old, &session(7), 1000);
        assert_eq!(new, (4..=7).map(session).collect::<String>());
        // A file from before the marks counts as one session.
        let new = opened("old line\n", &session(2), 1000);
        assert_eq!(new, format!("old line\n{}", session(2)));
    }

    #[test]
    fn the_injectors_lines_go_with_the_session_they_announce() {
        let injection = format!("{INJECTION_MARK} t=900 =====\n00:00:01.000 injector: ok\n");
        let old = format!("{}{injection}", session(1));
        let new = opened(&old, &session(2), 1000);
        assert_eq!(new, format!("{}{}----- injection t=900 =====\n00:00:01.000 injector: ok\n", session(1), session(2)));
        // An old announcement stays where it was.
        let new = opened(&old, &session(2), 9000);
        assert_eq!(new, format!("{old}{}", session(2)));
    }

    #[test]
    fn a_long_session_keeps_its_start_and_its_end() {
        let mut long = format!("{SESSION_MARK} 1 =====\n");
        for i in 0..60_000 {
            long.push_str(&format!("line {i} é汉 padding padding padding\n"));
        }
        let cut = capped(&long);
        assert!(cut.len() <= HEAD + TAIL + 100);
        assert!(cut.starts_with(SESSION_MARK) && cut.contains("line 0 ") && cut.contains("line 59999 "));
        assert!(cut.contains("left out"));
    }

    #[test]
    fn lines_share_the_open_file_and_a_shortened_one_goes_on() {
        let path = std::env::temp_dir().join(format!("CptnTrainer-append-{}.log", std::process::id()));
        let _ = std::fs::remove_file(&path);
        append(&path, "one\n");
        append(&path, "two\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "one\ntwo\n");
        // Cut down by another hand while it is open: the next line follows on.
        std::fs::write(&path, "two\n").unwrap();
        append(&path, "three\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "two\nthree\n");
        *FILE.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn dates_and_repeat_keys() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(1_798_437_600), "2026-12-28");
        assert_eq!(date(1_709_164_800), "2024-02-29");
        assert_eq!(key("update 1234: nope"), ": nope");
        assert_eq!(key("spawn 12"), "spawn 12");
        assert_eq!(clipped(&"é".repeat(5000)).len(), 4096);
    }
}
