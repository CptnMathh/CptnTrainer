// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The preview pictures packed in `previews.bin`, found by id.
//!
//! ============================================================================
//! CptnTrainer
//! Created by CptnMath
//! ============================================================================
//! The spawn catalogue's thumbnails, shown next to the hovered row on the
//! New PC layout. Pictures: the SixStarMods wiki (sixstarmods.com/wiki),
//! packed at build time as one zlib stream of RGBA per picture, keyed by
//! the row's id and sorted. Only the hovered picture is ever inflated, and
//! the last one is kept: nothing runs while nothing is hovered.
//! ============================================================================

use std::sync::{Arc, Mutex, OnceLock};

use crate::model::Id;
use crate::privcrypto::{Place, Sealed};

/// The pack stays as it is in the module: a copy of it all was
/// some 36 MB of memory for the whole session, hovered or not.
fn pack() -> &'static Sealed {
    static PACK: OnceLock<Sealed> = OnceLock::new();
    PACK.get_or_init(|| Sealed::new(include_bytes!(concat!(env!("OUT_DIR"), "/previews.bin.enc"))))
}

struct Entry {
    key: Box<str>,
    w: u16,
    h: u16,
    at: Place,
    len: usize,
}

/// One picture, inflated: `w`x`h` RGBA.
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub rgba: Arc<Vec<u8>>,
}

fn index() -> &'static [Entry] {
    static INDEX: OnceLock<Vec<Entry>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut out = Vec::new();
        let b = pack();
        let Some((head, mut at)) = b.read(b.start(), 8) else { return out };
        if &head[..4] != b"CPV1" {
            return out;
        }
        let count = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
        for _ in 0..count {
            let Some((klen, next)) = b.read(at, 1) else { break };
            let Some((key, next)) = b.read(next, klen[0] as usize) else { break };
            let Some((head, data)) = b.read(next, 8) else { break };
            let (w, h) = (
                u16::from_le_bytes([head[0], head[1]]),
                u16::from_le_bytes([head[2], head[3]]),
            );
            let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
            let (Ok(key), Some(next)) = (String::from_utf8(key), b.skip(data, len)) else {
                break;
            };
            out.push(Entry { key: key.into(), w, h, at: data, len });
            at = next;
        }
        out.sort_by(|a, b| a.key.cmp(&b.key));
        out
    })
}

fn find(id: &str) -> Option<&'static Entry> {
    // The picture-size settings row previews a stock vehicle, so the
    // slider's answer shows the moment it moves.
    let id = if id == "menu.preview_size" {
        "spawn.model.akane"
    } else {
        id
    };
    let idx = index();
    if let Ok(i) = idx.binary_search_by(|e| (*e.key).cmp(id)) {
        return Some(&idx[i]);
    }
    // The Spawn NPC catalogue rows mirror the Play-as catalogue: same
    // model, same face — the pictures live under the model key.
    if let Some(hex) = id.strip_prefix("people.spawnped_") {
        let alias = format!("people.model_{hex}");
        if let Ok(i) = idx.binary_search_by(|e| (*e.key).cmp(alias.as_str())) {
            return Some(&idx[i]);
        }
    }
    None
}

/// The row that picks the speedometer's look: its picture is the
/// speedometer itself, drawn on the spot ([`speedometer`]).
pub const SPEEDOMETER: Id = "vehicle.speedo_style";

/// The speedometer picked, as it is set up, with a drive's sample values.
/// The last one is kept until a setting changes.
fn speedometer() -> Option<Arc<Picture>> {
    #[cfg(windows)]
    {
        type Kept = Option<(crate::app::SpeedoLook, Option<Arc<Picture>>)>;
        static LAST: Mutex<Kept> = Mutex::new(None);
        let look = crate::app::speedo_look();
        let mut last = LAST.lock().unwrap_or_else(|x| x.into_inner());
        if let Some((kept, picture)) = last.as_ref()
            && *kept == look
        {
            return picture.clone();
        }
        let picture = crate::app::speedo_picture(&look).map(Arc::new);
        *last = Some((look, picture.clone()));
        picture
    }
    #[cfg(not(windows))]
    None
}

/// Whether row `id` has a picture.
pub fn has(id: &str) -> bool {
    if id == SPEEDOMETER {
        return true;
    }
    find(id).is_some()
}

/// Pictures kept inflated: a page of the grid and some more.
const KEPT: usize = 48;

/// Row `id`'s picture, inflated on first ask (the last few are kept).
pub fn get(id: Id) -> Option<Arc<Picture>> {
    if id == SPEEDOMETER {
        return speedometer();
    }
    static LAST: Mutex<Vec<(&'static str, Arc<Picture>)>> = Mutex::new(Vec::new());
    let e = find(id)?;
    let mut last = LAST.lock().unwrap_or_else(|x| x.into_inner());
    if let Some(i) = last.iter().position(|(k, _)| **k == *e.key) {
        let kept = last.remove(i);
        let p = kept.1.clone();
        last.push(kept);
        return Some(p);
    }
    let (w, h) = (e.w as usize, e.h as usize);
    let (data, _) = pack().read(e.at, e.len)?;
    let mut rgba = vec![0u8; w * h * 4];
    let (out, rc) = zlib_rs::decompress_slice(&mut rgba, &data, zlib_rs::InflateConfig::default());
    if rc != zlib_rs::ReturnCode::Ok || out.len() != w * h * 4 {
        return None;
    }
    let p = Arc::new(Picture { w, h, rgba: Arc::new(rgba) });
    if last.len() >= KEPT {
        last.remove(0);
    }
    last.push((&*e.key, p.clone()));
    Some(p)
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(missing_private_data, ignore = "needs the private game data")]
    fn the_pack_reads_and_a_picture_inflates() {
        let idx = super::index();
        assert!(idx.len() > 200, "{}", idx.len());
        assert!(idx.windows(2).all(|w| w[0].key < w[1].key));
        let key: &'static str = &idx[0].key;
        let p = super::get(key).expect("inflates");
        assert_eq!(p.rgba.len(), p.w * p.h * 4);
        assert!(!super::has("spawn.model.nope"));
    }
}
