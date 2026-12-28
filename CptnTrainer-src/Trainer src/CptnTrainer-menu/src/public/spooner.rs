// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Stands in for Editor Mode in a build made without its sources.

use std::sync::atomic::AtomicBool;

use crate::overlay::Cmd;

pub static DIRTY: AtomicBool = AtomicBool::new(false);

pub fn editor_on() -> bool {
    false
}
pub fn set_editor(_on: bool) {}
pub fn toggle_from_menu() -> String {
    String::new()
}
pub fn editor_blocks(_vk: i32) -> bool {
    false
}
pub fn close_menu_soon() {}
pub fn take_close_menu() -> bool {
    false
}
pub fn status(_text: &'static str) {}
pub fn refuse(text: &'static str) {
    refused(crate::lang::tr(text).to_owned());
}
pub fn refused(text: String) {
    crate::logfile::note("objects: ", &text);
    crate::toast::say(crate::toast::From::Game, crate::toast::Kind::Error, text);
}
pub fn note(text: String) {
    crate::logfile::note("objects: ", &text);
}
pub fn hud(_cmds: &mut Vec<Cmd>, _wide: f32) {}
pub fn cards() -> Vec<crate::toast::Card> {
    Vec::new()
}
pub fn corner(wide: f32) -> (f32, f32) {
    (wide, 1080.0)
}
pub fn current_scene() -> String {
    String::new()
}

pub(crate) mod keys {
    pub fn key(_id: &str) -> u8 {
        0
    }
}

pub(crate) mod catalog {
    /// What the game has to make for an object.
    #[allow(dead_code)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Body {
        Prop,
        Vehicle,
        Ped,
    }

    pub(crate) fn body(_key: u64) -> Body {
        Body::Prop
    }

    pub(crate) fn categories() -> &'static [&'static str] {
        &[]
    }
}
