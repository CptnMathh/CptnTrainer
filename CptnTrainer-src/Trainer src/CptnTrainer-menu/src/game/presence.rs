// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Whether the game is calm enough for the pinned rows to come back: nothing
//! here touches the title, so it can be tested.

use std::time::{Duration, Instant};

/// Calm this long before the pinned rows are written.
const CALM: Duration = Duration::from_secs(3);
/// Where the cutscenes cannot be read, the wait before going on without.
const UNTOLD: Duration = Duration::from_secs(60);

/// Whether the game has been calm for a while: no black screen, no cutscene,
/// no change of character.
pub struct Calm {
    calm: Option<Instant>,
    untold: Option<Instant>,
}

impl Calm {
    pub const fn new() -> Calm {
        Calm { calm: None, untold: None }
    }

    /// One look. `cutscene`: whether one plays, `None` when not known.
    pub fn look(&mut self, now: Instant, busy: bool, cutscene: Option<bool>) -> bool {
        if busy || cutscene == Some(true) {
            *self = Calm::new();
            return false;
        }
        let (since, long) = if cutscene.is_some() {
            self.untold = None;
            (&mut self.calm, CALM)
        } else {
            // Rows already coming back are not stopped by one late read.
            if self.calm.is_some_and(|at| now.duration_since(at) >= CALM) {
                return true;
            }
            (&mut self.untold, UNTOLD)
        };
        now.duration_since(*since.get_or_insert(now)) >= long
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_wait_for_a_calm_game() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let mut calm = Calm::new();
        assert!(!calm.look(at(0), false, Some(false)));
        assert!(!calm.look(at(2), true, Some(false)));
        assert!(!calm.look(at(4), false, Some(false)));
        assert!(!calm.look(at(6), false, Some(true)));
        assert!(!calm.look(at(100), false, Some(false)));
        assert!(calm.look(at(103), false, Some(false)));
        assert!(calm.look(at(104), false, None));
        assert!(!calm.look(at(105), false, Some(true)));
        // Not known: a minute, then on without it.
        assert!(!calm.look(at(106), false, None));
        assert!(!calm.look(at(165), false, None));
        assert!(calm.look(at(166), false, None));
    }
}
