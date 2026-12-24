//! Every sound is made from maths at startup, so there are no sound files to ship.

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use std::f32::consts::TAU;

const RATE: f32 = 22050.0;

fn wav(samples: Vec<f32>) -> Vec<u8> {
    let data = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend(b"RIFF");
    b.extend((36 + data).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend((RATE as u32).to_le_bytes());
    b.extend((RATE as u32 * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(data.to_le_bytes());
    for s in samples {
        b.extend(((s.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    b
}

fn make(secs: f32, mut f: impl FnMut(f32) -> f32) -> Vec<u8> {
    wav((0..(secs * RATE) as usize).map(|i| f(i as f32 / RATE)).collect())
}

/// A run of bell-like notes, `gap` seconds apart.
fn notes(freqs: &[f32], gap: f32, ring: f32) -> Vec<u8> {
    make(gap * freqs.len() as f32 + ring, |t| {
        freqs
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let t = t - i as f32 * gap;
                if t < 0.0 {
                    return 0.0;
                }
                let env = (-t * 5.0 / ring).exp() * (t * 400.0).min(1.0);
                ((t * f * TAU).sin() + 0.35 * (t * f * 2.0 * TAU).sin() + 0.15 * (t * f * 3.01 * TAU).sin()) * env * 0.3
            })
            .sum()
    })
}

/// Filtered noise that dies away: thuds, whooshes and explosions.
fn noise(secs: f32, soft: f32, fall: f32, thump: f32) -> Vec<u8> {
    let (mut seed, mut low) = (12345u32, 0.0f32);
    make(secs, move |t| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = (seed >> 16) as f32 / 32768.0 - 1.0;
        low += (n - low) * soft;
        let env = (-t * fall).exp() * (t * 300.0).min(1.0);
        (low * 1.3 + (t * thump * (1.0 - t) * TAU).sin() * 0.5) * env
    })
}

pub struct Audio {
    /// Fighting, building and everything else outside the casino.
    pub battle: bool,
    pub casino: bool,
    pub tick: Option<Sound>,
    pub stop: Option<Sound>,
    pub card: Option<Sound>,
    pub coin: Option<Sound>,
    pub win: Option<Sound>,
    pub jackpot: Option<Sound>,
    pub lose: Option<Sound>,
    pub doom: Option<Sound>,
    pub hit: Option<Sound>,
    pub shoot: Option<Sound>,
    pub boom: Option<Sound>,
    pub spawn: Option<Sound>,
    pub fanfare: Option<Sound>,
}

impl Audio {
    pub async fn load() -> Audio {
        async fn l(b: Vec<u8>) -> Option<Sound> {
            load_sound_from_bytes(&b).await.ok()
        }
        Audio {
            battle: true,
            casino: true,
            tick: l(notes(&[1400.0], 0.0, 0.04)).await,
            stop: l(noise(0.12, 0.5, 35.0, 180.0)).await,
            card: l(noise(0.08, 0.9, 50.0, 0.0)).await,
            coin: l(notes(&[988.0, 1319.0], 0.06, 0.25)).await,
            win: l(notes(&[523.0, 659.0, 784.0, 1047.0], 0.08, 0.5)).await,
            jackpot: l(notes(
                &[523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0, 1319.0, 1047.0, 1319.0, 1568.0, 2093.0],
                0.1,
                0.9,
            ))
            .await,
            lose: l(notes(&[220.0, 185.0], 0.12, 0.3)).await,
            doom: l(notes(&[196.0, 185.0, 147.0, 98.0], 0.17, 0.7)).await,
            hit: l(noise(0.09, 0.35, 45.0, 140.0)).await,
            shoot: l(noise(0.12, 0.8, 30.0, 0.0)).await,
            boom: l(noise(0.7, 0.12, 6.0, 55.0)).await,
            spawn: l(notes(&[330.0, 440.0], 0.06, 0.15)).await,
            fanfare: l(notes(&[392.0, 523.0, 659.0, 784.0, 659.0, 784.0, 1047.0], 0.13, 1.0)).await,
        }
    }

    pub fn play(&self, s: &Option<Sound>, volume: f32) {
        Audio::start(self.battle, s, volume);
    }
    /// For sounds of the games in the casino, which have a switch of their own.
    pub fn play_casino(&self, s: &Option<Sound>, volume: f32) {
        Audio::start(self.casino, s, volume);
    }
    fn start(on: bool, s: &Option<Sound>, volume: f32) {
        if let (true, Some(s)) = (on, s) {
            play_sound(s, PlaySoundParams { looped: false, volume });
        }
    }
}
