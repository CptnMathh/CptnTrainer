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

/// One spawnable vehicle: its kind and the model name tried. The
/// menu shows no game names: rows are numbered per class.
#[derive(Clone, Copy, Debug)]
pub struct Vehicle {
    pub kind: &'static str,
    pub model: &'static str,
    pub name: &'static str,
}

/// The kinds in menu order.
pub const KINDS: [&str; 7] = [
    "Cars",
    "Motorcycles & bicycles",
    "Boats",
    "Aircraft",
    "Trucks, vans & utility",
    "Army & Emergency",
    "Other",
];

/// The models the title's spawn did not make in the test pass
/// (no vehicle near the player two seconds on): kept in the list,
/// shown last in their kind and greyed out.
pub const FAILED_MODELS: &[&str] = &[];

/// Every vehicle, in kind order then roster order.
pub const VEHICLES: &[Vehicle] = &[];
