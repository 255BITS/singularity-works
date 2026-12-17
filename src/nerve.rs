//! Pip's peripheral nervous system. Each endpoint belongs to one real
//! worker. The main arteries, fingers and cilia share their joint positions.
//! All meshes use the host's instanced block path, separate from cargo.
use crate::{
    chorus,
    geometry::*,
    nets::Net,
    pip::Pip,
    siphon::Batches,
    strata::Tile::{self, *},
    worlds::smooth,
};
use std::f64::consts::{PI, TAU};

pub fn rod(out: &mut Batches, tile: Tile, a: V, b: V, r: f64) {
    let d = b - a;
    let len = d.len();
    if len < 0.0001 || r < 0.0005 {
        return;
    }
    let w = d * (1. / len);
    let u = if w.1.abs() > 0.94 { X } else { Y }.cross(w).norm();
    let v = w.cross(u);
    out.part(
        tile,
        a.mix(b, 0.5),
        u * r,
        v * r,
        w * (0.5 * len + (r * 0.55).min(0.11 * len)),
    );
}

// One hub, seven fingers and up to seven lashes per finger. Identical
// addresses survive all three doublings. No change to the orbit of an
// existing eye when another one grows out of it.
pub fn parent(i: usize) -> Option<usize> {
    match i {
        0..16 => None,
        16..128 => Some(i % 16),
        _ => Some(i % 128),
    }
}
pub fn crown(count: usize, t: f64, center: V, radius: f64, scale: f64) -> Vec<V> {
    // Evaluate each joint exactly once in parent order. 1,024 tips share
    // just sixteen shoulder poses and 112 additional finger poses.
    let mut joints = Vec::with_capacity(count);
    let mut angles = [0.; 16];
    let mut rolls = [0.; 16];
    for arm in 0..count.min(16) {
        let [yaw, loft] = Net::Swarm.series(0x4048, arm);
        let [bend, pace] = Net::Tendril.series(0x32141, arm);
        let a =
            TAU * arm as f64 / 16. + t * 0.115 + 0.036 * yaw + 0.066 * (0.55 * t + bend * PI).sin();
        angles[arm] = a;
        rolls[arm] = 0.19 * (t * 0.71 + loft).sin();
        let (s, c) = a.sin_cos();
        let r = radius + scale * (1.1 * loft + 1.3 * (0.68 * t + pace * 3.4).sin());
        joints.push(
            center
                + V(c * r, s * r * 0.827, 0.)
                + V(
                    0.,
                    0.68 * (a * 3. + t * 0.64).sin(),
                    -3.8 * (2. * a + 0.22 * t).sin() + 2.7 * bend,
                ) * scale,
        );
    }
    for twig in 16..count.min(128) {
        let arm = twig % 16;
        let [roll, lift] = Net::Writhe.series(0x4078, twig);
        let turn = angles[arm] + TAU * ((twig / 16 - 1) as f64 / 7.) + 0.17 * roll + rolls[arm];
        joints.push(
            joints[arm]
                + (polar(X, Y, turn) * (4.4 + 0.54 * lift)
                    + Z * (1.52 * roll + 0.97 * (turn * 2. + t * 0.84).cos()))
                    * scale,
        );
    }
    for i in 128..count {
        let twig = i % 128;
        let [curl, spread] = Net::Swarm.series(0x7a3e, i);
        let turn = TAU * (i / 128 - 1) as f64 / 7.
            + angles[twig % 16]
            + 0.18 * curl
            + 0.42 * (t * 0.89 + twig as f64).sin();
        joints.push(
            joints[twig]
                + (polar(X, Y, turn) * (1.41 + 0.38 * spread)
                    + Z * (0.91 * curl + 0.51 * (turn + t).sin()))
                    * scale,
        );
    }
    joints
}

// Project the captured worm bend onto an arch with *pinned* ends.
// A traveling swelling indicates tension. The wave reverses when loaded.
#[allow(clippy::too_many_arguments)]
fn limb(
    out: &mut Batches,
    cam: V,
    i: usize,
    t: f64,
    a: V,
    b: V,
    arc: V,
    r: f64,
    links: usize,
    fed: bool,
    descend: bool,
) {
    if r < 0.001 {
        return;
    }
    let [lurch, twist] = Net::Tendril.series(0x34532, i);
    let [fold, lag] = Net::Writhe.series(0x88a3, i);
    let [beat, flow] = Net::Pulse.series(0x5246, i);
    let phase = t * (0.89 + 0.21 * fold) + lag * 4.2;
    let length = (b - a).len();
    let axis = (b - a).norm();
    // A branch can swing through vertical. Use a continuous projected
    // basis instead of flipping a unit normal when it crosses a threshold.
    let side = Y.cross(axis) + X.cross(axis) * 0.23;
    let other = axis.cross(side);
    let amp = length.min(39.) * (0.054 + 0.019 * lurch);
    let trace = if links >= 6 {
        Some(chorus::bend(phase))
    } else {
        None
    };
    let pulse = (t * (0.66 + 0.13 * beat) + flow * 1.9).rem_euclid(1.);
    let center = if fed { 1. - pulse } else { pulse };
    // A mine worker hangs from above. Bend out over the cut before
    // reaching down. This avoids crossing diagonally through the player.
    let arch = if descend {
        let d = b - a;
        arc + V(d.0 * 0.22, (a.1 - b.1).max(0.) * 0.34, d.2 * 0.22)
    } else {
        arc
    };
    let mut last = a;
    for j in 1..=links {
        let q = j as f64 / links as f64;
        let k = (j * 15) / links;
        let bend = trace.as_ref().map_or(0., |m| m[k].sin());
        let yaw = phase * 2.32 - q * (6.91 + 1.57 * twist);
        let at = if j == links {
            b
        } else {
            a.mix(b, q)
                + (arch
                    + side * (amp * (yaw.sin() + bend * 0.57))
                    + other * (amp * (0.53 * yaw.cos() + 0.48 * bend)))
                    * (PI * q).sin()
        };
        let u = q - 0.5 / links as f64;
        let swell = smooth(1. - (center - u).abs() * (links as f64 * 0.46).clamp(3., 7.));
        let link = at - last;
        let closest = ((cam - last).dot(link) / link.dot(link).max(1e-6)).clamp(0., 1.);
        let near = (last + link * closest - cam).len();
        let girth =
            r * (1.28 - 0.59 * u) * (1. + 0.17 * bend + 0.52 * swell) * smooth((near - 0.82) / 3.2);
        let skin = if j == links && links > 3 {
            Rose
        } else if links >= 12 && j % 4 != 0 || j % 3 == 0 {
            Plum
        } else {
            Deck
        };
        rod(out, skin, last, at, girth);
        if links >= 12 {
            let off = other * (girth * 0.86);
            let vein = if j % 4 == 0 { Plum } else { Rose };
            rod(out, vein, last + off, at + off, girth * 0.36);
        }
        // Move the bolus continuously, independent of the segment count.
        if links >= 4 && center >= q - 1. / links as f64 && center < q {
            let spot = last.mix(at, 1. - (q - center) * links as f64);
            let radius = girth * 1.24 * (PI * center).sin().sqrt();
            let step = link.norm() * radius * 0.72;
            rod(
                out,
                if fed { Light } else { Rose },
                spot - step,
                spot + step,
                radius,
            );
        }
        last = at;
    }
}

// Eight shared shoulders keep the first-person view open even with
// 128 tips. A purchase grows more fingers from the same attachment sites.
pub fn shoulders(out: &mut Batches, m: &Mesh, p: &Pip, fleet: &[crate::fleet::Flight]) -> [V; 8] {
    let mut joints = [V::default(); 8];
    for (i, at) in joints.iter_mut().enumerate().take(fleet.len()) {
        let [curl, lift] = Net::Roots.series(0x1273, i);
        let side = if i % 2 == 0 { 1. } else { -1. };
        let k = (i / 2) as f64;
        // Left and right are in the quarry's coordinates. The mask can
        // turn to follow a visitor without its arms crossing over its face.
        let root =
            p.frame.o + X * (side * (0.72 + 0.08 * curl) * p.r) + Y * ((0.07 + 0.39 * lift) * p.r)
                - p.frame.w * (0.46 * p.r);
        let beat = p.t * (0.65 + 0.16 * lift) + curl * PI;
        *at = V(
            -3.5 + side * (5.7 + 3.05 * k + 0.91 * beat.cos()),
            103.8 + k * 1.18 + 1.19 * beat.sin(),
            -15.1 - 2.08 * k + 1.36 * (0.73 * beat).sin(),
        );
        let arc = V(side * (3.05 + curl), 1.91 + lift, -1.9);
        let loaded = fleet.iter().skip(i).step_by(8).any(|f| !f.loads.is_empty());
        let r = 0.154 + 0.014 * ((fleet.len() / 8) as f64).sqrt();
        limb(out, m.cam, i, p.t, root, *at, arc, r, 16, loaded, false);
    }
    joints
}

#[allow(clippy::too_many_arguments)]
pub fn island(
    out: &mut Batches,
    m: &Mesh,
    t: f64,
    joints: &[V; 8],
    i: usize,
    count: usize,
    at: V,
    loaded: bool,
) {
    let [curl, lift] = Net::Roots.series(0x58bce, i);
    let root = joints[i % 8];
    let len = (at - root).len();
    let arch = (0.22 * len + 0.74).min(8.2);
    let arc = (Y * (0.81 + 0.32 * lift) + X * (0.61 * curl) + Z * lift * 0.29) * arch;
    let (r, n) = match count {
        0..=4 => (0.14, 15),
        5..=16 => (0.11, 12),
        17..=32 => (0.083, 10),
        _ => (0.055, 10),
    };
    limb(out, m.cam, 8 + i, t, root, at, arc, r, n, loaded, true);
}

#[allow(clippy::too_many_arguments)]
pub fn branch(
    out: &mut Batches,
    m: &Mesh,
    p: &Pip,
    at: &[V],
    i: usize,
    scale: f64,
    growth: f64,
    fed: bool,
) {
    let b = at[i];
    if growth < 0.001 {
        return;
    }
    if i >= 128 {
        // A cilium is shorter than two cells at full scale. The tip
        // and parent already move independently. Use one tapered-looking
        // tooth between them at bridge distance instead of a full muscle.
        let a = at[i % 128];
        if !m.visible(b, 3.) {
            return;
        }
        if (b - m.cam).len() > 22. * scale {
            rod(
                out,
                if fed { Rose } else { Plum },
                a,
                b,
                0.056 * scale * growth,
            );
            return;
        }
    }
    let (a, arc, r, n) = if let Some(j) = parent(i) {
        let a = at[j];
        let [u, v] = Net::Tendril.series(0x7757, i);
        let bend = V(u, v, -0.45) * (b - a).len() * 0.17;
        if i >= 128 {
            (a, bend, 0.058, 2)
        } else {
            (a, bend, 0.13, 5)
        }
    } else {
        // Swing the thickest roots round the far side of the working
        // face. From the bridge the crater and the crosshair stay clear.
        let [u, v] = Net::Roots.series(0x9812, i);
        let side = ((b.1 - p.frame.o.1) / (13. * scale)).clamp(-1., 1.);
        let a = p.frame.p(
            -p.r * (0.55 + u * 0.22),
            side * p.r * (0.4 + 0.24 * v),
            -0.33 * p.r,
        );
        let len = (b - a).len().min(63. * scale);
        let arc = V(0.09 * u, side * (0.37 + v * 0.11), 0.43 + 0.13 * u) * len;
        (a, arc, 0.49, 18)
    };
    if i >= 16 && !m.visible(a.mix(b, 0.5), (b - a).len() * 0.88 + 1.) {
        return;
    }
    limb(
        out,
        m.cam,
        i,
        p.t,
        a,
        b,
        arc,
        r * scale * growth,
        n,
        fed,
        false,
    )
}

// The pupil follows the observer. The two hooks flex towards the cargo.
// Distant cilia have the same iris and silhouette with fewer instances.
#[allow(clippy::too_many_arguments)]
pub fn bud(
    out: &mut Batches,
    m: &Mesh,
    at: V,
    i: usize,
    t: f64,
    size: f64,
    lamp: Tile,
    detail: bool,
    bite: f64,
) {
    let f = Frame::facing(at, m.cam);
    let [look, tilt] = Net::Gaze.series(0x8b01, i);
    let [curl, lag] = Net::Grip.series(0x543, i);
    let tick = t * (1.61 + 0.32 * curl) + lag * 5.;
    let blink = smooth(1. - ((tick + 3.9).rem_euclid(7.8) - 3.9).abs() * 5.);
    let u = polar(f.u, f.v, 0.38 * tilt + 0.105 * tick.sin()) * size;
    let v = f.w.cross(u);
    let w = f.w * size;
    let lid = 1. - 0.91 * blink;
    if detail || i < 128 || (m.cam - at).len() < 29. * size {
        out.part(Plum, at, u * 0.337, v * 0.267, w * 0.237);
    }
    out.part(lamp, at + w * 0.208, u * 0.25, v * (0.199 * lid), w * 0.073);
    out.part(
        Deck,
        at + w * 0.279 + u * (look * 0.061),
        u * 0.061,
        v * (0.165 * lid),
        w * 0.022,
    );
    if !detail {
        return;
    }
    out.part(
        Ice,
        at + w * 0.31 + u * (look * 0.061 + 0.037) + v * (0.079 * lid),
        u * 0.039,
        v * (0.047 * lid),
        w * 0.015,
    );
    let open = 0.17 * (1. - bite) + 0.045 * tick.cos();
    for sign in [-1., 1.] {
        let hinge = at + u * (sign * 0.237) - w * 0.08;
        let tip = at + u * (sign * (0.34 + open)) - v * 0.26 + w * 0.05;
        let end = at + u * (sign * (0.11 + open)) - v * (0.47 + 0.05 * curl) + w * 0.21;
        rod(out, Rose, hinge, tip, 0.091 * size);
        rod(out, Ice, tip, end, 0.052 * size);
        rod(
            out,
            Deck,
            hinge,
            at + u * (0.45 * sign) + v * (0.23 + open) - w * 0.07,
            0.062 * size,
        );
    }
}
