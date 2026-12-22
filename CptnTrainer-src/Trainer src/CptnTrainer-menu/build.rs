fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=src/game/vipose.cpp");
    println!("cargo:rerun-if-changed=src/game/pose_core.hpp");
    let mut build = cc::Build::new();
    build.cpp(true).file("src/game/vipose.cpp");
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
