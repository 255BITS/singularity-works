//! The Underworks. The floor and shutters use server block collisions.
//! Glowing rails, nerves, pickup cages and the ridge share simulation state
//! with the actual controller interactions.
use crate::{
    below::{self, AMBER, CORAL, FLOOR, ICE, IRIS, Trip},
    economy::Game,
    geometry::*,
    nets::{Net, hash},
    pip::Pip,
};
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;
const BLACK: u32 = 0xff060614;
const WALL: u32 = 0xff121128;
const LILAC: u32 = 0xff7956a0;
const BONE: u32 = 0xfffff0d2;
const BRONZE: u32 = 0xffa26450;

pub fn roots() -> &'static [[f64; 2]] {
    static FIELD: OnceLock<Vec<[f64; 2]>> = OnceLock::new();
    FIELD.get_or_init(|| {
        (0..118)
            .map(|i| Net::Roots.draw(hash(i + 121)).map(f64::from))
            .collect()
    })
}

fn cavern(m: &mut Mesh, p: &Pip) {
    let t = p.t;
    let c = V(0.5, 66., 9.);
    // A box of solid backdrops outside the chamber. Luminous end wall at
    // the bottom of the shaft, behind the face and moving feelers.
    for s in [-1., 1.] {
        m.panel(c + Z * (71. * s), X * 70., Y * 45., BLACK);
        m.panel(c + Y * (44. * s), X * 70., Z * 72., BLACK);
        m.panel(c + X * (64. * s), Z * 72., Y * 46., BLACK);
    }
    let f = p.frame;
    let at = f.o - f.w * (p.r * 1.55);
    for i in (0..7).rev() {
        let r = p.r * (1.50 + 0.43 * i as f64);
        let red = tint(0xff2d0b24, 0xff691532, p.dread.min(1.));
        m.disc(at, f.u * r, f.v * r, 32, tint(red, BLACK, i as f64 / 6.));
    }
    for (i, &[a, b]) in roots().iter().enumerate() {
        let r = p.r * (3.1 + 0.14 * (t + i as f64).sin());
        let from = at + (f.u * a + f.v * b) * r;
        let to = from.mix(at, 0.05) + f.u * (p.r * (b * 0.08));
        m.strip(from, to, 0.037, alpha(CORAL, 0.53));
        if i % 2 == 0 {
            m.dot(from, 0.056 + 0.05 * p.pulse, BONE);
        }
    }
    let size = p.r * 2.38;
    m.ring(at, f.u * size, f.v * size, 0.022, 48, 0xff94424d);
    for j in 0..16 {
        let a = j as f64 * PI / 8. + t * 0.052;
        let outer = at + polar(f.u, f.v, a) * size;
        let inner = outer.mix(at, 0.23 + 0.09 * (a * 5. + t).sin());
        let h = polar(f.v, f.u, -a) * (size * 0.033);
        m.quad(
            outer - h,
            outer + h,
            inner,
            inner,
            tint(BRONZE, CORAL, p.pulse * 0.65),
        );
    }
}
fn shell(m: &mut Mesh, g: &Game, p: &Pip, r: &Trip) {
    let end = below::z(below::rows(g.s.tier));
    let t = p.t;
    let center = V(0.5, FLOOR - 0.02, 4.);
    m.panel(center, X * 11., Z * 29., BLACK);
    m.panel(V(0.5, FLOOR + 4., -19.02), X * 8., Y * 6., WALL);
    let dist = (end + 22.) * 0.5;
    m.panel(
        V(0.5, FLOOR + 9.6, dist - 20.),
        X * 8.2,
        Z * dist,
        0xff09081c,
    );
    for side in [-1., 1.] {
        let x = 0.5 + side * 6.53;
        let u = X * side;
        m.panel(V(x, FLOOR + 4., dist - 20.), Z * dist, Y * 5.9, 0xff0d0e20);
        for k in 0..=below::rows(g.s.tier) + 1 {
            let z = below::START + below::GATE * k as f64;
            let base = V(x, FLOOR, z);
            let reach = (z - r.target()).abs();
            let lit = (1. - reach / 16.).max(0.);
            let accent = tint(
                0xff594569,
                if side > 0. { AMBER } else { CORAL },
                lit * 0.79,
            );
            let origin = base - u * 0.17;
            // Clamped ceiling arches. The ribs move one breath behind Pip.
            let bend = 0.14 * (t * 1.4 - k as f64 * 0.45).sin();
            let knee = origin + Y * (4.95 + bend);
            let joint = knee - u * 1.83 + Y * 2.64;
            let ridge = V(0.50, FLOOR + 9.2, z);
            for (a, b) in [(origin, knee), (knee, joint), (joint, ridge)] {
                m.strip(a, b, 0.44, 0xff1d2034);
                m.strip(a, b, 0.25, 0xff382746);
                m.strip(a, b, 0.031, accent);
            }
            for h in [0.44, 3.8] {
                m.block(
                    origin + Y * h - u * 0.04,
                    u * 0.13,
                    Y * 0.16,
                    Z * 0.47,
                    BRONZE,
                );
            }
            let o = base - u * 0.052 + Y * 2.02 + Z * 2.95;
            m.panel(o, Z * 2.16, Y * 1.55, 0xff080818);
            for i in [-1., 0., 1.] {
                let lamp = o + Z * (i * 1.21) - u * 0.04;
                let hot = (0.85 + 0.15 * (t + i + z).sin()) * lit;
                m.panel(lamp, Z * 0.36, Y * 1.46, 0xff242037);
                m.panel(
                    lamp - u * 0.02,
                    Z * 0.13,
                    Y * 0.92,
                    tint(0xff523954, accent, hot),
                );
            }
            for h in [0.24, 4.25] {
                m.panel(
                    base + Y * h - u * 0.15 + Z * 2.95,
                    Z * 2.9,
                    Y * 0.041,
                    accent,
                );
            }
            let mut last = base + Z * 0.4 + Y * 6.;
            for i in 0..7 {
                let q = (i + 1) as f64 / 7.;
                let next = base - u * (0.6 + 0.58 * (t + q * 5. + z).sin())
                    + Y * (6. - q * 4.3)
                    + Z * (q * 3.5);
                m.strip(last, next, 0.17 - 0.145 * q, 0xff481336);
                m.strip(last, next, 0.027, 0xffac3051);
                last = next;
            }
            m.dot(last, 0.067, CORAL);
        }
    }
    // Runway plates provide parallax and a readable left / middle / right.
    for j in -1..=below::rows(g.s.tier) as i32 {
        let z = below::START + (j + 1) as f64 * below::GATE;
        let current = j == r.row as i32;
        let under = j < r.row as i32;
        for k in 0..3 {
            let at = V(below::X[k], FLOOR + 0.013, z);
            let floor = if current {
                0xff252540
            } else if under {
                0xff191729
            } else {
                0xff13152a
            };
            let accent = if !current {
                if under { 0xff57415d } else { 0xff30324b }
            } else if r.end(&g.s) {
                [ICE, 0xff484158, CORAL][k]
            } else if k == r.gold() as usize {
                AMBER
            } else if k == r.aim as usize {
                if r.safe() { ICE } else { IRIS }
            } else {
                0xff45425f
            };
            m.panel(at, X * 1.977, Z * 2.97, floor);
            m.panel(
                at + Y * 0.002,
                X * 1.81,
                Z * 2.83,
                tint(floor, accent, if current { 0.12 } else { 0.045 }),
            );
            for side in [-1., 1.] {
                let rail = at + X * (1.86 * side) + Y * 0.018;
                m.panel(rail, X * 0.042, Z * 2.9, accent);
                m.panel(
                    rail + Z * 2.71 - X * (side * 0.42),
                    X * 0.44,
                    Z * 0.041,
                    accent,
                );
                m.panel(
                    rail - Z * 2.67 - X * (side * 0.4),
                    X * 0.40,
                    Z * 0.043,
                    accent,
                );
            }
            for dz in [-1.95, 1.95] {
                m.panel(at + Y * 0.004 + Z * dz, X * 1.69, Z * 0.029, BLACK);
            }
            if current && !r.end(&g.s) && k != r.blocked() as usize {
                for dz in [1.86, 2.28, 2.69] {
                    let pt = at + Y * 0.058 - Z * dz;
                    for sign in [-1., 1.] {
                        m.strip(pt, pt + X * (sign * 0.37) - Z * 0.23, 0.038, accent);
                    }
                }
            }
        }
    }
    let stop = V(0.5, FLOOR + 0.05, r.target() + 1.49);
    for j in 0..4 {
        let pt = stop + Y * (0.21 + 0.19 * j as f64);
        m.panel(pt, X * 6.43, Y * 0.014, alpha(LILAC, 0.44));
    }
    for i in -6..=6 {
        let o = stop + X * (i as f64);
        m.strip(
            o,
            o + Y * (0.55 + 0.085 * (t * 2. + i as f64).sin()),
            0.015,
            alpha(IRIS, 0.3),
        );
    }
}
fn eye(m: &mut Mesh, o: V, r: f64, openness: f64, hue: u32, t: f64) {
    let f = Frame::facing(o, m.cam);
    let u = f.u * r;
    let v = f.v * (r * (0.056 + 0.58 * openness));
    m.disc(o, u * 1.09, v * 1.32, 14, BLACK);
    m.disc(o, u, v, 14, hue);
    if openness < 0.1 {
        return;
    }
    m.disc(o, u * 0.86, v * 0.79, 14, BONE);
    let gaze = o + u * (0.16 * (t * 1.14).sin());
    m.disc(gaze, u * 0.46, v * 0.88, 12, hue);
    m.disc(gaze, u * 0.116, v * 0.87, 10, BLACK);
    m.dot(gaze + u * 0.11 + v * 0.25, 0.082 * r, 0xffffffff);
}
fn glow(m: &mut Mesh, pos: V, hue: u32, t: f64, amount: f64) {
    for (sz, opacity) in [(1.55, 0.07), (1.19, 0.12), (0.99, 0.28)] {
        m.disc(pos, X * sz, Z * sz, 16, alpha(hue, opacity));
    }
    m.ring(pos + Y * 0.021, X * 1.20, Z * 1.20, 0.067, 22, hue);
    for i in 0..8 {
        let a = i as f64 * PI / 4. + t * 0.55;
        let o = pos + polar(X, Z, a) * 1.13;
        m.strip(
            o,
            o + Y * ((0.46 + 0.38 * (t * 2. + a * 3.).cos()) * amount),
            0.033,
            alpha(hue, 0.65),
        );
    }
}
fn jewel(m: &mut Mesh, at: V, t: f64, size: f64, hue: u32) {
    for i in 0..6 {
        let a = t * 1.61 + i as f64 * PI / 3.;
        let p = at + polar(X, Z, a) * size;
        let q = at + polar(X, Z, a + PI / 3.) * size;
        let b = 0.53 + 0.44 * (a + 0.6).sin();
        let top = at + Y * (size * 1.59);
        let bottom = at - Y * (size * 1.62);
        m.quad(p, q, top, top, tint(hue, BONE, b * 0.90));
        m.quad(q, p, bottom, bottom, tint(hue, 0xff98194f, 1. - b));
        m.strip(p, top, 0.011, BONE);
    }
}
fn stations(m: &mut Mesh, g: &Game, p: &Pip, r: &Trip) {
    let t = p.t;
    if r.end(&g.s) {
        for sign in [-1., 1.] {
            let at = V(0.5 + 3.5 * sign, FLOOR + 0.06, r.target());
            let col = if sign > 0. { ICE } else { CORAL };
            glow(m, at, col, t, 1.9);
            let o = at + Y * (1.52 + 0.077 * (t * 2.).sin());
            // Entering a portal pulls the emblem ahead into the wall.
            let near = ((o - m.cam).len() / 3.).clamp(0., 1.);
            let o = o + Z * ((1. - near) * 2.35);
            m.ring(o, X * 1.59, Y * 1.59, 0.028, 32, col);
            m.ring(o, X * 1.45, Y * 1.45, 0.014, 32, alpha(col, 0.63));
            for i in 0..7 {
                m.arc(
                    o,
                    X * 1.72,
                    Y * 1.72,
                    0.049,
                    5,
                    col,
                    i as f64 * TAU / 7. + t * sign * 0.6,
                    0.46,
                );
            }
            if sign < 0. {
                eye(
                    m,
                    o,
                    0.57 + 0.50 * near,
                    0.60 + 0.38 * (t * 1.6).sin(),
                    CORAL,
                    t,
                );
            } else {
                for i in -1..=1 {
                    jewel(
                        m,
                        o + X * (i as f64 * 0.58),
                        t + i as f64,
                        if i == 0 { 0.43 } else { 0.24 },
                        ICE,
                    );
                }
            }
        }
        return;
    }
    let dst = |i: u8| V(below::X[i as usize], FLOOR + 0.061, r.target());
    let gold = dst(r.gold());
    let violet = dst(r.aim);
    let active = if r.safe() { ICE } else { IRIS };
    for (pt, c) in [(gold, AMBER), (violet, active)] {
        glow(m, pt, c, t, 1.0);
        let at = pt + Y * (1.37 + 0.115 * (t * 2.).cos());
        if (m.cam - at).len() > 0.91 {
            m.ring(at, X * 0.88, Y * 0.88, 0.035, 20, alpha(c, 0.84));
            for i in 0..3 {
                let a = i as f64 * TAU / 3. + t;
                m.arc(at, X * 0.99, Y * 0.99, 0.08, 5, c, a, 1.05);
            }
            if c == AMBER {
                jewel(m, at, t, 0.43, AMBER);
            } else if r.safe() {
                jewel(m, at, t, 0.54, ICE);
                eye(m, at + Y * 0.74, 0.41, 0., ICE, t);
            } else {
                let eye_open = ((r.blink as i32 - 30 - (r.ticks % r.blink as u16) as i32) as f64
                    / 7.)
                    .clamp(0., 1.);
                eye(
                    m,
                    at,
                    0.66,
                    if r.sleepless { 1. } else { eye_open },
                    IRIS,
                    t,
                );
            }
        }
    }
    // A real reach from the distant body to the threatened cell. Pulse
    // sends the tip all the way back through the ribcage.
    let dest = violet + Y * 1.53;
    let start = p.frame.o + Y * 3.5 + p.frame.u * (p.focus * 2.13);
    let pull = if r.safe() { 0.43 } else { 1. };
    let mut prev = start;
    for i in 1..=23 {
        let q = i as f64 / 23. * pull;
        let arch = (PI * q).sin();
        let pos =
            start.mix(dest, q) + Y * (arch * 3.27) + X * ((t * 2.3 + q * 14.).sin() * arch * 0.79);
        let w = 0.51 * (1. - 0.87 * q);
        m.strip(prev, pos, w + 0.032, BLACK);
        m.strip(prev, pos, w * 0.91, 0xff682051);
        m.strip(
            prev,
            pos,
            w * 0.25,
            if i % 3 == 0 { IRIS } else { 0xffd8496e },
        );
        prev = pos;
    }
    if r.wave(&g.s) {
        let z = r.wave_z(&g.s);
        let top = 0.38 + 0.07 * (t * 5.).sin();
        for i in 0..22 {
            let at = V(-5.8 + i as f64 * 0.599, FLOOR + 0.058, z);
            let tip = at + Y * (top + 0.19 * (i as f64 * 13. + t * 7.).cos());
            m.panel(at + Y * 0.19, X * 0.305, Y * 0.19, 0xff8b1647);
            m.quad(at - X * 0.29, at + X * 0.29, tip, tip, 0xffff6472);
            m.panel(at, X * 0.33, Z * 0.51, 0x77ff2551);
        }
    }
    if r.shield > 0 {
        let org = V(m.cam.0, FLOOR + 0.1, m.cam.2);
        let v = 1. - r.shield as f64 / 40.;
        let dist = 1.1 + v * 6.;
        m.ring(org, X * dist, Z * dist, 0.081, 32, alpha(ICE, 1. - v * 0.8));
        m.ring(
            org + Y * 0.14,
            X * (dist * 0.885),
            Z * (dist * 0.885),
            0.025,
            32,
            alpha(ICE, 1. - v * 0.8),
        );
    }
}
pub fn scene(m: &mut Mesh, g: &Game, p: &Pip, r: &Trip) {
    cavern(m, p);
    p.draw(m);
    shell(m, g, p, r);
    stations(m, g, p, r);
}
