//! A quiet in-game instrument. The model produces paired scale degrees, then
//! envelopes give ore, transactions and Pip different voices in the same key.
use crate::{economy::Sound, nets::Net};
use mod_api::{ClientHost, SoundPlay};
use std::f32::consts::TAU;
const RATE: u32 = 16000;

fn tone(buf: &mut [i16], at: f32, f: f32, len: f32, amp: f32, bend: f32) {
    let start = (at * RATE as f32) as usize;
    let samples = (len * RATE as f32) as usize;
    let mut phase = 0.;
    for (i, sample) in buf.iter_mut().skip(start).take(samples).enumerate() {
        let t = i as f32 / RATE as f32;
        let rel = i as f32 / samples as f32;
        let env = (t * 120.).min(1.) * (1. - rel).powi(3);
        phase += TAU * f * (1. + bend * (1. - rel).powi(2)) / RATE as f32;
        let voice = phase.sin() + 0.20 * (2.001 * phase).sin() + 0.08 * (3.01 * phase).sin();
        *sample = sample.saturating_add((voice * amp * env * 18000.) as i16);
    }
}
fn breath(buf: &mut [i16], key: u64, weight: f32) {
    // A low pair of formants following the same slow swell as the mask.
    // The high partial keeps the breath audible on small TV speakers.
    let [pace, depth] = Net::Pulse.draw(key);
    let len = buf.len() as f32;
    let mut p = 0.;
    let mut l = 0.;
    let mut state = key | 1;
    for (i, sample) in buf.iter_mut().enumerate() {
        let q = i as f32 / len;
        let env = (q * TAU * 0.5).sin().powi(2);
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let air = ((state >> 40) as f32 / 8388608. - 1.) * 0.085;
        p += TAU * (62. + 11. * pace + depth * 7. + 21. * (1. - q).powi(2) + 2. * (q * 32.).sin())
            / RATE as f32;
        l += TAU * (202. + 39. * depth + q * 33.) / RATE as f32;
        let voice = (p.sin() + 0.32 * (p * 1.994).sin()) * 0.80 + l.sin() * 0.15 + air;
        *sample = sample.saturating_add((weight * env * voice * 8700.) as i16);
    }
}
fn render(event: Sound, key: u64) -> Vec<i16> {
    use Sound::*;
    if event == Quiet {
        return Vec::new();
    }
    let pair: [f32; 2] = Net::Chord
        .draw(key)
        .map(|v| [261.63, 293.66, 329.63, 392., 440.][((v / 0.45 + 2.).round() as usize).min(4)]);
    let lo = pair[0].min(pair[1]);
    let hi = pair[0].max(pair[1]);
    let dur = match event {
        Tap | Chip | Place | Rotor => 0.14,
        Break | Gem => 0.36,
        Hint => 0.18,
        Grow | Star | Maw | Sink => 1.8,
        Warp | Feast | Win => 2.65,
        Heart => 1.13,
        Pulse => 0.86,
        _ => 0.7,
    };
    let mut buf = vec![0i16; (dur * RATE as f32) as usize];
    let mut note = |at, f, len, amp, bend| tone(&mut buf, at, f, len, amp, bend);
    match event {
        Quiet => {}
        Rend => {
            let [grip, fold] = Net::Grip.draw(key);
            note(0., 142. + 12. * fold, 0.39, 0.38, -0.73);
            note(0.019, 69. + 5. * grip, 0.62, 0.29, -0.36);
            for j in 0..6 {
                let [pitch, offset] = Net::Fracture.series(key, j);
                note(
                    0.021 * j as f32 + 0.012 * offset.abs() as f32,
                    hi * (1.9 + 0.72 * pitch as f32),
                    0.083,
                    0.12,
                    -0.63,
                );
            }
        }
        Ignite => {
            note(0., 118., 0.51, 0.26, 0.8);
            note(0.055, lo, 0.48, 0.32, -0.5);
            note(0.155, hi, 0.51, 0.22, -0.28);
        }
        Warp => {
            for (i, f) in [98., 146.83, 196., 293.66, 392., 587.32, 784.]
                .into_iter()
                .enumerate()
            {
                note(0.115 * i as f32, f, 1.22, 0.26, -0.31);
            }
            note(0.72, 65.4, 1.86, 0.34, 0.7);
        }
        Feast => {
            let [a, b] = Net::Writhe.draw(key);
            for i in 0..5 {
                let t = i as f32 * 0.23;
                let freq = 78. + t * 54. + a * 6.;
                note(t, freq, 0.89, 0.28, 0.71 * b - 0.21);
                note(t + 0.056, freq * 2.043, 0.95, 0.19, -0.48);
            }
            note(1.22, 98., 1.39, 0.31, -0.06);
            note(1.25, 99.4, 1.38, 0.24, 0.);
        }
        Win => {
            for (i, f) in [261.63, 329.63, 392., 523.25, 659.25, 784., 1046.5]
                .into_iter()
                .enumerate()
            {
                note(i as f32 * 0.117, f, 0.55, 0.29, 0.);
            }
            // The little fanfare has learnt to applaud itself, slightly flat.
            note(0.97, 261.63, 1.58, 0.29, 0.);
            note(1.07, 255., 1.48, 0.27, 0.025);
            note(1.27, 65.41, 1.3, 0.39, 0.49);
        }
        Purr => {
            let [rate, pitch] = Net::Pulse.draw(key);
            let base = 151. + pitch * 21.;
            note(0., base, 0.48, 0.30, -0.36);
            note(0.094 + rate * 0.027, base * 1.49, 0.38, 0.22, 0.19);
            note(0.165, base * 2.01, 0.47, 0.17, -0.41);
            note(0.19, base * 2.055, 0.48, 0.12, -0.41);
        }
        Beat => {
            note(0., lo * 0.5, 0.18, 0.27, 0.28);
            note(0.032, hi * 2., 0.31, 0.16, -0.18);
        }
        Charge => {
            note(0., lo, 0.31, 0.37, -0.31);
            note(0.064, hi * 2., 0.57, 0.29, -0.23);
        }
        Bite => {
            let [pressure, twist] = Net::Grip.draw(key);
            note(0., 164. + 18. * twist, 0.24, 0.39, 0.47 + pressure * 0.13);
            note(
                0.07 - 0.022 * pressure,
                73.42 - pressure * 7.,
                0.56,
                0.45,
                0.48,
            );
        }
        Pulse => {
            note(0., lo * 0.48, 0.56, 0.37, -0.30);
            note(0.048, hi * 0.9, 0.63, 0.22, -0.42);
            note(0.145, lo * 1.9, 0.69, 0.13, -0.5);
        }
        Heart | Maw | Sink => {
            let [pace, depth] = Net::Pulse.draw(key);
            let amp = if event == Heart { 0.23 } else { 0.37 };
            let gap = 0.279 + 0.063 * pace;
            note(0., 61. + 6. * depth, 0.40, amp, 0.77);
            note(gap, 76. + 5. * depth, 0.47, amp * 0.78, 0.49);
            if event == Maw {
                note(0.09, lo * 0.625, 0.48, 0.36, 0.71);
                note(0.26, 98., 0.79, 0.38, 0.52);
                note(0.68, 110., 1., 0.27, -0.18);
                note(0.91, 109.1, 0.82, 0.22, -0.10);
            } else if event == Sink {
                note(0., lo, 1.68, 0.26, 0.42);
                note(0.2, lo * 0.507, 1.49, 0.34, 0.74);
                note(0.29, lo * 0.487, 1.41, 0.24, 0.74);
            }
        }
        Chip => {
            let [side, lift] = Net::Fracture.draw(key);
            note(0., 244. + lift * 44., 0.08, 0.20, 0.67);
            note(0.019 + side * 0.014, hi * 3.1, 0.075, 0.05, -0.15);
        }
        Break | Place => {
            note(
                0.,
                if event == Break { 98. } else { 159. },
                0.13,
                0.35,
                1.28,
            );
        }
        Gem => {
            let [side, lift] = Net::Fracture.draw(key);
            note(0., 113., 0.13, 0.27, 0.76);
            note(0.018, lo * 2., 0.31, 0.26, 0.08 + 0.055 * side);
            note(
                0.073 + lift * 0.034,
                hi * 3.,
                0.25,
                0.16 + lift * 0.04,
                0.03,
            );
        }
        Rotor => note(0., 132., 0.14, 0.17, 2.0),
        Tap => {
            note(0., lo * 0.5, 0.12, 0.26, 0.38);
            note(0.009, hi * 1.5, 0.09, 0.17, -0.04);
        }
        Hint => note(0., lo * 0.5, 0.18, 0.28, 0.06),
        Eat => {
            let [pressure, twist] = Net::Grip.draw(key);
            note(0., lo * 0.5, 0.30, 0.49, 0.6 + pressure * 0.20);
            note(0.105 + pressure * 0.027, hi * 0.5, 0.47, 0.44, -0.4);
            note(0.19 + twist * 0.043, hi, 0.4, 0.24, -0.2 + 0.19 * twist);
        }
        Coin => {
            note(0., lo * 2., 0.29, 0.37, 0.);
            note(0.065, hi * 2., 0.4, 0.34, 0.);
        }
        Buy | Right | Scan => {
            let rate = if event == Scan { 0.5 } else { 1. };
            note(0., lo * rate, 0.46, 0.5, 0.);
            note(0.095, hi * rate, 0.47, 0.44, 0.);
            note(0.195, lo * 2. * rate, 0.5, 0.37, 0.);
        }
        Grow | Star => {
            for (i, f) in [130.81, 196., 261.63, lo, hi, 523.25, 784.]
                .iter()
                .enumerate()
            {
                note(i as f32 * 0.106, *f, 0.73, 0.36, 0.);
            }
        }
    }
    if matches!(event, Chip | Break | Gem | Place | Rotor) {
        let mut rng = key | 1;
        let mut low = 0.;
        let k = if event == Chip {
            0.14
        } else if event == Rotor {
            0.08
        } else {
            0.28
        };
        for (i, sample) in buf.iter_mut().enumerate() {
            let t = i as f32 / RATE as f32;
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let raw = (rng >> 40) as f32 / 8388608. - 1.;
            low = low * 0.74 + 0.26 * raw;
            let impact = if event == Break {
                (1. - (t % 0.041) * 24.).max(0.)
            } else {
                1.
            };
            let env = (1. - t * if event == Break { 4.3 } else { 8.5 })
                .max(0.)
                .powi(2);
            *sample =
                sample.saturating_add(((low * 2. + raw * 0.28) * env * k * impact * 15000.) as i16);
        }
    }
    let weight = match event {
        Maw => 0.66,
        Feast => 0.63,
        Warp => 0.23,
        Win => 0.28,
        Sink => 0.45,
        Heart => 0.21,
        Bite => 0.33,
        Grow => 0.40,
        Purr => 0.36,
        _ => 0.,
    };
    if weight > 0. {
        breath(&mut buf, key, weight);
    }
    buf
}
pub fn play(host: &dyn ClientHost, event: Sound, key: u64) {
    let buf = render(event, key);
    if buf.is_empty() {
        return;
    }
    let chime = SoundPlay::ui("singularity_works:chime").with_volume(0.48);
    let _ = host.play_local_pcm(&chime, &buf, RATE, 1, 0, 0);
}

#[cfg(test)]
#[test]
fn no_clipped_throats() {
    use Sound::*;
    for event in [
        Beat, Charge, Bite, Pulse, Heart, Sink, Maw, Grow, Purr, Ignite, Rend, Warp, Feast, Win,
        Chip, Gem, Eat, Buy, Break, Rotor, Hint, Tap, Star, Scan, Coin, Place, Right,
    ] {
        for key in [0, 1, 2, 3, 4, 15, 65, 828, 999] {
            let buf = render(event, key);
            let peak = buf.into_iter().map(i16::unsigned_abs).max().unwrap();
            assert!((300..29_500).contains(&peak), "{event:?} {key} {peak}");
        }
    }
}

// The normal game contains no file-based mixer. Run this test on the host
// with SW_CUES pointing to a take from tools/qa/below_run.py --film.
#[cfg(test)]
#[test]
#[ignore = "requires the cue sheet of a studio take"]
fn mix_studio_take() {
    use Sound::*;
    use std::{env, fs, path::PathBuf};
    let path = PathBuf::from(env::var_os("SW_CUES").expect("set SW_CUES"));
    let sheet = fs::read_to_string(&path).unwrap();
    let mut lines = sheet.lines();
    let head: Vec<u64> = lines
        .next()
        .unwrap()
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    let [frames, hz, start]: [u64; 3] = head.try_into().unwrap();
    let len = (frames * RATE as u64 / hz) as usize;
    assert!(len < 600 * RATE as usize);
    let mut track = vec![0i32; len];
    for line in lines {
        let mut items = line.split_whitespace();
        let tick = items.next().unwrap().parse::<u64>().unwrap();
        let name = items.next().unwrap();
        let key = items.next().unwrap().parse::<u64>().unwrap();
        let kind = [
            Tap, Coin, Eat, Buy, Right, Hint, Scan, Grow, Star, Sink, Maw, Pulse, Bite, Charge,
            Heart, Beat, Purr, Chip, Break, Place, Gem, Rotor, Ignite, Rend, Warp, Feast, Win,
        ]
        .into_iter()
        .find(|id| format!("{id:?}") == name)
        .expect("invalid cue");
        let offset = ((tick - start - 1) * RATE as u64 / 20) as usize;
        for (dst, sample) in track.iter_mut().skip(offset).zip(render(kind, key)) {
            *dst += sample as i32;
        }
    }
    let peak = track.iter().map(|s| s.abs()).max().unwrap();
    assert!(peak > 100);
    let gain = (26000. / peak as f64).min(1.4);
    let wave: Vec<u8> = track
        .into_iter()
        .enumerate()
        .flat_map(|(i, v)| {
            let env = (i.min(len - 1 - i) as f64 / (0.082 * RATE as f64)).min(1.);
            ((v as f64 * gain * env) as i16).to_le_bytes()
        })
        .collect();
    fs::write(path.with_extension("s16le"), wave).unwrap();
}
