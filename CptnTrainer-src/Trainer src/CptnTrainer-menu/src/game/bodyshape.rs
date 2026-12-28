// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Body fat and muscle through the ped's parameter store.
//!
//! The body is shaped by named float controls held in a parameter store
//! reached through the ped's ECS entity chain; the game's own setter
//! writes a control's value. The chain, the store layout, the control
//! table and the keep-and-yield discipline are ported from
//! ACDevkit/CptnMath `src/bodyshape.cpp` (GPL-3.0), which credits the
//! Modmee Character Editor (GPL-3.0, used with permission) for the
//! method, KLVS and Z-ROX for the underlying research — their notice
//! requires this credit in any derivative work — and SixNG/OpenVI
//! (GPL-3.0) for the control names. Everything targets the title's
//! 1.0.2.1 build, and so does this file.
//!
//! The important points are:
//!
//! - a control's value is written on top of the character's own, read
//!   once before anything is changed (the "base") and kept across
//!   sessions, so a slider set back to zero restores exactly what the
//!   character had;
//! - the game drives some controls itself every frame: a control it
//!   keeps resetting is yielded to it, or the body twitches;
//! - Jason and Lucia keep their shape per character; any other played
//!   body is shaped through a shared third slot, saved only while it
//!   is the saved body swap;
//! - the fat and muscle rows are macros over the per-part controls,
//!   exactly CptnMath's Body Fat / Body Muscle rows: every fat control
//!   moves together, every muscle control moves together, clamped.

use super::mem;


/// The entity lookup and the parameter setter, build 1.0.2.1.
const ENTITY_FROM_ID_RVA: usize = 0x04D9_FA40; // entity* (u32 ecs id)
const SET_PARAM_RVA: usize = 0x04F9_5310; // void (store, u32 id, float value)

/// The three component type indices the chain reads as bytes in the
/// image: store type 3, object type 1, container type 2.
const TYPE3_RVA: usize = 0x0ABC_3B18;
const TYPE1_RVA: usize = 0x099A_9FE8;
const TYPE2_RVA: usize = 0x0A95_DF30;

/// The control entries' type in the store's list: the body controls.
const BODY_DOF: u32 = 0x2DEE_FADD;

/// The ped object's ECS id offset.
const ECS_OFF: usize = 0x9C;

/// A control's value is kept inside this range.
pub const CTL_MIN: f32 = -0.5;
pub const CTL_MAX: f32 = 1.5;

/// The first bytes of the two title routines used — a single mismatch
/// locks the feature, the same stance the outfit removal takes.
const SIGS: [(usize, [u8; 16]); 2] = [
    (
        ENTITY_FROM_ID_RVA,
        [
            0x48, 0x83, 0xEC, 0x28, 0xE8, 0x17, 0x00, 0x00, 0x00, 0x48, 0x85, 0xC0, 0x74, 0x09,
            0x48, 0x8B,
        ],
    ),
    (
        SET_PARAM_RVA,
        [
            0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83,
            0xEC, 0x58,
        ],
    ),
];

/// One body control: the title's ids for values above (`more`) and below
/// (`less`) the character's own — `less` 0 means one input only — and
/// what the macros treat it as: 0 a shape control, 1 fat, 2 muscle.
pub struct Control {
    /// The control's name, SixNG/OpenVI's — the row ids and the
    /// settings keys are built on it.
    pub key: &'static str,
    /// The row's English label, CptnMath's — the translations key on it.
    pub label: &'static str,
    /// The body part page the row sits on: 0 chest, 1 belly and waist,
    /// 2 hips and butt, 3 legs, 4 arms and shoulders, 5 back and neck.
    pub group: u8,
    pub more: u32,
    pub less: u32,
    pub kind: u8,
}

/// The part pages' count (chest, belly and waist, hips and butt, legs,
/// arms and shoulders, back and neck).
pub const GROUPS: usize = 6;


/// The body controls, CptnMath's table with SixNG/OpenVI's names:
/// every one answers to its own menu row, the fat (1) and muscle (2)
/// kinds also move together with the two macro rows.
pub const CONTROLS: [Control; 36] = [
    Control { key: "chest_fat", label: "Chest Fat", group: 0, more: 0xFBC1_8785, less: 0x4716_4EB7, kind: 1 },
    Control { key: "chest_muscle", label: "Chest Muscle", group: 0, more: 0xF8CA_1901, less: 0, kind: 2 },
    Control { key: "breast_size", label: "Breast Size", group: 0, more: 0x377B_0101, less: 0x48F9_0678, kind: 0 },
    Control { key: "breast_height", label: "Breast Height", group: 0, more: 0xF9BC_636E, less: 0x12B6_DD5F, kind: 0 },
    Control { key: "breast_spacing", label: "Breast Spacing", group: 0, more: 0xB3E7_142F, less: 0x36C8_00C8, kind: 0 },
    Control { key: "breast_round", label: "Breast Roundness", group: 0, more: 0x8A7D_0C78, less: 0xB2EF_CB7F, kind: 0 },
    Control { key: "cleavage", label: "Cleavage", group: 0, more: 0xF9DC_7B4C, less: 0xC771_7EDF, kind: 0 },
    Control { key: "chest_height", label: "Chest Height", group: 0, more: 0xA064_C82B, less: 0x9B89_A2B0, kind: 0 },
    Control { key: "belly_fat", label: "Belly Fat", group: 1, more: 0xEFC8_58C0, less: 0x74A5_940E, kind: 1 },
    Control { key: "belly_muscle", label: "Belly Muscle", group: 1, more: 0x860A_629A, less: 0, kind: 2 },
    Control { key: "belly_round", label: "Belly Roundness", group: 1, more: 0xA1AE_DE2A, less: 0, kind: 0 },
    Control { key: "love_handles", label: "Love Handles", group: 1, more: 0xB0C8_1E7F, less: 0x9FFE_C641, kind: 1 },
    Control { key: "love_handles_muscle", label: "Love Handles Muscle", group: 1, more: 0x3F08_8CD7, less: 0, kind: 2 },
    Control { key: "hip_fat", label: "Hip Fat", group: 2, more: 0x0978_BF99, less: 0x596B_89F1, kind: 1 },
    Control { key: "hip_muscle", label: "Hip Muscle", group: 2, more: 0xFC1A_AED3, less: 0, kind: 2 },
    Control { key: "hip_width", label: "Hip Width", group: 2, more: 0x6C83_D62B, less: 0, kind: 0 },
    Control { key: "hip_height", label: "Hip Height", group: 2, more: 0xA64A_2B22, less: 0xEE16_A69C, kind: 0 },
    Control { key: "butt_fat", label: "Butt Fat", group: 2, more: 0xB65F_7951, less: 0x1D70_BFC2, kind: 1 },
    Control { key: "butt_muscle", label: "Butt Muscle", group: 2, more: 0x2267_FEEB, less: 0, kind: 2 },
    Control { key: "butt_size", label: "Butt Size", group: 2, more: 0x5A50_2AE2, less: 0, kind: 0 },
    Control { key: "thigh_fat", label: "Thigh Fat", group: 3, more: 0x525A_6395, less: 0x7636_CA63, kind: 1 },
    Control { key: "thigh_muscle", label: "Thigh Muscle", group: 3, more: 0x9E37_DC2E, less: 0, kind: 2 },
    Control { key: "calf_fat", label: "Calf Fat", group: 3, more: 0x4C92_B04A, less: 0xB392_5C52, kind: 1 },
    Control { key: "calf_muscle", label: "Calf Muscle", group: 3, more: 0x798A_A11F, less: 0, kind: 2 },
    Control { key: "shoulder_fat", label: "Shoulder Fat", group: 4, more: 0x6D82_64CA, less: 0xFB03_9566, kind: 1 },
    Control { key: "shoulder_muscle", label: "Shoulder Muscle", group: 4, more: 0xAB82_DA7B, less: 0, kind: 2 },
    Control { key: "upper_arm_fat", label: "Upper Arm Fat", group: 4, more: 0xC8A4_1369, less: 0x5A70_29E5, kind: 1 },
    Control { key: "upper_arm_muscle", label: "Upper Arm Muscle", group: 4, more: 0x3765_7A6B, less: 0, kind: 2 },
    Control { key: "biceps", label: "Biceps", group: 4, more: 0xC0FD_5915, less: 0, kind: 2 },
    Control { key: "triceps", label: "Triceps", group: 4, more: 0xA981_E727, less: 0, kind: 2 },
    Control { key: "forearm_fat", label: "Forearm Fat", group: 4, more: 0x7E5F_130B, less: 0x49C5_AC98, kind: 1 },
    Control { key: "forearm_muscle", label: "Forearm Muscle", group: 4, more: 0x33C4_E1EA, less: 0, kind: 2 },
    Control { key: "back_fat", label: "Back Fat", group: 5, more: 0x722B_3991, less: 0xE794_22CF, kind: 1 },
    Control { key: "back_muscle", label: "Back Muscle", group: 5, more: 0x083E_8443, less: 0, kind: 2 },
    Control { key: "neck_fat", label: "Neck Fat", group: 5, more: 0x3346_33C1, less: 0xEFC4_DBFF, kind: 1 },
    Control { key: "neck_muscle", label: "Neck Muscle", group: 5, more: 0x97D1_11CF, less: 0, kind: 2 },
];

#[allow(dead_code)]
type EntityFromIdFn = unsafe extern "win64" fn(u32) -> usize;
#[allow(dead_code)]
type SetParamFn = unsafe extern "win64" fn(usize, u32, f32);

/// One control entry of the store: its id, and its current value when
/// the value frame holds it.
#[derive(Clone, Copy)]
pub struct Dof {
    pub id: u32,
    pub value: f32,
    pub has: bool,
}

/// The checked image and the routines CptnMath's research gives for it.
#[derive(Clone, Copy)]
pub struct BodyShape {
    base: usize,
}

impl BodyShape {
    /// The routines of build 1.0.2.1, checked by their first
    /// bytes — the same gate the outfit removal passes.
    pub fn checked(base: usize, _size: u32) -> Result<Self, String> {
        for (rva, expected) in SIGS {
            let ok = mem::read_vec(base + rva, expected.len())
                .is_some_and(|bytes| bytes == expected);
            if !ok {
                return Err(
                    "Not in this executable: the title's body-shape routines were not found."
                        .into(),
                );
            }
        }
        Ok(Self { base })
    }

    /// The entity for an ECS id, through the title's own lookup.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn entity(&self, id: u32) -> usize {
        // SAFETY: forwarded from the caller's contract; a verified title
        // routine answering its own entity table, behind the vehguard.
        unsafe { super::vehguard::guarded4(self.base + ENTITY_FROM_ID_RVA, u64::from(id), 0, 0, 0) as usize }
    }

    /// Writes a control's value through the title's own setter.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call; `store` must be
    /// the live parameter store of a live ped.
    pub unsafe fn set_param(&self, store: usize, id: u32, value: f32) {
        // SAFETY: forwarded from this function's contract — behind the
        // vehguard, the float in xmm2 as the ABI puts it. The deep
        // half's writes are the title's own setter walking a store the
        // streaming may still rebuild: a faulted write is a no-op now,
        // never the crash it was.
        unsafe {
            super::vehguard::guarded4f3(
                self.base + SET_PARAM_RVA,
                store as u64,
                u64::from(id),
                value.to_bits(),
                0,
            )
        };
    }

    /// A component of an object by its type: six candidate slots at
    /// +0x18 + type * 6, 0x1E meaning none; the slot's pointer is at
    /// +0xA0 + slot * 8. Reads only.
    fn component(obj: usize, type_: usize) -> Option<usize> {
        for k in 0..6usize {
            let mut b = [0u8; 1];
            if !mem::read(obj + 0x18 + type_ * 6 + k, &mut b) {
                return None;
            }
            if b[0] != 0x1E {
                return mem::read_u64(obj + 0xA0 + usize::from(b[0]) * 8).map(|v| v as usize);
            }
        }
        None
    }

    /// The parameter store of a ped object, through the ECS entity
    /// chain. Reads only, except the one verified entity lookup.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub unsafe fn store_of(&self, ped: usize) -> Option<usize> {
        let ecs = mem::read_u32(ped + ECS_OFF)?;
        if ecs == 0 {
            return None;
        }
        // SAFETY: forwarded from this function's contract.
        let entity = unsafe { self.entity(ecs) };
        if entity == 0 {
            return None;
        }
        let byte = |rva: usize| -> Option<usize> {
            let mut b = [0u8; 1];
            mem::read(self.base + rva, &mut b).then(|| usize::from(b[0]))
        };
        let t3 = byte(TYPE3_RVA)?;
        let t1 = byte(TYPE1_RVA)?;
        let t2 = byte(TYPE2_RVA)?;
        let x = Self::component(entity, t3)?;
        let obj = mem::read_u64(x + 8)? as usize;
        if obj == 0 {
            return None;
        }
        let a = Self::component(obj, t1)?;
        let container = mem::read_u64(a + 0x18)? as usize;
        if container == 0 {
            return None;
        }
        let mut index = [0u8; 1];
        if !mem::read(container + 0xC0 + t2, &mut index) || index[0] == 0xFF {
            return None;
        }
        mem::read_u64(container + 0x10 + usize::from(index[0]) * 8).map(|v| v as usize)
    }

    /// Where a store keeps its control entries now: the list at +0x20, the
    /// count at +0x50, the frame of float values at +0x68. One read.
    pub fn layout(store: usize) -> Option<Layout> {
        let head = mem::read_vec(store + 0x20, 0x50)?;
        let u64_at = |at: usize| Some(u64::from_le_bytes(head.get(at..at + 8)?.try_into().ok()?) as usize);
        Some(Layout {
            list: u64_at(0)?,
            count: u32::from_le_bytes(head.get(0x30..0x34)?.try_into().ok()?),
            frame: u64_at(0x48)?,
        })
    }

    /// The entries of [`CONTROLS`] in a store's list, each with the slot its
    /// value has in the frame: 12-byte entries, read in blocks. The list holds
    /// far more than the body's controls. Reads only.
    pub fn slots_of(layout: Layout) -> Vec<(u32, u16)> {
        const ENTRY: usize = 12;
        const BLOCK: usize = 512;
        let mut out: Vec<(u32, u16)> = Vec::new();
        let count = layout.count as usize;
        if layout.list == 0 || count == 0 || count > 50_000 {
            return out;
        }
        for first in (0..count).step_by(BLOCK) {
            let n = BLOCK.min(count - first);
            let Some(bytes) = mem::read_vec(layout.list + first * ENTRY, n * ENTRY) else {
                break;
            };
            out.extend(bytes.chunks_exact(ENTRY).filter_map(control_entry));
        }
        out
    }

    /// The current values of `slots`, in their order. Reads only.
    pub fn values_of(layout: Layout, slots: &[(u32, u16)]) -> Vec<Dof> {
        let unread = |id: u32| Dof { id, value: 0.0, has: false };
        let lowest = slots.iter().map(|s| usize::from(s.1)).min().unwrap_or(0);
        let highest = slots.iter().map(|s| usize::from(s.1)).max().unwrap_or(0);
        if layout.frame == 0 {
            return slots.iter().map(|s| unread(s.0)).collect();
        }
        // One read for all of them when they stand close together.
        let block = (highest - lowest < 2048)
            .then(|| mem::read_vec(layout.frame + lowest * 4, (highest - lowest + 1) * 4))
            .flatten();
        slots
            .iter()
            .map(|&(id, slot)| {
                let slot = usize::from(slot);
                let bits = match &block {
                    Some(bytes) => bytes
                        .get((slot - lowest) * 4..(slot - lowest) * 4 + 4)
                        .and_then(|b| b.try_into().ok())
                        .map(u32::from_le_bytes),
                    None => mem::read_u32(layout.frame + slot * 4),
                };
                match bits.map(f32::from_bits).filter(|v| v.is_finite()) {
                    Some(value) => Dof { id, value, has: true },
                    None => unread(id),
                }
            })
            .collect()
    }
}

/// Where a store's entries and values are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub list: usize,
    pub count: u32,
    pub frame: usize,
}

/// A 12-byte entry of the list (the id, the type at +4, the slot at +0xA),
/// when it is one of the body's controls.
fn control_entry(entry: &[u8]) -> Option<(u32, u16)> {
    let u32_at = |at: usize| Some(u32::from_le_bytes(entry.get(at..at + 4)?.try_into().ok()?));
    let id = u32_at(0)?;
    let ours = u32_at(4)? == BODY_DOF
        && CONTROLS.iter().any(|c| c.more == id || (c.less != 0 && c.less == id));
    let slot = u16::from_le_bytes(entry.get(0xA..0xC)?.try_into().ok()?);
    ours.then_some((id, slot))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_bodys_controls_are_kept_from_a_list() {
        let entry = |id: u32, kind: u32, slot: u16| {
            let mut e = Vec::new();
            e.extend(id.to_le_bytes());
            e.extend(kind.to_le_bytes());
            e.extend([0, 0]);
            e.extend(slot.to_le_bytes());
            e
        };
        let id = CONTROLS[0].more;
        assert_eq!(control_entry(&entry(id, BODY_DOF, 7)), Some((id, 7)));
        assert_eq!(control_entry(&entry(id, BODY_DOF + 1, 7)), None);
        assert_eq!(control_entry(&entry(0, BODY_DOF, 7)), None);
        assert_eq!(control_entry(&[0; 5]), None);
    }

    #[test]
    fn a_store_reads_the_same_through_the_blocks() {
        // A store, its list and its frame made here, read as the title's are.
        let frame: Vec<f32> = (0..64).map(|i| i as f32 / 100.0).collect();
        let mut list = Vec::new();
        for i in 0..700u32 {
            let (id, kind) = if i == 3 {
                (CONTROLS[1].more, BODY_DOF)
            } else if i == 600 {
                (CONTROLS[0].less, BODY_DOF)
            } else {
                (i, 1)
            };
            list.extend(id.to_le_bytes());
            list.extend(kind.to_le_bytes());
            list.extend([0, 0]);
            list.extend(((i % 64) as u16).to_le_bytes());
        }
        let mut store = vec![0u8; 0x80];
        store[0x20..0x28].copy_from_slice(&(list.as_ptr() as u64).to_le_bytes());
        store[0x50..0x54].copy_from_slice(&700u32.to_le_bytes());
        store[0x68..0x70].copy_from_slice(&(frame.as_ptr() as u64).to_le_bytes());
        let layout = BodyShape::layout(store.as_ptr() as usize).unwrap();
        let slots = BodyShape::slots_of(layout);
        assert_eq!(slots, [(CONTROLS[1].more, 3), (CONTROLS[0].less, 600 % 64)]);
        let values = BodyShape::values_of(layout, &slots);
        assert!(values.iter().all(|d| d.has));
        assert_eq!(values[0].value, 0.03);
        assert_eq!(values[1].value, (600 % 64) as f32 / 100.0);
    }
}
