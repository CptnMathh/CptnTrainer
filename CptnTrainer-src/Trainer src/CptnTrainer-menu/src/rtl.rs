// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Arabic text for a painter that draws one glyph per character, left to right: letters are
//! joined into their presentation forms, then the line is put in visual order.
//!
//! Strings stay in logical order everywhere else. [`visual`] runs at the two places that
//! turn text into pixels or widths (`Canvas::text` and `Atlas::measure`) and must not be
//! applied to its own output. Text without Arabic comes back untouched and unallocated.

use std::borrow::Cow;

/// The presentation forms the shaper can produce: U+FE80 to U+FEFC.
pub const FORMS: std::ops::RangeInclusive<u32> = 0xfe80..=0xfefc;
/// Arabic characters drawn as they are: comma, semicolon, question mark, tatweel.
pub const MARKS: [char; 4] = ['\u{60c}', '\u{61b}', '\u{61f}', '\u{640}'];

/// The isolated form of an Arabic letter, and whether it joins the letter
/// after it (the four forms then follow each other: isolated, final,
/// initial, medial; the others have the first two only).
fn letter(c: char) -> Option<(u32, bool)> {
    Some(match c {
        '\u{621}' => (0xfe80, false),
        '\u{622}' => (0xfe81, false),
        '\u{623}' => (0xfe83, false),
        '\u{624}' => (0xfe85, false),
        '\u{625}' => (0xfe87, false),
        '\u{626}' => (0xfe89, true),
        '\u{627}' => (0xfe8d, false),
        '\u{628}' => (0xfe8f, true),
        '\u{629}' => (0xfe93, false),
        // teh to khah: four forms each, in alphabet order.
        '\u{62a}'..='\u{62e}' => (0xfe95 + (c as u32 - 0x62a) * 4, true),
        // dal to zain: two forms each.
        '\u{62f}'..='\u{632}' => (0xfea9 + (c as u32 - 0x62f) * 2, false),
        // seen to ghain, then feh to heh: four forms each.
        '\u{633}'..='\u{63a}' => (0xfeb1 + (c as u32 - 0x633) * 4, true),
        '\u{641}'..='\u{647}' => (0xfed1 + (c as u32 - 0x641) * 4, true),
        '\u{648}' => (0xfeed, false),
        '\u{649}' => (0xfeef, false),
        '\u{64a}' => (0xfef1, true),
        _ => return None,
    })
}

/// The isolated lam-alef ligature for the alef `c`; its final form is next.
fn lam_alef(c: char) -> Option<u32> {
    Some(match c {
        '\u{622}' => 0xfef5,
        '\u{623}' => 0xfef7,
        '\u{625}' => 0xfef9,
        '\u{627}' => 0xfefb,
        _ => return None,
    })
}

/// Vowel signs: the painter has no mark placement, so they are left out.
fn is_vowel_sign(c: char) -> bool {
    matches!(c, '\u{64b}'..='\u{652}' | '\u{670}')
}

fn is_arabic(c: char) -> bool {
    matches!(c, '\u{600}'..='\u{6ff}' | '\u{fe70}'..='\u{fefc}')
}

/// Joins the letters: every Arabic letter becomes its presentation form.
fn shape(text: &str) -> Vec<char> {
    let src: Vec<char> = text.chars().filter(|&c| !is_vowel_sign(c)).collect();
    let mut out = Vec::with_capacity(src.len());
    // Whether the previous character reaches out to this one.
    let mut joined = false;
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        let Some((form, dual)) = letter(c) else {
            joined = c == '\u{640}';
            out.push(c);
            i += 1;
            continue;
        };
        if c == '\u{644}'
            && let Some(lig) = src.get(i + 1).copied().and_then(lam_alef)
        {
            out.push(char::from_u32(lig + u32::from(joined)).unwrap_or(c));
            joined = false;
            i += 2;
            continue;
        }
        // Hamza alone never joins; every other letter takes a join on its right.
        let back = joined && c != '\u{621}';
        let ahead = dual
            && src
                .get(i + 1)
                .is_some_and(|&n| n == '\u{640}' || (n != '\u{621}' && letter(n).is_some()));
        out.push(char::from_u32(form + u32::from(back) + 2 * u32::from(ahead)).unwrap_or(c));
        joined = ahead;
        i += 1;
    }
    out
}

/// How a character runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    Right,
    Left,
    Number,
    Neutral,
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
        c => c,
    }
}

/// `text` as the painter draws it, first character leftmost. A line with any
/// Arabic reads right to left: Latin words and numbers keep their own order
/// inside it, brackets turn around. This is the bidirectional algorithm
/// (UAX #9) cut down to one right-to-left paragraph without nesting.
pub fn visual(text: &str) -> Cow<'_, str> {
    if !text.chars().any(is_arabic) {
        return Cow::Borrowed(text);
    }
    let chars = shape(text);
    let n = chars.len();
    let mut run: Vec<Run> = chars
        .iter()
        .map(|&c| {
            if is_arabic(c) {
                Run::Right
            } else if c.is_ascii_digit() {
                Run::Number
            } else if c.is_alphabetic() {
                Run::Left
            } else {
                Run::Neutral
            }
        })
        .collect();
    // Signs that belong to a number: separators between digits, a sign
    // before one, a unit mark on either side.
    for i in 0..n {
        if run[i] != Run::Neutral {
            continue;
        }
        let before = i > 0 && run[i - 1] == Run::Number;
        let after = i + 1 < n && run[i + 1] == Run::Number;
        let opens = i == 0 || chars[i - 1] == ' ' || chars[i - 1] == '(';
        let part = match chars[i] {
            '.' | ',' | ':' | '/' => before && after,
            '-' | '+' => after && (before || opens),
            '%' | '$' | '\u{b0}' | '\u{20ac}' => before || after,
            _ => false,
        };
        if part {
            run[i] = Run::Number;
        }
    }
    // A path or variable's own signs stay with its Latin letters.
    for i in 0..n {
        if run[i] == Run::Neutral && matches!(chars[i], '%' | '\\' | '_' | '.') {
            let latin = |k: usize| run.get(k) == Some(&Run::Left);
            let ends = i + 1 >= n || chars[i + 1] == ' ';
            if latin(i + 1) && (i == 0 || run[i - 1] != Run::Right)
                || (i > 0 && latin(i - 1) && !(chars[i] == '.' && ends))
            {
                run[i] = Run::Left;
            }
        }
    }
    // A number after Latin text belongs to it ("F6 + 1", "GTA 6").
    let mut strong = Run::Right;
    for r in run.iter_mut() {
        match *r {
            Run::Number if strong == Run::Left => *r = Run::Left,
            Run::Left | Run::Right => strong = *r,
            _ => {}
        }
    }
    // Neutrals take the direction they sit between, else the line's own.
    let mut i = 0;
    while i < n {
        if run[i] != Run::Neutral {
            i += 1;
            continue;
        }
        let from = i;
        while i < n && run[i] == Run::Neutral {
            i += 1;
        }
        let inside = from > 0 && i < n && run[from - 1] == Run::Left && run[i] == Run::Left;
        run[from..i].fill(if inside { Run::Left } else { Run::Right });
    }
    // Right-to-left runs come out reversed, the others as they are.
    let mut out = String::with_capacity(text.len() + 8);
    let mut end = n;
    while end > 0 {
        let ltr = run[end - 1] != Run::Right;
        let mut start = end - 1;
        while start > 0 && (run[start - 1] != Run::Right) == ltr {
            start -= 1;
        }
        if ltr {
            out.extend(&chars[start..end]);
        } else {
            out.extend(chars[start..end].iter().rev().map(|&c| mirrored(c)));
        }
        end = start;
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_without_arabic_is_untouched() {
        for text in ["", "Player", "x1.5 (F2)", "设置", "Türkçe"] {
            assert!(matches!(visual(text), Cow::Borrowed(t) if t == text));
        }
    }

    #[test]
    fn letters_join_and_the_line_reverses() {
        // seen initial, lam medial, alef final would be a ligature: salam.
        assert_eq!(visual("سلام"), "\u{fee1}\u{fefc}\u{feb3}");
        // A letter that does not reach forward breaks the word.
        assert_eq!(visual("دار"), "\u{fead}\u{fe8d}\u{fea9}");
        // beh, yeh, teh: initial, medial, final.
        assert_eq!(visual("بيت"), "\u{fe96}\u{fef4}\u{fe91}");
        // Vowel signs are dropped, the join goes through them.
        assert_eq!(visual("بَيت"), visual("بيت"));
        // Hamza neither joins nor is joined.
        assert_eq!(visual("شيء"), "\u{fe80}\u{fef2}\u{feb7}");
    }

    #[test]
    fn latin_and_numbers_keep_their_order() {
        let d = "\u{fea9}";
        assert_eq!(visual("د F6 + 1"), format!("F6 + 1 {d}"));
        assert_eq!(visual("د 10-20 د"), format!("{d} 10-20 {d}"));
        assert_eq!(visual("د -100%"), format!("-100% {d}"));
        assert_eq!(visual("د (F2)."), format!(".(F2) {d}"));
        assert_eq!(visual("< د >"), format!("< {d} >"));
        assert_eq!(visual("د 5 / 12"), format!("12 / 5 {d}"));
        assert_eq!(visual("د %LOCALAPPDATA%\\a.log د"), format!("{d} %LOCALAPPDATA%\\a.log {d}"));
    }

    #[test]
    fn every_letter_shapes_into_the_drawable_forms() {
        for c in ('\u{621}'..='\u{63a}').chain('\u{641}'..='\u{64a}') {
            for text in [format!("{c}"), format!("ب{c}"), format!("{c}ب"), format!("ب{c}ب")] {
                assert!(
                    visual(&text).chars().all(|g| FORMS.contains(&(g as u32))),
                    "{c:?} in {text:?}"
                );
            }
        }
    }
}
