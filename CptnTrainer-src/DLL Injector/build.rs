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

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Lists the files of `../vise-runtime` (made by `build-vise.ps1`) so the exe
/// embeds them. Without the folder the list is empty and VISE is left out.
fn embed_vise() {
    fn walk(dir: &Path, root: &Path, list: &mut String) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        let mut paths: Vec<PathBuf> = entries.map(|e| e.expect("a readable entry").path()).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                walk(&path, root, list);
            } else {
                let relative = path.strip_prefix(root).expect("inside the root");
                let relative = relative.to_str().expect("a UTF-8 name").replace('\\', "/");
                writeln!(list, "    ({relative:?}, include_bytes!({:?})),", path.display().to_string())
                    .expect("writing to a String");
            }
        }
    }
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let root = manifest.join("..").join("vise-runtime");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut list = String::from("pub static VISE_FILES: &[(&str, &[u8])] = &[\n");
    walk(&root, &root, &mut list);
    list.push_str("];\n");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo"));
    std::fs::write(out.join("vise_files.rs"), list).expect("OUT_DIR is writable");
}

fn main() {
    embed_vise();
    // Only the windows build carries resources; the compile is a no-op
    // anywhere else.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("app.rc", embed_resource::NONE)
            .manifest_required()
            .expect("the icon resource compiles into the exe");
    }
}
