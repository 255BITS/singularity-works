//! A full planet for the World Eater, with one receipt per accepted edit.
//! A beam leases a cell. On impact only the host can authorize its removal.
//! Only cargo reaching Pip at the other end of the stream counts as growth.
use crate::{
    economy::{Game, Input, Save, Sound},
    geometry::*,
    hunger::{Bite, FOOD, Hunger, Source, mineral},
    nets::{Net, hash},
    planet::{self, COUNT, atlas},
    quarry::{Aim, Change},
    strata::{Cell, Tile},
    supper, swarm,
};
use mod_api::ServerHost;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const FLIGHT: u64 = 56;
pub const LOCK: u64 = 6;
const PRICES: [u32; 3] = [2048, 8192, 16384];
const TRIGGERS: [u32; 3] = [4096, 16384, 32768];
// At most 32 cutters and one fully charged 2 x 44 jaw.
const MAX_BATCH: usize = 32 + 88;
const MASK: usize = COUNT / 64;
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Garden {
    pub active: bool,
    pub planted: bool,
    pub rank: u8,
    pub cut: u32,
    pub drilled: u32,
    pub eaten: u32,
    pub tick: u64,
    pub gone: Vec<u64>,
    // (launch tick, consecutive bite numbers, block addresses)
    pub stream: VecDeque<(u64, u32, Vec<u16>)>,
}
impl Garden {
    pub fn new() -> Self {
        Self {
            active: true,
            gone: vec![0; MASK],
            ..Self::default()
        }
    }
    pub fn empty(&self) -> bool {
        self.eaten as usize == COUNT
    }
    pub fn fleet(&self) -> usize {
        128 << self.rank
    }
    pub fn spent(&self) -> u32 {
        PRICES[..self.rank as usize].iter().sum()
    }
    pub fn next(&self) -> Option<(u32, u32)> {
        let i = self.rank as usize;
        PRICES.get(i).map(|&price| (TRIGGERS[i], price))
    }
    pub fn removed(&self, id: u16) -> bool {
        self.gone[id as usize / 64] & (1 << (id % 64)) != 0
    }
    pub fn valid(&self, s: &Save) -> bool {
        if self.rank > 3
            || self.tick > 1 << 52
            || self.cut > COUNT as u32
            || self.eaten > self.cut
            || self.drilled > self.cut
            || self.gone.len() != MASK
            || (!self.planted && (self.tick > 0 || self.cut > 0))
            || (self.active && (s.space.away || s.pit.away != 1))
            || (self.rank > 0 && self.eaten < TRIGGERS[self.rank as usize - 1])
            || self.gone.iter().map(|w| w.count_ones()).sum::<u32>() != self.cut
            || self.stream.len() > FLIGHT as usize
        {
            return false;
        }
        let mut seen = [0u64; MASK];
        let mut prev = 0;
        let mut key = 0;
        let mut total = 0;
        for (tick, first, ids) in &self.stream {
            if *tick <= prev
                || *tick > self.tick
                || self.tick - *tick >= FLIGHT
                || *first <= key
                || *first > 10_100_000
                || ids.is_empty()
                || ids.len() > MAX_BATCH
            {
                return false;
            }
            prev = *tick;
            key = first + ids.len() as u32 - 1;
            total += ids.len() as u32;
            for &i in ids {
                let b = &mut seen[i as usize / 64];
                if !self.removed(i) || *b & (1 << (i % 64)) != 0 {
                    return false;
                }
                *b |= 1 << (i % 64);
            }
        }
        self.eaten + total == self.cut
    }
}

pub struct Volley {
    pub first: usize,
    pub targets: Vec<u16>,
    pub started: u64,
    pub called: bool,
}
#[derive(Default)]
pub struct Shift {
    planting: planet::Planting,
    pub samples: u8,
    pub ready: bool,
    pub age: u32,
    pub dial: usize,
    pub notice: u16,
    pub end: u16,
    pub salute: Vec<crate::garden_view::Berth>,
    pub volleys: VecDeque<Volley>,
    pub upgrade: u16,
    pub prompt: u16,
    pub error: Option<String>,
    pub at_surface: bool,
    pub fired: bool,
    cursor: usize,
    frontier: Vec<u16>,
    pending: Vec<bool>,
    exposed: Vec<bool>,
    next_slot: usize,
}
fn eligible(g: &Garden, feet: [f64; 3], id: u16) -> bool {
    let p = atlas().get(id).pos;
    !g.removed(id)
        && (swarm::safe(feet, p) || (feet[1] - p[1] as f64) > 3.5 || p[1] as f64 >= feet[1] - 0.02)
}

impl Shift {
    fn open(&mut self, id: u16) {
        if !self.exposed[id as usize] {
            self.frontier.push(id);
            self.exposed[id as usize] = true;
        }
    }
    fn prepare(&mut self, g: &Garden) {
        self.pending = vec![false; COUNT];
        self.exposed = vec![false; COUNT];
        self.frontier.clear();
        let map = atlas();
        for id in 0..=u16::MAX {
            if !g.removed(id)
                && planet::DELTAS.iter().any(|&delta| {
                    let pos = planet::offset(map.get(id).pos, delta);
                    map.id(pos).is_none_or(|j| g.removed(j))
                })
            {
                self.open(id)
            }
        }
        self.ready = true;
    }
    fn cut(&mut self, g: &mut Garden, id: u16, feet: [f64; 3], edit: &mut Change<'_>) -> bool {
        if !eligible(g, feet, id) {
            return false;
        }
        let map = atlas();
        let site = map.get(id);
        if !edit(site.pos, site.tile, Tile::Air) {
            return false;
        }
        g.gone[id as usize / 64] |= 1 << (id % 64);
        g.cut += 1;
        for next in map.neighbors(id) {
            if !g.removed(next) {
                self.open(next)
            }
        }
        true
    }
    fn plan(
        &mut self,
        g: &Garden,
        feet: [f64; 3],
        look: V,
        focus: Option<V>,
        wish: Tile,
        call: Option<(V, u64)>,
    ) {
        if g.cut as usize == COUNT {
            return;
        }
        let map = atlas();
        // One shot for each pilot per 32 ticks. New broods add more pilots.
        let want = g.fleet() / 32;
        let mut targets = Vec::with_capacity(want);
        let mut marks = Vec::with_capacity(want * 4);
        let eye = V::from(feet) + Y * 1.62;
        let right = if look.1.abs() > 0.9999 {
            X
        } else {
            look.cross(Y).norm()
        };
        let up = right.cross(look);
        // Fan rays across the actual view. The low discrepancy sequence
        // moves between ticks, so no cell is tied to a repeated stencil.
        let k = g.tick.wrapping_mul(0x9e3779b9);
        for j in 0..(want * 4 + 16) {
            let a = (k + j as u64 * 0x9e3779b9) as u32 as f64 / 4294967296.0;
            let b =
                ((g.tick as u32).wrapping_mul(47) + j as u32).reverse_bits() as f64 / 4294967296.0;
            let x = (a * 2. - 1.) * 0.93;
            let y = (b * 2. - 1.) * 0.53;
            // A charged bite invites the next waves into the open seam.
            // Trace half the rays around it. No bypass of the actual
            // surface, pending work, closest hit or footing checks.
            let dir = if let Some((at, key)) = call
                && j % 2 == 0
            {
                let [u, v] = Net::Grip.series(key ^ g.tick, j);
                let radius = ((at - eye).len() * 0.15).clamp(1.2, 7.5);
                (at - eye + (right * u + up * v) * radius).norm()
            } else {
                (look + right * x + up * y).norm()
            };
            let Some(i) = map.trace(eye, dir, &g.gone) else {
                continue;
            };
            if self.pending[i as usize] || !eligible(g, feet, i) {
                continue;
            }
            let s = map.get(i);
            let center = (x * x + y * y) * 16.;
            let dist = if let Some((at, _)) = call {
                (s.at() - at).len() * 1.94
            } else {
                focus.map_or(0., |o| (s.at() - o).len() * 0.82)
            };
            let context = if s.tile == wish {
                3
            } else if s.tile.ore().is_some() {
                2
            } else if s.pos[1] < planet::ORIGIN[1] {
                1
            } else {
                0
            };
            let seek = Net::Prospector.strength(context, hash((g.tick / 8) ^ i as u64));
            let score = (center + dist - seek * 9. + (s.at() - eye).len() * 0.035) * 100.;
            marks.push((score as i32, i));
        }
        marks.sort_unstable();
        for (_, id) in marks {
            if !self.pending[id as usize] {
                self.pending[id as usize] = true;
                targets.push(id);
                if targets.len() == want {
                    break;
                }
            }
        }
        // A player can turn around, enter a borehole or be left with a
        // single pixel of land. Keep the rest of the workforce useful.
        if targets.len() < want && !self.frontier.is_empty() {
            let n = self.frontier.len();
            let start = (hash(g.tick) as usize % n + self.cursor) % n;
            for j in 0..n {
                let i = self.frontier[(start + j) % n];
                if !self.pending[i as usize] && eligible(g, feet, i) {
                    targets.push(i);
                    self.pending[i as usize] = true;
                    if targets.len() == want {
                        break;
                    }
                }
            }
            self.cursor = (start + want) % n;
        }
        if !targets.is_empty() {
            self.volleys.push_back(Volley {
                first: self.next_slot,
                called: call.is_some(),
                started: g.tick,
                targets,
            });
            self.next_slot = (self.next_slot + want) % g.fleet();
        }
    }
}

impl Shift {
    /// A warmed-up bore takes the center first, then chips adjacent
    /// exposed blocks across the vein. A stale center invalidates the cut.
    fn bore(
        &mut self,
        g: &mut Garden,
        feet: [f64; 3],
        hit: Aim,
        budget: usize,
        ids: &mut Vec<u16>,
        edit: &mut Change<'_>,
    ) {
        let map = atlas();
        let Some(first) = map.id(hit.at) else { return };
        if !self.cut(g, first, feet, edit) {
            return;
        }
        ids.push(first);
        let [curl, bias] = Net::Tendril.draw(hash(g.tick ^ 0x58a13));
        let normal = V::from(hit.face.map(f64::from));
        let axis = if normal.1.abs() > 0.5 { X } else { Y };
        let across = axis.cross(normal);
        let source = map.get(first);
        let mut options = Vec::with_capacity(256);
        for d in 0..=5 {
            for x in -5..=5 {
                for y in -5..=5 {
                    if d * 2 + x * x + y * y > 27 {
                        continue;
                    }
                    let offset = (axis * x as f64 + across * y as f64 - normal * d as f64)
                        .arr()
                        .map(|v| v as i32);
                    let Some(i) = map.id(planet::offset(hit.at, offset)) else {
                        continue;
                    };
                    if g.removed(i) {
                        continue;
                    }
                    let grade = if map.get(i).tile == source.tile { 6 } else { 0 };
                    let skew = (3. * (x as f32 * curl + y as f32 * bias)).round() as i32;
                    options.push(((x * x + y * y) * 7 + d * 17 + skew - grade, i));
                }
            }
        }
        options.sort_unstable();
        for (_, i) in options {
            if ids.len() >= budget {
                break;
            }
            if self.exposed[i as usize] && self.cut(g, i, feet, edit) {
                ids.push(i)
            }
        }
        g.drilled += ids.len() as u32;
    }
    pub fn landing(&self, g: &Garden) -> Option<Cell> {
        let map = atlas();
        let mut best = i32::MAX;
        let mut target = None;
        // Pick a front-facing overlook, then walk upwards to clear sky.
        for &i in &self.frontier {
            if g.removed(i) {
                continue;
            }
            let [x, y, z] = map.get(i).pos;
            let cost =
                (x - planet::ORIGIN[0]).abs() * 2 + (z - planet::ORIGIN[2] + 12).abs() * 2 - 3 * y;
            if cost < best {
                best = cost;
                target = Some([x, y, z]);
            }
        }
        target
    }
}

impl Hunger {
    pub fn on_planet(&self) -> bool {
        self.garden.as_ref().is_some_and(|g| g.active)
    }
    pub fn allow_planet(&self) -> bool {
        self.bought == 10 && self.garden.as_ref().is_none_or(|g| !g.empty())
    }
}

impl Game {
    pub fn gardening(&self) -> bool {
        self.hunger.as_ref().is_some_and(Hunger::on_planet)
    }

    pub fn grow_fleet(&mut self) {
        let h = self.hunger.as_mut().unwrap();
        let garden = h.garden.as_mut().unwrap();
        self.tools.garden.notice = 80;
        if let Some((required, price)) = garden.next()
            && garden.eaten >= required
            && h.credits >= price
        {
            h.credits -= price;
            garden.rank += 1;
            self.tools.garden.upgrade = 60;
            self.tools.garden.notice = 0;
            self.delight(2);
            self.sound = Sound::Buy;
        } else {
            self.sound = Sound::Hint
        }
    }
    fn planet_digest(&mut self) {
        let garden = self.hunger.as_mut().unwrap().garden.as_mut().unwrap();
        garden.tick += 1;
        let Some((_, first, ids)) = garden.stream.pop_front_if(|w| garden.tick - w.0 >= FLIGHT)
        else {
            return;
        };
        let before = garden.eaten;
        for (j, id) in ids.into_iter().enumerate() {
            let site = atlas().get(id);
            self.swallow(Bite {
                kind: mineral(site.tile).expect("planet material"),
                source: Source::Planet,
                from: site.at().arr().map(|a| a as f32),
                life: 0,
                span: FLIGHT as u16,
                key: first + j as u32,
                stage: 3,
            });
        }
        let after = self.hunger.as_ref().unwrap().garden.as_ref().unwrap().eaten;
        if after == COUNT as u32 && before < after {
            self.tools.bore.stop();
            self.delight(3);
            self.sound = Sound::Feast;
        } else if before.max(1).ilog2() != after.ilog2() && after >= 256 {
            self.tools.garden.notice = 68;
        }
    }
    pub fn reap(&mut self, held: bool, edit: &mut Change<'_>) {
        self.planet_digest();
        let look = supper::forward(self);
        let eye = V::from(self.pos) + Y * 1.62;
        let h = self.hunger.as_mut().unwrap();
        let garden = h.garden.as_mut().unwrap();
        let shift = &mut self.tools.garden;
        if !shift.ready {
            shift.prepare(garden)
        }
        shift.notice = shift.notice.saturating_sub(1);
        shift.upgrade = shift.upgrade.saturating_sub(1);
        shift.prompt = shift.prompt.saturating_sub(1);
        if garden.empty() {
            self.tools.bore.stop();
            if shift.end == 0 {
                shift.salute = crate::garden_view::assemble(garden);
            }
            shift.end = shift.end.saturating_add(1);
            if shift.end == 64 {
                self.sound = Sound::Heart
            }
            if shift.end == 142 {
                self.sound = Sound::Win
            }
            return;
        }
        let d = &mut self.tools.bore;
        d.wait = d.wait.saturating_sub(1);
        d.pulse = d.pulse.saturating_sub(1);
        let map = atlas();
        let exact = self
            .tools
            .aim
            .filter(|a| map.id(a.at).is_some_and(|id| !garden.removed(id)));
        let aim = if held && !h.busy {
            exact.or_else(|| rim(garden, self.pos, eye, look, d.charge))
        } else {
            exact
        };
        let hit = aim
            .map(|a| V::from(crate::strata::center(a.at)) + V::from(a.face.map(f64::from)) * 0.505);
        let mut removed = Vec::with_capacity(MAX_BATCH);
        if held && !h.busy {
            d.charge = d.charge.saturating_add(1);
            d.last = d.target;
            d.target = hit;
            if d.charge == 1 {
                self.sound = Sound::Charge;
            }
            if let Some(a) = aim
                && d.charge >= 3
                && d.wait == 0
            {
                let budget = d.bite(crate::drill::planet_width(garden.rank));
                shift.bore(garden, self.pos, a, budget, &mut removed, edit);
                if !removed.is_empty() {
                    let key = crate::haul::fracture_key(a.at);
                    let cells = removed.iter().map(|&id| map.get(id).at()).collect();
                    let cue = d.struck(self.s.active_ticks, key, cells);
                    d.wait = if garden.rank < 2 { 3 } else { 2 };
                    if cue == Sound::Rend || garden.tick % 6 < 2 {
                        self.sound = cue;
                        h.gesture = Some((cue, key));
                    }
                }
            }
        } else {
            d.stop()
        }
        if let Some(v) = shift
            .volleys
            .pop_front_if(|v| garden.tick - v.started >= LOCK)
        {
            for id in v.targets {
                shift.pending[id as usize] = false;
                if shift.cut(garden, id, self.pos, edit) {
                    removed.push(id);
                }
            }
        }
        if !removed.is_empty() {
            debug_assert!(removed.len() <= MAX_BATCH);
            let first = h.launched + 1;
            h.launched += removed.len() as u32;
            if self.sound == Sound::Quiet && garden.tick % 10 == 0 {
                self.sound = Sound::Break;
                h.gesture = Some((
                    self.sound,
                    crate::haul::fracture_key(map.get(removed[0]).pos),
                ));
            }
            garden.stream.push_back((garden.tick, first, removed));
        }
        if garden.tick % 12 == 0 {
            shift.frontier.retain(|&id| !garden.removed(id));
        }
        let focus = hit.or_else(|| map.trace(eye, look, &garden.gone).map(|i| map.get(i).at()));
        let call = d.call(self.s.active_ticks, eye, look);
        shift.plan(garden, self.pos, look, focus, FOOD[h.wish as usize].2, call);
    }
}

pub fn begin(g: &mut Game, host: &mut dyn ServerHost, slot: usize) {
    let h = g.hunger.as_mut().unwrap();
    h.close = false;
    h.return_slot = slot.min(8) as u8;
    h.garden.get_or_insert_with(Garden::new).active = true;
    g.tools.garden = Shift {
        dial: slot,
        ..Shift::default()
    };
    g.tools.bore.stop();
    g.tools.aim = None;
    planet::stand(host);
    g.sound = Sound::Warp;
}
fn home(g: &mut Game, host: &mut dyn ServerHost) {
    let h = g.hunger.as_mut().unwrap();
    h.garden.as_mut().unwrap().active = false;
    g.to_slot = Some(h.return_slot as usize);
    crate::cove::enter(host, true);
    g.tools.garden = Shift::default();
    g.tools.bore.stop();
    g.tools.aim = None;
    g.note_left = 0;
    g.sound = Sound::Warp;
}
pub fn step(g: &mut Game, host: &mut dyn ServerHost, input: Input) {
    if input.back {
        home(g, host);
        return;
    }
    let t = &mut g.tools.garden;
    if t.error.is_some() {
        return;
    }
    let delta = (input.slot + 9 - t.dial) % 9;
    t.dial = input.slot;
    t.age = t.age.saturating_add(1);
    if t.samples < 2 {
        t.age = t.age.min(6)
    }
    let here = planet::on_deck(g.pos);
    let on_surface = planet::above_world(g.pos);
    if !here && !on_surface && t.age > 1 {
        planet::stand(host);
        t.at_surface = false;
    }
    let h = g.hunger.as_mut().unwrap();
    let p = h.garden.as_mut().unwrap();
    if t.age == 1 || t.age == 4 {
        if let Err(reason) = planet::deck(host) {
            t.error = Some(reason);
            return;
        }
        if !p.planted {
            planet::stand(host)
        }
    }
    if !planet::ready() {
        return;
    }
    if !p.planted {
        match t.planting.step(host) {
            Ok(placed) => p.planted = placed,
            Err(message) => t.error = Some(message),
        }
        if !p.planted {
            return;
        }
    }
    if !t.ready {
        t.prepare(p);
        t.age = t.age.min(14);
        t.at_surface = on_surface;
        t.fired = input.down;
    }
    if !input.down {
        t.fired = false
    }
    if p.empty() && t.end > 100 && input.pressed && !t.fired {
        home(g, host);
        g.engineer();
        return;
    }
    if t.age > 3 && t.samples >= 2 && (delta == 1 || delta == 8) && !p.empty() {
        if delta == 1 {
            if on_surface {
                planet::stand(host);
                t.at_surface = false;
            } else if let Some(pos) = t.landing(p) {
                planet::land(host, pos);
                t.at_surface = true;
            }
            t.prompt = 52;
            g.tools.bore.stop();
            g.tools.aim = None;
            g.sound = Sound::Warp;
            return;
        } else {
            g.grow_fleet()
        }
    }
    g.digest_tick();
    // Give the client time to receive the whole planet and the player
    // a clear look at it before the first cuts. Returning mid-flight
    // keeps the shorter handover so the paused stream resumes promptly.
    let first_visit = g.hunger.as_ref().unwrap().garden.as_ref().unwrap().tick == 0;
    let grace = if first_visit { 52 } else { 34 };
    if g.tools.garden.age < grace || g.tools.garden.samples < 2 {
        return;
    }
    let held = input.down && !g.tools.garden.fired;
    g.reap(held, &mut |cell, from, to| {
        crate::island::change(host, cell, from, to)
    });
}

/// A long press opens the auger. Once a straight hole reaches space its
/// tendrils can take hold of the lip. Each candidate must be the *first*
/// occupied voxel on its own ray, still within the player's sight cone.
fn rim(g: &Garden, feet: [f64; 3], eye: V, look: V, charge: u16) -> Option<Aim> {
    let map = atlas();
    let right = if look.1.abs() > 0.99999 {
        X
    } else {
        look.cross(Y).norm()
    };
    let up = right.cross(look);
    let angle = Net::Tendril.draw(hash(g.tick / 10))[1] as f64 * 1.2;
    let spread =
        0.055 + (0.157 + 0.022 * g.rank as f64) * crate::worlds::smooth(charge as f64 / 25.);
    for j in 0..=45 {
        if j != 0 && charge < 6 {
            break;
        }
        let r = (j as f64 / 45.).sqrt() * spread;
        let dir = (look + polar(right, up, angle + 2.3999632297 * j as f64) * r).norm();
        let Some(id) = map.trace(eye, dir, &g.gone) else {
            continue;
        };
        if !eligible(g, feet, id) {
            continue;
        }
        let at = map.get(id).pos;
        let mut face = [0; 3];
        let mut entry = f64::NEG_INFINITY;
        let d = dir.arr();
        let a = eye.arr();
        for axis in 0..3 {
            if d[axis].abs() < 1e-8 {
                continue;
            }
            let edge = at[axis] + i32::from(d[axis] < 0.);
            let q = (edge as f64 - a[axis]) / d[axis];
            if q > entry {
                face = [0; 3];
                face[axis] = if d[axis] < 0. { 1 } else { -1 };
                entry = q;
            }
        }
        if entry > 0. {
            return Some(Aim { at, face });
        }
    }
    None
}
