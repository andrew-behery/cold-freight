//! Stereo playback of embedded, trimmed Sound recordings.
//! No disk I/O, allocations or random simulation state in the SDL audio callback.
use crate::V;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
unsafe extern "C" {
    fn open_sound(fill: extern "C" fn(*mut f32, usize), test: bool) -> bool;
    fn close_sound();
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cue {
    Wind,
    Rifle,
    Pistol,
    Shotgun,
    Suppressed,
    Blast,
    Reload,
    Latch,
    Left,
    Right,
    Heart,
}
use Cue::*;
const AUDIO: [&[u8]; 11] = [
    include_bytes!("../audio/yard.pcm"),
    include_bytes!("../audio/rifle.pcm"),
    include_bytes!("../audio/sidearm.pcm"),
    include_bytes!("../audio/scatter.pcm"),
    include_bytes!("../audio/suppressed.pcm"),
    include_bytes!("../audio/blast.pcm"),
    include_bytes!("../audio/reload.pcm"),
    include_bytes!("../audio/latch.pcm"),
    include_bytes!("../audio/boot_l.pcm"),
    include_bytes!("../audio/boot_r.pcm"),
    include_bytes!("../audio/heart.pcm"),
];
static READY: AtomicBool = AtomicBool::new(false);
static MIX: Mutex<Mixer> = Mutex::new(Mixer::new());
#[derive(Clone, Copy)]
struct Voice {
    cue: Cue,
    position: f32,
    stride: f32,
    left: f32,
    right: f32,
    releasing: bool,
}
impl Voice {
    fn new(cue: Cue, level: f32, pan: f32, speed: f32) -> Self {
        let p = pan.clamp(-0.95, 0.95);
        Self {
            cue,
            releasing: false,
            position: 0.,
            stride: speed * 0.5,
            left: level * (1. - p).min(1.).sqrt(),
            right: level * (1. + p).min(1.).sqrt(),
        }
    }
    fn render(&mut self, dst: &mut [f32]) -> bool {
        let bytes = AUDIO[self.cue as usize];
        let len = bytes.len() / 2;
        let sample =
            |i: usize| i16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]]) as f32 / 32768.;
        for frame in dst.as_chunks_mut::<2>().0 {
            if self.position >= len as f32 {
                if self.cue != Wind {
                    return false;
                }
                self.position -= len as f32;
            }
            let i = self.position as usize;
            let a = sample(i);
            let b = if i + 1 < len {
                sample(i + 1)
            } else if self.cue == Wind {
                sample(0)
            } else {
                0.
            };
            let x = a + (b - a) * (self.position - i as f32);
            frame[0] += x * self.left;
            frame[1] += x * self.right;
            self.position += self.stride;
            if self.releasing {
                self.left *= 0.986;
                self.right *= 0.986;
                if self.left < 0.0001 {
                    return false;
                }
            }
        }
        true
    }
}
struct Mixer {
    voices: [Option<Voice>; 24],
    wind: Voice,
    heart: Option<Voice>,
    master: f32,
    gain: f32,
    room: f32,
    steps: [bool; 2],
    frames: u64,
    peak: f32,
    played: u32,
}
impl Mixer {
    const fn new() -> Self {
        Self {
            voices: [None; 24],
            heart: None,
            wind: Voice {
                cue: Wind,
                releasing: false,
                position: 0.,
                stride: 0.5,
                left: 0.30,
                right: 0.30,
            },
            master: 0.8,
            gain: 0.,
            room: 0.30,
            steps: [false; 2],
            frames: 0,
            peak: 0.,
            played: 0,
        }
    }
    fn play(&mut self, cue: Cue, level: f32, pan: f32, speed: f32) {
        if self.master == 0. || level <= 0. {
            return;
        }
        if cue == Heart {
            self.heart = Some(Voice::new(cue, level, 0., speed));
            self.played |= 1 << (cue as u32);
            return;
        }
        let i = self
            .voices
            .iter()
            .position(Option::is_none)
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, x)| x.map_or(0, |v| v.position as usize))
                    .unwrap()
                    .0
            });
        self.voices[i] = Some(Voice::new(cue, level, pan, speed));
        self.played |= 1 << (cue as u32);
    }
    fn mix(&mut self, out: &mut [f32]) {
        out.fill(0.);
        self.wind.left += (self.room - self.wind.left) * 0.06;
        self.wind.right = self.wind.left;
        self.wind.render(out);
        if let Some(v) = &mut self.heart
            && !v.render(out)
        {
            self.heart = None;
        }
        for v in &mut self.voices {
            if let Some(source) = v
                && !source.render(out)
            {
                *v = None
            }
        }
        for f in out.as_chunks_mut::<2>().0 {
            self.gain += (self.master - self.gain) * 0.008;
            if self.gain.abs() < 0.0001 {
                self.gain = 0.
            }
            for x in f {
                *x *= self.gain;
                let a = x.abs();
                if a > 0.8 {
                    *x = x.signum() * (0.8 + 0.18 * (1. - 1. / (1. + (a - 0.8) / 0.18)))
                }
                self.peak = self.peak.max(x.abs());
            }
        }
        self.frames += out.len() as u64 / 2
    }
}
extern "C" fn fill(dst: *mut f32, len: usize) {
    // SDL's callback owns the temporary output buffer for the duration of this call.
    let out = unsafe { std::slice::from_raw_parts_mut(dst, len) };
    if let Ok(mut mixer) = MIX.lock() {
        mixer.mix(out)
    } else {
        out.fill(0.)
    }
}
pub fn init(volume: u8, muted: bool, test: bool) {
    if ready() {
        return;
    }
    gain(volume, muted);
    READY.store(unsafe { open_sound(fill, test) }, Ordering::Relaxed)
}
pub fn ready() -> bool {
    READY.load(Ordering::Relaxed)
}
pub fn shutdown() {
    if READY.swap(false, Ordering::Relaxed) {
        unsafe { close_sound() }
    }
}
pub fn gain(level: u8, mute: bool) {
    let mut mix = MIX.lock().unwrap();
    mix.master = if mute {
        0.
    } else {
        level.min(100) as f32 * 0.01
    };
    if mute {
        mix.heart = None;
        mix.voices.fill(None)
    }
}
pub fn room(raid: bool, bleeding: bool) {
    if ready() {
        let mut mix = MIX.lock().unwrap();
        if (!raid || !bleeding)
            && let Some(v) = &mut mix.heart
        {
            v.releasing = true;
        }
        mix.room = if raid { 0.17 } else { 0.30 };
    }
}
pub fn play(cue: Cue, level: f32, rate: f32) {
    if ready() {
        MIX.lock().unwrap().play(cue, level, 0., rate)
    }
}
fn stereo(delta: V, reach: f32) -> (f32, f32) {
    let d = delta.len();
    let pan = delta.proj().x / (d * 45. + 18.);
    let strength = (1. - d / reach).clamp(0., 1.);
    (pan, strength)
}
pub fn spatial(cue: Cue, delta: V, level: f32, rate: f32) {
    if !ready() {
        return;
    }
    let (pan, d) = stereo(delta, if cue == Blast { 32. } else { 24. });
    MIX.lock().unwrap().play(cue, d * level, pan, rate)
}
pub fn step(delta: V, enemy: bool, level: f32) {
    if !ready() {
        return;
    }
    let (pan, d) = stereo(delta, 9.);
    let mut mix = MIX.lock().unwrap();
    let i = enemy as usize;
    mix.steps[i] = !mix.steps[i];
    let cue = if mix.steps[i] { Left } else { Right };
    mix.play(cue, level * d, pan, if enemy { 0.83 } else { 1. });
}
pub fn fire(id: usize, quiet: bool, delta: V, enemy: bool) {
    let speed = [1.10, 0.82, 1.36, 1.0, 1.14, 0.91, 1.07, 0.78, 0.97, 0.89][id];
    let cue = if quiet {
        Suppressed
    } else {
        match id {
            0 | 1 => Pistol,
            3 => Shotgun,
            _ => Rifle,
        }
    };
    let power = match cue {
        Suppressed => 0.40,
        Pistol => 0.75,
        Shotgun => 1.,
        _ => 0.78,
    };
    let scale = if enemy { 0.85 } else { 1. };
    spatial(cue, delta, power * scale, speed);
    if cue == Pistol {
        spatial(Rifle, delta, 0.35 * scale, speed * 1.35);
    }
}
pub fn check() {
    assert!(ready(), "SDL did not open the verification device");
    std::thread::sleep(std::time::Duration::from_millis(160));
    let m = MIX.lock().unwrap();
    assert!(m.frames > 0 && m.peak > 0.001 && m.peak < 1.);
    for cue in [Rifle, Latch, Reload, Heart] {
        assert!(m.played & (1 << cue as u32) != 0, "missing event {:?}", cue)
    }
    println!(
        "Audio output: {} stereo frames / peak {:.3} / event mask {:x}",
        m.frames, m.peak, m.played
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_cue_has_a_signal() {
        for cue in [
            Wind, Rifle, Pistol, Shotgun, Suppressed, Blast, Reload, Latch, Left, Right, Heart,
        ] {
            let mut out = vec![0.; 48000];
            Voice::new(cue, 1., 0., 1.).render(&mut out);
            assert!(out.iter().any(|x| x.abs() > 0.04), "{cue:?}");
        }
    }
    #[test]
    fn heartbeat_is_centered_bounded_and_can_be_released() {
        let mut m = Mixer::new();
        m.room = 0.;
        m.wind.left = 0.;
        m.wind.right = 0.;
        m.master = 0.;
        m.play(Heart, 0.7, 0., 1.);
        assert!(m.heart.is_none());
        m.master = 1.;
        m.play(Heart, 0.7, 0., 1.);
        let mut out = vec![0.; 9600];
        m.mix(&mut out);
        assert!(m.peak > 0.1 && m.peak < 0.95);
        assert!(out.as_chunks::<2>().0.iter().all(|f| f[0] == f[1]));
        m.heart.as_mut().unwrap().releasing = true;
        m.mix(&mut out);
        assert!(m.heart.is_none() && out[3000..].iter().all(|v| *v == 0.));
    }
    #[test]
    fn stereo_and_mute() {
        let mut m = Mixer::new();
        m.room = 0.;
        m.wind.left = 0.;
        m.wind.right = 0.;
        let (p, d) = stereo(crate::v(3., -3.), 9.);
        assert!(p > 0.8 && d < 0.6);
        m.play(Left, 0.7, p, 1.);
        let mut out = vec![0.; 48000];
        m.mix(&mut out);
        let sum = |j| out.iter().skip(j).step_by(2).map(|v| v.abs()).sum::<f32>();
        assert!(sum(1) > sum(0) * 2.);
        m.master = 0.;
        m.room = 0.2;
        m.mix(&mut out);
        assert!(out[3000..].iter().all(|&x| x == 0.));
    }
    #[test]
    fn overlapping_gunfire_stays_bounded() {
        let mut m = Mixer::new();
        for _ in 0..40 {
            m.play(Rifle, 1., 0., 1.)
        }
        let mut out = vec![0.; 96000];
        m.mix(&mut out);
        assert!(m.peak > 0.85 && m.peak < 1.);
        assert!(out.iter().all(|x| x.is_finite()))
    }
}

#[test]
fn review_mix() {
    let mut m = Mixer::new();
    let mut out = vec![0.; 48000 * 2 * 8];
    for (i, block) in out.chunks_mut(960).enumerate() {
        match i {
            10 => m.play(Latch, 0.45, 0., 0.9),
            110 => m.play(Reload, 0.46, 0., 1.1),
            640 | 697 | 745 | 788 => m.play(Heart, 0.65, 0., 1.07),
            200 => m.room = 0.17,
            215 | 287 => m.play(Left, 0.26, -0.2, 1.),
            251 | 323 => m.play(Right, 0.26, 0.2, 1.),
            371 => {
                m.play(Pistol, 0.75, 0., 1.1);
                m.play(Rifle, 0.35, 0., 1.1 * 1.35);
            }
            420 | 431 | 442 => m.play(Rifle, 0.60, 0.8, 1.14),
            524 => m.play(Shotgun, 1., 0., 1.),
            612 => m.play(Blast, 0.8, -0.5, 1.),
            _ => (),
        }
        m.mix(block);
    }
    assert!(m.peak > 0.3 && m.peak < 1.);
    if let Some(path) = std::env::var_os("FREIGHT_AUDIO_REVIEW") {
        std::fs::write(
            path,
            out.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>(),
        )
        .unwrap();
    }
}
