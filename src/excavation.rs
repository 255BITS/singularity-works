//! World-space cutter, active strip, collection flights, and held tools.
use crate::{
    economy::Game,
    fleet::{self, Flight},
    geometry::*,
    nets::hash,
    strata::*,
};
use mod_api::WorldDepth;
use std::f64::consts::{PI, TAU};
const TANGERINE: u32 = 0xffff9e39;
const SUN: u32 = 0xffffd062;
const COOL: u32 = 0xff72fff0;
const INK: u32 = 0xff152032;
const STEEL: u32 = 0xff4a6481;
const WHITE: u32 = 0xfffff6db;

fn smooth(x: f64) -> f64 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn bay(i: usize) -> V {
    let side = if i % 2 == 0 { 1. } else { -1. };
    let j = (i / 2) as f64;
    V(0.5 + side * (2. + j), 99.7 + 0.12 * j, -0.5)
}
pub fn pose(i: usize, f: &Flight, delta: f64) -> V {
    let home = bay(i);
    if f.stage == fleet::DOCK || f.stage == fleet::DROP {
        return home;
    }
    let q = f.fraction(delta);
    let above = |p| V::from(center(p)) + Y * 2.3;
    let dest = above(f.at);
    if f.stage == fleet::CUT {
        return above(f.from).mix(dest, smooth(q * 2.3))
            + Y * (0.42 * (PI * (q * 2.3).min(1.)).sin());
    }
    let d = if f.stage == fleet::BACK { 1. - q } else { q };
    let a = home.mix(dest, smooth((d - 0.13) / 0.62));
    let peak = 116.6 + 0.18 * i as f64;
    let y =
        home.1 + (peak - home.1) * smooth(d / 0.32) - (peak - dest.1) * smooth((d - 0.73) / 0.27);
    V(a.0, y, a.2)
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn airframe(
    m: &mut Mesh,
    at: V,
    u: V,
    v: V,
    fore: V,
    t: f64,
    lit: u32,
    detailed: bool,
    expanded: bool,
) {
    // The upgraded machine has wider rotor spacing and a turquoise housing.
    let u = u * if expanded { 1.24 } else { 1. };
    let metal = if expanded { 0xff0ac4b8 } else { STEEL };
    m.block(at, u * 0.29, v * 0.169, fore * 0.27, TANGERINE);
    m.block(at - v * 0.065, u * 0.297, v * 0.073, fore * 0.279, INK);
    if detailed {
        m.block(at + v * 0.19, u * 0.16, v * 0.063, fore * 0.15, metal);
        m.block(at + v * 0.26, u * 0.09, v * 0.039, fore * 0.073, lit);
        for sign in [-1., 1.] {
            let lens = at + fore * (0.287 * sign) - v * 0.062;
            m.panel(lens, u * 0.152, v * 0.037, lit);
            m.block(
                at + u * (0.23 * sign) - v * 0.205,
                u * 0.039,
                v * 0.082,
                fore * 0.133,
                STEEL,
            );
        }
        m.block(at - v * 0.174, u * 0.088, v * 0.091, fore * 0.073, lit);
    }
    for sign in [-1., 1.] {
        let o = at + u * (0.51 * sign) + v * 0.13;
        if detailed {
            m.block(o - v * 0.06, u * 0.216, v * 0.034, fore * 0.052, metal);
            m.block(o, u * 0.063, v * 0.057, fore * 0.063, SUN);
            m.ring(o + v * 0.047, u * 0.257, fore * 0.257, 0.13, 10, 0xc7fff0ce);
        }
        let angle = t * 18. * sign;
        m.panel(
            o + v * 0.081,
            polar(u, fore, angle) * 0.25,
            polar(fore, u, -angle) * 0.04,
            WHITE,
        );
        m.dot(o - v * 0.115, 0.065, lit);
    }
}

pub fn machines(m: &mut Mesh, g: &Game, t: f64, dt: f64) {
    let mut rank: Vec<_> =
        g.s.pit
            .fleet
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let at = pose(i, f, dt);
                ((m.cam - at).len(), i, f, at)
            })
            .collect();
    rank.sort_by(|a, b| b.0.total_cmp(&a.0));
    let budget = if g.s.pit.away == 1 { 3560 } else { 4092 };
    for (d, i, f, at) in rank {
        if d < 0.38 || m.quads.len() + 24 > budget {
            continue;
        }
        let phase = f.fraction(dt);
        let home = bay(i);
        let at = at + Y * (0.077 * (t * 3.6 + i as f64).sin());
        let lit = if g.s.pit.paused {
            0xffff7549
        } else if g.s.rig.surge > 0 {
            0xfffb83f8
        } else if f.loads.is_empty() {
            COOL
        } else {
            SUN
        };
        let start = m.quads.len();
        let heading = if f.stage == fleet::BACK { Z } else { Z * (-1.) };
        let remaining = g.s.pit.fleet.len().saturating_sub(1);
        let detailed = d < 25. && m.quads.len() + 104 + remaining * 18 < budget;
        let pitch = if f.stage == fleet::CUT || f.stage == fleet::DROP {
            0.
        } else {
            (phase * PI).sin() * 0.15
        };
        let fore = polar(heading, Y, -pitch);
        let up = polar(heading, Y, PI / 2. - pitch);
        let a = 0.08 * (t + i as f64).sin();
        let u = polar(X, up, a);
        let v = polar(up, X, -a);
        let expanded = g.s.pit.hold() == 8;
        airframe(m, at, u, v, fore, t, lit, detailed, expanded);
        if g.s.rig.surge > 0 && detailed && m.quads.len() + 100 < budget {
            let size = 0.49 + 0.06 * (t * 6.).sin();
            m.ring(at + v * 0.13, u * size, fore * size, 0.041, 12, 0xdfff93ed);
        }
        if !f.loads.is_empty() {
            let mut at = at - v * 0.43;
            if f.stage == fleet::DROP {
                let bin = V(home.0, 97.83, home.2);
                let k = smooth((phase - 0.10) / 0.86);
                m.strip(at, bin, 0.043, 0x967bffef);
                m.ring(bin + Y * 0.26, X * 0.44, Z * 0.44, 0.084, 10, COOL);
                at = at.mix(bin, k);
            }
            let u = u * if expanded { 1.65 } else { 1. };
            let k = map()[*f.loads.last().unwrap() as usize];
            m.block(at, u * 0.169, v * 0.146, fore * 0.164, k.color());
            if detailed {
                for s in [-1., 1.] {
                    m.block(at + u * (s * 0.136), u * 0.026, v * 0.153, fore * 0.17, INK);
                }
            }
        }
        m.sort(start, (m.cam - at).norm());
        if f.stage == fleet::CUT && phase > 0.35 && m.quads.len() + 17 < budget {
            let o = V::from(center(f.at)) + Y * 0.51;
            let drill = o + polar(X, Z, t * 13.) * 0.185;
            let tip = at - Y * 0.25;
            m.strip(tip, drill, 0.10, 0x40ff781b);
            m.strip(tip, drill, 0.042, SUN);
            m.strip(tip, drill, 0.016, WHITE);
            m.dot(drill, 0.144, WHITE);
            m.ring(o, X * 0.33, Z * 0.33, 0.106, 8, SUN);
            for j in 0..4 {
                let q = (t * 3. + j as f64 * 0.273).fract();
                m.dot(
                    drill + polar(X, Z, j as f64 * 1.7) * q * 0.47 + Y * (q * (1. - q) * 1.4),
                    0.057 * (1. - q),
                    TANGERINE,
                );
            }
        }
        if g.stolen > 0 && i == g.tools.intercepted as usize && m.quads.len() + 4 < budget {
            let end = V(0.50, 98.6, 3.4 + g.s.tier as f64 * 0.58);
            let q = 1. - g.stolen as f64 / 14.;
            m.strip(home, end, 0.021, 0x99ff7176);
            m.dot(
                home.mix(end, q) + Y * (0.24 * (q * PI).sin()),
                0.13,
                0xffff685d,
            );
        }
    }
}
fn border(m: &mut Mesh, o: V, u: V, v: V, w: f64, c: u32) {
    for s in [-1., 1.] {
        m.panel(o + u * s, u * w, v, c);
        m.panel(o + v * s, u, v * w, c);
    }
}
fn cube(m: &mut Mesh, o: V, r: f64, c: u32) {
    for (u, v, w) in [(X, Y, Z), (Y, Z, X), (X, Z, Y)] {
        let s = if (m.cam - o).dot(w) > 0. { 1. } else { -1. };
        let a = o + w * r * s;
        m.panel(a, u * r, v * r, alpha(c, 0.13));
        border(m, a, u * r, v * r, 0.024, c);
    }
}
fn face(m: &mut Mesh, g: &Game) {
    let Some(hit) = g.tools.aim else {
        return;
    };
    let q = &g.s.pit;
    let tile = q.at(hit.at);
    if tile == Tile::Air {
        return;
    }
    let n = V::from(hit.face.map(f64::from));
    let o = V::from(center(hit.at)) + n * 0.504;
    let (u, v) = if n.1.abs() > 0.5 {
        (X, Z)
    } else {
        (n.cross(Y), Y)
    };
    if (1..=4).contains(&g.slot) {
        let p = hit.adjacent();
        let ok = q.stock[g.slot - 1] > 0
            && !reserved(p)
            && index(p).is_some()
            && q.at(p) == Tile::Air
            && !crate::quarry::intersects(g.pos, p);
        if ok {
            cube(m, V::from(center(p)), 0.49, COOL);
        } else {
            border(m, o, u * 0.495, v * 0.495, 0.05, 0xfffe9474);
        }
        return;
    }
    if !matches!(g.slot, 0 | 6) {
        return;
    }
    if g.slot == 6 {
        cube(m, V::from(center(hit.at)), 0.508, SUN);
        return;
    }
    let c = if tile.protected() {
        0xccf7816d
    } else if tile.ore().is_some() {
        tile.color()
    } else {
        WHITE
    };
    border(m, o, u * 0.498, v * 0.498, 0.032, 0xd20c1e29);
    border(m, o, u * 0.481, v * 0.481, 0.019, c);
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            let at = o + u * 0.455 * x + v * 0.455 * y;
            m.panel(at - u * x * 0.058, u * 0.079, v * 0.017, c);
            m.panel(at - v * y * 0.058, u * 0.017, v * 0.079, c);
        }
    }
    if g.tools.progress == 0 {
        return;
    }
    let fraction = f64::from(g.tools.progress) / f64::from(g.s.pick_time(tile));
    m.panel(o, u * 0.47, v * 0.47, alpha(c, fraction * 0.102));
    for j in 0..7 {
        let mut last = o;
        for k in 1..=(fraction * 5. + 0.5) as usize {
            let b = j as f64 * TAU / 7. + 0.20 * ((k + j * 3) as f64 * 7.).sin();
            let next = o + polar(u, v, b) * (0.091 * k as f64);
            m.strip(last, next, 0.021, 0xe3191826);
            m.strip(last, next, 0.006, 0xcbfff4c9);
            last = next;
        }
    }
}

pub fn site(m: &mut Mesh, g: &Game, t: f64, delta: f64) {
    let pit = &g.s.pit;
    machines(m, g, t, delta);
    for chips in &g.tools.chips {
        if m.quads.len() + 36 > 3750 {
            break;
        }
        let q = 1. - (chips.life as f64 - delta) / 11.;
        let at = V::from(center(chips.at));
        let cam = (m.cam - at).norm();
        for j in 0..if chips.machine { 7 } else { 12 } {
            let n = hash(index(chips.at).unwrap() as u64 + j * 743);
            let axis = polar(X, Z, (n % 73) as f64 * 0.5);
            let s = 0.039 + (n % 43) as f64 * 0.001;
            let d = q * (0.29 + (n % 100) as f64 * 0.006);
            let o = at
                + if chips.machine { Y } else { cam } * 0.475
                + axis * d
                + Y * (2.6 * q - 3.5 * q * q);
            let r = s * (1. - q);
            let c = if j % 3 == 2 {
                WHITE
            } else {
                chips.tile.color()
            };
            let b = (j as f64 + q) * 4.;
            m.block(o, polar(X, Y, b) * r, polar(Y, X, -b) * r, Z * r, c);
        }
    }
    if g.slot == 6 || g.slot == 7 || pit.away == 2 {
        let [x, z] = pit.focus();
        let mut level = None;
        for i in x - 2..=x + 2 {
            for j in z - 2..=z + 2 {
                if let Some(p) = pit.surface_at(i, j) {
                    let at = V::from(center(p)) + Y * 0.525;
                    level = Some(p[1].max(level.unwrap_or(LOW)));
                    if (i - x).abs() == 2 || (j - z).abs() == 2 {
                        border(
                            m,
                            at,
                            X * 0.463,
                            Z * 0.463,
                            0.041,
                            if pit.paused { 0xa3ff8254 } else { 0xa3ffd067 },
                        );
                    }
                }
            }
        }
        if let Some(y) = level {
            for i in [-2.5, 2.5] {
                for j in [-2.5, 2.5] {
                    let a = V::from(center([x, y, z])) + X * i + Z * j;
                    m.strip(a - Y * 3., a + Y * 1.72, 0.032, 0xb8ffb952);
                    m.dot(a + Y * 1.72, 0.081, WHITE);
                }
            }
        }
    }
    if g.tools.scan > 0
        && let Some(p) = g.tools.ping
    {
        let k = pit.at(p);
        if k.ore().is_some() || k == Tile::Gold {
            let o = V::from(center(p));
            let frame = Frame::facing(o, m.cam);
            let start = m.quads.len();
            let c = alpha(k.color(), 0.75);
            m.ring(o, frame.u * 0.46, frame.v * 0.46, 0.11, 4, c);
            m.ring(o, frame.u * 0.23, frame.v * 0.23, 0.097, 16, c);
            m.dot(o, 0.108 + 0.047 * (t * 4.).sin(), WHITE);
            for quad in &mut m.quads[start..] {
                quad.depth = WorldDepth::ThroughWalls;
            }
        }
    }
    if pit.away == 1 {
        face(m, g);
    }
}

// A camera-relative articulated pick. Its swing pivots at the grip, and
// the end cap and ferrules move rigidly with the haft.
pub fn held(m: &mut Mesh, g: &Game, c: &mod_api::Camera) {
    if g.slot > 4 {
        return;
    }
    let dt = f64::from(c.partial_tick.clamp(0., 1.));
    let swing = if g.tools.swing > 0 {
        (PI * (g.tools.swing as f64 - dt) / 6.).sin()
    } else {
        0.
    };
    let (sy, cy) = f64::from(c.yaw).to_radians().sin_cos();
    let (sp, cp) = f64::from(c.pitch).to_radians().sin_cos();
    let fwd = V(-sy * cp, -sp, cy * cp);
    let right = V(-cy, 0., -sy);
    let up = right.cross(fwd).norm();
    let shift = (f64::from(c.fov_degrees).to_radians() * 0.5)
        .tan()
        .clamp(0.40, 0.90)
        / 0.5658;
    let o = m.cam + fwd * 0.51 + right * (0.332 - 0.064 * swing) * shift
        - up * (0.238 + 0.023 * swing) * shift;
    let start = m.quads.len();
    if g.slot > 0 {
        let u = polar(right, fwd, 0.63);
        let w = polar(fwd, right, -0.63);
        let a = o + up * 0.09;
        m.block(
            a,
            u * 0.069,
            up * 0.069,
            w * 0.069,
            MATERIALS[g.slot - 1].color(),
        );
        for d in [-1., 1.] {
            m.block(
                a + up * 0.037 * d,
                u * 0.0695,
                up * 0.003,
                w * 0.0695,
                0xff455674,
            );
        }
    } else {
        let h = polar(right, fwd, -0.68);
        let w = polar(fwd, right, 0.68);
        let u = polar(h, up, 0.16 + 0.98 * swing);
        let v = polar(up, h, -0.16 - 0.98 * swing);
        let handle = |m: &mut Mesh, a: V, r: f64, y: f64, k| m.block(a, u * r, v * y, w * r, k);
        handle(m, o + v * 0.061, 0.012, 0.154, 0xff784633);
        handle(m, o + v * 0.106, 0.013, 0.064, 0xffc68345);
        handle(m, o, 0.016, 0.048, INK);
        for j in -3..=3 {
            handle(m, o + v * (j as f64 * 0.014), 0.0164, 0.0021, STEEL);
        }
        for y in [0.05, 0.16, 0.216] {
            handle(m, o + v * y, 0.0165, 0.0065, SUN);
        }
        let head = o + v * 0.197;
        m.block(head, u * 0.068, v * 0.021, w * 0.016, 0xff37536a);
        m.block(
            head + v * 0.020,
            u * 0.067,
            v * 0.005,
            w * 0.017,
            0xffbdd5e8,
        );
        let hand = g.s.pit.hand;
        let trim = if hand >= 16 {
            SUN
        } else if hand >= 4 || g.s.drill > 0 {
            COOL
        } else {
            TANGERINE
        };
        for sign in [-1., 1.] {
            for j in 0..4 {
                let f = j as f64;
                let q = head + u * ((0.072 + f * 0.017) * sign) - v * (0.005 + 0.004 * f * f);
                m.block(
                    q,
                    u * (0.014 - 0.0015 * f),
                    v * 0.018,
                    w * (0.014 - 0.002 * f),
                    if j == 3 { trim } else { STEEL },
                );
                m.block(q + v * 0.014, u * 0.011, v * 0.005, w * 0.014, WHITE);
            }
        }
        m.block(head, u * 0.025, v * 0.029, w * 0.021, trim);
        m.block(head, u * 0.012, v * 0.014, w * 0.022, INK);
        m.block(head, u * 0.006, v * 0.008, w * 0.023, COOL);
        // The double-speed motor is a permanent change to the held tool.
        if hand >= 4 {
            for sign in [-1., 1.] {
                let at = head + u * (0.045 * sign);
                m.block(at, u * 0.014, v * 0.026, w * 0.021, STEEL);
                m.block(at, u * 0.008, v * 0.027, w * 0.023, trim);
            }
        }
        if hand >= 8 {
            let pulse = (g.s.active_ticks as f64 + dt) * 0.19;
            let a = head - w * 0.025;
            m.ring(a, u * 0.024, v * 0.024, 0.19, 12, trim);
            m.strip(a, a + polar(u, v, pulse) * 0.02, 0.0016, WHITE);
            for i in 0..g.s.rig.levels[0] {
                let grip = head - v * (0.045 + 0.018 * i as f64);
                m.block(grip, u * 0.019, v * 0.006, w * 0.019, COOL);
            }
        }
    }
    m.sort(start, fwd * (-1.));
    for quad in &mut m.quads[start..] {
        quad.depth = WorldDepth::ThroughWalls;
    }
}

impl Game {
    pub fn track(&mut self) {
        let point = self.s.pit.focus();
        let [x, z] = point;
        let mut peak = LOW as f64;
        for i in x - 2..=x + 2 {
            for j in z - 2..=z + 2 {
                if let Some(block) = self.s.pit.surface_at(i, j) {
                    peak = peak.max(block[1] as f64 + 1.);
                }
            }
        }
        if self.tools.lens_y == 0. || self.tools.observed != point {
            self.tools.lens_y = peak;
            self.tools.observed = point;
        }
        self.tools.last_y = self.tools.lens_y;
        self.tools.lens_y += (peak - self.tools.lens_y).clamp(-0.156, 0.156);
    }
}
pub fn vantage(g: &Game, delta: f64) -> (V, V) {
    // First flight. Ride alongside the actual airframe until it reaches
    // the field. Hold the lens still over the strip during the four cuts.
    if g.tools.view == 3
        && g.s.trip_ticks(38) >= 24
        && let Some(f) = g.s.pit.fleet.first()
    {
        let t = f.fraction(delta);
        let route = match f.stage {
            fleet::OUT => t,
            fleet::BACK => 1. - t,
            fleet::CUT => 1.,
            _ => 0.,
        };
        let [x, z] = g.s.pit.focus();
        let y = if g.tools.lens_y > 0. {
            g.tools.last_y + (g.tools.lens_y - g.tools.last_y) * delta
        } else {
            101.
        };
        let lock = smooth((route - 0.67) / 0.33);
        let at = pose(0, f, delta) - Y * 0.50;
        let patch = V(x as f64 + 0.5, y - 0.35, z as f64 + 0.5);
        let center = at.mix(patch, lock);
        let wide = smooth(route / 0.72);
        let k = (0.3 + (y - 94.) / 6.).clamp(0.13, 1.);
        // The west approach leaves the blue canopy east of the starter
        // shelf out of the sight line, even while the camera descends.
        let view = V(-3.1, 2.55, -3.65)
            .mix(V(-5.8, 6.05, -4.5), wide)
            .mix(V(-3.6 * k, 7.7, -2.6 * k), lock);
        let mut eye = center + view;
        while g.s.pit.at(eye.arr().map(|c| c.floor() as i32)) != Tile::Air {
            eye = eye + Y;
        }
        return (eye, center);
    }
    match g.tools.view {
        1 => (V(-26.5, 117., -20.), V(4., 101.8, -10.)),
        2 => (V(0.5, 100.1, -7.9), V(0.5, 99.6, 0.8)),
        _ => {
            let [x, z] = g.s.pit.focus();
            let y = if g.tools.lens_y > 0. {
                g.tools.last_y + (g.tools.lens_y - g.tools.last_y) * delta
            } else {
                101.
            };
            let at = V(x as f64 + 0.5, y - 0.8, z as f64 + 0.5);
            let k = (0.15 + (y - 92.) / 8.).clamp(0.12, 1.);
            let mut eye = at + V(2.8 * k, 8.1, 4.7 * k);
            // As the surface falls, tilt into the shaft. Avoid putting the
            // lens inside the edge of a roof, tree or nearby ridge.
            for _ in 0..4 {
                if g.s.pit.at(eye.arr().map(|c| c.floor() as i32)) == Tile::Air {
                    break;
                }
                eye = V(
                    at.0 + (eye.0 - at.0) * 0.55,
                    eye.1 + 0.25,
                    at.2 + (eye.2 - at.2) * 0.55,
                );
            }
            while g.s.pit.at(eye.arr().map(|c| c.floor() as i32)) != Tile::Air {
                eye = eye + Y;
            }
            (eye, at)
        }
    }
}
