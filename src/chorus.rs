//! Pip's orbital form. Sixteen constant-length links per limb, with an
//! independently transported tube frame. The enamel stage smile has its
//! own timing and keeps looking back when the rest of the colony contracts.
use crate::{
    economy::Game,
    geometry::*,
    joy::Motion,
    motion::TRACE,
    nets::{Net, hash},
    orbit::{MINE, RETURN},
    pip::Pip,
    worlds::{self, smooth},
};
use std::f64::consts::{PI, TAU};

pub(crate) fn bend(time: f64) -> [f64; 16] {
    let period = TRACE.last().unwrap().0 as f64;
    let t = period - (period - time.rem_euclid(2. * period)).abs();
    let j = TRACE
        .partition_point(|p| p.0 as f64 <= t)
        .clamp(1, TRACE.len() - 1);
    let (a, b) = (TRACE[j - 1], TRACE[j]);
    let u = (t - a.0 as f64) / (b.0 - a.0) as f64;
    // Slope-limited Hermite interpolation keeps the pause at the end of
    // each fold, without overshooting the motion that was measured.
    let c = TRACE[j.saturating_sub(2)].1;
    let d = TRACE[(j + 1).min(TRACE.len() - 1)].1;
    let slope = |p: f64, q: f64| if p * q > 0. { 2. * p * q / (p + q) } else { 0. };
    std::array::from_fn(|i| {
        let a = a.1[i] as f64;
        let b = b.1[i] as f64;
        let left = if j == 1 {
            0.
        } else {
            slope(a - c[i] as f64, b - a)
        };
        let right = if j + 1 == TRACE.len() {
            0.
        } else {
            slope(b - a, d[i] as f64 - b)
        };
        (a + (b - a) * smooth(u) + u * (1. - u) * (left * (1. - u) - right * u)) * 0.001
    })
}

fn wriggle(t: f64, seed: u64, index: usize) -> ([f64; 16], f64) {
    let k = hash(seed ^ ((index as u64 + 11) * 741));
    let [fold, phase] = Net::Writhe.draw(k).map(f64::from);
    let offset = (phase + 1.) * 5.9;
    let speed = 0.75 + ((k >> 17) % 800) as f64 * 0.001 + 0.16 * fold;
    (bend(t * speed + offset), fold)
}

/// Lower-amplitude coupled motion at home. Integrate the same measured
/// tangent angles, even when the smaller camera uses a coarser limb mesh.
pub fn surface(t: f64, seed: u64, index: usize, dread: f64, joy: Motion) -> V {
    let (links, fold) = wriggle(t, seed, index);
    let mut tip = V::default();
    for (j, angle) in links.into_iter().enumerate() {
        let (s, c) = angle.sin_cos();
        tip = tip + V(c - 0.5, s, (angle + t * 0.3 + j as f64 * 0.31).sin() * 0.62);
    }
    tip * ((0.09 + 0.48 * dread + joy.smile * 0.28 + 0.05 * fold) / 16.)
}

/// Move the end of the chain without stretching it. First share the
/// correction over the spine, then use backward and forward kinematics to
/// keep the root attached. Limit reach before solving a near-straight limb.
fn grip(path: &mut [V; 17], target: V, pull: f64, length: f64) {
    if pull <= 0. {
        return;
    }
    let start = path[0];
    let link = length / 16.;
    let delta = target - start;
    let contact = start + delta * (0.93 * length / delta.len().max(1e-8)).min(1.);
    let goal = path[16].mix(contact, pull);
    let shift = goal - path[16];
    for (j, knot) in path.iter_mut().enumerate().skip(1) {
        *knot = *knot + shift * smooth(j as f64 / 16.);
    }
    let along = |d: V| {
        if d.len() < 1e-7 {
            X * link
        } else {
            d.norm() * link
        }
    };
    for _ in 0..9 {
        path[16] = goal;
        for j in (0..16).rev() {
            path[j] = path[j + 1] + along(path[j] - path[j + 1]);
        }
        path[0] = start;
        for j in 1..17 {
            path[j] = path[j - 1] + along(path[j] - path[j - 1]);
        }
        if (path[16] - goal).len() < link * 0.009 {
            break;
        }
    }
}

/// A leech-like reach and hold. The target is outside the rolling body
/// frame so the mouth at the tip appears fixed as Pip moves under it.
fn latch(path: &mut [V; 17], p: &Pip, i: f64, count: usize, late: f64, fold: f64, length: f64) {
    let t = p.t;
    let phase = t * (0.233 + 0.049 * fold) + i * 0.382 + fold * 1.37;
    let q = phase.rem_euclid(1.);
    let pull = smooth(q / 0.21) * smooth((0.47 + late * 0.19 - q) / 0.076);
    if pull <= 0. {
        return;
    }
    let (s, c) =
        (TAU * (i + 0.135) / count as f64 + 0.24 * (phase.floor() * 2.5 + i).cos()).sin_cos();
    let base = p.frame.o - V(0.39 * (t * 0.76).sin(), 0.33 * (t * 0.88).cos(), 0.);
    let spoke = V(-0.94 * c, s, -0.34 * c);
    let palm = V(0.34, 0.10, -0.94);
    let contact = base
        + (spoke * (1.42 + 0.20 * fold) + palm * (0.56 + 0.15 * (i * 5.73).sin()))
            * (3.98 + 2.41 * late);
    grip(path, contact, pull * (0.56 + late * 1.28).min(1.), length);
}

fn limb(m: &mut Mesh, p: &Pip, index: usize, count: usize, late: f64) -> (V, f64) {
    let r = p.r;
    let f = p.frame;
    let i = index as f64;
    let t = p.t;
    let (angles, fold) = wriggle(t, p.seed, index);
    let [curl, reach] = Net::Tendril
        .draw(hash(p.seed + index as u64))
        .map(f64::from);
    let theta = TAU * (i + 0.135) / count as f64 + 0.074 * (t * 0.69 + i * 3.06).sin();
    let out = polar(f.u, f.v, theta);
    let aside = f.w.cross(out);
    let turn = if index % 2 == 0 { 1. } else { -1. };
    let mut path = [f.o; 17];
    path[0] = f.o + out * (r * 0.69) + f.w * (r * (0.115 + 0.23 * curl));
    let wave = p.joy;
    let length = r
        * (1.29 + 0.51 * late + 0.27 * reach + 0.23 * fold)
        * (1. + 0.26 * wave.expansion - 0.14 * wave.squeeze);
    // The base pushes out, the far half searches, fixes, and then tugs.
    // The two ends of a projected loop pass on opposite sides in depth.
    let scan = (t * (1.05 + fold * 0.14) + i * 6.8).sin();
    let turn3 = (i * 1.92 + t * 0.53).sin() * 0.63;
    for j in 0..16 {
        let q = (j as f64 + 0.5) / 16.;
        let k = smooth(q * 4.3);
        let a = angles[j];
        let (s, c) = a.sin_cos();
        let excite = (t * 5.8 - q * 6.9 + i).sin() * wave.smile;
        let direction = (out * (1. - k + k * c + 0.105 * late)
            + aside * (s * k * turn + q * (0.18 * scan + 0.24 * excite))
            + f.w
                * (0.04
                    + 0.16 * turn3
                    + 0.44 * k * (q * 5.6 + turn3 + a * 0.21).sin()
                    + q * (0.23 * wave.smile + p.watching * 0.42)))
            .norm();
        path[j + 1] = path[j] + direction * (length / 16.);
    }
    latch(&mut path, p, i, count, late, fold, length);
    let mut prev = [path[0]; 6];
    let mut axis = f.w;
    let mut last_radius = 0.;
    for j in 0..=16 {
        let q = j as f64 / 16.;
        let c = path[j];
        let tangent = (path[(j + 1).min(16)] - path[j.saturating_sub(1)]).norm();
        let cross = tangent.cross(axis).norm();
        axis = cross.cross(tangent).norm();
        let knot = (q - ((t * 0.38 + i * 0.42).fract() * 1.4 - 0.2)).abs();
        let food = 1. + (0.33 + wave.smile * 0.42) * (-knot * knot * 93.).exp();
        let width = (0.155 - 0.136 * q + 0.014 * curl)
            * (1. + 0.10 * (q * 35. - t * 2. + i).cos() + 0.07 * wave.shake)
            + late * 0.033 * smooth((q - 0.78) * 6.);
        let radius = (width * r * food).max(0.085);
        last_radius = radius;
        let mut ring = [c; 6];
        for k in 0..=5 {
            let a = k as f64 * TAU / 5.;
            ring[k] = c + polar(axis, cross, a) * radius;
            if j == 0 || k == 0 {
                continue;
            }
            let n = polar(axis, cross, a - PI / 5.);
            let gloss = n.dot((f.w + f.v * 0.69 - f.u * 0.58).norm()).max(0.);
            let veins = 0.5 + 0.5 * (i * 6.4 + 5. * q - t * 0.8).sin();
            let flesh = tint(0xff482047, 0xff9b365e, veins * 0.78 + 0.2 * wave.smile);
            let blush = if index % 3 == 0 {
                0.35 + 0.59 * late
            } else {
                0.14 * late
            };
            let rubber = tint(
                0xff140e25,
                tint(0xff513580, flesh, blush),
                0.05 + 0.91 * gloss,
            );
            let edge = tint(0xff73afda, 0xffff9b92, late * 0.71 + veins * 0.29);
            let col = tint(
                tint(rubber, flesh, (food - 1.) * 0.66 + blush * 0.31),
                edge,
                gloss.powi(9) * 0.61 + if j % 3 == 0 { 0.056 } else { 0. },
            );
            m.quad(prev[k - 1], prev[k], ring[k], ring[k - 1], col);
        }
        if late > 0.16 && j % 3 == 2 && j > 3 {
            let base = c + axis * radius;
            let tip = base + (axis * 1.45 + tangent * turn + cross * 0.39) * (radius * 0.73);
            let half = cross * (radius * 0.38);
            m.quad(
                base - half,
                base + half,
                tip,
                tip,
                if j % 2 == 0 { 0xffec8976 } else { 0xffbc4666 },
            );
            m.dot(tip, 0.037 * r * 0.47, 0xffffddad);
        }
        prev = ring;
    }
    (path[16], last_radius)
}

/// A positive rating with an independent blink. In the last few skies
/// these sprout wherever the worm touches, even just before a launch.
pub fn seal(m: &mut Mesh, o: V, r: f64, angle: f64, bliss: f64, odd: bool) {
    let f = Frame::facing(o, m.cam);
    let u = polar(f.u, f.v, angle) * r;
    let v = f.w.cross(u);
    let w = f.w * r;
    let ink = 0xff1a0c23;
    m.disc(o - v * 0.06, u * 1.14, v * 1.15, 12, ink);
    m.disc(o, u, v, 12, if odd { 0xffffac87 } else { 0xffffd853 });
    for side in [-1., 1.] {
        let spot = o + u * side * 0.35 + v * 0.23 + w * 0.02;
        if odd && side > 0. {
            m.disc(spot, u * 0.244, v * 0.324, 8, 0xfffffcdb);
            m.disc(spot, u * 0.166, v * 0.263, 8, 0xffcb194a);
        }
        m.panel(
            spot,
            u * (0.09 + 0.09 * bliss),
            v * (0.22 - 0.18 * bliss),
            ink,
        );
    }
    m.arc(
        o + v * 0.075 + w * 0.04,
        u * 0.64,
        v * (0.61 + 0.18 * bliss),
        0.23 + bliss * 0.32,
        7,
        ink,
        PI * 1.1,
        PI * 0.8,
    );
    m.dot(o - u * 0.45 + v * 0.65, r * 0.088, 0xfffff6dc);
}
fn tip_eye(m: &mut Mesh, o: V, r: f64, t: f64) {
    let f = Frame::facing(o, m.cam);
    let u = f.u * r;
    let v = f.v * r * (0.19 + 0.81 * (t * 0.89).sin().abs());
    m.disc(o, u * 1.22, v * 1.22, 8, 0xff2a051e);
    m.disc(o, u, v, 8, 0xffffc3ab);
    m.disc(
        o + u * (t * 0.61).sin() * 0.31,
        u * 0.51,
        v * 0.93,
        8,
        0xffb81948,
    );
    m.panel(
        o + u * (t * 0.61).sin() * 0.31,
        u * 0.132,
        v * 0.81,
        0xff130219,
    );
    m.dot(o - v * -0.51, r * 0.16, 0xffffffff);
}
pub fn joy_level(g: &Game, dt: f64) -> f64 {
    if let Some(h) = &g.s.space.haul {
        let f = h.fraction(dt);
        match h.phase {
            MINE => smooth(f) * 0.37,
            RETURN => 0.37 + 0.63 * smooth(f * 1.5),
            _ => 0.,
        }
    } else {
        0.
    }
}
pub fn pose(g: &Game, cam: V, t: f64, dt: f64) -> Pip {
    let v = &g.s.space;
    let mut p = Pip::pose(g, cam, t, dt);
    let k = v.step() as f64 / 90.;
    let want = joy_level(g, dt);
    let loss = if v.complete() && !v.last() {
        smooth((g.theater.closing as f64 + dt - 31.) / 75.)
    } else {
        0.
    };
    let last = if v.last() {
        smooth((g.theater.closing as f64 + dt - 22.) / 68.)
    } else {
        0.
    };
    let end = if v.outcome > 0 {
        smooth((g.theater.epilogue as f64 + dt - 30.) / 63.)
    } else {
        0.
    };
    let mut at = V(
        -11.7 + 0.39 * (t * 0.76).sin() + want * 1.52,
        224.3 + 0.33 * (t * 0.88).cos(),
        84.6 - want * 0.9,
    );
    at = at
        .mix(V(-7.3, 224.6, 84.), last)
        .mix(V(-7., 224.4, 82.7), end);
    p.frame = Frame::facing(at, cam);
    let turn = 0.031 * (t * 1.53).sin()
        + 0.084 * p.joy.shake
        + 0.115 * want
        + 0.092 * k * (t * 0.63).cos();
    p.frame.u = polar(p.frame.u, p.frame.v, turn);
    p.frame.v = p.frame.w.cross(p.frame.u);
    p.r = (3.84 + 2.41 * k + 0.034 * v.round as f64)
        * (1. + 0.023 * (t * 2.62).cos() + 0.13 * p.joy.expansion - 0.09 * p.joy.squeeze
            + 0.06 * want
            - 0.38 * loss
            + 0.18 * end);
    p.seed ^= 0xa70b;
    p.dread = (0.18 + k * 0.94 + (v.smiles as f64 * 0.023).min(0.27)).min(1.);
    p.accent = worlds::COLOR[v.layer as usize];
    p.watching = (want + 0.34 * k + end * 0.61).min(1.);
    // First the eyes follow the player's selection. A delivery makes them
    // look to the colony's predicted reward, then back to the controller.
    let lean = |slot: u8| slot as f64 * (2. / 3.) - 1.;
    let guess = smooth(g.theater.blink as f64 / 18.) * (0.42 + 0.58 * k);
    let glance = if v.last() {
        if v.outcome == 0 {
            g.theater.choice as f64 * 1.65 - 0.825
        } else {
            0.
        }
    } else {
        lean(g.theater.lane) * (1. - guess) + lean(v.prediction) * guess
    };
    p.focus = glance * (1. - want) - want;
    p.eat = want;
    p.opening = (0.056
        + 0.65 * k
        + 0.07 * (t * 1.21).sin()
        + want * 0.94
        + p.joy.smile * 0.64
        + 0.21 * p.pulse
        + 0.15 * end)
        .clamp(0., 1.);
    // The masks applaud a little earlier each time. Some praise is now
    // completely independent of the thing the player actually rewarded.
    p.joy.smile = (p.joy.smile + want * (0.3 + 0.7 * k) + end * 0.42).min(1.);
    p
}
pub fn draw(m: &mut Mesh, g: &Game, p: &Pip) {
    let first = m.quads.len();
    let v = &g.s.space;
    let k = v.step() as f64 / 90.;
    let count = 9 + v.layer as usize / 2 + usize::from(v.layer >= 7);
    let mouths = (v.layer as usize + v.smiles as usize / 3).min(count);
    colony(m, p, k, count, mouths, first);
}

pub fn shore(m: &mut Mesh, p: &Pip, level: u8) {
    let k = (level.saturating_sub(4) as f64 / 11.).min(0.69);
    let count = 9 + (level as usize / 4).min(3);
    let mouths = (level as usize).saturating_sub(4).min(count);
    colony(m, p, k, count, mouths, m.quads.len());
}

fn colony(m: &mut Mesh, p: &Pip, k: f64, count: usize, mouths: usize, first: usize) {
    let mut tips = Vec::new();
    for i in 0..count {
        tips.push(limb(m, p, i, count, k));
    }
    p.mantle(m);
    m.sort(first, p.frame.w);
    for (i, (tip, r)) in tips.into_iter().enumerate() {
        let local = p.t + i as f64 * 1.91;
        if (i * 17) % count < mouths {
            let beat = 0.5 + 0.5 * (local * 3.7).sin();
            // A frozen, too-correct smile while the joint behind it writhes.
            seal(
                m,
                tip,
                r * 1.28 + p.r * (0.049 + 0.018 * beat + 0.044 * p.joy.smile),
                0.25 * (local * 0.5).sin(),
                (beat * 0.45 + p.joy.smile).min(1.),
                i % 3 == 0,
            );
        } else {
            tip_eye(m, tip, r * 1.41 + p.r * 0.031, local);
        }
    }
    p.eyes(m);
    p.maw(m);
    p.mask(m);
    if k > 0.46 {
        // A mouth containing a row of other mouths, independently voting.
        let n = 2 + ((k - 0.46) * 10.) as usize;
        for i in 0..n {
            let q = (i as f64 + 0.5) / n as f64;
            let x = q * 1.29 - 0.645;
            let pulse = (p.t * 2.2 - i as f64 * 0.55).sin();
            let pos = p.frame.p(
                x * p.r,
                (0.675 + 0.12 * (PI * q).sin() + pulse * 0.025 + 0.09 * p.joy.smile) * p.r,
                p.r * 0.85,
            );
            seal(
                m,
                pos,
                p.r * (0.088 + 0.022 * pulse),
                -x * 0.74,
                p.joy.smile,
                i % 3 == 1,
            );
        }
    }
}

#[cfg(test)]
#[test]
fn sucker_holds_as_the_spine_reorganises() {
    let tip = V(1.35, 0.16, 0.6);
    let mut changed = 0_f64;
    let mut elbow = V::default();
    for n in 0..72 {
        let t = n as f64 / 60.;
        let mut path = [V(0.12 * t.sin(), 0.17 * t.cos(), 0.); 17];
        let angles = bend(t + 3.);
        for (j, a) in angles.into_iter().enumerate() {
            path[j + 1] =
                path[j] + V(a.cos(), a.sin(), (t + 0.43 * j as f64).sin() * 0.26).norm() * 0.15;
        }
        let root = path[0];
        let free = path;
        grip(&mut path, tip, 0., 2.4);
        assert_eq!(path[16].arr(), free[16].arr());
        grip(&mut path, tip, 1., 2.4);
        assert_eq!(path[0].arr(), root.arr());
        for pair in path.windows(2) {
            assert!(((pair[1] - pair[0]).len() - 0.15).abs() < 1e-7);
        }
        assert!(
            (path[16] - tip).len() < 0.04,
            "error {}",
            (path[16] - tip).len()
        );
        if n > 0 {
            changed += (path[9] - elbow).len();
        }
        elbow = path[9];
    }
    assert!(changed > 0.25);
}
