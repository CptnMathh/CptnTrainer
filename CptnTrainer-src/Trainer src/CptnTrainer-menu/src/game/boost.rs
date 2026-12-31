// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The electric and hybrid vehicles' boost reserve.
//!
//! A vehicle keeps two boosts in one record: the nitro (level at 0xA4,
//! capacity at 0xA8) and, on the vehicles that recover energy, a second
//! reserve (level at 0xB0, capacity at 0xB4) which braking charges. The title
//! has a native for the nitro's level and none for the reserve's, so the
//! reserve is filled in the record itself.
//!
//! No address is written down here: the way to the record is read from the
//! code of the title's own nitro native, and only when every step of it is
//! the one known.

use super::{mem, vehguard};

const ID: usize = 0x9C;
const LEVEL: usize = 0xB0;
const CAPACITY: usize = 0xB4;
/// Above this a capacity is not one.
const MOST: f32 = 1.0e6;

/// The call in the nitro native's handler, then the two in the function it
/// calls: the vehicle of a reference, the record of a vehicle.
const HANDLER_CALL: usize = 0x33;
const VEHICLE_CALL: usize = 0x29;
const RECORD_CALL: usize = 0x39;
const SETTER: usize = 0x53;

/// The title's two functions that lead to a vehicle's boost record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boost {
    vehicle: usize,
    record: usize,
}

/// Where the call at `code[at]` goes, `code` being loaded at `from`.
fn call(code: &[u8], at: usize, from: usize) -> Option<usize> {
    let rel = code.get(at + 1..at + 5).filter(|_| code[at] == 0xE8)?;
    let rel = i32::from_le_bytes(rel.try_into().ok()?);
    (from + at + 5).checked_add_signed(rel as isize)
}

/// The setter the nitro native's handler calls.
fn setter(handler: &[u8], at: usize) -> Option<usize> {
    // push rsi; push rdi; sub rsp, 0x38 … the level from the third slot.
    (handler.starts_with(&[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38])
        && handler.get(0x26..0x2B)? == [0xC5, 0xFA, 0x10, 0x48, 0x10])
    .then(|| call(handler, HANDLER_CALL, at))?
}

/// The two functions the setter goes through, when it is the known one.
fn steps(code: &[u8], at: usize) -> Option<Boost> {
    // mov ecx, [rax + 0x9C] between the calls; then level = share * capacity.
    let known = code.get(0x33..0x39)? == [0x8B, 0x88, 0x9C, 0, 0, 0]
        && code.get(0x43..SETTER)?
            == [
                0xC5, 0xCA, 0x59, 0x80, 0xA8, 0, 0, 0, 0xC5, 0xFA, 0x11, 0x80, 0xA4, 0, 0, 0,
            ];
    if !known {
        return None;
    }
    Some(Boost {
        vehicle: call(code, VEHICLE_CALL, at)?,
        record: call(code, RECORD_CALL, at)?,
    })
}

/// What the reserve has to be set to: its capacity, when it has one and is
/// not full.
fn missing(level: f32, capacity: f32) -> Option<f32> {
    (capacity.is_finite() && capacity > 0.0 && capacity < MOST && level.is_finite() && level < capacity)
        .then_some(capacity)
}

impl Boost {
    /// Reads the way from the nitro native's handler; None in a build where
    /// it is not the known one.
    pub fn find(base: usize, size: usize, handler: usize) -> Option<Self> {
        let inside = |at: &usize| (base..base + size).contains(at);
        let set = setter(&mem::read_vec(handler, 0x40)?, handler).filter(inside)?;
        let boost = steps(&mem::read_vec(set, SETTER)?, set)?;
        (inside(&boost.vehicle) && inside(&boost.record)).then_some(boost)
    }

    /// Fills the reserve of the vehicle a script reference names. The
    /// reserve's capacity, or None for a vehicle that has none.
    ///
    /// # Safety
    /// On the title's thread, with a reference the title gave.
    pub unsafe fn fill(&self, reference: [u64; 2]) -> Option<f32> {
        #[repr(align(16))]
        struct Reference([u64; 2]);
        let reference = Reference(reference);
        // SAFETY: the title's own functions, checked by the code around them,
        // called as its nitro native calls them.
        let vehicle =
            unsafe { vehguard::guarded4(self.vehicle, reference.0.as_ptr() as u64, 0, 0, 0) } as usize;
        if !mem::plausible_ptr(vehicle) {
            return None;
        }
        let id = mem::read_u32(vehicle + ID)?;
        // SAFETY: as above.
        let record = unsafe { vehguard::guarded4(self.record, u64::from(id), 0, 0, 0) } as usize;
        if !mem::plausible_ptr(record) {
            return None;
        }
        let level = f32::from_bits(mem::read_u32(record + LEVEL)?);
        let capacity = f32::from_bits(mem::read_u32(record + CAPACITY)?);
        if let Some(full) = missing(level, capacity) {
            mem::write(record + LEVEL, &full.to_le_bytes());
        }
        (capacity.is_finite() && capacity > 0.0 && capacity < MOST).then_some(capacity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The title's own code, as it stands in build 1.0.2.1.
    const HANDLER_AT: usize = 0x4A9_07B0;
    const HANDLER: [u8; 0x40] = [
        0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xCE, 0x78, 0x37,
        0x48, 0x8D, 0x3D, 0x1A, 0x3D, 0x04, 0x06, 0x48, 0x89, 0xF9, 0xE8, 0x72, 0x43, 0x57, 0xFB,
        0x48, 0x8B, 0x06, 0x48, 0x8D, 0x4C, 0x24, 0x20, 0xC5, 0xFA, 0x10, 0x48, 0x10, 0xC5, 0xF8,
        0x10, 0x00, 0xC5, 0xF8, 0x29, 0x01, 0xE8, 0x28, 0x07, 0x01, 0x00, 0x48, 0x89, 0xF9, 0x48,
        0x83, 0xC4, 0x38, 0x5F,
    ];
    const SET_AT: usize = 0x4AA_0F10;
    const SET: [u8; SETTER] = [
        0x48, 0x83, 0xEC, 0x48, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x30, 0x48, 0x8B, 0x01, 0x48, 0x8B,
        0x49, 0x08, 0x48, 0x89, 0x44, 0x24, 0x20, 0x48, 0x89, 0x4C, 0x24, 0x28, 0x48, 0x85, 0xC0,
        0x74, 0x33, 0x48, 0x8D, 0x4C, 0x24, 0x20, 0xC5, 0xF8, 0x28, 0xF1, 0xE8, 0x12, 0x41, 0x29,
        0xFC, 0x48, 0x85, 0xC0, 0x74, 0x20, 0x8B, 0x88, 0x9C, 0x00, 0x00, 0x00, 0xE8, 0x52, 0x63,
        0x5B, 0x00, 0x48, 0x85, 0xC0, 0x74, 0x10, 0xC5, 0xCA, 0x59, 0x80, 0xA8, 0x00, 0x00, 0x00,
        0xC5, 0xFA, 0x11, 0x80, 0xA4, 0x00, 0x00, 0x00,
    ];

    #[test]
    fn the_way_to_the_record_is_read_from_the_nitro_native() {
        assert_eq!(setter(&HANDLER, HANDLER_AT), Some(SET_AT));
        assert_eq!(
            steps(&SET, SET_AT),
            Some(Boost { vehicle: 0xD3_5050, record: 0x505_72A0 })
        );
    }

    #[test]
    fn code_that_changed_is_refused() {
        for at in [0, 0x28, HANDLER_CALL] {
            let mut code = HANDLER;
            code[at] ^= 0xFF;
            assert_eq!(setter(&code, HANDLER_AT), None);
        }
        for at in [VEHICLE_CALL, 0x35, RECORD_CALL, 0x47, 0x4F] {
            let mut code = SET;
            code[at] ^= 0xFF;
            assert_eq!(steps(&code, SET_AT), None);
        }
        assert_eq!(steps(&SET[..0x40], SET_AT), None);
    }

    #[test]
    fn only_a_reserve_that_is_not_full_is_filled() {
        assert_eq!(missing(0.2, 5.0), Some(5.0));
        assert_eq!(missing(5.0, 5.0), None);
        // A vehicle without the reserve, and values that are not one.
        assert_eq!(missing(0.0, 0.0), None);
        assert_eq!(missing(0.0, f32::NAN), None);
        assert_eq!(missing(f32::NAN, 5.0), None);
        assert_eq!(missing(0.0, 1.0e30), None);
    }
}
