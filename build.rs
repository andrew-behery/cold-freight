use std::{env, fs, path::Path, process::Command};

// The native developer build continues to use distro libraries. Release
// builders pass a target-specific prefix containing only static archives.
fn pkg_config(sdk: Option<&str>, args: &[&str]) -> String {
    let mut command = Command::new("pkg-config");
    if let Some(root) = sdk {
        command.env("PKG_CONFIG_LIBDIR", format!("{root}/lib/pkgconfig"));
        command.env_remove("PKG_CONFIG_PATH");
    }
    let flags = command.args(args).output().expect("Install pkg-config");
    assert!(
        flags.status.success(),
        "{}",
        String::from_utf8_lossy(&flags.stderr)
    );
    String::from_utf8(flags.stdout).unwrap()
}

fn main() {
    let out = env::var("OUT_DIR").unwrap();
    let sdk = env::var("FREIGHT_SDK").ok();
    let windows = env::var("TARGET").unwrap() == "x86_64-pc-windows-gnu";
    let browser = env::var("CARGO_CFG_TARGET_OS").unwrap() == "emscripten";
    println!("cargo:rerun-if-env-changed=FREIGHT_SDK");
    if windows {
        assert!(
            sdk.is_some(),
            "Use tools/package to build the Windows release"
        );
    }
    // Only the lossless source sheets are checked in. Repack changed sheets once per build profile.
    println!("cargo:rerun-if-changed=art/source");
    println!("cargo:rerun-if-changed=art/fonts");
    for sheet in [
        "hero",
        "kit",
        "surfaces",
        "districts",
        "wild",
        "ironworks",
        "masonry",
    ] {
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
    let flags = pkg_config(sdk.as_deref(), &["--cflags", "sdl3", "cairo-ft", "libwebp"]);
    let mut cpp = Command::new(if browser {
        "em++"
    } else if windows {
        "x86_64-w64-mingw32-g++"
    } else {
        "g++"
    });
    if windows {
        cpp.args(["-DCAIRO_WIN32_STATIC_BUILD", "-DNOMINMAX"]);
    }
    if browser {
        cpp.args(["-fno-exceptions", "-fno-rtti"]);
    }
    let status = cpp
        .args(flags.split_whitespace())
        .arg(format!(
            "-DFREIGHT_VERSION=\"{}\"",
            env!("CARGO_PKG_VERSION")
        ))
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
        "stencil.hpp",
        "armory.hpp",
        "district.hpp",
        "landmarks.hpp",
        "actor.hpp",
        "crew_kit.hpp",
        "controls.hpp",
        "ironworks.hpp",
    ] {
        println!("cargo:rerun-if-changed=src/{name}");
    }
    println!("cargo:rustc-link-arg={out}/platform.o");
    if let Some(root) = sdk.as_deref() {
        println!("cargo:rerun-if-changed={root}/lib");
        println!("cargo:rerun-if-changed={root}/include");
        let libs = pkg_config(
            Some(root),
            &["--static", "--libs", "sdl3", "cairo-ft", "libwebpdecoder"],
        );
        if browser {
            // Emscripten resolves archives lazily. Single-threaded builds work
            // on file:// and don't need a server with cross-origin isolation.
            for arg in libs.split_whitespace().filter(|s| {
                (s.starts_with("-L") || s.starts_with("-l")) && !matches!(*s, "-ldl" | "-lpthread")
            }) {
                println!("cargo:rustc-link-arg={arg}");
            }
            for arg in [
                "-O3",
                "-sALLOW_MEMORY_GROWTH=1",
                "-sINITIAL_MEMORY=134217728",
                "-sSTACK_SIZE=4194304",
                "-sENVIRONMENT=web",
                // SDL's software framebuffer calls Browser.createContext from
                // inline JavaScript, invisible to the linker's dependency scan.
                "-sDEFAULT_LIBRARY_FUNCS_TO_INCLUDE=$Browser",
                "-sEXPORTED_RUNTIME_METHODS=FS",
                "-sEXIT_RUNTIME=0",
                "-sSINGLE_FILE=1",
                "-sSINGLE_FILE_BINARY_ENCODE=0",
            ] {
                println!("cargo:rustc-link-arg={arg}");
            }
            return;
        }
        println!("cargo:rustc-link-arg=-Wl,--start-group");
        // Rust selects the GUI subsystem for the game and console for tests.
        for flag in libs.split_whitespace().filter(|flag| *flag != "-mwindows") {
            println!("cargo:rustc-link-arg={flag}");
        }
        println!("cargo:rustc-link-arg=-l:libstdc++.a");
        if windows {
            for arg in [
                "-l:libssp.a",
                "-l:libwinpthread.a",
                "-lole32",
                "-luuid",
                "-lmingw32",
                "-lmingwex",
                "-lmsvcrt",
                "-lgcc",
                "-lgcc_eh",
                "-Wl,-u,_tls_used",
                "-Wl,--no-insert-timestamp",
            ] {
                println!("cargo:rustc-link-arg={arg}");
            }
            println!("cargo:rerun-if-changed={root}/game.res");
            println!("cargo:rustc-link-arg={root}/game.res");
        }
        println!("cargo:rustc-link-arg=-Wl,--end-group");
    } else {
        for lib in ["stdc++", "SDL3", "cairo", "freetype", "webp"] {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
}
