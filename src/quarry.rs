//! On-foot mining, construction and persistent excavation. The server's
//! change callback must accept an individual edit before it can yield anything.
use crate::{
    economy::{Game, Input, Scene, Sound, a, cash},
    fleet::Flight,
    strata::*,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn no_samples(mask: &u8) -> bool {
    *mask == 0
}

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Pit {
    pub visited: bool,
    pub away: u8,
    pub removed: Vec<u64>,
    pub builds: BTreeMap<u32, u8>,
    pub stock: [u16; 4],
    pub hand: u32,
    #[serde(default, skip_serializing_if = "no_samples")]
    pub samples: u8,
    pub cut: u32,
    pub gems: u32,
    #[serde(with = "crate::swarm::roster")]
    pub fleet: Vec<Flight>,
    pub paused: bool,
    pub marker: Option<[i32; 2]>,
    pub field: [i32; 2],
}
impl Pit {
    /// Four different minerals taken with a pick double every cargo bay.
    /// The discovery survives feeding, trading and installing the drone.
    pub fn hold(&self) -> usize {
        if self.samples == 15 { 8 } else { 4 }
    }
    pub fn missing(&self, k: usize) -> bool {
        self.samples & (1 << k) == 0
    }
    pub fn empty(&self) -> bool {
        self == &Self::default()
    }
    pub fn valid(&self, n: u8) -> bool {
        self.away <= 2
            && self.gems <= 8
            && self.samples < 16
            && self.samples.count_ones() <= self.hand
            && self.hand.saturating_add(self.cut) <= SIZE as u32
            && self.removed.len() <= WORDS
            && self.fleet.len() <= n.max(1) as usize
            && self.fleet.iter().all(|f| f.valid(self))
            && {
                // Each excavated address belongs to at most one rack.
                let mut seen = [0u64; WORDS];
                self.fleet.iter().flat_map(|f| &f.loads).all(|&id| {
                    let word = &mut seen[id as usize / 64];
                    let bit = 1 << (id % 64);
                    let first = *word & bit == 0;
                    *word |= bit;
                    first
                })
            }
            && self.builds.len() <= MAX_BUILD
            && self.builds.iter().all(|(&i, &k)| {
                (i as usize) < SIZE
                    && k < 4
                    && !reserved(cell(i as usize))
                    && (self.gone(i as usize) || map()[i as usize] == Tile::Air)
            })
            && self
                .marker
                .is_none_or(|[x, z]| index([x, LOW, z]).is_some())
            && (self.field == [0, 0] || index([self.field[0], LOW, self.field[1]]).is_some())
    }
    pub fn gone(&self, i: usize) -> bool {
        self.removed
            .get(i / 64)
            .is_some_and(|b| b & (1 << (i % 64)) != 0)
    }
    pub fn dig(&mut self, i: usize) {
        if self.removed.len() <= i / 64 {
            self.removed.resize(i / 64 + 1, 0);
        }
        self.removed[i / 64] |= 1 << (i % 64);
    }
    pub fn tile(&self, i: usize) -> Tile {
        if !self.builds.is_empty()
            && let Some(k) = self.builds.get(&(i as u32))
        {
            MATERIALS[*k as usize]
        } else if self.gone(i) {
            Tile::Air
        } else {
            map()[i]
        }
    }
    pub fn at(&self, p: Cell) -> Tile {
        index(p).map(|i| self.tile(i)).unwrap_or(Tile::Air)
    }
    pub fn deposit(&mut self, k: Tile) -> (usize, u16) {
        let (j, n) = k.stock();
        self.stock[j] = self.stock[j].saturating_add(n);
        (j, n)
    }
    pub fn focus(&self) -> [i32; 2] {
        self.marker.unwrap_or(if self.field == [0, 0] {
            BEGIN
        } else {
            self.field
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim {
    pub at: Cell,
    pub face: Cell,
}
impl Aim {
    pub fn adjacent(self) -> Cell {
        std::array::from_fn(|i| self.at[i] + self.face[i])
    }
    pub fn hit(h: mod_api::Hit) -> Self {
        let at = [h.block_x, h.block_y, h.block_z];
        let point = [h.x, h.y, h.z];
        let c = center(at);
        let mut j = 0;
        for k in 1..3 {
            if (point[k] - c[k]).abs() > (point[j] - c[j]).abs() {
                j = k;
            }
        }
        let mut face = [0; 3];
        face[j] = if point[j] > c[j] { 1 } else { -1 };
        Self { at, face }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Chips {
    pub at: Cell,
    pub tile: Tile,
    pub life: u8,
    pub machine: bool,
}
#[derive(Default)]
pub struct Tools {
    pub geology: crate::planet::Seeder,
    pub garden: crate::garden::Shift,
    pub survey: crate::swarm::Survey,
    pub bore: crate::drill::Drill,
    pub sample_time: u8,
    pub prize: u16,
    pub milestone: u32,
    pub payout: u16,
    pub earned_on: u64,
    pub live: bool,
    pub core_gap: u8,
    pub aim: Option<Aim>,
    pub yaw: f32,
    pub pitch: f32,
    pub struck: Option<Cell>,
    pub progress: u8,
    pub swing: u8,
    pub grace: u8,
    pub warp: Option<u8>,
    pub chips: Vec<Chips>,
    pub scan: u8,
    pub ping: Option<Cell>,
    pub pop: String,
    pub pop_color: u32,
    pub pop_left: u8,
    pub landed: u8,
    pub last: u8,
    pub intercepted: u8,
    pub delivery: String,
    pub striped: bool,
    pub rescan: u8,
    pub view: usize,
    pub lens_y: f64,
    pub last_y: f64,
    pub observed: [i32; 2],
}
impl Tools {
    pub fn update(&mut self) {
        self.sample_time = self.sample_time.saturating_sub(1);
        self.prize = self.prize.saturating_sub(1);
        self.payout = self.payout.saturating_sub(1);
        self.rescan = self.rescan.saturating_sub(1);
        self.core_gap = self.core_gap.saturating_sub(1);
        self.warp = None;
        self.grace = self.grace.saturating_sub(1);
        self.swing = self.swing.saturating_sub(1);
        self.pop_left = self.pop_left.saturating_sub(1);
        self.scan = self.scan.saturating_sub(1);
        self.landed = self.landed.saturating_sub(1);
        self.chips.retain_mut(|f| {
            f.life = f.life.saturating_sub(1);
            f.life > 0
        });
    }
    pub fn show(&mut self, line: impl Into<String>, c: u32) {
        self.pop = line.into();
        self.pop_color = c;
        self.pop_left = 35;
    }
    pub fn burst(&mut self, at: Cell, tile: Tile, machine: bool) {
        if self.chips.len() >= 12 {
            self.chips.remove(0);
        }
        self.chips.push(Chips {
            at,
            tile,
            life: 11,
            machine,
        });
    }
}
pub type Change<'a> = dyn FnMut(Cell, Tile, Tile) -> bool + 'a;
pub fn intersects(pos: [f64; 3], p: Cell) -> bool {
    let [x, y, z] = pos;
    let [a, b, c] = center(p);
    (x - a).abs() < 0.81 && (z - c).abs() < 0.81 && b + 0.5 > y + 0.002 && b - 0.5 < y + 1.81
}

impl Game {
    pub fn travel(&mut self, where_to: u8, warp: bool) {
        self.first_flight = false;
        let q = &mut self.s.pit;
        q.away = where_to;
        q.visited = true;
        self.tools.warp = warp.then_some(where_to);
        self.tools.grace = 9;
        self.tools.aim = None;
        self.tools.struck = None;
        self.tools.progress = 0;
        self.tools.pop_left = 0;
        self.tools.scan = 0;
        self.tools.view = 0;
        self.tools.lens_y = 0.;
        self.note_left = 0;
        self.thought = None;
        self.cooldown = 0;
        self.select(0);
        self.dirty = true;
        self.sound = Sound::Scan;
    }
    pub fn surface(&mut self, input: Input, change: &mut Change<'_>) -> bool {
        if self.scene != Scene::Normal {
            return false;
        }
        let [x, y, z] = input.pos;
        let away = self.s.pit.away > 0;
        if self.tools.grace == 0 {
            if away && (y < 79. || x.abs() > 28. || z < -54. || y > 123.) {
                self.travel(1, true);
                self.tools
                    .show("Safety line   /   Cargo secured", 0xff80fed0);
                return true;
            }
            if away && z > -10.15 {
                self.travel(0, false);
                return true;
            }
            if !away && z < -10.7 && y > 90. {
                self.travel(1, false);
                return true;
            }
        }
        if !away {
            return false;
        }
        let slot = input.slot.min(8);
        if self.s.pit.away == 2 {
            if self.tools.grace == 0
                && ((x - PLATFORM[0]).hypot(z - PLATFORM[2]) > 0.65
                    || (y - PLATFORM[1]).abs() > 1.6)
            {
                self.travel(1, false);
                return true;
            }
            if input.back {
                let first = self.first_flight;
                self.travel(0, true);
                if first {
                    self.select(7);
                }
                return true;
            }
            if slot != self.slot {
                let step = (9 + slot - self.slot) % 9;
                let views = if self.s.trip_ticks(38) >= 24 { 4 } else { 3 };
                let turn = if step > 4 { step + 12 - 9 } else { step };
                self.tools.view = (self.tools.view + turn) % views;
                self.slot = slot;
                self.sound = Sound::Scan;
            }
            if input.pressed {
                self.s.pit.paused = !self.s.pit.paused;
                self.sound = Sound::Scan;
                self.dirty = true;
            }
            self.track();
            return true;
        }
        if slot != self.slot {
            self.slot = slot;
            self.tools.progress = 0;
            self.tools.pop_left = 0;
            self.cooldown = 0;
            self.note_left = 0;
        }
        if input.back {
            if slot == 0 {
                self.travel(0, true);
            } else {
                self.select(0);
                self.tools.pop_left = 0;
                self.note_left = 0;
            }
            return true;
        }
        let active = (input.down || input.pressed) && !self.wait_for_release;
        if self.tools.struck != self.tools.aim.map(|hit| hit.at) || !active || slot != 0 {
            self.tools.progress = 0;
            self.tools.struck = None;
        }
        if !active || self.cooldown > 0 {
            return true;
        }
        match slot {
            0 => self.break_rock(change),
            1..=4 => self.construct(slot - 1, change, input.pressed),
            5 if input.pressed => self.locate(),
            6 if input.pressed => self.mark_cut(),
            7 if input.pressed && self.s.drones == 0 => self.buy_first(),
            7 if input.pressed => {
                self.s.pit.paused = !self.s.pit.paused;
                self.tools.show(
                    if self.s.pit.paused {
                        "Recalling fleet"
                    } else {
                        "Fleet released"
                    },
                    0xffffbc66,
                );
                self.dirty = true;
                self.sound = Sound::Scan;
            }
            8 if input.pressed => {
                if self.s.inventory() == 0 {
                    self.tools.show("No ore to sell", 0xfffdb96a);
                } else {
                    let total = self.s.sale();
                    self.sell();
                    self.note_left = 0;
                    self.tools
                        .show(format!("Sold   +{}", cash(total)), 0xffffda73);
                }
            }
            _ => {}
        }
        true
    }
    fn break_rock(&mut self, change: &mut Change<'_>) {
        let Some(hit) = self.tools.aim else { return };
        let Some(i) = index(hit.at) else { return };
        let tile = self.s.pit.tile(i);
        if tile.protected() {
            return;
        }
        self.tools.struck = Some(hit.at);
        self.tools.progress += 1;
        let n = self.s.pick_time(tile);
        if self.tools.swing == 0 {
            self.tools.swing = 6;
            self.sound = Sound::Chip;
        }
        if self.tools.progress < n {
            return;
        }
        self.tools.progress = 0;
        self.tools.struck = None;
        self.cooldown = 2;
        if !change(hit.at, tile, Tile::Air) {
            self.tools.show("Face moved   /   Aim again", 0xffffb17a);
            return;
        }
        self.tools.burst(hit.at, tile, false);
        self.tools.rescan = 0;
        self.dirty = true;
        self.sound = Sound::Break;
        let q = &mut self.s.pit;
        if let Some(j) = q.builds.remove(&(i as u32)) {
            q.stock[j as usize] = q.stock[j as usize].saturating_add(1);
            self.tools
                .show(format!("+1   {}", BARS[j as usize]), tile.color());
            return;
        }
        q.dig(i);
        q.hand += 1;
        let before = q.hand - 1;
        if let Some((k, grade)) = tile.ore() {
            if q.missing(k) {
                q.samples |= 1 << k;
                self.tools.sample_time = if q.samples == 15 { 128 } else { 70 };
            }
            // Search only connected blocks of the same mineral. Run every
            // extra face through the same authoritative change as the pick.
            let limit = self.s.capacity() as usize;
            let mut struck = vec![hit.at];
            let mut n = 0;
            while n < struck.len() && struck.len() < limit {
                let [x, y, z] = struck[n];
                n += 1;
                for p in [
                    [x, y, z - 1],
                    [x - 1, y, z],
                    [x + 1, y, z],
                    [x, y - 1, z],
                    [x, y + 1, z],
                    [x, y, z + 1],
                ] {
                    if self.s.pit.at(p) != tile || !change(p, tile, Tile::Air) {
                        continue;
                    }
                    self.s.pit.dig(index(p).unwrap());
                    self.s.pit.hand += 1;
                    self.tools.burst(p, tile, false);
                    struck.push(p);
                    if struck.len() == limit {
                        break;
                    }
                }
            }
            let mut total = 0;
            for _ in &struck {
                self.s.ore = k as u8;
                self.s.grade = grade;
                self.mine(false);
                total += self.last_yield;
            }
            self.sound = Sound::Gem;
            let seam = if struck.len() > 1 {
                format!("   x{} seam", struck.len())
            } else {
                String::new()
            };
            self.tools.show(
                format!("+{}   {}{seam}", a(total), tile.label()),
                tile.color(),
            );
            self.cooldown = 2;
        } else if tile == Tile::Gold {
            q.gems += 1;
            let n = q.gems;
            let bonus = 32 * self.s.unit();
            self.s.pay(bonus);
            self.tools
                .show(format!("Gold {n}/8   +{}", cash(bonus)), tile.color());
            self.sound = Sound::Charge;
        } else {
            let (j, n) = q.deposit(tile);
            self.tools
                .show(format!("+{n}   {}", BARS[j]), MATERIALS[j].color());
        }
        let hand = self.s.pit.hand;
        let surge = if tile.ore().is_some() {
            self.energize((hand - before) as u8)
        } else if tile == Tile::Gold {
            self.energize(8)
        } else {
            0
        };
        if surge > 0 {
            self.tools
                .pop
                .push_str(&format!("   /   +{surge} fleet charge"));
        }
        if hand >= 8
            && (before < 8
                || self
                    .tools
                    .ping
                    .is_none_or(|p| self.s.pit.at(p) == Tile::Air)
                || self.tools.scan == 0)
        {
            let previous = (self.tools.pop.clone(), self.tools.pop_color, self.sound);
            self.locate();
            self.tools.show(previous.0, previous.1);
            self.sound = previous.2;
        }
        if let Some(n) = ((before + 1)..=hand).find(|n| *n >= 4 && n.is_power_of_two()) {
            self.tools.milestone = n;
            self.tools.prize = 76;
            self.sound = if n == 16 { Sound::Grow } else { Sound::Right };
        }
        if self.tools.sample_time == 128 {
            self.sound = Sound::Grow;
            self.delight(1);
        }
    }
    fn construct(&mut self, k: usize, change: &mut Change<'_>, pressed: bool) {
        let Some(hit) = self.tools.aim else {
            return;
        };
        let p = hit.adjacent();
        let Some(i) = index(p) else {
            if pressed {
                self.tools.show("Edge of build area", 0xffffba73);
            }
            return;
        };
        let q = &mut self.s.pit;
        if q.stock[k] == 0 {
            if pressed {
                self.tools.show(
                    [
                        "Mine stone or soil",
                        "Cut bluewood",
                        "Find coal or glowcaps",
                        "Find white calcite",
                    ][k],
                    0xffffbc6c,
                );
            }
            return;
        }
        if q.builds.len() >= MAX_BUILD {
            self.tools
                .show("Build limit   /   Reclaim a block", 0xffffbd5f);
            return;
        }
        if q.at(hit.at) == Tile::Air
            || q.tile(i) != Tile::Air
            || reserved(p)
            || intersects(self.pos, p)
        {
            if pressed {
                self.tools.show("Leave this space clear", 0xffffbc6c);
            }
            return;
        }
        if change(p, Tile::Air, MATERIALS[k]) {
            q.builds.insert(i as u32, k as u8);
            q.stock[k] -= 1;
            self.sound = Sound::Place;
            self.tools.swing = 5;
            self.cooldown = 6;
            self.dirty = true;
        }
    }
    fn locate(&mut self) {
        let [x, y, z] = self.pos.map(|v| v.floor() as i32);
        // An explicit scan can find the last mineral anywhere in the pit.
        // Mine feedback uses a cheaper short-range pass on nearby blocks.
        if self.slot == 5 && self.s.pit.samples != 15 {
            let q = &self.s.pit;
            if let Some(p) = map()
                .iter()
                .enumerate()
                .filter_map(|(i, t)| {
                    let (k, _) = t.ore()?;
                    (q.missing(k) && !q.gone(i)).then(|| cell(i))
                })
                .min_by_key(|&[a, b, c]| (x - a).pow(2) + (y - b).pow(2) + (z - c).pow(2))
            {
                self.tools.ping = Some(p);
                self.tools.scan = 255;
                self.sound = Sound::Scan;
                let t = q.at(p);
                self.tools.show(
                    format!("New sample   /   {}   /   LT for pick", t.label()),
                    t.color(),
                );
                return;
            }
        }
        let mut best = 99999;
        let mut goal = None;
        for a in -9..=9 {
            for b in -10..=6 {
                for c in -9..=9 {
                    let p = [x + a, y + b, z + c];
                    let r = a * a + b * b + c * c;
                    if r > 108 {
                        continue;
                    }
                    let tile = self.s.pit.at(p);
                    let rank = if tile == Tile::Gold {
                        0
                    } else if let Some((k, _)) = tile.ore() {
                        if self.s.pit.missing(k) {
                            10
                        } else if self.s.tier > 0
                            && self.s.job_kind as usize == k
                            && !self.s.job_ok()
                        {
                            30
                        } else if k == self.s.wants as usize {
                            54
                        } else {
                            94
                        }
                    } else {
                        continue;
                    };
                    if r + rank < best {
                        best = r + rank;
                        goal = Some(p);
                    }
                }
            }
        }
        self.tools.ping = goal;
        self.tools.scan = 160;
        self.sound = Sound::Scan;
        if let Some(p) = goal {
            let t = self.s.pit.at(p);
            self.tools.show(
                format!("Tracked   {}   /   LT for pick", t.label()),
                t.color(),
            );
        } else {
            self.tools.show("No veins nearby", 0xffd4e8f4);
        }
    }
    fn mark_cut(&mut self) {
        self.s.pit.paused = false;
        if let Some(hit) = self.tools.aim
            && index(hit.at).is_some()
            && !self.s.pit.at(hit.at).protected()
        {
            let [x, _, z] = hit.at;
            self.s.pit.marker = Some([x, z]);
            self.tools.show(
                if self.s.machines() > 0 {
                    "Fleet assigned   /   5 x 5 cut"
                } else {
                    "5 x 5 marked   /   Buy a drone"
                },
                0xffffcc60,
            );
        } else {
            self.s.pit.marker = None;
            self.tools.show("Automatic strip mining", 0xff8dffdc);
        }
        self.tools.striped = false;
        self.tools.rescan = 0;
        self.dirty = true;
        self.sound = Sound::Scan;
    }
}
impl Game {
    pub fn faces_core(&self) -> bool {
        if self.tools.aim.is_some_and(|h| h.at == [0, 97, 0]) {
            return true;
        }
        // Keep the renewable block comfortable on an analogue stick. The
        // free mine always requires an exact hit on a real face.
        let [x, y, z] = self.pos;
        let dx = 0.5 - x;
        let dz = 0.5 - z;
        let dy = 97.5 - y - 1.62;
        let d = (dx * dx + dy * dy + dz * dz).sqrt();
        let (sy, cy) = f64::from(self.tools.yaw).to_radians().sin_cos();
        let (sp, cp) = f64::from(self.tools.pitch).to_radians().sin_cos();
        d <= 6. && ((dz * cy - dx * sy) * cp - dy * sp) > 0.88 * d
    }
}
