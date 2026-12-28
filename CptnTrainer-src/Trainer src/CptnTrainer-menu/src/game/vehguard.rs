// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.
//
// Parts ported from Kerosene keep the MIT License of their authors
// (THIRD_PARTY_NOTICES.md).

//! Exception-guarded calls into the game's own functions — the port of
//! the `__try/__except` wrapping Kerosene puts around every internal
//! call (their vehmods.cpp). Rust has no SEH, so the wrapping itself is a
//! few lines of C++ (`sehguard.cpp`, built like `vipose.cpp`).
//!
//! It has to be frame-based. The port's runtime uses first-chance access
//! violations inside its own translated execution and answers them from a
//! vectored handler: a vectored guard of ours, placed ahead of it, took
//! those routine faults for failed calls and tore the calls mid-flight —
//! the world-entry crashes of the first 3.4.1 build. Windows only looks at
//! `__except` frames once every vectored handler has passed, so what
//! reaches this guard is a fault nobody else wanted, the one that would
//! have closed the game.
//!
//! Only access violations are caught; the call then answers 0, the same
//! "the call failed" value Kerosene's version gives. The native invoker
//! stays outside of it, as before.

use std::cell::Cell;

unsafe extern "C" {
    /// `f(a, b, c, d, rest…)` inside `__try`; 0 on an access violation.
    fn cptn_seh_call(f: usize, a: u64, b: u64, c: u64, d: u64, rest: *const u64) -> u64;
    /// `f(a, b, float, d)` inside `__try`; 0 on an access violation.
    fn cptn_seh_call_f3(f: usize, a: u64, b: u64, c: f32, d: u64) -> u64;
}

thread_local! {
    /// Guarded calls in flight on this thread (they nest).
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Whether this thread is inside a guarded call: a fault there is about to be
/// caught, and the crash trap has nothing to report.
pub(crate) fn armed() -> bool {
    DEPTH.try_with(Cell::get).is_ok_and(|d| d > 0)
}

fn counted(call: impl FnOnce() -> u64) -> u64 {
    DEPTH.with(|d| d.set(d.get() + 1));
    let result = call();
    DEPTH.with(|d| d.set(d.get() - 1));
    result
}

/// Calls the game's function at `f` with up to four integer arguments
/// (rcx, rdx, r8, r9 — every internal call the mod shop needs fits).
/// Returns the call's rax, or 0 when the call faulted — the exact contract
/// Kerosene's `guardedXxx` wrappers have.
///
/// # Safety
/// `f` must be a validated game function (byte signature checked)
/// called with arguments that are correct for it, on the game's own
/// thread. The guard is the safety net for the rest — never the
/// validation.
pub unsafe fn guarded4(f: usize, a: u64, b: u64, c: u64, d: u64) -> u64 {
    // SAFETY: forwarded from this function's contract.
    unsafe { guarded10(f, a, b, c, d, [0; 6]) }
}

/// Calls the game's function at `f` with up to six integer arguments —
/// a [`guarded10`] with the rest zeroed.
///
/// # Safety
/// As [`guarded4`].
pub unsafe fn guarded6(f: usize, a: u64, b: u64, c: u64, d: u64, e: u64, g: u64) -> u64 {
    // SAFETY: forwarded from this function's contract.
    unsafe { guarded10(f, a, b, c, d, [e, g, 0, 0, 0, 0]) }
}

/// Calls the game's function at `f` with up to ten integer arguments —
/// the four register slots plus six on the stack, as the win64 ABI puts
/// them (the wallet's change maker is the shape that needs it). Same
/// guard contract as [`guarded4`]; returns rax or 0 on a fault.
///
/// # Safety
/// As [`guarded4`].
#[allow(clippy::too_many_arguments)]
pub unsafe fn guarded10(f: usize, a: u64, b: u64, c: u64, d: u64, rest: [u64; 6]) -> u64 {
    // SAFETY: forwarded from this function's contract; `rest` outlives the
    // call. The caller cleans the stack in the win64 ABI, so a function that
    // takes fewer arguments never sees the extra ones.
    counted(|| unsafe { cptn_seh_call(f, a, b, c, d, rest.as_ptr()) })
}

/// Calls the game's function at `f` shaped `(int, int, float, int)` —
/// the win64 ABI puts the third argument in xmm2 when it is a float,
/// not in r8: the bodyshape setter is the shape that needs it. `float_c`
/// is the float's bits. Same contract as [`guarded4`]; returns rax or 0 on
/// a fault.
///
/// # Safety
/// As [`guarded4`].
pub unsafe fn guarded4f3(f: usize, a: u64, b: u64, float_c: u32, d: u64) -> u64 {
    // SAFETY: forwarded from this function's contract.
    counted(|| unsafe { cptn_seh_call_f3(f, a, b, f32::from_bits(float_c), d) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A guarded call to a plain function returns what it returns.
    #[test]
    fn a_good_call_returns() {
        extern "C" fn fortytwo() -> u64 {
            assert!(armed());
            42
        }
        let r = unsafe { guarded4(fortytwo as *const () as usize, 0, 0, 0, 0) };
        assert_eq!(r, 42);
        assert!(!armed());
    }

    /// Arguments reach the callee in the win64 order, the stack's too.
    #[test]
    fn arguments_arrive_in_order() {
        extern "C" fn sum4(a: u64, b: u64, c: u64, d: u64) -> u64 {
            a + b * 0x100 + c * 0x10000 + d * 0x1000000
        }
        let r = unsafe { guarded4(sum4 as *const () as usize, 1, 2, 3, 4) };
        assert_eq!(r, 1 + 2 * 0x100 + 3 * 0x10000 + 4 * 0x1000000);
        #[allow(clippy::too_many_arguments)]
        extern "C" fn digits(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64, i: u64, j: u64) -> u64 {
            [a, b, c, d, e, f, g, h, i, j].iter().fold(0, |n, v| n * 10 + v)
        }
        let r = unsafe { guarded10(digits as *const () as usize, 1, 2, 3, 4, [5, 6, 7, 8, 9, 0]) };
        assert_eq!(r, 1_234_567_890);
    }

    /// The third argument travels as a float.
    #[test]
    fn a_float_third_argument_arrives() {
        extern "C" fn mix(a: u64, b: u64, c: f32, d: u64) -> u64 {
            a + b * 10 + (c * 2.0) as u64 * 100 + d * 1000
        }
        let r = unsafe { guarded4f3(mix as *const () as usize, 1, 2, 1.5f32.to_bits(), 4) };
        assert_eq!(r, 4321);
    }

    /// A guarded call that writes through a bad pointer faults — and
    /// the caller sees 0 instead of a process crash, again and again. This
    /// is the whole point of the module: the test itself would crash
    /// without it. (GNU builds have no `__try`: nothing to test there.)
    #[cfg(target_env = "msvc")]
    #[test]
    fn a_faulting_call_reads_as_zero() {
        extern "C" fn boom() -> u64 {
            // SAFETY: the point of the test is that this is NOT safe and
            // the guard catches it. A wild write the optimizer cannot
            // see through.
            unsafe {
                core::arch::asm!("mov byte ptr [{}], 1", in(reg) 1usize);
            }
            1
        }
        for _ in 0..3 {
            let r = unsafe { guarded4(boom as *const () as usize, 0, 0, 0, 0) };
            assert_eq!(r, 0);
            assert!(!armed());
        }
    }
}
