// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Reads the game-data files that `build.rs` places in OUT_DIR.

/// The text of a data file, invalid sequences replaced; kept for the life
/// of the process.
pub fn decrypt_text(data: &[u8]) -> &'static str {
    Box::leak(String::from_utf8_lossy(data).into_owned().into_boxed_str())
}

/// A data file read piece by piece.
pub struct Sealed {
    data: &'static [u8],
}

/// A place in a [`Sealed`] file.
#[derive(Clone, Copy)]
pub struct Place(usize);

impl Sealed {
    pub fn new(data: &'static [u8]) -> Sealed {
        Sealed { data }
    }

    pub fn start(&self) -> Place {
        Place(0)
    }

    /// The `len` bytes at `from`, and the place after them; `None` past the
    /// end.
    pub fn read(&self, from: Place, len: usize) -> Option<(Vec<u8>, Place)> {
        let end = from.0.checked_add(len)?;
        Some((self.data.get(from.0..end)?.to_vec(), Place(end)))
    }

    /// The place `len` bytes after `from`; `None` past the end.
    pub fn skip(&self, from: Place, len: usize) -> Option<Place> {
        from.0.checked_add(len).filter(|&at| at <= self.data.len()).map(Place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_follow_each_other() {
        let file = Sealed::new(b"0123456789");
        let (first, next) = file.read(file.start(), 4).unwrap();
        let (then, next) = file.read(file.skip(next, 2).unwrap(), 4).unwrap();
        assert_eq!((&first[..], &then[..]), (&b"0123"[..], &b"6789"[..]));
        assert!(file.read(next, 1).is_none() && file.skip(next, 1).is_none());
    }
}
