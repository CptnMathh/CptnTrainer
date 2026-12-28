// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Stands in for the Editor Mode's races in a build made without them.

use crate::overlay::Cmd;

pub fn active() -> bool {
    false
}
pub fn model_of(key: u64) -> u64 {
    key
}
pub fn frame(_cmds: &mut Vec<Cmd>, _wide: f32, _pos: Option<[f32; 3]>, _forward: Option<[f32; 2]>) {}
