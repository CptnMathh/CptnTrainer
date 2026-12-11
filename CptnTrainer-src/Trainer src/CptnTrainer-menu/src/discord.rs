// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Discord Rich Presence over the client application's local IPC pipe —
//! the protocol the games themselves use. No SDK, no network of ours:
//! the Discord desktop client owns the pipe `\\?\pipe\discord-ipc-N`,
//! the frames are a little-endian opcode/length pair and a JSON body.
//!
//! The presence thread is dormant while the toggle is off or Discord is
//! not running — one cheap pipe-open attempt every few seconds at most,
//! and nothing at all when the feature was never switched on. All the
//! game-side data is collected on the title's thread and published here
//! as plain values; this module never touches the game's memory.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// The Discord developer application's id the presence registers under.
/// Its name is what the status shows after "Playing" — the release uses
/// one named for the game itself. The id lives in `discord-app.id` next
/// to this crate's manifest, a file the gitignore keeps local: it is
/// not a secret — the shipped binary carries it either way, as every
/// game's does — but forks should register their own application rather
/// than ride on this one's name. Building without the file? Create it,
/// nineteen or so digits of your own application's id, nothing else.
const CLIENT_ID: &str = include_str!("../discord-app.id");
/// The art asset keys the developer application carries (Rich Presence
/// -> Art Assets). Missing assets are simply not drawn — the presence
/// works without them.
const LARGE_IMAGE: &str = "cover";
const SMALL_IMAGE: &str = "trainer";
/// The one button under the presence (only others see buttons, never
/// the owner — Discord's own rule).
const BUTTON_LABEL: &str = "Download CptnTrainer";
const BUTTON_URL: &str = "https://github.com/CptnMathh/CptnTrainer";

/// Whether the player wants the presence on.
static ON: AtomicBool = AtomicBool::new(false);
/// Whether the presence thread runs (spawned once, first enable).
static THREAD_UP: AtomicBool = AtomicBool::new(false);
/// A handshake Discord answered but refused: the application id is
/// wrong for this build — retrying changes nothing. Cleared when the
/// toggle cycles, so a fixed id gets a fresh try.
static REFUSED: AtomicBool = AtomicBool::new(false);

/// What the game thread last saw, for the presence lines. Written on
/// the title's thread (cheap reads, once a second at most), read by the
/// presence thread — never the other way round.
#[derive(Clone, Default)]
pub struct Snapshot {
    /// A player ped exists in the world.
    pub in_game: bool,
    /// The played body's display name ("Lucia", an NPC's proper name),
    /// when known.
    pub who: Option<String>,
    /// In-game clock (hour, minute), when the clock reads sane.
    pub clock: Option<(i32, i32)>,
    /// The vehicle the player is using, its catalog name when known —
    /// empty string when the model is outside the roster.
    pub vehicle: Option<String>,
    /// The vehicle's speed in m/s, while driving.
    pub speed_mps: Option<f32>,
    /// The weather's menu label ("Sunny"), when the table reads.
    pub weather: Option<String>,
    /// The wanted level, 0 clean.
    pub wanted: i32,
    /// A cutscene is playing.
    pub cutscene: bool,
    /// Fly or noclip is engaged.
    pub flying: bool,
    /// The free camera is out.
    pub freecam: bool,
}
static SNAPSHOT: Mutex<Snapshot> = Mutex::new(Snapshot {
    in_game: false,
    who: None,
    clock: None,
    vehicle: None,
    speed_mps: None,
    weather: None,
    wanted: 0,
    cutscene: false,
    flying: false,
    freecam: false,
});

/// The unix time the session started — the presence's elapsed counter.
/// First init, which is the trainer's boot: the injection rides the
/// game's own start, so this is the play time within seconds.
fn session_start() -> u64 {
    static START: AtomicU64 = AtomicU64::new(0);
    let mut at = START.load(Ordering::Relaxed);
    if at == 0 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        // A lost race writes the same now within a second — harmless.
        START.store(now, Ordering::Relaxed);
        at = now;
    }
    at
}

/// The toggle's state.
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// The toggle, flipped by the menu. On the first enable the presence
/// thread spawns; disabling clears the status at once (the pipe's close
/// is Discord's signal to drop it).
pub fn set_on(on: bool) {
    // The session clock starts here: the boot's settings load calls
    // this either way, and the trainer rides the game's own start —
    // the elapsed line is the play time, not the first enable's.
    let _ = session_start();
    let was = ON.swap(on, Ordering::Relaxed);
    if on && !THREAD_UP.swap(true, Ordering::Relaxed) {
        let spawned = std::thread::Builder::new()
            .name("discord-presence".into())
            .spawn(presence_thread);
        if spawned.is_err() {
            THREAD_UP.store(false, Ordering::Relaxed);
            crate::game::log("discord: the presence thread did not spawn");
        }
    }
    if on {
        REFUSED.store(false, Ordering::Relaxed);
    }
    if was != on {
        crate::game::log(&format!("discord: presence {}", if on { "on" } else { "off" }));
    }
}

/// The game thread's publish: what the presence should say. Cheap — a
/// lock and a few small strings, once a second while enabled.
pub fn publish(snapshot: Snapshot) {
    *SNAPSHOT.lock().unwrap_or_else(|e| e.into_inner()) = snapshot;
}

/// The presence thread's read.
fn snapshot() -> Snapshot {
    SNAPSHOT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// JSON string escaping — quotes, backslashes and the control range.
fn json_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// The speed the speedometer would show, in the player's own units —
/// the same m/s to km/h (or mph) the dial does.
fn speed_text(mps: f32) -> String {
    let kmh = mps * 3.6;
    if crate::game::speedo_units() == 1 {
        format!("{:.0} mph", kmh / 1.609_344)
    } else {
        format!("{kmh:.0} km/h")
    }
}

/// The activity JSON for the current snapshot. `details` is the first
/// line under the application's name, `state` the second.
fn activity_json(snap: &Snapshot) -> String {
    let details = match &snap.who {
        Some(who) => format!("Playing as {who}"),
        None if snap.in_game => "Exploring Leonida".to_string(),
        None => "Loading\u{2026}".to_string(),
    };
    // The state line: what the player is doing first, then the world
    // around them — wanted level, weather, clock — everything already
    // read for the menu's own rows, reassembled, nothing collected
    // twice. Discord wraps at 128 chars; the full set stays under.
    let mut state: Vec<String> = Vec::new();
    if snap.in_game {
        if snap.cutscene {
            state.push("In a cutscene".to_string());
        } else if snap.freecam {
            state.push("In freecam".to_string());
        } else {
            match &snap.vehicle {
                Some(_) => {
                    let mut line = match &snap.vehicle {
                        Some(name) if !name.is_empty() => format!("Driving a {name}"),
                        _ => "Driving".to_string(),
                    };
                    if let Some(mps) = snap.speed_mps {
                        if mps > 1.0 {
                            line.push_str(&format!(" at {}", speed_text(mps)));
                        }
                    }
                    state.push(line);
                }
                None if snap.flying => state.push("Flying".to_string()),
                None => state.push("On foot".to_string()),
            }
        }
        if snap.wanted > 0 {
            state.push(format!("Wanted \u{d7}{}", snap.wanted));
        }
        if let Some(weather) = &snap.weather {
            state.push(weather.clone());
        }
        if let Some((h, m)) = snap.clock {
            state.push(format!("{h:02}:{m:02} in-game"));
        }
    }
    let assets = format!(
        "{{\"large_image\":\"{LARGE_IMAGE}\",\"large_text\":\"GTA VI\",\
         \"small_image\":\"{SMALL_IMAGE}\",\"small_text\":\"CptnTrainer v{}\"}}",
        env!("CARGO_PKG_VERSION")
    );
    format!(
        "{{\"details\":\"{}\",\"state\":\"{}\",\
         \"timestamps\":{{\"start\":{}}},\"assets\":{assets},\
         \"buttons\":[{{\"label\":\"{BUTTON_LABEL}\",\"url\":\"{BUTTON_URL}\"}}]}}",
        json_escape(&details),
        json_escape(&state.join(" — ")),
        session_start(),
    )
}

/// One frame on the pipe: opcode, then the length-prefixed JSON.
fn frame(opcode: u32, payload: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + payload.len());
    out.extend_from_slice(&opcode.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload.as_bytes());
    out
}

/// The pipe's raw IO — a blocking write and a blocking read of one
/// message each, the pipe being message-mode. Returns None when the
/// pipe breaks: the caller drops the connection and retries later.
#[cfg(windows)]
mod pipe {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, ReadFile, WriteFile, OPEN_EXISTING};

    pub struct Pipe(HANDLE);

    impl Pipe {
        /// The first Discord IPC pipe that opens, scanning the ten the
        /// client application listens on.
        pub fn connect() -> Option<Pipe> {
            for n in 0..10u32 {
                let name: Vec<u16> = format!("\\\\?\\pipe\\discord-ipc-{n}\0")
                    .encode_utf16()
                    .collect();
                // SAFETY: the name is a valid wide string, the pipe is
                // opened read-write for frames both ways.
                let handle = unsafe {
                    CreateFileW(
                        name.as_ptr(),
                        0xC000_0000, // GENERIC_READ | GENERIC_WRITE
                        0,
                        std::ptr::null(),
                        OPEN_EXISTING,
                        0,
                        std::ptr::null_mut(),
                    )
                };
                if handle != INVALID_HANDLE_VALUE && !handle.is_null() {
                    return Some(Pipe(handle));
                }
            }
            None
        }

        /// One frame written whole — the pipe is message-mode, one
        /// write is one message.
        pub fn write(&self, bytes: &[u8]) -> Option<()> {
            let mut wrote = 0u32;
            // SAFETY: the handle is live, the buffer outlives the call.
            let ok = unsafe {
                WriteFile(
                    self.0,
                    bytes.as_ptr(),
                    bytes.len() as u32,
                    &mut wrote,
                    std::ptr::null_mut(),
                )
            };
            (ok != 0 && wrote as usize == bytes.len()).then_some(())
        }

        /// One message read, up to the buffer's size. Discord's frames
        /// are a few hundred bytes; 64 KiB is generous headroom.
        pub fn read(&self) -> Option<(u32, Vec<u8>)> {
            let mut buf = vec![0u8; 64 * 1024];
            let mut got = 0u32;
            // SAFETY: as above.
            let ok = unsafe {
                ReadFile(self.0, buf.as_mut_ptr(), buf.len() as u32, &mut got, std::ptr::null_mut())
            };
            if ok == 0 || got < 8 {
                return None;
            }
            let opcode = u32::from_le_bytes(buf[0..4].try_into().ok()?);
            let len = u32::from_le_bytes(buf[4..8].try_into().ok()?) as usize;
            let end = 8 + len.min(got as usize - 8);
            Some((opcode, buf[8..end].to_vec()))
        }
    }

    impl Drop for Pipe {
        fn drop(&mut self) {
            // SAFETY: the handle is ours, closed once.
            unsafe { CloseHandle(self.0) };
        }
    }

}

/// The non-Windows build's stub: no pipe ever opens, the thread stays
/// dormant — the protocol is the Windows client application's.
#[cfg(not(windows))]
mod pipe {
    pub struct Pipe;
    impl Pipe {
        pub fn connect() -> Option<Pipe> {
            None
        }
        pub fn write(&self, _bytes: &[u8]) -> Option<()> {
            None
        }
        pub fn read(&self) -> Option<(u32, Vec<u8>)> {
            None
        }
    }
}

/// The presence thread: dormant while off, a slow reconnect while
/// Discord is away, and one activity refresh every twenty seconds while
/// live (Discord rate-limits at fifteen). A broken pipe or a toggle-off
/// ends the connection — closing it is what clears the status.
fn presence_thread() {
    use std::time::Duration;
    const REFRESH: Duration = Duration::from_secs(20);
    // The reconnect's patience: quick for the first minute — Discord
    // launched just after the game is the common case — then five
    // minutes between tries. A player who never runs Discord pays a
    // handful of failed file opens a few times an hour: nothing.
    const RETRY_FIRST: Duration = Duration::from_secs(10);
    const RETRY_SLOW: Duration = Duration::from_secs(300);
    const RETRY_FAST_TRIES: u32 = 6;
    let mut pipe: Option<pipe::Pipe> = None;
    let mut next_update = std::time::Instant::now();
    let mut failures = 0u32;
    loop {
        if !on() {
            if pipe.take().is_some() {
                crate::game::log("discord: presence cleared");
            }
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        if pipe.is_none() && REFUSED.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }
        if pipe.is_none() {
            pipe = pipe::Pipe::connect().and_then(|p| {
                // The handshake: version 1, the application's id. The
                // client answers one frame — READY or an error.
                let hello = frame(0, &format!("{{\"v\":1,\"client_id\":\"{CLIENT_ID}\"}}"));
                if p.write(&hello).is_none() {
                    return None;
                }
                match p.read() {
                    Some((1, body)) if body.windows(5).any(|w| w == b"READY") => {
                        crate::game::log("discord: presence connected");
                        next_update = std::time::Instant::now();
                        Some(p)
                    }
                    other => {
                        crate::game::log(&format!(
                            "discord: handshake refused{} — the application id is not Discord's, presence sleeps until the toggle cycles",
                            other
                                .map(|(_, b)| format!(": {}", String::from_utf8_lossy(&b)))
                                .unwrap_or_default()
                        ));
                        REFUSED.store(true, Ordering::Relaxed);
                        None
                    }
                }
            });
            if pipe.is_none() {
                failures += 1;
                let wait = if failures <= RETRY_FAST_TRIES {
                    RETRY_FIRST
                } else {
                    RETRY_SLOW
                };
                std::thread::sleep(wait);
                continue;
            }
            failures = 0;
        }
        // Live: refresh the activity, read the answer (it carries any
        // error, and eating it keeps the pipe drained), sleep it off.
        if next_update <= std::time::Instant::now() {
            let snap = snapshot();
            let pid = std::process::id();
            let cmd = format!(
                "{{\"cmd\":\"SET_ACTIVITY\",\"args\":{{\"pid\":{pid},\"activity\":{}}},\"nonce\":\"{pid}\"}}",
                activity_json(&snap)
            );
            let Some(p) = pipe.as_ref() else { continue };
            if p.write(&frame(1, &cmd)).is_none() {
                pipe = None;
                continue;
            }
            // The response and anything riding with it; a ping is
            // answered, a broken read drops the connection.
            for _ in 0..4 {
                match p.read() {
                    Some((3, body)) => {
                        // PING -> PONG, the payload echoed.
                        let mut pong = Vec::with_capacity(8 + body.len());
                        pong.extend_from_slice(&4u32.to_le_bytes());
                        pong.extend_from_slice(&(body.len() as u32).to_le_bytes());
                        pong.extend_from_slice(&body);
                        if p.write(&pong).is_none() {
                            break;
                        }
                    }
                    Some((1, body)) if body.windows(7).any(|w| w == b"\"nonce\"") => break,
                    Some(_) => break,
                    None => {
                        pipe = None;
                        break;
                    }
                }
            }
            next_update = std::time::Instant::now() + REFRESH;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn json_escapes_quotes_and_controls() {
        assert_eq!(super::json_escape("a\"b\\c"), "a\\\"b\\\\c");
        assert_eq!(super::json_escape("plain"), "plain");
    }

    #[test]
    fn activity_lines_follow_the_snapshot() {
        let snap = super::Snapshot {
            in_game: true,
            who: Some("Lucia".into()),
            clock: Some((23, 41)),
            vehicle: None,
            wanted: 3,
            weather: Some("Sunny".into()),
            ..Default::default()
        };
        let json = super::activity_json(&snap);
        assert!(json.contains("Playing as Lucia"), "{json}");
        assert!(json.contains("On foot"), "{json}");
        assert!(json.contains("Wanted \u{d7}3"), "{json}");
        assert!(json.contains("Sunny"), "{json}");
        assert!(json.contains("23:41 in-game"), "{json}");
        assert!(json.contains("\"start\":"), "{json}");

        // Driving: the catalog name and the speed in the player's units.
        let riding = super::Snapshot {
            vehicle: Some("Vapid".into()),
            speed_mps: Some(36.7),
            wanted: 0,
            ..snap.clone()
        };
        let json = super::activity_json(&riding);
        assert!(json.contains("Driving a Vapid at 132 km/h"), "{json}");
        assert!(!json.contains("Wanted"), "{json}");

        // Parked: no speed noise under a walking pace.
        let parked = super::Snapshot {
            speed_mps: Some(0.4),
            ..riding.clone()
        };
        let json = super::activity_json(&parked);
        assert!(json.contains("Driving a Vapid"), "{json}");
        assert!(!json.contains(" km/h"), "{json}");
        assert!(!json.contains(" mph"), "{json}");

        // The states that replace the movement: cutscene first, then
        // freecam, then flying.
        let cut = super::Snapshot {
            cutscene: true,
            ..snap.clone()
        };
        assert!(super::activity_json(&cut).contains("In a cutscene"));
        let cam = super::Snapshot {
            freecam: true,
            ..snap.clone()
        };
        assert!(super::activity_json(&cam).contains("In freecam"));
        let fly = super::Snapshot {
            flying: true,
            ..snap.clone()
        };
        let json = super::activity_json(&fly);
        assert!(json.contains("Flying"), "{json}");
        assert!(!json.contains("On foot"), "{json}");

        // No ped: the loading line, and nothing of the world.
        let loading = super::Snapshot::default();
        let json = super::activity_json(&loading);
        assert!(json.contains("Loading"), "{json}");
        assert!(!json.contains("On foot"), "{json}");
    }

    #[test]
    fn frames_are_opcode_length_payload() {
        let f = super::frame(1, "{}");
        assert_eq!(&f[0..4], &1u32.to_le_bytes());
        assert_eq!(&f[4..8], &2u32.to_le_bytes());
        assert_eq!(&f[8..], b"{}");
    }
}
