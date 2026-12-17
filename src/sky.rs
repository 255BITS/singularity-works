//! Orbital scenery, survey trail and moving parts of the factory.
use crate::{
    economy::{Game, ORE_COLOR, PADS},
    geometry::*,
    nets::{Net, hash},
    pip::Pip,
};
use mod_api::SubmitCustomGeometryEvent;
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

const MINT: u32 = 0xff78f8dd;
const HONEY: u32 = 0xffffbf61;
const CREAM: u32 = 0xfffff6d5;
const DEEP: u32 = 0xff162339;
const CORE: V = V(0.5, 97.5, 0.5);
struct Field {
    dust: Vec<[f64; 2]>,
    gems: Vec<[f64; 2]>,
    ribbon: Vec<[f64; 2]>,
    flow: Vec<[f64; 2]>,
}
fn field() -> &'static Field {
    static FIELD: OnceLock<Field> = OnceLock::new();
    // Stationary sky samples are generated once per launch. Each individual
    // object's changing pose is evaluated in world space on every frame.
    let coords = |net: Net, n: u64| {
        (0..n)
            .map(|i| net.draw(hash(i + 8223)).map(f64::from))
            .collect()
    };
    FIELD.get_or_init(|| Field {
        dust: coords(Net::Vortex, 110),
        gems: coords(Net::Lattice, 42),
        ribbon: coords(Net::Aurora, 180),
        flow: coords(Net::Resonance, 46),
    })
}
fn background(m: &mut Mesh, g: &Game, p: &Pip) {
    let t = p.t;
    let phase = g.s.tier as f64 / 10.;
    let strength = if g.s.weather_left > 0 {
        1.
    } else {
        0.48 + phase * 0.31
    };
    let base = V(0.5, 98., -2.5);
    for (j, &[x, y]) in field()
        .ribbon
        .iter()
        .take(if p.tier >= 6 { 54 } else { 136 })
        .enumerate()
    {
        let a = x * 2.88 + 0.018 * t;
        let w = polar(Z, X, a);
        let side = polar(X, Z, -a);
        let at = base + w * 78. + Y * (14. + y * 14. + 3. * (x * 8. + 0.3 * t).sin());
        let hue = match g.s.choices[4] {
            1 => tint(0xff4bffde, 0xff4798ff, x * 0.6 + 0.45),
            2 => tint(0xffffd880, 0xffff9170, x * 0.6 + 0.45),
            _ => tint(0xff4bffde, 0xffbd9aff, x * 0.6 + 0.45),
        };
        let glow = (t * 0.9 + j as f64).sin() * 0.5 + 0.5;
        m.strip(
            at,
            at + Y * (3. + glow * 7.) + side * 1.6,
            0.78,
            alpha(hue, strength * (0.045 + 0.092 * glow)),
        );
        m.dot(at, 0.09 + glow * 0.084, alpha(CREAM, 0.38 + glow * 0.56));
    }
    // Concentric copper astrolabe behind the creature.
    let f = p.frame;
    let r = p.r;
    let center = f.o - f.w * (1.3 * r);
    let u = f.u * (2.08 * r);
    let v = f.v * (2.08 * r);
    if p.tier >= 8 {
        m.disc(
            center,
            u * 0.86,
            v * 0.86,
            48,
            if p.tier == 10 { 0xff0b0b23 } else { 0xb522183d },
        );
        m.ring(center, u * 0.89, v * 0.89, 0.04, 56, 0xc9956dff);
    }
    m.ring(center, u, v, 0.008, 64, alpha(HONEY, 0.47));
    for i in 0..10 {
        let a = i as f64 * TAU / 10. + t * 0.038;
        let color = if i < p.tier { MINT } else { alpha(HONEY, 0.38) };
        m.arc(center, u * 1.042, v * 1.042, 0.026, 6, color, a, 0.49);
        let at = center + polar(u, v, a);
        m.dot(at, 0.037 * r, color);
    }
    for (j, &[x, y]) in field()
        .dust
        .iter()
        .take(if p.tier >= 6 { 64 } else { 110 })
        .enumerate()
    {
        let drift = x.hypot(y);
        let angle = x.atan2(y) + t * (0.13 + 0.45 * phase) / (0.35 + drift);
        let a = (2.14 + drift * 1.57) * r;
        let at = center + polar(f.u, f.v, angle) * a + f.w * (r * (y + 0.3));
        let c = match g.s.choices[4] {
            1 => tint(0xff82cfff, MINT, (j % 6) as f64 / 5.),
            2 => tint(HONEY, 0xffff8e4d, (j % 6) as f64 / 5.),
            _ => tint(HONEY, MINT, (j % 6) as f64 / 5.),
        };
        m.dot(
            at,
            (0.015 + 0.01 * ((t + x * 12.).sin() + 1.)) * r,
            alpha(c, 0.83),
        );
    }
    if p.tier >= 4 {
        for (j, &[x, y]) in field().gems.iter().enumerate().take(4 * p.tier) {
            let a = x.atan2(y) - 0.091 * t;
            let distance = (2.84 + 0.71 * x.hypot(y)) * r;
            let dir = polar(f.u, f.v, a);
            let at = center + dir * distance + f.w * (r * x);
            let axis = polar(f.v, f.u, -a);
            let size = (0.059 + 0.012 * (j % 4) as f64) * r;
            m.panel(at, dir * size, axis * (size * 1.8), 0xff182c54);
            m.panel(
                at,
                dir * (size * 0.90),
                axis * (size * 1.62),
                tint(0xff439aab, 0xfff3b779, y * 0.55 + 0.47),
            );
            m.panel(at, dir * (size * 0.94), axis * (size * 0.095), DEEP);
        }
    }
}
// Each light lifts from the core and becomes a permanent part of Pip's
// crown. A coprime stride distributes new stars around the halo. The
// generator supplies their individual colour, orbit and pulse.
fn star_garden(m: &mut Mesh, g: &Game, p: &Pip) {
    let f = p.frame;
    let r = p.r;
    for j in 0..g.s.stars {
        let [x, y] = Net::Lattice.draw(1783 + j as u64).map(f64::from);
        let phase = p.t * 0.039 + TAU * ((j as usize * 17) % 40) as f64 / 40.0;
        let theta = 1.20 + 0.19 * phase.sin() + phase + 0.025 * x;
        let orbit = 1.0 + y * 0.055;
        let target = f.p(
            theta.cos() * r * 1.38 * orbit,
            theta.sin() * r * 1.07 * orbit,
            r * (1.0 + x * 0.09),
        );
        let rising = if j + 1 == g.s.stars {
            g.star_launch as f64 / 48.
        } else {
            0.
        };
        let q = 1. - rising * rising;
        let pos = (CORE + Y * 0.8).mix(target, q) + f.v * ((q * PI).sin() * r * 0.51);
        let brightness = (p.t * (1.85 + y * 0.4) + theta * 4.).sin() * 0.18 + 0.91;
        let size = r * (0.077 + rising * 0.061) * brightness * (0.15 + q * 0.85);
        let hue = if g.s.choices[4] == 1 {
            tint(MINT, 0xffa3bcff, 0.5 + x * 0.4)
        } else {
            tint(HONEY, 0xffffa487, 0.5 + x * 0.4)
        };
        m.dot(pos, size * 1.31, alpha(hue, 0.33));
        m.dot(pos, size * 0.63, hue);
        m.strip(pos - f.v * size, pos + f.v * size, size * 0.10, CREAM);
        m.strip(
            pos - f.u * (size * 0.73),
            pos + f.u * (size * 0.73),
            size * 0.09,
            CREAM,
        );
    }
}
fn factory(m: &mut Mesh, g: &Game, t: f64) {
    let s = &g.s;
    for n in 0..s.tier {
        let sign = if n % 2 == 0 { 1. } else { -1. };
        let k = (n / 2) as f64;
        let hub = V(0.5 + sign * (7. + k * 4.), 99.1 + k, 5.93 + 4. * k);
        let phase = t * sign * (0.28 + k * 0.08) + k;
        m.ring(hub, X * 2.35, Y * 2.35, 0.018, 16, alpha(MINT, 0.42));
        for j in 0..4 {
            let a = phase + j as f64 * PI / 2.;
            let dir = polar(X, Y, a);
            let normal = polar(Y, X, -a);
            let outer = hub + dir * 2.27;
            m.quad(
                hub + dir * 0.37,
                outer,
                outer + normal * 0.64,
                hub + dir * 0.65 + normal * 0.21,
                0xff344860,
            );
            m.quad(
                hub + dir * 0.59,
                outer,
                outer + normal * 0.094,
                hub + dir * 0.62 + normal * 0.063,
                HONEY,
            );
            m.panel(
                outer - dir * 0.105 + normal * 0.35,
                dir * 0.057,
                normal * 0.26,
                MINT,
            );
        }
        if n < s.below.hunger {
            let blink = (0.58 + 0.39 * (t * 1.8 + n as f64).cos()).min(1.);
            let f = Frame::facing(hub, m.cam);
            m.disc(hub, f.u * 0.97, f.v * (0.82 * blink), 12, 0xff460921);
            m.disc(hub, f.u * 0.81, f.v * (0.70 * blink), 12, 0xffffb498);
            m.disc(hub, f.u * 0.29, f.v * (0.61 * blink), 8, 0xff16051a);
        } else {
            m.disc(hub, X * 0.39, Y * 0.39, 10, DEEP);
            m.disc(hub, X * 0.25, Y * 0.25, 10, HONEY);
        }
    }
    if s.surveying {
        let pos = V::from(PADS[s.beacon as usize]) + Y * 0.06;
        let foot = V(m.cam.0, 97.045, m.cam.2);
        let dist = (pos - foot).len();
        m.ring(pos, X * 0.9, Z * 0.9, 0.11, 32, HONEY);
        m.ring(pos + Y * 0.03, X * 0.64, Z * 0.64, 0.06, 24, MINT);
        for j in 0..9 {
            let angle = j as f64 * TAU / 9. + t * 0.6;
            let offset = polar(X, Z, angle) * 0.69;
            m.strip(
                pos + offset,
                pos + Y * 3. + offset * 0.35,
                0.062,
                0x60ffdc76,
            );
        }
        m.dot(pos + Y * (2. + 0.15 * (t * 2.).sin()), 0.24, HONEY);
        if dist > 0.05 {
            for j in 0..16 {
                let q = ((j as f64 + t * 3.) / 16.).fract();
                m.dot(foot.mix(pos, q) + Y * 0.10, 0.048, CREAM);
            }
        }
    }
}
fn harvest(m: &mut Mesh, g: &Game, p: &Pip) {
    let t = p.t;
    let s = &g.s;
    let color = ORE_COLOR[s.ore as usize];
    if g.glow > 0 {
        let remaining = (g.glow as f64 / 36.).min(1.);
        let reach = 0.84 + 2.3 * (1. - remaining);
        m.ring(
            CORE - Y * 0.46,
            X * reach,
            Z * reach,
            0.028,
            36,
            alpha(MINT, 0.84 * remaining),
        );
        for (idx, &[a, b]) in field().gems.iter().enumerate() {
            let at = CORE + V(a * reach, (1. - remaining) * 1.4, b * reach);
            m.dot(
                at,
                remaining * 0.046,
                if idx % 2 == 0 { HONEY } else { MINT },
            );
        }
    }
    let boost = g.mine_flash as f64 / 9.;
    let radius = 0.87 + boost * 0.12;
    m.ring(CORE - Y * 0.505, X * radius, Z * radius, 0.052, 32, color);
    for sign in [-1., 1.] {
        let o = CORE + Y * (0.55 * sign);
        m.arc(
            o,
            X * 0.82,
            Z * 0.82,
            0.037,
            14,
            alpha(color, 0.81),
            t * sign,
            PI * 0.84,
        );
        m.arc(
            o,
            X * 0.82,
            Z * 0.82,
            0.037,
            14,
            alpha(color, 0.81),
            t * sign + PI,
            PI * 0.84,
        );
    }
    for (j, &[x, y]) in field().flow.iter().enumerate() {
        let k = j as f64;
        let a = (t * 0.46 + k * 0.231).fract();
        let offset = V(x * 0.90, 0.73 * (a - 0.25), y * 1.28);
        if boost > 0.0 {
            let at = CORE + offset * (2. - boost) + Y * (0.26 + 0.87 * (boost * PI).sin());
            m.dot(at, 0.054 * boost, if j % 3 == 0 { CREAM } else { color });
        } else if j % 3 == 0 {
            m.dot(CORE + offset, 0.019, alpha(color, 0.77));
        }
        if g.feeding > 0 || g.slot == 1 {
            let q = if g.feeding > 0 {
                (1.20 - g.feeding as f64 / 16. * 1.2 - k * 0.005).clamp(0., 1.)
            } else {
                a
            };
            let to = p.frame.o + p.frame.w * (p.r * 1.02);
            let at =
                CORE.mix(to, q) + offset * ((q * PI).sin() * 0.44) + Y * (0.8 * (q * PI).sin());
            m.dot(
                at,
                if g.feeding > 0 { 0.069 } else { 0.023 },
                if j % 4 == 0 {
                    CREAM
                } else {
                    ORE_COLOR[s.wants as usize]
                },
            );
        }
    }
    if s.grade > 0 {
        for i in 0..s.grade {
            let origin = CORE
                + Y * (0.66 + 0.03 * (t * 2.).sin())
                + X * (i as f64 * 0.20 - (s.grade - 1) as f64 * 0.10);
            m.dot(origin, 0.079, HONEY);
        }
    }
}

// A charge goes from the drill to Pip, then showers back in a heart-shaped
// spray. These are generator outputs, not authored paths for individual dots.
fn bloom(m: &mut Mesh, g: &Game, p: &Pip) {
    if g.joy.left == 0 {
        return;
    }
    static FIELD: OnceLock<Vec<[f64; 2]>> = OnceLock::new();
    let samples = FIELD.get_or_init(|| {
        (0..154)
            .map(|i| Net::Bloom.draw(hash(i + 933)).map(f64::from))
            .collect()
    });
    let f = p.frame;
    let j = p.joy;
    let glow = j.smile;
    let hot = tint(
        0xfffe5373,
        0xffffbe52,
        if g.joy.kind == 3 { 0.68 } else { 0.12 },
    );
    for (i, &[a, b]) in samples.iter().enumerate() {
        let delay = (i % 7) as f64 * 0.011;
        let progress = ((j.time - delay) / 0.90).clamp(0., 1.);
        let grow = (progress * 4.65).min(1.);
        let radius =
            1.45 + 0.47 * g.joy.level + 0.30 * j.expansion + 0.036 * (i as f64 + p.t * 3.).sin();
        let pos = f.p(
            p.r * a * radius * grow,
            p.r * ((b * radius + 0.2) * grow + progress.powi(4) * 0.91),
            p.r * (0.72 + 0.16 * (b + p.t * 1.2).sin()),
        );
        let col = if i % 5 == 0 { BONE_SPARK } else { hot };
        m.dot(
            pos,
            p.r * glow * (0.019 + 0.016 * (i % 3) as f64),
            alpha(col, glow * 0.86),
        );
    }
}

// Keep the return spark near the shoulder of the drill. From the dock the
// throat is in the centre, so crossing that line would hide its new pupil.
fn return_spark(m: &mut Mesh, g: &Game, p: &Pip) {
    if g.joy.catchable() {
        let j = p.joy;
        let glow = j.smile;
        let hot = 0xffff4567;
        let pos =
            CORE + X * (0.62 + 0.045 * (p.t * 4.).sin()) + Y * (0.71 + 0.060 * (p.t * 5.).cos());
        let f = Frame::facing(pos, m.cam);
        let size = (0.12 + 0.046 * j.expansion) * glow;
        m.dot(pos, size * 1.64, alpha(hot, 0.30));
        for side in [-1., 1.] {
            m.disc(
                pos + f.u * (size * 0.46 * side),
                f.u * (size * 0.56),
                f.v * (size * 0.55),
                8,
                hot,
            );
        }
        m.quad(
            pos - f.u * size,
            pos + f.u * size,
            pos - f.v * (size * 1.11),
            pos - f.v * (size * 1.11),
            hot,
        );
        m.dot(
            pos - f.u * (size * 0.47) + f.v * (size * 0.29),
            size * 0.23,
            BONE_SPARK,
        );
    }
}
const BONE_SPARK: u32 = 0xffffebc7;
fn eclipse(m: &mut Mesh, p: &Pip) {
    let k = (p.dread * 1.17 + p.opening * 0.18).min(1.);
    if k < 0.07 {
        return;
    }
    let f = p.frame;
    let mid = f.o - f.w * (3.7 * p.r);
    let u = f.u * p.r;
    let v = f.v * p.r;
    for j in (0..10).rev() {
        let radius = 2.34 + j as f64 * 0.56;
        m.disc(
            mid,
            u * (radius * 1.6),
            v * radius,
            28,
            alpha(0xff0b031d, k * (0.231 - j as f64 * 0.021)),
        );
    }
    let t = p.t;
    for (i, &[a, b]) in crate::depths::roots().iter().enumerate() {
        let rot = 0.13 * t;
        let n = polar(u, v, rot) * a + polar(v, u, -rot) * b;
        let at = mid + n * (6.1 + p.pulse * 0.18);
        m.strip(
            at,
            at.mix(mid, 0.094) + v * (0.059 * a),
            p.r * 0.016,
            alpha(0xffff5174, k * (0.19 + p.pulse * 0.23)),
        );
        if i % 5 == 0 {
            m.dot(at, 0.034 * p.r, alpha(CREAM, k * 0.77));
        }
    }
}
fn tendrils(m: &mut Mesh, g: &Game, p: &Pip) {
    // Independent of Pip's body, these grow out of the factory visibly
    // closer to the camera. They follow the player with a delay in the
    // sway of the tips. Hold back until the first bargain or late tiers.
    if g.s.below.hunger == 0 && p.tier < 4 {
        return;
    }
    let t = p.t;
    for s in [-1., 1.] {
        let at = V(0.5 + 3.15 * s, 96.69, 1.36);
        let mut tail = at;
        let mut prior = None;
        let h = (1.22 + p.dread * 1.41) * (1. + p.watching * 0.35);
        for j in 1..=13 {
            let q = j as f64 / 13.;
            let n = (t * 1.39 + 5.1 * q + s).sin();
            let next = at
                + V(
                    s * (0.37 * (4.5 * q).sin() + n * 0.49 - 0.49 * q),
                    q * h,
                    -q * (1.28 + 0.49 * n),
                );
            let thick = 0.21 - 0.13 * q + 0.025 * (t + q * 9.).sin();
            let offset = (next - tail).cross(m.cam - tail).norm() * thick;
            for (k, color) in [(1.26, 0xff0a0719), (1., 0xff451a3a), (0.19, 0xffcf4264)] {
                let last = prior.unwrap_or(offset);
                m.quad(
                    tail + last * k,
                    tail - last * k,
                    next - offset * k,
                    next + offset * k,
                    color,
                );
            }
            prior = Some(offset);
            tail = next;
        }
        let f = Frame::facing(tail, m.cam);
        let blink = (0.70 + (t * 1.13 + s).cos() * 0.26).min(1.);
        m.disc(tail, f.u * 0.196, f.v * 0.167 * blink, 10, 0xff120719);
        m.disc(tail, f.u * 0.158, f.v * 0.128 * blink, 10, 0xffffd79e);
        m.disc(
            tail - f.u * 0.022 * s,
            f.u * 0.054,
            f.v * 0.123 * blink,
            8,
            0xff480f28,
        );
        m.dot(tail + f.v * 0.034, 0.024, 0xffffffdd);
    }
}

// The new mark lives on the front of the actual mining block. At high
// hunger a borrowed eye blinks there as each diverted load is swallowed.
// Finishing the lift recordings lets you choose what stays on the block.
fn core_mark(m: &mut Mesh, g: &Game, p: &Pip) {
    let core = g.s.below.core;
    if (core == 0 && g.stolen == 0) || m.cam.2 > 0. {
        return;
    }
    let o = CORE - Z * 0.514;
    let u = X * (-0.29);
    let v = Y * 0.29;
    let ink = 0xff100e26;
    let hunger = (PI * g.stolen as f64 / 14.).sin().max(0.).sqrt();
    if hunger > 0.05 && (core == 0 || (p.watching > 0.18 && p.joy.smile < 0.05)) {
        let v = v * hunger;
        m.disc(o, u * 1.27, v * 0.83, 18, ink);
        m.disc(o, u * 1.10, v * 0.68, 18, 0xffffdcbd);
        let at = o + u * (0.28 * (p.t * 2.).sin());
        m.disc(at, u * 0.49, v * 0.64, 14, 0xffdd3147);
        m.disc(at, u * 0.17, v * 0.60, 12, ink);
        m.dot(at - u * 0.13 + v * 0.22, 0.025, CREAM);
        return;
    }
    if core == 0 {
        return;
    }
    m.disc(o, u * 1.16, v * 1.16, 24, ink);
    if core == 1 {
        let phase = p.t * 0.71 + g.mine_flash as f64 * 0.025;
        for k in 0..8 {
            let a = phase + k as f64 * PI * 0.25;
            let dir = polar(u, v, a);
            m.panel(
                o + dir * 0.87,
                dir * 0.19,
                polar(u, v, a + PI * 0.5) * 0.13,
                MINT,
            );
        }
        m.ring(o, u * 0.84, v * 0.84, 0.26, 24, MINT);
        m.panel(
            o,
            polar(u, v, -phase) * 0.27,
            polar(u, v, PI * 0.5 - phase) * 0.27,
            HONEY,
        );
    } else {
        m.disc(o, u, v, 24, HONEY);
        // The little mask answers a moment after the large one.
        let q = (g.joy.duration - g.joy.left) as u32;
        let yes = if q > 5 { p.joy.smile } else { 0. };
        for side in [-1., 1.] {
            let at = o + u * (side * 0.35) + v * 0.22;
            if yes > 0.36 {
                m.arc(at, u * 0.22, v * 0.20, 0.52, 7, ink, 0., PI);
                m.disc(
                    o + u * (side * 0.58) - v * 0.12,
                    u * 0.16,
                    v * 0.10,
                    6,
                    0xffff4768,
                );
            } else {
                m.disc(at, u * 0.115, v * (0.23 - 0.16 * p.pulse), 8, ink);
            }
        }
        m.arc(
            o + v * 0.09,
            u * 0.66,
            v * 0.68,
            0.20 + yes * 0.47,
            15,
            ink,
            PI * 1.12,
            PI * 0.76,
        );
    }
}

pub fn assemble(g: &Game, cam: V, delta: f64) -> Mesh {
    let t = ((g.s.active_ticks % 100000000) as f64 + delta) / 20.;
    let mut m = Mesh::new(cam);
    if g.s.space.away {
        crate::cosmic::scene(&mut m, g, t, delta);
        return m;
    }
    let p = Pip::pose(g, cam, t, delta);
    if let Some(run) = &g.s.below.trip {
        crate::depths::scene(&mut m, g, &p, run);
        return m;
    }
    if g.s.pit.away == 1 || (g.s.pit.away == 2 && g.tools.view == 0) {
        if cam.2 > -23. && g.s.pit.away == 1 {
            background(&mut m, g, &p);
            p.draw(&mut m);
        }
        crate::excavation::site(&mut m, g, t, delta);
        return m;
    }
    eclipse(&mut m, &p);
    background(&mut m, g, &p);
    factory(&mut m, g, t);
    bloom(&mut m, g, &p);
    p.draw(&mut m);
    star_garden(&mut m, g, &p);
    tendrils(&mut m, g, &p);
    harvest(&mut m, g, &p);
    core_mark(&mut m, g, &p);
    return_spark(&mut m, g, &p);
    crate::excavation::machines(&mut m, g, t, delta);
    m
}

pub fn draw(g: &Game, event: &mut SubmitCustomGeometryEvent<'_>, camera: Option<mod_api::Camera>) {
    let mut m = assemble(
        g,
        event.view.camera.into(),
        event.view.partial_tick.clamp(0., 1.) as f64,
    );
    if let Some(c) = camera
        && g.s.pit.away == 1
    {
        crate::excavation::held(&mut m, g, &c);
    }
    let usage = event.draw.usage();
    let available = usage.quad_capacity.saturating_sub(usage.quads) as usize;
    let start = m.quads.len().saturating_sub(available);
    let _ = event.draw.quads(&m.quads[start..]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{FINAL, Save};
    #[test]
    fn worst_case_geometry_fits_the_world_budget() {
        let mut peak = 0;
        for tier in 0..=FINAL {
            let mut g = Game::new(Save {
                tier,
                drones: tier,
                taps: 24,
                active_ticks: 370 * tier as u64,
                stars: 40,
                surveying: true,
                grade: 2,
                ..Default::default()
            });
            g.mine_flash = 7;
            g.feeding = 7;
            g.growth = 36;
            g.glow = 19;
            g.star_launch = 29;
            for cam in [V(0.5, 98.62, -3.5), V(-4., 98.62, -3.5), V(5., 98.62, -3.5)] {
                let m = assemble(&g, cam, 0.63);
                peak = peak.max(m.quads.len());
                assert!(
                    m.quads.len() < 4096,
                    "{} quads at tier {tier}",
                    m.quads.len()
                );
                for q in m.quads {
                    assert!(q.corners.iter().flatten().all(|v| v.is_finite()));
                }
            }
        }
        println!("Peak view budget {peak}/4096");
    }
}
