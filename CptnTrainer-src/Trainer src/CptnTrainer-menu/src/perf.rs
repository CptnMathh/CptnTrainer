// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The Trainer Perf panel: what the trainer costs, on the right of the
//! picture. The work done inside the title's frame comes from the game side;
//! the drawing done on the trainer's own threads is timed here.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::lang::tr;
use crate::overlay::Cmd;
use crate::paint::Colour;

/// The parts of the work inside the frame, in the order the game side
/// times them.
pub const REGIONS: [&str; 11] = [
    "Your requests",
    "Active features",
    "Kept cheats",
    "Pinned options",
    "Noclip and movement",
    "Speedometer",
    "ESP",
    "World and traffic",
    "Script jobs",
    "Menu readouts",
    "Discord presence",
];

/// The work outside the frame, on threads of the trainer's own.
#[derive(Clone, Copy)]
pub enum Lane {
    /// Painting the menu.
    Menu,
    /// Building and painting what the HUD shows.
    Hud,
    /// Putting the pictures on the screen.
    Screen,
}

const LANES: [&str; 3] = ["Menu drawing", "On-screen info", "Screen compositing"];

static SUM: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
static COUNT: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
static PEAK: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// Panics of the trainer caught since it started.
pub static ERRORS: AtomicU32 = AtomicU32::new(0);

/// One pass of a lane's work and how long it took.
pub fn sample(lane: Lane, took: Duration) {
    let (i, ns) = (lane as usize, took.as_nanos().min(u128::from(u64::MAX)) as u64);
    SUM[i].fetch_add(ns, Ordering::Relaxed);
    COUNT[i].fetch_add(1, Ordering::Relaxed);
    PEAK[i].fetch_max(ns, Ordering::Relaxed);
}

/// Times a lane's pass from here to the end of the scope.
pub struct Clock(Lane, Instant);

pub fn clock(lane: Lane) -> Clock {
    Clock(lane, Instant::now())
}

impl Drop for Clock {
    fn drop(&mut self) {
        sample(self.0, self.1.elapsed());
    }
}

/// Each lane's (average, peak) in nanoseconds since the last call.
pub fn drain_lanes() -> [(u64, u64); 3] {
    std::array::from_fn(|i| {
        let sum = SUM[i].swap(0, Ordering::Relaxed);
        let count = COUNT[i].swap(0, Ordering::Relaxed);
        (sum.checked_div(count).unwrap_or(0), PEAK[i].swap(0, Ordering::Relaxed))
    })
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Active,
    Waiting,
    Stopped,
}

/// What the panel shows.
#[derive(Default)]
pub struct Reading {
    pub status: Status,
    /// Inside the frame: the average a frame pays and the largest sample, ns.
    pub frame: (u64, u64),
    pub regions: [(u64, u64); REGIONS.len()],
    pub lanes: [(u64, u64); 3],
    /// The game's frames a second, once two readings tell it.
    pub fps: Option<f32>,
    /// The last averages per frame, oldest first, ns.
    pub history: Vec<u64>,
    pub logs: bool,
    pub errors: u32,
}

/// Averages kept for the graph: half a minute at two readings a second.
pub const HISTORY: usize = 60;

const WIDTH: f32 = 440.0;
const PAD: f32 = 16.0;
const TOP: f32 = 150.0;
const ROW: f32 = 20.0;

const CARD: Colour = [13, 11, 22, 225];
const ACCENT: Colour = [168, 108, 255, 255];
const WHITE: Colour = [242, 238, 250, 255];
const DIM: Colour = [152, 146, 170, 255];
const FAINT: Colour = [104, 100, 122, 255];
const TRACK: Colour = [255, 255, 255, 26];
const GOOD: Colour = [78, 214, 142, 255];
const FAIR: Colour = [255, 176, 66, 255];
const BAD: Colour = [255, 92, 92, 255];

fn ms(ns: u64) -> f64 {
    ns as f64 / 1e6
}

/// A cost's colour: under half a millisecond is nothing, over two is felt.
fn shade(ns: u64) -> Colour {
    match ns {
        0..500_000 => GOOD,
        500_000..2_000_000 => FAIR,
        _ => BAD,
    }
}

struct Sheet<'a>(&'a mut Vec<Cmd>);

impl Sheet<'_> {
    fn label(&mut self, x: f32, y: f32, w: f32, size: f32, colour: Colour, align: u8, text: impl Into<String>) {
        self.0.push(Cmd::Label { x, y, w, text: text.into(), size, colour, align });
    }

    fn pill(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, colour: Colour) {
        self.0.push(Cmd::RoundRect { x, y, w, h, radius, colour });
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Colour) {
        self.0.push(Cmd::Rect { x, y, w, h, colour });
    }
}

/// The panel's height in 1080-line units.
pub fn height() -> f32 {
    210.0 + ROW * (REGIONS.len() + 1) as f32 + 36.0 + ROW * LANES.len() as f32 + 36.0
}

/// Draws the panel against the right edge of a picture `wide` units across.
pub fn draw(cmds: &mut Vec<Cmd>, r: &Reading, wide: f32) {
    let x = (wide - WIDTH - 24.0).max(8.0);
    let y = TOP;
    let inner = WIDTH - 2.0 * PAD;
    let left = x + PAD;
    let mut s = Sheet(cmds);
    s.pill(x, y, WIDTH, height(), 14.0, CARD);
    s.pill(left, y, inner, 3.0, 1.5, ACCENT);

    // The title and the trainer's state.
    s.label(left, y + 15.0, inner - 190.0, 18.0, WHITE, 0, tr("Trainer Perf"));
    let (state, colour) = match r.status {
        Status::Active => (tr("Active"), GOOD),
        Status::Waiting => (tr("Waiting for the game"), FAIR),
        Status::Stopped => (tr("Stopped after errors"), BAD),
    };
    let pill_x = x + WIDTH - PAD - 186.0;
    s.pill(pill_x, y + 13.0, 186.0, 24.0, 12.0, [colour[0], colour[1], colour[2], 46]);
    s.label(pill_x + 4.0, y + 18.0, 178.0, 12.5, colour, 1, state);

    // The figure that matters: the time taken from each frame.
    let (avg, peak) = r.frame;
    s.label(left, y + 46.0, 200.0, 32.0, shade(avg), 0, format!("{:.3} ms", ms(avg)));
    let half = inner / 2.0;
    let right = x + WIDTH - PAD - half;
    let (share, rate) = match r.fps.filter(|f| *f > 1.0) {
        Some(fps) => {
            let frame_ms = 1000.0 / f64::from(fps);
            (format!("{:.2} %", ms(avg) / frame_ms * 100.0), format!("{fps:.0} FPS  -  {frame_ms:.1} ms"))
        }
        None => ("- %".to_owned(), "- FPS".to_owned()),
    };
    s.label(right, y + 48.0, half, 17.0, WHITE, 2, share);
    s.label(right, y + 70.0, half, 12.0, DIM, 2, tr("of each frame"));
    s.label(left, y + 86.0, half, 13.0, DIM, 0, format!("{}: {:.3} ms", tr("Peak"), ms(peak)));
    s.label(right, y + 86.0, half, 13.0, DIM, 2, rate);

    // The same figure on a bar a millisecond long.
    s.pill(left, y + 108.0, inner, 8.0, 4.0, TRACK);
    let fill = (ms(avg) as f32).min(1.0) * inner;
    if fill >= 1.0 {
        s.pill(left, y + 108.0, fill.max(8.0), 8.0, 4.0, shade(avg));
    }

    // Half a minute of it, against the highest of the period.
    let top = r.history.iter().copied().max().unwrap_or(0).max(50_000) as f32;
    let step = inner / HISTORY as f32;
    let base = y + 160.0;
    s.rect(left, base, inner, 1.0, TRACK);
    let first = HISTORY.saturating_sub(r.history.len());
    for (i, &v) in r.history.iter().take(HISTORY).enumerate() {
        let h = (v as f32 / top * 34.0).clamp(1.0, 34.0);
        let c = shade(v);
        s.rect(left + (first + i) as f32 * step, base - h, (step - 1.5).max(1.0), h, [c[0], c[1], c[2], 190]);
    }
    s.label(left, y + 165.0, half, 11.0, FAINT, 0, tr("Last 30 seconds"));
    s.label(right, y + 165.0, half, 11.0, FAINT, 2, format!("max {:.3} ms", f64::from(top) / 1e6));

    // Part by part, in the game's frame.
    let avg_x = x + WIDTH - PAD - 150.0;
    let peak_x = x + WIDTH - PAD - 72.0;
    let mut at = y + 188.0;
    s.label(left, at, 240.0, 13.0, ACCENT, 0, format!("{} (ms)", tr("In the game, every frame")));
    s.label(avg_x, at + 1.0, 72.0, 11.5, FAINT, 2, tr("Average"));
    s.label(peak_x, at + 1.0, 72.0, 11.5, FAINT, 2, tr("Peak"));
    at += 22.0;
    let named: u64 = r.regions.iter().map(|v| v.0).sum();
    // What no part accounts for has no peak of its own to show.
    let other = (avg.saturating_sub(named), 0);
    let whole = avg.max(1) as f32;
    let rows = REGIONS.iter().zip(r.regions).map(|(&n, v)| (n, v)).chain([("Other", other)]);
    for (name, (a, p)) in rows {
        let idle = a == 0 && p == 0;
        let (ink, figure) = if idle { (FAINT, FAINT) } else { (DIM, WHITE) };
        s.label(left, at, 172.0, 13.5, ink, 0, tr(name));
        s.pill(left + 178.0, at + 5.0, 70.0, 6.0, 3.0, TRACK);
        let share = (a as f32 / whole).min(1.0) * 70.0;
        if share >= 1.0 {
            s.pill(left + 178.0, at + 5.0, share.max(6.0), 6.0, 3.0, ACCENT);
        }
        s.label(avg_x, at, 72.0, 13.0, figure, 2, format!("{:.3}", ms(a)));
        let top = if name == "Other" { "-".to_owned() } else { format!("{:.3}", ms(p)) };
        s.label(peak_x, at, 72.0, 13.0, figure, 2, top);
        at += ROW;
    }

    // What runs beside the game, not inside its frame.
    at += 8.0;
    s.rect(left, at - 2.0, inner, 1.0, TRACK);
    at += 6.0;
    s.label(left, at, 240.0, 13.0, ACCENT, 0, format!("{} (ms)", tr("On its own threads")));
    at += 22.0;
    for (name, (a, p)) in LANES.iter().zip(r.lanes) {
        let idle = a == 0 && p == 0;
        let (ink, figure) = if idle { (FAINT, FAINT) } else { (DIM, WHITE) };
        s.label(left, at, 230.0, 13.5, ink, 0, tr(name));
        s.label(avg_x, at, 72.0, 13.0, figure, 2, format!("{:.3}", ms(a)));
        s.label(peak_x, at, 72.0, 13.0, figure, 2, format!("{:.3}", ms(p)));
        at += ROW;
    }

    at += 6.0;
    s.rect(left, at, inner, 1.0, TRACK);
    let logs = format!("{}: {}", tr("Logs"), if r.logs { tr("ON") } else { tr("OFF") });
    s.label(left, at + 9.0, half, 12.5, DIM, 0, logs);
    let errors = format!("{}: {}", tr("Errors caught"), r.errors);
    s.label(right, at + 9.0, half, 12.5, if r.errors == 0 { DIM } else { BAD }, 2, errors);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn busy() -> Reading {
        Reading {
            status: Status::Stopped,
            frame: (3_200_000, 9_000_000),
            regions: [(900_000, 4_000_000); 11],
            lanes: [(1_000_000, 2_000_000); 3],
            fps: Some(59.4),
            history: (0..200).map(|i| i * 40_000).collect(),
            logs: true,
            errors: 7,
        }
    }

    #[test]
    fn the_panel_stays_inside_itself_and_the_picture() {
        for reading in [Reading::default(), busy()] {
            for wide in [1440.0, 1920.0, 2560.0, 300.0] {
                let mut cmds = Vec::new();
                draw(&mut cmds, &reading, wide);
                let x = (wide - WIDTH - 24.0f32).max(8.0);
                for c in &cmds {
                    let (cx, cy, cw, ch) = match *c {
                        Cmd::Rect { x, y, w, h, .. } | Cmd::RoundRect { x, y, w, h, .. } => (x, y, w, h),
                        Cmd::Label { x, y, w, size, .. } => (x, y, w, size),
                        _ => continue,
                    };
                    assert!(cx >= x - 0.5 && cx + cw <= x + WIDTH + 0.5, "{c:?}");
                    assert!(cy >= TOP && cy + ch <= TOP + height(), "{c:?}");
                }
                assert!(TOP + height() < 1080.0);
            }
        }
    }

    #[test]
    fn a_lane_keeps_its_average_and_peak_until_read() {
        drain_lanes();
        sample(Lane::Screen, Duration::from_micros(100));
        sample(Lane::Screen, Duration::from_micros(300));
        let got = drain_lanes();
        assert_eq!(got[Lane::Screen as usize], (200_000, 300_000));
        assert_eq!(drain_lanes()[Lane::Screen as usize], (0, 0));
    }
}
