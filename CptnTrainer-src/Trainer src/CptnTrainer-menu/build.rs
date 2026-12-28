// CptnTrainer - a standalone in-game trainer
// Copyright (C) 2025-2026 CptnMath
//
// License: GNU Affero General Public License v3 with additional terms
// (attribution is mandatory in any reuse, including AI-generated output).
// See the LICENSE file at the repository root. This notice must not be
// removed.

/// The private game data, kept out of the public repository (see .gitignore):
/// (path in this crate, name in OUT_DIR, what stands in for a missing file).
const PRIVATE_DATA: [(&str, &str, &str); 9] = [
    ("src/data/peds.txt", "peds.txt", ""),
    ("src/npc_display.inc", "npc_display.inc", ""),
    ("src/previews.bin", "previews.bin", ""),
    ("discord-app.id", "discord-app.id", ""),
    ("data/card.txt", "card.txt", ""),
    ("data/wand.txt", "wand.txt", ""),
    ("data/uniquevehicle.txt", "uniquevehicle.txt", ""),
    ("data/easyvicecityshop.txt", "easyvicecityshop.txt", ""),
    ("data/eastereggs.txt", "eastereggs.txt", ""),
];

/// Copies each private file into OUT_DIR, where the sources include it from.
/// A missing one does not stop the build: it is replaced by an empty one, with
/// a warning, and the matching menu entries are empty.
fn private_data() {
    // Tests that need the real data are skipped (reported as ignored) without it.
    println!("cargo::rustc-check-cfg=cfg(missing_private_data)");
    let manifest = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo"));
    for (source, name, empty) in PRIVATE_DATA {
        println!("cargo:rerun-if-changed={source}");
        let bytes = match std::fs::read(manifest.join(source)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                println!("cargo:warning=private data file missing: {source} (built with an empty one)");
                // The Discord id only names the presence: no test needs it.
                if !source.ends_with("discord-app.id") {
                    println!("cargo::rustc-cfg=missing_private_data");
                }
                empty.as_bytes().to_vec()
            }
            Err(e) => panic!("cannot read {source}: {e}"),
        };
        std::fs::write(out.join(format!("{name}.enc")), bytes).expect("OUT_DIR is writable");
    }
}

/// The parts whose sources are kept out of the public repository: the cfg that
/// compiles them in, and the files that must all be there for it. Without
/// them the stand-ins of `src/public/` are built instead.
const PRIVATE_CODE: [(&str, &[&str]); 2] = [
    (
        "editor",
        &[
            "src/spooner.rs",
            "src/game/objects_data.inc",
            "src/spooner/ui.rs",
            "src/scenes.rs",
            "src/race.rs",
            "src/thumbs.rs",
            "src/game/actions/editor_game.rs",
            "src/game/actions/editor_tools.rs",
        ],
    ),
    ("visuals", &["src/nova.rs", "src/horizon.rs"]),
];

fn private_code() {
    let manifest = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    for (cfg, files) in PRIVATE_CODE {
        println!("cargo::rustc-check-cfg=cfg({cfg})");
        for file in files {
            println!("cargo:rerun-if-changed={file}");
        }
        if files.iter().all(|f| manifest.join(f).is_file()) {
            println!("cargo::rustc-cfg={cfg}");
        }
    }
}

fn main() {
    private_data();
    private_code();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=src/game/vipose.cpp");
    println!("cargo:rerun-if-changed=src/game/pose_core.hpp");
    println!("cargo:rerun-if-changed=src/game/sehguard.cpp");
    let mut build = cc::Build::new();
    build.cpp(true).file("src/game/vipose.cpp").file("src/game/sehguard.cpp");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        build.flags(["/std:c++20", "/EHa", "/O2", "/utf-8", "/permissive-"]);
    } else {
        build.flags(["-std=c++20", "-fms-extensions"]).cpp_link_stdlib(None);
    }
    build.compile("vipose");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        println!("cargo:rustc-link-lib=static=stdc++");
        println!("cargo:rustc-link-lib=static=winpthread");
    }
}
