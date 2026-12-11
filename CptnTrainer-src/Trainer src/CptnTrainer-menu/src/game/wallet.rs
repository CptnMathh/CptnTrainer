// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Bank wallet writes through the inventory's own cash items.
//!
//! The balance is not a ped value and there are no money natives: cash,
//! bank and stash are `int64` quantities on inventory items of type
//! `currency_cash` (0x7C407083), filed under a per-bucket currency
//! definition. The walk, the item layout, the bucket hashes and the
//! write validation are ported from ACDevkit/CptnMath `src/wallet.cpp`
//! (MIT), which credits KillianG's mod SDK `src/game/wallet.cpp` (MIT)
//! for the walk, the item checks and the HUD update call, and
//! letilav0/VISE `plugins/vise-menu/src/scarlett_runtime.cpp` (MIT) for
//! the same item and RVAs and the bucket hashes. All three target the
//! title's 1.0.2.1 build, and so does this file.
//!
//! The important points are:
//!
//! - the inventory is walked with the title's own functions: the
//!   readiness check, the currency definition lookup, the `ForEach`
//!   iterator fed with the title's in-place callback object;
//! - every stack is validated before a byte is written (its definition's
//!   type must be the cash item, the quantity must be plausible), and
//!   the write is read back through the stat engine afterwards;
//! - a stack never goes under 1: the title may delete an emptied item,
//!   and then there is nothing left to change;
//! - the HUD's "wallet updated" message is left to the title for the
//!   bank: posting it after a bank write made the screens show about
//!   double the balance (CptnMath's finding, 2026-12-05).

use super::mem;

const IMAGE_SIZE: u32 = 0x0B06_D000;

/// The title functions the walk uses, build 1.0.2.1.
const READY_RVA: usize = 0x0012_9270; // u32 (u32 id, u64 storage): the inventory is usable
const CURRENCY_DEF_RVA: usize = 0x0333_8D40; // void* (u32 currency hash)
const FOR_EACH_RVA: usize = 0x02EB_7360; // void (owner, currency definition, callback*)
const ITEM_LOOKUP_RVA: usize = 0x02EB_6CA0; // item* (items, u16 count, u32 type, u32 variant)
const COPY16_RVA: usize = 0x008D_04C0; // the title's in-place callback copy
const NOOP_RVA: usize = 0x0000_4380; // the title's in-place callback destroy
/// The local player's physical entity information: the global holds a
/// pointer, whose +0x9C is the ped handle the entity lookup wants.
/// The walk takes the entity this chain answers — nothing else: the
/// script-facing ped object is another object family, and feeding it
/// to the readiness check crashes the title.
const INFO_RVA: usize = 0x0AB5_6E38;
const ENTITY_FROM_HANDLE_RVA: usize = 0x050A_B0D0; // entity* (u32 handle)
const HANDLE_OFF: usize = 0x9C;
/// The title's own bank balance getter, no argument: it sums every
/// bank stack and a little more the stacks do not hold. What it says
/// is what the title shows, so the write math is done in its terms.
const BANK_GETTER_RVA: usize = 0x00B7_C910; // int64 ()

/// The currency hash of each bucket (VISE's PATHSET_PLAYER_CURRENCY
/// family): the wallet's pocket cash, the bank, the stash.
#[allow(dead_code)]
pub const WALLET_BUCKET: u32 = 0x96F2_DE61;
pub const BANK_BUCKET: u32 = 0x545A_A73A;
#[allow(dead_code)]
pub const STASH_BUCKET: u32 = 0xA176_8710;

/// joaat("currency_cash"): the item's type in every bucket.
const MONEY_ITEM: u32 = 0x7C40_7083;

/// The item layout: the int64 quantity at +0x18, the definition pointer
/// at +0x38, the type hash at +8 of the definition.
const QTY_OFF: usize = 0x18;
const DEF_OFF: usize = 0x38;
const DEF_TYPE_OFF: usize = 0x08;

/// The most the bank is set to (VISE's cap; the game's own account
/// limits only apply to deposits).
pub const BANK_CAP: i64 = 999_999_999;

/// The first bytes of every title function used, recorded on 1.0.2.1 —
/// a single mismatch locks the feature, the same stance MetaPed takes.
const SIGS: [(usize, [u8; 12]); 8] = [
    (
        ENTITY_FROM_HANDLE_RVA,
        [0x48, 0x83, 0xEC, 0x28, 0xE8, 0x17, 0x00, 0x00, 0x00, 0x48, 0x85, 0xC0],
    ),
    (
        BANK_GETTER_RVA,
        [0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0x1D, 0xA5, 0xFD, 0x09, 0x48],
    ),
    (
        READY_RVA,
        [0x48, 0x89, 0xD0, 0x48, 0x85, 0xD2, 0x74, 0x0A, 0x89, 0xCA, 0x48, 0x89],
    ),
    (
        CURRENCY_DEF_RVA,
        [0x56, 0x48, 0x8B, 0x05, 0x58, 0xE8, 0x87, 0x07, 0x48, 0x85, 0xC0, 0x74],
    ),
    (
        FOR_EACH_RVA,
        [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xF8, 0x00, 0x00, 0x00],
    ),
    (
        ITEM_LOOKUP_RVA,
        [0x56, 0x57, 0x66, 0x85, 0xD2, 0x74, 0x6D, 0x0F, 0xB7, 0xD2, 0xC1, 0xE2],
    ),
    (
        COPY16_RVA,
        [0x48, 0x85, 0xC9, 0x74, 0x08, 0xC5, 0xF8, 0x10, 0x02, 0xC5, 0xF8, 0x11],
    ),
    (
        NOOP_RVA,
        [0xC3, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC],
    ),
];

type ReadyFn = unsafe extern "win64" fn(u32, u64) -> u32;
type CurrencyDefFn = unsafe extern "win64" fn(u32) -> usize;
type ForEachFn = unsafe extern "win64" fn(usize, usize, *const Callback);
type ItemLookupFn = unsafe extern "win64" fn(usize, u16, u32, u32) -> usize;
type EntityFromHandleFn = unsafe extern "win64" fn(u32) -> usize;
type BalanceFn = unsafe extern "win64" fn() -> i64;

/// The title's in-place callback object: a 0x50-byte payload whose first
/// slot carries the scan pointer, then the invoke / copy / destroy
/// pointers the iterator reads at fixed offsets.
#[repr(C, align(16))]
struct Callback {
    payload: [usize; 10],
    invoke: usize,
    copy: usize,
    destroy: usize,
}

/// What the walk collects: up to eight cash item addresses of one
/// bucket, plus the lookup routine the callback needs inside the
/// iteration.
struct Scan {
    lookup: usize,
    count: u32,
    items: [usize; 8],
}

/// The iterator's callback, `invoke(payload, element, variant)`: each
/// element is one inventory container — its list head at +8, its entry
/// count at +0x10 — and the lookup routine picks the cash item of the
/// walked variant out of it. Nonzero keeps the iteration going.
///
/// # Safety
/// Called by the title's `ForEach` during the walk; nothing in here may
/// panic or allocate beyond the fixed scan slots.
unsafe extern "win64" fn collect(payload: *const usize, element: usize, variant: u32) -> u32 {
    if payload.is_null() {
        return 1;
    }
    // SAFETY: the payload is the trainer's own callback object, live for
    // the whole iteration; its first slot is the scan pointer.
    let scan = unsafe { payload.read() } as *mut Scan;
    if scan.is_null() {
        return 1;
    }
    let mut list = [0u8; 8];
    let mut count = [0u8; 2];
    if !mem::read(element + 0x08, &mut list) || !mem::read(element + 0x10, &mut count) {
        return 1;
    }
    let list = usize::from_le_bytes(list);
    let count = u16::from_le_bytes(count);
    // SAFETY: the scan outlives the iteration and the lookup address is
    // the verified title routine.
    let scan = unsafe { &mut *scan };
    let lookup: ItemLookupFn = unsafe { std::mem::transmute(scan.lookup) };
    // SAFETY: as above; the list and count are the container's own.
    let item = unsafe { lookup(list, count, MONEY_ITEM, variant) };
    if item != 0 && (scan.count as usize) < scan.items.len() {
        scan.items[scan.count as usize] = item;
        scan.count += 1;
    }
    1
}

/// The checked image and the routines CptnMath's research gives for it.
pub struct Wallet {
    base: usize,
}

impl Wallet {
    /// The routines of build 1.0.2.1, checked by image size and first
    /// bytes — the same gate MetaPed's removal routines pass.
    pub fn checked(base: usize, size: u32) -> Result<Self, String> {
        if size != IMAGE_SIZE {
            return Err("Not in this executable: bank editing needs game build 1.0.2.1.".into());
        }
        for (rva, expected) in SIGS {
            let ok = mem::read_vec(base + rva, expected.len())
                .is_some_and(|bytes| bytes == expected);
            if !ok {
                return Err(format!(
                    "Not in this executable: the title's inventory walk at {rva:#x} was not found."
                ));
            }
        }
        Ok(Self { base })
    }

    /// Every cash item of `bucket` in the inventory of the owner object
    /// `ped` (the resolved player ped object), validated: each stack's
    /// definition type must be the cash item and its quantity plausible.
    /// The addresses and quantities come back in walk order; the first
    /// stack is the one the bank counts first.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn collect(&self, ped: usize, bucket: u32) -> Result<Vec<(usize, i64)>, String> {
        let mut raw_id = [0u8; 4];
        let mut raw_storage = [0u8; 8];
        if !mem::read(ped + 0x0C, &mut raw_id) || !mem::read(ped + 0x10, &mut raw_storage) {
            return Err("the character's inventory identity could not be read".into());
        }
        let id = u32::from_le_bytes(raw_id);
        let storage = u64::from_le_bytes(raw_storage);
        let ready: ReadyFn = unsafe { std::mem::transmute(self.base + READY_RVA) };
        // SAFETY: forwarded from this function's contract; a verified
        // title routine asked about the ped's own inventory.
        if unsafe { ready(id, storage) } == 0 {
            return Err("Not yet: the inventory isn't ready.".into());
        }
        let currency: CurrencyDefFn = unsafe { std::mem::transmute(self.base + CURRENCY_DEF_RVA) };
        // SAFETY: as above; the bucket hash is one of the three the
        // currency table holds.
        let def = unsafe { currency(bucket) };
        if def == 0 {
            return Err("the title does not know this currency".into());
        }
        let mut scan = Scan {
            lookup: self.base + ITEM_LOOKUP_RVA,
            count: 0,
            items: [0; 8],
        };
        let mut callback = Callback {
            payload: [0; 10],
            invoke: collect as *const () as usize,
            copy: self.base + COPY16_RVA,
            destroy: self.base + NOOP_RVA,
        };
        callback.payload[0] = &mut scan as *mut Scan as usize;
        let for_each: ForEachFn = unsafe { std::mem::transmute(self.base + FOR_EACH_RVA) };
        // SAFETY: as above; the callback object lives on this stack for
        // the whole call, exactly the in-place shape the iterator copies
        // and destroys with the title's own routines.
        unsafe { for_each(ped, def, &callback) };
        let mut out = Vec::new();
        for index in 0..scan.count as usize {
            let item = scan.items[index];
            if item == 0 {
                continue;
            }
            // Every stack must be what it is expected to be before a
            // byte is written: the definition's type is the cash item,
            // the quantity is finite and plausible.
            let Some(item_def) = mem::read_u64(item + DEF_OFF) else {
                return Err("a cash item's definition could not be read".into());
            };
            if item_def == 0 {
                return Err("a cash item has no definition".into());
            }
            let type_ = mem::read_u32(item_def as usize + DEF_TYPE_OFF).unwrap_or(0);
            if type_ != MONEY_ITEM {
                return Err(format!("a cash item failed its checks (type {type_:08X})"));
            }
            let quantity = mem::read_u64(item + QTY_OFF).unwrap_or(u64::MAX) as i64;
            if !(0..=1_000_000_000_000).contains(&quantity) {
                return Err("a cash item failed its checks (implausible quantity)".into());
            }
            out.push((item, quantity));
        }
        Ok(out)
    }

    /// The local player's physical entity, the way CptnMath resolves
    /// it: the information global's pointer, the ped handle at its
    /// +0x9C, the title's entity lookup. This — not the script-facing
    /// ped object — is what the inventory walk understands.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub unsafe fn player_entity(&self) -> Result<usize, String> {
        let info = mem::read_u64(self.base + INFO_RVA).ok_or("the player information is unreadable")?;
        if info == 0 {
            return Err("Not yet: there is no player in the world.".into());
        }
        let handle = mem::read_u32(info as usize + HANDLE_OFF).unwrap_or(0);
        if handle == 0 {
            return Err("Not yet: there is no player in the world.".into());
        }
        let entity_of: EntityFromHandleFn =
            unsafe { std::mem::transmute(self.base + ENTITY_FROM_HANDLE_RVA) };
        // SAFETY: forwarded from this function's contract; a verified
        // title routine answering its own entity table.
        let entity = unsafe { entity_of(handle) };
        (entity > 0x10000)
            .then_some(entity)
            .ok_or_else(|| "the player's entity was not found".into())
    }

    /// The bank balance as the title itself counts it — every bank
    /// stack plus a little more the stacks do not hold.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn bank_balance(&self) -> i64 {
        let f: BalanceFn = unsafe { std::mem::transmute(self.base + BANK_GETTER_RVA) };
        // SAFETY: forwarded from this function's contract.
        unsafe { f() }
    }

    /// Sets the bank bucket's total to `target` by writing the cash
    /// items' quantities directly, in the terms of the title's own bank
    /// getter: it sums every stack and counts a little more — that part
    /// is left alone, so the stacks are written to make the getter say
    /// exactly `target`. Returns what the getter said before and after.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub unsafe fn set_bank(&self, target: i64) -> Result<(i64, i64), String> {
        if target < 1 {
            // Never empty a stack to zero: the title may delete the
            // item, and then there is nothing left to change.
            return Err("the bank can't be emptied below $1 (an emptied item is deleted)".into());
        }
        let target = target.min(BANK_CAP);
        // SAFETY: forwarded from this function's contract.
        let entity = unsafe { self.player_entity() }?;
        let stacks = unsafe { self.collect(entity, BANK_BUCKET) }?;
        if stacks.is_empty() {
            return Err(
                "no bank item yet: the account is empty, the bank has nothing to grow".into(),
            );
        }
        // SAFETY: as above.
        let now = unsafe { self.bank_balance() };
        let sum: i64 = stacks.iter().map(|(_, q)| q).sum();
        // What the title counts beyond the stacks — the bank getter sums
        // every stack and a little more — is left alone, so the written
        // stacks must make up `target - extra` between them.
        let extra = now - sum;
        let want_total = target - extra;
        let mut new_quantities: Vec<i64> = stacks.iter().map(|(_, q)| *q).collect();
        let delta = want_total - sum;
        if spread(&mut new_quantities, delta).is_none() {
            return Err("the bank's stacks can't go that low".into());
        }
        for (index, &(item, quantity)) in stacks.iter().enumerate() {
            if new_quantities[index] == quantity {
                continue;
            }
            if !mem::write(item + QTY_OFF, &new_quantities[index].to_le_bytes()) {
                return Err("the balance write failed".into());
            }
        }
        // SAFETY: as above; what the title really shows now.
        let after = unsafe { self.bank_balance() };
        Ok((now, after))
    }
}

/// The write distribution, pure: growth lands on the first stack
/// (BuckMe, the main account); a reduction is spread over the stacks
/// from the last one back — savings first — and every stack keeps at
/// least 1, since the title may delete an emptied item. `None` when
/// the reduction is more than the stacks can spare.
fn spread(quantities: &mut [i64], delta: i64) -> Option<()> {
    if delta >= 0 {
        quantities[0] += delta;
        return Some(());
    }
    let mut cut = -delta;
    for k in (0..quantities.len()).rev() {
        if cut == 0 {
            break;
        }
        let take = (quantities[k] - 1).min(cut);
        if take > 0 {
            quantities[k] -= take;
            cut -= take;
        }
    }
    (cut == 0).then_some(())
}

#[cfg(test)]
mod tests {
    use super::spread;

    #[test]
    fn growth_lands_on_the_first_stack() {
        let mut q = [100, 50];
        assert_eq!(spread(&mut q, 40), Some(()));
        assert_eq!(q, [140, 50]);
    }

    #[test]
    fn a_small_reduction_comes_off_the_last_stack_first() {
        let mut q = [100, 50];
        assert_eq!(spread(&mut q, -30), Some(()));
        assert_eq!(q, [100, 20]);
    }

    #[test]
    fn a_big_reduction_flows_backwards_but_keeps_one_per_stack() {
        let mut q = [100, 50, 10];
        // 68 spare: 9 in the last, 49 in the middle, 10 of the first.
        assert_eq!(spread(&mut q, -68), Some(()));
        assert_eq!(q, [90, 1, 1]);
    }

    #[test]
    fn a_reduction_past_every_spare_dollar_is_refused() {
        let mut q = [5, 5];
        assert_eq!(spread(&mut q, -9), None);
    }

    #[test]
    fn exact_emptying_to_ones_is_allowed() {
        let mut q = [5, 5];
        assert_eq!(spread(&mut q, -8), Some(()));
        assert_eq!(q, [1, 1]);
    }
}
