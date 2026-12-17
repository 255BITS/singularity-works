//! A bite is an ordinary, textured block from the currently loaded pack.
use crate::strata::Tile;
use crate::{economy::Game, geometry::*, hunger::*};
use Tile::*;
use mod_api::{ClientHost, Identifier, ModelInstance, ModelRef, SubmitCustomGeometryEvent};
use std::f64::consts::PI;
const SKY: &[Tile] = &[
    Light, Lamp, CoreCopper, CoreQuartz, Ocean, Ice, Tangerine, Rose, Surf, Plum, Glass, Paving,
    Wood, Deck, Stripe, Girder,
];
fn part_id(tile: Tile) -> usize {
    const IDS: [usize; Plum as usize + 1] = {
        let mut ids = [usize::MAX; Plum as usize + 1];
        let mut i = 0;
        while i < SKY.len() {
            ids[SKY[i] as usize] = FOOD.len() + i;
            i += 1;
        }
        ids
    };
    IDS[tile as usize]
}
fn id(k: u8) -> String {
    if k as usize >= FOOD.len() {
        return format!("minecraft:block/{}", SKY[k as usize - FOOD.len()].id());
    }
    let f = FOOD[k as usize];
    format!("minecraft:block/{}", if k >= 20 { f.2.id() } else { f.0 })
}
#[derive(Default)]
pub struct Blocks(Vec<Option<ModelRef>>);
pub fn register(event: &mut mod_api::StandaloneModelsEvent<'_>) {
    for i in 0..FOOD.len() + SKY.len() {
        let name = id(i as u8);
        if !event.models.contains(&name) {
            event.models.push(name)
        }
    }
}
impl Blocks {
    pub fn resolve(&mut self, host: &dyn ClientHost) {
        self.0 = (0..FOOD.len() + SKY.len())
            .map(|i| {
                Identifier::parse(&id(i as u8))
                    .ok()
                    .and_then(|name| host.render_assets().model(&name).ok())
            })
            .collect();
    }
}
// Keep cargo and body parts separate so the physical ledger can be
// compared to the renderer without counting eyes and limbs.
pub(crate) struct Batches(
    pub(crate) Vec<Vec<ModelInstance>>,
    pub(crate) Vec<Vec<ModelInstance>>,
);
impl Batches {
    pub(crate) fn new() -> Self {
        Self(
            vec![vec![]; FOOD.len() + SKY.len()],
            vec![vec![]; FOOD.len() + SKY.len()],
        )
    }
    pub(crate) fn part(&mut self, tile: Tile, center: V, u: V, v: V, w: V) {
        let k = part_id(tile);
        let w = if u.cross(v).dot(w) < 0. { w * (-1.) } else { w };
        let mut inst = ModelInstance::at((center - u - v - w).arr(), 0xffffffff);
        inst.transform =
            [u.0, v.0, w.0, 0., u.1, v.1, w.1, 0., u.2, v.2, w.2, 0.].map(|x| (x * 2.) as f32);
        self.1[k].push(inst);
    }
    pub(crate) fn tile(&mut self, tile: Tile, o: V, size: f64, turn: f64, tilt: f64) {
        let kind = mineral(tile).unwrap_or_else(|| part_id(tile) as u8);
        self.block(kind, o, size, turn, tilt)
    }
    pub(crate) fn block(&mut self, k: u8, center: V, side: f64, turn: f64, tilt: f64) {
        if side < 0.01 {
            return;
        }
        let (s, c) = turn.sin_cos();
        let (a, b) = tilt.sin_cos();
        let u = V(c, 0., s) * side;
        let v = V(-s * a, b, c * a) * side;
        let w = V(-s * b, -a, c * b) * side;
        let a = center - (u + v + w) * 0.5;
        let mut inst = ModelInstance::at(a.arr(), 0xffffffff);
        inst.transform =
            [u.0, v.0, w.0, 0., u.1, v.1, w.1, 0., u.2, v.2, w.2, 0.].map(|x| x as f32);
        self.0[k as usize].push(inst);
    }
    fn flush(self, models: &Blocks, m: &mut Mesh, event: &mut SubmitCustomGeometryEvent<'_>) {
        for (k, copies) in self.0.iter().enumerate().chain(self.1.iter().enumerate()) {
            if copies.is_empty() {
                continue;
            }
            if let Some(Some(model)) = models.0.get(k)
                && event.draw.draw_model_instances(*model, copies).is_ok()
            {
                continue;
            }
            // Resource pack omitted the model. Keep the exact count visible.
            for copy in copies {
                if m.quads.len() + 3 > 4096 {
                    break;
                }
                let r = copy.transform;
                let axis = |j: usize| V(r[j] as f64, r[j + 4] as f64, r[j + 8] as f64) * 0.5;
                let (u, v, w) = (axis(0), axis(1), axis(2));
                let o = V::from(copy.origin) + u + v + w;
                let tile = FOOD
                    .get(k)
                    .map(|f| f.2)
                    .unwrap_or_else(|| SKY[k - FOOD.len()]);
                m.block(o, u, v, w, tile.color());
            }
        }
    }
}
use crate::{haul, nets::Net, pip::Pip, worlds::smooth};
use std::f64::consts::TAU;

fn pose(g: &Game, cam: V, t: f64, dt: f64) -> Pip {
    let h = g.hunger.as_ref().unwrap();
    let mut p = Pip::pose(g, cam, t, dt);
    let radius = h.size(dt);
    // A personal gift steals the eyes' attention from the ore conveyor.
    let target = h
        .buffer
        .iter()
        .filter(|b| b.life <= b.span)
        .min_by_key(|b| (!matches!(b.source, Source::Gift | Source::Pack), b.life));
    let attention = target.map_or(0., |b| smooth((b.span as f64 - b.life as f64 + dt) / 7.));
    let head = h.head(cam, dt);
    let center = head
        + Y * (0.045 * t.sin() + radius * (0.057 * p.joy.expansion - 0.075 * p.joy.squeeze))
        + X * (radius * 0.025 * p.joy.shake)
        - Z * (radius * 0.047 * attention);
    let mut f = Frame::facing(center, cam);
    let lean = 0.035 * (1.4 * t).sin() + p.joy.roll * 0.136 + p.joy.shake * 0.047;
    f.u = polar(f.u, f.v, lean);
    f.v = f.w.cross(f.u);
    p.frame = f;
    let heat = (h.thump as f64 - dt).max(0.) * 0.1;
    let mouthful = (h.buffer.len() as f64 / 30.).min(1.);
    p.dread = ((h.shown(dt).log2() - 1.7) * 0.091 + 0.12 * mouthful).clamp(0., 1.);
    p.r = radius
        * (1. + 0.14 * p.joy.expansion - 0.12 * p.joy.squeeze
            + 0.061 * p.eat
            + 0.018 * t.sin()
            + 0.019 * p.pulse
            + 0.029 * heat);
    p.watching = (attention + 0.35 * h.close as u8 as f64).min(1.);
    if let Some(b) = target {
        // Track the actual piece, including the arc from Grip and Pull.
        let point = transfer(b, &p, dt, cheek_sweep(h, dt)).center - center;
        p.focus = (point.dot(f.u) / radius).clamp(-1., 1.) * attention;
        p.focus_y = (point.dot(f.v) / radius).clamp(-1., 1.) * attention;
    }
    // The instant of contact shuts the jaw briefly. The next pulse opens
    // onto a different, larger version of the same face.
    let snap = if mouthful > 0.2 {
        0.
    } else {
        smooth((heat - 0.53) * 2.4)
    };
    p.opening =
        (0.64 * p.dread + 0.13 * p.dread * p.pulse + 0.74 * p.joy.smile + 0.4 * p.joy.expansion)
            .max(0.96 * attention)
            .min(1.)
            * (1. - 0.95 * snap);
    p.accent = tint(0xff68fbe1, FOOD[h.wish as usize].2.color(), 0.53);
    if h.thump > 0 {
        p.accent = tint(p.accent, FOOD[h.last as usize].2.color(), heat)
    }
    p
}

fn thought(out: &mut Batches, m: &mut Mesh, p: &Pip, h: &Hunger) {
    let f = p.frame;
    if h.busy || h.close || h.gifts >= 4 || (f.o - m.cam).len() > 21. || !h.buffer.is_empty() {
        return;
    }
    let corner = f.p(p.r * 1.19, p.r * 1.05, 0.16);
    for i in 1..=3 {
        let o = corner.mix(f.p(p.r * 0.49, p.r * 0.5, 0.42), i as f64 * 0.21);
        m.dot(o, 0.07 - 0.011 * i as f64, 0xfffdf2d8);
    }
    let o = corner + f.v * 0.26;
    m.disc(o, f.u * 0.39, f.v * 0.39, 22, 0xe8051923);
    m.ring(o, f.u * 0.39, f.v * 0.39, 0.06, 22, 0xfffdf2d8);
    out.block(h.wish, o + f.w * 0.32, 0.34, p.t * 0.63, 0.24);
}

// All physical transfers, including those still waiting in a cargo rack,
// go through this single trajectory. No item is replaced with a number.
fn cheek_sweep(h: &Hunger, dt: f64) -> f64 {
    smooth((h.size(dt) - 2.65) / 1.55)
}
struct Route {
    origin: V,
    end: V,
    lift: V,
    side: f64,
    high: f64,
    guide: V,
    sweep: f64,
}
impl Route {
    // Keep the original depth and pull timing. The two streams peel out
    // to either cheek, then curl back in below the smile.
    fn at(&self, f: Frame, t: f64) -> V {
        let arc = self.origin.mix(self.end, t) + self.lift * (PI * t.powf(0.69)).sin();
        if self.sweep == 0. {
            return arc;
        }
        let steer = self.guide.mix(self.end, smooth((t - 0.56) / 0.44)) - arc;
        arc + (steer - f.w * steer.dot(f.w)) * (self.sweep * smooth((t - 0.08) / 0.48))
    }
}
struct Motion {
    route: Route,
    center: V,
    radius: f64,
    travel: f64,
    extend: f64,
    flex: f64,
    angle: f64,
    twist: f64,
    urge: f64,
}
fn transfer(b: &Bite, p: &Pip, dt: f64, sweep: f64) -> Motion {
    let f = p.frame;
    let origin = b.pos();
    let end = f.p(0., -0.215 * p.r, 1.02 * p.r);
    let age = (b.span as f64 - b.life as f64 + dt).max(0.);
    let reach = b.reach();
    let [pressure, twist] = b.grip();
    let urge = b.pull();
    let take = (3. + reach * 9. + pressure * 1.8).clamp(2., b.span as f64 * 0.6);
    let extend = smooth(age / (take * 0.72));
    let progress = ((age - take) / (b.span as f64 - take)).clamp(0., 1.);
    let travel = smooth(progress.powf(1.05 + 0.42 * urge));
    let flex = smooth((age / take - 0.60) * 2.5) * (1. - smooth((travel - 0.78) * 4.6));
    let d = (end - origin).len();
    let hand = matches!(b.source, Source::Gift | Source::Pack);
    let body = if hand {
        0.31
    } else if matches!(b.source, Source::Wild | Source::Drill) {
        0.96
    } else {
        0.25
    };
    let carry = match b.source {
        Source::Wild | Source::Drill | Source::Planet => 0.67,
        Source::Drone => 0.34,
        _ => 0.40,
    };
    let swell = (PI * travel).sin();
    let side = (body + (carry - body) * smooth(travel * 4.))
        * (1. - 0.96 * smooth((travel - 0.81) / 0.19));
    let lift = if hand && d < 5.6 {
        f.u * (0.16 + twist * 0.19) - f.v * (0.085 + 0.11 * pressure)
    } else {
        let up = (0.18 + d * 0.29 + (end.1 - origin.1).abs() * 0.38).min(10.);
        Y * up + f.u * (twist * (0.37 + 0.15 * d).min(2.34))
    };
    let angle = twist * (0.28 * extend + travel * (2.87 + urge * 2.52));
    // Reflex chooses the limb in island coordinates, independent of the
    // camera. Keep that side and the same Swarm draw through the whole bite.
    let from = origin - V::from(crate::cove::MOUTH);
    let quadrant = usize::from(from.0 < 0.) + 2 * usize::from(from.1 > 0.);
    let reflex = Net::Reflex.respond(quadrant, b.seed());
    let limb = if reflex & 1 == 0 { -1. } else { 1. };
    let sweep = if hand { 0. } else { sweep };
    let guide = if sweep > 0. {
        let [bank, loft] = Net::Swarm.draw(b.seed()).map(f64::from);
        f.p(
            limb * p.r * (1.12 + 0.40 * bank.abs()),
            p.r * (-0.20 + 0.24 * loft),
            1.47 * p.r,
        )
    } else {
        end
    };
    let route = Route {
        origin,
        end,
        lift,
        side: limb,
        high: if reflex & 2 == 0 { -1. } else { 1. },
        guide,
        sweep,
    };
    let center = route.at(f, travel)
        + f.v * (0.064 * (PI * 2. * travel).sin() * swell)
        + f.v * (0.065 * extend * (1. - travel));
    Motion {
        route,
        center,
        radius: side * 0.5,
        travel,
        extend,
        flex,
        angle,
        twist,
        urge,
    }
}

/// A second, smaller arm lands first and pins the corner of the block.
/// Its grip stays attached to the moving block during the retreat.
fn grasp(m: &mut Mesh, p: &Pip, b: &Bite, a: &Motion, full: bool) {
    if a.extend <= 0.001 || a.travel > 0.994 {
        return;
    }
    let f = p.frame;
    let Route {
        side,
        high,
        sweep,
        guide,
        lift,
        ..
    } = a.route;
    let anchor = f.p(p.r * 0.42 * side, p.r * (-0.25 + 0.14 * high), p.r * 1.025);
    let tip = anchor.mix(a.center, a.extend);
    let mut prev = anchor;
    let [wriggle, phase] = Net::Writhe.draw(b.seed()).map(f64::from);
    let pulse = p.t * (5.31 + wriggle) + phase * PI;
    let unit =
        (0.069 * p.r.sqrt()).clamp(0.046, 0.126) * a.extend * (1. - smooth((a.travel - 0.86) * 7.));
    let count = if full { 16 } else { 7 };
    let unit = unit
        * (1.
            - sweep
                * if full {
                    0.18
                } else if b.key % 3 == 0 {
                    0.40
                } else {
                    1.
                });
    if unit < 0.001 {
        return;
    }
    let arc = lift * (0.48 * (1. - a.travel)) + f.u * (side * 0.19) + f.v * (high * 0.13);
    let elbow = anchor.mix(guide, a.extend * (1. - a.travel));
    let hue = tint(0xffb43d6a, FOOD[b.kind as usize].2.color(), 0.47 * a.flex);
    for i in 1..=count {
        let q = i as f64 / count as f64;
        let turn = pulse - q * (8.57 + 2. * a.twist);
        let knot = polar(f.u, f.v, turn) * (0.057 + 0.046 * a.urge);
        let curve = anchor.mix(elbow, q).mix(elbow.mix(tip, q), q);
        let at = anchor.mix(tip, q).mix(curve, sweep)
            + (arc * (1. - sweep) + knot) * (a.extend * (PI * q).sin());
        let w = unit * (1.18 - 0.58 * q + 0.18 * (q * 18. - pulse * 1.35).sin());
        if full {
            m.strip(prev, at, w * 1.25, 0xff100b23);
            m.strip(prev, at, w, tint(0xff342049, hue, q * 0.93));
            m.strip(
                prev + f.v * (w * 0.51),
                at + f.v * (w * 0.51),
                w * 0.14,
                0xffef8792,
            );
            if i % 2 == 0 {
                let spot = at + f.u * (w * 0.62 * turn.sin());
                m.dot(spot, w * 0.41, 0xfff0adb5);
                m.dot(spot, w * 0.22, 0xff4f1639);
            }
        } else {
            m.strip(prev, at, w * 0.57, tint(0xff4e2849, hue, q))
        }
        prev = at;
    }
    if !full {
        return;
    }
    let d = Frame::facing(tip, m.cam);
    let size = (a.radius + 0.021) * a.extend;
    for i in 0..3 {
        let phi = i as f64 * TAU / 3. + a.angle * 0.5 + p.t * 0.33;
        let mut prev = tip - d.w * size;
        let mut width = size * 0.23;
        for j in 1..=6 {
            let q = j as f64 / 6.;
            let pull = a.flex * q;
            let r = ((2.49 * q).sin() * (1.13 + 0.34 * pull) + 0.56 * q) * (1.18 - 0.4 * pull);
            let now = tip
                + polar(d.u, d.v, phi + q * a.twist * 0.88) * r * size
                + d.w * (size * (q * (1.18 + 1.21 * a.flex) - 1.));
            m.strip(prev, now, width * 1.22, 0xff260d2e);
            m.strip(prev, now, width, tint(hue, 0xffffdbc1, q * q));
            width *= 0.86;
            prev = now;
        }
    }
}

fn trail(m: &mut Mesh, p: &Pip, b: &Bite, a: &Motion) {
    if a.travel < 0.02 {
        return;
    }
    let c = FOOD[b.kind as usize].2.color();
    let f = p.frame;
    let d = (a.route.end - a.route.origin).len();
    let count = if d > 7. { 11 } else { 7 };
    for i in 0..count {
        let [x, y] = Net::Resonance.series(b.seed(), i);
        let w = (i as f64 + 1.) / count as f64;
        let t = (a.travel - w * 0.16).max(0.);
        let strand = a.route.at(f, t);
        let point = strand + (f.u * x + f.v * y) * (a.radius * w * 1.32);
        m.dot(
            point,
            (0.012 + 0.048 * a.radius) * (1. - w * 0.63),
            alpha(tint(c, 0xffffedc2, w), 1. - w * 0.68),
        );
    }
}

fn atmosphere(m: &mut Mesh, h: &Hunger, p: &Pip) {
    let f = p.frame;
    if h.gifts >= 4 {
        let n = 32 + 8 * h.level().min(10) as usize;
        let front = h.pulse as f64 / 160.;
        let shade = [0xffff9f56, 0xff47f7e1, 0xffb1bbff, 0xffff88c4][h.front as usize];
        for i in 0..n {
            let [x, y] = Net::Aurora.series(7764, i);
            let dir = polar(Z, X, x * 2.6 + 0.022 * p.t);
            let base = V::from(crate::cove::MOUTH)
                + dir * 68.
                + Y * (13.4 + y * 12. + 1.7 * (x * 8. + p.t * 0.33).sin());
            let high = 3. + (x * 4.7 + p.t * 0.4).cos() * 1.7 + front * 7.;
            let c = tint(0xff71ffe9, shade, 0.48 + 0.4 * y);
            m.strip(
                base,
                base + Y * high + X * (0.41 * y),
                0.38,
                alpha(c, 0.04 + 0.16 * front),
            );
            m.dot(base, 0.107 + front * 0.06, alpha(c, 0.57 + front * 0.39));
        }
    }
    if h.thump > 0 || h.level_flash > 0 {
        let q = 1. - h.level_flash as f64 / 46.;
        let hit = 1. - h.thump as f64 / 10.;
        let color = FOOD[h.last as usize].2.color();
        if q < 1. {
            for i in 0..52 {
                let [x, y] = Net::Lattice.series(h.level() as u64, i);
                let r = p.r * (1.02 + 0.98 * smooth(q));
                let a = polar(f.u, f.v, q * 0.84);
                let at = f.o + (a * x + f.w.cross(a) * y) * r;
                m.dot(
                    at,
                    p.r * (0.012 + 0.031 * (PI * q).sin()),
                    alpha(tint(color, 0xfffdf3c3, 0.69), 1. - smooth(q)),
                );
            }
        }
        if hit < 1. {
            let at = V::from(crate::cove::MOUTH) - Y * 1.51;
            for i in 0..48 {
                let [x, z] = Net::Roots.series(4819, i);
                let r = (0.61 + 2.67 * hit) * p.r.sqrt().min(2.);
                let dir = X * x + Z * z;
                m.strip(
                    at + dir * (r - 0.23),
                    at + dir * r,
                    0.029,
                    alpha(color, 0.9 * (1. - hit)),
                );
            }
        }
    }
}
/// Limit the angle a loose block can cover as it crosses the player's face.
/// Only the rendered cargo changes. The cut, trajectory and delivery stay 1:1.
pub(crate) fn cargo_size(cam: V, at: V, size: f64) -> f64 {
    let offset = at - cam;
    let apparent = offset.dot(offset) * (0.156 * 0.156);
    if apparent >= size * size {
        size
    } else {
        apparent.sqrt().max(0.012).min(size)
    }
}

#[test]
fn loose_ore_cannot_fill_the_view_when_it_passes_through_the_camera() {
    let eye = V(4., 7., -30.);
    for size in [0.25, 0.93, 1.] {
        assert_eq!(cargo_size(eye, eye + Y * 7., size), size);
        assert_eq!(cargo_size(eye, eye, size), 0.012);
        for i in 1..=70 {
            let d = i as f64 * 0.1;
            let scale = cargo_size(eye, eye - Z * d, size);
            assert!((0.012..=size).contains(&scale));
            assert!(scale / d <= 0.156001);
        }
    }
}

pub(crate) fn scene(out: &mut Batches, m: &mut Mesh, g: &Game, t: f64, dt: f64) {
    let h = g.hunger.as_ref().unwrap();
    let p = pose(g, m.cam, t, dt);
    let in_view = m.visible(p.frame.o, 3.4 * p.r + 1.);
    if in_view {
        atmosphere(m, h, &p);
        if h.level() >= 5 {
            crate::chorus::shore(m, &p, h.level())
        } else {
            p.draw(m)
        }
        thought(out, m, &p, h);
    }
    crate::drill::show(m, out, g, t, dt);
    haul::show(m, out, g, &p, t, dt);
    haul::chips(m, g, dt);
    let mut drawn = 0;
    let sweep = cheek_sweep(h, dt);
    // Keep player interactions legible when a fleet arrives at the same
    // moment. Geometry detail can drop, but each bite keeps its own model.
    for personal in [true, false] {
        for b in &h.buffer {
            if personal != matches!(b.source, Source::Gift | Source::Pack) {
                continue;
            }
            let mut a = transfer(b, &p, dt, sweep);
            if !personal {
                a.radius = cargo_size(m.cam, a.center, a.radius * 2.) * 0.5;
            }
            out.block(
                b.kind,
                a.center,
                a.radius * 2.,
                a.angle,
                a.twist * a.travel * 1.24,
            );
            if b.life > b.span || (!in_view && !m.visible(a.center, 3.)) {
                continue;
            }
            let room = 4050_usize.saturating_sub(m.quads.len());
            let full = drawn < 3 && room > 156;
            if full || room > 22 {
                grasp(m, &p, b, &a, full);
                trail(m, &p, b, &a)
            }
            if a.travel > 0.32 && drawn < 4 && m.quads.len() + 18 < 4060 {
                for i in 0..15 {
                    let [x, y] = Net::Vortex.series(b.seed(), i);
                    let a1 = polar(p.frame.u, p.frame.v, t * 3. + a.angle);
                    let a2 = p.frame.w.cross(a1);
                    let rad = (1. - a.travel * 0.85) * p.r;
                    let at = a.route.end + (a1 * x + a2 * y) * rad + p.frame.w * (0.06 * p.r);
                    m.dot(
                        at,
                        0.021 * p.r,
                        alpha(p.accent, (PI * a.travel).sin() * 0.83),
                    );
                }
            }
            drawn += 1;
        }
    }
    debug_assert!(m.quads.len() <= 4096, "shore geometry {}", m.quads.len());
}

pub fn draw(
    models: &Blocks,
    g: &Game,
    event: &mut SubmitCustomGeometryEvent<'_>,
    camera: Option<mod_api::Camera>,
) {
    let mut m = Mesh::new(event.view.camera.into());
    m.gaze = camera.map(|c| crate::supper::direction(c.yaw, c.pitch));
    let mut out = Batches::new();
    let dt = event.view.partial_tick.clamp(0., 1.) as f64;
    let t = (g.s.active_ticks as f64 + dt) / 20.;
    if g.gardening() {
        crate::garden_view::draw(&mut m, &mut out, g, t, dt);
    } else if g.s.space.away {
        crate::cosmic::render(&mut m, g, t, dt, Some(&mut out))
    } else {
        scene(&mut out, &mut m, g, t, dt)
    }
    // Don't marshal thousands of off-camera triangles across the WASM
    // boundary. Test each corner, so a long tether crossing the view stays.
    if let Some(look) = m.gaze {
        m.quads.retain(|q| {
            q.corners
                .iter()
                .any(|&v| (V::from(v) - m.cam).dot(look) > -0.15)
        });
    }
    out.flush(models, &mut m, event);
    let _ = event.draw.quads(&m.quads);
}

#[test]
fn fleet_paths_keep_both_cheeks_clear_and_arrive_at_the_same_mouth() {
    let mut h = Hunger::default();
    assert_eq!(cheek_sweep(&h, 0.), 0.);
    h.swallowed = 640;
    for i in 0..64 {
        let src = if i % 2 == 0 {
            Source::Wild
        } else {
            Source::Drone
        };
        h.send(0, src, V(i as f64 - 31.5, 97. + (i % 7) as f64, -21.), 0);
    }
    h.send(0, Source::Gift, V::from(crate::cove::HOME), 0);
    let mut g = Game::new(crate::economy::Save::default());
    g.hunger = Some(h);
    let h = g.hunger.as_ref().unwrap();
    let p = pose(&g, V::from(crate::cove::HOME) + Y * 1.62, 1., 0.);
    let f = p.frame;
    let mut left = 0;
    for b in &h.buffer {
        let a = transfer(b, &p, 0., cheek_sweep(h, 0.));
        let r = &a.route;
        assert!((r.at(f, 0.) - b.pos()).len() < 1e-7);
        assert!((r.at(f, 1.) - f.p(0., -0.215 * p.r, 1.02 * p.r)).len() < 1e-7);
        if b.source == Source::Gift {
            assert_eq!(r.sweep, 0.);
            continue;
        }
        let at = r.at(f, 0.56) - f.o;
        assert!(at.dot(f.u) * r.side > p.r);
        assert!(at.dot(f.v) < 0.15 * p.r);
        left += usize::from(r.side < 0.);
    }
    assert!((10..55).contains(&left));
}
