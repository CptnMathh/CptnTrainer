// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Stands in for the Editor Mode's scenes in a build made without them.

/// Where a prop of the game stood before it was edited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameProp {
    pub pos: [f32; 3],
    pub rot: [f32; 3],
    pub removed: bool,
}
