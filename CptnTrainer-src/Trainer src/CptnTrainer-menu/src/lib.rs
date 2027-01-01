// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The menu library's root: its modules and the few entry points the injected DLL calls
//! (`is_open`, `game_side_start`, `work`, `shutdown`).
//!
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

pub mod actions;
pub mod emotewheel;
mod holdkey;
mod app;
#[cfg(windows)]
pub mod cursorclip;
pub mod dones;
pub mod font;
#[cfg(windows)]
pub(crate) mod game;
mod gaugekit;
pub(crate) mod gauges;
#[cfg(windows)]
pub mod gdi;
pub mod input;
pub mod knobs;
pub mod lang;
pub mod logfile;
pub mod model;
#[cfg_attr(not(visuals), path = "public/horizon.rs")]
pub mod horizon;
pub mod rtl;
#[cfg_attr(not(visuals), path = "public/nova.rs")]
pub mod nova;
pub mod mods;
pub mod installed;
pub mod crashguard;
pub mod vehshop;
#[cfg_attr(not(editor), path = "public/spooner.rs")]
pub mod spooner;
#[cfg_attr(not(editor), path = "public/scenes.rs")]
pub mod scenes;
#[cfg_attr(not(editor), path = "public/race.rs")]
pub mod race;
pub mod overlay;
pub mod paint;
pub mod peds;
pub mod perf;
pub mod png;
pub mod pins;
pub mod discord;
#[cfg(windows)]
pub mod poll;
pub mod previews;
mod privcrypto;
mod privkey;
pub mod vstats;
mod wheelgfx;
pub(crate) mod later;
pub mod probe;
pub mod settings;
pub mod spots;
#[cfg_attr(not(editor), path = "public/thumbs.rs")]
pub mod thumbs;
pub mod sysinfo;
pub mod toast;
pub mod tree;
mod vector;
pub mod vehicles;
#[cfg(feature = "winmac-native")]
pub mod winmac;

pub use app::{
    App, Frame, VISIBLE, enabled, frame, game_side_failed, is_open, preview, scale_for,
    set_height, set_output, set_trainer, start, system_fonts, trainer_enabled, world_reached,
    request_activation, waiting_activation,
};
#[cfg(windows)]
pub use app::game_side_start;
pub use knobs::{DRAW, LUA_DRAW, SHOT, work};

/// Stops every thread the trainer started and waits for them — the
/// injected build calls it before it restores what it hooked and unloads
/// itself. Answers whether the title is clean (its call site restored);
/// `false` means this module must stay loaded. Safe to call once; a
/// second call finds nothing running.
pub fn shutdown() -> bool {
    app::shutdown();
    #[cfg(windows)]
    {
        let clean = game::shutdown();
        // Last: the way out of the game side may still save something.
        later::finish();
        clean
    }
    #[cfg(not(windows))]
    {
        true
    }
}
