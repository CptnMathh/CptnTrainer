// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The illustrated speedometers: thirty dashboards drawn by code alone, each
//! from the live [`Reading`]. What the vehicle does not have, or the title
//! does not tell, is left out of the card instead of being shown empty or
//! made up. The physical dials have a night look, backlit, used while
//! [`Reading::night`] is set; the screens shine by themselves and stay as
//! they are.
//!
//! A card is painted in two passes: the parts that do not move are kept as
//! long as they stay true ([`Board`]), the needles, bars and figures go over
//! a copy of them.

use crate::gaugekit::{
    BOLD, C, DECO, Dial, Font, Ink, Lamp, Marks, PLAIN, Pic, Shape, THIN, Tint, WIDE, WIDE_SLANT, h, ha, mix,
};
use std::sync::Arc;

/// What a card shows, as read from the vehicle being driven.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reading {
    pub kmh: f32,
    pub mph: bool,
    pub rpm: Option<f32>,
    /// The engine's ceiling, which sizes the rev counters.
    pub rpm_top: Option<f32>,
    /// 0 reverse, -1 neutral, 1 and up forward, [`DRIVE`] for a selector.
    pub gear: Option<i32>,
    /// Level and capacity.
    pub fuel: Option<(f32, f32)>,
    /// 0 to 1; `None` without a nitro kit.
    pub nitro: Option<f32>,
    /// 0 to 1; `None` without a turbo, or when the title does not tell.
    pub boost: Option<f32>,
    /// The engine's condition, 0 to 1.
    pub engine: Option<f32>,
    /// Handbrake, engine running, lights, siren, doors locked; `None` for
    /// the ones that cannot be read.
    pub lamps: [Option<bool>; 5],
    /// Metres above the sea, then pitch, bank and heading in degrees.
    pub flight: Option<[f32; 4]>,
    pub night: bool,
}

/// The gear of a single-ratio selector (the same value as the game side's).
pub(crate) const DRIVE: i32 = 1000;

impl Default for Reading {
    fn default() -> Reading {
        Reading {
            kmh: 0.0,
            mph: false,
            rpm: None,
            rpm_top: None,
            gear: None,
            fuel: None,
            nitro: None,
            boost: None,
            engine: None,
            lamps: [None; 5],
            flight: None,
            night: false,
        }
    }
}

/// Whether the clock says night: the dials light up from 19:30 to 7:30.
pub(crate) fn is_night(hour: i32, minute: i32) -> bool {
    !(7 * 60 + 30..19 * 60 + 30).contains(&(hour * 60 + minute))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Ring,
    Arch,
    Triple,
    Twin,
    Ribbon,
    Chart,
    Curve,
    Bike,
    Amber,
    Boat,
    Plane,
    Flight,
    Electric,
    Tiles,
    Angles,
    Slim,
    Fans,
    Board,
}

struct Card {
    name: &'static str,
    kind: Kind,
    /// Which of the kind's looks.
    look: usize,
    /// Whether it can show the speed alone. The others are always complete:
    /// their main instrument is not the speed.
    basic: bool,
}

const fn card(name: &'static str, kind: Kind, look: usize, basic: bool) -> Card {
    Card { name, kind, look, basic }
}

/// Every card, in the order of the menu.
static CARDS: [Card; COUNT] = [
    card("Grotti", Kind::Ring, 0, false),
    card("Pegassi", Kind::Arch, 0, false),
    card("Pegassi Red", Kind::Arch, 1, false),
    card("Pfister", Kind::Triple, 0, false),
    card("Bravado", Kind::Triple, 1, false),
    card("Maibatsu", Kind::Triple, 2, false),
    card("Bravado Hellfire", Kind::Twin, 0, true),
    card("Ocelot", Kind::Twin, 1, true),
    card("Dundreary", Kind::Ribbon, 0, true),
    card("Vapid 1955", Kind::Ribbon, 1, true),
    card("Albany", Kind::Ribbon, 2, true),
    card("Albany Deco", Kind::Ribbon, 3, true),
    card("Vapid 1932", Kind::Board, 0, true),
    card("Reynolds Digital", Kind::Chart, 0, false),
    card("Karin Digital", Kind::Chart, 1, false),
    card("Declasse Digital", Kind::Fans, 0, false),
    card("Maibatsu Digital", Kind::Amber, 0, false),
    card("Granforma", Kind::Curve, 0, true),
    card("Vapid", Kind::Curve, 1, true),
    card("Pfister Electric", Kind::Electric, 0, true),
    card("Progen", Kind::Tiles, 0, true),
    card("Benefactor", Kind::Angles, 0, true),
    card("Coil", Kind::Slim, 0, true),
    card("Nagasaki Bike", Kind::Bike, 0, false),
    card("Shitzu Boat", Kind::Boat, 0, true),
    card("Dinka Boat", Kind::Boat, 1, true),
    card("Nagasaki Plane", Kind::Plane, 0, false),
    card("Classic Plane", Kind::Plane, 1, false),
    card("Bottcher Flight", Kind::Flight, 0, false),
    card("Buckingham Flight", Kind::Flight, 1, false),
];

/// How many cards there are.
pub(crate) const COUNT: usize = 30;
/// The speedometer style of the first card: the three drawn by `app.rs` come
/// before.
pub(crate) const FIRST: usize = 3;

/// The names of every speedometer style, as the menu lists them.
pub(crate) static STYLES: [&str; FIRST + COUNT] = {
    let mut names = ["Only Value"; FIRST + COUNT];
    names[1] = "Old School Gauge";
    names[2] = "Luxury Sport Digital";
    let mut i = 0;
    while i < COUNT {
        names[FIRST + i] = CARDS[i].name;
        i += 1;
    }
    names
};

/// Whether the card shows an altitude and an attitude.
pub(crate) fn flies(card: usize) -> bool {
    CARDS.get(card).is_some_and(|c| matches!(c.kind, Kind::Plane | Kind::Flight))
}

/// Whether the card shows everything even when only the speed is asked for.
pub(crate) fn always_full(card: usize) -> bool {
    CARDS.get(card).is_some_and(|c| !c.basic)
}

impl Card {
    /// The part of its sheet the card covers (left, top, right, bottom), the
    /// place of its middle, and its size on a 1080-line screen.
    fn frame(&self, full: bool) -> ([f32; 4], f32, f32) {
        match (self.kind, full) {
            (Kind::Ring, _) => ([22.0, 22.0, 382.0, 196.0], 228.0, 1.25),
            (Kind::Arch, _) => ([20.0, 24.0, 382.0, 198.0], 228.5, 1.25),
            (Kind::Triple, _) => ([22.0, 26.0, 380.0, 194.0], 227.5, 1.3),
            (Kind::Twin, true) => ([-24.0, 20.0, 380.0, 206.0], 200.0, 1.25),
            (Kind::Twin, false) => ([22.0, 20.0, 174.0, 172.0], 98.0, 1.25),
            (Kind::Ribbon, true) => ([-34.0, 242.0, 380.0, 408.0], 199.5, 1.25),
            (Kind::Ribbon, false) => ([20.0, 242.0, 380.0, 367.0], 199.5, 1.2),
            (Kind::Chart, _) => ([20.0, 248.0, 380.0, 404.0], 200.0, 1.25),
            (Kind::Curve, true) => ([20.0, 445.0, 380.0, 616.0], 222.0, 1.3),
            (Kind::Curve, false) => ([145.0, 462.0, 299.0, 548.0], 222.0, 1.25),
            (Kind::Electric, true) => ([20.0, 448.0, 380.0, 614.0], 200.0, 1.25),
            (Kind::Electric, false) => ([30.0, 451.0, 176.0, 597.0], 103.0, 1.25),
            (Kind::Bike, _) => ([40.0, 656.0, 366.0, 864.0], 204.0, 1.15),
            (Kind::Amber, _) => ([44.0, 654.0, 355.0, 862.0], 199.5, 1.15),
            (Kind::Boat, true) => ([20.0, 660.0, 380.0, 860.0], 199.5, 1.2),
            (Kind::Boat, false) => ([24.0, 668.0, 176.0, 820.0], 100.0, 1.25),
            (Kind::Plane, _) => ([20.0, 908.0, 380.0, 1102.0], 199.5, 1.25),
            (Kind::Flight, _) => ([36.0, 902.0, 363.0, 1110.0], 199.5, 1.2),
            (Kind::Tiles, true) => ([1070.0, 58.0, 1570.0, 264.0], 1349.0, 1.0),
            (Kind::Tiles, false) => ([1282.0, 118.0, 1417.0, 219.0], 1349.0, 1.1),
            (Kind::Angles, true) => ([30.0, 351.0, 530.0, 549.0], 318.0, 1.05),
            (Kind::Angles, false) => ([116.0, 370.0, 276.0, 522.0], 200.0, 1.05),
            (Kind::Slim, true) => ([549.0, 345.0, 1050.0, 556.0], 824.0, 1.0),
            (Kind::Slim, false) => ([734.0, 382.0, 914.0, 506.0], 824.0, 1.0),
            (Kind::Fans, _) => ([1070.0, 354.0, 1572.0, 546.0], 1348.0, 1.05),
            (Kind::Board, true) => ([1070.0, 620.0, 1570.0, 888.0], 1360.0, 0.95),
            (Kind::Board, false) => ([1252.0, 632.0, 1468.0, 848.0], 1360.0, 0.95),
        }
    }
}

/// The scales that depend on the vehicle and the units.
struct Scale {
    /// Thousands on the rev counter, and where its red begins (a share).
    n: usize,
    red: f32,
    revs: f32,
    unit: &'static str,
    speed: f32,
    fuel: Option<(f32, String)>,
}

impl Scale {
    fn new(r: &Reading, knots: bool) -> Scale {
        let top = r.rpm_top.filter(|t| t.is_finite()).unwrap_or(8000.0).clamp(2500.0, 20_000.0);
        let n = (top / 1000.0).ceil();
        let (unit, per) = match (knots, r.mph) {
            (true, _) => ("KNOTS", 1.852),
            (_, true) => ("mph", 1.609_344),
            _ => ("km/h", 1.0),
        };
        Scale {
            n: n as usize,
            red: (top * 0.87 / (n * 1000.0)).min(0.95),
            revs: (r.rpm.unwrap_or(0.0) / (n * 1000.0)).clamp(0.0, 1.0),
            unit,
            speed: r.kmh.max(0.0) / per,
            fuel: r.fuel.filter(|f| f.1 > 0.0 && f.0.is_finite() && f.1.is_finite()).map(|(level, cap)| {
                let share = (level / cap).clamp(0.0, 1.0);
                // A small tank is given as a share, litres would all be 0.
                let text = if cap < 8.0 {
                    format!("{:.0}%", share * 100.0)
                } else {
                    format!("{level:.0} / {cap:.0} L")
                };
                (share, text)
            }),
        }
    }

    /// The speed's share of a dial whose numbers go up by `step`, `n` times.
    fn share(&self, step: f32, n: usize) -> f32 {
        (self.speed / (step * n as f32)).clamp(0.0, 1.0)
    }

    fn figures(&self) -> String {
        format!("{:.0}", self.speed)
    }
}

fn gear_name(gear: Option<i32>) -> String {
    match gear {
        None => String::new(),
        Some(0) => "R".into(),
        Some(DRIVE) => "D".into(),
        Some(g) if g < 0 => "N".into(),
        Some(g) => g.to_string(),
    }
}

/// How one dial is coloured.
#[derive(Clone, Copy)]
struct Look {
    face: (C, C),
    ink: C,
    hot: C,
    /// The backlight, at night.
    lit: Option<C>,
    rim: (C, C),
    needle: C,
}

const RED: C = h(0xff3b30);
const AMBER: C = h(0xffb02e);
const LAMPS: [(Lamp, C); 5] = [
    (Lamp::Brake, RED),
    (Lamp::Engine, h(0x35d690)),
    (Lamp::Lights, h(0x35d690)),
    (Lamp::Siren, h(0xff4a36)),
    (Lamp::Lock, AMBER),
];
const SILVER: (C, C) = (h(0xf2f4f6), h(0x8a8f96));

/// The card being painted.
struct Paint<'a> {
    p: &'a mut Pic,
    r: &'a Reading,
    s: Scale,
    look: usize,
    /// Everything, or the speed alone.
    full: bool,
    /// The pass: the still parts, or the moving ones.
    still: bool,
}

fn dial(x: f32, y: f32, r: f32, from: f32, to: f32) -> Dial {
    Dial { x, y, r, from, to }
}

fn marks(big: usize, sub: usize, long: f32, short: f32, width: f32) -> Marks {
    Marks { big, sub, long, short, width }
}

/// How often a number is written so that no more than `most` are.
fn every(n: usize, most: usize) -> usize {
    n.div_ceil(most).max(1)
}

impl Paint<'_> {
    /// The warning lamps, those that can be read: lit in colour, else `off`.
    fn lamps(&mut self, at: [(f32, f32); 5], size: f32, off: C) {
        for (i, (lamp, on)) in LAMPS.into_iter().enumerate() {
            let Some(lit) = self.r.lamps[i] else { continue };
            if self.still && !lit {
                self.p.lamp(lamp, at[i].0, at[i].1, size, off);
            } else if !self.still && lit {
                self.p.lamp(lamp, at[i].0, at[i].1, size, on);
            }
        }
    }

    fn lamp_row(&mut self, x: f32, step: f32, y: f32, size: f32, off: C) {
        self.lamps(std::array::from_fn(|i| (x + step * (i as f32 - 2.0), y)), size, off);
    }

    /// The lamps in a pill of their own under the card.
    fn pill(&mut self, x: f32, y: f32, w: f32, hh: f32) {
        if self.r.lamps.iter().all(Option::is_none) {
            return;
        }
        if self.still {
            let s = Shape::Rect(x - w / 2.0, y - hh / 2.0, w, hh, hh / 2.0);
            self.p.halo(&s, 0.0, 4.0, ha(0, 0.3));
            self.p.fill(&s, if self.r.night { ha(0x0d0e10, 0.96) } else { ha(0x363a42, 0.97) });
            self.p.line(&s, 0.7, ha(0xffffff, 0.16));
        }
        self.lamp_row(x, w * 0.19, y, hh * 0.52, ha(0xa0a8b4, 0.28));
    }

    fn rim(&mut self, d: Dial, w: f32, rim: (C, C)) {
        let s = Shape::Disc(d.x, d.y, d.r);
        self.p.halo(&Shape::Disc(d.x, d.y + 1.5, d.r), 0.0, 6.0, ha(0, 0.45));
        self.p.fill(&s, Ink::Down(d.y - d.r, d.y + d.r, rim.0, rim.1));
        self.p.fill(&Shape::Disc(d.x, d.y, d.r - w), h(0x050506));
    }

    fn disc(&mut self, d: Dial, w: f32, l: &Look) {
        self.rim(d, w, l.rim);
        let r = d.r - w;
        self.p.fill(&Shape::Disc(d.x, d.y, r), Ink::Round(d.x, d.y, r, l.face.0, l.face.1));
    }

    fn with_light(&mut self, l: &Look, f: impl FnOnce(&mut Self)) {
        self.p.lit = l.lit;
        f(self);
        self.p.lit = None;
    }

    fn red_band(&mut self, d: Dial, r: f32, w: f32, c: C) {
        let s = Shape::Arc(d.x, d.y, r, d.angle(self.s.red), d.to);
        if self.r.night {
            self.p.halo(&s, w, 4.0, [c[0], c[1], c[2], 0.35]);
        }
        self.p.line(&s, w, c);
    }

    /// The small turbo dial, for a vehicle whose boost can be read.
    fn turbo_dial(&mut self, x: f32, y: f32, r: f32, l: &Look) {
        let Some(boost) = self.r.boost else { return };
        let d = dial(x, y, r, -130.0, 130.0);
        if self.still {
            self.disc(d, r * 0.07, l);
            let inner = Dial { r: r * 0.84, ..d };
            let t = Tint { ink: l.ink, hot: l.hot, red: 0.78 };
            self.with_light(l, |c| {
                c.p.marks(inner, marks(4, 2, r * 0.24, r * 0.15, r * 0.06), t);
                c.p.line(&Shape::Arc(x, y, r * 0.8, 73.0, 130.0), r * 0.06, l.hot);
                c.p.text(x, y + r * 0.5, r * 0.2, PLAIN, 0, "TURBO", l.ink);
            });
        } else {
            self.p.needle(d, boost, r * 0.72, r * 0.08, r * 0.2, l.needle);
            self.p.hub(x, y, r * 0.13, h(0x1c1d20));
        }
    }

    /// A turbo gauge in a small window of its own: 0 chevrons, 1 rising
    /// bars, 2 a column, 3 blocks, 4 a little arched scale.
    fn turbo_box(&mut self, x: f32, y: f32, w: f32, hh: f32, kind: usize, c: C) {
        let Some(boost) = self.r.boost else { return };
        let (cx, off) = (x + w / 2.0, mix(ha(0x3a3d42, 1.0), c, 0.08));
        if self.still {
            let s = Shape::Rect(x, y, w, hh, 5.0);
            self.p.fill(&s, h(0x0b0c0e));
            self.p.line(&s, 0.8, mix(h(0x3a3d42), c, 0.25));
            self.p.text(cx, y + hh - 8.0, 6.0, PLAIN, 0, "TURBO", mix(c, h(0xffffff), 0.6));
        }
        let n = [6, 9, 1, 10, 1][kind];
        let room = hh - 18.0;
        for i in 0..n {
            let on = boost * n as f32 >= i as f32 + 0.5;
            if kind < 4 && kind != 2 && on == self.still {
                continue;
            }
            let (f, tone) = (i as f32, if on { c } else { off });
            match kind {
                0 => {
                    let yy = y + hh - 18.0 - f * room / 6.6;
                    let s = Shape::Path(vec![(cx - w * 0.3, yy + 3.0), (cx, yy - 2.6), (cx + w * 0.3, yy + 3.0)]);
                    self.p.line(&s, 2.8, tone);
                }
                1 => {
                    let tall = room * (0.2 + 0.8 * f / 8.0);
                    let left = x + w * 0.1 + f * w * 0.088;
                    let low = y + hh - 15.0;
                    let s = [(left, low), (left + 4.5, low), (left + 5.5, low - tall), (left + 1.0, low - tall)];
                    self.p.fill(&Shape::Poly(s.to_vec(), 0.0), tone);
                }
                3 => {
                    let step = room / 10.5;
                    self.p.fill(&Shape::Rect(x + w * 0.2, y + hh - 16.0 - (f + 1.0) * step, w * 0.6, step * 0.7, 0.3), tone);
                }
                _ => {}
            }
        }
        if kind == 2 {
            let track = Shape::Rect(cx - 8.0, y + 8.0, 10.0, room - 4.0, 5.0);
            if self.still {
                self.p.fill(&track, off);
                for i in 0..5 {
                    let yy = y + 11.0 + i as f32 * (room - 10.0) / 4.0;
                    self.p.line(&Shape::Seg(cx + 6.0, yy, cx + 13.0, yy), 1.3, if i == 0 { RED } else { ha(0xffffff, 0.7) });
                }
            } else {
                let tall = ((room - 4.0) * boost).max(10.0);
                self.p.fill(&Shape::Rect(cx - 8.0, y + 4.0 + room - tall, 10.0, tall, 5.0), c);
            }
        } else if kind == 4 {
            let d = dial(cx, y + hh * 0.72, w * 0.42, -60.0, 60.0);
            if self.still {
                self.p.line(&Shape::Arc(d.x, d.y, d.r, d.from, d.to), 1.0, c);
                self.p.marks(d, marks(4, 2, 5.0, 3.0, 1.2), Tint { ink: c, hot: RED, red: 0.75 });
            } else {
                self.p.needle(d, boost, d.r - 2.0, 1.6, -6.0, RED);
            }
        }
    }

    /// A small dial with a word under its hub: letters at both ends.
    #[allow(clippy::too_many_arguments)]
    fn small_dial(&mut self, x: f32, y: f32, r: f32, l: &Look, ends: (&str, &str), word: Option<&str>, share: f32, low_red: bool, high_red: bool) {
        let d = dial(x, y, r, -70.0, 70.0);
        if self.still {
            self.disc(d, r * 0.13, l);
            let inner = Dial { r: r * 0.76, ..d };
            self.with_light(l, |c| {
                for i in 0..=4 {
                    let share = i as f32 / 4.0;
                    let tone = if (low_red && i == 0) || (high_red && i == 4) { l.hot } else { l.ink };
                    let (a, b) = (inner.at(inner.r, share), inner.at(inner.r * if i % 2 == 0 { 0.7 } else { 0.8 }, share));
                    c.p.line(&Shape::Seg(a.0, a.1, b.0, b.1), r * 0.06, tone);
                }
                c.p.text(x - r * 0.45, y + r * 0.2, r * 0.26, PLAIN, 0, ends.0, if low_red { l.hot } else { l.ink });
                c.p.text(x + r * 0.45, y + r * 0.2, r * 0.26, PLAIN, 0, ends.1, if high_red { l.hot } else { l.ink });
                match word {
                    Some(word) => c.p.text(x, y + r * 0.53, r * 0.22, PLAIN, 0, word, l.ink),
                    None => c.p.pump(x, y + r * 0.5, r * 0.36, l.ink, l.face.0),
                }
            });
        } else {
            self.p.needle(d, share, r * 0.68, r * 0.07, r * 0.15, l.needle);
            self.p.hub(x, y, r * 0.13, if l.rim.0 == GOLD.0 { h(0x8a6a1e) } else { h(0x1c1d20) });
        }
    }

    fn night(&self) -> bool {
        self.r.night
    }

    // ---- the cards ------------------------------------------------------

    /// A big rev counter with the gear and speed in its middle.
    fn ring(&mut self) {
        let d = dial(228.0, 109.0, 81.0, -135.0, 135.0);
        let l = if self.night() {
            Look { face: (h(0x5c0f0f), h(0x260505)), ink: h(0xffe4dc), hot: h(0xff5a48), lit: Some(h(0xff5038)), rim: (h(0x9a9ea5), h(0x45484e)), needle: h(0xffd84a) }
        } else {
            Look { face: (h(0xd22c28), h(0x961b1c)), ink: h(0xffffff), hot: h(0xff6257), lit: None, rim: SILVER, needle: h(0xffd02c) }
        };
        let n = self.s.n;
        self.turbo_dial(54.5, 142.0, 26.5, &l);
        if self.still {
            let body = vec![(96.0, 72.0), (361.0, 72.0), (373.0, 115.0), (358.0, 159.0), (96.0, 159.0), (84.0, 115.0)];
            let (a, b) = if self.night() { (h(0x2b2e34), h(0x17191c)) } else { (h(0x5b616b), h(0x3a3f48)) };
            self.p.halo(&Shape::Poly(body.clone(), 0.0), 0.0, 5.0, ha(0, 0.35));
            self.p.fill(&Shape::Poly(body, 0.0), Ink::Down(72.0, 159.0, a, b));
            self.p.fill(&Shape::Rect(95.0, 71.0, 267.0, 4.0, 1.0), Ink::Down(71.0, 75.0, h(0xe8bd3a), h(0xa8801c)));
            self.disc(d, 3.0, &l);
            self.red_band(d, 75.0, 7.0, h(0xf01f1f));
            let inner = Dial { r: 77.5, ..d };
            self.with_light(&l, |c| {
                let t = Tint { ink: l.ink, hot: l.hot, red: c.s.red };
                c.p.marks(inner, marks(n, 5, 10.0, 5.5, 2.2), Tint { hot: l.ink, ..t });
                c.p.numbers(inner, 55.0, n, every(n, 10), 12.5, PLAIN, t, |i| i.to_string());
                c.p.text(228.0, 163.0, 5.6, PLAIN, 0, "x1000 rpm", l.ink);
                c.p.text(228.0, 173.0, 4.2, PLAIN, 0, "GROTTI", mix(l.ink, l.face.0, 0.35));
            });
            self.p.fill(&Shape::Disc(228.0, 110.5, 41.0), Ink::Round(228.0, 110.5, 41.0, h(0x15171b), h(0x08090b)));
            self.p.text(228.0, 143.5, 4.8, PLAIN, 0, self.s.unit, h(0xd8dade));
            if self.s.fuel.is_some() {
                self.p.pump(99.5, 85.0, 9.0, h(0xffffff), a);
                self.p.text(108.0, 85.0, 6.4, PLAIN, -1, "FUEL", h(0xffffff));
            }
        } else {
            if let Some((share, text)) = &self.s.fuel {
                self.p.bar(94.0, 95.0, 46.0, 8.0, *share, h(0xffcf3a), ha(0x202328, 0.9));
                self.p.text(94.0, 114.0, 6.4, PLAIN, -1, text, h(0xffffff));
            }
            if let Some(nitro) = self.r.nitro {
                self.p.text(316.0, 96.0, 6.0, PLAIN, -1, "NITRO", h(0xffffff));
                self.p.bar(316.0, 103.0, 40.0, 6.0, nitro, h(0xffcf3a), ha(0x202328, 0.9));
            }
            let (a, b) = (d.at(42.0, self.s.revs), d.at(75.0, self.s.revs));
            self.p.line(&Shape::Seg(a.0, a.1, b.0, b.1), 2.3, l.needle);
            self.p.text(228.0, 103.5, 29.0, BOLD, 0, &gear_name(self.r.gear), h(0xffffff));
            self.p.text(228.0, 133.0, 11.5, PLAIN, 0, &self.s.figures(), h(0xffd02c));
        }
        self.lamps([(104.5, 144.0), (127.0, 144.0), (318.0, 144.0), (336.0, 144.0), (354.0, 144.0)], 11.0, ha(0xc8ced8, 0.25));
    }

    /// A half-round rev band over a coloured speed plate.
    fn arch(&mut self) {
        let (c0, c1, plate) = if self.look == 0 {
            (h(0xb4f03a), h(0x66a514), (h(0x7cc518), h(0x569410)))
        } else {
            (h(0xff3a4c), h(0xb0142a), (h(0xd9a21a), h(0xa8780c)))
        };
        let ink = h(0xffffff);
        let d = dial(228.5, 145.0, 92.0, -90.0, 90.0);
        let n = self.s.n;
        let steps = 48;
        if let Some(boost) = self.r.boost {
            let t = dial(51.5, 148.5, 23.0, -140.0, 110.0);
            if self.still {
                self.p.fill(&Shape::Disc(t.x, t.y, 26.0), h(0x0b0c0d));
                self.p.line(&Shape::Disc(t.x, t.y, 26.0), 0.7, h(0x3a3d40));
                self.p.line(&Shape::Arc(t.x, t.y, t.r, t.from, t.to), 2.8, h(0x2a2d30));
                self.p.line(&Shape::Arc(t.x, t.y, t.r, 88.0, t.to), 2.8, h(0x8a1c1c));
                self.p.text(t.x, t.y, 6.0, PLAIN, 0, "TURBO", ink);
            } else {
                self.p.line(&Shape::Arc(t.x, t.y, t.r, t.from, t.angle(boost)), 2.8, c0);
                let e = t.at(t.r, boost);
                self.p.fill(&Shape::Disc(e.0, e.1, 2.4), ink);
            }
        }
        if self.still {
            let body = vec![(119.0, 46.0), (157.0, 31.5), (300.0, 31.5), (338.0, 46.0), (374.5, 121.0), (366.5, 191.5), (90.5, 191.5), (82.5, 121.0)];
            let body = Shape::Poly(body, 0.0);
            self.p.fill(&body, Ink::Down(31.0, 192.0, h(0x141618), h(0x08090a)));
            self.p.line(&body, 1.0, Ink::Down(31.0, 192.0, h(0xa4a9ad), h(0x3c4043)));
            if self.look == 0 {
                self.p.line(&Shape::Arc(d.x, d.y, 86.0, d.from, d.to), 9.0, mix(h(0x23272a), c1, 0.18));
            }
            self.p.line(&Shape::Arc(d.x, d.y, 92.0, d.from, d.to), 1.6, ink);
            self.p.line(&Shape::Arc(d.x, d.y, 92.0, d.angle(self.s.red), d.to), 2.6, RED);
            let t = Tint { ink, hot: RED, red: self.s.red };
            self.p.numbers(d, 102.0, n, every(n, 10), 8.5, if self.look == 0 { PLAIN } else { WIDE }, t, |i| i.to_string());
            let q = Shape::Poly(vec![(151.5, 158.0), (305.5, 158.0), (291.5, 188.0), (165.5, 188.0)], 0.0);
            self.p.fill(&q, Ink::Down(158.0, 188.0, plate.0, plate.1));
        } else if self.look == 0 {
            self.p.line(&Shape::Arc(d.x, d.y, 86.0, d.from, d.angle(self.s.revs)), 9.0, Ink::Down(55.0, 145.0, c0, c1));
            let (a, b) = (d.at(79.0, self.s.revs), d.at(93.0, self.s.revs));
            self.p.line(&Shape::Seg(a.0, a.1, b.0, b.1), 2.2, ink);
        }
        if self.look == 1 {
            for i in 0..steps {
                let share = (i as f32 + 0.5) / steps as f32;
                let on = share <= self.s.revs;
                if on != self.still {
                    let a = d.angle(share);
                    let tone = if on { mix(c0, c1, (share - 0.5).abs() * 1.6) } else { mix(h(0x1d1416), c1, 0.25) };
                    self.p.line(&Shape::Arc(d.x, d.y, 81.0, a - 1.45, a + 1.45), 19.0, tone);
                }
            }
        }
        // Fuel on the left edge, nitro on the right one, seven slices each.
        let edges = [(self.s.fuel.as_ref().map(|f| f.0), 1.0, ink), (self.r.nitro, -1.0, c0)];
        for (level, side, tone) in edges {
            let Some(level) = level else { continue };
            for i in 0..7 {
                let on = (i as f32 + 0.5) / 7.0 <= level;
                if on == self.still {
                    continue;
                }
                let at = |x: f32| 228.5 + side * (x - 228.5);
                let (low, high) = (148.5 - i as f32 * 8.1, 143.0 - i as f32 * 8.1);
                let x = |y: f32| 87.5 + (148.5 - y) * 0.46;
                let s = [(at(x(low)), low), (at(x(low) + 12.5), low), (at(x(high) + 12.5), high), (at(x(high)), high)];
                let off = mix(h(0x24272a), h(0x3a3e42), i as f32 / 7.0);
                self.p.fill(&Shape::Poly(s.to_vec(), 0.0), if on { tone } else { off });
            }
        }
        if !self.still {
            if let Some((_, text)) = &self.s.fuel {
                self.p.pump(100.0, 161.5, 8.5, ink, h(0x0a0b0c));
                self.p.text(119.0, 176.0, 6.2, PLAIN, 0, text, ink);
            }
            if let Some(nitro) = self.r.nitro {
                self.p.text(351.0, 162.0, 5.8, PLAIN, 0, "NITRO", ink);
                self.p.text(338.0, 176.0, 6.2, PLAIN, 0, &format!("{:.0}%", nitro * 100.0), ink);
            }
            self.p.text(228.5, 121.0, 30.0, if self.look == 0 { WIDE } else { WIDE_SLANT }, 0, &gear_name(self.r.gear), ink);
            let tone = if self.look == 0 { ink } else { h(0x1a1406) };
            self.p.text(246.0, 173.0, 15.5, WIDE_SLANT, 1, &self.s.figures(), tone);
            self.p.text(252.0, 175.0, 7.0, WIDE_SLANT, -1, self.s.unit, mix(tone, plate.0, 0.25));
        }
        self.lamp_row(228.5, 18.5, 147.5, 9.5, ha(0xc8ced8, 0.2));
    }

    /// A rev counter between a fuel dial and a second small one.
    fn triple(&mut self) {
        let night = self.night();
        let day_white = self.look == 2 && !night;
        let l = match (self.look, night) {
            (0, false) => Look { face: (h(0x202124), h(0x08080a)), ink: h(0xf4f5f6), hot: RED, lit: None, rim: (h(0xa9adb2), h(0x55585d)), needle: h(0xf2452c) },
            (0, true) => Look { face: (h(0x15171a), h(0x050506)), ink: h(0xffffff), hot: h(0xff5040), lit: Some(h(0xffe2c0)), rim: (h(0x74787e), h(0x303338)), needle: h(0xff4a30) },
            (1, false) => Look { face: (h(0x232325), h(0x0a0a0b)), ink: h(0xf4f1ee), hot: RED, lit: None, rim: SILVER, needle: h(0xff3a28) },
            (1, true) => Look { face: (h(0x17110f), h(0x060505)), ink: h(0xffddd6), hot: h(0xff4a40), lit: Some(h(0xff5a48)), rim: (h(0xd4d6da), h(0x6c7076)), needle: h(0xff3a28) },
            (_, false) => Look { face: (h(0xffffff), h(0xbfc2c6)), ink: h(0x24272c), hot: h(0xe0283c), lit: None, rim: (h(0xe6e8ea), h(0x8e9297)), needle: h(0xe8432c) },
            _ => Look { face: (h(0x1b2c40), h(0x0c1626)), ink: h(0xb4ecff), hot: h(0xff3c48), lit: Some(h(0x38b8ff)), rim: (h(0x8ea2b2), h(0x3d4a58)), needle: h(0xff4630) },
        };
        let sweep = if self.look == 0 { 120.0 } else { 135.0 };
        let d = dial(227.5, 111.0, 77.0, -sweep, sweep);
        let (left, right) = (dial(129.5, 123.0, 47.0, -135.0, 5.0), dial(326.0, 123.0, 47.0, 0.0, 135.0));
        let font = if self.look == 2 { WIDE } else { PLAIN };
        let w = if self.look == 1 { 5.0 } else { 1.6 };
        let n = self.s.n;
        // What the right-hand dial is for: on the white one the speed, else
        // the nitro if there is some, else the engine's condition.
        let third = match (self.look, self.r.nitro, self.r.engine) {
            (2, _, _) => Some((self.s.share(if self.r.mph { 30.0 } else { 60.0 }, 5), None)),
            (_, Some(v), _) => Some((v, Some(format!("NITRO {:.0}%", v * 100.0)))),
            (_, _, Some(v)) => Some((v, Some(format!("ENGINE {:.0}%", v * 100.0)))),
            _ => None,
        };
        self.turbo_dial(53.5, 145.5, 25.0, &l);
        if self.still {
            let side = |c: &mut Self, d: Dial, low: f32| {
                c.disc(d, w * 0.6, &l);
                let t = Tint { ink: l.ink, hot: l.hot, red: 2.0 };
                c.with_light(&l, |c| {
                    c.p.marks(Dial { r: d.r - w * 0.6 - 1.5, ..d }, marks(2, 4, 8.0, 4.5, 1.6), t);
                    let (a, b) = (d.at(d.r - 2.5, low), d.at(d.r - 11.0, low));
                    c.p.line(&Shape::Seg(a.0, a.1, b.0, b.1), 2.0, l.hot);
                });
            };
            if self.s.fuel.is_some() {
                side(self, left, 0.0);
                self.with_light(&l, |c| {
                    c.p.text(132.0, 97.0, 6.4, font, 0, "F", l.ink);
                    c.p.text(110.5, 142.0, 6.4, font, 0, "E", l.hot);
                    c.p.pump(125.0, 137.5, 9.0, l.ink, l.face.0);
                });
            }
            if self.look == 2 {
                self.disc(right, w * 0.6, &l);
                let step = if self.r.mph { 30 } else { 60 };
                self.with_light(&l, |c| {
                    let t = Tint { ink: l.ink, hot: l.hot, red: 2.0 };
                    let inner = Dial { r: 45.0, ..right };
                    c.p.marks(inner, marks(10, 2, 8.5, 4.5, 2.2), t);
                    c.p.numbers(inner, 30.5, 5, 1, 4.6, WIDE, t, |i| (i * step).to_string());
                });
            } else if third.is_some() {
                side(self, right, 1.0);
            }
            self.disc(d, w, &l);
            let inner = Dial { r: 77.0 - w - 1.0, ..d };
            self.red_band(d, inner.r - 3.0, 6.5, mix(l.hot, h(0xd01818), 0.4));
            self.with_light(&l, |c| {
                let t = Tint { ink: l.ink, hot: l.hot, red: c.s.red };
                if c.look == 2 {
                    for i in 0..=n {
                        let share = i as f32 / n as f32;
                        let (s, k) = d.angle(share).to_radians().sin_cos();
                        let (o, e) = (inner.at(inner.r, share), inner.at(inner.r - 13.0, share));
                        let wedge = vec![(o.0 - k * 2.0, o.1 - s * 2.0), (o.0 + k * 2.0, o.1 + s * 2.0), e];
                        if let Some(g) = l.lit {
                            c.p.halo(&Shape::Poly(wedge.clone(), 0.0), 0.0, 4.0, [g[0], g[1], g[2], 0.5]);
                        }
                        c.p.fill(&Shape::Poly(wedge, 0.0), l.ink);
                    }
                    c.p.marks(inner, marks(n * 5, 1, 5.0, 5.0, 0.9), Tint { hot: l.ink, ..t });
                } else {
                    c.p.marks(inner, marks(n, 5, 10.5, 5.5, 2.3), Tint { hot: l.ink, ..t });
                }
                let (size, r) = if c.look == 2 { (11.5, 51.0) } else { (12.5, 53.5) };
                c.p.numbers(inner, r, n, every(n, 10), size, font, t, |i| i.to_string());
                c.p.text(227.5, 86.0, 5.2, PLAIN, 0, "x1000 rpm", l.ink);
                c.p.text(227.5, 94.5, 4.0, PLAIN, 0, ["PFISTER", "BRAVADO", "MAIBATSU"][c.look], mix(l.ink, l.face.0, 0.4));
            });
            let lcd = Shape::Rect(202.0, 135.0, 51.0, 25.5, 2.5);
            self.p.fill(&lcd, h(0x030304));
            self.p.line(&lcd, 0.7, ha(0x8a8e94, 0.35));
            self.p.text(235.0, 156.5, 4.0, PLAIN, 0, self.s.unit, h(0xc8ccd2));
        } else {
            let hub = if day_white { h(0x0c0c0e) } else { h(0x26272a) };
            if let Some((share, text)) = &self.s.fuel {
                self.p.text(124.0, 151.0, 6.0, PLAIN, 0, text, l.ink);
                self.p.needle(left, *share, 41.0, 2.0, 0.0, l.needle);
                self.p.hub(left.x, left.y, 5.2, hub);
            }
            if let Some((share, text)) = &third {
                if let Some(text) = text {
                    self.p.text(329.0, 142.0, 5.6, PLAIN, 0, text, l.ink);
                }
                let share = if self.look == 2 { *share } else { 1.0 - *share };
                self.p.needle(right, share, 41.0, 2.0, 0.0, l.needle);
                self.p.hub(right.x, right.y, 5.2, hub);
            }
            self.p.needle(d, self.s.revs, 69.0, 2.8, 12.0, l.needle);
            self.p.hub(d.x, d.y, 9.0, hub);
            let gear = [h(0xffc02c), RED, h(0x4ab8f0)][self.look];
            self.p.text(210.5, 148.0, 12.0, PLAIN, 0, &gear_name(self.r.gear), gear);
            self.p.text(235.0, 146.0, 13.5, BOLD, 0, &self.s.figures(), h(0xffffff));
        }
        self.lamp_row(227.5, 15.4, 171.0, 8.5, if day_white { ha(0x30343a, 0.3) } else { ha(0xc8ced8, 0.2) });
    }

    /// Two equal dials: speed on the left, revs on the right.
    fn twin(&mut self) {
        let night = self.night();
        let hell = self.look == 0;
        let (x0, x1) = (98.0, 302.0);
        let l = match (hell, night) {
            (true, false) => Look { face: (h(0x242426), h(0x1a1a1c)), ink: h(0xf0ece6), hot: RED, lit: None, rim: (h(0x8f9398), h(0x45484d)), needle: h(0xf23a28) },
            (true, true) => Look { face: (h(0x1e0c0b), h(0x2e1412)), ink: h(0xff7468), hot: h(0xff5a4c), lit: Some(h(0xff3020)), rim: (h(0xc24038), h(0x7c1f1a)), needle: h(0xff2c18) },
            (false, false) => Look { face: (h(0x151816), h(0x202622)), ink: h(0xf4f6f4), hot: RED, lit: None, rim: (h(0x3f9474), h(0x1f5c46)), needle: h(0xf2452c) },
            (false, true) => Look { face: (h(0x0b100e), h(0x131b17)), ink: h(0xc0ffe0), hot: h(0xff5548), lit: Some(h(0x30e898)), rim: (h(0x2f7a5e), h(0x143c2d)), needle: h(0xff4a30) },
        };
        let (step, count) = (if self.r.mph { 30 } else { 50 }, 7);
        let n = self.s.n;
        let speed = dial(x0, 96.5, 69.0, -124.0, 124.0);
        let revs = dial(x1, 96.5, 69.0, -124.0, 124.0);
        let font = if hell { PLAIN } else { BOLD };
        if self.full && !hell {
            self.turbo_dial(5.0, 136.0, 25.0, &l);
        }
        if self.still {
            if self.full && !hell {
                let body = vec![(44.0, 32.0), (356.0, 32.0), (362.0, 90.0), (354.0, 166.0), (46.0, 166.0), (38.0, 90.0)];
                let (a, b) = if night { (h(0x24272c), h(0x15171a)) } else { (h(0x555b65), h(0x3b4049)) };
                self.p.halo(&Shape::Poly(body.clone(), 0.0), 0.0, 5.0, ha(0, 0.35));
                self.p.fill(&Shape::Poly(body, 0.0), Ink::Down(32.0, 166.0, a, b));
            }
            let face = |c: &mut Self, d: Dial| {
                c.disc(d, 2.2, &l);
                let ink = if hell { Ink::Sheen(d.x, d.y, l.face.0, mix(l.face.1, h(0xffffff), 0.14)) } else { Ink::Brushed(l.face.0, l.face.1) };
                c.p.fill(&Shape::Disc(d.x, d.y, 66.6), ink);
            };
            face(self, speed);
            let t = Tint { ink: l.ink, hot: l.hot, red: 2.0 };
            self.with_light(&l, |c| {
                let d = Dial { r: 65.0, ..speed };
                c.p.marks(d, marks(count, 5, 11.0, 6.0, 1.8), t);
                c.p.numbers(d, 43.0, count, 1, 9.0, font, t, |i| (i * step).to_string());
                c.p.text(x0, 71.0, 5.8, PLAIN, 0, c.s.unit, l.ink);
            });
            if self.full {
                face(self, revs);
                self.red_band(revs, 62.0, 6.0, mix(l.hot, h(0xd01818), 0.35));
                let t = Tint { red: self.s.red, ..t };
                self.with_light(&l, |c| {
                    let d = Dial { r: 65.0, ..revs };
                    c.p.marks(d, marks(n, 5, 11.0, 6.0, 1.8), Tint { hot: l.ink, ..t });
                    c.p.numbers(d, 45.0, n, every(n, 10), 11.0, font, t, |i| i.to_string());
                    c.p.text(x1, 71.0, 5.6, PLAIN, 0, "x1000 rpm", l.ink);
                    c.p.text(x1, 79.5, 4.0, PLAIN, 0, if hell { "BRAVADO" } else { "OCELOT" }, mix(l.ink, l.face.0, 0.35));
                });
                if hell {
                    let s = if self.r.nitro.is_some() { Shape::Rect(172.0, 49.0, 56.0, 98.0, 5.0) } else { Shape::Rect(177.0, 73.0, 46.0, 50.0, 5.0) };
                    self.p.fill(&s, ha(0x0b0b0d, 0.9));
                    self.p.line(&s, 0.7, h(0x3c3f44));
                }
            }
        } else {
            let tone = if hell && night { h(0xff6a5c) } else { h(0xffffff) };
            self.with_light(&l, |c| c.p.text(x0, 131.0, 15.0, BOLD, 0, &c.s.figures(), tone));
            self.p.needle(speed, self.s.share(step as f32, count), 57.0, 2.6, 13.0, l.needle);
            self.p.hub(x0, 96.5, 9.5, h(0x1d1d20));
            if self.full {
                if let Some((share, text)) = &self.s.fuel {
                    self.p.pump(285.0, 131.0, 8.5, l.ink, l.face.0);
                    self.p.bar(294.0, 128.5, 27.0, 5.0, *share, l.ink, ha(0x9aa0a8, 0.25));
                    self.p.text(x1, 142.5, 6.0, PLAIN, 0, text, l.ink);
                }
                self.p.needle(revs, self.s.revs, 57.0, 2.6, 13.0, l.needle);
                self.p.hub(x1, 96.5, 9.5, h(0x1d1d20));
                let alone = self.r.nitro.is_none();
                self.with_light(&l, |c| c.p.text(200.0, if alone { 98.0 } else { 72.0 }, 20.0, BOLD, 0, &gear_name(c.r.gear), tone));
                if let Some(nitro) = self.r.nitro {
                    for i in 0..6 {
                        let on = (i as f32 + 0.5) / 6.0 <= nitro;
                        let c = if on { l.hot } else { ha(0x9aa0a8, 0.18) };
                        self.p.fill(&Shape::Rect(192.0, 123.0 - i as f32 * 5.4, 16.0, 3.4, 0.4), c);
                    }
                    self.p.text(200.0, 136.0, 6.0, PLAIN, 0, "NITRO", h(0xffffff));
                }
            }
        }
        if self.full {
            self.pill(200.0, 189.0, 140.0, 23.0);
        }
    }

    /// A long straight scale in a vintage fascia, three small windows under.
    fn ribbon(&mut self) {
        let night = self.night();
        let look = self.look;
        let pale = look < 2 && !night;
        // Paper, ink, light and font.
        let (paper, ink, lit) = match (look, night) {
            (0, false) => ((h(0xe9e5da), h(0xc8c3b5)), h(0x3b3a36), None),
            (1, false) => ((h(0xd9e4e0), h(0xb3c5bf)), h(0x27332f), None),
            (2, false) => ((h(0x1a1b19), h(0x0c0d0c)), h(0xf4f4ee), None),
            (3, false) => ((h(0x1c1b17), h(0x0e0d0b)), h(0xf2e8cc), None),
            (0, true) => ((h(0x1d1810), h(0x0e0b07)), h(0xffdf9e), Some(h(0xffa83c))),
            (1, true) => ((h(0x0f1c1b), h(0x070f0e)), h(0xb4fff0), Some(h(0x35e0c4))),
            (2, true) => ((h(0x14161a), h(0x08090b)), h(0xe8f2ff), Some(h(0x70b0ff))),
            _ => ((h(0x10170d), h(0x070a05)), h(0xd2ffae), Some(h(0x6cf03c))),
        };
        let font = [THIN, PLAIN, BOLD, DECO][look];
        let hot = if night && look == 3 { h(0xff7a1c) } else { h(0xe8432c) };
        let dim = mix(ink, paper.0, if pale { 0.35 } else { 0.45 });
        let (step, count): (usize, usize) = match (look, self.r.mph) {
            (3, false) => (20, 7),
            (3, true) => (15, 7),
            (_, false) => (40, 5),
            _ => (25, 5),
        };
        let window = Shape::Rect(41.0, 264.0, 317.0, 80.0, 2.5);
        // The windows there are stay in the middle: without a fuel gauge,
        // without the lamps, or without both.
        let (fx, dx) = match (self.s.fuel.is_some(), self.r.lamps.iter().any(Option::is_some)) {
            (true, true) => (0.0, 0.0),
            (false, true) => (0.0, -48.0),
            (true, false) => (62.0, 62.0),
            (false, false) => (0.0, 14.0),
        };
        let boxes = [(41.0 + fx, 90.0), (137.0 + dx, 97.0), (240.0 + dx, 118.0)];
        let share = self.s.share(step as f32, count);
        let arch = dial(199.5, 588.0, 308.0, -27.2, 27.2);
        let x = |share: f32| 60.0 + 278.5 * share;
        if self.still {
            let shape = Shape::Rect(26.0, 249.0, 347.0, if self.full { 151.0 } else { 110.0 }, 6.0);
            self.p.halo(&shape, 0.0, 6.0, ha(0, 0.4));
            let shade = |c: C| if night { mix(c, h(0), 0.5) } else { c };
            let body = match look {
                0 => Ink::Wood(shade(h(0x3a2112)), shade(h(0x6b4324))),
                1 => Ink::Down(249.0, 400.0, shade(h(0x86c0b5)), shade(h(0x6ba79b))),
                2 => Ink::Brushed(shade(h(0xa5a49e)), shade(h(0xbab9b3))),
                _ => Ink::Wood(shade(h(0x35200f)), shade(h(0x583818))),
            };
            self.p.fill(&shape, body);
            self.p.line(&shape, 2.0, Ink::Down(249.0, 400.0, shade(h(0xf6f7f8)), shade(h(0x9a9da2))));
            let mut pane = |s: &Shape, y0: f32, y1: f32| {
                self.p.halo(s, 0.0, 2.5, ha(0, 0.4));
                self.p.fill(s, Ink::Down(y0, y1, paper.0, paper.1));
                let edge = if pale { ha(0xffffff, 0.55) } else { ha(0xe4e6e2, 0.8) };
                self.p.line(s, if pale { 0.8 } else { 1.3 }, edge);
            };
            pane(&window, 264.0, 344.0);
            if self.full {
                let shown = [self.s.fuel.is_some(), true, self.r.lamps.iter().any(Option::is_some)];
                for ((left, wide), _) in boxes.iter().zip(shown).filter(|b| b.1) {
                    pane(&Shape::Rect(*left, 351.0, *wide, 38.0, 2.5), 351.0, 389.0);
                }
            }
            self.p.lit = lit;
            let t = Tint { ink, hot: ink, red: 2.0 };
            if look == 1 {
                self.p.marks(arch, marks(count * 2, 5, 11.0, 7.0, 1.9), t);
                self.p.numbers(arch, 288.0, count, 1, 9.5, font, t, |i| (i * step).to_string());
                self.p.text(51.0, 275.0, 5.4, PLAIN, -1, "VAPID", ink);
                self.p.text(51.0, 286.0, 5.4, THIN, -1, "1955", ink);
                self.p.text(199.5, 334.0, 6.2, PLAIN, 0, self.s.unit, ink);
            } else {
                let parts = if look == 3 { count * 4 } else { count * 10 };
                let big = if look == 3 { 4 } else { 5 };
                self.p.line(&Shape::Seg(x(0.0) - 0.7, 320.5, x(1.0) + 0.7, 320.5), 1.4, ink);
                for i in 0..=parts {
                    let xx = x(i as f32 / parts as f32);
                    let (top, w) = if i % big == 0 { (307.0, 1.6) } else { (312.0, 0.8) };
                    self.p.line(&Shape::Seg(xx, top, xx, 320.5), w, ink);
                }
                for i in 0..=count {
                    self.p.text(x(i as f32 / count as f32), 293.5, 10.0, font, 0, &(i * step).to_string(), ink);
                }
                self.p.text(199.5, 275.5, 5.2, if look == 3 { DECO } else { THIN }, 0, ["DUNDREARY", "", "ALBANY", "ALBANY"][look], dim);
                self.p.text(59.0, 337.0, 6.2, PLAIN, -1, self.s.unit, ink);
                if look == 0 {
                    self.p.fill(&Shape::Rect(x(0.0), 324.0, 278.5, 6.0, 0.5), h(0x0c0c0c));
                }
            }
            if self.full {
                if self.s.fuel.is_some() {
                    self.p.text(49.0 + fx, 362.0, 6.2, PLAIN, -1, "FUEL", ink);
                    self.p.line(&Shape::Seg(51.0 + fx, 377.0, 121.0 + fx, 377.0), 0.9, ink);
                    for i in 0..5 {
                        let xx = 51.0 + fx + i as f32 * 17.5;
                        let top = if i % 2 == 0 { 371.0 } else { 374.0 };
                        self.p.line(&Shape::Seg(xx, top, xx, 377.4), 1.0, if i == 0 { hot } else { ink });
                    }
                    self.p.text(51.0 + fx, 383.5, 4.6, PLAIN, 0, "E", ink);
                    self.p.text(121.0 + fx, 383.5, 4.6, PLAIN, 0, "F", ink);
                }
                self.p.text(146.0 + dx, 380.0, 5.4, PLAIN, -1, "RPM", ink);
            }
            self.p.lit = None;
        } else {
            match look {
                0 => {
                    let w = 278.5 * share;
                    if w > 0.5 {
                        self.p.fill(&Shape::Rect(x(0.0), 324.0, w, 6.0, 0.5), h(0xd83a28));
                    }
                }
                1 => {
                    let (a, b) = (arch.at(309.0, share), arch.at(277.0, share));
                    self.p.line(&Shape::Path(vec![a, b]), 2.6, hot);
                }
                _ => {
                    let s = Shape::Seg(x(share), 282.0, x(share), 328.0);
                    self.p.halo(&s, 2.0, 3.0, [hot[0], hot[1], hot[2], 0.35]);
                    self.p.line(&s, 2.6, hot);
                }
            }
            if self.full {
                if let Some(nitro) = self.r.nitro {
                    self.p.text(339.0, 275.5, 6.0, PLAIN, 1, &format!("NITRO {:.0}%", nitro * 100.0), hot);
                }
                if let Some((share, text)) = &self.s.fuel {
                    self.p.text(124.0 + fx, 362.0, 6.2, PLAIN, 1, text, ink);
                    let xx = 51.0 + fx + 70.0 * share;
                    self.p.line(&Shape::Seg(xx, 369.0, xx, 382.0), 1.8, hot);
                }
                let gear = gear_name(self.r.gear);
                let first = self.r.gear.filter(|g| *g != DRIVE).map_or(1, |g| (g - 3).max(1));
                let strip: Vec<String> = if self.r.gear == Some(DRIVE) {
                    ["R", "N", "D"].map(String::from).to_vec()
                } else {
                    ["R".into(), "N".into()].into_iter().chain((first..first + 4).map(|g| g.to_string())).collect()
                };
                for (i, name) in strip.iter().enumerate() {
                    let on = *name == gear;
                    let (size, c) = if on { (11.5, hot) } else { (8.0, dim) };
                    self.p.text(149.0 + dx + i as f32 * 14.7, 363.0, size, PLAIN, 0, name, c);
                }
                self.p.lit = lit;
                self.p.blocks(165.5 + dx, 376.0, 62.0, 8.0, 12, self.s.revs, ink, [ink[0], ink[1], ink[2], 0.2]);
                self.p.lit = None;
            }
        }
        if self.full {
            self.lamp_row(298.5 + dx, 20.5, 370.0, 12.5, if pale { ha(0x3a3d3a, 0.28) } else { ha(0xc8ced8, 0.22) });
            self.turbo_box(-32.0, 343.0, 54.0, 41.0, 4, if pale { h(0xf4d9a0) } else { ink });
        }
    }

    fn screen(&mut self, outer: [(f32, f32); 4], inner: [(f32, f32); 4], tint: C) {
        let (o, i) = (Shape::Poly(outer.to_vec(), 1.0), Shape::Poly(inner.to_vec(), 1.0));
        self.p.halo(&o, 0.0, 5.0, ha(0, 0.4));
        self.p.fill(&o, Ink::Down(outer[0].1, outer[2].1, h(0x2b2d2f), h(0x131415)));
        self.p.fill(&i, mix(h(0x050505), tint, 0.025));
        let (x0, x1, y0, y1) = (inner[3].0, inner[2].0, inner[0].1, inner[2].1);
        for n in 1..12 {
            let t = n as f32 / 12.0;
            let (a, b) = (inner[0].0 + (inner[1].0 - inner[0].0) * t, x0 + (x1 - x0) * t);
            self.p.line(&Shape::Seg(a, y0, b, y1), 0.6, [tint[0], tint[1], tint[2], 0.07]);
        }
        for n in 1..5 {
            let yy = y0 + (y1 - y0) * n as f32 / 5.0;
            let t = (yy - y0) / (y1 - y0);
            let a = inner[0].0 + (x0 - inner[0].0) * t;
            let b = inner[1].0 + (x1 - inner[1].0) * t;
            self.p.line(&Shape::Seg(a, yy, b, yy), 0.6, [tint[0], tint[1], tint[2], 0.07]);
        }
    }

    /// An eighties screen: the revs as a rising curve of bars.
    fn chart(&mut self) {
        let tint = [h(0xff7466), h(0x5cffc0)][self.look];
        let amber = h(0xffc24a);
        let ghost = [tint[0], tint[1], tint[2], 0.13];
        let n = self.s.n;
        let bars = 33;
        let place = |t: f32| (65.0 + t * 180.0, 352.0 - 64.0 * t.sqrt(), 10.0 + 9.0 * t);
        if self.still {
            self.screen(
                [(46.0, 255.0), (355.0, 255.0), (374.0, 397.0), (26.0, 397.0)],
                [(53.0, 263.0), (347.0, 263.0), (363.0, 389.0), (37.0, 389.0)],
                tint,
            );
            self.p.text(200.0, 259.2, 3.6, PLAIN, 0, ["REYNOLDS", "KARIN"][self.look], [tint[0], tint[1], tint[2], 0.7]);
            self.p.lit = Some(amber);
            for i in (0..=n).step_by(every(n, 10)) {
                let share = i as f32 / n as f32;
                let (x, y, tall) = place(share);
                let c = if share >= self.s.red { h(0xff4038) } else { amber };
                self.p.text(x + 1.8, y - tall / 2.0 - 7.5, 6.6, PLAIN, 0, &i.to_string(), c);
            }
            self.p.text(331.0, 352.5, 6.0, PLAIN, 0, self.s.unit, tint);
            self.p.lit = None;
            let frame = Shape::Rect(248.5, 313.5, 97.5, 47.5, 2.0);
            self.p.fill(&frame, ha(0x000000, 0.5));
            self.p.line(&frame, 0.9, [tint[0], tint[1], tint[2], 0.6]);
        }
        for i in 0..bars {
            let t = i as f32 / (bars - 1) as f32;
            let on = t <= self.s.revs && self.s.revs > 0.005;
            if on == self.still {
                continue;
            }
            let (x, y, tall) = place(t);
            let c = match (on, t >= self.s.red) {
                (true, false) => tint,
                (true, true) => h(0xff4038),
                (false, true) => ha(0xff4038, 0.22),
                _ => [tint[0], tint[1], tint[2], 0.15],
            };
            let s = Shape::Rect(x, y - tall / 2.0, 3.9, tall, 0.3);
            if on {
                self.p.halo(&s, 0.0, 2.5, [c[0], c[1], c[2], 0.25]);
            }
            self.p.fill(&s, c);
        }
        if !self.still {
            self.p.lit = Some(tint);
            self.p.segments(255.0, 321.0, 17.0, 32.0, 20.5, 3, &self.s.figures(), tint, ghost);
            self.p.lit = Some(amber);
            self.p.segments(326.0, 322.0, 10.5, 18.5, 12.0, 1, &gear_name(self.r.gear), amber, ha(0xffc24a, 0.12));
            if let Some(nitro) = self.r.nitro {
                self.p.text(250.0, 304.0, 5.8, PLAIN, -1, "NITRO", amber);
                self.p.blocks(279.0, 300.5, 63.0, 7.0, 12, nitro, amber, ha(0xffc24a, 0.16));
            }
            if let Some((share, text)) = &self.s.fuel {
                self.p.text(51.5, 377.0, 5.8, PLAIN, -1, "FUEL", amber);
                self.p.blocks(78.0, 372.5, 60.0, 9.0, 12, *share, tint, ghost);
                self.p.lit = Some(tint);
                self.p.text(170.0, 377.0, 5.8, if self.look == 0 { WIDE } else { PLAIN }, 0, text, tint);
            }
            self.p.lit = None;
        }
        self.lamp_row(277.0, 27.0, 377.0, 11.5, ha(0xc8ced8, 0.17));
    }

    /// Two facing curved scales around large figures.
    fn curve(&mut self) {
        let (ink, hot, font) = if self.look == 0 { (h(0xffffff), h(0xff2c48), WIDE) } else { (h(0xbfe2ff), h(0x52b8ea), PLAIN) };
        let red = h(0xff3b40);
        let n = self.s.n;
        let (step, count) = match (self.look, self.r.mph) {
            (0, false) => (50, 7),
            (0, true) => (30, 7),
            (_, false) => (40, 6),
            _ => (25, 6),
        };
        let revs = dial(180.5, 531.5, 98.0, -133.5, -46.5);
        let speed = dial(263.5, 531.5, 98.0, 133.5, 46.5);
        if self.full {
            self.turbo_box(25.0, 540.0, 40.0, 58.0, 0, hot);
        }
        if self.still {
            let s = if self.full { Shape::Rect(69.5, 451.5, 304.5, 159.0, 20.0) } else { Shape::Rect(150.0, 467.0, 144.0, 76.0, 14.0) };
            self.p.fill(&s, Ink::Down(451.0, 611.0, h(0x14171b), h(0x090a0c)));
            self.p.line(&s, 1.0, Ink::Down(451.0, 611.0, h(0x6c7176), h(0x2c2f33)));
            self.p.text(222.0, 526.5, 6.0, PLAIN, 0, self.s.unit, mix(ink, h(0), 0.15));
            if self.full {
                self.p.text(222.0, 462.5, 4.2, PLAIN, 0, ["GRANFORMA", "VAPID"][self.look], mix(ink, h(0), 0.4));
                if self.look == 1 {
                    self.p.lit = Some(h(0x3a8ce0));
                }
                for (d, big, r) in [(revs, n, self.s.red), (speed, count, 2.0)] {
                    let (a, b) = (d.from.min(d.to), d.from.max(d.to));
                    self.p.line(&Shape::Arc(d.x, d.y, 97.3, a, b), 1.4, ink);
                    if r < 1.0 {
                        self.p.line(&Shape::Arc(d.x, d.y, 97.3, d.angle(r), d.to), 1.6, red);
                    }
                    self.p.marks(d, marks(big, 2, 9.0, 5.0, 1.5), Tint { ink, hot: red, red: r });
                }
                let t = Tint { ink, hot: red, red: self.s.red };
                let size = if self.look == 0 { 6.8 } else { 7.6 };
                self.p.numbers(revs, 82.0, n, every(n, 10), size, font, t, |i| i.to_string());
                self.p.numbers(speed, 79.0, count, 1, size * 0.9, font, Tint { red: 2.0, ..t }, |i| (i * step).to_string());
                self.p.lit = None;
                self.p.text(151.5, 604.5, 4.6, PLAIN, 0, "x1000 rpm", mix(ink, h(0), 0.35));
                self.p.text(292.5, 604.5, 4.6, PLAIN, 0, self.s.unit, mix(ink, h(0), 0.35));
            }
        } else {
            let wide = if self.look == 0 { WIDE } else { PLAIN };
            self.p.text(222.0, 500.5, 33.0, Font { pen: 0.12, ..wide }, 0, &self.s.figures(), h(0xffffff));
            if self.full {
                let mark = if self.look == 0 { hot } else { h(0xffffff) };
                for (d, share) in [(revs, self.s.revs), (speed, self.s.share(step as f32, count))] {
                    let (a, b) = (d.at(89.0, share), d.at(105.0, share));
                    self.p.line(&Shape::Seg(a.0, a.1, b.0, b.1), 2.3, mark);
                }
                self.p.text(222.0, 548.5, 17.0, wide, 0, &gear_name(self.r.gear), hot);
                // Fuel and nitro side by side, or the one there is, centred.
                let both = self.s.fuel.is_some() && self.r.nitro.is_some();
                let shift = if both { 24.0 } else { 0.0 };
                if let Some((share, text)) = &self.s.fuel {
                    self.p.pump(204.0 - shift, 571.0, 8.0, h(0xffffff), h(0x0b0c0e));
                    self.p.bar(212.0 - shift, 568.7, 31.0, 4.6, *share, h(0xffffff), h(0x33363b));
                    self.p.text(222.0 - shift, 582.0, 5.6, PLAIN, 0, text, h(0xffffff));
                }
                if let Some(nitro) = self.r.nitro {
                    let x = if both { 229.0 } else { 202.0 };
                    self.p.text(x, 571.0, 5.4, PLAIN, -1, "NITRO", mix(ink, h(0), 0.1));
                    self.p.bar(x + 22.0, 568.7, 20.0, 4.6, nitro, hot, h(0x33363b));
                    self.p.text(x + 21.0, 582.0, 5.6, PLAIN, 0, &format!("{:.0}%", nitro * 100.0), h(0xffffff));
                }
            }
        }
        if self.full {
            self.lamp_row(222.0, 18.8, 597.5, 9.5, ha(0xc8ced8, 0.2));
        }
    }

    /// Two open rings that fill with light.
    fn electric(&mut self) {
        let (a, b) = (h(0x46e6ca), h(0x1f8070));
        let n = self.s.n;
        let (step, count) = (if self.r.mph { 25 } else { 40 }, 7);
        let speed = dial(103.0, 524.5, 60.0, -135.0, 135.0);
        let revs = dial(297.0, 524.5, 60.0, -135.0, 135.0);
        let grey = h(0xaab0b6);
        if self.still {
            let s = if self.full { Shape::Rect(25.5, 453.0, 349.0, 157.0, 17.0) } else { Shape::Disc(103.0, 524.0, 71.0) };
            self.p.fill(&s, Ink::Down(453.0, 610.0, h(0x101317), h(0x090a0c)));
            self.p.line(&s, 1.0, Ink::Down(453.0, 610.0, h(0x63686d), h(0x2a2d31)));
            let t = Tint { ink: grey, hot: grey, red: 2.0 };
            let ring = |c: &mut Self, d: Dial| {
                c.p.fill(&Shape::Disc(d.x, d.y, 57.0), Ink::Round(d.x, d.y, 57.0, ha(0x1a6a5c, 0.42), ha(0x1a6a5c, 0.0)));
                c.p.line(&Shape::Arc(d.x, d.y, d.r, d.from, d.to), 5.5, h(0x33363b));
            };
            ring(self, speed);
            self.p.numbers(speed, 47.0, count, 1, 5.4, PLAIN, t, |i| (i * step).to_string());
            self.p.text(103.0, 544.0, 5.8, PLAIN, 0, self.s.unit, grey);
            if self.full {
                ring(self, revs);
                self.p.line(&Shape::Arc(revs.x, revs.y, 60.0, revs.angle(self.s.red), revs.to), 5.5, h(0xb8342e));
                self.p.numbers(revs, 47.0, n, every(n, 9), 5.4, PLAIN, t, |i| i.to_string());
                self.p.text(297.0, 544.0, 5.8, PLAIN, 0, "x1000 rpm", grey);
                self.p.text(200.0, 467.5, 4.2, PLAIN, 0, "PFISTER", h(0x868c92));
            }
        } else {
            let mut sweep = |d: Dial, share: f32| {
                let s = Shape::Arc(d.x, d.y, d.r, d.from, d.angle(share));
                self.p.halo(&s, 5.5, 4.0, [a[0], a[1], a[2], 0.18]);
                self.p.line(&s, 5.5, Ink::Down(465.0, 570.0, a, b));
                let e = d.at(d.r, share);
                self.p.fill(&Shape::Disc(e.0, e.1, 4.3), h(0xffffff));
            };
            sweep(speed, self.s.share(step as f32, count));
            if self.full {
                sweep(revs, self.s.revs);
            }
            self.p.text(103.0, 522.5, 21.0, PLAIN, 0, &self.s.figures(), h(0xffffff));
            if self.full {
                self.p.text(297.0, 522.5, 21.0, PLAIN, 0, &gear_name(self.r.gear), h(0xffffff));
                self.levels(173.0, 226.5, 492.0, 26.0, h(0xffffff), a);
            }
        }
        if self.full {
            self.lamp_row(200.0, 21.2, 592.0, 11.0, ha(0xc8ced8, 0.2));
        }
    }

    /// The levels a screen lists between `x0` and `x1`, from `y` down: fuel
    /// (or the battery), then nitro; what there is not takes no room.
    fn levels(&mut self, x0: f32, x1: f32, y: f32, step: f32, fuel: C, nitro: C) {
        let (size, white, grey, off) = (6.2, h(0xffffff), h(0xa4aab1), h(0x33363b));
        let mut y = y;
        if let Some((share, text)) = &self.s.fuel {
            if self.r.gear == Some(DRIVE) {
                self.p.bolt(x0 + 4.5, y, 10.0, white);
                self.p.text(x1, y, size, PLAIN, 1, &format!("{:.0}%", share * 100.0), white);
            } else {
                self.p.pump(x0 + 4.5, y, 9.0, white, h(0x101317));
                self.p.text(x1, y, size, PLAIN, 1, text, white);
            }
            self.p.bar(x0, y + 8.5, x1 - x0, 4.0, *share, fuel, off);
            y += step;
        }
        if let Some(level) = self.r.nitro {
            self.p.text(x0, y, size, PLAIN, -1, "NITRO", grey);
            self.p.text(x1, y, size, PLAIN, 1, &format!("{:.0}%", level * 100.0), white);
            self.p.bar(x0, y + 7.5, x1 - x0, 4.0, level, nitro, off);
        }
    }

    /// A motorbike's rev counter with its liquid-crystal speed beside it.
    fn bike(&mut self) {
        let night = self.night();
        let d = dial(136.0, 754.0, 89.0, -135.0, 115.0);
        let n = self.s.n;
        let l = Look {
            face: (h(0), h(0)),
            ink: if night { h(0xffe9e2) } else { h(0xffffff) },
            hot: h(0xff4438),
            lit: night.then_some(h(0xff7a50)),
            rim: if night { (h(0x7c8086), h(0x2c2f33)) } else { (h(0xb4b8bd), h(0x3e4146)) },
            needle: h(0xff3424),
        };
        let (paper, dark) = if night { ((h(0xffb45c), h(0xf08a28)), h(0x1c0f04)) } else { ((h(0xcbd6cd), h(0xb2beb5)), h(0x161a18)) };
        if self.still {
            let house = Shape::Poly(vec![(190.0, 681.5), (337.0, 681.5), (359.0, 708.5), (345.5, 822.0), (190.0, 822.0)], 0.0);
            self.p.halo(&house, 0.0, 5.0, ha(0, 0.4));
            self.p.fill(&house, Ink::Down(681.0, 822.0, h(0x34363b), h(0x1f2124)));
            let glass = Shape::Poly(vec![(214.0, 693.0), (332.0, 693.0), (347.0, 711.0), (336.5, 811.0), (210.0, 811.0)], 0.0);
            self.p.fill(&glass, Ink::Down(693.0, 811.0, paper.0, paper.1));
            self.p.text(329.5, 751.0, 6.6, PLAIN, 1, self.s.unit, dark);
            self.rim(d, 1.8, l.rim);
            self.p.fill(&Shape::Disc(d.x, d.y, 87.2), Ink::Carbon);
            self.red_band(d, 82.0, 8.0, h(0xe83028));
            self.with_light(&l, |c| {
                let t = Tint { ink: l.ink, hot: l.hot, red: c.s.red };
                let inner = Dial { r: 85.0, ..d };
                c.p.marks(inner, marks(n, 5, 13.0, 7.0, 2.4), Tint { hot: l.ink, ..t });
                c.p.numbers(inner, 62.0, n, every(n, 15), if n > 10 { 10.5 } else { 12.5 }, PLAIN, t, |i| i.to_string());
                c.p.text(136.0, 797.5, 6.4, PLAIN, 0, "x1000 rpm", l.ink);
                c.p.text(136.0, 811.0, 4.8, PLAIN, 0, "NAGASAKI", mix(l.ink, h(0), 0.35));
            });
        } else {
            let ghost = [dark[0], dark[1], dark[2], 0.07];
            self.p.segments(239.0, 704.5, 20.0, 39.0, 27.5, 3, &self.s.figures(), dark, ghost);
            self.p.segments(240.5, 762.5, 14.5, 26.0, 18.0, 1, &gear_name(self.r.gear), dark, ghost);
            if let Some((share, text)) = &self.s.fuel {
                self.p.blocks(267.0, 765.0, 64.0, 7.5, 8, *share, dark, [dark[0], dark[1], dark[2], 0.1]);
                self.p.text(329.5, 782.5, 6.6, PLAIN, 1, text, dark);
            }
            if let Some(nitro) = self.r.nitro {
                self.p.text(329.5, 798.0, 6.0, PLAIN, 1, &format!("NITRO {:.0}%", nitro * 100.0), dark);
            }
            self.p.needle(d, self.s.revs, 76.0, 3.0, 14.0, l.needle);
            self.p.hub(d.x, d.y, 11.0, h(0x1a1a1c));
        }
        self.pill(244.5, 847.0, 148.0, 23.5);
    }

    /// An amber screen in a riveted hood.
    fn amber(&mut self) {
        let amber = h(0xffc86a);
        let (ghost, soft) = (ha(0xffb040, 0.08), h(0xe0a050));
        let n = self.s.n;
        let bars = 40;
        if self.still {
            let body = vec![(75.5, 660.0), (324.0, 660.0), (348.0, 683.0), (333.0, 801.0), (307.0, 817.0), (92.0, 817.0), (66.0, 801.0), (51.0, 683.0)];
            let body = Shape::Poly(body, 0.0);
            self.p.halo(&body, 0.0, 5.0, ha(0, 0.4));
            self.p.fill(&body, Ink::Down(660.0, 817.0, h(0x26282b), h(0x141517)));
            self.p.line(&body, 1.0, Ink::Down(660.0, 817.0, h(0x8c9095), h(0x3a3d41)));
            for side in [-1.0, 1.0] {
                let at = |x: f32| 199.5 + side * (199.5 - x);
                let s = [(at(61.5), 693.0), (at(67.5), 693.0), (at(76.0), 790.0), (at(70.5), 792.0)];
                self.p.fill(&Shape::Poly(s.to_vec(), 0.0), Ink::Down(693.0, 792.0, h(0xa0663e), h(0x5e3820)));
                let (x, y) = (199.5 + side * 115.5, 806.0);
                self.p.fill(&Shape::Disc(x, y, 3.6), h(0x8a8e92));
                self.p.line(&Shape::Seg(x - 2.0, y + 1.6, x + 2.0, y - 1.6), 0.9, h(0x26282a));
            }
            let glass = Shape::Rect(74.5, 674.0, 250.0, 121.0, 6.0);
            self.p.fill(&glass, Ink::Round(199.5, 734.0, 140.0, h(0x120b03), h(0x060301)));
            self.p.lit = Some(h(0xff9a20));
            for i in (0..=n).step_by(every(n, 7)) {
                let share = i as f32 / n as f32;
                let c = if share >= self.s.red { h(0xff3c38) } else { soft };
                self.p.text(91.5 + 214.0 * share, 718.0, 6.2, PLAIN, 0, &i.to_string(), c);
            }
            self.p.text(217.0, 772.0, 7.6, PLAIN, 0, self.s.unit, soft);
            self.p.lit = None;
            self.p.line(&Shape::Rect(199.0, 728.0, 33.0, 35.0, 4.0), 1.1, h(0xb07c36));
            self.p.text(200.0, 805.5, 6.4, PLAIN, 0, "MAIBATSU", h(0xb8bcc0));
        }
        for i in 0..bars {
            let t = i as f32 / (bars - 1) as f32;
            let on = t <= self.s.revs && self.s.revs > 0.005;
            if on != self.still {
                let tall = 7.5 + 14.0 * t;
                let c = match (on, t >= self.s.red) {
                    (true, false) => amber,
                    (true, _) => h(0xff4038),
                    (_, true) => ha(0xff3028, 0.25),
                    _ => ha(0xffb040, 0.15),
                };
                self.p.fill(&Shape::Rect(91.0 + t * 213.0, 708.5 - tall, 3.8, tall, 0.2), c);
            }
        }
        if !self.still {
            self.p.lit = Some(h(0xff9a20));
            self.p.segments(92.0, 728.0, 29.0, 52.0, 33.5, 3, &self.s.figures(), amber, ghost);
            self.p.text(215.5, 745.5, 17.0, PLAIN, 0, &gear_name(self.r.gear), amber);
            let mut y = 756.0;
            if let Some((share, text)) = &self.s.fuel {
                self.p.pump(253.0, 738.0, 10.5, amber, h(0x0c0702));
                self.p.blocks(265.0, 733.5, 45.0, 8.5, 6, *share, amber, ha(0xffb040, 0.15));
                self.p.text(309.5, y, 7.6, PLAIN, 1, text, soft);
                y += 17.5;
            }
            if let Some(nitro) = self.r.nitro {
                self.p.text(309.5, y, 7.0, PLAIN, 1, &format!("NITRO {:.0}%", nitro * 100.0), soft);
            } else if let Some(engine) = self.r.engine {
                self.p.text(309.5, y, 7.0, PLAIN, 1, &format!("ENGINE {:.0}%", engine * 100.0), soft);
            }
            self.p.lit = None;
        }
        self.pill(199.5, 843.0, 185.0, 30.0);
    }

    /// A boat's console: knots, fuel, revs.
    fn boat(&mut self) {
        let night = self.night();
        let old = self.look == 1;
        let l = match (old, night) {
            (false, false) => Look { face: (h(0xffffff), h(0xb4b7bb)), ink: h(0x232528), hot: h(0xe0322a), lit: None, rim: (h(0xffffff), h(0x7a7f86)), needle: h(0xe83a28) },
            (false, true) => Look { face: (h(0x1a2028), h(0x0c1016)), ink: h(0xdcecff), hot: h(0xff4a40), lit: Some(h(0x66a8ff)), rim: (h(0xa8adb4), h(0x454a52)), needle: h(0xff4630) },
            (true, false) => Look { face: (h(0x2a3346), h(0x151b28)), ink: h(0xf6ead0), hot: h(0xe84038), lit: None, rim: GOLD, needle: h(0xe03a2a) },
            (true, true) => Look { face: (h(0x1c2434), h(0x0d121d)), ink: h(0xfff0cc), hot: h(0xff4a48), lit: Some(h(0xffc46a)), rim: (h(0xd9b45a), h(0x6e5318)), needle: h(0xe0322a) },
        };
        let font = if old { DECO } else { PLAIN };
        let (step, count, sweep) = if old { (10, 3, 125.0) } else { (10, 7, 135.0) };
        let speed = dial(100.0, 744.0, 67.5, -sweep, sweep);
        let revs = dial(299.0, 744.0, 67.5, -sweep, sweep);
        let n = self.s.n;
        let w = if old { 3.0 } else { 5.0 };
        if self.still {
            if self.full {
                let s = Shape::Rect(26.0, 667.0, 347.0, 154.0, 11.0);
                self.p.halo(&s, 0.0, 6.0, ha(0, 0.4));
                let body = match (old, night) {
                    (false, false) => Ink::Down(667.0, 821.0, h(0xac2029), h(0x7c131b)),
                    (false, true) => Ink::Down(667.0, 821.0, h(0x541017), h(0x33090d)),
                    (true, false) => Ink::Wood(h(0x3c2412), h(0x6a4422)),
                    (true, true) => Ink::Wood(h(0x150c05), h(0x2c1c0c)),
                };
                self.p.fill(&s, body);
                self.p.line(&s, 2.0, Ink::Down(667.0, 821.0, h(0xe8eaed), h(0x85888d)));
            }
            self.disc(speed, w, &l);
            let t = Tint { ink: l.ink, hot: l.hot, red: 2.0 };
            self.with_light(&l, |c| {
                let d = Dial { r: 66.0 - w, ..speed };
                c.p.marks(d, marks(count, if old { 5 } else { 2 }, 10.0, 5.0, 1.8), t);
                c.p.numbers(d, 42.0, count, 1, 8.4, font, t, |i| (i * step).to_string());
                c.p.text(100.0, 719.0, 5.4, PLAIN, 0, c.s.unit, l.ink);
                c.p.text(100.0, 728.0, 3.8, PLAIN, 0, if old { "DINKA" } else { "SHITZU" }, mix(l.ink, l.face.0, 0.4));
            });
            if self.full {
                self.disc(revs, w, &l);
                self.red_band(revs, 63.0 - w, 6.0, mix(l.hot, h(0xd82020), 0.3));
                let t = Tint { red: self.s.red, ..t };
                self.with_light(&l, |c| {
                    let d = Dial { r: 66.0 - w, ..revs };
                    c.p.marks(d, marks(n, 5, 10.0, 5.0, 1.8), Tint { hot: l.ink, ..t });
                    c.p.numbers(d, 42.0, n, every(n, 8), 9.0, font, t, |i| i.to_string());
                    c.p.text(299.0, 719.0, 5.4, PLAIN, 0, "x1000 rpm", l.ink);
                });
            }
        }
        if self.full && let Some((share, text)) = self.s.fuel.clone() {
            self.small_dial(199.5, 721.5, 28.0, &l, ("E", "F"), None, share, true, false);
            if !self.still {
                self.p.text(199.5, 760.0, 6.2, PLAIN, 0, &text, h(0xffffff));
            }
        }
        if !self.still {
            let hub = if old { h(0x94711f) } else { h(0x191a1d) };
            self.with_light(&l, |c| c.p.text(100.0, 773.0, 13.0, PLAIN, 0, &c.s.figures(), l.ink));
            self.p.needle(speed, self.s.share(step as f32, count), 52.0, 2.8, 11.0, l.needle);
            self.p.hub(100.0, 744.0, 8.0, hub);
            if self.full {
                // A boat's box is forward, neutral or reverse.
                let gear = match self.r.gear {
                    Some(g) if g > 0 => "F".into(),
                    g => gear_name(g),
                };
                self.with_light(&l, |c| c.p.text(299.0, 773.0, 13.0, PLAIN, 0, &gear, l.ink));
                self.p.needle(revs, self.s.revs, 52.0, 2.8, 11.0, l.needle);
                self.p.hub(299.0, 744.0, 8.0, hub);
            }
        }
        if self.full {
            self.pill(199.5, 841.0, 143.0, 23.0);
        }
    }

    /// Airspeed, altimeter and compass on a light aircraft's panel.
    fn plane(&mut self) {
        let night = self.night();
        let old = self.look == 1;
        let l = match (old, night) {
            (false, false) => Look { face: (h(0xffffff), h(0xb9bcc0)), ink: h(0x1f2a30), hot: h(0xe0282c), lit: None, rim: (h(0xc8ccd0), h(0x6e7378)), needle: h(0xf0502c) },
            (false, true) => Look { face: (h(0x1d2023), h(0x0d0f11)), ink: h(0xffe9c0), hot: h(0xff4a40), lit: Some(h(0xffb454)), rim: (h(0x8c9096), h(0x3c3f44)), needle: h(0xff5a34) },
            (true, false) => Look { face: (h(0x242220), h(0x100f0d)), ink: h(0xf8efd8), hot: h(0xe83c3c), lit: None, rim: GOLD, needle: h(0xf8f4ea) },
            (true, true) => Look { face: (h(0x191612), h(0x0a0907)), ink: h(0xffefc4), hot: h(0xff4a48), lit: Some(h(0xffb850)), rim: (h(0xc49c40), h(0x604814)), needle: h(0xfff6e0) },
        };
        let font = if old { DECO } else { PLAIN };
        let count = if old { 8 } else { 6 };
        let air = dial(86.5, 980.0, 53.0, 30.0, 350.0);
        let alt = dial(199.5, 980.0, 53.0, 0.0, 360.0);
        let nose = dial(312.0, 980.0, 53.0, 0.0, 360.0);
        let hub = if old { h(0x94711f) } else { h(0x0f1012) };
        if self.still {
            let s = Shape::Rect(26.0, 916.0, 347.0, 153.0, 9.0);
            self.p.halo(&s, 0.0, 6.0, ha(0, 0.4));
            let dusk = |c: C| if night { mix(c, h(0), 0.6) } else { c };
            let body = if old { Ink::Wood(dusk(h(0x3c2210)), dusk(h(0x6e4522))) } else { Ink::Down(916.0, 1069.0, dusk(h(0xe0a83c)), dusk(h(0xb07e22))) };
            self.p.fill(&s, body);
            self.p.line(&s, 2.0, Ink::Down(916.0, 1069.0, dusk(h(0xf4f5f6)), dusk(h(0xa0a3a8))));
            self.disc(air, 2.4, &l);
            self.p.line(&Shape::Arc(air.x, air.y, 47.5, air.angle(if old { 0.84 } else { 0.86 }), 350.0), 5.0, l.hot);
            let t = Tint { ink: l.ink, hot: l.hot, red: if old { 0.86 } else { 0.99 } };
            self.with_light(&l, |c| {
                let d = Dial { r: 50.0, ..air };
                c.p.marks(d, marks(count, 4, 8.0, 3.0, 1.5), Tint { hot: l.ink, ..t });
                c.p.numbers(d, 34.0, count, 1, if old { 6.4 } else { 7.2 }, font, t, |i| (i * 20).to_string());
                c.p.text(86.5, 964.0, 4.6, PLAIN, 0, "AIRSPEED", l.ink);
                c.p.text(86.5, 995.5, 4.6, PLAIN, 0, "KNOTS", l.ink);
            });
            self.disc(alt, 2.4, &l);
            self.with_light(&l, |c| {
                let d = Dial { r: 50.0, ..alt };
                let t = Tint { red: 2.0, ..t };
                c.p.marks(d, marks(10, 5, 7.0, 3.5, 1.5), t);
                for i in 1..=10 {
                    let (x, y) = d.at(36.0, i as f32 / 10.0);
                    c.p.text(x, y, 7.6, font, 0, &i.to_string(), l.ink);
                }
                c.p.text(199.5, 964.0, 4.6, PLAIN, 0, "ALT x100 FT", l.ink);
            });
            self.p.fill(&Shape::Rect(181.0, 991.0, 37.0, 12.0, 1.0), h(0x060607));
            self.disc(nose, 2.4, &l);
            if self.look == 0 {
                self.p.text(199.5, 1050.0, 4.6, PLAIN, 0, "NAGASAKI", mix(l.ink, h(0xc09030), 0.45));
            }
        } else {
            let share = self.s.share(20.0, count);
            self.p.needle(air, share, 48.0, 2.4, 9.0, l.needle);
            self.p.hub(air.x, air.y, 6.5, hub);
            let tone = if old { l.ink } else if night { l.ink } else { h(0x141619) };
            if let Some([metres, _, _, heading]) = self.r.flight {
                let feet = (metres * 3.280_84).max(0.0);
                self.p.text(199.5, 997.0, 6.6, PLAIN, 0, &format!("{feet:.0}"), h(0xffffff));
                self.p.needle(alt, feet / 10_000.0 % 1.0, 29.0, 4.0, 7.0, tone);
                self.p.needle(alt, feet / 1000.0 % 1.0, 47.0, 2.2, 10.0, tone);
                self.p.hub(alt.x, alt.y, 6.5, hub);
                // The card turns, the aeroplane stays.
                self.p.lit = l.lit;
                let card = Dial { r: 50.0, from: -heading, to: 360.0 - heading, ..nose };
                self.p.marks(card, marks(12, 6, 6.5, 3.5, 1.3), Tint { ink: l.ink, hot: l.ink, red: 2.0 });
                for (i, name) in ["N", "3", "6", "E", "12", "15", "S", "21", "24", "W", "30", "33"].iter().enumerate() {
                    let (x, y) = card.at(37.0, i as f32 / 12.0);
                    let c = if i % 3 == 0 && !old { h(0xf0502c) } else { l.ink };
                    self.p.text(x, y, 6.4, PLAIN, 0, name, c);
                }
                self.p.lit = None;
            }
            self.p.plane(312.0, 980.0, 36.0, if old { l.ink } else { h(0xf0502c) });
            let ink = if old || night { h(0xfff2d8) } else { h(0x22201a) };
            if let Some((share, text)) = &self.s.fuel {
                self.p.pump(43.0, 1050.0, 8.5, ink, if old { h(0x4a2c16) } else { h(0xb88628) });
                self.p.bar(51.5, 1047.2, 56.0, 5.6, *share, ink, ha(0x201c14, 0.4));
                self.p.text(113.0, 1050.0, 6.0, PLAIN, -1, text, ink);
            }
            self.p.text(265.0, 1050.0, 6.0, PLAIN, -1, "RPM", ink);
            self.p.bar(284.0, 1047.2, 74.0, 5.6, self.s.revs, if old { h(0xe8a040) } else { h(0x3cb8c8) }, ha(0x201c14, 0.4));
        }
        self.pill(199.5, 1086.0, 140.0, 22.0);
    }

    /// A glass cockpit: horizon, speed and altitude tapes, heading below.
    fn flight(&mut self) {
        let colour = self.look == 1;
        let tint = if colour { h(0x52f0d0) } else { h(0xffe14a) };
        let ink = if colour { h(0xe4e8ec) } else { h(0xe8cc48) };
        let [metres, pitch, bank, heading] = self.r.flight.unwrap_or([0.0; 4]);
        let feet = metres * 3.280_84;
        if self.still {
            let s = Shape::Rect(41.5, 907.0, 316.0, 173.0, 9.0);
            self.p.halo(&s, 0.0, 5.0, ha(0, 0.4));
            self.p.fill(&s, Ink::Down(907.0, 1080.0, h(0x2c2f32), h(0x17191b)));
            self.p.line(&s, 1.0, Ink::Down(907.0, 1080.0, h(0x777c81), h(0x33363a)));
            self.p.fill(&Shape::Rect(48.0, 914.5, 303.0, 159.5, 3.0), if colour { h(0x06090d) } else { h(0x030602) });
            self.p.text(199.5, 911.0, 3.4, PLAIN, 0, ["BOTTCHER", "BUCKINGHAM"][self.look], mix(ink, h(0), 0.35));
            let pane = if colour { h(0x171b21) } else { h(0x10140d) };
            self.p.fill(&Shape::Rect(55.5, 920.5, 47.0, 121.5, 2.0), pane);
            self.p.fill(&Shape::Rect(293.0, 920.5, 52.0, 121.5, 2.0), pane);
            self.p.text(79.0, 1052.0, 5.0, PLAIN, 0, "KNOTS", ink);
            self.p.text(318.5, 1052.0, 5.0, PLAIN, 0, "FEET", ink);
            self.p.text(263.0, 1064.5, 5.4, PLAIN, -1, "N1", ink);
        } else {
            // The horizon.
            let view = [130.0, 920.5, 270.0, 1042.5];
            self.p.clip = Some(view);
            let (s, c) = bank.to_radians().sin_cos();
            let (cx, cy) = (200.0, 995.0);
            let off = pitch.clamp(-60.0, 60.0) * 2.0;
            // From the horizon's own axes (right, up) to the screen.
            let at = |x: f32, y: f32| (cx + x * c - (y - off) * s, cy - x * s - (y - off) * c);
            if colour {
                self.p.fill(&Shape::Rect(130.0, 920.5, 140.0, 122.0, 0.0), Ink::Down(920.0, 1042.0, h(0x2b74c0), h(0x86bdea)));
                let ground = [at(-400.0, 0.0), at(400.0, 0.0), at(400.0, -600.0), at(-400.0, -600.0)];
                self.p.fill(&Shape::Poly(ground.to_vec(), 0.0), h(0x6b4526));
            }
            let (a, b, e, g) = (at(-70.0, 0.0), at(-18.0, 0.0), at(18.0, 0.0), at(70.0, 0.0));
            let line = if colour { h(0xffffff) } else { tint };
            if colour {
                let (a, b) = (at(-200.0, 0.0), at(200.0, 0.0));
                self.p.line(&Shape::Seg(a.0, a.1, b.0, b.1), 1.2, line);
            } else {
                self.p.line(&Shape::Seg(a.0, a.1, b.0, b.1), 1.3, line);
                self.p.line(&Shape::Seg(e.0, e.1, g.0, g.1), 1.3, line);
            }
            self.p.clip = Some([145.0, 950.0, 255.0, 1036.0]);
            for i in -12..=12_i32 {
                if i != 0 {
                    let half = if i % 2 == 0 { 18.0 } else { 10.0 };
                    let (a, b) = (at(-half, i as f32 * 10.0), at(half, i as f32 * 10.0));
                    self.p.line(&Shape::Seg(a.0, a.1, b.0, b.1), 0.9, [line[0], line[1], line[2], 0.8]);
                }
            }
            self.p.clip = Some(view);
            let wings = vec![(169.0, 995.0), (190.0, 995.0), (200.0, 1001.0), (210.0, 995.0), (231.0, 995.0)];
            self.p.halo(&Shape::Path(wings.clone()), 2.4, 2.0, ha(0, 0.3));
            self.p.line(&Shape::Path(wings), 2.4, tint);
            // The two tapes, then the value boxes over them.
            let y0 = 995.5;
            self.p.clip = Some([55.5, 922.0, 102.5, 1041.0]);
            for i in 0..60 {
                let y = y0 - (i as f32 * 20.0 - self.s.speed) * 1.13;
                if (915.0..1048.0).contains(&y) {
                    self.p.line(&Shape::Seg(96.0, y, 102.0, y), 1.1, ink);
                    self.p.text(93.0, y, 5.8, PLAIN, 1, &(i * 20).to_string(), ink);
                }
            }
            self.p.clip = Some([293.0, 922.0, 345.0, 1041.0]);
            let hundred = (feet / 100.0).floor() as i32;
            for i in hundred - 4..=hundred + 5 {
                let y = y0 - (i as f32 * 100.0 - feet) * 0.227;
                self.p.line(&Shape::Seg(293.5, y, 299.5, y), 1.1, ink);
                self.p.text(302.0, y, 5.8, PLAIN, -1, &(i * 100).to_string(), ink);
            }
            self.p.clip = None;
            for (x, w, text) in [(53.5, 48.0, self.s.figures()), (293.5, 53.0, format!("{feet:.0}"))] {
                let s = Shape::Rect(x, 985.5, w, 20.0, 2.5);
                self.p.fill(&s, h(0x050505));
                self.p.line(&s, 1.2, tint);
                self.p.text(x + w / 2.0, 995.5, 10.0, PLAIN, 0, &text, if colour { h(0xffffff) } else { tint });
            }
            // The heading.
            self.p.clip = Some([138.0, 1043.0, 262.0, 1068.0]);
            let ten = (heading / 10.0).floor() as i32;
            for i in ten - 4..=ten + 5 {
                let x = 200.0 + (i as f32 * 10.0 - heading) * 1.74;
                let big = i.rem_euclid(3) == 0;
                self.p.line(&Shape::Seg(x, 1048.5, x, if big { 1054.0 } else { 1052.0 }), 1.0, ink);
                if big {
                    let (name, c) = match i.rem_euclid(36) {
                        0 => ("N".to_string(), tint),
                        9 => ("E".to_string(), tint),
                        18 => ("S".to_string(), tint),
                        27 => ("W".to_string(), tint),
                        n => (n.to_string(), ink),
                    };
                    self.p.text(x, 1060.5, 5.8, PLAIN, 0, &name, c);
                }
            }
            self.p.clip = None;
            self.p.fill(&Shape::Poly(vec![(196.5, 1043.5), (203.5, 1043.5), (200.0, 1048.5)], 0.0), tint);
            if let Some((share, text)) = &self.s.fuel {
                self.p.pump(60.0, 1064.5, 7.5, ink, h(0x08090a));
                self.p.bar(67.5, 1062.3, 30.0, 4.6, *share, ink, h(0x33363a));
                self.p.text(102.0, 1064.5, 5.4, PLAIN, -1, text, ink);
            }
            self.p.bar(276.0, 1062.3, 67.0, 4.6, self.s.revs, tint, h(0x33363a));
        }
        self.pill(199.5, 1095.0, 138.0, 21.0);
    }

    /// Three tiles under a long rev bar.
    fn tiles(&mut self) {
        let orange = h(0xff9a2e);
        let n = self.s.n;
        // With no level to list, the two other tiles move to the middle.
        let left_tile = self.s.fuel.is_some() || self.r.nitro.is_some();
        let dx = if self.full && !left_tile { -66.5 } else { 0.0 };
        if self.full {
            self.turbo_box(1076.0, 166.0, 54.0, 76.0, 0, orange);
        }
        if self.still {
            if self.full {
                let s = Shape::Rect(1134.5, 64.0, 429.5, 194.0, 22.0);
                self.p.fill(&s, Ink::Down(64.0, 258.0, h(0x121417), h(0x08090a)));
                self.p.line(&s, 1.1, Ink::Down(64.0, 258.0, h(0x6c7176), h(0x2c2f33)));
                for i in (0..=n).step_by(every(n, 10)) {
                    let share = i as f32 / n as f32;
                    let c = if share >= self.s.red { RED } else { h(0xe8eaec) };
                    self.p.text(1160.0 + 377.0 * share, 103.5, 7.6, PLAIN, 0, &i.to_string(), c);
                }
                self.p.text(1543.0, 116.5, 5.0, PLAIN, 1, "PROGEN", h(0x9aa0a6));
            }
            for (x, shown) in [(1155.0, self.full && left_tile), (1288.0 + dx, true), (1420.5 + dx, self.full)] {
                if shown {
                    let s = Shape::Rect(x, 124.0, 123.0, 89.0, 6.0);
                    self.p.fill(&s, Ink::Down(124.0, 213.0, h(0x1d2023), h(0x15171a)));
                    if !self.full {
                        self.p.line(&s, 1.0, h(0x4a4e53));
                    }
                }
            }
            self.p.text(1349.5 + dx, 195.0, 7.6, PLAIN, 0, self.s.unit, h(0xb0b5ba));
            if self.full {
                self.p.text(1482.0 + dx, 198.0, 6.2, PLAIN, 0, "GEAR", h(0xb0b5ba));
            }
        } else {
            self.p.text(1349.5 + dx, 160.0, 29.0, BOLD, 0, &self.s.figures(), h(0xffffff));
            if self.full {
                self.p.text(1482.0 + dx, 163.0, 30.0, BOLD, 0, &gear_name(self.r.gear), orange);
                self.levels(1166.0, 1268.0, 141.0, 28.0, orange, orange);
            }
        }
        if self.full {
            for i in 0..54 {
                let t = (i as f32 + 0.5) / 54.0;
                let on = t <= self.s.revs;
                if on != self.still {
                    let c = match (on, t >= self.s.red) {
                        (true, false) => orange,
                        (true, _) => h(0xff4a30),
                        (_, true) => h(0x4a1a1a),
                        _ => h(0x2b2e32),
                    };
                    self.p.fill(&Shape::Rect(1157.0 + i as f32 * 7.13, 79.0, 5.3, 15.0, 0.8), c);
                }
            }
            self.lamp_row(1349.5, 26.2, 234.0, 13.5, ha(0xc8ced8, 0.2));
        }
    }

    /// Two bent lines that fill with light around the figures.
    fn angles(&mut self) {
        let blue = (h(0x8ad0ff), h(0x3f86b8));
        let n = self.s.n;
        let (step, count) = (if self.r.mph { 25 } else { 40 }, 6);
        let left = [(240.0, 505.5), (139.5, 471.0), (139.5, 413.0), (240.0, 385.5)];
        let right = [(399.0, 505.5), (497.5, 471.0), (497.5, 411.0), (399.0, 385.5)];
        // The line's part between two shares of its length.
        let part = |p: &[(f32, f32); 4], from: f32, to: f32| {
            let total: f32 = p.windows(2).map(|s| (s[1].0 - s[0].0).hypot(s[1].1 - s[0].1)).sum();
            let at = |share: f32| {
                let mut left = share.clamp(0.0, 1.0) * total;
                for s in p.windows(2) {
                    let len = (s[1].0 - s[0].0).hypot(s[1].1 - s[0].1);
                    if left <= len {
                        let t = left / len;
                        return (s[0].0 + (s[1].0 - s[0].0) * t, s[0].1 + (s[1].1 - s[0].1) * t);
                    }
                    left -= len;
                }
                p[3]
            };
            let mut out = vec![at(from)];
            let mut along = 0.0;
            for s in p.windows(2) {
                along += (s[1].0 - s[0].0).hypot(s[1].1 - s[0].1) / total;
                if along > from && along < to {
                    out.push(s[1]);
                }
            }
            out.push(at(to));
            out
        };
        let grey = h(0xb8bec4);
        if self.full {
            self.turbo_box(35.5, 461.0, 73.0, 67.0, 1, blue.0);
        }
        if self.still {
            let s = if self.full { Shape::Rect(112.5, 356.5, 411.0, 186.5, 20.0) } else { Shape::Rect(120.0, 373.0, 152.0, 145.0, 18.0) };
            self.p.fill(&s, Ink::Down(357.0, 543.0, h(0x12151a), h(0x08090b)));
            self.p.line(&s, 1.1, Ink::Down(357.0, 543.0, h(0x7a7f85), h(0x2e3136)));
            let track = h(0x2c2f35);
            self.p.line(&Shape::Path(part(&left, 0.0, 1.0)), 6.0, track);
            self.p.text(230.5, 464.5, 7.2, PLAIN, 0, self.s.unit, grey);
            // The numbers follow the line, a little inside it.
            let inside = |p: &[(f32, f32); 4], share: f32, side: f32| {
                let q = part(p, 0.0, share);
                let (x, y) = q[q.len() - 1];
                let turn = ((share - 0.5) * 2.0).clamp(-1.0, 1.0);
                (x + side * (18.0 - 12.0 * turn.abs()), y + 18.0 * turn.signum() * turn.abs().powf(0.7))
            };
            for i in 0..=count {
                let (x, y) = inside(&left, i as f32 / count as f32, 1.0);
                self.p.text(x, y, 6.6, PLAIN, 0, &(i * step).to_string(), h(0xe6e9ec));
            }
            if self.full {
                self.p.line(&Shape::Path(part(&right, 0.0, 1.0)), 6.0, track);
                self.p.line(&Shape::Path(part(&right, self.s.red, 1.0)), 6.0, h(0xff3a34));
                for i in (0..=n).step_by(every(n, 8)) {
                    let (x, y) = inside(&right, i as f32 / n as f32, -1.0);
                    self.p.text(x, y, 6.6, PLAIN, 0, &i.to_string(), h(0xe6e9ec));
                }
                self.p.text(408.0, 464.5, 7.0, PLAIN, 0, "x1000 rpm", grey);
                self.p.text(318.5, 375.0, 4.6, PLAIN, 0, "BENEFACTOR", h(0x868c92));
            }
        } else {
            let mut fill = |p: &[(f32, f32); 4], share: f32| {
                let q = part(p, 0.0, share);
                let end = q[q.len() - 1];
                let s = Shape::Path(q);
                self.p.halo(&s, 6.0, 4.0, [blue.0[0], blue.0[1], blue.0[2], 0.16]);
                self.p.line(&s, 6.0, Ink::Down(410.0, 506.0, blue.0, blue.1));
                self.p.fill(&Shape::Disc(end.0, end.1, 5.0), h(0xd6f0ff));
            };
            fill(&left, self.s.share(step as f32, count));
            if self.full {
                fill(&right, self.s.revs);
            }
            self.p.text(230.5, 441.5, 22.0, PLAIN, 0, &self.s.figures(), h(0xffffff));
            if self.full {
                self.p.text(408.0, 441.5, 22.0, PLAIN, 0, &gear_name(self.r.gear), h(0xffffff));
                self.levels(284.0, 353.0, 403.5, 30.5, h(0xffffff), h(0x62b8f0));
            }
        }
        if self.full {
            self.lamp_row(318.0, 25.0, 521.5, 13.5, ha(0xc8ced8, 0.2));
        }
    }

    /// A bare electric screen: the speed, and little else.
    fn slim(&mut self) {
        let blue = h(0x58a8ff);
        let (white, grey) = (h(0xffffff), h(0x9aa0a7));
        if self.full {
            self.turbo_box(555.5, 456.0, 39.0, 77.0, 2, h(0x7cc4ff));
        }
        if self.still {
            let s = if self.full { Shape::Rect(604.5, 350.5, 439.0, 199.5, 22.0) } else { Shape::Rect(738.0, 386.0, 172.0, 116.0, 18.0) };
            self.p.fill(&s, Ink::Down(350.0, 550.0, h(0x13161b), h(0x08090b)));
            self.p.line(&s, 1.1, Ink::Down(350.0, 550.0, h(0x7a7f85), h(0x2e3136)));
            self.p.text(824.0, 470.0, 9.0, PLAIN, 0, self.s.unit, h(0xb8bec4));
            if self.full {
                for x in [738.0, 910.0] {
                    self.p.line(&Shape::Seg(x, 387.0, x, 510.0), 1.0, h(0x2a2d32));
                }
                self.p.text(824.0, 370.0, 5.0, PLAIN, 0, "COIL", h(0x868c92));
            }
        } else {
            self.p.text(824.0, 426.0, 40.0, BOLD, 0, &self.s.figures(), white);
            self.p.bar(757.0, 490.0, 134.0, 5.0, if self.full { self.s.revs } else { self.s.share(50.0, 6) }, blue, h(0x2c2f35));
            if self.full {
                let forward = match self.r.gear {
                    Some(g) if g > 0 => gear_name(Some(g)),
                    _ => "D".into(),
                };
                let on = self.r.gear.map(|g| match g {
                    0 => 0,
                    g if g < 0 => 1,
                    _ => 2,
                });
                for (i, name) in ["R", "N", &forward].into_iter().enumerate() {
                    let (size, c) = if on == Some(i) { (14.0, white) } else { (11.0, h(0x6e747b)) };
                    self.p.text(652.0 + 25.0 * i as f32, 401.0, size, PLAIN, 0, name, c);
                }
                if let Some((share, text)) = &self.s.fuel {
                    if self.r.gear == Some(DRIVE) {
                        self.p.bolt(638.0, 441.0, 12.0, white);
                        self.p.text(723.0, 441.0, 7.6, PLAIN, 1, &format!("{:.0}%", share * 100.0), white);
                    } else {
                        self.p.pump(638.0, 441.0, 10.0, white, h(0x101317));
                        self.p.text(723.0, 441.0, 7.6, PLAIN, 1, text, white);
                    }
                    self.p.bar(631.0, 452.0, 92.0, 5.5, *share, blue, h(0x2c2f35));
                }
                let mut y = 408.0;
                if let Some(nitro) = self.r.nitro {
                    self.p.text(925.0, y, 7.0, PLAIN, -1, "NITRO", grey);
                    self.p.text(1017.0, y, 7.2, PLAIN, 1, &format!("{:.0}%", nitro * 100.0), white);
                    self.p.bar(925.0, y + 9.0, 92.0, 5.0, nitro, blue, h(0x2c2f35));
                    y += 33.0;
                }
                if let Some(engine) = self.r.engine {
                    self.p.text(925.0, y, 7.0, PLAIN, -1, "ENGINE", grey);
                    self.p.text(1017.0, y, 7.2, PLAIN, 1, &format!("{:.0}%", engine * 100.0), white);
                }
            }
        }
        if self.full {
            self.lamp_row(824.0, 26.8, 527.0, 14.0, ha(0xc8ced8, 0.2));
        }
    }

    /// Two fans of light on a green screen.
    fn fans(&mut self) {
        let (green, amber) = (h(0x74ffc8), h(0xffc44a));
        let ghost = ha(0x74ffc8, 0.11);
        let blades = 27;
        let speed = self.s.share(1.0, if self.r.mph { 130 } else { 200 });
        self.turbo_box(1076.0, 460.5, 43.0, 72.0, 3, green);
        if self.still {
            self.screen(
                [(1152.0, 361.0), (1542.0, 361.0), (1565.0, 540.0), (1131.0, 540.0)],
                [(1165.0, 372.0), (1528.0, 372.0), (1549.0, 529.0), (1145.0, 529.0)],
                green,
            );
            self.p.text(1347.0, 366.5, 4.2, PLAIN, 0, "DECLASSE", ha(0x74ffc8, 0.65));
            self.p.lit = Some(green);
            self.p.text(1257.0, 502.0, 7.0, PLAIN, 0, self.s.unit, green);
            self.p.lit = Some(amber);
            self.p.text(1347.0, 389.0, 6.6, PLAIN, 0, "GEAR", amber);
            self.p.text(1435.0, 498.0, 6.8, PLAIN, 0, "x100 rpm", amber);
            self.p.lit = None;
        }
        for (side, level, x) in [(1.0, speed, 1270.0), (-1.0, self.s.revs, 1424.0)] {
            for i in 0..blades {
                let t = i as f32 / (blades - 1) as f32;
                let on = t <= level && level > 0.005;
                if on == self.still {
                    continue;
                }
                let (s, c) = ((-90.0 + 82.0 * t) * side).to_radians().sin_cos();
                // The fan is a little taller than it is wide.
                let (inner, outer) = (56.0 + 5.0 * t, 92.0 + 12.0 * t);
                let blade = Shape::Path(vec![(x + s * inner, 491.0 - c * inner), (x + s * outer, 491.0 - c * outer)]);
                let tone = match t {
                    t if t > 0.9 && side < 0.0 => h(0xff4a38),
                    t if t > 0.68 => amber,
                    _ => green,
                };
                if on {
                    self.p.line(&blade, 4.6, tone);
                } else {
                    self.p.line(&blade, 4.0, mix(h(0x060806), tone, 0.15));
                }
            }
        }
        if !self.still {
            self.p.lit = Some(green);
            self.p.segments(1225.0, 455.5, 18.0, 33.0, 23.5, 3, &self.s.figures(), green, ghost);
            self.p.lit = Some(amber);
            let dim = ha(0xffc44a, 0.1);
            self.p.segments(1337.5, 404.0, 19.0, 35.0, 24.0, 1, &gear_name(self.r.gear), amber, dim);
            let revs = self.r.rpm.map(|r| format!("{:.0}", r / 100.0)).unwrap_or_default();
            self.p.segments(1399.0, 457.0, 14.0, 26.5, 17.0, 3, &revs, amber, dim);
            if let Some(nitro) = self.r.nitro {
                self.p.text(1178.0, 389.0, 6.8, PLAIN, -1, &format!("NITRO {:.0}%", nitro * 100.0), amber);
            }
            if let Some((share, text)) = &self.s.fuel {
                self.p.text(1163.0, 514.0, 6.8, PLAIN, -1, "FUEL", amber);
                self.p.blocks(1194.0, 508.0, 76.0, 12.0, 12, *share, green, ghost);
                self.p.lit = Some(green);
                self.p.text(1313.0, 514.0, 7.0, PLAIN, 0, text, green);
            }
            self.p.lit = None;
        }
        self.lamp_row(1443.0, 34.0, 514.0, 14.5, ha(0xc8ced8, 0.17));
    }

    /// A large dial with a small one in each corner of a metal panel.
    fn board(&mut self) {
        let night = self.night();
        let l = if night {
            Look { face: (h(0x3a2f1a), h(0x171208)), ink: h(0xffe09a), hot: h(0xff4438), lit: Some(h(0xffae3c)), rim: (h(0xd4d6da), h(0x6c7076)), needle: h(0xff3a24) }
        } else {
            Look { face: (h(0xf0e6cc), h(0xcdbf9c)), ink: h(0x33291a), hot: h(0xcc2c22), lit: None, rim: SILVER, needle: h(0xd8321e) }
        };
        let small = Look { face: if night { (h(0x2a2212), h(0x0e0b05)) } else { l.face }, ..l };
        let d = dial(1360.0, 740.0, 101.5, -120.0, 120.0);
        let step = if self.r.mph { 25 } else { 40 };
        if self.full {
            self.turbo_box(1076.0, 773.0, 74.0, 54.0, 4, if night { l.ink } else { h(0xffe09a) });
        }
        if self.still {
            if self.full {
                let s = Shape::Rect(1158.5, 627.0, 403.0, 227.0, 10.0);
                self.p.halo(&s, 0.0, 6.0, ha(0, 0.4));
                let (a, b) = if night { (h(0x3f4246), h(0x54575b)) } else { (h(0x85888c), h(0x9da0a4)) };
                self.p.fill(&s, Ink::Brushed(a, b));
                self.p.line(&s, 2.2, Ink::Down(627.0, 854.0, h(0xf0f2f4), h(0x8a8e93)));
            }
            self.disc(d, 5.5, &l);
            self.p.fill(&Shape::Disc(d.x, d.y, 96.0), Ink::Brushed(l.face.0, mix(l.face.0, l.face.1, 0.55)));
            let t = Tint { ink: l.ink, hot: l.ink, red: 2.0 };
            self.with_light(&l, |c| {
                let inner = Dial { r: 94.0, ..d };
                c.p.marks(inner, marks(10, 5, 15.0, 8.0, 2.6), t);
                c.p.numbers(inner, 66.0, 5, 1, 12.0, PLAIN, t, |i| (i * step).to_string());
                c.p.text(1360.0, 701.0, 7.4, PLAIN, 0, c.s.unit, l.ink);
                c.p.text(1360.0, 714.5, 5.8, PLAIN, 0, "VAPID", mix(l.ink, l.face.0, 0.4));
                c.p.text(1360.0, 802.5, 5.2, PLAIN, 0, "1932", mix(l.ink, l.face.0, 0.4));
            });
            let lcd = Shape::Rect(1327.0, 768.0, 66.0, 26.0, 3.0);
            self.p.fill(&lcd, h(0x060504));
            self.p.line(&lcd, 0.8, h(0x4a4438));
        }
        if self.full {
            let revs = self.s.n.to_string();
            // Two dials a side; one alone stands in the middle.
            let (fuel, nitro) = (self.s.fuel.is_some(), self.r.nitro.is_some());
            let top = |pair: bool| if pair { 671.0 } else { 740.0 };
            let low = |pair: bool| if pair { 808.0 } else { 740.0 };
            if let Some((share, text)) = self.s.fuel.clone() {
                let y = top(self.r.engine.is_some());
                self.small_dial(1204.0, y, 31.0, &small, ("E", "F"), None, share, true, false);
                if !self.still {
                    self.p.text(1204.0, y + 43.5, 7.0, PLAIN, 0, &text, if night { l.ink } else { h(0x1c1d1f) });
                }
            }
            if self.r.rpm.is_some() {
                self.small_dial(1516.0, top(nitro), 31.0, &small, ("0", &revs), Some("RPM"), self.s.revs, false, true);
            }
            if let Some(engine) = self.r.engine {
                self.small_dial(1204.0, low(fuel), 31.0, &small, ("0", "1"), Some("ENGINE"), engine, true, false);
            }
            if let Some(nitro) = self.r.nitro {
                self.small_dial(1516.0, low(self.r.rpm.is_some()), 31.0, &small, ("0", "1"), Some("NITRO"), nitro, false, true);
            }
        }
        if !self.still {
            let gear = if self.full { gear_name(self.r.gear) } else { String::new() };
            let x = if gear.is_empty() { 1360.0 } else { 1350.0 };
            self.p.text(x, 781.0, 13.0, PLAIN, 0, &self.s.figures(), h(0xffffff));
            self.p.text(1382.0, 781.0, 13.0, PLAIN, 0, &gear, h(0xff9a30));
            self.p.needle(d, self.s.share(step as f32, 5), 86.0, 3.0, 16.0, l.needle);
            self.p.hub(d.x, d.y, 10.5, h(0x8a8d92));
            self.p.fill(&Shape::Disc(d.x, d.y, 6.5), h(0x17181a));
        }
        if self.full {
            self.pill(1360.0, 869.5, 176.0, 26.0);
        }
    }

    fn all(&mut self, kind: Kind) {
        match kind {
            Kind::Ring => self.ring(),
            Kind::Arch => self.arch(),
            Kind::Triple => self.triple(),
            Kind::Twin => self.twin(),
            Kind::Ribbon => self.ribbon(),
            Kind::Chart => self.chart(),
            Kind::Curve => self.curve(),
            Kind::Bike => self.bike(),
            Kind::Amber => self.amber(),
            Kind::Boat => self.boat(),
            Kind::Plane => self.plane(),
            Kind::Flight => self.flight(),
            Kind::Electric => self.electric(),
            Kind::Tiles => self.tiles(),
            Kind::Angles => self.angles(),
            Kind::Slim => self.slim(),
            Kind::Fans => self.fans(),
            Kind::Board => self.board(),
        }
    }
}

const GOLD: (C, C) = (h(0xe8c466), h(0x8a6a22));

/// A painted card: its pixels and where it goes on a 1080-line screen whose
/// middle is at 0 and whose dashboards stand on the line 0.
#[derive(Clone)]
pub(crate) struct Painted {
    pub pixels: Arc<Vec<u8>>,
    pub size: (u32, u32),
    pub left: f32,
    pub top: f32,
}

/// Everything that decides how the still parts look.
#[derive(Clone, Copy, PartialEq)]
struct Still {
    card: usize,
    full: bool,
    scale: f32,
    mph: bool,
    night: bool,
    revs: u32,
    has: [bool; 4],
    lamps: [Option<bool>; 5],
}

/// Keeps the current card's still parts and last picture.
#[derive(Default)]
pub(crate) struct Board {
    still: Option<(Still, Pic)>,
    last: Option<(Reading, Painted)>,
}

/// A reading without the changes too small to be seen, so that a parked
/// vehicle's card is not painted again and again.
fn settled(r: &Reading) -> Reading {
    let to = |v: f32, step: f32| (v / step).round() * step;
    Reading {
        kmh: to(r.kmh, 0.1),
        rpm: r.rpm.map(|v| to(v, 10.0)),
        fuel: r.fuel.map(|(a, b)| (to(a, b.max(1.0) / 400.0), b)),
        nitro: r.nitro.map(|v| to(v, 0.005)),
        boost: r.boost.map(|v| to(v, 0.01)),
        engine: r.engine.map(|v| to(v, 0.01)),
        flight: r.flight.map(|f| std::array::from_fn(|i| to(f[i], [0.1, 0.1, 0.2, 0.2][i]))),
        ..*r
    }
}

impl Board {
    /// `card` for `r`, `scale` pixels a unit of a 1080-line screen. With
    /// `full` off, the cards that can show the speed alone.
    pub fn paint(&mut self, card: usize, full: bool, r: &Reading, scale: f32) -> Option<Painted> {
        let c = CARDS.get(card)?;
        let full = full || !c.basic;
        let (area, middle, size) = c.frame(full);
        let k = size * scale.clamp(0.25, 4.0);
        let r = settled(r);
        let knots = matches!(c.kind, Kind::Boat | Kind::Plane | Kind::Flight);
        let key = Still {
            card,
            full,
            scale: k,
            mph: r.mph,
            night: r.night,
            revs: r.rpm_top.unwrap_or(0.0).max(0.0) as u32,
            has: [r.fuel.is_some(), r.nitro.is_some(), r.boost.is_some(), r.engine.is_some()],
            lamps: r.lamps,
        };
        let same = self.still.as_ref().is_some_and(|s| s.0 == key);
        if same && let Some((_, painted)) = self.last.as_ref().filter(|l| l.0 == r) {
            return Some(painted.clone());
        }
        let pass = |p: &mut Pic, still: bool| {
            Paint { p, r: &r, s: Scale::new(&r, knots), look: c.look, full, still }.all(c.kind);
        };
        if !same {
            let mut pic = Pic::new(area, k);
            pass(&mut pic, true);
            self.still = Some((key, pic));
        }
        let mut pic = self.still.as_ref()?.1.clone();
        pass(&mut pic, false);
        let painted = Painted {
            size: (pic.w, pic.h),
            pixels: Arc::new(pic.px),
            left: (area[0] - middle) * size,
            top: (area[1] - area[3]) * size,
        };
        self.last = Some((r, painted.clone()));
        Some(painted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn driving() -> Reading {
        Reading {
            kmh: 134.0,
            rpm: Some(5200.0),
            rpm_top: Some(7800.0),
            gear: Some(4),
            fuel: Some((45.0, 60.0)),
            nitro: Some(0.45),
            boost: Some(0.6),
            engine: Some(0.97),
            lamps: [Some(false), Some(true), Some(true), Some(false), Some(true)],
            flight: Some([412.0, 6.0, 14.0, 212.0]),
            ..Reading::default()
        }
    }

    #[test]
    fn night_is_from_half_past_seven_to_half_past_seven() {
        for (hour, minute, night) in [(7, 29, true), (7, 30, false), (12, 0, false), (19, 29, false), (19, 30, true), (23, 59, true), (0, 0, true)] {
            assert_eq!(is_night(hour, minute), night, "{hour}:{minute}");
        }
    }

    #[test]
    fn every_card_is_painted_whatever_is_missing() {
        let odd = Reading { kmh: 900.0, rpm: Some(40_000.0), rpm_top: Some(f32::NAN), gear: Some(-1), fuel: Some((1.0, 0.0)), flight: Some([-20.0, 90.0, 180.0, 359.9]), ..driving() };
        for card in 0..COUNT {
            for full in [true, false] {
                for r in [driving(), Reading::default(), odd, Reading { night: true, mph: true, gear: Some(DRIVE), ..driving() }] {
                    let p = Board::default().paint(card, full, &r, 0.5).expect("a card");
                    assert_eq!(p.pixels.len(), (p.size.0 * p.size.1 * 4) as usize);
                    assert!(p.pixels.chunks_exact(4).filter(|p| p[3] > 200).count() > 1000, "{} is empty", STYLES[FIRST + card]);
                }
            }
        }
        assert!(Board::default().paint(COUNT, true, &driving(), 1.0).is_none());
    }

    #[test]
    fn a_still_reading_is_not_painted_again_and_the_kept_parts_change_nothing() {
        let mut board = Board::default();
        for card in [0, 8, 20, 29] {
            let a = board.paint(card, true, &driving(), 0.5).unwrap();
            let b = board.paint(card, true, &Reading { kmh: 134.01, ..driving() }, 0.5).unwrap();
            assert!(Arc::ptr_eq(&a.pixels, &b.pixels));
            board.paint(card, true, &Reading { kmh: 20.0, ..driving() }, 0.5);
            let c = board.paint(card, true, &driving(), 0.5).unwrap();
            assert!(!Arc::ptr_eq(&a.pixels, &c.pixels) && a.pixels == c.pixels);
        }
    }

    #[test]
    fn what_is_not_there_is_not_drawn_and_basic_is_smaller() {
        let mut board = Board::default();
        for card in 0..COUNT {
            let all = board.paint(card, true, &driving(), 0.5).unwrap();
            let less = board.paint(card, false, &driving(), 0.5).unwrap();
            assert_eq!(all.size == less.size, always_full(card), "{}", STYLES[FIRST + card]);
        }
    }
}
