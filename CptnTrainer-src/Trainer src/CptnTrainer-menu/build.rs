/// The private game data, kept out of the public repository (see .gitignore):
/// (path in this crate, name in OUT_DIR, what stands in for a missing file).
const PRIVATE_DATA: [(&str, &str, &str); 9] = [
    ("src/data/peds.txt", "peds.txt", ""),
    ("src/npc_display.inc", "npc_display.inc", "pub(super) const NPC_DISPLAY: &[(&str, &str)] = &[];"),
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
    let manifest = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("set by cargo"));
    for (source, name, empty) in PRIVATE_DATA {
        println!("cargo:rerun-if-changed={source}");
        let bytes = match std::fs::read(manifest.join(source)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                println!("cargo:warning=private data file missing: {source} (built with an empty one)");
                empty.as_bytes().to_vec()
            }
            Err(e) => panic!("cannot read {source}: {e}"),
        };
        std::fs::write(out.join(name), bytes).expect("OUT_DIR is writable");
    }
}

fn main() {
    private_data();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=src/game/vipose.cpp");
    println!("cargo:rerun-if-changed=src/game/pose_core.hpp");
    cc::Build::new()
        .cpp(true)
        .file("src/game/vipose.cpp")
        .flag_if_supported("/std:c++20")
        .flag_if_supported("/EHa")
        .flag_if_supported("/O2")
        .flag_if_supported("/utf-8")
        .flag_if_supported("/permissive-")
        .compile("vipose");
}
