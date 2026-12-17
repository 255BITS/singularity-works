//! Pip is an animated mesh in the level, built from a breathing mantle,
//! tapered swept limbs, watchful eyes and an enamel mask. Mass doubles with
//! each workshop. All three linear dimensions scale by the cube root of mass.
use crate::{
    economy::{BODY_Y, Game, ORE_COLOR},
    geometry::*,
    nets::Net,
};
use std::f64::consts::{PI, TAU};

const INK: u32 = 0xff140e29;
const MINT: u32 = 0xff76fbe3;
const GOLD: u32 = 0xffffbf46;
const LIME: u32 = 0xffe2ff9e;

fn dental_field() -> &'static [[f64; 2]] {
    static FIELD: std::sync::OnceLock<Vec<[f64; 2]>> = std::sync::OnceLock::new();
    FIELD.get_or_init(|| (0..1536).map(|i| Net::Dentition.series(371, i)).collect())
}

// Reconstruct the heart from Bloom's particle cloud. Use the median along
// each ray, so individual outliers cannot turn the pupil inside out.
fn heart(m: &mut Mesh, center: V, u: V, v: V, color: u32) {
    const N: usize = 32;
    static RIM: std::sync::OnceLock<[[f64; 2]; N]> = std::sync::OnceLock::new();
    let rim = RIM.get_or_init(|| {
        let mut groups: [Vec<f64>; N / 2 + 1] = Default::default();
        for i in 0..1536 {
            let [x, y] = Net::Bloom.series(933, i);
            let sector = (x.abs().atan2(y) * N as f64 / TAU).round() as usize;
            groups[sector].push(x.hypot(y));
        }
        let radii = groups.map(|mut g| {
            g.sort_unstable_by(f64::total_cmp);
            g.get(g.len() / 2).copied().unwrap_or(0.7)
        });
        std::array::from_fn(|i| {
            let (x, y) = (i as f64 * TAU / N as f64).sin_cos();
            let r = radii[i.min(N - i)];
            [x * r, y * r]
        })
    });
    let at = |i: usize| center + u * rim[i % N][0] + v * rim[i % N][1];
    for i in (0..N).step_by(2) {
        m.quad(center, at(i), at(i + 1), at(i + 2), color);
    }
}

pub fn scale(tier: f64) -> f64 {
    0.94 * 2f64.powf(tier / 3.)
}

pub struct Pip {
    pub hungry: bool,
    pub frame: Frame,
    pub r: f64,
    pub t: f64,
    pub eat: f64,
    pub morph: f64,
    pub accent: u32,
    pub seed: u64,
    pub tier: usize,
    pub dread: f64,
    pub opening: f64,
    pub pulse: f64,
    pub blind: f64,
    pub watching: f64,
    pub focus: f64,
    pub focus_y: f64,
    pub joy: crate::joy::Motion,
}
impl Pip {
    pub fn pose(game: &Game, cam: V, t: f64, delta: f64) -> Self {
        let s = &game.s;
        let timer = if s.done() { 230. } else { 95. };
        let phase = (1. - (game.growth as f64 - delta) / timer).clamp(0., 1.);
        let morph = if game.growth > 0 {
            (PI * phase).sin()
        } else {
            0.
        };
        let k = phase * phase * (3. - 2. * phase);
        // Meals increase the body's volume smoothly. Completing the machine
        // supplies the remaining energy for exactly one full doubling.
        let bite = ((game.feeding as f64 - delta) / 16.).clamp(0., 1.);
        let progress = ((s.meals as f64 - bite) / s.need_meals() as f64).clamp(0., 1.);
        let partial = if s.done() {
            0.
        } else {
            (1. + 0.5 * progress).log2()
        };
        let tier = (s.tier as f64 + partial - (1. - k) * (1. - 1.5_f64.log2())).max(0.);
        let rad = scale(tier);
        let eat = if game.feeding == 0 {
            0.
        } else {
            (PI * (game.feeding as f64 - delta).max(0.) / 16.).sin()
        };
        let below = s.below.trip.is_some();
        let dread = crate::below::hungry(s)
            .max(if below { 0.64 } else { 0. })
            .max((s.space.step() as f64 * 0.009 + s.drones as f64 * 0.036).min(0.94));
        let attention = if game.watching > 0 {
            ((PI * game.watching as f64 / if below { 28. } else { 64. }).sin()).max(0.)
        } else {
            0.
        };
        let opened = (game.reveal as f64 / 51.).min(1.);
        let focus = s
            .below
            .trip
            .as_ref()
            .map_or(0., |r| if r.end(s) { 0. } else { r.aim as f64 - 1. });
        let blind = s
            .below
            .trip
            .as_ref()
            .map_or(0., |r| if !r.end(s) && r.safe() { 1. } else { 0. });
        let breath = game.hunger.as_ref().map_or(0, |h| h.level() as u64);
        let [rate, amplitude] = Net::Pulse
            .draw(s.appearance ^ 0x22e9 ^ breath.rotate_left(22))
            .map(f64::from);
        let pulse = (0.5 + 0.5 * (t * (1.72 + 0.38 * rate) + amplitude).cos()).powi(6);
        let joy = game.joy.motion(delta);
        let opening = (dread * (0.93 + 0.07 * pulse)
            + eat * 0.36
            + 0.63 * opened
            + 0.43 * morph
            + joy.smile * 0.65
            + joy.expansion * 0.45
            + 0.29 * attention
            - blind * 0.26)
            .clamp(0., 1.);
        let diameter = if below { 4.82 + 1.48 * dread } else { rad };
        let r = diameter
            * (1. + 0.02 * (t * 1.6).sin() + eat * 0.061 + morph * 0.069 + pulse * dread * 0.024
                - 0.085 * joy.squeeze
                + 0.155 * joy.expansion);
        let wave = (t * 0.98).sin() * 0.082 + (t * 1.73).sin() * 0.021;
        let center = if below {
            V(
                0.5 + 0.32 * wave - 0.34 * focus,
                67.31 + wave * 2.,
                crate::below::z(crate::below::rows(s.tier)) + 18.7 + blind * 0.93,
            )
        } else {
            V(
                0.5 + (t * 0.7).sin() * r * 0.055 + joy.shake * r * 0.038,
                BODY_Y + wave * r.sqrt() - eat * 0.22
                    + 0.24 * morph
                    + 0.035 * r * dread
                    + r * (joy.expansion * 0.043 - 0.083 * joy.squeeze - 0.078 * joy.smile * dread),
                // Rise out past the windmills as mass increases. The whole mask
                // stays visible at the dock throughout a complete growth pulse.
                (4.8 + (rad - 0.94) * 2.82 + (rad - 1.90).max(0.) * 0.50
                    - eat * 0.52
                    - rad * (0.45 * opened + 0.18 * attention + 0.12 * morph))
                    .max(3.79 * r - 3.5),
            )
        };
        let mut frame = Frame::facing(center, cam);
        // Keep the mask upright but give the character a curious head tilt.
        let roll = 0.052 * (t * 1.14).sin()
            + 0.13 * eat
            + dread * (0.079 * (t * 0.53).sin() + 0.09 * opened)
            + joy.roll * 0.16
            + joy.shake * 0.058;
        frame.u = polar(frame.u, frame.v, roll);
        frame.v = frame.w.cross(frame.u);
        let accent = tint(MINT, ORE_COLOR[s.wants as usize], 0.46);
        Self {
            hungry: game.hunger.is_some(),
            frame,
            r,
            t,
            eat,
            morph,
            accent,
            seed: s.appearance,
            tier: s.tier as usize,
            dread,
            opening,
            pulse,
            blind,
            watching: attention,
            focus,
            focus_y: 0.,
            joy,
        }
    }
    fn skin(&self, n: V, phase: f64) -> u32 {
        let light = V(-0.53, 0.77, 0.34).dot(n).clamp(-1., 1.);
        let glint = (light * 0.88 + 0.1).max(0.).powi(5);
        let rim = (1. - n.2.abs()).powi(3);
        let oil = (phase + self.t * 0.8).sin() * 0.5 + 0.5;
        let fear = (0.22 + self.dread * 0.94).min(1.);
        let mid = tint(
            tint(0xff272050, 0xff125261, oil),
            tint(0xff291430, 0xff320e26, oil),
            fear,
        );
        let base = tint(0xff050516, mid, (0.58 + light * 0.56).clamp(0., 1.));
        let edge = tint(
            tint(0xff7748ac, self.accent, oil),
            tint(0xff902958, 0xff6b5eb1, oil),
            fear,
        );
        let c = tint(base, edge, (0.51 * rim + 0.49 * glint).min(0.74));
        tint(
            c,
            0xfffa4f45,
            self.morph * 0.09
                + self.eat * 0.07
                + self.pulse * 0.09 * self.dread
                + self.joy.expansion * 0.23,
        )
    }
    pub(crate) fn mantle(&self, m: &mut Mesh) {
        let f = self.frame;
        let r = self.r;
        let t = self.t;
        let mut prev = [f.o; 25];
        for j in 0..=12 {
            let lat = PI * (j as f64 / 12. - 0.5);
            let mut next = [f.o; 25];
            for i in 0..=24 {
                let a = TAU * i as f64 / 24.;
                let q = (1.
                    + 0.055 * (a * 5. + t).cos() * lat.cos()
                    + 0.032 * (a * 3. - t * 0.8 + lat * 5.).sin() * lat.cos())
                    * r;
                let (v, h) = lat.sin_cos();
                next[i] = f.p(
                    a.cos() * h * q * (1.07 + 0.22 * self.joy.squeeze),
                    v * q
                        * (0.92 - 0.045 * self.eat - 0.19 * self.joy.squeeze
                            + 0.08 * self.joy.expansion),
                    a.sin() * h * q * 0.89,
                );
                if j == 0 || i == 0 {
                    continue;
                }
                let theta = a - PI / 24.;
                let p2 = lat - PI / 24.;
                let n = V(theta.cos() * p2.cos(), p2.sin(), theta.sin() * p2.cos());
                let color = self.skin(n, a * 3. + lat * 3.);
                m.quad(prev[i - 1], prev[i], next[i], next[i - 1], color);
            }
            prev = next;
        }
    }

    // A moving centre line with a circular frame transported down its length.
    // The model supplies correlated reach and curl, so every arm has its own
    // silhouette and the smaller feeding motion does not reroll its shape.
    fn arm(&self, m: &mut Mesh, index: usize, count: usize) {
        let t = self.t;
        let r = self.r;
        let f = self.frame;
        let i = index as f64;
        let [curl, reach] = Net::Tendril
            .draw(self.seed + index as u64 * 19)
            .map(f64::from);
        let theta = TAU * (i + 0.17) / count as f64
            + 0.078 * (i * 3. + t * 0.63).sin()
            + 0.055 * (i * 16.77).sin();
        let (s, c) = theta.sin_cos();
        let radial = f.u * c + f.v * s;
        let side = f.u * (-s) + f.v * c;
        let pace = 0.68 + 0.04 * (i % 5.);
        let turn = (if index % 2 == 0 { 1. } else { -1. }) * (0.82 + 0.22 * curl);
        let reach = (0.86 + reach * 0.30 + if s < -0.2 { 0.19 } else { 0. })
            * (1. + self.morph * 0.12 + self.dread * (0.32 + 0.38 * (i * 7.21).sin().abs()));
        let phase = i * 3.91;
        let ripple = crate::chorus::surface(self.t, self.seed, index, self.dread, self.joy);
        let curve = |p: f64| {
            let wiggle = (phase + t * pace - p * 4.3).sin();
            let a = p * 2.25;
            let extend = 0.61
                + reach * (a.sin() * 0.90 + 0.20 * p)
                + 0.09 * p * wiggle
                + self.dread * 0.19 * p * (phase + p * 6.7 + t * 1.7).cos();
            let tuck =
                self.joy.squeeze * 0.54 + self.joy.smile * (0.22 + 0.11 * (i * 3. + t * 5.).cos());
            let extend = extend + p * p * (0.45 * self.joy.expansion - 0.71 * tuck);
            let bend = turn * p * p * tuck * 1.14
                + self.joy.shake * 0.093 * p
                + turn * p * p * (0.72 + curl * 0.36)
                + p * (0.26 * wiggle + 0.13 * (a * 2.).cos());
            let forward = 0.06
                + (0.29 * (i * 2.35).cos() + 0.21 * wiggle)
                + p * (0.25 + 0.24 * curl)
                + self.dread * (0.21 + self.watching * 0.57) * p * p * (1. + (i * 3.45).cos())
                + tuck * 0.54 * p;
            f.o + radial * (r * extend)
                + side * (r * bend)
                + f.w * (r * forward)
                + (radial * ripple.0 + side * ripple.1 + f.w * ripple.2) * (r * p * p)
                - f.v * (r * p * p * (0.12 + 0.11 * wiggle + self.eat * 0.18))
        };
        let mut prev = [f.o; 6];
        let mut axis = f.w;
        for j in 0..=9 {
            let p = j as f64 / 9.;
            let pos = curve(p);
            let tangent = (curve(p + 0.005) - curve(p - 0.005)).norm();
            let b = tangent.cross(axis).norm();
            axis = b.cross(tangent).norm();
            let w = r
                * (0.225 * (1. - p).powf(1.14) + 0.015)
                * (1. + 0.05 * (21. * p - t * 2.2 + phase).sin());
            let mut next = [f.o; 6];
            for k in 0..=5 {
                let a = k as f64 * TAU / 5.;
                let normal = polar(axis, b, a);
                next[k] = pos + normal * w;
                if j == 0 || k == 0 {
                    continue;
                }
                let n = polar(axis, b, a - PI / 5.);
                let local = V(n.dot(f.u), n.dot(f.v), n.dot(f.w));
                let base = self.skin(local, i + 4. * p);
                let vein = tint(self.accent, 0xffec374e, (0.22 + self.dread * 1.32).min(1.));
                let color = if k == 2 && j % 2 == 1 {
                    tint(base, vein, 0.54 + self.pulse * 0.25)
                } else if j == 9 {
                    tint(base, vein, 0.38)
                } else if k >= 5 {
                    tint(base, 0xff734581, 0.24)
                } else {
                    base
                };
                m.quad(prev[k - 1], prev[k], next[k], next[k - 1], color);
            }
            prev = next;
        }
        let tip = curve(1.);
        if self.dread >= 0.09 || index % 3 == 0 {
            let base = curve(0.91);
            let h = (tip - base).norm().cross(f.w).norm() * r * 0.035;
            let hook = tip + (tip - base) * 0.32 - radial * (r * 0.12);
            m.quad(
                base + h,
                base - h,
                tip - h * 0.52,
                tip + h * 0.52,
                0xff85304a,
            );
            m.quad(tip + h * 0.52, tip - h * 0.52, hook, hook, 0xffffd7a2);
            for j in 0..3 {
                let mid = curve(0.59 + j as f64 * 0.085);
                let spur = mid + f.w * (r * 0.11) + side * (r * (0.12 + 0.07 * self.dread) * turn);
                m.quad(mid - h, mid + h, spur, spur, 0xffcf8690);
            }
        } else {
            m.dot(tip, r * 0.04, self.accent);
            m.dot(tip, r * 0.08, alpha(self.accent, 0.21));
        }
    }
    pub(crate) fn eyes(&self, m: &mut Mesh) {
        let f = self.frame;
        let r = self.r;
        let t = self.t;
        let count = 9 + (self.dread * 8.) as usize;
        let mut placed: Vec<(f64, f64, f64)> = Vec::with_capacity(count);
        // The mask blinks by itself. The other eyes sometimes stop looking
        // around and all focus on the same player or the same prize.
        for i in 0..78 {
            if placed.len() >= count {
                break;
            }
            let [x, y] = Net::Gaze.series(self.seed, i);
            let q = x.hypot(y);
            if q < 0.2 {
                continue;
            }
            let radius = 0.736 + (q - 0.67) * 0.34 + self.opening * 0.092;
            let (x, y) = (x * radius / q * 1.07, y * radius / q * 0.98);
            let size = 0.069
                + 0.053 * (i as f64 * 8.12).sin().abs()
                + 0.072 * self.dread * (i as f64 * 2.4).sin().max(0.);
            if placed
                .iter()
                .any(|&(a, b, n)| (a - x).hypot(b - y) < 1.19 * (size + n))
            {
                continue;
            }
            placed.push((x, y, size));
            let o = f.p(x * r, y * r, 0.76 * r);
            let a = (t * (0.7 + 0.13 * q) + y * 2.8 + x * 2.3).sin();
            let blink = if a > 0.984 {
                ((1. - a) * 61.).max(0.08)
            } else {
                1.
            };
            let roll = (self.joy.height
                + 0.24 * self.joy.smile * (t * 5.9 - x * 4.1 - y * 3.4).sin())
            .clamp(0., 1.);
            let open = blink * (1. - self.blind * 0.95) * (1. - 0.53 * roll.powi(3));
            let unit = size * r;
            let axis = polar(f.u, f.v, 0.38 * x * y + 0.16 * (i as f64).cos());
            let u = axis * unit;
            let v = f.w.cross(axis) * unit * (0.86 * open);
            let white = tint(
                if i % 3 == 0 { LIME } else { self.accent },
                0xffffdcc1,
                0.33 + 0.84 * self.dread,
            );
            m.disc(o, u * 1.28, v * 1.38, 10, 0xff080510);
            m.disc(
                o + f.w * (0.005 * r),
                u * 1.10,
                v * 1.12,
                10,
                tint(0xff7d4567, 0xffc02f4b, self.dread),
            );
            m.disc(o + f.w * (0.007 * r), u, v, 10, white);
            if open > 0.18 {
                let drift = (t * 1.2 + i as f64 * 3.89).sin();
                let xoff = (drift * (1. - self.watching) * 0.19 + self.focus * 0.20
                    - x * (0.17 + self.watching * 0.18))
                    .clamp(-0.43, 0.43);
                let yoff =
                    (-y * 0.18 + self.focus_y * 0.35 * (1. - roll) + roll * 0.7).clamp(-0.49, 0.83);
                let pupil = o + u * xoff + v * yoff + f.w * (0.013 * r);
                m.disc(
                    pupil,
                    u * 0.54,
                    v * (0.87 - 0.58 * roll),
                    8,
                    tint(0xff493457, 0xffda3425, self.dread + self.opening * 0.2),
                );
                m.disc(
                    pupil + f.w * (0.004 * r),
                    u * (0.24 + 0.11 * self.pulse),
                    v * (0.79 - 0.59 * roll),
                    8,
                    0xff100318,
                );
                m.dot(
                    pupil - u * 0.17 + v * 0.32 + f.w * (0.009 * r),
                    unit * 0.156,
                    0xffffffff,
                );
            }
        }
    }
    pub(crate) fn maw(&self, m: &mut Mesh) {
        let k = (self.opening * 1.34).min(1.);
        if k < 0.06 {
            return;
        }
        let f = self.frame;
        let r = self.r;
        let t = self.t;
        let y = (-0.31 + 0.095 * k) * r;
        let o = f.p(0., y, 0.941 * r);
        let u = f.u * r * (0.49 + 0.243 * k + 0.067 * self.joy.expansion);
        let v =
            f.v * r * (0.075 + 0.381 * k + 0.072 * self.joy.expansion - 0.094 * self.joy.squeeze);
        let z = f.w * r;
        let throb = 0.025 * (t * 3.4).sin() + 0.048 * self.pulse;
        // The lip, gumline and throat are nested asymmetric rings. The
        // heat inside is visible even when the enamel lure is down.
        m.disc(o, u * 1.09, v * 1.13, 32, 0xff0c061b);
        m.disc(o + z * 0.004, u * 1.04, v * 1.04, 32, 0xff922441);
        m.disc(o + z * 0.008, u * 0.99, v * (0.97 + throb), 32, 0xff390925);
        m.disc(o + z * 0.011, u * 0.96, v * 0.91, 32, 0xff090310);
        m.disc(o + z * 0.015, u * (0.70 + throb), v * 0.67, 24, 0xff25051a);
        m.disc(o + z * 0.018, u * 0.62, v * 0.54, 24, 0xff030109);
        if self.hungry && k > 0.28 {
            self.folds(m, o + z * 0.019, u, v, k);
        }
        if k > 0.35 {
            let look = 0.105 * (t * 1.51).sin() * (1. - self.watching) + 0.2 * self.focus;
            let eye = o - u * 0.038 + z * 0.02;
            let height = ((k - 0.35) / 0.65).min(1.) * (1. - self.blind * 0.96);
            let flat = v * height;
            m.disc(eye, u * 0.435, flat * 0.41, 22, 0xff8a1239);
            m.disc(eye + z * 0.004, u * 0.38, flat * 0.315, 22, 0xffff613e);
            m.disc(eye + z * 0.006, u * 0.29, flat * 0.265, 18, 0xffffbb68);
            let pleasure = self.joy.smile;
            let pupil = eye + u * (look * (1. - pleasure)) + z * 0.01;
            if pleasure > 0.26 {
                // Only the throat looks directly at you while the other
                // eyes roll up. Its pupil distends with each purr.
                let b = pleasure * (1. + 0.32 * self.joy.expansion);
                let hu = u * (0.05 + 0.155 * b);
                let hv = flat * (0.085 + 0.236 * b);
                heart(m, pupil, hu * 1.18, hv * 1.19, 0xffab072e);
                heart(m, pupil + z * 0.003, hu, hv, 0xff18021e);
                heart(m, pupil + z * 0.005, hu * 0.54, hv * 0.54, 0xffff426d);
            } else {
                m.disc(pupil, u * 0.128, flat * 0.315, 16, 0xff9d0925);
                m.disc(
                    pupil + z * 0.003,
                    u * (0.048 + throb * 0.3),
                    flat * 0.375,
                    12,
                    0xff07010d,
                );
            }
            if height > 0.18 {
                m.dot(
                    pupil + z * 0.006 - u * 0.047 + flat * 0.121,
                    0.023 * r * height,
                    0xfffff2c7,
                );
            }
        }
        // Sample both arches of the learned distribution once. Keep the
        // teeth staggered across the lip and let long canines grow inward.
        for side in 0..2 {
            let sign = if side == 0 { 1. } else { -1. };
            let teeth = 12 + (self.dread * 6.) as usize;
            let mut lengths = [0.0f64; 20];
            for &[a, b] in dental_field() {
                if b * sign <= 0. {
                    continue;
                }
                let index = (((a + 1.) * 0.5 * teeth as f64) as usize).min(teeth - 1);
                lengths[index] = lengths[index].max(b.abs().min(1.));
            }
            for (j, &tooth) in lengths.iter().enumerate().take(teeth) {
                let phi = (j as f64 + 0.49 + sign * 0.09) / teeth as f64 * PI;
                let (s, c) = phi.sin_cos();
                let n = u * c + v * (s * sign);
                let tangent = u * (-s) + v * (c * sign);
                let at = o + n * 0.963 + z * 0.046;
                let width = tangent * (PI / teeth as f64 * 0.39);
                let length = (0.21
                    + 0.27 * tooth
                    + 0.078 * (j as f64 * 8.3 + t * 0.41).sin()
                    + if tooth > 0.85 { 0.16 } else { 0. })
                    * (0.69 + 0.31 * k);
                let tip = at - (u * (c * 0.53) + v * (sign * (s * 0.66 + 0.42))) * length
                    + z * 0.029
                    + width * 0.45;
                let lip = at - n * 0.081 + z * 0.018;
                m.quad(
                    at - width,
                    at + width,
                    lip + width * 0.93,
                    lip - width * 0.93,
                    0xffda5462,
                );
                m.quad(lip - width * 0.93, lip, tip, tip, 0xffffecc2);
                m.quad(lip, lip + width * 0.93, tip, tip, 0xffc89a97);
            }
        }
        if k > 0.62 {
            for i in [1., 4., 7., 8.] {
                let a = PI * i / 10.;
                let h = (0.46 + 0.21 * (t + i).sin()) * a.sin();
                let s = o + u * (a.cos() * 0.89) + v * (0.78 * a.sin()) + z * 0.098;
                m.strip(s, s - v * h, 0.004 * r, 0xb2ffc0c0);
                m.dot(s - v * h, 0.013 * r, 0xffe59cac);
            }
        }
    }
    // Reconstruct the folded edge from the generated joint distribution.
    // The inner fold runs backwards against a slower outer contraction.
    fn folds(&self, m: &mut Mesh, o: V, u: V, v: V, open: f64) {
        const N: usize = 40;
        static RIM: std::sync::OnceLock<[f64; N]> = std::sync::OnceLock::new();
        let radii = RIM.get_or_init(|| {
            let mut by_angle: [Vec<f64>; N] = std::array::from_fn(|_| Vec::new());
            for i in 0..1536 {
                let [x, y] = Net::Gullet.series(97, i);
                let j = (y.atan2(x).rem_euclid(TAU) * N as f64 / TAU).round() as usize % N;
                by_angle[j].push(x.hypot(y));
            }
            by_angle.map(|mut v| {
                v.sort_unstable_by(f64::total_cmp);
                v.get(v.len() / 2).copied().unwrap_or(0.6)
            })
        });
        let force = self.eat + 0.67 * self.joy.expansion;
        let turn = self.t * 0.23 + 0.53 * force;
        let point = |i: usize, inside: bool| {
            let a = i as f64 * TAU / N as f64;
            let radius = radii[i % N];
            let slide = (a * 3. - self.t * 4.8).sin() * 0.032;
            let (d, b) = if inside {
                (0.34 + 0.36 * radius + slide - 0.08 * force, a + turn)
            } else {
                (0.70 + 0.23 * radius + slide, a + turn + 0.16 + force * 0.13)
            };
            o + polar(u, v, b) * d
        };
        for i in 0..N {
            let a = point(i, false);
            let b = point(i + 1, false);
            let c = point(i + 1, true);
            let d = point(i, true);
            let edge = tint(
                0xff400d2f,
                0xffbe2448,
                (radii[i] - 0.26) * (open + force * 0.44),
            );
            m.quad(a, b, c, d, edge);
            if i % 2 == 0 {
                m.strip(
                    d,
                    c,
                    self.r * 0.006,
                    tint(0xff8f1c46, self.accent, 0.31 * force),
                )
            }
        }
    }
    pub(crate) fn mask(&self, m: &mut Mesh) {
        let f = self.frame;
        let t = self.t;
        let lift = (self.opening * 1.22).clamp(0., 1.);
        let grin = self.joy.smile;
        let size =
            self.r * (0.53 - 0.246 * lift + 0.012 * self.eat + (0.086 - 0.035 * self.dread) * grin);
        let sway = (0.127 * (t * 1.07).sin() + 0.055 * (t * 2.65).sin()) * lift;
        let o = f.p(
            sway * self.r,
            self.r * (0.016 + (0.453 - 0.037 * self.dread * grin) * lift),
            self.r * (1.02 + (0.21 - 0.145 * self.dread * grin) * lift),
        );
        let axis = polar(
            f.u,
            f.v,
            lift * (0.19 * (t * 1.35).sin() - 0.22) + 0.14 * self.joy.roll,
        );
        let u = axis * size * (1. + grin * 0.116 + self.joy.squeeze * 0.1);
        let v = f.w.cross(axis) * size * (1. - 0.17 * self.joy.squeeze + 0.09 * self.joy.expansion);
        let d = f.w * size;
        if lift > 0.26 {
            for side in [-1., 1.] {
                let origin = f.p(self.r * 0.58 * side, self.r * 0.69, self.r * 0.73);
                let knot = o + u * (side * 0.59) + v * 0.65;
                let middle = origin.mix(knot, 0.53) - v * (0.21 + 0.08 * (t + side).cos());
                for (a, b) in [(origin, middle), (middle, knot)] {
                    m.strip(a, b, size * 0.055, 0xff361025);
                    m.strip(a, b, size * 0.017, 0xfff28973);
                }
            }
        }
        // Stepped, bevelled edge with a thinner upper highlight.
        m.disc(
            o - d * 0.025 - v * 0.045,
            u * 1.08,
            v * 1.08,
            32,
            0xff0d1021,
        );
        m.disc(o, u * 1.035, v * 1.035, 32, 0xffb76526);
        m.disc(
            o + d * 0.02 + v * 0.025,
            u,
            v,
            32,
            tint(0xffffdf68, 0xffffd57d, lift),
        );
        m.arc(
            o + d * 0.025 + v * 0.026,
            u * 0.97,
            v * 0.97,
            0.069,
            18,
            0xfffff3b0,
            0.51,
            2.35,
        );
        m.arc(
            o + d * 0.026 + v * 0.025,
            u * 0.985,
            v * 0.985,
            0.090,
            16,
            GOLD,
            PI + 0.43,
            2.42,
        );
        if self.dread > 0.19 {
            for (i, &(x, y)) in [(-0.76, 0.62), (0.79, -0.55), (-0.42, -0.89), (0.51, 0.85)]
                .iter()
                .enumerate()
            {
                if self.dread * 4.8 < i as f64 {
                    break;
                }
                let base = o + u * x + v * y + d * 0.041;
                let joint = o + u * (x * 0.71) + v * (y * 0.88) + d * 0.046;
                let tip = o + u * (x * 0.57) + v * (y * 0.56) + d * 0.046;
                m.strip(base, joint, size * 0.019, 0xff833f36);
                m.strip(joint, tip, size * 0.01, 0xff9f492a);
                m.strip(joint, tip + u * (0.16 * x), size * 0.007, 0xff9f492a);
            }
        }
        // Paired blinks, with bright, happy crescents while taking a bite.
        let beat = (t + 0.25).rem_euclid(5.65);
        let blink = (1. - (beat - 3.05).abs() * 10.).clamp(0., 1.);
        for sign in [-1., 1.] {
            let eye = o + u * (0.34 * sign) + v * 0.23 + d * 0.045;
            m.disc(
                o + u * (0.58 * sign) - v * 0.13 + d * 0.04,
                u * (0.151 + grin * 0.046),
                v * (0.075 + grin * 0.059),
                10,
                tint(0xffff9651, 0xffff5263, grin),
            );
            // A tiny break in the act. The older creature checks whether
            // you are watching, then puts the smile back on.
            let peek = if self.dread > 0.28 && sign > 0. {
                (1. - (self.joy.time - 0.69).abs() * 10.5)
                    .clamp(0., 1.)
                    .sqrt()
            } else {
                0.
            };
            if peek > 0.11 {
                let w = u * (0.12 + 0.065 * peek);
                let h = v * (0.05 + 0.207 * peek);
                m.disc(eye, w * 1.17, h * 1.15, 14, INK);
                m.disc(eye + d * 0.01, w, h, 14, 0xffffedd3);
                m.disc(eye + d * 0.02, w * 0.65, h * 0.74, 12, 0xffe92d45);
                m.disc(eye + d * 0.03, w * 0.29, h * 0.92, 10, 0xff0f0316);
                m.dot(
                    eye + d * 0.04 - w * 0.19 + h * 0.37,
                    size * 0.036,
                    0xffffffff,
                );
            } else if self.eat > 0.28 || grin > 0.13 {
                m.arc(
                    eye - v * 0.03,
                    u * (0.176 + grin * 0.042),
                    v * (0.204 + grin * 0.03),
                    0.44,
                    12,
                    INK,
                    0.04,
                    PI - 0.08,
                );
            } else {
                m.disc(
                    eye,
                    u * (0.095 + blink * 0.067),
                    v * (0.21 - 0.18 * blink),
                    14,
                    INK,
                );
                if blink < 0.3 {
                    m.dot(
                        eye - u * 0.023 + v * 0.085 + d * 0.012,
                        size * 0.033,
                        0xfffff5bc,
                    );
                }
            }
            if grin > 0.15 {
                // A fat tear hangs at each corner, then floats UP.
                let q = (self.joy.time * 2.2 + sign * 0.034).fract().max(0.);
                let strength = (PI * q).sin().sqrt() * grin;
                let drop =
                    o + u * (sign * (0.575 + 0.43 * q)) + v * (0.21 + 0.70 * q * q) + d * 0.082;
                let w = u * strength * 0.142;
                let h = v * strength * 0.167;
                m.disc(drop, w * 1.21, h * 1.17, 10, 0xff4b1335);
                m.disc(drop + d * 0.01, w, h, 10, 0xffff4264);
                m.dot(
                    drop - w * 0.26 + h * 0.25 + d * 0.02,
                    size * 0.050 * strength,
                    0xffffefc4,
                );
            }
        }
        let smile = o + v * 0.11 + d * 0.052;
        let a = PI * 1.12;
        let span = PI * 0.76;
        m.arc(
            smile,
            u * (0.626 + 0.093 * grin + 0.046 * self.joy.expansion),
            v * (0.66 + grin * 0.14 + 0.053 * self.joy.expansion),
            0.172 + (0.34 * self.eat).max(0.55 * grin),
            22,
            INK,
            a,
            span,
        );
        for angle in [a, a + span] {
            let lip = smile + polar(u * (0.567 + 0.064 * grin), v * (0.601 + 0.11 * grin), angle);
            m.disc(lip, u * 0.058, v * 0.058, 8, INK);
        }
        if self.eat > 0.4 || grin > 0.3 {
            m.arc(
                smile + d * 0.005,
                u * 0.50,
                v * (0.59 + 0.11 * grin),
                0.136,
                9,
                0xfffa7878,
                PI * 1.37,
                0.26 * PI,
            );
        }
    }
    pub fn draw(&self, m: &mut Mesh) {
        let start = m.quads.len();
        let count = 11 + self.tier / 2;
        for i in 0..count {
            self.arm(m, i, count);
        }
        self.mantle(m);
        m.sort(start, self.frame.w);
        self.eyes(m);
        self.maw(m);
        self.mask(m);
    }
}

#[cfg(test)]
#[test]
fn isotropic_growth() {
    for i in 0..10 {
        let ratio = scale(i as f64 + 1.) / scale(i as f64);
        assert!((ratio.powi(3) - 2.).abs() < 1e-11);
    }
}

#[cfg(test)]
#[test]
fn tv_mask_clearance_during_every_growth_spurt() {
    use crate::economy::{HOME, Save};
    let cam = V(HOME[0], HOME[1] + 1.62, HOME[2]);
    let (sin, cos) = 5.5_f64.to_radians().sin_cos();
    let edge = 29.5_f64.to_radians().tan();
    let mut range = (1.0_f64, 0.0_f64);
    let mut m = Mesh::new(cam);
    for tier in 0..=10 {
        let mut g = Game::new(Save {
            tier,
            feeds: 12,
            ..Default::default()
        });
        for (kind, hunger) in [(0, 0), (1, 2), (2, 3), (3, 6)] {
            g.s.below.hunger = hunger;
            g.s.meals = if kind == 3 { 0 } else { g.s.need_meals() };
            g.delight(kind);
            let n = g.joy.duration;
            for tick in (0..n).step_by(2) {
                g.joy.left = n - tick;
                g.feeding = 16u16.saturating_sub(tick) as _;
                g.reveal = 130u16.saturating_sub(tick);
                g.growth = if kind == 3 {
                    (if tier == 10 { 230u16 } else { 95u16 }).saturating_sub(tick)
                } else {
                    0
                };
                let t = 7.7 * tier as f64 + tick as f64 / 20.;
                let p = Pip::pose(&g, cam, t, 0.);
                m.quads.clear();
                p.mask(&mut m);
                // Skip the straps. Check the complete enamel silhouette
                // against the 59-degree vertical projection at the dock.
                for corner in m
                    .quads
                    .iter()
                    .skip(if p.opening * 1.22 > 0.26 { 8 } else { 0 })
                    .flat_map(|q| &q.corners)
                {
                    let V(_, y, z) = V::from(*corner) - cam;
                    let screen = 0.5 - 0.5 * (y * cos + z * sin) / (z * cos - y * sin) / edge;
                    range.0 = range.0.min(screen);
                    range.1 = range.1.max(screen);
                }
            }
        }
    }
    println!("TV mask range {range:?}");
    assert!(range.0 >= 0.025 && range.1 <= 0.77);
}
