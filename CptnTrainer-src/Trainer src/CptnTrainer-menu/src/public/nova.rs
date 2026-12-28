// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Stands in for a visual whose sources are not in this build. The visual
//! is never offered then (`knobs::VISUALS`), so nothing here is drawn.

use crate::model::{PcHit, View};
use crate::overlay::Painter;
use crate::paint::Layers;

pub const GRID: (usize, usize) = (4, 5);

pub fn tiles() -> (usize, usize) {
    (3, 5)
}
pub fn rows() -> usize {
    12
}
pub fn set_dragged(_at: Option<(&'static str, i32, i32)>) {}
pub fn paint(_view: &View, _painter: &mut Painter, _scale: f32) -> Option<Layers> {
    None
}
pub fn origin() -> (f32, f32) {
    (0.0, 0.0)
}
pub fn in_header(_x: i32, _y: i32) -> bool {
    false
}
pub fn move_to(_corner: (f32, f32), _by: (i32, i32)) {}
pub fn save_moved() {}
pub fn reset_moved() {}
pub fn size() -> Option<(i32, i32)> {
    None
}
pub fn hit(_x: i32, _y: i32) -> PcHit {
    PcHit::Nothing
}
pub fn track(_row: usize, _x: i32) -> Option<f64> {
    None
}
