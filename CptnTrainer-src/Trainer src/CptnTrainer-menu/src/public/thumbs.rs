// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Stands in for the Editor Mode's thumbnails in a build made without them.

/// Which frame is asked of the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    Background,
    Object { retry: bool },
}

pub fn shot(_name: &str, _w: u32, _h: u32, _rgba: &[u8], _at: [f32; 3], _kind: Shot) -> std::io::Result<()> {
    Ok(())
}
pub fn shot_failed(_name: &str) {}
