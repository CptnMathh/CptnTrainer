// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The Editor Mode's game side, absent from this build: the pump's calls
//! into it do nothing.

use super::*;

#[allow(clippy::unused_self)]
impl Game {
    /// The spawn machines the guns and the rains feed: the vehicles are
    /// polled here, the objects from inside a script thread.
    pub(super) unsafe fn spooner_tick(&self, frame: u64) {
        // SAFETY: the vehicle creates' own poll, on the title's thread.
        unsafe { self.veh_spawn_poll(frame) };
        static QUEUED_AT: AtomicU64 = AtomicU64::new(0);
        if OBJ_SPAWN_JOBS.lock().unwrap_or_else(|e| e.into_inner()).is_empty() || !scriptthread::open() {
            return;
        }
        let since = QUEUED_AT.load(Ordering::Relaxed);
        // A job no thread took within ten seconds was dropped: ask again.
        if since != 0 && frame.wrapping_sub(since) < 900 {
            return;
        }
        QUEUED_AT.store(frame.max(1), Ordering::Relaxed);
        scriptthread::post(Want::Script, move |_| {
            QUEUED_AT.store(0, Ordering::Relaxed);
            if let Some(game) = GAME.get() {
                // SAFETY: inside a script thread, the natives' own place.
                unsafe { game.spooner_job(frame) };
            }
        });
    }
    pub(super) unsafe fn spooner_job(&self, frame: u64) {
        // SAFETY: on the game's script thread.
        unsafe { self.obj_spawn_poll(frame) };
    }
    pub(super) unsafe fn editor_landed(&self, _obj: [u64; 2], _spec: ObjSpec) {}
    pub(super) unsafe fn mobile_landed(&self, _obj: [u64; 2], _spec: ObjSpec) {}
    pub(super) unsafe fn ghost_landed(&self, _obj: [u64; 2], _spec: ObjSpec) {}
}

pub fn race_poll() {}
pub fn race_toggle() -> Result<String, String> {
    Err("Editor Mode is not part of this build.".into())
}
