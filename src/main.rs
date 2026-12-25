#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::{
    ffi::{CStr, CString, c_char},
    fs,
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
mod assets;
#[cfg(target_os = "emscripten")]
mod browser;
mod sound;
mod startup;
mod tables;
#[cfg(target_os = "emscripten")]
use browser::drive;
use sound::Cue;
use tables::*;
include!("gear.rs");
include!("profiles.rs");
include!("world.rs");
include!("raid.rs");
include!("render.rs");
include!("ui.rs");
include!("loop.rs");

#[cfg(test)]
mod tests;
