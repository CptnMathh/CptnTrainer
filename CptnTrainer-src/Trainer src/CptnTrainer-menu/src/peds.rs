// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Named GTA VI ped and animal models.

use std::sync::OnceLock;

pub const PED_CATEGORIES: [&str; 9] = [
    "Player & Protagonists",
    "Big Head",
    "Story Characters",
    "Police & Law",
    "Gangs",
    "Ambient Female",
    "Ambient Male",
    "Service & Workers",
    "Mission & Other",
];
/// The animal families, in catalogue order — the sub-categories the
/// source list's animal models are grouped under.
pub const ANIMAL_CATEGORIES: [&str; 7] = [
    "Amphibians",
    "Birds",
    "Crustaceans",
    "Fish",
    "Reptiles",
    "Mammals",
    "Insects",
];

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
        crate::privcrypto::decrypt_text(include_bytes!(concat!(env!("OUT_DIR"), "/peds.txt.enc")))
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

/// `model<TAB>display name` lines, one per community-known model
/// (grandtheft.gg) — parsed once.
fn npc_display() -> &'static [(&'static str, &'static str)] {
    static NPC_DISPLAY: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    NPC_DISPLAY.get_or_init(|| {
        crate::privcrypto::decrypt_text(include_bytes!(concat!(env!("OUT_DIR"), "/npc_display.inc.enc")))
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect()
    })
}

/// The proper character name for a model, when the community sites know
/// the person behind the kit name (grandtheft.gg).
pub fn npc_display_name(model: &str) -> Option<&'static str> {
    npc_display()
        .iter()
        .find(|(m, _)| *m == model)
        .map(|(_, n)| *n)
}

/// The catalogue label for a model: the proper character name when the
/// community sites know it, else the kit name cleaned of its tags.
/// `keep_tail` keeps the gender/version tail — used when rows collide
/// without it, so variants stay tellable apart.
pub fn npc_label(model: &str, keep_tail: bool) -> String {
    let mut pretty = model;
    const TAGS: [&str; 13] = [
        "cs_", "ci_", "cra_", "crb_", "sws_", "player_", "ig_", "u_m_", "u_f_",
        "mp_", "s_", "g_", "a_c_",
    ];
    for tag in TAGS {
        if let Some(rest) = pretty.strip_prefix(tag) {
            pretty = rest;
            break;
        }
    }
    if !keep_tail {
        let bytes = pretty.as_bytes();
        let len = bytes.len();
        if len >= 5
            && matches!(bytes[len - 4], b'm' | b'f')
            && bytes[len - 5] == b'_'
            && bytes[len - 2..].iter().all(|b| b.is_ascii_digit())
            && bytes[len - 3] == b'_'
        {
            pretty = &pretty[..len - 5];
        } else if len >= 3
            && bytes[len - 3] == b'_'
            && bytes[len - 2..].iter().all(|b| b.is_ascii_digit())
        {
            pretty = &pretty[..len - 3];
        }
        for tail in ["_m", "_f"] {
            if let Some(head) = pretty.strip_suffix(tail) {
                if !head.is_empty() && head.chars().last().is_some_and(|c| c.is_ascii_alphabetic()) {
                    pretty = head;
                }
                break;
            }
        }
    }
    let fallback = pretty
        .replace('_', " ")
        .split(' ')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    npc_display_name(model).map(str::to_string).unwrap_or(fallback)
}

/// The GTA VI model key: low 64 bits of MurmurHash3_x64_128(seed 0) over the
/// ASCII-lowercase model name.
pub fn model_key(name: &str) -> u64 {
    murmur3_x64_128_low(&name.to_ascii_lowercase().into_bytes())
}

fn murmur3_x64_128_low(data: &[u8]) -> u64 {
    const C1: u64 = 0x87c3_7b91_1142_53d5;
    const C2: u64 = 0x4cf5_ad43_2745_937f;
    fn fmix(mut k: u64) -> u64 {
        k ^= k >> 33;
        k = k.wrapping_mul(0xff51_afd7_ed55_8ccd);
        k ^= k >> 33;
        k = k.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        k ^ (k >> 33)
    }
    let mix1 = |k: u64| k.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
    let mix2 = |k: u64| k.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
    let (mut h1, mut h2) = (0u64, 0u64);
    let blocks = data.chunks_exact(16);
    let tail = blocks.remainder();
    for block in blocks {
        let k1 = u64::from_le_bytes(block[..8].try_into().unwrap());
        let k2 = u64::from_le_bytes(block[8..].try_into().unwrap());
        h1 ^= mix1(k1);
        h1 = h1
            .rotate_left(27)
            .wrapping_add(h2)
            .wrapping_mul(5)
            .wrapping_add(0x52dc_e729);
        h2 ^= mix2(k2);
        h2 = h2
            .rotate_left(31)
            .wrapping_add(h1)
            .wrapping_mul(5)
            .wrapping_add(0x3849_5ab5);
    }
    let word = |bytes: &[u8]| bytes.iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b));
    if tail.len() > 8 {
        h2 ^= mix2(word(&tail[8..]));
    }
    if !tail.is_empty() {
        h1 ^= mix1(word(&tail[..tail.len().min(8)]));
    }
    h1 ^= data.len() as u64;
    h2 ^= data.len() as u64;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    h1 = fmix(h1);
    h2 = fmix(h2);
    h1.wrapping_add(h2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(missing_private_data, ignore = "needs the private game data")]
    fn bundled_model_names_have_unique_full_width_keys() {
        let models = all();
        assert_eq!(models.len(), 2496);
        let keys: std::collections::HashSet<_> = models.iter().map(|model| model.key).collect();
        assert_eq!(keys.len(), models.len());
        assert!(models.iter().all(|model| model.key != 0));
    }

    #[test]
    fn model_key_matches_the_in_game_protagonist_reference() {
        assert_eq!(model_key("player_story000_00"), 0x6b13_b6b4_3f95_9856);
        // A vehicle reference from the same build's verified vehicle table:
        // aircraft rely on the full-width ModelHash64, not legacy joaat32.
        assert_eq!(model_key("airmule"), 0x36d5_b35f_2db4_decf);
    }

    #[test]
    #[cfg_attr(missing_private_data, ignore = "needs the private game data")]
    fn each_model_filter_has_rows() {
        for category in PED_CATEGORIES.into_iter().chain(ANIMAL_CATEGORIES) {
            assert!(
                all().iter().any(|model| model.category == category),
                "{category}"
            );
        }
        assert_eq!(
            all()
                .iter()
                .filter(|model| ANIMAL_CATEGORIES.contains(&model.category))
                .count(),
            273
        );
    }
}
