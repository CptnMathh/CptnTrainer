// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Prints every catalog model as `<name> <key-hex16>` for the preview packer.
fn main() {
    for m in cptn_trainer_menu::peds::all() {
        println!("{} {:016X}", m.name, m.key);
    }
}
