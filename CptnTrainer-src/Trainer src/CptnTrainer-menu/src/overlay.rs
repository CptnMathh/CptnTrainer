// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The overlay's draw list (`Cmd`) and the painter that turns it into a picture: what the Emote
//! Wheel, the HUDs, the Editor Mode and mods draw on top of the game.
//!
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

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Pointer-compared RGBA buffer so static/cached sprites never force repaints.
#[derive(Clone, Debug)]
pub struct SpriteData(pub Arc<Vec<u8>>);

impl PartialEq for SpriteData {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

use crate::app::{Frame, height, system_fonts};
use crate::font::{Atlas, Face, FontSource};
use crate::knobs;
use crate::paint::{Canvas, Colour, Layers};

/// Draw commands kept per frame at most; the rest are dropped.
pub const MAX_COMMANDS: usize = 4096;
/// The picture's largest size, in pixels (an 8-bit 4K picture and a bit more).
const MAX_W: i32 = 4096;
const MAX_H: i32 = 2304;
/// Text size when a mod gives none, in pixels of a 1080-line picture.
pub const DEFAULT_SIZE: f32 = 20.0;
const MIN_SIZE: f32 = 6.0;
const MAX_SIZE: f32 = 200.0;
/// Sizes kept as glyph atlases at once.
const ATLASES: usize = 24;

/// One thing to draw. Colours are straight RGBA.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// `text` with its top-left corner at (`x`, `y`), `size` pixels tall (the em).
    Text {
        x: f32,
        y: f32,
        text: String,
        size: f32,
        colour: Colour,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        colour: Colour,
    },
    Line { x1: f32, y1: f32, x2: f32, y2: f32, width: f32, colour: Colour },
    Circle { x: f32, y: f32, radius: f32, width: f32, colour: Colour },
    SemiCircle { x: f32, y: f32, radius: f32, colour: Colour },
    /// A filled rounded rectangle in one primitive: painted in a single
    /// pass it carries no overlaps, so a semi-transparent colour stays
    /// even — what an assembly of rectangles and corner disks cannot do.
    RoundRect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        colour: Colour,
    },
    Sprite {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        src_w: u32,
        src_h: u32,
        alpha: u8,
        pixels: SpriteData,
    },
    /// `text` in a box `w` wide whose top-left corner is (`x`, `y`):
    /// aligned left (0), centred (1) or right (2), cut with "…" when it
    /// does not fit.
    Label {
        x: f32,
        y: f32,
        w: f32,
        text: String,
        size: f32,
        colour: Colour,
        align: u8,
    },
    /// One of the trainer's own glyphs, `size` square, centred on (`x`, `y`).
    Icon {
        x: f32,
        y: f32,
        size: f32,
        icon: crate::vector::Icon,
        colour: Colour,
    },
}

/// Paints draw lists; keeps the glyph atlases of the sizes it has met.
pub struct Painter {
    source: Box<dyn FontSource + Send>,
    atlases: HashMap<u32, Atlas>,
}

/// A painted list: its top-left corner on the picture and its pixels.
pub struct Painted {
    pub origin: (i32, i32),
    pub layers: Layers,
}

impl Painter {
    pub fn new(source: Box<dyn FontSource + Send>) -> Painter {
        Painter {
            source,
            atlases: HashMap::new(),
        }
    }

    /// The width of `text` at `size` units, in units, for a picture whose
    /// scale is `scale`: for the layouts that wrap their own lines.
    #[cfg_attr(not(visuals), allow(dead_code))]
    pub(crate) fn width(&mut self, text: &str, size: f32, scale: f32) -> f32 {
        let scale = if scale.is_finite() { scale.clamp(0.25, 8.0) } else { 1.0 };
        let px = (size.clamp(MIN_SIZE, MAX_SIZE) * scale).round().max(6.0) as u32;
        self.atlas(px).measure(text) as f32 / scale
    }

    fn atlas(&mut self, px: u32) -> &Atlas {
        if self.atlases.len() >= ATLASES && !self.atlases.contains_key(&px) {
            self.atlases.clear();
        }
        self.atlases
            .entry(px)
            .or_insert_with(|| self.source.atlas(Face::Body, px))
    }

    /// `cmds` painted for a picture whose scale against 1080 lines is
    /// `scale`; `None` when nothing is to be seen.
    pub fn paint(&mut self, cmds: &[Cmd], scale: f32) -> Option<Painted> {
        let scale = if scale.is_finite() {
            scale.clamp(0.25, 8.0)
        } else {
            1.0
        };
        let px_of = |size: f32| {
            let size = if size.is_finite() { size } else { DEFAULT_SIZE };
            (size.clamp(MIN_SIZE, MAX_SIZE) * scale).round().max(6.0) as u32
        };
        let int = |v: f32| (v * scale).round().clamp(-1e6, 1e6) as i32;
        // Boxes in picture pixels: (x0, y0, x1, y1) and the command's baseline.
        let mut boxes = Vec::with_capacity(cmds.len().min(MAX_COMMANDS));
        for cmd in cmds.iter().take(MAX_COMMANDS) {
            boxes.push(match cmd {
                Cmd::Text {
                    x,
                    y,
                    text,
                    size,
                    colour,
                } => {
                    if colour[3] == 0 || text.is_empty() {
                        continue;
                    }
                    let atlas = self.atlas(px_of(*size));
                    let (w, h, ascent) = (atlas.measure(text), atlas.height(), atlas.ascent);
                    let (x0, y0) = (int(*x), int(*y));
                    (x0, y0, x0 + w, y0 + h, ascent)
                }
                Cmd::Label { x, y, w, text, size, colour, align } => {
                    if colour[3] == 0 || text.is_empty() || !(*w > 0.0) {
                        continue;
                    }
                    let atlas = self.atlas(px_of(*size));
                    let room = int(*w).max(1);
                    let (_, width) = fit(atlas, text, room);
                    let shift = match align {
                        1 => (room - width) / 2,
                        2 => room - width,
                        _ => 0,
                    };
                    let (x0, y0) = (int(*x) + shift, int(*y));
                    (x0, y0, x0 + width.max(1), y0 + atlas.height(), atlas.ascent)
                }
                Cmd::Rect { x, y, w, h, colour } => {
                    if colour[3] == 0 || !(*w > 0.0 && *h > 0.0) {
                        continue;
                    }
                    let (x0, y0) = (int(*x), int(*y));
                    (x0, y0, x0 + int(*w).max(1), y0 + int(*h).max(1), 0)
                }
                Cmd::Line { x1, y1, x2, y2, width, colour } => {
                    if colour[3] == 0 { continue; }
                    let r = (width.abs() * scale / 2.0).max(0.5).ceil() as i32 + 1;
                    let (a, b, c, d) = (int(*x1), int(*y1), int(*x2), int(*y2));
                    (a.min(c) - r, b.min(d) - r, a.max(c) + r + 1, b.max(d) + r + 1, 0)
                }
                Cmd::Circle { x, y, radius, width, colour } => {
                    if colour[3] == 0 || *radius <= 0.0 { continue; }
                    let r = int(*radius + width.abs() / 2.0) + 1;
                    let (cx, cy) = (int(*x), int(*y));
                    (cx-r, cy-r, cx+r+1, cy+r+1, 0)
                }
                Cmd::SemiCircle { x, y, radius, colour } => {
                    if colour[3] == 0 || *radius <= 0.0 { continue; }
                    let r = int(*radius) + 1;
                    let (cx, cy) = (int(*x), int(*y));
                    (cx-r, cy-r, cx+r+1, cy+1, 0)
                }
                Cmd::RoundRect { x, y, w, h, colour, .. } => {
                    if colour[3] == 0 || !(*w > 0.0 && *h > 0.0) {
                        continue;
                    }
                    // A pixel of margin: the antialiased edge bleeds
                    // outside the box the corners are rounded into.
                    let (x0, y0) = (int(*x), int(*y));
                    (
                        x0 - 1,
                        y0 - 1,
                        x0 + int(*w).max(1) + 2,
                        y0 + int(*h).max(1) + 2,
                        0,
                    )
                }
                Cmd::Sprite { x, y, w, h, alpha, .. } => {
                    if *alpha == 0 || !(*w > 0.0 && *h > 0.0) {
                        continue;
                    }
                    let (x0, y0) = (int(*x), int(*y));
                    (x0, y0, x0 + int(*w).max(1) + 1, y0 + int(*h).max(1) + 1, 0)
                }
                Cmd::Icon { x, y, size, colour, .. } => {
                    if colour[3] == 0 || !(*size > 0.0) {
                        continue;
                    }
                    let half = int(*size / 2.0) + 3;
                    let (cx, cy) = (int(*x), int(*y));
                    (cx - half, cy - half, cx + half + 1, cy + half + 1, 0)
                }
            });
        }
        // The union of what is drawn, kept on the picture (no negative
        // corner) and within a side's limit.
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for &(a, b, c, d, _) in &boxes {
            if c <= 0 || d <= 0 || a >= MAX_W || b >= MAX_H || c <= a || d <= b {
                continue;
            }
            x0 = x0.min(a.max(0));
            y0 = y0.min(b.max(0));
            x1 = x1.max(c.min(MAX_W));
            y1 = y1.max(d.min(MAX_H));
        }
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let (w, h) = ((x1 - x0) as u32, (y1 - y0) as u32);
        let mut canvas = Canvas::new(w, h);
        let mut at = boxes.iter();
        for cmd in cmds.iter().take(MAX_COMMANDS) {
            // The same commands were skipped above, in the same order.
            match cmd {
                Cmd::Text {
                    text, size, colour, ..
                } => {
                    if colour[3] == 0 || text.is_empty() {
                        continue;
                    }
                    let Some(&(a, b, _, _, ascent)) = at.next() else {
                        break;
                    };
                    let atlas = self.atlas(px_of(*size));
                    canvas.text(atlas, a - x0, b - y0 + ascent, text, *colour);
                }
                Cmd::Label { w, text, size, colour, .. } => {
                    if colour[3] == 0 || text.is_empty() || !(*w > 0.0) {
                        continue;
                    }
                    let Some(&(a, b, _, _, ascent)) = at.next() else {
                        break;
                    };
                    let atlas = self.atlas(px_of(*size));
                    let (shown, _) = fit(atlas, text, int(*w).max(1));
                    canvas.text(atlas, a - x0, b - y0 + ascent, &shown, *colour);
                }
                Cmd::Rect { w, h, colour, .. } => {
                    if colour[3] == 0 || !(*w > 0.0 && *h > 0.0) {
                        continue;
                    }
                    let Some(&(a, b, c, d, _)) = at.next() else {
                        break;
                    };
                    canvas.fill(a - x0, b - y0, c - x0, d - y0, *colour);
                }
                Cmd::Line { x1, y1, x2, y2, width, colour } => {
                    if colour[3] == 0 { continue; }
                    let Some(&(a, b, _, _, _)) = at.next() else { break; };
                    canvas.stroke_line(int(*x1) - x0, int(*y1) - y0, int(*x2) - x0, int(*y2) - y0,
                        (*width * scale).abs().max(1.0), *colour);
                    let _ = (a, b);
                }
                Cmd::Circle { x, y, radius, width, colour } => {
                    if colour[3] == 0 || *radius <= 0.0 { continue; }
                    let Some(&(a, b, _, _, _)) = at.next() else { break; };
                    canvas.stroke_circle(int(*x) - x0, int(*y) - y0, int(*radius),
                        (*width * scale).abs(), *colour);
                    let _ = (a, b);
                }
                Cmd::SemiCircle { x, y, radius, colour } => {
                    if colour[3] == 0 || *radius <= 0.0 { continue; }
                    let Some(&(a, b, _, _, _)) = at.next() else { break; };
                    canvas.fill_semi_circle(int(*x) - x0, int(*y) - y0, int(*radius), *colour);
                    let _ = (a, b);
                }
                Cmd::RoundRect { x, y, w, h, radius, colour } => {
                    if colour[3] == 0 || !(*w > 0.0 && *h > 0.0) {
                        continue;
                    }
                    let Some(&(a, b, _, _, _)) = at.next() else { break; };
                    let xi = int(*x);
                    let yi = int(*y);
                    canvas.fill_rounded_rect(
                        xi - x0,
                        yi - y0,
                        xi + int(*w).max(1) - x0,
                        yi + int(*h).max(1) - y0,
                        (*radius * scale).max(0.0),
                        *colour,
                    );
                    let _ = (a, b);
                }
                Cmd::Sprite { x, y, w, h, src_w, src_h, alpha, pixels } => {
                    if *alpha == 0 || !(*w > 0.0 && *h > 0.0) {
                        continue;
                    }
                    let Some(_) = at.next() else { break; };
                    canvas.blit_rgba(
                        int(*x) - x0,
                        int(*y) - y0,
                        int(*w).max(1),
                        int(*h).max(1),
                        *src_w,
                        *src_h,
                        *alpha,
                        &pixels.0,
                    );
                }
                Cmd::Icon { x, y, size, icon, colour } => {
                    if colour[3] == 0 || !(*size > 0.0) {
                        continue;
                    }
                    let Some(_) = at.next() else { break; };
                    let side = (*size * scale).clamp(4.0, 512.0);
                    canvas.vector(
                        *icon,
                        *x * scale - x0 as f32,
                        *y * scale - y0 as f32,
                        side,
                        (side / 12.0).max(1.2),
                        *colour,
                    );
                }
            }
        }
        let parts = parts(
            boxes
                .iter()
                // Round letters and edges may bleed a little out of a box.
                .map(|&(a, b, c, d, _)| {
                    let bleed = 4 + d.saturating_sub(b).clamp(0, 200) / 4;
                    (
                        a.saturating_sub(x0).saturating_sub(bleed).max(0),
                        b.saturating_sub(y0).saturating_sub(bleed).max(0),
                        c.saturating_sub(x0).saturating_add(bleed).min(w as i32),
                        d.saturating_sub(y0).saturating_add(bleed).min(h as i32),
                    )
                }),
        );
        // There is no highlight band here: both layers share the same
        // allocation.
        let pixels = Arc::new(canvas.px);
        Some(Painted {
            origin: (x0, y0),
            layers: Layers {
                width: w,
                height: h,
                normal: pixels.clone(),
                selected: pixels,
                scale,
                parts,
                ..Layers::default()
            },
        })
    }
}

/// Parts a picture is described by at most.
const PARTS: usize = 48;

/// `boxes` gathered into a few rectangles that cover them all: two are
/// joined when that adds little empty room. Two panels in opposite corners
/// stay two small parts instead of the whole screen.
fn parts(boxes: impl Iterator<Item = (i32, i32, i32, i32)>) -> Vec<(i32, i32, i32, i32)> {
    let area = |(a, b, c, d): (i32, i32, i32, i32)| i64::from(c - a) * i64::from(d - b);
    let join = |p: (i32, i32, i32, i32), q: (i32, i32, i32, i32)| {
        (p.0.min(q.0), p.1.min(q.1), p.2.max(q.2), p.3.max(q.3))
    };
    let mut out: Vec<(i32, i32, i32, i32)> = Vec::new();
    for new in boxes.filter(|b| b.2 > b.0 && b.3 > b.1) {
        // What joining costs: the pixels neither rectangle had.
        let waste = |part: &(i32, i32, i32, i32)| area(join(*part, new)) - area(*part) - area(new);
        let best = out.iter().enumerate().map(|(i, p)| (waste(p), i)).min();
        match best {
            Some((waste, i)) if waste <= 16 * 1024 || out.len() >= PARTS => out[i] = join(out[i], new),
            _ => out.push(new),
        }
    }
    out
}

/// `text` cut with "…" to fit `room` pixels, and its width.
fn fit<'a>(atlas: &Atlas, text: &'a str, room: i32) -> (std::borrow::Cow<'a, str>, i32) {
    let width = atlas.measure(text);
    if width <= room {
        return (text.into(), width);
    }
    // Joined letters do not add up one by one: measure each cut whole.
    if crate::rtl::needed(text) {
        for (end, _) in text.char_indices().rev() {
            let cut = format!("{}…", text[..end].trim_end());
            let width = atlas.measure(&cut);
            if width <= room || end == 0 {
                return (cut.into(), width);
            }
        }
    }
    let dots = atlas.advance('…');
    let mut used = dots;
    let mut end = 0;
    for (i, c) in text.char_indices() {
        let next = used + atlas.advance(c);
        if next > room {
            break;
        }
        used = next;
        end = i + c.len_utf8();
    }
    (format!("{}…", text[..end].trim_end()).into(), used)
}

/// The newest picture of the overlay and its number.
struct Current {
    version: u64,
    painted: Option<(Arc<Layers>, (i32, i32))>,
    /// What it was painted from: an unchanged list is not painted again.
    from: Option<(Vec<Cmd>, u32)>,
}

static CURRENT: Mutex<Current> = Mutex::new(Current::NONE);
/// The message corner's own picture: it goes over the menu, the rest under.
static NOTES: Mutex<Current> = Mutex::new(Current::NONE);

impl Current {
    const NONE: Current = Current { version: 0, painted: None, from: None };

    fn frame(&self) -> Option<Frame> {
        let (layers, origin) = self.painted.clone()?;
        Some(Frame { version: self.version, layers, origin: Some(origin) })
    }
}

static PAINTER: Mutex<Option<Painter>> = Mutex::new(None);

/// Sets what the overlay shows from the next present on: `cmds` (an empty
/// list: nothing). Called by the mods' thread once a frame, and only paints
/// when the list or the picture's height changed.
pub fn publish(cmds: &[Cmd]) {
    publish_with(&CURRENT, knobs::LUA_DRAW, cmds, height(), || system_fonts());
}

/// [`publish`] for the message corner, a picture of its own.
pub fn publish_notes(cmds: &[Cmd]) {
    publish_with(&NOTES, knobs::NOTE_DRAW, cmds, height(), || system_fonts());
}

fn publish_with(
    to: &Mutex<Current>,
    bit: u32,
    cmds: &[Cmd],
    height: u32,
    source: impl FnOnce() -> Box<dyn FontSource + Send>,
) {
    // The painter's lock is held throughout: one list at a time. The
    // picture's own lock is not held while painting, or the window's thread
    // would wait for it in `frame`.
    let mut painter = PAINTER.lock().unwrap_or_else(|e| e.into_inner());
    let current = || to.lock().unwrap_or_else(|e| e.into_inner());
    if cmds.is_empty() {
        let mut now = current();
        if now.painted.take().is_some() || now.from.take().is_some() {
            now.version += 1;
        }
        knobs::set_work(bit, false);
        return;
    }
    let cmds = &cmds[..cmds.len().min(MAX_COMMANDS)];
    if current()
        .from
        .as_ref()
        .is_some_and(|(c, h)| c == cmds && *h == height)
    {
        return;
    }
    let painter = painter.get_or_insert_with(|| Painter::new(source()));
    // A panic while painting must not leave the last picture frozen over
    // the game: nothing is shown until the list changes.
    let painted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        painter.paint(cmds, height.max(1) as f32 / 1080.0)
    }))
    .unwrap_or_default()
    .map(|p| (Arc::new(p.layers), p.origin));
    let from = Some((cmds.to_vec(), height));
    let mut now = current();
    now.from = from;
    now.version += 1;
    let seen = painted.is_some();
    now.painted = painted;
    knobs::set_work(bit, seen);
}

/// What a present draws for the mods, while `knobs::work()` says
/// [`knobs::LUA_DRAW`].
pub fn frame() -> Option<Frame> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner()).frame()
}

/// The message corner's picture, while `knobs::work()` says
/// [`knobs::NOTE_DRAW`].
pub fn notes_frame() -> Option<Frame> {
    NOTES.lock().unwrap_or_else(|e| e.into_inner()).frame()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::Dots;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Cmd {
        Cmd::Rect {
            x,
            y,
            w,
            h,
            colour: [255, 0, 0, 255],
        }
    }

    fn pixel(p: &Painted, layer: usize, x: u32, y: u32) -> [u8; 4] {
        let w = p.layers.width as usize;
        let at = (y as usize * w + x as usize) * 4;
        let pixels = if layer == 0 {
            &p.layers.normal
        } else {
            &p.layers.selected
        };
        pixels[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn a_rectangle_is_painted_at_its_place_and_scaled_with_the_picture() {
        let mut painter = Painter::new(Box::new(Dots));
        let p = painter.paint(&[rect(10.0, 20.0, 30.0, 8.0)], 1.0).unwrap();
        assert_eq!(
            (p.origin, p.layers.width, p.layers.height),
            ((10, 20), 30, 8)
        );
        assert_eq!(pixel(&p, 0, 0, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&p, 1, 29, 7), [255, 0, 0, 255]);
        let p = painter.paint(&[rect(10.0, 20.0, 30.0, 8.0)], 2.0).unwrap();
        assert_eq!(
            (p.origin, p.layers.width, p.layers.height),
            ((20, 40), 60, 16)
        );
    }

    #[test]
    fn text_lands_inside_its_box_and_the_box_is_the_union() {
        let mut painter = Painter::new(Box::new(Dots));
        let text = Cmd::Text {
            x: 100.0,
            y: 50.0,
            text: "AB".into(),
            size: 20.0,
            colour: [255, 255, 255, 255],
        };
        let p = painter.paint(std::slice::from_ref(&text), 1.0).unwrap();
        assert_eq!(p.origin, (100, 50));
        // Two 20-pixel dot letters, 12 wide each.
        assert_eq!((p.layers.width, p.layers.height), (24, 20));
        assert!(
            (0..p.layers.height).any(|y| (0..p.layers.width).any(|x| pixel(&p, 0, x, y)[3] != 0)),
            "some of the letters are drawn"
        );
        let both = painter
            .paint(&[text, rect(0.0, 0.0, 10.0, 10.0)], 1.0)
            .unwrap();
        assert_eq!(both.origin, (0, 0));
        assert_eq!((both.layers.width, both.layers.height), (124, 70));
    }

    #[test]
    fn everything_painted_is_inside_the_parts_and_far_panels_stay_apart() {
        let colour = [255, 255, 255, 200];
        let text = |x: f32, y: f32, size: f32| Cmd::Text { x, y, text: "Agj|W".into(), size, colour };
        let cmds = [
            rect(10.0, 10.0, 200.0, 60.0),
            text(14.0, 12.0, 20.0),
            text(900.0, 500.0, 90.0),
            Cmd::RoundRect { x: 1600.0, y: 900.0, w: 200.0, h: 100.0, radius: 12.0, colour },
            Cmd::Line { x1: 1300.0, y1: 40.0, x2: 1500.0, y2: 300.0, width: 9.0, colour },
            Cmd::Circle { x: 300.0, y: 800.0, radius: 70.0, width: 14.0, colour },
            Cmd::SemiCircle { x: 600.0, y: 800.0, radius: 50.0, colour },
            Cmd::Icon { x: 1000.0, y: 100.0, size: 60.0, icon: crate::vector::Icon::Star, colour },
        ];
        let mut painter = Painter::new(Box::new(Dots));
        for scale in [0.5, 1.0, 1.7] {
            let p = painter.paint(&cmds, scale).unwrap();
            let l = &p.layers;
            let inside = |x: i32, y: i32| l.parts.iter().any(|&(a, b, c, d)| a <= x && x < c && b <= y && y < d);
            for (i, px) in l.normal.chunks_exact(4).enumerate() {
                let (x, y) = (i as i32 % l.width as i32, i as i32 / l.width as i32);
                assert!(px == [0; 4] || inside(x, y), "a pixel out of the parts at {x},{y}, scale {scale}");
            }
            let whole = i64::from(l.width) * i64::from(l.height);
            let covered: i64 = l.parts.iter().map(|&(a, b, c, d)| i64::from(c - a) * i64::from(d - b)).sum();
            assert!(covered * 4 < whole, "{covered} of {whole}");
        }
        // More things than parts: still all covered.
        let many: Vec<_> = (0..300).map(|i| (i * 500, 0, i * 500 + 10, 10)).collect();
        let few = parts(many.iter().copied());
        assert!(few.len() <= PARTS);
        assert!(many.iter().all(|b| few.iter().any(|p| p.0 <= b.0 && p.2 >= b.2 && p.1 <= b.1 && p.3 >= b.3)));
    }

    #[test]
    fn nothing_visible_gives_nothing() {
        let mut painter = Painter::new(Box::new(Dots));
        assert!(painter.paint(&[], 1.0).is_none());
        assert!(painter.paint(&[rect(0.0, 0.0, 0.0, 5.0)], 1.0).is_none());
        let clear = Cmd::Rect {
            x: 0.0,
            y: 0.0,
            w: 5.0,
            h: 5.0,
            colour: [1, 2, 3, 0],
        };
        assert!(painter.paint(&[clear], 1.0).is_none());
        // Off the picture on the left or the top: clipped to nothing.
        assert!(painter.paint(&[rect(-20.0, 0.0, 10.0, 5.0)], 1.0).is_none());
        // Partly off: what is on it.
        let p = painter.paint(&[rect(-5.0, -5.0, 10.0, 10.0)], 1.0).unwrap();
        assert_eq!((p.origin, p.layers.width, p.layers.height), ((0, 0), 5, 5));
    }

    #[test]
    fn a_rounded_box_off_the_side_of_the_picture_is_left_out() {
        // The editor's handles follow objects that leave the screen.
        let mut painter = Painter::new(Box::new(Dots));
        let round = |x: f32| Cmd::RoundRect { x, y: 2.0, w: 16.0, h: 16.0, radius: 3.0, colour: [255; 4] };
        let seen = rect(0.0, 0.0, 100.0, 40.0);
        for x in [-900.0, -40.0, -18.0, -17.0, -16.0, 5000.0, 1e9] {
            assert!(painter.paint(&[seen.clone(), round(x)], 1.0).is_some(), "{x}");
        }
    }

    #[test]
    fn nonsense_numbers_do_not_panic() {
        let mut painter = Painter::new(Box::new(Dots));
        let odd = [
            rect(f32::NAN, 0.0, 5.0, 5.0),
            rect(0.0, f32::INFINITY, 5.0, 5.0),
            rect(0.0, 0.0, f32::INFINITY, 5.0),
            Cmd::Text {
                x: 1e30,
                y: 0.0,
                text: "x".into(),
                size: f32::NAN,
                colour: [255; 4],
            },
        ];
        let _ = painter.paint(&odd, f32::NAN);
        let _ = painter.paint(&odd, 1.0);
    }

    #[test]
    fn publishing_sets_the_work_bit_and_an_unchanged_list_is_not_painted_again() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        publish_with(&CURRENT, knobs::LUA_DRAW, &[], 1080, || Box::new(Dots));
        assert_eq!(knobs::work() & knobs::LUA_DRAW, 0);
        assert!(frame().is_none());
        let cmds = [rect(4.0, 4.0, 40.0, 10.0)];
        publish_with(&CURRENT, knobs::LUA_DRAW, &cmds, 1080, || Box::new(Dots));
        assert_eq!(knobs::work() & knobs::LUA_DRAW, knobs::LUA_DRAW);
        let first = frame().unwrap();
        assert_eq!(first.origin, Some((4, 4)));
        publish_with(&CURRENT, knobs::LUA_DRAW, &cmds, 1080, || Box::new(Dots));
        assert_eq!(frame().unwrap().version, first.version);
        publish_with(&CURRENT, knobs::LUA_DRAW, &cmds, 540, || Box::new(Dots));
        let second = frame().unwrap();
        assert!(second.version > first.version);
        assert_eq!(second.layers.width, 20);
        publish_with(&CURRENT, knobs::LUA_DRAW, &[], 1080, || Box::new(Dots));
        assert_eq!(knobs::work() & knobs::LUA_DRAW, 0);
        assert!(frame().is_none());
    }
}
