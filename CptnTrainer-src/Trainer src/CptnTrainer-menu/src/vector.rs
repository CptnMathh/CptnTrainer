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

//! Outline icons from SVG data: a small path reader (M L H V C S Q T A Z,
//! absolute and relative), curves flattened to polylines, and a stroke
//! rasteriser that turns them into an anti-aliased coverage mask —
//! round caps and joins, one blend per pixel. Masks are cached by icon
//! and size: a repaint only blends them.
//!
//! The first fifteen glyphs are Lucide's (https://lucide.dev): a 24-unit
//! box, a 2-unit stroke; those marked (CptnTrainer) are the trainer's own,
//! drawn in the same box. Lucide's licence:
//!
//! ISC License — Copyright (c) for portions of Lucide are held by Cole
//! Bemis 2013-2022 as part of Feather (MIT). All other copyright (c) for
//! Lucide are held by Lucide Contributors 2022.
//! Permission to use, copy, modify, and/or distribute this software for
//! any purpose with or without fee is hereby granted, provided that the
//! above copyright notice and this permission notice appear in all copies.
//! THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
//! WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
//! WARRANTIES OF MERCHANTABILITY AND FITNESS.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Pt = (f32, f32);

/// One SVG element of an icon, in its 24-unit box.
#[derive(Clone, Copy)]
pub(crate) enum El {
    Path(&'static str),
    Circle(f32, f32, f32),
    /// x, y, width, height, corner radius.
    Rect(f32, f32, f32, f32, f32),
}

use El::{Circle, Path, Rect};

/// The icons, by [`Icon`] index.
const ICONS: [&[El]; 59] = [
    // user-round
    &[Circle(12.0, 8.0, 5.0), Path("M20 21a8 8 0 0 0-16 0")],
    // crosshair
    &[
        Circle(12.0, 12.0, 10.0),
        Path("M22 12h-4"),
        Path("M6 12H2"),
        Path("M12 6V2"),
        Path("M12 22v-4"),
    ],
    // car-front
    &[
        Path("m21 8-2 2-1.5-3.7A2 2 0 0 0 15.646 5H8.4a2 2 0 0 0-1.903 1.257L5 10 3 8"),
        Path("M7 14h.01"),
        Path("M17 14h.01"),
        Rect(3.0, 10.0, 18.0, 8.0, 2.0),
        Path("M5 18v2"),
        Path("M19 18v2"),
    ],
    // map-pin
    &[
        Path(
            "M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0",
        ),
        Circle(12.0, 10.0, 3.0),
    ],
    // earth
    &[
        Path("M21.54 15H17a2 2 0 0 0-2 2v4.54"),
        Path(
            "M7 3.34V5a3 3 0 0 0 3 3 2 2 0 0 1 2 2c0 1.1.9 2 2 2a2 2 0 0 0 2-2c0-1.1.9-2 2-2h3.17",
        ),
        Path("M11 21.95V18a2 2 0 0 0-2-2 2 2 0 0 1-2-2v-1a2 2 0 0 0-2-2H2.05"),
        Circle(12.0, 12.0, 10.0),
    ],
    // cloud-sun
    &[
        Path("M12 2v2"),
        Path("m4.93 4.93 1.41 1.41"),
        Path("M20 12h2"),
        Path("m19.07 4.93-1.41 1.41"),
        Path("M15.947 12.65a4 4 0 0 0-5.925-4.128"),
        Path("M13 22H7a5 5 0 1 1 4.9-6H13a3 3 0 0 1 0 6"),
    ],
    // shapes
    &[
        Path(
            "M8.3 10a.7.7 0 0 1-.626-1.079L11.4 3a.7.7 0 0 1 1.198-.043L16.3 8.9a.7.7 0 0 1-.572 1.1Z",
        ),
        Rect(3.0, 14.0, 7.0, 7.0, 1.0),
        Circle(17.5, 17.5, 3.5),
    ],
    // settings
    &[
        Path(
            "M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915",
        ),
        Circle(12.0, 12.0, 3.0),
    ],
    // house
    &[
        Path("M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"),
        Path(
            "M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
        ),
    ],
    // puzzle
    &[Path(
        "M15.39 4.39a1 1 0 0 0 1.68-.474 2.5 2.5 0 1 1 3.014 3.015 1 1 0 0 0-.474 1.68l1.683 1.682a2.414 2.414 0 0 1 0 3.414L19.61 15.39a1 1 0 0 1-1.68-.474 2.5 2.5 0 1 0-3.014 3.015 1 1 0 0 1 .474 1.68l-1.683 1.682a2.414 2.414 0 0 1-3.414 0L8.61 19.61a1 1 0 0 0-1.68.474 2.5 2.5 0 1 1-3.014-3.015 1 1 0 0 0 .474-1.68l-1.683-1.682a2.414 2.414 0 0 1 0-3.414L4.39 8.61a1 1 0 0 1 1.68.474 2.5 2.5 0 1 0 3.014-3.015 1 1 0 0 1-.474-1.68l1.683-1.682a2.414 2.414 0 0 1 3.414 0z",
    )],
    // circle-dot
    &[Circle(12.0, 12.0, 10.0), Circle(12.0, 12.0, 1.0)],
    // triangle-alert
    &[
        Path("m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"),
        Path("M12 9v4"),
        Path("M12 17h.01"),
    ],
    // users
    &[
        Path("M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"),
        Circle(9.0, 7.0, 4.0),
        Path("M22 21v-2a4 4 0 0 0-3-3.87"),
        Path("M16 3.13a4 4 0 0 1 0 7.75"),
    ],
    // zap
    &[Path("M13 2 3 14h9l-1 8 10-12h-9l1-8z")],
    // search
    &[Circle(11.0, 11.0, 8.0), Path("m21 21-4.3-4.3")],
    // star (CptnTrainer)
    &[Path("M12 3l2.7 5.5 6.1.9-4.4 4.3 1 6-5.4-2.8-5.4 2.8 1-6-4.4-4.3 6.1-.9z")],
    // clock (CptnTrainer)
    &[Circle(12.0, 12.0, 9.0), Path("M12 7v5l3.5 2")],
    // flag (CptnTrainer)
    &[Path("M5 21V4"), Path("M5 4h13l-2.5 4L18 12H5")],
    // grid (CptnTrainer)
    &[Rect(3.0, 3.0, 8.0, 8.0, 1.5), Rect(13.0, 3.0, 8.0, 8.0, 1.5), Rect(3.0, 13.0, 8.0, 8.0, 1.5), Rect(13.0, 13.0, 8.0, 8.0, 1.5)],
    // umbrella (CptnTrainer)
    &[Path("M2.5 12A9.5 9 0 0 1 21.5 12z"), Path("M12 12v7a2.2 2.2 0 0 0 4.4 0")],
    // bricks (CptnTrainer)
    &[Rect(3.0, 4.0, 18.0, 16.0, 1.5), Path("M3 9.3h18M3 14.6h18M12 4v5.3M8 9.3v5.3M16 9.3v5.3M12 14.6V20")],
    // package (CptnTrainer)
    &[Path("M12 2.5 21 7v10l-9 4.5L3 17V7z"), Path("M3 7l9 4.5L21 7M12 11.5v10")],
    // door (CptnTrainer)
    &[Path("M6 21V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v17"), Path("M3 21h18"), Circle(14.5, 12.0, 0.8)],
    // monitor (CptnTrainer)
    &[Rect(2.5, 4.0, 19.0, 12.5, 2.0), Path("M8 21h8M12 16.5V21")],
    // cup (CptnTrainer)
    &[Path("M5 8h12v7a5 5 0 0 1-5 5h-2a5 5 0 0 1-5-5z"), Path("M17 10h1.5a2.8 2.8 0 0 1 0 5.6H17"), Path("M8 2.5v2.5M11.5 2.5v2.5M15 2.5v2.5")],
    // sofa (CptnTrainer)
    &[Path("M5 11V7.5A2.5 2.5 0 0 1 7.5 5h9A2.5 2.5 0 0 1 19 7.5V11"), Path("M3 12a1.8 1.8 0 0 1 3.6 0v2h10.8v-2a1.8 1.8 0 0 1 3.6 0v6H3z"), Path("M6 18v2M18 18v2")],
    // tree (CptnTrainer)
    &[Path("M12 3l6 8h-3l4 6H5l4-6H6z"), Path("M12 17v4")],
    // lamp (CptnTrainer)
    &[Path("M8 3h8l3 8H5z"), Path("M12 11v9M8 20h8")],
    // bulb (CptnTrainer)
    &[Circle(12.0, 9.5, 6.0), Path("M9.5 17.5h5M10 20.5h4M10 14.8v2.7M14 14.8v2.7")],
    // cone (CptnTrainer)
    &[Path("M10 3h4l4 16H6z"), Path("M8.4 10h7.2M7.2 14.8h9.6M3 21h18")],
    // fan (CptnTrainer)
    &[Circle(12.0, 12.0, 2.0), Path("M12 10c-1-5 2-8 5-6s1 6-3.3 7M14 12.5c4.8 1.6 5.5 6 2.4 7.4s-5.6-1.6-5-6M10.3 13c-3.8 3.4-8 2-8-1.4s3.6-5 7.8-.6")],
    // store (CptnTrainer)
    &[Path("M3 9l1.5-5h15L21 9"), Path("M3 9a3 3 0 0 0 6 0 3 3 0 0 0 6 0 3 3 0 0 0 6 0"), Path("M5 12v8h14v-8M10 20v-5h4v5")],
    // dumbbell (CptnTrainer)
    &[Path("M8 12h8"), Rect(4.5, 6.0, 3.5, 12.0, 1.0), Rect(16.0, 6.0, 3.5, 12.0, 1.0), Path("M2 9.5v5M22 9.5v5")],
    // wrench (CptnTrainer)
    &[Path("M14.5 6.5a4.5 4.5 0 0 0 5.9 5.9L11 21.5 7 17.5l9.4-9.4"), Path("M14.5 6.5a4.5 4.5 0 0 1 4-3.9l-2.6 3.2 2.4 2.4 3.2-2.6a4.5 4.5 0 0 1-1.1 3.6")],
    // gem (CptnTrainer)
    &[Path("M7 3h10l4.5 6L12 21 2.5 9z"), Path("M2.5 9h19M9 9l3 12 3-12-3-6z")],
    // eye (CptnTrainer)
    &[Path("M2 12c2.5-4.5 6-7 10-7s7.500 2.5 10 7c-2.5 4.5-6 7-10 7s-7.5-2.5-10-7z"), Circle(12.0, 12.0, 3.0)],
    // eyeoff (CptnTrainer)
    &[Path("M2 12c2.5-4.5 6-7 10-7s7.500 2.5 10 7c-2.5 4.5-6 7-10 7s-7.5-2.5-10-7z"), Path("M4 3l16 18")],
    // lock (CptnTrainer)
    &[Rect(5.0, 11.0, 14.0, 10.0, 2.0), Path("M8 11V7.5a4 4 0 0 1 8 0V11")],
    // unlock (CptnTrainer)
    &[Rect(5.0, 11.0, 14.0, 10.0, 2.0), Path("M8 11V7.5a4 4 0 0 1 7.6-1.8")],
    // trash (CptnTrainer)
    &[Path("M4 7h16M9 7V4h6v3"), Path("M6 7l1 13h10l1-13"), Path("M10 11v6M14 11v6")],
    // copy (CptnTrainer)
    &[Rect(9.0, 9.0, 11.0, 11.0, 2.0), Path("M15 5H6a2 2 0 0 0-2 2v9")],
    // undo (CptnTrainer)
    &[Path("M9 14 4 9l5-5"), Path("M4 9h10.5a5.5 5.5 0 0 1 0 11H11")],
    // redo (CptnTrainer)
    &[Path("m15 14 5-5-5-5"), Path("M20 9H9.5a5.5 5.5 0 0 0 0 11H13")],
    // folder (CptnTrainer)
    &[Path("M3 6.5A1.5 1.5 0 0 1 4.5 5H9l2 2.5h8.5A1.5 1.5 0 0 1 21 9v9a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18z")],
    // plus (CptnTrainer)
    &[Path("M12 5v14M5 12h14")],
    // minus (CptnTrainer)
    &[Path("M5 12h14")],
    // play (CptnTrainer)
    &[Path("M7 4.5 19.5 12 7 19.5z")],
    // camera (CptnTrainer)
    &[Path("M3 8.5A1.5 1.5 0 0 1 4.5 7H7l1.5-2.5h7L17 7h2.5A1.5 1.5 0 0 1 21 8.5v10a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5z"), Circle(12.0, 13.0, 3.5)],
    // help (CptnTrainer)
    &[Circle(12.0, 12.0, 9.0), Path("M9.3 9.3a2.8 2.8 0 0 1 5.4 1c0 1.8-2.7 2.4-2.7 3.9M12 17.5h.01")],
    // close (CptnTrainer)
    &[Path("M6 6l12 12M18 6 6 18")],
    // cursor (CptnTrainer)
    &[Path("M5 3l14 8-6.5 1.5L9.5 19z")],
    // move (CptnTrainer)
    &[Path("M12 3v18M3 12h18"), Path("M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3")],
    // rotate (CptnTrainer)
    &[Path("M20 12a8 8 0 1 1-2.4-5.7"), Path("M20 3.5v4h-4")],
    // magnet (CptnTrainer)
    &[Path("M5 3h4v9a3 3 0 0 0 6 0V3h4v9a7 7 0 0 1-14 0z"), Path("M5 7h4M15 7h4")],
    // cube (CptnTrainer)
    &[Path("M12 3l8 4.5v9L12 21l-8-4.5v-9z"), Path("M4 7.5l8 4.5 8-4.5M12 12v9")],
    // right (CptnTrainer)
    &[Path("m9 5 7 7-7 7")],
    // down (CptnTrainer)
    &[Path("m5 9 7 7 7-7")],
    // check (CptnTrainer)
    &[Path("M4.5 12.5 9.5 17.5 19.5 7")],
    // folders (CptnTrainer)
    &[Path("M3 9.5A1.5 1.5 0 0 1 4.5 8H8l2 2h8.5a1.5 1.5 0 0 1 1.5 1.5V19a1.5 1.5 0 0 1-1.5 1.5h-14A1.5 1.5 0 0 1 3 19z"), Path("M7 8V5.500A1.5 1.5 0 0 1 8.500 4H11l2 2h6.500A1.500 1.500 0 0 1 21 7.500V16")],
];

/// Which icon, as an index into [`ICONS`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Icon {
    User = 0,
    Crosshair,
    Car,
    Pin,
    Earth,
    CloudSun,
    Shapes,
    Gear,
    House,
    Puzzle,
    Dot,
    Warning,
    Users,
    Zap,
    Search,
    Star,
    Clock,
    Flag,
    Grid,
    Umbrella,
    Bricks,
    Package,
    Door,
    Monitor,
    Cup,
    Sofa,
    Tree,
    Lamp,
    Bulb,
    Cone,
    Fan,
    Store,
    Dumbbell,
    Wrench,
    Gem,
    Eye,
    EyeOff,
    Lock,
    Unlock,
    Trash,
    Copy,
    Undo,
    Redo,
    Folder,
    Plus,
    Minus,
    Play,
    Camera,
    Help,
    Close,
    Cursor,
    Move,
    Rotate,
    Magnet,
    Cube,
    Right,
    Down,
    Check,
    Folders,
}

impl Icon {
    /// The icon for an item ID — the only language-proof key: ids are
    /// never translated, labels are. The first segment decides.
    pub fn for_id(id: &str) -> Icon {
        // Top-level pages are "go.<what>"; everything else keys on its
        // first segment. Neither is ever translated.
        let id = id.strip_prefix("go.").unwrap_or(id);
        let head = id.split('.').next().unwrap_or("");
        match head {
            "search" => Icon::Search,
            "people" => Icon::Users,
            "fun" => Icon::Zap,
            "player" => Icon::User,
            "weapons" | "weapon" | "gm" => Icon::Crosshair,
            "vehicle" | "spawn" => Icon::Car,
            "teleport" => Icon::Pin,
            "world" => Icon::Earth,
            "wx" | "weather" | "time" | "wx_time" => Icon::CloudSun,
            "misc" => Icon::Shapes,
            "settings" | "menu" => Icon::Gear,
            "main" | "home" => Icon::House,
            "mods" => Icon::Puzzle,
            _ => Icon::Dot,
        }
    }
}

/// A coverage mask: `w`x`h` pixels whose top-left sits at the icon box's
/// rounded corner plus (`dx`, `dy`).
pub(crate) struct Mask {
    pub dx: i32,
    pub dy: i32,
    pub w: i32,
    pub h: i32,
    pub cover: Vec<u8>,
}

static CACHE: Mutex<Option<HashMap<(Icon, u32, u32), Arc<Mask>>>> = Mutex::new(None);

/// `icon` drawn `size` pixels square with a `stroke` pixels wide line.
pub(crate) fn mask(icon: Icon, size: f32, stroke: f32) -> Arc<Mask> {
    let key = (
        icon,
        (size * 4.0).round() as u32,
        (stroke * 8.0).round() as u32,
    );
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let cache = cache.get_or_insert_with(HashMap::new);
    if let Some(m) = cache.get(&key) {
        return m.clone();
    }
    let m = Arc::new(raster(&lines(ICONS[icon as usize]), size / 24.0, stroke));
    // Sizes follow the menu's scale: a handful per icon, never many.
    if cache.len() > 512 {
        cache.clear();
    }
    cache.insert(key, m.clone());
    m
}

/// Every element of an icon as polylines, in its 24-unit box.
fn lines(els: &[El]) -> Vec<Vec<Pt>> {
    let mut out = Vec::new();
    for el in els {
        match *el {
            Path(d) => flatten(d, &mut out),
            Circle(cx, cy, r) => {
                let n = ((r * 8.0) as usize).clamp(12, 64);
                out.push(
                    (0..=n)
                        .map(|i| {
                            let a = i as f32 / n as f32 * std::f32::consts::TAU;
                            (cx + r * a.cos(), cy + r * a.sin())
                        })
                        .collect(),
                );
            }
            Rect(x, y, w, h, r) => {
                let r = r.min(w / 2.0).min(h / 2.0);
                let mut pts = Vec::new();
                // The four corners' quarter circles, clockwise from the top right.
                for (cx, cy, from) in [
                    (x + w - r, y + r, -90.0f32),
                    (x + w - r, y + h - r, 0.0),
                    (x + r, y + h - r, 90.0),
                    (x + r, y + r, 180.0),
                ] {
                    for i in 0..=6 {
                        let a = (from + i as f32 * 15.0).to_radians();
                        pts.push((cx + r * a.cos(), cy + r * a.sin()));
                    }
                }
                pts.push(pts[0]);
                out.push(pts);
            }
        }
    }
    out
}

/// A path's numbers and commands, read in turn.
struct Reader<'a> {
    s: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.at < self.s.len()
            && matches!(self.s[self.at], b' ' | b',' | b'\n' | b'\t' | b'\r')
        {
            self.at += 1;
        }
    }

    /// Whether a number comes next (not a command letter, not the end).
    fn number_next(&mut self) -> bool {
        self.skip();
        self.at < self.s.len() && matches!(self.s[self.at], b'0'..=b'9' | b'-' | b'+' | b'.')
    }

    fn command(&mut self) -> Option<u8> {
        self.skip();
        let c = *self.s.get(self.at)?;
        c.is_ascii_alphabetic().then(|| {
            self.at += 1;
            c
        })
    }

    fn num(&mut self) -> f32 {
        self.skip();
        let start = self.at;
        let s = self.s;
        let mut i = self.at;
        if i < s.len() && matches!(s[i], b'-' | b'+') {
            i += 1;
        }
        let mut dot = false;
        while i < s.len() {
            match s[i] {
                b'0'..=b'9' => i += 1,
                b'.' if !dot => {
                    dot = true;
                    i += 1;
                }
                b'e' | b'E' => {
                    i += 1;
                    if i < s.len() && matches!(s[i], b'-' | b'+') {
                        i += 1;
                    }
                    while i < s.len() && s[i].is_ascii_digit() {
                        i += 1;
                    }
                    break;
                }
                _ => break,
            }
        }
        self.at = i;
        std::str::from_utf8(&s[start..i])
            .ok()
            .and_then(|t| t.parse().ok())
            .unwrap_or(0.0)
    }

    /// An arc flag: one digit, packed or not.
    fn flag(&mut self) -> bool {
        self.skip();
        let f = self.s.get(self.at) == Some(&b'1');
        self.at += 1;
        f
    }
}

/// Path data `d` as polylines appended to `out`.
fn flatten(d: &str, out: &mut Vec<Vec<Pt>>) {
    let mut r = Reader {
        s: d.as_bytes(),
        at: 0,
    };
    let mut cur: Pt = (0.0, 0.0);
    let mut start: Pt = (0.0, 0.0);
    // The last curve's second control point, for S and T.
    let mut last_ctrl: Option<(u8, Pt)> = None;
    let mut line: Vec<Pt> = Vec::new();
    let mut cmd = b'M';
    loop {
        let explicit = if let Some(c) = r.command() {
            cmd = c;
            true
        } else if r.number_next() {
            false
        } else {
            break;
        };
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { cur } else { (0.0, 0.0) };
        let pt = |r: &mut Reader| {
            let x = r.num();
            let y = r.num();
            (base.0 + x, base.1 + y)
        };
        match cmd.to_ascii_uppercase() {
            b'M' => {
                if line.len() > 1 {
                    out.push(std::mem::take(&mut line));
                }
                line.clear();
                cur = pt(&mut r);
                start = cur;
                line.push(cur);
                // More pairs after a move are lines.
                cmd = if rel { b'l' } else { b'L' };
                last_ctrl = None;
            }
            b'L' => {
                cur = pt(&mut r);
                line.push(cur);
                last_ctrl = None;
            }
            b'H' => {
                let x = r.num();
                cur.0 = if rel { cur.0 + x } else { x };
                line.push(cur);
                last_ctrl = None;
            }
            b'V' => {
                let y = r.num();
                cur.1 = if rel { cur.1 + y } else { y };
                line.push(cur);
                last_ctrl = None;
            }
            b'C' | b'S' => {
                let c1 = if cmd.eq_ignore_ascii_case(&b'S') {
                    match last_ctrl {
                        Some((b'C', c)) => (2.0 * cur.0 - c.0, 2.0 * cur.1 - c.1),
                        _ => cur,
                    }
                } else {
                    pt(&mut r)
                };
                let c2 = pt(&mut r);
                let end = pt(&mut r);
                let p0 = cur;
                for i in 1..=16 {
                    let t = i as f32 / 16.0;
                    let u = 1.0 - t;
                    let f = |a: f32, b: f32, c: f32, d: f32| {
                        u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
                    };
                    line.push((f(p0.0, c1.0, c2.0, end.0), f(p0.1, c1.1, c2.1, end.1)));
                }
                cur = end;
                last_ctrl = Some((b'C', c2));
            }
            b'Q' | b'T' => {
                let c = if cmd.eq_ignore_ascii_case(&b'T') {
                    match last_ctrl {
                        Some((b'Q', c)) => (2.0 * cur.0 - c.0, 2.0 * cur.1 - c.1),
                        _ => cur,
                    }
                } else {
                    pt(&mut r)
                };
                let end = pt(&mut r);
                let p0 = cur;
                for i in 1..=12 {
                    let t = i as f32 / 12.0;
                    let u = 1.0 - t;
                    let f = |a: f32, b: f32, d: f32| u * u * a + 2.0 * u * t * b + t * t * d;
                    line.push((f(p0.0, c.0, end.0), f(p0.1, c.1, end.1)));
                }
                cur = end;
                last_ctrl = Some((b'Q', c));
            }
            b'A' => {
                let rx = r.num().abs();
                let ry = r.num().abs();
                let rot = r.num().to_radians();
                let large = r.flag();
                let sweep = r.flag();
                let end = pt(&mut r);
                arc(cur, end, (rx, ry), rot, (large, sweep), &mut line);
                cur = end;
                last_ctrl = None;
            }
            // Numbers after a close are malformed: nothing would read them.
            b'Z' if !explicit => break,
            b'Z' => {
                line.push(start);
                cur = start;
                out.push(std::mem::take(&mut line));
                line.push(cur);
                last_ctrl = None;
            }
            _ => break,
        }
    }
    if line.len() > 1 {
        out.push(line);
    }
}

/// An SVG arc from `p0` to `p1` (endpoint form) as points appended to
/// `line`, through its centre form (SVG 1.1, F.6.5).
fn arc(
    p0: Pt,
    p1: Pt,
    radii: (f32, f32),
    rot: f32,
    (large, sweep): (bool, bool),
    line: &mut Vec<Pt>,
) {
    let (mut rx, mut ry) = radii;
    if rx == 0.0 || ry == 0.0 || p0 == p1 {
        line.push(p1);
        return;
    }
    let (sin, cos) = rot.sin_cos();
    let (hx, hy) = ((p0.0 - p1.0) / 2.0, (p0.1 - p1.1) / 2.0);
    let x1 = cos * hx + sin * hy;
    let y1 = -sin * hx + cos * hy;
    // Radii too small for the chord grow to just fit.
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1.0 {
        let k = lambda.sqrt();
        rx *= k;
        ry *= k;
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut co = (num / den).max(0.0).sqrt();
    if large == sweep {
        co = -co;
    }
    let cx1 = co * rx * y1 / ry;
    let cy1 = -co * ry * x1 / rx;
    let cx = cos * cx1 - sin * cy1 + (p0.0 + p1.0) / 2.0;
    let cy = sin * cx1 + cos * cy1 + (p0.1 + p1.1) / 2.0;
    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let (ux, uy) = ((x1 - cx1) / rx, (y1 - cy1) / ry);
    let (vx, vy) = ((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let theta = angle(1.0, 0.0, ux, uy);
    let mut delta = angle(ux, uy, vx, vy);
    if !sweep && delta > 0.0 {
        delta -= std::f32::consts::TAU;
    } else if sweep && delta < 0.0 {
        delta += std::f32::consts::TAU;
    }
    let n = ((delta.abs() / (std::f32::consts::PI / 16.0)).ceil() as usize).max(2);
    for i in 1..=n {
        let (s, c) = (theta + delta * i as f32 / n as f32).sin_cos();
        let (ex, ey) = (rx * c, ry * s);
        line.push((cos * ex - sin * ey + cx, sin * ex + cos * ey + cy));
    }
}

/// The polylines `lines` (24-unit box) scaled by `k`, stroked `stroke`
/// pixels wide into a coverage mask.
fn raster(lines: &[Vec<Pt>], k: f32, stroke: f32) -> Mask {
    let mut segs: Vec<(Pt, Pt)> = Vec::new();
    for l in lines {
        let pts: Vec<Pt> = l.iter().map(|&(x, y)| (x * k, y * k)).collect();
        match pts.len() {
            0 => {}
            1 => segs.push((pts[0], pts[0])),
            _ => segs.extend(pts.windows(2).map(|w| (w[0], w[1]))),
        }
    }
    if segs.is_empty() {
        return Mask {
            dx: 0,
            dy: 0,
            w: 0,
            h: 0,
            cover: Vec::new(),
        };
    }
    let r = stroke / 2.0;
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(a, b) in &segs {
        x0 = x0.min(a.0).min(b.0);
        y0 = y0.min(a.1).min(b.1);
        x1 = x1.max(a.0).max(b.0);
        y1 = y1.max(a.1).max(b.1);
    }
    let dx = (x0 - r - 1.0).floor() as i32;
    let dy = (y0 - r - 1.0).floor() as i32;
    let w = (x1 + r + 1.0).ceil() as i32 - dx;
    let h = (y1 + r + 1.0).ceil() as i32 - dy;
    let mut cover = vec![0u8; (w * h) as usize];
    for py in 0..h {
        for px in 0..w {
            let (x, y) = ((px + dx) as f32 + 0.5, (py + dy) as f32 + 0.5);
            let mut best = f32::MAX;
            for &(a, b) in &segs {
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let len2 = ex * ex + ey * ey;
                let t = if len2 > 0.0 {
                    (((x - a.0) * ex + (y - a.1) * ey) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (qx, qy) = (a.0 + t * ex - x, a.1 + t * ey - y);
                best = best.min(qx * qx + qy * qy);
            }
            let c = (r + 0.5 - best.sqrt()).clamp(0.0, 1.0);
            cover[(py * w + px) as usize] = (c * 255.0).round() as u8;
        }
    }
    Mask {
        dx,
        dy,
        w,
        h,
        cover,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_reads_and_stays_in_its_box() {
        for (i, els) in ICONS.iter().enumerate() {
            let l = lines(els);
            assert!(!l.is_empty(), "icon {i} has lines");
            for p in l.iter().flatten() {
                assert!(
                    (-0.5..=24.5).contains(&p.0) && (-0.5..=24.5).contains(&p.1),
                    "icon {i}: point {p:?} outside the box"
                );
            }
        }
        let m = mask(Icon::Gear, 24.0, 2.0);
        assert!(m.w > 18 && m.h > 18 && m.cover.contains(&255));
    }

    #[test]
    fn a_malformed_path_ends() {
        let mut out = Vec::new();
        flatten("M1 1L5 5Z 3 3 4 4", &mut out);
        assert_eq!(out.len(), 1);
    }

    #[test]
    fn numbers_split_without_separators() {
        let mut r = Reader {
            s: b".7.7-1.5e1",
            at: 0,
        };
        assert_eq!((r.num(), r.num(), r.num()), (0.7, 0.7, -15.0));
    }
}
