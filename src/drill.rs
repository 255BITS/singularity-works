//! Pip lends the pick a living drill. No synthetic drops. Every fragment
//! is a unique, accepted edit with a saved trip from that exact world cell.
use crate::{
    cove,
    economy::{Game, Sound},
    geometry::*,
    hunger::{Source, mineral, roof},
    nets::{Net, hash},
    quarry::{Aim, Change},
    siphon::Batches,
    strata::{Cell, Tile, center, index, natural},
    supper, swarm,
    worlds::smooth,
};
use std::f64::consts::{PI, TAU};

#[derive(Default)]
pub struct Drill {
    pub held: bool,
    pub charge: u16,
    pub wait: u8,
    pub recall: u8,
    pub pulse: u8,
    pub target: Option<V>,
    pub last: Option<V>,
    pub streak: u8,
    rally: Option<(u64, V, u64)>,
    impact: Option<Impact>,
    echo: Option<Impact>,
}

// Two short-lived impressions, in world coordinates. Only the host's
// accepted edits ever enter this list, even if a volley wins the race.
struct Impact {
    when: u64,
    key: u64,
    cells: Vec<V>,
    heavy: bool,
}
pub fn range(tech: u8) -> f32 {
    [0., 0., 0., 13., 16., 19., 23., 27., 32., 39., 54.][tech.min(10) as usize]
}
pub fn width(tech: u8) -> usize {
    [0, 0, 0, 1, 2, 4, 6, 9, 13, 18, 25][tech.min(10) as usize]
}
pub fn planet_width(rank: u8) -> usize {
    [25, 30, 36, 44][rank.min(3) as usize]
}
pub fn period(tech: u8) -> u8 {
    [9, 9, 9, 9, 8, 7, 7, 6, 6, 5, 5][tech.min(10) as usize]
}
impl Drill {
    pub fn heat(&self) -> f64 {
        smooth(self.charge as f64 / 20.)
    }
    pub fn primed(&self) -> bool {
        self.streak == 3
    }
    pub fn call(&self, now: u64, eye: V, look: V) -> Option<(V, u64)> {
        let (when, at, key) = self.rally?;
        (now.saturating_sub(when) < 18 && (at - eye).norm().dot(look) > 0.9).then_some((at, key))
    }
    pub fn bite(&self, width: usize) -> usize {
        let span = 1 + (width.saturating_sub(1) as f64 * self.heat()).round() as usize;
        if self.primed() { 2 * span } else { span }
    }
    pub fn struck(&mut self, when: u64, key: u64, cells: Vec<V>) -> Sound {
        debug_assert!(!cells.is_empty());
        let heavy = self.primed();
        if heavy && cells.len() >= 2 {
            self.rally = Some((when, cells[0], key));
        }
        self.streak = (self.streak + 1) % 4;
        self.pulse = 5;
        let cue = if heavy && cells.len() >= 2 {
            Sound::Rend
        } else if cells.len() >= 5 {
            Sound::Ignite
        } else {
            Sound::Gem
        };
        self.echo = self.impact.replace(Impact {
            when,
            key,
            cells,
            heavy,
        });
        cue
    }
    pub fn stop(&mut self) {
        self.charge = 0;
        self.streak = 0;
        self.rally = None;
        self.recall = 0;
        self.target = None;
        self.last = None;
        self.pulse = 0;
    }
}

impl Game {
    pub(crate) fn drill_tick(&mut self, active: bool, edit: &mut Change<'_>) -> bool {
        let h = self.hunger.as_ref().unwrap();
        let tech = h.bought;
        let look = supper::forward(self);
        let d = &mut self.tools.bore;
        d.wait = d.wait.saturating_sub(1);
        d.pulse = d.pulse.saturating_sub(1);
        if !active || tech < 3 || h.busy || h.close || h.crouch || self.s.space.away {
            d.stop();
            return false;
        }
        let eye = V::from(self.pos) + Y * 1.62;
        d.charge = d.charge.saturating_add(1);
        let mut aim = self
            .tools
            .aim
            .filter(|a| (V::from(center(a.at)) - eye).len() <= range(tech) as f64 + 0.88);
        // Follow a fresh opening only while the trigger stays down and
        // the player still faces their cut. Never bend around a blocker.
        if self.tools.aim.is_none()
            && tech >= 4
            && self.tools.pitch >= -65.
            && d.charge >= 12
            && let Some(hit) = d.impact.as_ref()
            && self.s.active_ticks.saturating_sub(hit.when) < u64::from(d.charge.min(28))
            && (hit.cells[0] - eye).norm().dot(look) > 0.94
        {
            let right = if look.1.abs() > 0.99999 {
                X
            } else {
                look.cross(Y).norm()
            };
            let up = right.cross(look);
            let [turn, spread] = Net::Tendril.draw(hit.key);
            let width =
                (0.041 + 0.022 * tech.saturating_sub(3) as f64 + 0.019 * spread as f64) * d.heat();
            for j in 1..=32 {
                let angle = turn as f64 * PI + 2.399963229728653 * j as f64;
                let ray =
                    (look + polar(right, up, angle) * (width * (j as f64 / 32.).sqrt())).norm();
                let Some(p) = swarm::trace(&self.s.pit, h, eye, ray * range(tech) as f64) else {
                    continue;
                };
                if swarm::column(p.at).is_some()
                    && !cove::protected(p.at)
                    && !roof(&h.walls, p.at[0], p.at[2])
                    && swarm::safe(self.pos, p.at)
                    && mineral(natural(p.at)).is_some()
                    && self.s.pit.at(p.at) == natural(p.at)
                {
                    aim = Some(p);
                    break;
                }
            }
        }
        // Point straight up from the pit for a free way out after the
        // stairway has been eaten. Let go at any time to cancel.
        if aim.is_none() && self.tools.pitch < -65. && h.range(self.pos) > 5.5 {
            d.recall = d.recall.saturating_add(1);
            if d.recall == 1 {
                self.sound = Sound::Scan;
            }
            if d.recall >= 25 {
                d.stop();
                self.sound = Sound::Warp;
                return true;
            }
        } else {
            d.recall = 0;
        }
        d.last = d.target;
        d.target = aim.map(|a| V::from(center(a.at)) + V::from(a.face.map(f64::from)) * 0.5);
        if d.charge == 1 {
            self.sound = Sound::Charge;
        }
        let Some(a) = aim else { return false };
        if d.wait > 0 || d.charge < 4 || !h.room(1) {
            return false;
        }
        let count = d.bite(width(tech));
        d.wait = period(tech);
        let cells = self.excavate(a, count, edit);
        if !cells.is_empty() {
            let key = crate::haul::fracture_key(a.at);
            self.sound = self.tools.bore.struck(self.s.active_ticks, key, cells);
            self.hunger.as_mut().unwrap().gesture = Some((self.sound, key));
        }
        false
    }

    fn excavate(&mut self, aim: Aim, limit: usize, edit: &mut Change<'_>) -> Vec<V> {
        let h = self.hunger.as_mut().unwrap();
        let pit = &mut self.s.pit;
        let face = aim.face;
        let [a, b] = if face[1] != 0 {
            [0, 2]
        } else if face[0] != 0 {
            [2, 1]
        } else {
            [0, 1]
        };
        let valid = |p: Cell| {
            swarm::column(p).is_some()
                && swarm::safe(self.pos, p)
                && !cove::protected(p)
                && !roof(&h.walls, p[0], p[2])
                && mineral(natural(p)).is_some()
        };
        if !valid(aim.at) || pit.at(aim.at) != natural(aim.at) {
            return Vec::new();
        }
        let [curl, reach] = Net::Tendril.draw(hash(self.s.active_ticks ^ h.bored as u64));
        let depth = match limit {
            0..=3 => 0,
            4..=9 => 1,
            10..=19 => 2,
            20..=30 => 3,
            _ => 4,
        };
        let reach_cells = (limit as f64).sqrt().ceil().min(5.) as i32;
        let mut holes = Vec::with_capacity(96);
        let source = natural(aim.at);
        // A progressively deeper bowl. A candidate below the face must
        // *also* have an open path after the preceding edits have succeeded.
        for z in 0..=depth {
            for x in -reach_cells..=reach_cells {
                for y in -reach_cells..=reach_cells {
                    let r = x * x + y * y;
                    if r + z * 2 > reach_cells * reach_cells || limit == 1 && r != 0 {
                        continue;
                    }
                    let mut p: Cell = std::array::from_fn(|j| aim.at[j] - z * face[j]);
                    p[a] += x;
                    p[b] += y;
                    if !valid(p) {
                        continue;
                    }
                    let tile = natural(p);
                    if pit.at(p) != tile {
                        continue;
                    }
                    let jitter = x as f32 * curl + y as f32 * reach;
                    let score = if p == aim.at {
                        -1000
                    } else {
                        r * 8 + z * 20 + (jitter * 3.).round() as i32
                            - if tile == source { 8 } else { 0 }
                    };
                    holes.push((score, p, tile));
                }
            }
        }
        holes.sort_unstable_by_key(|h| h.0);
        let mut cells = Vec::with_capacity(limit);
        for (_, p, tile) in holes {
            let n = cells.len();
            if n >= limit || !h.room(1) {
                break;
            }
            let before = std::array::from_fn(|i| p[i] + face[i]);
            if p != aim.at && pit.at(before) != Tile::Air {
                continue;
            }
            if !edit(p, tile, Tile::Air) {
                if n == 0 {
                    break;
                }
                continue;
            }
            pit.dig(index(p).unwrap());
            h.bored += 1;
            h.send(
                mineral(tile).unwrap(),
                Source::Drill,
                V::from(center(p)),
                (n / 6) as u16,
            );
            self.tools.burst(p, tile, false);
            cells.push(V::from(center(p)));
        }
        cells
    }
}

// One colour family for each stage. The mandibles close on the same
// update as the successful edit. Recoil moves the tool, never the camera.
fn palette(stage: usize) -> (Tile, u32) {
    match stage {
        0 => (Tile::Surf, 0xff59faff),
        1 => (Tile::Lamp, 0xff54ffcc),
        2 => (Tile::Tangerine, 0xffff9b45),
        3 => (Tile::CoreCopper, 0xffff6c50),
        4 => (Tile::Rose, 0xffff588f),
        5 => (Tile::Plum, 0xffe779ff),
        6 => (Tile::Ice, 0xffaae3ff),
        7 => (Tile::Light, 0xffffd757),
        8 => (Tile::Lamp, 0xff67ffce),
        9 => (Tile::Surf, 0xff57caff),
        10 => (Tile::Plum, 0xffbd82ff),
        11 => (Tile::Rose, 0xffff68e0),
        12 => (Tile::CoreCopper, 0xffff8d4b),
        13 => (Tile::Ice, 0xff84faff),
        _ => (Tile::Light, 0xffffe17f),
    }
}
fn stage(g: &Game) -> usize {
    let Some(h) = &g.hunger else {
        return 0;
    };
    if g.s.space.away {
        return 12 + g.s.space.layer as usize / 3;
    }
    if let Some(world) = &h.garden
        && world.active
    {
        return 8 + world.rank as usize;
    }
    h.bought.saturating_sub(3) as usize
}

fn shock(m: &mut Mesh, impact: &Impact, age: f64, hue: u32) {
    let first = impact.cells[0];
    let n = impact.cells.len();
    let heavy = impact.heavy && n > 1;
    let q = age / if heavy { 10. } else { 6. };
    if !(0.0..1.0).contains(&q) || !m.visible(first, 8.) || m.quads.len() + 95 > 3810 {
        return;
    }
    let f = Frame::facing(first, m.cam);
    let force = (n as f64).sqrt();
    let a = 1. - (1. - q).powi(3);
    let r = (0.45 + force * 0.58) * (0.21 + a);
    let o = first + f.w * (0.49 + q * 0.79);
    let hot = if heavy { 0xffffe193 } else { hue };
    let glow = alpha(hot, 0.89 * (1. - q));
    m.ring(o, f.u * r, f.v * r, 0.097 - 0.067 * q, 24, glow);
    if heavy {
        m.ring(
            o,
            f.u * (r * 0.78),
            f.v * (r * 0.78),
            0.052,
            20,
            alpha(0xfffff4ce, 0.77 * (1. - q)),
        );
    }
    // A spray launched off different accepted cells. These are light
    // streaks only. The exact collectible blocks take the normal route.
    for j in 0..(6 + n).min(23) {
        let [x, y] = Net::Fracture.series(impact.key, j);
        let [u, v] = Net::Roots.series(impact.key, j);
        let start = impact.cells[j * n / (6 + n).min(23)];
        let flight = (f.u * x + f.v * y + f.w * (0.42 + 0.29 * u)) * (0.86 + force * 0.45);
        let at = start + flight * a + f.w * 0.45 - Y * (q * q * 1.1);
        let tail = at - flight * (0.26 * (1. - q));
        m.strip(tail, at, (0.022 + 0.023 * v.abs()) * (1. - q), glow);
        m.dot(at, 0.043 * (1. - q), alpha(0xfffff8dc, 1. - q));
    }
}

// A short length of the same muscle as the colony climbs the wrist.
// Its three small eyes open as the jaw charges. Off the trigger it
// disappears with the tool, leaving no extra HUD.
#[allow(clippy::too_many_arguments)]
fn wrist(
    out: &mut Batches,
    m: &Mesh,
    g: &Game,
    t: f64,
    base: V,
    axis: V,
    up: V,
    size: f64,
    snap: f64,
    shell: Tile,
) {
    use crate::nerve::rod;
    use Tile::*;
    let d = &g.tools.bore;
    let f = Frame::facing(base, m.cam);
    let mut last = base;
    for j in 1..=6 {
        let q = j as f64 / 6.;
        let end = base - axis * (0.235 * q) - up * (q * q * 0.142) + f.u * (0.022 * (PI * q).sin());
        rod(
            out,
            if j % 3 == 2 { Plum } else { Deck },
            last,
            end,
            (0.081 - 0.016 * q) * size,
        );
        for s in [-1., 1.] {
            let off = f.u * (s * (0.077 - 0.016 * q) * size);
            rod(
                out,
                if j % 3 == 0 { shell } else { Rose },
                last + off,
                end + off,
                0.023 * size,
            );
        }
        last = end;
    }
    if stage(g) < 2 {
        return;
    }
    let [seek, phase] = Net::Gaze.draw(g.s.appearance).map(f64::from);
    let pulse = 1. + 0.08 * (t * 3.3 + seek).sin() + 0.15 * snap;
    let r = 0.096 * size * pulse;
    let eye = base + f.w * 0.093 + f.v * 0.029;
    let u = polar(f.u, f.v, 0.24 + 0.085 * (1.3 * t + phase).sin()) * r;
    let v = f.w.cross(u);
    let w = f.w * r;
    let blink = smooth(1. - ((t + phase + 2.7).rem_euclid(5.4) - 2.7).abs() / 0.12);
    let lid = 1. - 0.88 * blink - 0.21 * snap.min(1. - blink);
    // Stepped corners tie the iris to the block silhouette.
    out.part(Plum, eye, u * 1.12, v * 0.65, w * 0.3);
    out.part(Plum, eye, u * 0.76, v * 0.91, w * 0.32);
    let center = eye + w * 0.34;
    let sclera = if d.primed() { Light } else { Ice };
    out.part(sclera, center, u * 0.91, v * (0.39 * lid), w * 0.084);
    out.part(sclera, center, u * 0.61, v * (0.64 * lid), w * 0.088);
    let gaze = center + u * (-0.18 + 0.115 * (t * 2. + seek * 4.).sin()) + v * (0.048 * lid);
    out.part(
        if d.primed() { Tangerine } else { Rose },
        gaze + w * 0.101,
        u * 0.39,
        v * (0.51 * lid),
        w * 0.063,
    );
    out.part(
        Deck,
        gaze + w * 0.184,
        u * (0.14 + 0.083 * snap),
        v * (0.46 * lid),
        w * 0.048,
    );
    out.part(
        Lamp,
        gaze + w * 0.242 + u * 0.116 + v * (0.216 * lid),
        u * 0.091,
        v * (0.084 * lid),
        w * 0.018,
    );
    for j in 0..3 {
        let light =
            eye + u * ((j as f64 - 1.) * 0.5) + v * (if j == 1 { 1. } else { 0.93 }) + w * 0.25;
        out.part(Deck, light, u * 0.205, v * 0.175, w * 0.134);
        out.part(
            if j < d.streak { Light } else { Plum },
            light + w * 0.145,
            u * 0.142,
            v * 0.115,
            w * 0.05,
        );
    }
}

pub fn show(m: &mut Mesh, out: &mut Batches, g: &Game, t: f64, dt: f64) {
    use crate::nerve::rod;
    use Tile::*;
    let d = &g.tools.bore;
    let stage = stage(g);
    let power = (stage as f64 / 11.).min(1.);
    let (shell, hue) = palette(stage);
    let time = |hit: &Impact| g.s.active_ticks.saturating_sub(hit.when) as f64 + dt;
    for hit in d.impact.iter().chain(d.echo.iter()) {
        shock(m, hit, time(hit), hue);
    }
    if d.charge == 0 {
        return;
    }
    let fwd = supper::forward(g);
    let right = if fwd.1.abs() > 0.9999 {
        X
    } else {
        fwd.cross(Y).norm()
    };
    let up = right.cross(fwd);
    let heat = d.heat();
    let grow = smooth((d.charge as f64 + dt) / 5.);
    let snap = ((d.pulse as f64 - dt) / 5.).clamp(0., 1.);
    let prime = f64::from(d.primed());
    let heavy = f64::from(d.impact.as_ref().is_some_and(|h| h.heavy && time(h) < 5.));
    let kick = snap * snap * (0.055 + 0.045 * heavy);
    let lit = if d.recall > 0 {
        0xff76f9ff
    } else {
        tint(hue, 0xfffff2c1, prime * 0.79 + snap * 0.39)
    };
    let base = m.cam + fwd * (0.99 - kick) + right * 0.49 - up * (0.35 + kick * 0.29);
    let tip = base + fwd * (0.44 + 0.32 * grow) - right * 0.16 + up * (0.079 + 0.018 * power);
    let axis = (tip - base).norm();
    let unit = axis.cross(right).norm();
    let across = unit.cross(axis).norm();
    let [coil, lag] = Net::Writhe.draw(g.s.appearance).map(f64::from);
    let phase = t * (2.73 + 0.49 * coil) + lag * PI;
    let iris = if prime > 0. { Light } else { shell };
    let size = (0.79 + 0.26 * power) * (0.78 + 0.22 * grow);
    wrist(out, m, g, t, base, axis, up, size, snap, shell);
    // The ribs count the next bite, three pale bands before the slam.
    for j in 0..10 {
        let q = j as f64 / 9.;
        let stem = base.mix(tip, q);
        let r = (0.093 - 0.046 * q + 0.012 * (q * PI * 3.).sin()) * size;
        let u = polar(across, unit, phase * 0.53 + q * 4.6);
        let v = axis.cross(u);
        let material = if j % 2 == 1 && j / 2 < (d.streak as usize) {
            Light
        } else if j == 9 {
            iris
        } else if j % 3 == 1 {
            Plum
        } else {
            Deck
        };
        out.part(material, stem, u * r, v * r, axis * 0.058);
        for sign in [-1., 1.] {
            let nerve = polar(across, unit, phase + 4.7 * q) * sign;
            out.part(
                if j == 9 { Lamp } else { shell },
                stem + nerve * (r * 1.14),
                nerve * (0.34 * r),
                axis.cross(nerve) * (0.38 * r),
                axis * 0.051,
            );
        }
    }
    let grip = 0.066 + power * 0.135;
    let petals = 2 + stage.min(14) / 2;
    let flare = (0.58 + 0.36 * heat + 0.27 * prime - 0.45 * snap * snap) * grow;
    for i in 0..petals {
        let [length, bend] = Net::Dentition.series(g.s.appearance, i);
        let angle = TAU * i as f64 / petals as f64 + phase * 0.43;
        let radial = polar(across, unit, angle);
        let curl = polar(across, unit, angle + 0.29 * bend);
        let root = base.mix(tip, 0.36) + radial * 0.045;
        let knuckle = base.mix(tip, 0.69) + radial * grip * (1.13 + 0.33 * flare);
        let lip = tip + curl * grip * (0.42 + flare) + axis * (0.049 + 0.059 * length);
        let fang = tip + curl * grip * (0.12 + 0.78 * flare) + axis * (0.17 + 0.059 * length);
        let elbow = root.mix(knuckle, 0.57) + curl * (0.036 * size);
        rod(out, Plum, root, elbow, 0.039 * size);
        rod(
            out,
            if i % 2 == 0 { Rose } else { Deck },
            elbow,
            knuckle,
            0.034 * size,
        );
        rod(out, shell, knuckle, lip, 0.032 * size);
        rod(
            out,
            if prime > 0. { Light } else { Ice },
            lip,
            fang,
            0.022 * size,
        );
        if stage >= 4 {
            let claw = knuckle + axis * 0.104 - radial * (0.041 + 0.047 * power);
            rod(out, Ice, knuckle, claw, 0.019 * size);
            rod(
                out,
                Deck,
                knuckle + radial * 0.036,
                lip + curl * 0.039,
                0.025 * size,
            );
        }
        if stage >= 7 && i % 2 == 0 {
            let eye = knuckle - axis * 0.047;
            crate::nerve::bud(
                out,
                m,
                eye,
                i,
                t,
                0.207,
                if prime > 0. { Light } else { Lamp },
                false,
                0.,
            );
        }
    }
    if m.quads.len() + 162 > 3930 {
        return;
    }
    let afterimage = d
        .impact
        .as_ref()
        .filter(|h| time(h) < 4.0 && d.recall == 0 && (h.cells[0] - m.cam).norm().dot(fwd) > 0.93)
        .map(|h| h.cells[0]);
    let Some(target) = d.target.or(afterimage) else {
        if d.recall > 0 {
            let a = d.recall as f64 / 25.;
            let o = m.cam + fwd * 1.87;
            m.ring(o, right * 0.27, up * 0.27, 0.055, 24, 0x725ce6ec);
            m.arc(
                o,
                right * 0.27,
                up * 0.27,
                0.14,
                24,
                lit,
                -PI * 0.5,
                TAU * a,
            );
        }
        return;
    };
    let last = d
        .last
        .filter(|p| (*p - target).len() < 7.)
        .unwrap_or(target);
    let end = tip.mix(last.mix(target, dt) - fwd * 0.04, grow);
    let len = (end - tip).len();
    let strength = 1. + power * 0.69 + snap * 0.53;
    let bore = 0.072 * strength;
    m.strip(tip, end, bore, alpha(hue, 0.54));
    m.strip(tip, end, 0.022 * strength, 0xfffff7db);
    // The primary arc aims at the live crosshair. Additional lashes branch
    // to the last actual crater, so the spread follows the material.
    let landed = d
        .impact
        .as_ref()
        .filter(|h| time(h) < 4. && (h.cells[0] - end).len() < 15.);
    let count = landed.map_or(1, |h| h.cells.len().min(petals + 1));
    if m.quads.len() + 201 < 3930 && len > 1. {
        // Successive bands contract along the shot, in the direction of
        // travel. The muzzle stays out of the centre of the view.
        for j in 0..3 {
            let q = (t * 2.1 + j as f64 / 3.).fract();
            let o = tip.mix(end, q);
            let r = (0.065 + 0.081 * power + 0.054 * heavy) * (1. + q * len * 0.055);
            m.ring(
                o,
                right * r,
                up * r,
                0.13,
                12,
                alpha(lit, (PI * q).sin() * 0.84),
            );
        }
    }
    for k in 0..count {
        let [coil, wave] = Net::Tendril.series(g.s.appearance, k);
        let angle = phase * 0.43 + TAU * k as f64 / petals as f64;
        let radial = polar(across, unit, angle);
        let mut prev = tip + radial * grip * (0.12 + 0.78 * flare) + axis * 0.12;
        let dest = if let Some(hit) = landed
            && k > 0
        {
            let last = hit.cells.len() - 1;
            hit.cells[(k * last) / (count - 1)]
        } else {
            end
        };
        let steps = if count > 5 { 7 } else { 10 };
        for j in 1..=steps {
            let q = j as f64 / steps as f64;
            let dir = polar(
                right,
                up,
                angle + q * (3.8 + coil * 1.13) + q * (phase * 1.25).sin(),
            );
            let side = (PI * q).sin() * (0.11 + power * 0.029 * len.min(27.) + 0.12 * wave);
            let p = (tip + radial * grip * (0.12 + 0.78 * flare) + axis * 0.12).mix(dest, q)
                + dir * side;
            m.strip(prev, p, 0.029 + 0.016 * power, 0xee421443);
            m.strip(
                prev,
                p,
                0.013 + 0.007 * prime,
                if k % 3 == 0 { 0xfffffcdb } else { lit },
            );
            prev = p;
        }
    }
    let r = (0.28 + 0.48 * power) * (1. + snap * 0.42 + prime * 0.65);
    m.ring(end, right * r, up * r, 0.077, 18, alpha(lit, 0.89));
}
