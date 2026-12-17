//! Distance-based tendril paths. One arc-length clock drives the eye,
//! its cutter and the ore secured to its rack, including between server ticks.
use crate::{
    economy::Game,
    fleet::{self, Flight},
    geometry::*,
    hunger::mineral,
    nets::{Net, hash},
    siphon::Batches,
    strata::{self, Tile},
    worlds::smooth as ease,
};
use std::f64::consts::{PI, TAU};

pub fn bay(i: usize) -> V {
    let sign = if i % 2 == 0 { 1. } else { -1. };
    let row = ((i / 2) % 8) as f64;
    let tier = (i / 16) as f64;
    V(
        -3.5 + sign * (2.55 + row * 1.62 + 0.54 * (tier % 2.)),
        99.52 + 0.26 * row + tier * 0.92,
        -7.28 + row * 0.29 + tier * 1.11,
    )
}
pub fn rack(at: V, j: usize) -> V {
    at + V(
        ((j & 1) as f64 - 0.5) * 0.265,
        -0.39 - 0.26 * (j / 4) as f64,
        (((j / 2) & 1) as f64 - 0.5) * 0.265,
    )
}
pub fn bank(i: usize, f: &Flight) -> [f64; 2] {
    let j = strata::index(f.at).unwrap_or(0) as u64;
    Net::Swarm
        .draw(hash(j ^ ((i as u64 + 1) << 32)))
        .map(f64::from)
}
fn above(p: strata::Cell) -> V {
    V::from(strata::center(p)) + Y * 2.35
}

// Trapezoidal velocity. The ship eases into and out of long runs without
// doing most of the distance in the middle few frames.
fn glide(q: f64) -> f64 {
    let q = q.clamp(0., 1.);
    let a = 0.19;
    let s = q.min(1. - q);
    let p = if s < a {
        s * s / (2. * a * (1. - a))
    } else {
        (s - a * 0.5) / (1. - a)
    };
    if q > 0.5 { 1. - p } else { p }
}
struct Path {
    points: [V; 13],
    distance: [f64; 13],
}
impl Path {
    fn new(i: usize, f: &Flight) -> Self {
        let a = bay(i);
        let b = above(f.at);
        let [bank, lift] = bank(i, f);
        let side = Y.cross(b - a).norm();
        let arch = (3.2
            + lift * 1.62
            + (i % 4) as f64 * 0.44
            + 0.67 * (a.1 - b.1).max(0.)
            + 0.09 * (b - a).len())
        .max(2.);
        let points = std::array::from_fn(|n| {
            let d = n as f64 / 12.;
            let s = (PI * d).sin();
            a.mix(b, d) + Y * (s * arch) + side * (s * bank * 2.47)
        });
        let mut distance = [0.; 13];
        for j in 1..13 {
            distance[j] = distance[j - 1] + (points[j] - points[j - 1]).len();
        }
        Self { points, distance }
    }
    fn at(&self, d: f64) -> V {
        let x = glide(d) * self.distance[12];
        let n = self.distance.partition_point(|&l| l < x).clamp(1, 12);
        let q = (x - self.distance[n - 1]) / (self.distance[n] - self.distance[n - 1]).max(1e-6);
        self.points[n - 1].mix(self.points[n], q)
    }
}
pub fn transit(i: usize, f: &Flight) -> u16 {
    let path = Path::new(i, f);
    (path.distance[12] * 2.02).ceil().clamp(28., 245.) as u16
}
fn hop(f: &Flight) -> f64 {
    let v = above(f.at) - above(f.from);
    let d = v.len();
    if d < 0.01 {
        0.
    } else {
        // A step up a cliff also has the crest of the hop to clear.
        // Bound the steepest tangent so even that leg respects the speed
        // limit. A level hop keeps its original timing.
        let rise = v.1.abs() + PI * (0.16 * d).min(0.68);
        let slope = V(v.0, rise, v.2).len();
        (d * 2.54).max(slope * 2.02).ceil().max(5.)
    }
}
pub fn cut_time(f: &Flight, tech: u8, surge: bool) -> u16 {
    let lock = match tech {
        0..=4 => 10,
        5..=6 => 8,
        7..=8 => 7,
        _ => 6,
    };
    hop(f) as u16 + if surge { lock - 2 } else { lock }
}
pub fn focus(f: &Flight, dt: f64) -> f64 {
    let h = hop(f);
    ((f.ticks as f64 + dt - h) / (f.length as f64 - h).max(1.)).clamp(0., 1.)
}
pub fn position(i: usize, f: &Flight, dt: f64) -> V {
    match f.stage {
        fleet::DOCK | fleet::DROP => bay(i),
        fleet::CUT => {
            if f.at == f.from {
                return above(f.at);
            }
            let a = glide((f.ticks as f64 + dt) / hop(f).min(f.length as f64).max(1.));
            let d = (above(f.at) - above(f.from)).len();
            above(f.from).mix(above(f.at), a) + Y * ((0.16 * d).min(0.68) * (PI * a).sin())
        }
        _ => {
            let q = f.fraction(dt);
            Path::new(i, f).at(if f.stage == fleet::BACK { 1. - q } else { q })
        }
    }
}

pub fn show(m: &mut Mesh, out: &mut Batches, g: &Game, p: &crate::pip::Pip, t: f64, dt: f64) {
    let h = g.hunger.as_ref().unwrap();
    let mut flights: Vec<_> =
        g.s.pit
            .fleet
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let at = position(i, f, dt);
                ((m.cam - at).len(), i, f, at)
            })
            .collect();
    flights.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut full = 0;
    let joints = crate::nerve::shoulders(out, m, p, &g.s.pit.fleet);
    let call = g
        .tools
        .bore
        .call(g.s.active_ticks, m.cam, crate::supper::forward(g));
    for (dist, i, f, at) in flights {
        crate::nerve::island(
            out,
            m,
            t,
            &joints,
            i,
            g.s.pit.fleet.len(),
            at,
            !f.loads.is_empty(),
        );
        let responding = call.is_some_and(|(o, _)| (V::from(strata::center(f.at)) - o).len() < 8.);
        let (led, accent) = if responding {
            (0xffffd968, Tile::Light)
        } else if h.boost(2) {
            (0xfffd83ad, Tile::Rose)
        } else if f.loads.is_empty() {
            (0xff65fff0, Tile::Lamp)
        } else {
            (0xffffc94d, Tile::Light)
        };
        if dist > 0.66 && m.visible(at, if f.stage == fleet::CUT { 2.7 } else { 1.1 }) {
            let bite = if f.stage == fleet::CUT {
                focus(f, dt)
            } else {
                f64::from(!f.loads.is_empty())
            };
            crate::nerve::bud(
                out,
                m,
                at,
                i,
                t,
                0.23 + 0.77 * ease((dist - 0.62) / 4.),
                accent,
                dist < 29. || g.s.drones <= 16,
                bite,
            );
            if f.stage == fleet::CUT && m.quads.len() + 4 < 3820 {
                let s = focus(f, dt);
                let beam = ease(s / 0.28);
                if beam > 0. {
                    let hit = V::from(strata::center(f.at)) + Y * 0.515;
                    let rim = 0.45 - 0.36 * s;
                    let start = at - Y * 0.24;
                    let spot = hit + polar(X, Z, t * 7. + i as f64) * (rim * 0.67);
                    let point = start.mix(spot, beam);
                    let joint =
                        start.mix(point, 0.44) + polar(X, Z, t * 3.2 + i as f64) * (0.185 * beam);
                    crate::nerve::rod(out, Tile::Plum, start, joint, 0.084);
                    crate::nerve::rod(out, Tile::Rose, joint, point, 0.043);
                    m.strip(start, point, 0.036, alpha(led, 0.42));
                    m.strip(start, point, 0.021, 0xfffffee1);
                    if full < 6 && dist < 28. && m.quads.len() + 23 < 3720 {
                        m.ring(hit, X * rim, Z * rim, 0.13, 12, alpha(led, beam));
                        for j in 0..4 {
                            m.dot(
                                hit + polar(X, Z, s * 4. + j as f64 * TAU / 4.) * rim,
                                0.05 * beam,
                                0xfffffc87,
                            );
                        }
                        full += 1;
                    }
                }
            }
        }
        for (j, &id) in f.loads.iter().enumerate() {
            let Some(kind) = mineral(strata::map()[id as usize]) else {
                continue;
            };
            let to = rack(at, j);
            let from = V::from(strata::center(strata::cell(id as usize)));
            let take = if j + 1 == f.loads.len() && matches!(f.stage, fleet::CUT | fleet::BACK) {
                ease((f.ticks as f64 + dt) / 6.)
            } else {
                1.
            };
            let pos = from.mix(to, take);
            out.block(
                kind,
                pos,
                crate::siphon::cargo_size(m.cam, pos, 0.25 + 0.68 * (1. - take)),
                PI * (take - 1.),
                0.,
            );
        }
    }
}

/// Use world space here. The hand cut arch at the start has no index in
/// the quarry map, but each of its blocks should fracture differently.
pub fn fracture_key([x, y, z]: strata::Cell) -> u64 {
    hash((x as u16 as u64) | ((y as u16 as u64) << 16) | ((z as u16 as u64) << 32))
}

/// Secondary chips fly off the exposed face. The real collectible is left
/// entirely to Horizon. These fragments disappear on a short ballistic arc.
pub fn chips(m: &mut Mesh, g: &Game, dt: f64) {
    for c in g.tools.chips.iter().rev() {
        let q = ((11. - c.life as f64 + dt) / 11.).clamp(0., 1.);
        let center = V::from(strata::center(c.at));
        if (m.cam - center).len() > 38. || !m.visible(center, 3.) {
            continue;
        }
        let seed = fracture_key(c.at);
        let frame = Frame::facing(center, m.cam);
        let count = if c.machine { 6 } else { 17 };
        for j in 0..count {
            if m.quads.len() + 4 >= 4020 {
                return;
            }
            let [x, y] = Net::Fracture.series(seed, j);
            let r = 0.092 * (1. - q) * (0.72 + y * 0.34);
            let impulse = frame.u * x + Y * (y + 0.49) + frame.w * (0.07 + 0.035 * (j % 5) as f64);
            let p = center + impulse * (0.29 + q * 1.42) - Y * (1.41 * q * q);
            let spin = TAU * (q * (0.71 + x) + y);
            let color = tint(
                c.tile.color(),
                0xfffff2c8,
                if j % 4 == 0 { 0.63 } else { 0.1 },
            );
            if j % 3 == 0 {
                m.strip(
                    p,
                    p - impulse * (0.23 * (1. - q)),
                    r * 0.35,
                    alpha(color, 1. - q),
                );
            } else {
                m.block(
                    p,
                    polar(frame.u, frame.v, spin) * r,
                    polar(frame.v, frame.u, -spin) * r,
                    frame.w * r,
                    color,
                );
            }
        }
    }
}
