// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Arabic on a painter that only puts glyphs left to right: the letters
//! take their joined shapes (the presentation forms) and the line is put
//! into the order it is seen in. Everything else goes through untouched.

use std::borrow::Cow;

/// Each letter's presentation forms from U+0621 on: the isolated one and
/// how many forms follow it (2: isolated and final; 4: also initial and
/// medial). (0, 0) where there is none.
const FORMS: [(u16, u8); 42] = [
    (0xFE80, 1), (0xFE81, 2), (0xFE83, 2), (0xFE85, 2), (0xFE87, 2), (0xFE89, 4), (0xFE8D, 2),
    (0xFE8F, 4), (0xFE93, 2), (0xFE95, 4), (0xFE99, 4), (0xFE9D, 4), (0xFEA1, 4), (0xFEA5, 4),
    (0xFEA9, 2), (0xFEAB, 2), (0xFEAD, 2), (0xFEAF, 2), (0xFEB1, 4), (0xFEB5, 4), (0xFEB9, 4),
    (0xFEBD, 4), (0xFEC1, 4), (0xFEC5, 4), (0xFEC9, 4), (0xFECD, 4), (0, 0), (0, 0), (0, 0),
    (0, 0), (0, 0), (0, 0), (0xFED1, 4), (0xFED5, 4), (0xFED9, 4), (0xFEDD, 4), (0xFEE1, 4),
    (0xFEE5, 4), (0xFEE9, 4), (0xFEED, 2), (0xFEEF, 2), (0xFEF1, 4),
];

const TATWEEL: char = '\u{640}';
const LAM: char = '\u{644}';

fn forms(c: char) -> Option<(u16, u8)> {
    let at = (c as u32).checked_sub(0x621)? as usize;
    FORMS.get(at).copied().filter(|&(first, _)| first != 0)
}

/// Whether the letter joins the one after it.
fn joins_next(c: char) -> bool {
    c == TATWEEL || forms(c).is_some_and(|(_, n)| n == 4)
}

/// Whether the letter joins the one before it.
fn joins_previous(c: char) -> bool {
    c == TATWEEL || forms(c).is_some_and(|(_, n)| n >= 2)
}

/// The vowel marks: they take no room of their own, and are left out.
fn mark(c: char) -> bool {
    matches!(c, '\u{610}'..='\u{61a}' | '\u{64b}'..='\u{65f}' | '\u{670}')
}

/// The ligature lam makes with the alef after it, isolated form.
fn lam_alef(next: char) -> Option<u32> {
    match next {
        '\u{622}' => Some(0xFEF5),
        '\u{623}' => Some(0xFEF7),
        '\u{625}' => Some(0xFEF9),
        '\u{627}' => Some(0xFEFB),
        _ => None,
    }
}

/// The letters in their joined shapes, still in the order typed.
fn shape(text: &str) -> Vec<char> {
    let letters: Vec<char> = text.chars().filter(|&c| !mark(c)).collect();
    let mut out = Vec::with_capacity(letters.len());
    let mut i = 0;
    while i < letters.len() {
        let c = letters[i];
        let joined_before = i > 0 && joins_next(letters[i - 1]) && joins_previous(c);
        if c == LAM
            && let Some(isolated) = letters.get(i + 1).copied().and_then(lam_alef)
        {
            let code = isolated + u32::from(joined_before);
            out.push(char::from_u32(code).unwrap_or(c));
            i += 2;
            continue;
        }
        match forms(c) {
            Some((first, count)) => {
                let joined_after = joins_next(c) && letters.get(i + 1).is_some_and(|&n| joins_previous(n));
                let offset = match (joined_before && count >= 2, joined_after && count == 4) {
                    (false, false) => 0,
                    (true, false) => 1,
                    (false, true) => 2,
                    (true, true) => 3,
                };
                out.push(char::from_u32(u32::from(first) + offset).unwrap_or(c));
            }
            None => out.push(c),
        }
        i += 1;
    }
    out
}

fn arabic(c: char) -> bool {
    matches!(c, '\u{600}'..='\u{6ff}' | '\u{fe70}'..='\u{fefc}')
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Right,
    Left,
    Neutral,
}

fn side(c: char) -> Side {
    // The Arabic comma, semicolon and question mark go with the words.
    if arabic(c) && !matches!(c, '\u{660}'..='\u{669}') {
        Side::Right
    } else if c.is_alphanumeric() {
        Side::Left
    } else {
        Side::Neutral
    }
}

fn mirrored(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '\u{ab}' => '\u{bb}',
        '\u{bb}' => '\u{ab}',
        '\u{2039}' => '\u{203a}',
        '\u{203a}' => '\u{2039}',
        c => c,
    }
}

/// Whether a line needs any of this.
pub fn needed(text: &str) -> bool {
    text.chars().any(arabic)
}

/// `text` as the eye reads it from left to right. A line with no Arabic
/// comes back as it is.
pub fn visual(text: &str) -> Cow<'_, str> {
    if !needed(text) || text.chars().any(|c| ('\u{fe70}'..='\u{fefc}').contains(&c)) {
        return Cow::Borrowed(text);
    }
    let letters = shape(text);
    let mut sides: Vec<Side> = letters.iter().map(|&c| side(c)).collect();
    // A sign stuck to a number or a Latin word belongs to it (100%, -5, F6+).
    for i in 0..letters.len() {
        let c = letters[i];
        let stuck = |j: usize| letters.get(j).is_some_and(|&n| n.is_ascii_digit());
        if matches!(c, '%' | '+' | '-' | '\u{b0}') && (stuck(i + 1) || (i > 0 && stuck(i - 1))) {
            sides[i] = Side::Left;
        }
    }
    // What is left neutral takes its neighbours' side when they agree,
    // else the line's own: right to left.
    let mut i = 0;
    while i < sides.len() {
        if sides[i] != Side::Neutral {
            i += 1;
            continue;
        }
        let start = i;
        while i < sides.len() && sides[i] == Side::Neutral {
            i += 1;
        }
        let before = start.checked_sub(1).map(|j| sides[j]);
        let after = sides.get(i).copied();
        let side = if before == Some(Side::Left) && after == Some(Side::Left) {
            Side::Left
        } else {
            Side::Right
        };
        sides[start..i].fill(side);
    }
    // Right to left as a whole, each left-to-right stretch kept readable.
    let mut out = String::with_capacity(text.len() * 2);
    let mut end = letters.len();
    while end > 0 {
        let side = sides[end - 1];
        let mut start = end - 1;
        while start > 0 && sides[start - 1] == side {
            start -= 1;
        }
        if side == Side::Left {
            out.extend(&letters[start..end]);
        } else {
            out.extend(letters[start..end].iter().rev().map(|&c| mirrored(c)));
        }
        end = start;
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_scripts_are_left_alone() {
        for s in ["", "God mode (100%)", "Бог", "无敌模式"] {
            assert!(matches!(visual(s), Cow::Borrowed(_)), "{s}");
        }
    }

    #[test]
    fn letters_join_and_the_line_reads_from_the_right() {
        // beh + beh + beh: initial, medial, final; seen right to left.
        assert_eq!(visual("\u{628}\u{628}\u{628}"), "\u{fe90}\u{fe92}\u{fe91}");
        // An alef joins only what comes before it.
        assert_eq!(visual("\u{628}\u{627}\u{628}"), "\u{fe8f}\u{fe8e}\u{fe91}");
        // Lam and alef make one shape, joined or not.
        assert_eq!(visual("\u{644}\u{627}"), "\u{fefb}");
        assert_eq!(visual("\u{628}\u{644}\u{627}"), "\u{fefc}\u{fe91}");
        // Vowel marks are left out.
        assert_eq!(visual("\u{628}\u{64e}"), "\u{fe8f}");
    }

    #[test]
    fn numbers_and_latin_words_keep_their_order() {
        let beh = '\u{fe8f}';
        assert_eq!(visual("\u{628} 100%"), format!("100% {beh}"));
        assert_eq!(visual("\u{628} (F6 + 2)"), format!("(F6 + 2) {beh}"));
        assert_eq!(visual("Ctrl+F \u{628}"), format!("{beh} Ctrl+F"));
    }
}
