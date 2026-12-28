// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! The title's limit on the cursor (`ClipCursor`), lifted while a screen of
//! the trainer has the mouse and put back when it lets go.

use std::sync::{Mutex, PoisonError};

use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ClipCursor, GetClipCursor, GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN,
};

/// Left, top, right, bottom, on the screen.
type Corners = (i32, i32, i32, i32);

/// The limit to put back, and where the title's window was then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lifted {
    limit: Corners,
    window: Option<Corners>,
}

static LIFTED: Mutex<Option<Lifted>> = Mutex::new(None);

fn lifted() -> std::sync::MutexGuard<'static, Option<Lifted>> {
    LIFTED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Frees the cursor, and remembers the limit it had. Only with the title in
/// front: the limit is otherwise another window's.
pub fn lift() {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: plain queries, and a call with a null rectangle (no limit).
    let (known, screen) = unsafe {
        let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let (w, h) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
        (GetClipCursor(&mut r) != 0, (x, y, x + w, y + h))
    };
    let now = (r.left, r.top, r.right, r.bottom);
    if known && limits(now, screen) {
        *lifted() = Some(Lifted { limit: now, window: crate::knobs::game_rect() });
    }
    // SAFETY: as above.
    unsafe { ClipCursor(std::ptr::null()) };
}

/// The title set its limit itself (`None`: no limit). While the trainer has
/// the mouse it is kept for later; otherwise the title's word stands and
/// nothing is owed any more.
pub fn title_asked(limit: Option<Corners>, trainer_has_mouse: bool) {
    *lifted() = limit
        .filter(|_| trainer_has_mouse)
        .map(|limit| Lifted { limit, window: crate::knobs::game_rect() });
}

/// Puts the limit back, once. Only with the title in front.
pub fn give_back() {
    let owed = lifted().take();
    if let Some((left, top, right, bottom)) = owed.and_then(|o| still_right(o, crate::knobs::game_rect())) {
        // SAFETY: a rectangle of ours, read during the call.
        unsafe { ClipCursor(&RECT { left, top, right, bottom }) };
    }
}

/// Whether `now` keeps the cursor from a part of the screen.
fn limits(now: Corners, screen: Corners) -> bool {
    now.0 > screen.0 || now.1 > screen.1 || now.2 < screen.2 || now.3 < screen.3
}

/// The limit, unless the window has moved or changed size since: it would
/// hold the cursor in the wrong place, and the title sets a new one.
fn still_right(owed: Lifted, window: Option<Corners>) -> Option<Corners> {
    (owed.window == window).then_some(owed.limit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_real_limit_is_remembered() {
        let screen = (-1920, 0, 1920, 1080);
        assert!(!limits(screen, screen));
        assert!(limits((0, 0, 1920, 1080), screen));
        assert!(limits((960, 540, 961, 541), screen));
    }

    #[test]
    fn a_limit_goes_back_only_to_a_window_that_stayed_put() {
        let owed = Lifted { limit: (10, 10, 90, 90), window: Some((0, 0, 100, 100)) };
        assert_eq!(still_right(owed, Some((0, 0, 100, 100))), Some((10, 10, 90, 90)));
        assert_eq!(still_right(owed, Some((50, 0, 150, 100))), None);
        assert_eq!(still_right(owed, None), None);
    }

    #[test]
    fn the_titles_last_word_is_the_one_kept() {
        title_asked(Some((1, 2, 3, 4)), true);
        assert_eq!(lifted().map(|l| l.limit), Some((1, 2, 3, 4)));
        // It frees the cursor itself, or has the mouse and limits it again.
        title_asked(None, true);
        assert_eq!(*lifted(), None);
        title_asked(Some((1, 2, 3, 4)), true);
        title_asked(Some((5, 6, 7, 8)), false);
        assert_eq!(*lifted(), None);
    }
}
