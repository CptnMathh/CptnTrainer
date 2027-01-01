// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The drawing kit of the illustrated dashboards ([`crate::gauges`]): a small
//! CPU painter for shapes, a stroke alphabet, seven-segment digits, warning
//! lamps and dial furniture. Everything is drawn from distances, so edges are
//! smooth at any size and no picture or font file is needed.

/// Straight red, green, blue (0-255) and opacity (0-1).
pub(crate) type C = [f32; 4];

pub(crate) const fn h(rgb: u32) -> C {
    [(rgb >> 16 & 255) as f32, (rgb >> 8 & 255) as f32, (rgb & 255) as f32, 1.0]
}

pub(crate) const fn ha(rgb: u32, a: f32) -> C {
    let c = h(rgb);
    [c[0], c[1], c[2], a]
}

pub(crate) fn mix(a: C, b: C, t: f32) -> C {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// What a shape is filled with.
#[derive(Clone, Copy)]
pub(crate) enum Ink {
    Flat(C),
    /// From the first colour at `y0` to the second at `y1`.
    Down(f32, f32, C, C),
    /// From the centre's colour to the one at the radius.
    Round(f32, f32, f32, C, C),
    /// Grain between two browns.
    Wood(C, C),
    /// Woven diagonal strands.
    Carbon,
    /// Fine horizontal brushing between two colours.
    Brushed(C, C),
    /// A dark disc with two soft sheens, as on a turned metal plate.
    Sheen(f32, f32, C, C),
}

impl From<C> for Ink {
    fn from(c: C) -> Ink {
        Ink::Flat(c)
    }
}

fn hash(x: i32, y: i32) -> f32 {
    let n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u32;
    let n = (n ^ n >> 13).wrapping_mul(1_274_126_177);
    ((n ^ n >> 16) & 0xffff) as f32 / 65535.0
}

/// Smooth noise, 0 to 1.
fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(x - i), s(y - j));
    let (i, j) = (i as i32, j as i32);
    let top = hash(i, j) * (1.0 - u) + hash(i + 1, j) * u;
    let low = hash(i, j + 1) * (1.0 - u) + hash(i + 1, j + 1) * u;
    top * (1.0 - v) + low * v
}

impl Ink {
    fn at(&self, x: f32, y: f32) -> C {
        match *self {
            Ink::Flat(c) => c,
            Ink::Down(y0, y1, a, b) => mix(a, b, (y - y0) / (y1 - y0)),
            Ink::Round(cx, cy, r, a, b) => {
                let t = (x - cx).hypot(y - cy) / r;
                mix(a, b, t * t)
            }
            Ink::Wood(a, b) => {
                let bend = noise(x * 0.018, y * 0.07) * 9.0;
                let ring = ((y + bend) * 0.9).sin() * 0.5 + 0.5;
                mix(a, b, ring * 0.45 + noise(x * 0.05, y * 1.6) * 0.55)
            }
            Ink::Carbon => {
                let t = ((x + y) * 0.9).sin() * 0.5 + 0.5;
                mix(h(0x0b0b0c), h(0x232326), t * t)
            }
            Ink::Brushed(a, b) => mix(a, b, noise(x * 0.06, y * 1.9)),
            Ink::Sheen(cx, cy, a, b) => {
                let t = ((x - cx).atan2(y - cy) * 2.0 + 0.9).cos().max(0.0);
                mix(a, b, t * t)
            }
        }
    }
}

/// A shape, in the card's units. Angles are degrees, 0 up, clockwise.
#[derive(Clone)]
pub(crate) enum Shape {
    /// Left, top, width, height, corner radius.
    Rect(f32, f32, f32, f32, f32),
    Disc(f32, f32, f32),
    /// Centre, radius, from, to: a line, only ever stroked.
    Arc(f32, f32, f32, f32, f32),
    /// A straight line with square ends, only ever stroked.
    Seg(f32, f32, f32, f32),
    /// Joined lines with round ends, only ever stroked.
    Path(Vec<(f32, f32)>),
    /// A closed outline and how much its corners are rounded outwards.
    Poly(Vec<(f32, f32)>, f32),
}

fn to_segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (x - a.0 - dx * t, y - a.1 - dy * t)
}

impl Shape {
    /// The distance to the edge (negative inside); for the line shapes, to
    /// the edge of a line `w` wide.
    fn distance(&self, x: f32, y: f32, w: f32) -> f32 {
        match self {
            Shape::Rect(l, t, ww, hh, r) => {
                let qx = (x - l - ww / 2.0).abs() - ww / 2.0 + r;
                let qy = (y - t - hh / 2.0).abs() - hh / 2.0 + r;
                qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
            }
            Shape::Disc(cx, cy, r) => (x - cx).hypot(y - cy) - r,
            Shape::Arc(cx, cy, r, a0, a1) => {
                let (dx, dy) = (x - cx, y - cy);
                let middle = (a0 + a1) / 2.0;
                let mut off = dx.atan2(-dy).to_degrees() - middle;
                off -= (off / 360.0).round() * 360.0;
                let along = (off.abs() - (a1 - a0).abs() / 2.0).to_radians() * r;
                ((dx.hypot(dy) - r).abs() - w / 2.0).max(along)
            }
            Shape::Seg(x0, y0, x1, y1) => {
                let (dx, dy) = (x1 - x0, y1 - y0);
                let len = dx.hypot(dy).max(1e-6);
                let (px, py) = (x - (x0 + x1) / 2.0, y - (y0 + y1) / 2.0);
                let along = ((px * dx + py * dy) / len).abs() - len / 2.0;
                (((px * dy - py * dx) / len).abs() - w / 2.0).max(along)
            }
            Shape::Path(p) => {
                let d = p.windows(2).map(|s| {
                    let (dx, dy) = to_segment(x, y, s[0], s[1]);
                    dx * dx + dy * dy
                });
                d.fold(f32::MAX, f32::min).sqrt() - w / 2.0
            }
            Shape::Poly(p, r) => {
                let (mut d, mut inside) = (f32::MAX, false);
                for i in 0..p.len() {
                    let (a, b) = (p[i], p[(i + 1) % p.len()]);
                    let (dx, dy) = to_segment(x, y, a, b);
                    d = d.min(dx * dx + dy * dy);
                    if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                        inside = !inside;
                    }
                }
                if inside { -d.sqrt() - r } else { d.sqrt() - r }
            }
        }
    }

    fn bounds(&self) -> [f32; 4] {
        match self {
            Shape::Rect(l, t, w, h, _) => [*l, *t, l + w, t + h],
            Shape::Disc(cx, cy, r) => [cx - r, cy - r, cx + r, cy + r],
            Shape::Arc(cx, cy, r, a0, a1) => {
                // Both ends, and the quarter turns in between.
                let (a0, a1) = (a0.min(*a1), a0.max(*a1));
                let quarters = (0..).map(|i| ((a0 / 90.0).ceil() + i as f32) * 90.0).take_while(|a| *a < a1);
                [a0, a1].into_iter().chain(quarters).fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, a| {
                    let (s, c) = a.to_radians().sin_cos();
                    let (x, y) = (cx + r * s, cy - r * c);
                    [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
                })
            }
            Shape::Seg(a, b, c, d) => [a.min(*c), b.min(*d), a.max(*c), b.max(*d)],
            Shape::Path(p) | Shape::Poly(p, _) => p.iter().fold(
                [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
                |b, q| [b[0].min(q.0), b[1].min(q.1), b[2].max(q.0), b[3].max(q.1)],
            ),
        }
    }
}

/// How the alphabet is drawn.
#[derive(Clone, Copy)]
pub(crate) struct Font {
    /// Letter width against the plain one.
    pub wide: f32,
    /// Line thickness, as a share of the letters' height.
    pub pen: f32,
    /// How much thicker the upright strokes are than the flat ones.
    pub stress: f32,
    pub slant: f32,
}

pub(crate) const PLAIN: Font = Font { wide: 0.82, pen: 0.125, stress: 1.0, slant: 0.0 };
pub(crate) const BOLD: Font = Font { wide: 0.82, pen: 0.18, stress: 1.0, slant: 0.0 };
pub(crate) const WIDE: Font = Font { wide: 1.5, pen: 0.11, stress: 1.0, slant: 0.0 };
pub(crate) const WIDE_SLANT: Font = Font { wide: 1.5, pen: 0.1, stress: 1.0, slant: 0.2 };
pub(crate) const THIN: Font = Font { wide: 1.15, pen: 0.07, stress: 1.0, slant: 0.0 };
pub(crate) const DECO: Font = Font { wide: 0.95, pen: 0.06, stress: 4.6, slant: 0.0 };

/// A character's width and strokes in a 100-high box: `M`ove, `L`ine and
/// `C`ubic, as in an SVG path.
fn glyph(c: char) -> (f32, &'static str) {
    match c {
        '0' | 'O' => (60.0, "M30 0C10 0 0 12 0 32L0 68C0 88 10 100 30 100C50 100 60 88 60 68L60 32C60 12 50 0 30 0"),
        '1' => (32.0, "M0 20L30 0L30 100"),
        '2' => (58.0, "M2 28C2 9 13 0 29 0C46 0 56 10 56 27C56 40 48 50 38 62L2 100L58 100"),
        '3' => (58.0, "M2 20C6 6 15 0 28 0C45 0 55 10 55 25C55 39 45 48 31 48L21 48M31 48C48 48 58 58 58 73C58 90 46 100 28 100C13 100 3 93 0 79"),
        '4' => (62.0, "M46 100L46 0L42 0L0 70L62 70"),
        '5' => (58.0, "M53 0L10 0L6 46C13 39 21 37 30 37C47 37 58 49 58 68C58 88 46 100 28 100C13 100 3 93 0 80"),
        '6' => (60.0, "M44 0L10 48C3 58 0 62 0 70C0 89 12 100 30 100C48 100 60 89 60 70C60 52 48 41 31 41C20 41 10 46 5 56"),
        '7' => (56.0, "M0 0L56 0L18 100"),
        '8' => (60.0, "M30 47C14 47 5 38 5 24C5 9 15 0 30 0C45 0 55 9 55 24C55 38 46 47 30 47C12 47 0 57 0 73C0 90 12 100 30 100C48 100 60 90 60 73C60 57 48 47 30 47"),
        '9' => (60.0, "M16 100L50 52C57 42 60 38 60 30C60 11 48 0 30 0C12 0 0 11 0 30C0 48 12 59 29 59C40 59 50 54 55 44"),
        'A' => (64.0, "M0 100L32 0L64 100M11 66L53 66"),
        'B' => (57.0, "M0 0L0 100L32 100C48 100 57 90 57 74C57 58 48 48 32 48L0 48M32 48C46 48 53 38 53 24C53 9 46 0 30 0L0 0"),
        'C' => (58.0, "M58 26C56 10 46 0 30 0C11 0 0 12 0 32L0 68C0 88 11 100 30 100C46 100 56 90 58 74"),
        'D' => (60.0, "M0 0L0 100L28 100C48 100 60 88 60 66L60 34C60 12 48 0 28 0L0 0"),
        'E' => (50.0, "M50 0L0 0L0 100L50 100M0 48L44 48"),
        'F' => (48.0, "M48 0L0 0L0 100M0 48L43 48"),
        'G' => (60.0, "M58 24C55 9 46 0 30 0C11 0 0 12 0 32L0 68C0 88 11 100 30 100C49 100 60 88 60 70L60 54L34 54"),
        'H' => (60.0, "M0 0L0 100M60 0L60 100M0 48L60 48"),
        'I' => (0.0, "M0 0L0 100"),
        'K' => (58.0, "M0 0L0 100M56 0L0 60M20 40L58 100"),
        'L' => (48.0, "M0 0L0 100L48 100"),
        'M' => (74.0, "M0 100L0 0L37 62L74 0L74 100"),
        'N' => (62.0, "M0 100L0 0L62 100L62 0"),
        'P' => (56.0, "M0 100L0 0L32 0C48 0 56 11 56 28C56 45 48 56 32 56L0 56"),
        'R' => (58.0, "M0 100L0 0L32 0C48 0 56 10 56 26C56 43 48 53 32 53L0 53M30 53L58 100"),
        'S' => (56.0, "M54 20C50 6 42 0 28 0C12 0 2 10 2 25C2 40 12 46 28 49C46 53 56 60 56 75C56 90 45 100 28 100C12 100 3 93 0 79"),
        'T' => (58.0, "M0 0L58 0M29 0L29 100"),
        'U' => (60.0, "M0 0L0 68C0 88 10 100 30 100C50 100 60 88 60 68L60 0"),
        'V' => (62.0, "M0 0L31 100L62 0"),
        'W' => (90.0, "M0 0L22 100L45 20L68 100L90 0"),
        'X' => (60.0, "M0 0L60 100M60 0L0 100"),
        'Y' => (60.0, "M0 0L30 52L60 0M30 52L30 100"),
        'Z' => (56.0, "M0 0L56 0L0 100L56 100"),
        'k' => (44.0, "M0 0L0 100M42 34L0 74M16 60L44 100"),
        'm' => (72.0, "M0 100L0 34M0 54C2 40 10 34 20 34C31 34 36 42 36 54L36 100M36 54C38 40 46 34 56 34C67 34 72 42 72 54L72 100"),
        'h' => (48.0, "M0 0L0 100M0 56C3 42 12 34 24 34C40 34 48 43 48 58L48 100"),
        'p' => (48.0, "M0 126L0 34M0 54C3 41 12 34 24 34C40 34 48 46 48 67C48 88 40 100 24 100C12 100 3 93 0 80"),
        'r' => (28.0, "M0 100L0 34M0 58C3 42 12 34 28 35"),
        'x' => (44.0, "M0 34L44 100M44 34L0 100"),
        '/' => (40.0, "M0 108L40 -6"),
        '%' => (74.0, "M62 0L12 100M14 4C5 4 2 12 2 23C2 34 5 42 14 42C23 42 26 34 26 23C26 12 23 4 14 4M60 58C51 58 48 66 48 77C48 88 51 96 60 96C69 96 72 88 72 77C72 66 69 58 60 58"),
        '-' => (30.0, "M0 52L30 52"),
        '.' => (0.0, "M0 99L0 100"),
        _ => (22.0, ""),
    }
}

/// A glyph's strokes as line segments, still in its 100-high box.
fn strokes(path: &str) -> Vec<((f32, f32), (f32, f32))> {
    let mut out = Vec::new();
    let mut at = (0.0, 0.0);
    let mut from = 0;
    while from < path.len() {
        let end = path[from + 1..].find(['M', 'L', 'C']).map_or(path.len(), |i| from + 1 + i);
        let n: Vec<f32> = path[from + 1..end].split(' ').filter_map(|v| v.parse().ok()).collect();
        match (path.as_bytes()[from], &n[..]) {
            (b'M', &[x, y]) => at = (x, y),
            (b'L', &[x, y]) => {
                out.push((at, (x, y)));
                at = (x, y);
            }
            (b'C', &[a, b, c, d, x, y]) => {
                let p = at;
                for i in 1..=7 {
                    let t = i as f32 / 7.0;
                    let u = 1.0 - t;
                    let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    let q = (
                        k[0] * p.0 + k[1] * a + k[2] * c + k[3] * x,
                        k[0] * p.1 + k[1] * b + k[2] * d + k[3] * y,
                    );
                    out.push((at, q));
                    at = q;
                }
            }
            _ => {}
        }
        from = end;
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Lamp {
    Brake,
    Engine,
    Lights,
    Siren,
    Lock,
}

/// A dial: centre, radius and the angles of its first and last mark.
#[derive(Clone, Copy)]
pub(crate) struct Dial {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub from: f32,
    pub to: f32,
}

impl Dial {
    pub fn angle(&self, share: f32) -> f32 {
        self.from + (self.to - self.from) * share.clamp(0.0, 1.0)
    }

    pub fn at(&self, r: f32, share: f32) -> (f32, f32) {
        let (s, c) = self.angle(share).to_radians().sin_cos();
        (self.x + r * s, self.y - r * c)
    }
}

/// A dial's marks: big ones, how many small steps between two, the lengths
/// of both, the width of the big ones.
#[derive(Clone, Copy)]
pub(crate) struct Marks {
    pub big: usize,
    pub sub: usize,
    pub long: f32,
    pub short: f32,
    pub width: f32,
}

/// One colour for the scale and one past the red line (a share of the scale).
#[derive(Clone, Copy)]
pub(crate) struct Tint {
    pub ink: C,
    pub hot: C,
    pub red: f32,
}

impl Tint {
    pub fn at(&self, share: f32) -> C {
        if share >= self.red - 0.001 { self.hot } else { self.ink }
    }
}

/// The picture a card is painted on.
#[derive(Clone)]
pub(crate) struct Pic {
    pub w: u32,
    pub h: u32,
    /// Straight RGBA.
    pub px: Vec<u8>,
    left: f32,
    top: f32,
    k: f32,
    /// Only this box (left, top, right, bottom) is painted while set.
    pub clip: Option<[f32; 4]>,
    /// The backlight: letters and marks shine in this colour while set.
    pub lit: Option<C>,
}

impl Pic {
    /// The card's part `area` (left, top, right, bottom), `k` pixels a unit.
    pub fn new(area: [f32; 4], k: f32) -> Pic {
        let w = ((area[2] - area[0]) * k).ceil().clamp(1.0, 4096.0) as u32;
        let h = ((area[3] - area[1]) * k).ceil().clamp(1.0, 2304.0) as u32;
        Pic {
            w,
            h,
            px: vec![0; (w * h * 4) as usize],
            left: area[0],
            top: area[1],
            k,
            clip: None,
            lit: None,
        }
    }

    /// Paints the pixels of `area` with what `f` gives for each place.
    fn shade(&mut self, area: [f32; 4], f: impl Fn(f32, f32) -> C) {
        let mut a = area;
        if let Some(c) = self.clip {
            a = [a[0].max(c[0]), a[1].max(c[1]), a[2].min(c[2]), a[3].min(c[3])];
        }
        let x0 = ((a[0] - self.left) * self.k).floor().max(0.0) as u32;
        let y0 = ((a[1] - self.top) * self.k).floor().max(0.0) as u32;
        let x1 = (((a[2] - self.left) * self.k).ceil().max(0.0) as u32).min(self.w);
        let y1 = (((a[3] - self.top) * self.k).ceil().max(0.0) as u32).min(self.h);
        for py in y0..y1 {
            let y = self.top + (py as f32 + 0.5) / self.k;
            for px in x0..x1 {
                let c = f(self.left + (px as f32 + 0.5) / self.k, y);
                if c[3] <= 0.003 {
                    continue;
                }
                let at = ((py * self.w + px) * 4) as usize;
                let d = &mut self.px[at..at + 4];
                let under = f32::from(d[3]) / 255.0 * (1.0 - c[3]);
                let a = c[3] + under;
                for i in 0..3 {
                    d[i] = ((c[i] * c[3] + f32::from(d[i]) * under) / a + 0.5) as u8;
                }
                d[3] = (a * 255.0 + 0.5) as u8;
            }
        }
    }

    fn grown(b: [f32; 4], by: f32) -> [f32; 4] {
        [b[0] - by, b[1] - by, b[2] + by, b[3] + by]
    }

    pub fn fill(&mut self, s: &Shape, ink: impl Into<Ink>) {
        let (ink, k) = (ink.into(), self.k);
        let more = if let Shape::Poly(_, r) = s { *r } else { 0.0 };
        self.shade(Self::grown(s.bounds(), more + 1.0 / k), |x, y| {
            let cover = (0.5 - s.distance(x, y, 0.0) * k).clamp(0.0, 1.0);
            if cover <= 0.0 {
                return [0.0; 4];
            }
            let c = ink.at(x, y);
            [c[0], c[1], c[2], c[3] * cover]
        });
    }

    pub fn line(&mut self, s: &Shape, w: f32, ink: impl Into<Ink>) {
        let (ink, k) = (ink.into(), self.k);
        let open = matches!(s, Shape::Arc(..) | Shape::Seg(..) | Shape::Path(_));
        // A line thinner than a pixel is a fainter one, not a missing one.
        let (w, faint) = if w * k < 1.0 { (1.0 / k, w * k) } else { (w, 1.0) };
        let more = if let Shape::Poly(_, r) = s { *r } else { 0.0 };
        self.shade(Self::grown(s.bounds(), more + w / 2.0 + 1.0 / k), |x, y| {
            let d = s.distance(x, y, w);
            let d = if open { d } else { d.abs() - w / 2.0 };
            let cover = (0.5 - d * k).clamp(0.0, 1.0) * faint;
            if cover <= 0.0 {
                return [0.0; 4];
            }
            let c = ink.at(x, y);
            [c[0], c[1], c[2], c[3] * cover]
        });
    }

    /// A soft light (or shadow) around a shape, or around a line `w` wide.
    pub fn halo(&mut self, s: &Shape, w: f32, reach: f32, c: C) {
        self.shade(Self::grown(s.bounds(), reach + w / 2.0), |x, y| {
            let t = (1.0 - s.distance(x, y, w).max(0.0) / reach).max(0.0);
            [c[0], c[1], c[2], c[3] * t * t]
        });
    }

    fn shine(&mut self, s: &Shape, w: f32) {
        if let Some(c) = self.lit {
            self.halo(s, w, 3.2, [c[0], c[1], c[2], c[3] * 0.3]);
        }
    }

    fn advance(f: Font, c: char) -> f32 {
        glyph(c).0 * f.wide / 100.0 + f.pen * f.stress + 0.11
    }

    /// `text` in capitals `size` high, centred on `y`; `side` puts its left
    /// end (-1), middle (0) or right end (1) on `x`.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, x: f32, y: f32, size: f32, f: Font, side: i32, text: &str, c: C) {
        let width = (text.chars().map(|c| Self::advance(f, c)).sum::<f32>() - 0.11) * size;
        let mut pen = x - width * (side + 1) as f32 / 2.0;
        let (k, lit) = (self.k, self.lit);
        // A stroke thinner than most of a pixel would fade away.
        let half = (f.pen * size / 2.0).max(0.42 / k);
        let (ax, ay) = (half * f.stress, half);
        for ch in text.chars() {
            let (left, top) = (pen + ax, y - size / 2.0 + ay);
            let (sx, sy) = (size * f.wide / 100.0, (size - 2.0 * ay) / 100.0);
            pen += Self::advance(f, ch) * size;
            let place = |p: (f32, f32)| {
                let yy = top + p.1 * sy;
                (left + p.0 * sx + (y - yy) * f.slant, yy)
            };
            // In a space where the pen is a circle of radius 1.
            let lines: Vec<_> = strokes(glyph(ch).1)
                .into_iter()
                .map(|(a, b)| (place(a), place(b)))
                .map(|(a, b)| ((a.0 / ax, a.1 / ay), (b.0 / ax, b.1 / ay)))
                .collect();
            if lines.is_empty() {
                continue;
            }
            let b = lines.iter().flat_map(|l| [l.0, l.1]).fold(
                [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
                |b, q| [b[0].min(q.0), b[1].min(q.1), b[2].max(q.0), b[3].max(q.1)],
            );
            // Small print would drown in as much light as the big figures.
            let strength = 0.5 * (size / 12.0).clamp(0.3, 1.0);
            let reach = if lit.is_some() { size * 0.34 } else { 0.0 };
            let area = [
                b[0] * ax - ax - reach - 1.0 / k,
                b[1] * ay - ay - reach - 1.0 / k,
                b[2] * ax + ax + reach + 1.0 / k,
                b[3] * ay + ay + reach + 1.0 / k,
            ];
            self.shade(area, |x, y| {
                let d = lines
                    .iter()
                    .map(|&(a, b)| {
                        let q = to_segment(x / ax, y / ay, a, b);
                        let l = q.0.hypot(q.1).max(1e-4);
                        (l - 1.0) * l / (q.0 / ax).hypot(q.1 / ay).max(1e-6)
                    })
                    .fold(f32::MAX, f32::min);
                let cover = (0.5 - d * k).clamp(0.0, 1.0) * c[3];
                let Some(g) = lit.filter(|_| cover < c[3]) else {
                    return [c[0], c[1], c[2], cover];
                };
                let real = lines
                    .iter()
                    .map(|&(a, b)| {
                        let q = to_segment(x, y, (a.0 * ax, a.1 * ay), (b.0 * ax, b.1 * ay));
                        q.0.hypot(q.1)
                    })
                    .fold(f32::MAX, f32::min);
                let t = (1.0 - (real - (ax + ay) / 2.0).max(0.0) / reach).max(0.0);
                let light = t * t * strength * g[3] * c[3] * (1.0 - cover);
                let a = cover + light;
                if a <= 0.0 {
                    return [0.0; 4];
                }
                // A red figure shines red, whatever the backlight.
                let g = if c[0] > 180.0 && c[1] < 110.0 { c } else { g };
                let m = light / a;
                let tone = |i: usize| c[i] * (1.0 - m) + g[i] * m;
                [tone(0), tone(1), tone(2), a]
            });
        }
    }

    /// `text`'s digits on `cells` seven-segment places `step` apart, set to
    /// the right; each is `w` by `hh`, the first one's corner at (`x`, `y`).
    #[allow(clippy::too_many_arguments)]
    pub fn segments(&mut self, x: f32, y: f32, w: f32, hh: f32, step: f32, cells: usize, text: &str, on: C, off: C) {
        let text: Vec<char> = text.chars().collect();
        let skip = text.len().saturating_sub(cells);
        let text = &text[skip..];
        let t = hh * 0.1;
        for cell in 0..cells {
            let ch = (cell + text.len()).checked_sub(cells).and_then(|i| text.get(i)).copied();
            let lit: u8 = match ch {
                Some('0') => 0b0111111,
                Some('1') => 0b0000110,
                Some('2') => 0b1011011,
                Some('3') => 0b1001111,
                Some('4') => 0b1100110,
                Some('5') => 0b1101101,
                Some('6') => 0b1111101,
                Some('7') => 0b0000111,
                Some('8') => 0b1111111,
                Some('9') => 0b1101111,
                Some('R') => 0b1010000,
                Some('N') => 0b1010100,
                Some('D') => 0b1011110,
                _ => 0,
            };
            let left = x + cell as f32 * step;
            let g = t * 0.7;
            let (l, r, m) = (t / 2.0, w - t / 2.0, hh / 2.0);
            let (u, b) = (t / 2.0, hh - t / 2.0);
            let ends = [
                (l + g, u, r - g, u),
                (r, u + g, r, m - g),
                (r, m + g, r, b - g),
                (l + g, b, r - g, b),
                (l, m + g, l, b - g),
                (l, u + g, l, m - g),
                (l + g, m, r - g, m),
            ];
            for (i, (x0, y0, x1, y1)) in ends.into_iter().enumerate() {
                let lean = |yy: f32| (m - yy) * 0.07;
                let s = Shape::Path(vec![
                    (left + x0 + lean(y0), y + y0),
                    (left + x1 + lean(y1), y + y1),
                ]);
                if lit >> i & 1 == 1 {
                    self.shine(&s, t);
                    self.line(&s, t, on);
                } else if off[3] > 0.0 {
                    self.line(&s, t, off);
                }
            }
        }
    }

    /// A rounded level bar.
    #[allow(clippy::too_many_arguments)]
    pub fn bar(&mut self, x: f32, y: f32, w: f32, hh: f32, share: f32, on: C, off: C) {
        let r = (hh / 2.0).min(1.2);
        self.fill(&Shape::Rect(x, y, w, hh, r), off);
        let full = w * share.clamp(0.0, 1.0);
        if full > 0.5 {
            self.fill(&Shape::Rect(x, y, full, hh, r.min(full / 2.0)), on);
        }
    }

    /// A level made of `n` blocks.
    #[allow(clippy::too_many_arguments)]
    pub fn blocks(&mut self, x: f32, y: f32, w: f32, hh: f32, n: usize, share: f32, on: C, off: C) {
        let step = w / n as f32;
        for i in 0..n {
            let c = if (i as f32 + 0.5) / n as f32 <= share { on } else { off };
            self.fill(&Shape::Rect(x + i as f32 * step, y, step * 0.72, hh, 0.3), c);
        }
    }

    pub fn marks(&mut self, d: Dial, m: Marks, t: Tint) {
        let steps = (m.big * m.sub).max(1);
        for i in 0..=steps {
            let share = i as f32 / steps as f32;
            let big = i % m.sub.max(1) == 0;
            let (len, w) = if big { (m.long, m.width) } else { (m.short, m.width * 0.5) };
            let (a, b) = (d.at(d.r, share), d.at(d.r - len, share));
            let s = Shape::Seg(a.0, a.1, b.0, b.1);
            if big {
                self.shine(&s, w);
            }
            self.line(&s, w, t.at(share));
        }
    }

    /// The numbers of a dial, on a circle of radius `r`.
    #[allow(clippy::too_many_arguments)]
    pub fn numbers(&mut self, d: Dial, r: f32, n: usize, every: usize, size: f32, f: Font, t: Tint, name: impl Fn(usize) -> String) {
        for i in (0..=n).step_by(every.max(1)) {
            let share = i as f32 / n as f32;
            let (x, y) = d.at(r, share);
            self.text(x, y, size, f, 0, &name(i), t.at(share));
        }
    }

    /// A tapered needle with its short tail.
    pub fn needle(&mut self, d: Dial, share: f32, len: f32, w: f32, tail: f32, c: C) {
        let (s, k) = d.angle(share).to_radians().sin_cos();
        let (tx, ty) = (d.x + s * len, d.y - k * len);
        let (bx, by) = (d.x - s * tail, d.y + k * tail);
        let (nx, ny) = (k * w / 2.0, s * w / 2.0);
        let p = Shape::Poly(
            vec![
                (bx - nx, by - ny),
                (bx + nx, by + ny),
                (tx + nx * 0.45, ty + ny * 0.45),
                (tx - nx * 0.45, ty - ny * 0.45),
            ],
            0.15,
        );
        self.fill(&p, c);
    }

    pub fn hub(&mut self, x: f32, y: f32, r: f32, c: C) {
        self.halo(&Shape::Disc(x, y + 0.6, r), 0.0, 3.0, ha(0, 0.5));
        self.fill(&Shape::Disc(x, y, r), Ink::Down(y - r, y + r, mix(c, h(0xffffff), 0.16), mix(c, h(0), 0.35)));
    }

    pub fn pump(&mut self, x: f32, y: f32, s: f32, c: C, hole: C) {
        let u = s / 10.0;
        self.fill(&Shape::Rect(x - 4.0 * u, y - 5.0 * u, 6.0 * u, 10.0 * u, u), c);
        self.fill(&Shape::Rect(x - 2.9 * u, y - 3.8 * u, 3.8 * u, 3.2 * u, 0.4 * u), hole);
        let hose = vec![
            (x + 2.0 * u, y + 0.6 * u),
            (x + 3.1 * u, y + 0.8 * u),
            (x + 3.2 * u, y + 3.6 * u),
            (x + 4.6 * u, y + 3.6 * u),
            (x + 4.6 * u, y - 2.0 * u),
            (x + 3.0 * u, y - 4.0 * u),
        ];
        self.line(&Shape::Path(hose), 0.95 * u, c);
    }

    pub fn bolt(&mut self, x: f32, y: f32, s: f32, c: C) {
        let u = s / 10.0;
        let p = [(1.2, -5.0), (-3.0, 0.8), (-0.3, 0.8), (-1.2, 5.0), (3.0, -1.0), (0.3, -1.0)];
        self.fill(&Shape::Poly(p.iter().map(|p| (x + p.0 * u, y + p.1 * u)).collect(), 0.0), c);
    }

    /// An aeroplane seen from above, nose up.
    pub fn plane(&mut self, x: f32, y: f32, s: f32, c: C) {
        let u = s / 10.0;
        let half = [
            (0.0, -5.0), (0.55, -4.2), (0.75, -1.6), (5.0, 1.2), (5.0, 1.9), (0.75, 0.9),
            (0.5, 3.5), (1.8, 4.4), (1.8, 5.0), (0.0, 4.6),
        ];
        let left = half.iter().rev().map(|p| (x - p.0 * u, y + p.1 * u));
        let all = half.iter().map(|p| (x + p.0 * u, y + p.1 * u)).chain(left).collect();
        self.fill(&Shape::Poly(all, 0.0), c);
    }

    pub fn lamp(&mut self, lamp: Lamp, x: f32, y: f32, s: f32, c: C) {
        let u = s / 10.0;
        let path = |p: &[(f32, f32)]| Shape::Path(p.iter().map(|p| (x + p.0 * u, y + p.1 * u)).collect());
        match lamp {
            Lamp::Brake => {
                self.line(&Shape::Arc(x, y, 3.5 * u, -180.0, 180.0), 0.9 * u, c);
                self.line(&Shape::Arc(x, y, 5.4 * u, 50.0, 130.0), 0.9 * u, c);
                self.line(&Shape::Arc(x, y, 5.4 * u, 230.0, 310.0), 0.9 * u, c);
                self.text(x + 0.2 * u, y, 4.0 * u, PLAIN, 0, "P", c);
            }
            Lamp::Engine => {
                let p = [
                    (-3.6, -2.2), (-1.4, -2.2), (-1.4, -3.4), (-2.6, -3.4), (-2.6, -4.4), (1.6, -4.4),
                    (1.6, -3.4), (0.4, -3.4), (0.4, -2.2), (2.2, -2.2), (3.4, -0.8), (4.2, -0.8),
                    (4.2, -2.0), (5.4, -2.0), (5.4, 3.0), (4.2, 3.0), (4.2, 1.8), (3.4, 1.8),
                    (2.4, 3.6), (-2.0, 3.6), (-3.6, 2.0), (-4.4, 2.0), (-4.4, 3.2), (-5.4, 3.2),
                    (-5.4, -1.4), (-4.4, -1.4), (-4.4, 0.0), (-3.6, 0.0),
                ];
                self.fill(&Shape::Poly(p.iter().map(|p| (x + p.0 * u, y + p.1 * u)).collect(), 0.1 * u), c);
            }
            Lamp::Lights => {
                let p = [
                    (0.6, -3.6), (2.2, -3.6), (4.2, -2.6), (5.0, 0.0), (4.2, 2.6), (2.2, 3.6),
                    (0.6, 3.6), (0.6, -3.6),
                ];
                self.line(&path(&p), 1.1 * u, c);
                for dy in [-3.2, 0.0, 3.2] {
                    self.line(&path(&[(-5.0, dy), (-1.2, dy)]), 1.1 * u, c);
                }
            }
            Lamp::Siren => {
                let dome = [(-2.8, 3.2), (-2.8, 1.0), (-1.9, -0.9), (0.0, -1.6), (1.9, -0.9), (2.8, 1.0), (2.8, 3.2)];
                self.line(&path(&dome), 1.0 * u, c);
                self.line(&path(&[(-4.8, 3.6), (4.8, 3.6)]), 1.1 * u, c);
                for (a, b) in [((0.0, -3.4), (0.0, -5.0)), ((-2.9, -2.5), (-4.0, -3.7)), ((2.9, -2.5), (4.0, -3.7)), ((-4.2, -0.2), (-5.6, -0.7)), ((4.2, -0.2), (5.6, -0.7))] {
                    self.line(&path(&[a, b]), 0.9 * u, c);
                }
            }
            Lamp::Lock => {
                let bow = [(-2.0, -0.6), (-2.0, -2.6), (-1.2, -4.0), (0.0, -4.4), (1.2, -4.0), (2.0, -2.6), (2.0, -0.6)];
                self.line(&path(&bow), 1.1 * u, c);
                self.fill(&Shape::Rect(x - 3.5 * u, y - 1.0 * u, 7.0 * u, 5.6 * u, 0.8 * u), c);
                let hole = [c[0] * 0.25, c[1] * 0.25, c[2] * 0.25, c[3]];
                self.fill(&Shape::Disc(x, y + 1.7 * u, 0.9 * u), hole);
            }
        }
    }
}
