// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

//! Embeds the program icon into the exe: the resource script names
//! src/icon.ico as icon 1, the one Explorer shows and the window class
//! loads back at runtime.

use std::path::PathBuf;

fn main() {
    // Only the windows build carries resources; the compile is a no-op
    // anywhere else.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("app.rc", embed_resource::NONE)
            .manifest_required()
            .expect("the icon resource compiles into the exe");
    }
}
