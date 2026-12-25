//! Only interactive Windows launches write diagnostics. An unbuffered file
//! retains the last successful step even if a driver ends the process.
#[cfg(any(windows, test))]
const READY: &str = "First frame presented";

#[cfg(any(windows, test))]
fn interrupted(log: &str) -> bool {
    log.starts_with("Cold Freight ") && !log.lines().any(|line| line == READY)
}

#[cfg(windows)]
mod desktop {
    use super::{READY, interrupted};
    use std::{
        ffi::{CStr, c_char},
        fs::{self, File},
        io::{Read, Write},
        path::Path,
        sync::{Mutex, OnceLock},
    };

    static LOG: OnceLock<Mutex<File>> = OnceLock::new();

    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(owner: isize, text: *const u16, title: *const u16, flags: u32) -> i32;
        fn GetAsyncKeyState(key: i32) -> i16;
    }

    pub fn begin(root: &Path) -> bool {
        let path = root.join("startup.log");
        let mut previous = String::new();
        if path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            if let Ok(f) = File::open(&path) {
                let _ = f.take(8192).read_to_string(&mut previous);
            }
            let _ = fs::rename(&path, root.join("startup-previous.log"));
        }
        // Never truncate a preexisting path or make launch depend on logging.
        if let Ok(log) = File::create_new(path) {
            let _ = LOG.set(Mutex::new(log));
        }
        stage(concat!(
            "Cold Freight ",
            env!("CARGO_PKG_VERSION"),
            " / Windows x64"
        ));
        let requested =
            std::env::args_os().any(|a| a == "--safe") || unsafe { GetAsyncKeyState(0x10) } < 0; // Shift during launch
        let retry = interrupted(&previous);
        let compatibility = requested || retry;
        stage(if requested {
            "Compatibility mode requested"
        } else if retry {
            "Compatibility mode after interrupted startup"
        } else {
            "Normal startup"
        });
        std::panic::set_hook(Box::new(|info| {
            if let Some(source) = info.location() {
                stage(&format!("Internal error at {source}"));
            }
            dialog("An internal error stopped the game. Close this message and try again.");
        }));
        compatibility
    }

    pub fn stage(text: &str) {
        if let Some(log) = LOG.get()
            && let Ok(mut f) = log.try_lock()
        {
            let _ = writeln!(f, "{text}");
        }
    }

    // Native code passes a borrowed, NUL-terminated UTF-8 string for this call.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn startup_stage(text: *const c_char) {
        if !text.is_null() {
            stage(&unsafe { CStr::from_ptr(text) }.to_string_lossy());
        }
    }

    pub fn ready() {
        stage(READY);
    }

    // Show problems even when the SDL video backend itself failed to load.
    pub fn dialog(message: &str) {
        let mut text = String::from(message);
        if LOG.get().is_some() {
            text.push_str("\n\nStartup details: %LOCALAPPDATA%\\Cold Freight\\startup.log");
        }
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
        unsafe { MessageBoxW(0, wide(&text).as_ptr(), wide("Cold Freight").as_ptr(), 0x10) };
    }
}

#[cfg(windows)]
pub use desktop::*;
#[cfg(not(windows))]
pub fn stage(_: &str) {}

#[cfg(test)]
#[test]
fn retry_only_after_an_unfinished_game_launch() {
    assert!(!interrupted(""));
    assert!(!interrupted("unrelated file"));
    assert!(interrupted(
        "Cold Freight 1.2.1 / Windows x64\nOpening audio\n"
    ));
    assert!(!interrupted(
        "Cold Freight 1.2.1 / Windows x64\r\nFirst frame presented\r\n"
    ));
}
