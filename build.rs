use std::{env, fs, path::Path, process::Command};
fn main() {
    let out = env::var("OUT_DIR").unwrap();
    // Only the lossless source sheets are checked in. Repack changed sheets once per build profile.
    println!("cargo:rerun-if-changed=art/source");
    println!("cargo:rerun-if-changed=art/fonts");
    for sheet in ["hero", "kit", "surfaces", "districts", "wild"] {
        let src = format!("art/source/{sheet}.png");
        let dest = format!("{out}/{sheet}.webp");
        if !Path::new(&dest).exists()
            || fs::metadata(&src).unwrap().modified().unwrap()
                > fs::metadata(&dest).unwrap().modified().unwrap()
        {
            assert!(
                Command::new("cwebp")
                    .args([
                        "-quiet",
                        "-q",
                        if sheet == "hero" { "93" } else { "91" },
                        &src,
                        "-o",
                        &dest
                    ])
                    .status()
                    .expect("Install libwebp with cwebp")
                    .success()
            );
        }
    }
    let flags = Command::new("pkg-config")
        .args(["--cflags", "cairo-ft"])
        .output()
        .unwrap();
    let status = Command::new("g++")
        .args(String::from_utf8(flags.stdout).unwrap().split_whitespace())
        .args([
            "-std=c++20",
            "-O3",
            "-fno-math-errno",
            "-Wall",
            "-Wextra",
            "-fPIC",
            "-c",
            "src/platform.cpp",
            "-o",
            &format!("{out}/platform.o"),
        ])
        .status()
        .unwrap();
    assert!(status.success());
    for name in [
        "platform.cpp",
        "paint.hpp",
        "assets.hpp",
        "armory.hpp",
        "district.hpp",
        "landmarks.hpp",
        "actor.hpp",
    ] {
        println!("cargo:rerun-if-changed=src/{name}");
    }
    println!("cargo:rustc-link-arg={out}/platform.o");
    for lib in ["stdc++", "SDL3", "cairo", "freetype", "webp"] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
