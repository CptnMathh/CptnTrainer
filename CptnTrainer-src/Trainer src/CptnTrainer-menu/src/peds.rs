// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Named the title VI ped and animal models.
//!
//! The bundled names and their categories come from Kerosene's `data/peds.txt`
//! (MIT; see `data/KEROSENE-NOTICE.txt`). They are candidate model names, not
//! a promise that every entry is spawnable by this game build. The game checks
//! each selected model with `IS_MODEL_VALID` and `IS_MODEL_A_PED` before use.

use std::sync::OnceLock;

pub const PED_CATEGORIES: [&str; 0] = [];
/// The animal families, in catalogue order — the sub-categories the
/// source list's animal models are grouped under.
pub const ANIMAL_CATEGORIES: [&str; 0] = [];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Model {
    pub category: &'static str,
    pub name: &'static str,
    pub key: u64,
}

static MODELS: OnceLock<Vec<Model>> = OnceLock::new();

/// Every row in the bundled list, parsed once at startup.
pub fn all() -> &'static [Model] {
    MODELS.get_or_init(|| {
        ""
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    return None;
                }
                let (category, name) = line.split_once('|')?;
                let category = category.trim();
                let name = name.trim();
                let known_category =
                    ANIMAL_CATEGORIES.contains(&category) || PED_CATEGORIES.contains(&category);
                if !known_category || name.is_empty() {
                    return None;
                }
                Some(Model {
                    category,
                    name,
                    key: model_key(name),
                })
            })
            .collect()
    })
}

/// A catalog key is accepted only when its source name is in the bundled list.
pub fn find(key: u64) -> Option<&'static Model> {
    all().iter().find(|model| model.key == key)
}

/// The the title VI model key: low 64 bits of MurmurHash3_x64_128(seed 0) over the
/// ASCII-lowercase model name.
pub fn model_key(_name: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;


}
