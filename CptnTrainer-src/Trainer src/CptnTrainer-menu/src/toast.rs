// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Everything the trainer says to the player: one stack of cards in the
//! bottom right corner, all drawn like the emotes pack's download bar. What
//! is told once (a result, a refusal, a wait) leaves by itself, its track
//! emptying with the time left; what lasts (a download, the noclip keys)
//! comes as a [`Card`] made afresh for each frame.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::lang::{tr, upper};
use crate::overlay::Cmd;
use crate::paint::Colour;

pub const PINK: Colour = [255, 62, 150, 255];
pub const ORANGE: Colour = [255, 150, 52, 255];
pub const TEAL: Colour = [64, 224, 208, 255];
pub const RED: Colour = [255, 96, 96, 255];

/// What a message is; it gives the card its colour, title and time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Info,
    Error,
    Wait,
}

/// Who speaks. The game side's messages pile up; each of the others only
/// has its latest on screen, or holding a key would fill the corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Game,
    Menu,
    Editor,
    Race,
}

/// The track under a card's text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    None,
    /// The share left or done, 0 to 1.
    Share(f32),
    /// The same with its percentage beside the title.
    Percent(f32),
    /// No count: a stretch slides along.
    Slide,
}

/// One card, as it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub title: String,
    /// Under the title, wrapped; `\n` starts a line. May be empty.
    pub body: String,
    pub accent: Colour,
    pub track: Track,
    /// Small, under the track. May be empty.
    pub note: String,
}

struct Message {
    from: From,
    kind: Kind,
    text: String,
    at: Instant,
    life: Duration,
}

/// The game side's messages on screen at once, at most.
const PILE: usize = 4;

struct Board(Vec<Message>);

impl Board {
    fn say(&mut self, from: From, kind: Kind, text: String, life: Duration, now: Instant) {
        // The same words again only start their time again.
        self.0.retain(|m| {
            m.from != from || (from == From::Game && m.text != text && now.duration_since(m.at) < m.life)
        });
        if from == From::Game && self.0.iter().filter(|m| m.from == from).count() >= PILE
            && let Some(oldest) = self.0.iter().position(|m| m.from == from)
        {
            self.0.remove(oldest);
        }
        self.0.push(Message { from, kind, text, at: now, life });
    }

    /// The cards to draw now, the newest first.
    fn cards(&mut self, now: Instant) -> Vec<Card> {
        self.0.retain(|m| now.duration_since(m.at) < m.life);
        self.0.iter().rev().map(|m| card(m, now)).collect()
    }
}

static BOARD: Mutex<Board> = Mutex::new(Board(Vec::new()));
/// Counts the messages, for the HUD thread to wake on a new one.
static SAID: AtomicU64 = AtomicU64::new(0);

/// Says `text`, for as long as it takes to read.
pub fn say(from: From, kind: Kind, text: impl Into<String>) {
    let text = text.into();
    let life = reading_time(kind, &text);
    say_for(from, kind, text, life);
}

/// Says `text` for `life`.
pub fn say_for(from: From, kind: Kind, text: impl Into<String>, life: Duration) {
    let text = text.into();
    if text.trim().is_empty() {
        return;
    }
    BOARD.lock().unwrap_or_else(|e| e.into_inner()).say(from, kind, text, life, Instant::now());
    SAID.fetch_add(1, Ordering::Release);
}

/// How many messages were said since the start.
pub fn said() -> u64 {
    SAID.load(Ordering::Acquire)
}

/// The messages still up, the newest first.
pub fn cards() -> Vec<Card> {
    BOARD.lock().unwrap_or_else(|e| e.into_inner()).cards(Instant::now())
}

fn reading_time(kind: Kind, text: &str) -> Duration {
    let base = match kind {
        Kind::Info => 4000,
        Kind::Error => 6000,
        Kind::Wait => 8000,
    };
    let long = text.chars().count().saturating_sub(60).min(120) as u64;
    Duration::from_millis(base + long * 35)
}

fn card(m: &Message, now: Instant) -> Card {
    let (title, accent) = match (m.kind, m.from) {
        (Kind::Error, _) => (tr("Error"), RED),
        (Kind::Wait, _) => (tr("Please wait"), ORANGE),
        (Kind::Info, From::Editor) => (tr("Editor"), TEAL),
        (Kind::Info, From::Race) => (tr("Race"), TEAL),
        (Kind::Info, _) => ("CptnTrainer", TEAL),
    };
    let track = if m.kind == Kind::Wait {
        Track::Slide
    } else {
        // In steps: a card is painted again only when its track moves.
        let left = 1.0 - now.duration_since(m.at).as_secs_f32() / m.life.as_secs_f32().max(0.001);
        Track::Share((left.clamp(0.0, 1.0) * 60.0).ceil() / 60.0)
    };
    Card { title: title.to_owned(), body: m.text.clone(), accent, track, note: String::new() }
}

const TITLE: f32 = 12.5;
const BODY: f32 = 12.0;
const LINE: f32 = 16.0;
const WIDTH: f32 = 340.0;
const GAP: f32 = 6.0;
/// A card's lines of text at most; the last one is cut.
const LINES: usize = 6;

/// Draws `cards` from the corner (`right`, `bottom`) up, the first one at
/// the bottom, down to the line `top`; one that has no room is left out.
/// `measure` gives a text's width at a size, all in units of a picture 1080
/// lines high.
pub fn draw(
    cmds: &mut Vec<Cmd>,
    cards: &[Card],
    (right, bottom): (f32, f32),
    top: f32,
    measure: &mut dyn FnMut(&str, f32) -> f32,
) {
    let s = crate::wheelgfx::scale(1080.0);
    let w = WIDTH * s;
    let x = right - w;
    let mut foot = bottom;
    for card in cards {
        let lines = wrap(&card.body, w - 30.0 * s, &mut |t| measure(t, BODY * s));
        let track_y = if lines.is_empty() { 34.0 } else { 34.0 + lines.len() as f32 * LINE };
        let h = s * match (card.track, card.note.is_empty()) {
            (Track::None, _) => track_y,
            (_, true) => track_y + 18.0,
            (_, false) => track_y + 28.0,
        };
        let y = foot - h;
        if y < top {
            break;
        }
        foot = y - GAP * s;
        one(cmds, card, &lines, (x, y, w, h), y + track_y * s, s);
    }
}

fn one(cmds: &mut Vec<Cmd>, card: &Card, lines: &[String], (x, y, w, h): (f32, f32, f32, f32), ty: f32, s: f32) {
    cmds.push(Cmd::RoundRect { x, y, w, h, radius: 4.0 * s, colour: [16, 18, 24, 218] });
    cmds.push(Cmd::Rect { x, y: y + 8.0 * s, w: 3.0 * s, h: h - 16.0 * s, colour: card.accent });
    let (tx, tw) = (x + 16.0 * s, w - 30.0 * s);
    let mut label = |y: f32, w: f32, size: f32, colour: Colour, text: String, align: u8| {
        cmds.push(Cmd::Label { x: tx, y, w, text, size: size * s, colour, align });
    };
    let percent = matches!(card.track, Track::Percent(_));
    let room = if percent { tw - 44.0 * s } else { tw };
    // Arabic starts from the right.
    let side = |text: &str| if crate::rtl::needed(text) { 2 } else { 0 };
    label(y + 10.0 * s, room, TITLE, [255, 255, 255, 255], upper(&card.title), side(&card.title));
    if let Track::Percent(share) = card.track {
        let text = format!("{}%", (share * 100.0).round() as u32);
        label(y + 10.0 * s, tw, TITLE, [255, 244, 236, 255], text, 2);
    }
    for (i, line) in lines.iter().enumerate() {
        label(y + (30.0 + i as f32 * LINE) * s, tw, BODY, [226, 228, 236, 255], line.clone(), side(line));
    }
    if !card.note.is_empty() {
        label(ty + 10.0 * s, tw, 11.0, [200, 190, 220, 230], card.note.clone(), 0);
    }
    let th = 6.0 * s;
    let (at, long) = match card.track {
        Track::None => return,
        Track::Share(share) | Track::Percent(share) => (0.0, tw * share.clamp(0.0, 1.0)),
        Track::Slide => {
            let ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64);
            let phase = (ms % 1400) as f32 / 1400.0;
            let seg = tw * 0.3;
            ((tw - seg) * (0.5 - 0.5 * (phase * std::f32::consts::TAU).cos()), seg)
        }
    };
    cmds.push(Cmd::Rect { x: tx, y: ty, w: tw, h: th, colour: [255, 255, 255, 40] });
    if long > 0.0 {
        cmds.push(Cmd::Rect { x: tx + at, y: ty, w: long, h: th, colour: card.accent });
    }
}

/// `text` in lines no wider than `room`, cut between words, or inside one
/// that is too long alone (Chinese has no spaces).
fn wrap(text: &str, room: f32, width: &mut dyn FnMut(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for part in text.split('\n') {
        let mut line = String::new();
        for word in part.split_whitespace() {
            let longer = if line.is_empty() { word.to_owned() } else { format!("{line} {word}") };
            if width(&longer) <= room {
                line = longer;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            for c in word.chars() {
                line.push(c);
                if line.chars().count() > 1 && width(&line) > room {
                    line.pop();
                    lines.push(std::mem::replace(&mut line, c.to_string()));
                }
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    if lines.len() > LINES {
        lines.truncate(LINES);
        if let Some(last) = lines.last_mut() {
            last.push('…');
            while last.chars().count() > 1 && width(last) > room {
                last.pop();
                last.pop();
                last.push('…');
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIFE: Duration = Duration::from_secs(5);

    fn wide(text: &str, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }

    #[test]
    fn the_menu_keeps_its_latest_line_and_the_game_piles_up() {
        let (mut b, now) = (Board(Vec::new()), Instant::now());
        b.say(From::Menu, Kind::Info, "one".into(), LIFE, now);
        b.say(From::Game, Kind::Error, "refused".into(), LIFE, now);
        b.say(From::Menu, Kind::Error, "two".into(), LIFE, now);
        let said: Vec<_> = b.cards(now).into_iter().map(|c| c.body).collect();
        assert_eq!(said, ["two", "refused"]);
        for i in 0..6 {
            b.say(From::Game, Kind::Info, format!("g{i}"), LIFE, now);
        }
        b.say(From::Game, Kind::Info, "g5".into(), LIFE, now);
        let said: Vec<_> = b.cards(now).into_iter().map(|c| c.body).collect();
        assert_eq!(said, ["g5", "g4", "g3", "g2", "two"]);
    }

    #[test]
    fn a_message_leaves_when_its_time_is_over() {
        let (mut b, now) = (Board(Vec::new()), Instant::now());
        b.say(From::Game, Kind::Error, "refused".into(), LIFE, now);
        let half = b.cards(now + LIFE / 2);
        assert!(matches!(half[0].track, Track::Share(s) if (s - 0.5).abs() < 0.02));
        assert_eq!(half[0].accent, RED);
        assert!(b.cards(now + LIFE).is_empty());
    }

    #[test]
    fn the_cards_stand_on_the_corner_and_never_overlap() {
        let long = "word ".repeat(200);
        let card = |body: &str, track| Card {
            title: "t".into(), body: body.into(), accent: TEAL, track, note: String::new(),
        };
        let cards: Vec<Card> = [card("", Track::Slide), card(&long, Track::Share(0.5)), card("a\nb", Track::None)]
            .into_iter().cycle().take(12).collect();
        let mut cmds = Vec::new();
        draw(&mut cmds, &cards, (1875.0, 1035.0), 40.0, &mut wide);
        let boxes: Vec<_> = cmds.iter().filter_map(|c| match c {
            Cmd::RoundRect { x, y, w, h, .. } => Some((*x, *y, *w, *h)),
            _ => None,
        }).collect();
        assert!(boxes.len() > 3 && boxes.len() < 12);
        // The pack's bar without its amount: same corner, same width.
        assert!((boxes[0].0 + boxes[0].2 - 1875.0).abs() < 0.01 && (boxes[0].1 + boxes[0].3 - 1035.0).abs() < 0.01);
        for pair in boxes.windows(2) {
            assert!(pair[1].1 + pair[1].3 < pair[0].1);
        }
        assert!(boxes.iter().all(|b| b.1 >= 40.0));
    }

    #[test]
    fn long_texts_are_wrapped_inside_the_card() {
        let mut width = |t: &str| wide(t, 10.0);
        let lines = wrap("un deux trois quatre cinq", 60.0, &mut width);
        assert_eq!(lines, ["un deux", "trois quatre", "cinq"]);
        let chinese = wrap(&"字".repeat(30), 60.0, &mut width);
        assert_eq!(chinese.iter().map(|l| l.chars().count()).collect::<Vec<_>>(), [12, 12, 6]);
        let cut = wrap(&"word ".repeat(100), 60.0, &mut width);
        assert_eq!(cut.len(), LINES);
        assert!(cut.last().unwrap().ends_with('…') && cut.iter().all(|l| width(l) <= 60.0));
        assert!(wrap("", 60.0, &mut width).is_empty());
    }
}
