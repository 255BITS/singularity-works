//! Distant sky, working vehicles and physical cargo. The bright worlds
//! themselves live in the level, not in this mesh.
use crate::{
    chorus,
    economy::Game,
    excavation,
    geometry::*,
    nets::{Net, hash},
    orbit::{COLORS, Haul, MINE, OUT, RETURN},
    pip::Pip,
    siphon::Batches,
    strata::center,
    worlds::{self, COLOR, ORIGIN, SEED, Site, smooth},
};
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

const TEAL: u32 = 0xff68ffef;
const LIGHT: u32 = 0xfffff2cc;
const GOLD: u32 = 0xffffc762;
const DARK: [u32; 9] = [
    0xff12112b, 0xff0b192b, 0xff051536, 0xff1d1027, 0xff240f18, 0xff190d2c, 0xff10092c, 0xff071426,
    0xff1e061b,
];

pub(crate) fn heaven(m: &mut Mesh, g: &Game, t: f64, dt: f64) {
    let layer = if g.gardening() {
        2
    } else {
        g.s.space.layer as usize
    };
    let tone = COLOR[layer];
    let dark = DARK[layer];
    let (_, look) = worlds::view(g, dt);
    let w = (look - m.cam).norm();
    let u = w.cross(Y).norm();
    let v = u.cross(w).norm();
    let far = m.cam + w * 70.;
    if g.hunger.is_some() {
        // Close the sky around a player who can now walk and turn freely.
        // The bright nebula stays fixed over the planet as a landmark.
        for (side, a, b) in [
            (u, w, v),
            (u * (-1.), w, v),
            (v, w, u),
            (v * (-1.), w, u),
            (w * (-1.), u, v),
        ] {
            m.panel(m.cam + side * 70., a * 70.05, b * 70.05, dark);
        }
        for j in 0..320 {
            let seed = hash(j + 1080 + 517 * layer as u64);
            let c = (seed % 20000) as f64 * 0.0001 - 1.;
            let ray = polar(u, v, TAU * ((seed >> 19) % 65536) as f64 / 65536.)
                * (1. - c * c).sqrt()
                + w * c;
            if c > 0.65 || m.gaze.is_none_or(|eye| eye.dot(ray) < 0.47) {
                continue;
            }
            let glow = 0.64 + 0.28 * (t + j as f64).sin();
            m.dot(
                m.cam + ray * 61.,
                0.073 + glow * 0.081,
                alpha(tint(tone, LIGHT, glow), glow),
            );
        }
    }
    m.panel(far, u * 100., v * 64., dark);
    for j in 0..16 {
        let shift = (j as f64 - 7.5) * 5.2;
        m.panel(
            far - w * 0.02 + v * shift,
            u * 100.,
            v * 2.62,
            tint(dark, 0xff020314, (1. - shift / 59.) * 0.55),
        );
    }
    let current = if g.gardening() {
        0.
    } else if g.s.space.complete() {
        smooth((g.theater.closing as f64 + dt - 43.) / 58.)
    } else {
        1. - smooth((g.theater.age as f64 + dt) / 25.)
    };
    let stretch = if g.s.space.last() {
        0.
    } else {
        (current * PI).sin()
    };
    // An inclined haze, stitched together with a network of rifts.
    let n = layer as f64;
    let xaxis = polar(u, v, 0.17 * (n - 2.) + 0.005 * t);
    let yaxis = w.cross(xaxis) * (-1.);
    let cold = tint(0xff6550d5, tone, 0.53);
    for j in 0..7 {
        let a = 1. - j as f64 / 8.;
        let o = far - w * 0.19 - u * 19. - v * 5.;
        m.disc(
            o,
            xaxis * (72. * a + 6.),
            yaxis * (30. * a + 2.),
            20,
            alpha(cold, 0.045),
        );
    }
    static CLOUD: OnceLock<Vec<[f64; 2]>> = OnceLock::new();
    let cloud = CLOUD.get_or_init(|| (0..124).map(|i| Net::Rift.series(2777, i)).collect());
    for (i, &[x, y]) in cloud.iter().enumerate() {
        let k = hash(i as u64);
        let q = t * 0.23 + k as f64 / 1.0e16;
        let o = far - w * 0.65 + xaxis * (x * 78. + q.cos() * 1.4) + yaxis * (y * 13. - 6.);
        m.dot(
            o,
            0.8 + (k % 10) as f64 * 0.54,
            alpha(tint(cold, tone, x.abs()), 0.034 + 0.018 * q.sin()),
        );
    }
    for i in 0..192 {
        let k = hash(i + 0xb20 + layer as u64 * 1400);
        let x = (k % 1600) as f64 * 0.1 - 80.;
        let y = (k / 1600 % 900) as f64 * 0.1 - 45.;
        let height = 45. + (k % 18) as f64;
        let offset = (u * x + v * y) * (height / 70.);
        let o = m.cam + w * height + offset;
        let beat = 0.65 + 0.33 * (t * 1.77 + (k % 97) as f64).sin();
        let size = 0.05 + 0.078 * beat + (k % 9) as f64 * 0.006;
        let color = alpha(tint(0xffe4f6ff, tone, (k % 4) as f64 / 4.), beat);
        if stretch > 0.015 {
            m.strip(o, o + offset * (stretch * 0.16), size * 0.38, color);
        } else {
            m.dot(o, size, color);
        }
        if i % 17 == 0 {
            m.panel(o, u * size * 3.1, v * size * 0.33, color);
            m.panel(o, v * size * 3.6, u * size * 0.35, color);
        }
    }
}

fn system(m: &mut Mesh, g: &Game, t: f64) {
    let v = &g.s.space;
    let origin = V::from(center(ORIGIN));
    let z = v.layer as usize;
    let shade = COLOR[z];
    let strength = (1. - v.count() as f64 / 1023.).sqrt();
    if strength > 0.01 && z <= 4 {
        // Behind the sphere. Faces are occluded by the actual voxels.
        let f = Frame::facing(origin, m.cam);
        let a = f.o - f.w * 7.3;
        let mut size = if z == 4 {
            6.9
        } else if z == 0 {
            10.2
        } else {
            7.8
        };
        size *= 0.71 + 0.29 * strength;
        for i in 0..5 {
            let radius = size * (1. + (4 - i) as f64 * 0.098);
            m.disc(
                a,
                f.u * radius,
                f.v * radius,
                32,
                alpha(shade, (0.035 + 0.017 * i as f64) * strength),
            );
        }
        if z == 4 {
            for i in 0..2 {
                let q = 0.25 + t * 0.051;
                let u = polar(X, Y, q);
                let r = 7.2 + 2.5 * i as f64;
                m.ring(
                    origin + Z * 2.5,
                    u * r,
                    polar(Y, Z, 0.9 + q * 0.45) * r,
                    0.006,
                    40,
                    alpha(shade, strength * 0.30),
                );
            }
        }
    } else if strength > 0.01 {
        // Faint light at actual living stars, vanishing with the voxel.
        for (i, b) in worlds::sky(v.layer).iter().enumerate().step_by(8) {
            if v.removed(i) {
                continue;
            }
            m.dot(
                b.at(),
                0.99 + 0.29 * (t * 2.3 + i as f64).sin(),
                alpha(b.tile.color(), 0.19),
            );
        }
    }
    if v.outcome == 0 {
        let b = V::from(center(SEED));
        let f = Frame::facing(b, m.cam);
        let halo = 0.94 + 0.034 * (t * 2.4).sin();
        m.ring(b, f.u * halo, f.v * halo, 0.052, 24, alpha(GOLD, 0.85));
        for i in 0..6 {
            let p = polar(f.u, f.v, i as f64 * TAU / 6. + t * 0.93);
            m.dot(b + p * (halo * 1.19), 0.056, GOLD);
        }
    }
    if let Some(&id) = g.theater.targets.first() {
        let sites = worlds::sky(v.layer);
        let item = sites[id as usize];
        let color = COLORS[g.theater.lane as usize];
        let f = Frame::facing(item.at(), m.cam);
        let o = f.o + f.w * 0.83;
        let phase = (t * 3.6).sin();
        let unit = 0.72 + phase * 0.13;
        // Four brackets focus on the actual face. Preview a few points of
        // the next cut front, even if the crew is still returning to base.
        for x in [-1., 1.] {
            for y in [-1., 1.] {
                let c = o + f.u * (unit * x) + f.v * (unit * y);
                m.strip(c, c - f.u * (x * 0.41), 0.044, color);
                m.strip(c, c - f.v * (y * 0.41), 0.044, color);
            }
        }
        for &id in g
            .theater
            .targets
            .iter()
            .step_by((g.theater.targets.len() / 24).max(1))
            .take(24)
        {
            m.dot(
                sites[id as usize].at() + f.w * 0.72,
                0.12 + phase * 0.034,
                color,
            );
        }
    }
}

pub(crate) fn mouth(p: &Pip) -> V {
    p.frame.p(0., -0.235 * p.r, 1.062 * p.r)
}
fn craft(
    m: &mut Mesh,
    at: V,
    r: f64,
    t: f64,
    pitch: f64,
    yaw: f64,
    lit: u32,
    full: bool,
    expanded: bool,
) {
    let start = m.quads.len();
    let fore = polar(Z * (-1.), X, yaw);
    let u = fore.cross(Y) * r;
    let v = polar(Y, fore, -pitch) * r;
    let fore = polar(fore, Y, pitch) * r;
    excavation::airframe(m, at, u, v, fore, t, lit, full, expanded);
    m.sort(start, (m.cam - at).norm());
}
fn hangar(i: usize, count: usize, t: f64) -> V {
    let q = i as f64 - (count - 1) as f64 * 0.5;
    V(
        -1.1 + q * 1.48,
        221.34 + q.abs() * 0.19 + (t * 2.1 + q).sin() * 0.13,
        78. - q.abs() * 0.47,
    )
}
fn cargo(
    m: &mut Mesh,
    g: &Game,
    p: &Pip,
    h: &Haul,
    sites: &[Site],
    dt: f64,
    mut models: Option<&mut Batches>,
) {
    let n = h.order.len();
    let (x, fade) = match h.phase {
        MINE => (0., 0.),
        RETURN => (h.fraction(dt), 1.),
        _ => return,
    };
    let t = p.t;
    let tone = COLORS[h.lane as usize];
    let shift = V(0., 1.7, -7.45);
    let mut core = V::default();
    for &id in &h.order {
        core = core + sites[id as usize].at();
    }
    core = core * (1. / n as f64);
    let pull = smooth(x);
    let dest = mouth(p);
    let mid = core.mix(dest, pull) + shift * (PI * pull).sin();
    let budget = 3988usize.saturating_sub(m.quads.len()) / 3;
    let drawn = if models.is_some() {
        n
    } else {
        n.min(budget).min(152)
    };
    if drawn == 0 {
        return;
    }
    let start = m.quads.len();
    for j in 0..drawn {
        let i = (j * n / drawn).min(n - 1);
        if i >= h.cut as usize {
            continue;
        }
        let b = sites[h.order[i] as usize];
        if let Some(out) = models.as_deref_mut() {
            // The last cut can occur on the very last mining tick. Carry
            // the remaining lift into the return, with no teleport at the
            // phase boundary and no subsampling at the 512-block climax.
            let age = h.lift_age(i) as f64 + dt;
            let free = smooth(age / 5.);
            let seed = g.s.space.step() as u64 + 351;
            let [u, v] = Net::Eclipse.series(seed, i);
            let [swirl, depth] = Net::Vortex.series(seed, i);
            let r = (n as f64).cbrt() * (1. - pull).powf(0.74);
            let turn = x * 1.94 + 0.26 * age.sin() * 0.06;
            let angle = turn + 0.3 * v;
            let radius = V(1.1 * u, 1.26 * v, depth * 0.43);
            let field = polar(X, Y, turn) * radius.0 + polar(Y, X, -turn) * radius.1 + Z * radius.2;
            let shape = (b.at() - core) * ((1. - pull) * 0.48) + V(swirl, v, depth) * (0.03 * r);
            let ring = shape.mix(field * r, 0.37 + 0.5 * (PI * pull).sin());
            let pos = b.at().mix(mid + ring + shift * (0.23 * (1. - pull)), free);
            let size = (1. - 0.43 * free) * (1. - 0.89 * pull);
            let size = crate::siphon::cargo_size(m.cam, pos, size);
            out.tile(b.tile, pos, size, angle * free, (depth + x * 2.) * free);
            continue;
        }
        let phase = hash(i as u64 + 133) as f64 / 18446744073709551615.;
        let scale = (n as f64 / drawn as f64).cbrt();
        let tug = if h.phase == MINE {
            smooth((h.cut as f64 - i as f64) / n as f64 * 2.)
        } else {
            1.
        };
        let (s, c) = (t * 0.52 + phase * TAU).sin_cos();
        let off = b.at() - core;
        let rotate = x * x * 1.8;
        let component = V(
            off.0 * rotate.cos() - off.2 * rotate.sin(),
            off.1,
            off.2 * rotate.cos() + off.0 * rotate.sin(),
        );
        let center = mid + component * ((1. - 0.48 * tug) * (1. - pull));
        let drift = V(s, c * 0.67, -0.7) * (tug * (1. - pull));
        let here = center + drift + shift * (tug * (1. - fade) * 0.35);
        let size = (0.48 - 0.24 * tug + 0.15 * (n < 10) as u8 as f64) * scale * (1. - pull * 0.92);
        let turn = phase * 0.52 + x * 4.;
        m.block(
            here,
            polar(X, Y, turn) * size,
            polar(Y, X, -turn) * size,
            Z * size,
            tint(b.tile.color(), tone, pull * 0.56),
        );
    }
    m.sort(start, (m.cam - mid).norm());
    if h.phase == RETURN {
        let pulse = 1. - x;
        let f = Frame::facing(mid, m.cam);
        let radius = (1.16 + (n as f64).cbrt() * 0.39) * (0.35 + pulse * 0.87);
        let bright = if h.linked {
            GOLD
        } else if h.catching() {
            TEAL
        } else {
            tone
        };
        if models.is_some() && m.quads.len() + 158 < 4050 {
            for j in 0..72 {
                let [a, b] = Net::Eclipse.series(76, j);
                let u = polar(f.u, f.v, x + 0.23);
                let o = mid + (u * a + f.w.cross(u) * b) * (radius * 1.27);
                m.dot(
                    o,
                    0.025 * radius,
                    alpha(tint(bright, LIGHT, a * a), 0.66 * (1. - 0.6 * x)),
                );
            }
        }
        m.ring(
            mid,
            f.u * radius,
            f.v * radius,
            0.038,
            24,
            alpha(bright, 0.65),
        );
        m.ring(
            mid,
            f.u * (radius * 0.89),
            f.v * (radius * 0.89),
            0.014,
            24,
            bright,
        );
        if h.linked || g.s.space.multiplier(2, h.lane, h.linked) > 0 {
            let pod = core.mix(V(1., 218.6, 78.), pull) + V(0., 2., -4.) * (PI * pull).sin();
            m.block(pod, X * 0.31, Y * 0.31, Z * 0.31, TEAL);
            m.ring(pod, f.u * 0.61, f.v * 0.61, 0.09, 14, TEAL);
        }
    }
}
fn crew(m: &mut Mesh, g: &Game, p: &Pip, dt: f64, models: Option<&mut Batches>) {
    let v = &g.s.space;
    let sites = worlds::sky(v.layer);
    let count = g.s.machines();
    let h = v.haul.as_ref();
    if let Some(out) = models {
        let count = formation(g);
        use crate::{nerve, strata::Tile};
        crate::drill::show(m, out, g, p.t, dt);
        let joints = patrol(g, p.t, dt);
        let feeding = h.is_some_and(|h| h.phase == RETURN);
        for (i, &at) in joints.iter().enumerate() {
            nerve::branch(out, m, p, &joints, i, 0.52, 1., feeding);
            if !m.visible(at, 1.3) || (m.cam - at).len() < 0.8 {
                continue;
            }
            let size = if i == 1023 || i < 16 {
                1.1
            } else if i >= 128 {
                0.53
            } else {
                0.76
            };
            let lamp = if i == 1023 {
                Tile::Rose
            } else if feeding || i < 16 {
                Tile::Light
            } else {
                Tile::Lamp
            };
            nerve::bud(
                out,
                m,
                at,
                i,
                p.t,
                size,
                lamp,
                i < 128 || i == 1023,
                f64::from(feeding),
            );
        }
        if let Some(h) = h {
            if h.phase == MINE {
                let n = h.order.len();
                let span = h.span() as usize;
                let start = h.cut as usize;
                let next = h.tick + h.mining_step(&g.tools.bore, v.layer);
                let imminent = (next as usize * n / span).max(start + 1).min(n);
                for j in start..imminent {
                    if m.quads.len() + 4 > 3840 {
                        break;
                    }
                    let index = h.order[j] as usize;
                    let spot = sites[index].at() - Z * 0.45;
                    let a = joints[pilot_id(v.round, j, count)];
                    let color = COLORS[h.lane as usize];
                    m.strip(a, spot, 0.066, alpha(color, 0.47));
                    m.strip(a, spot, 0.015, LIGHT);
                    m.dot(spot, 0.14, color);
                }
            }
            cargo(m, g, p, h, sites, dt, Some(out));
        }
        return;
    }
    let t = p.t;
    let color = COLORS[h.map_or(g.theater.lane, |h| h.lane) as usize];
    for i in 0..count {
        let q = i as f64 - (count - 1) as f64 * 0.5;
        let home = hangar(i, count, t);
        let mut at = home;
        let mut lit = TEAL;
        let mut pitch = 0.13;
        let mut yaw = 0.17 * q;
        if let Some(h) = h {
            let phase = h.fraction(dt);
            let n = h.order.len();
            let id = h.index(i);
            // Separate approaches. The flight stays on a smooth arc while
            // its cutter sweeps the addresses in the order being excavated.
            // Fan out across the near side. A far-side seam can never
            // strand the entire crew behind the planet or the TV overlay.
            let mark = sites[h.order[n / 2] as usize].at() - V::from(center(ORIGIN));
            let radius = if count > 6 { 1.04 } else { 1.23 };
            let dest = V(
                8.16 + (mark.0 * 0.36).clamp(-2.1, 1.34) + radius * q,
                225.86 + mark.1 * 0.22 + (q * 0.68).cos() * 1.10,
                72.22 - q.abs() * 0.16,
            );
            let progress = match h.phase {
                OUT => smooth(phase),
                MINE => 1.,
                _ => 1. - smooth(phase),
            };
            let [bend, high] = [0., 0.];
            at = at.mix(dest, progress)
                + V(bend * 1.75, 3.9 + high * 1.82, bend * 0.94) * (PI * progress).sin();
            at = at + V(0., (i as f64 + t * 4.).sin() * 0.14, -0.24);
            lit = if h.phase == RETURN { GOLD } else { color };
            pitch += 0.22 * (PI * progress).sin();
            yaw += 0.61 * (PI * progress).sin() * if h.phase == OUT { 1. } else { -1. };
            if h.phase == MINE && i < n && h.cut < h.order.len() as u16 {
                let pick = sites[id].at() - Z * 0.5;
                let tip = at - Y * 0.27;
                m.strip(tip, pick, 0.106, alpha(color, 0.31));
                m.strip(tip, pick, 0.04, color);
                m.strip(tip, pick, 0.012, LIGHT);
                m.dot(pick, 0.18, LIGHT);
            } else if h.phase != MINE {
                let trail = at + (dest - home).norm() * if h.phase == OUT { -1.8 } else { 1.8 };
                m.strip(at, trail, 0.049, alpha(lit, 0.7));
            }
        }
        let scale = if i == count / 2 { 1.35 } else { 1.03 };
        let detail = (i == count / 2 || count < 4 || (i % 3 == 0 && m.quads.len() < 3070))
            && m.quads.len() + (count - i) * 25 + 330 < 3940;
        craft(
            m,
            at,
            scale,
            t,
            pitch,
            yaw,
            lit,
            detail,
            g.s.pit.hold() == 8,
        );
    }
    if let Some(h) = h {
        cargo(m, g, p, h, sites, dt, models);
    }
}

// A miniature of the world being packed. The sky then contains another
// thousand like it. Keep the gesture visible at TV distance.
fn fold(m: &mut Mesh, g: &Game, p: &Pip, dt: f64) {
    let b = V::from(center(SEED));
    let t = p.t;
    let a = g.theater.closing as f64 + dt;
    let q = smooth((a - 16.) / 64.);
    let f = Frame::facing(b, m.cam);
    if g.hunger.is_none() && a < 81. {
        let start = m.quads.len();
        let sites = worlds::sky(g.s.space.layer);
        for i in (0..sites.len()).step_by(11) {
            let site = sites[i];
            let x = site.at().mix(b, q);
            let size = 0.54 * (1. - q);
            m.block(
                x,
                X * size,
                Y * size,
                Z * size,
                alpha(site.tile.color(), 0.65),
            );
        }
        m.sort(start, f.w);
    }
    let radius = 1.48 + 6.3 * (1. - q);
    for k in 0..3 {
        let a = t * 0.53 + k as f64 * 2.09;
        let u = polar(f.u, f.v, a) * radius;
        let v = f.w.cross(u) * 0.40 + f.w * radius * 0.72;
        m.ring(b, u, v, 0.023, 28, alpha(GOLD, 0.48));
    }
}
fn ending(m: &mut Mesh, g: &Game, p: &Pip, dt: f64) {
    let keep = g.s.space.outcome == 1;
    let a = g.theater.epilogue as f64 + dt;
    let q = smooth(a / 58.);
    let e = smooth((a - 67.) / 52.);
    let f = p.frame;
    let seed = V::from(center(SEED));
    let goal = if keep {
        f.p(-4.1, -1.338, 10.4)
    } else {
        mouth(p)
    };
    let here = seed.mix(goal, q) + Y * (PI * q).sin() * 1.4;
    let r = if keep { 0.5 + 0.15 * q } else { 0.5 * (1. - q) };
    let twist = (1. - q) * a * 0.12 + q * 0.62;
    let u = polar(X, Z, twist);
    let w = u.cross(Y);
    m.block(here, u * r, Y * r, w * r, GOLD);
    let t = p.t;
    if e <= 0.001 {
        return;
    }
    if keep {
        // The "saved" starter has grown a tiny garden... and it knows the
        // exact same smile. This is a trophy, never a reset of the quarry.
        let s = here + Y * r;
        m.block(s, u * (r + 0.04), Y * 0.12, w * (r + 0.04), 0xff75c877);
        for (j, (dx, dz)) in [(-0.24, 0.25), (0.35, -0.29)].into_iter().enumerate() {
            let h = if j == 0 { 0.56 } else { 0.39 };
            let base = s + u * dx + w * dz;
            m.block(
                base + Y * (h * e),
                u * 0.093,
                Y * (h * e),
                w * 0.093,
                0xff985237,
            );
            let top = base + Y * (h * e * 1.94);
            let r = h * e * 0.59;
            m.block(
                top,
                u * r,
                Y * r,
                w * r,
                if j == 0 { 0xff74feac } else { 0xff49bd78 },
            );
        }
        let size = e * 0.45;
        let face = s + Y * (1.59 + 0.056 * t.sin());
        chorus::seal(m, face, size, 0.1, 0.08, false);
        for i in 0..36 {
            let c = t * 0.95 + i as f64 * TAU / 36.;
            let radius = 1.24 + 0.39 * (i as f64 * 6.7).cos();
            let d = polar(f.u, f.w, c) * radius;
            m.dot(
                s + d * e + Y * (e * (0.69 + 1.12 * (i as f64 * 3.17).sin())),
                0.033 * e,
                TEAL,
            );
        }
    } else {
        for i in 0..12 {
            let phase = i as f64 * 2.399;
            let o = f.p(phase.cos() * 4.24, phase.sin() * 2.31 - 0.8, 9.13);
            let at = mouth(p).mix(o, e);
            chorus::seal(m, at, 0.23 * e, 0.13 * (t + phase).cos(), 0.54, i % 3 == 0);
        }
    }
}
pub fn scene(m: &mut Mesh, g: &Game, t: f64, dt: f64) {
    render(m, g, t, dt, None);
}
pub fn render(m: &mut Mesh, g: &Game, t: f64, dt: f64, models: Option<&mut Batches>) {
    let v = &g.s.space;
    heaven(m, g, t, dt);
    system(m, g, t);
    let p = chorus::pose(g, m.cam, t, dt);
    chorus::draw(m, g, &p);
    if v.outcome > 0 {
        ending(m, g, &p, dt);
    } else if v.complete() {
        // Leave the patrol on station over the empty volume. Do not
        // reconstruct a second copy of the planet during a transition.
        if models.is_some() {
            crew(m, g, &p, dt, models);
        }
        if !v.last() || g.theater.closing < 90 {
            fold(m, g, &p, dt);
        }
    } else {
        crew(m, g, &p, dt, models);
    }
    debug_assert!(m.quads.len() < 4096, "orbit budget {}", m.quads.len());
}

pub(crate) fn formation(g: &Game) -> usize {
    g.hunger
        .as_ref()
        .and_then(|h| h.garden.as_ref())
        .map_or(g.s.machines(), |world| world.fleet())
}

// 1 + 2 + ... + 512 = 1023. In a complete flock every address
// belongs to one pilot. Pilot 1024 stands by the last seed.
pub(crate) fn pilot_id(round: u8, order: usize, count: usize) -> usize {
    ((1usize << round) - 1 + order) % count
}

pub(crate) fn patrol(g: &Game, t: f64, dt: f64) -> Vec<V> {
    let count = formation(g);
    let q = g.s.space.haul.as_ref().map_or(0., |h| {
        let d = match h.phase {
            OUT => h.fraction(dt),
            MINE => 1.,
            _ => 1. - h.fraction(dt),
        };
        smooth(d)
    });
    let mut joints = crate::nerve::crown(
        count,
        t,
        V::from(center(ORIGIN)) - Z * (6.8 - 0.65 * q),
        13.8 - 1.15 * q,
        0.52,
    );
    if let Some(last) = joints.get_mut(1023) {
        let spin = t * 1.24;
        *last = V::from(center(SEED))
            + polar(X, Z, spin) * 1.12
            + Y * (1.32 + 0.21 * (spin * 1.6).sin());
    }
    joints
}
