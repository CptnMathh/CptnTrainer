// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Stands in for a visual whose sources are not in this build. The visual
//! is never offered then (`knobs::VISUALS`), so nothing here is drawn.

use crate::model::View;
use crate::overlay::Painter;
use crate::paint::Layers;

pub const ROWS: usize = 10;
pub const GRID: (usize, usize) = (4, 3);

pub fn animating() -> bool {
    false
}
pub fn paint(_view: &View, _painter: &mut Painter, _scale: f32) -> Option<Layers> {
    None
}
pub fn origin() -> (f32, f32) {
    (0.0, 0.0)
}
