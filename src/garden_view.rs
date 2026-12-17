//! The camera is always the player's. Only the stream, the creature,
//! the tendrils and the sky are rendered here. The rock is terrain.
use crate::{
    chorus, cosmic, drill,
    economy::Game,
    garden::{FLIGHT, Garden, LOCK},
    geometry::*,
    nerve,
    nets::{Net, hash},
    pip::Pip,
    planet::{self, COUNT, atlas},
    siphon::Batches,
    strata::Tile,
    worlds::smooth,
};
use std::f64::consts::{PI, TAU};

fn pose(g: &Game, cam: V, world: &Garden, t: f64, dt: f64) -> Pip {
    let mut p = Pip::pose(g, cam, t, dt);
    let progress = world.eaten as f64 / COUNT as f64;
    let eating = (world.cut - world.eaten) as f64;
    let feeding = (eating / 144.).min(1.);
    let end = (g.tools.garden.end as f64 + dt) * f64::from(world.empty());
    let satisfied = smooth((end - 14.) / 38.);
    let gliding = 0.9 * (t * 0.77).sin();
    let mut f = Frame::facing(
        planet::origin() + V(-40. - 3. * progress, 3. + gliding, 4.5),
        cam,
    );
    let lean = 0.049 * (0.84 * t).sin() + 0.104 * p.joy.roll + 0.21 * satisfied;
    f.u = polar(f.u, f.v, lean);
    f.v = f.w.cross(f.u);
    p.frame = f;
    let gulp = 0.036 * p.joy.expansion - 0.034 * p.joy.squeeze;
    p.r =
        (7.9 + 6.45 * progress.sqrt()) * (1. + gulp + 0.022 * (t * 1.11).sin() + 0.07 * satisfied);
    p.dread = (0.74 + 0.26 * progress).min(1.);
    p.opening = ((0.31 + 0.51 * feeding + 0.14 * p.joy.smile + 0.11 * (t * 2.02).sin())
        .clamp(0., 1.))
        * (1. - 0.88 * satisfied);
    p.focus = (planet::origin() - f.o).norm().dot(f.u) * (1. - satisfied);
    p.focus_y = (t * 0.51).sin() * 0.19;
    p.watching = 0.87 + 0.13 * satisfied;
    p.accent = tint(0xff80ffda, 0xffff5b8b, progress);
    p
}

/// A growing arbor. The pose also supplies the starting velocity for
/// the grin, so releasing the branches doesn't snap the eyes into place.
pub fn pilots(g: &Garden, t: f64) -> Vec<V> {
    let progress = g.eaten as f64 / COUNT as f64;
    nerve::crown(
        g.fleet(),
        t,
        planet::origin() - Z * 13.,
        30.4 - 9.6 * progress,
        1.,
    )
}

// After the last swallow the pilots leave their patrols. Sort by the
// positions they actually occupy at that instant, so an outer pilot can
// slow down locally while its neighbour moves in to make the eyes or grin.
// Nothing is drawn in place of the vanished terrain.
#[derive(Clone, Copy, Default)]
pub struct Berth {
    from: V,
    velocity: V,
    goal: V,
    time: f64,
    eye: bool,
}
pub fn assemble(g: &Garden) -> Vec<Berth> {
    let n = g.fleet();
    let t = g.tick as f64 / 20.;
    let center = planet::origin();
    let mut fleet = Vec::with_capacity(n);
    let now = pilots(g, t);
    let next = pilots(g, t + 0.05);
    for (id, start) in now.into_iter().enumerate() {
        let velocity = (next[id] - start) * 20.;
        let d = start - center;
        let angle = d.1.atan2(0.81 * d.0).rem_euclid(TAU);
        fleet.push((angle, id, start, velocity));
    }
    fleet.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let mut slots = vec![Berth::default(); n];
    for (j, (_, id, from, velocity)) in fleet.into_iter().enumerate() {
        let q = j as f64 / n as f64;
        let [sway, rise] = Net::Swarm.series(0x737479, id);
        let eye = j % 2 == 1 && j < n / 2;
        let (x, y) = if j % 2 == 0 {
            let (s, c) = (TAU * q).sin_cos();
            let r = 17.75 + 1.16 * sway;
            (r * c, r * s)
        } else if eye {
            let [u, v] = Net::Gaze.series(0x506970, id);
            let side = if j < n / 4 { 1. } else { -1. };
            (6.15 * side + 2.21 * u, 5.81 + 3.55 * v)
        } else {
            let [u, v] = Net::Dentition.series(0x4752494e, id);
            let lip = q * 4. - 3.;
            (12.45 * lip + u * 0.39, -11.3 + 8.4 * lip * lip + v * 1.76)
        };
        let goal = center + V(x, y + 1., -12.8 + 3.5 * rise + 0.18 * x);
        slots[id] = Berth {
            from,
            velocity,
            goal,
            eye,
            time: 3.45 + 0.062 * (goal - from).len(),
        };
    }
    slots
}
impl Berth {
    pub fn position(self, seconds: f64) -> V {
        let q = (seconds / self.time).clamp(0., 1.);
        let mut goal = self.goal;
        let d = goal - planet::origin();
        // A half-second ripple travels round the rim. The pupils close
        // together, a moment after the player has recognized the face.
        goal.1 += 0.29 * (seconds * 1.35 + d.0 * 0.135).sin();
        if self.eye {
            let blink = ((seconds - 7.35 + 4.5).rem_euclid(9.) - 4.5).abs();
            goal.1 -= (d.1 - 6.81) * smooth(1. - blink / 0.86) * 0.93;
        }
        self.from.mix(goal, smooth(q)) + self.velocity * (seconds * (1. - q).powi(3))
    }
}

fn tendrils(m: &mut Mesh, out: &mut Batches, g: &Game, world: &Garden, p: &Pip, dt: f64) {
    use Tile::*;
    let fleet = world.fleet();
    let shift = &g.tools.garden;
    let station = (world.tick as f64 + dt) / 20.;
    let elapsed = (shift.end.saturating_sub(1) as f64 + dt) / 20.;
    let empty = world.empty();
    let mut pulse = vec![0f64; fleet];
    for volley in &shift.volleys {
        let phase = ((world.tick - volley.started) as f64 + dt) / LOCK as f64;
        for j in 0..volley.targets.len() {
            let i = (volley.first + j) % fleet;
            pulse[i] = phase;
            pulse[i % 128] = pulse[i % 128].max(phase);
            pulse[i % 16] = pulse[i % 16].max(phase);
        }
    }
    let mut joints = if shift.salute.len() == fleet {
        shift
            .salute
            .iter()
            .map(|berth| berth.position(elapsed))
            .collect()
    } else {
        pilots(world, station)
    };
    for i in 0..fleet {
        let mut at = joints[i];
        let mut scale = 1.;
        if shift.upgrade > 0 && i >= fleet / 2 {
            scale = 0.04 + 0.96 * smooth((60. - shift.upgrade as f64 + dt - i as f64 % 21.) / 28.);
            if let Some(j) = nerve::parent(i) {
                at = V::mix(joints[j], at, scale);
            }
        }
        joints[i] = at;
        let retract = if empty {
            let delay = if i >= 128 {
                0.
            } else if i >= 16 {
                0.34
            } else {
                0.68
            };
            1. - smooth((elapsed - delay) / 1.16)
        } else {
            1.
        };
        nerve::branch(out, m, p, &joints, i, 1., scale * retract, pulse[i] > 0.);
        if !m.visible(at, 1.6) || (m.cam - at).len() < 0.86 {
            continue;
        }
        let lead = i < 16;
        let lamp = if empty && elapsed > 1. {
            if shift.salute.get(i).is_some_and(|b| b.eye) {
                Rose
            } else {
                Light
            }
        } else if pulse[i] > 0.64 || lead {
            Light
        } else {
            Lamp
        };
        let size = if lead {
            2.1
        } else if i < 128 {
            1.34
        } else {
            0.86
        };
        let near = smooth(((m.cam - at).len() - 0.8) / 5.);
        nerve::bud(
            out,
            m,
            at,
            i,
            p.t,
            scale * size * (0.23 + 0.77 * near),
            lamp,
            i < 128,
            pulse[i],
        );
    }
    for v in &shift.volleys {
        let phase = ((world.tick - v.started) as f64 + dt) / LOCK as f64;
        let lit = smooth(phase / 0.35);
        for (j, &id) in v.targets.iter().enumerate() {
            if world.removed(id) || m.quads.len() + 5 >= 4048 {
                continue;
            }
            let i = (v.first + j) % fleet;
            let a = joints[i];
            let b = atlas().get(id).at();
            let end = a.mix(b, lit);
            let tint = if v.called {
                0xffffd968
            } else if i % 7 == 0 {
                0xffffbf58
            } else {
                0xffff76b9
            };
            if i % 4 == 0 {
                let [x, y] = Net::Grip.series(0x73f5, i);
                let mid = a.mix(end, 0.52) + V(x, y, 0.) * (1.8 * lit * (1. - phase));
                nerve::rod(out, Plum, a, mid, 0.056);
                nerve::rod(out, if v.called { Light } else { Rose }, mid, end, 0.036);
            }
            let line = alpha(tint, 0.12 + 0.36 * phase);
            m.strip(a, end, 0.021 + 0.018 * phase, line);
            if phase > 0.69 && m.quads.len() < 4000 {
                m.dot(b + (a - b).norm() * 0.59, 0.18, 0xffffdd93);
                if i % 3 == 0 {
                    m.strip(a, end, 0.065, alpha(tint, 0.18))
                }
            }
        }
    }
}

// Two separate spiralling streams converge just inside the actual mouth.
// The first and last sample stay pinned to the real addresses even when
// the same flight is resumed from disk halfway through the crossing.
fn path(from: V, mouth: V, i: u16, q: f64, a: f64, crest: f64) -> V {
    let [u, v] = Net::Eclipse.series(0x331, i as usize);
    let [twist, rise] = Net::Vortex.series(0xf4c, i as usize);
    let side = if hash(i as u64) & 1 == 0 { 1. } else { -1. };
    let turn = side * (0.86 + 3.26 * q) + twist * 1.28;
    let ring = polar(Y, Z, turn) * (5.7 + 2.44 * rise);
    let wave = V(u * 6., 7. + side * 5.2 + v * 5., -14.8 + twist * 4.5) + ring;
    from.mix(mouth, a) + wave * crest
}
fn cargo(out: &mut Batches, p: &Pip, g: &Garden, dt: f64, cam: V) {
    if g.stream.is_empty() || !planet::ready() {
        return;
    }
    let mouth = cosmic::mouth(p);
    let map = atlas();
    for (tick, _, group) in &g.stream {
        let q = ((g.tick - tick) as f64 + dt) / FLIGHT as f64;
        let travel = smooth(q);
        let crest = (PI * q).sin() * (1. - 0.18 * travel);
        let shrink = (1. - 0.24 * smooth(q * 4.)) * (1. - 0.92 * smooth((q - 0.78) / 0.22));
        for &id in group {
            let site = map.get(id);
            let at = path(site.at(), mouth, id, q, travel, crest);
            let [a, b] = Net::Swarm.series(0x433539, id as usize);
            let size = crate::siphon::cargo_size(cam, at, shrink);
            out.tile(site.tile, at, size, a * q * 4.7, b * q * 3.6);
        }
    }
}
pub fn draw(m: &mut Mesh, out: &mut Batches, g: &Game, t: f64, dt: f64) {
    let h = g.hunger.as_ref().unwrap();
    let Some(world) = &h.garden else { return };
    let cam = m.cam;
    cosmic::heaven(m, g, t, dt);
    for q in &mut m.quads {
        for v in &mut q.corners {
            *v = (cam + (V::from(*v) - cam) * 2.05).arr();
        }
    }
    let p = pose(g, cam, world, t, dt);
    if m.visible(p.frame.o, 3.1 * p.r) {
        chorus::shore(m, &p, 13 + world.rank);
    }
    drill::show(m, out, g, t, dt);
    tendrils(m, out, g, world, &p, dt);
    cargo(out, &p, world, dt, cam);
    debug_assert!(m.quads.len() <= 4096);
}
