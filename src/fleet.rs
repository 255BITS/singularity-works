//! A sortie has a real address, a collection of removed block indices and
//! a return journey. No credits or inventory are awarded by a timer.
use crate::{
    economy::{Game, Save, Sound, a, cash},
    nets::{Net, hash},
    quarry::{Change, Pit},
    strata::*,
};
use serde::{Deserialize, Serialize};

pub const DOCK: u8 = 0;
pub const OUT: u8 = 1;
pub const CUT: u8 = 2;
pub const BACK: u8 = 3;
pub const DROP: u8 = 4;
pub const ROUTES: [&str; 4] = ["Level", "Bore", "Vein", "Order"];
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Flight {
    pub stage: u8,
    pub at: Cell,
    pub from: Cell,
    pub ticks: u16,
    pub length: u16,
    pub mode: u8,
    pub loads: Vec<u32>,
}
impl Flight {
    pub fn valid(&self, q: &Pit) -> bool {
        self.stage <= DROP
            && self.mode < 4
            && self.ticks <= self.length
            && self.length < 250
            && (self.stage == DOCK
                || (index(self.at).is_some() && index(self.from).is_some() && self.length > 0))
            && self.loads.len() <= q.hold()
            && (self.stage >= CUT || self.loads.is_empty())
            && self.loads.iter().enumerate().all(|(n, &i)| {
                (i as usize) < SIZE
                    && q.gone(i as usize)
                    && !map()[i as usize].protected()
                    && !self.loads[..n].contains(&i)
            })
    }
    pub fn moving(&self) -> bool {
        self.stage == OUT || self.stage == CUT
    }
    pub(crate) fn set(&mut self, stage: u8, length: u16) {
        self.stage = stage;
        self.ticks = 0;
        self.length = length;
    }
    pub fn fraction(&self, delta: f64) -> f64 {
        ((self.ticks as f64 + delta) / f64::from(self.length.max(1))).clamp(0., 1.)
    }
}
impl Save {
    pub fn machines(&self) -> usize {
        self.drones.max(u8::from(self.below.marked(2))) as usize
    }
    pub fn trip_ticks(&self, base: u16) -> u16 {
        let mut n = base.div_ceil(1 << self.rig.levels[1]);
        if self.choices[3] == 2 {
            n = (n * 3).div_ceil(4);
        }
        if self.below.marked(2) {
            n = n.div_ceil(4);
        }
        if self.active(3) {
            n = n.div_ceil(2);
        }
        n.max(3)
    }
}
impl Pit {
    // A roof, even a single player-placed lamp, protects the whole column.
    // Never look through a platform or shoot through the next layer.
    pub fn surface_at(&self, x: i32, z: i32) -> Option<Cell> {
        let i = index([x, HIGH, z])?;
        for j in (0..=(HIGH - LOW) as usize).map(|d| i - d) {
            let k = self.tile(j);
            if k == Tile::Air {
                continue;
            }
            if k.protected() || self.builds.contains_key(&(j as u32)) {
                return None;
            }
            return Some(cell(j));
        }
        None
    }
    pub(crate) fn clear(&self, x: i32, z: i32, feet: [f64; 3]) -> bool {
        let by_player =
            (feet[0] - x as f64 - 0.5).abs() < 1.34 && (feet[2] - z as f64 - 0.5).abs() < 1.34;
        !by_player
            && !self
                .fleet
                .iter()
                .any(|d| d.moving() && d.at[0] == x && d.at[2] == z)
    }
    fn columns(&self, feet: [f64; 3], walls: Option<&[u8]>) -> Vec<Cell> {
        let [x, z] = self.focus();
        let mut options = Vec::with_capacity(25);
        for i in x - 2..=x + 2 {
            for j in z - 2..=z + 2 {
                if walls.is_none_or(|cover| !crate::hunger::roof(cover, i, j))
                    && self.clear(i, j, feet)
                    && let Some(p) = self.surface_at(i, j)
                {
                    options.push(p);
                }
            }
        }
        options
    }
    fn new_field(&self, feet: [f64; 3], walls: Option<&[u8]>) -> Option<[i32; 2]> {
        // Stay on this terrace until the active field is empty. Find
        // the closest remaining column, including islands of missed ore.
        let [x, z] = self.focus();
        let mut best = i32::MAX;
        let mut focus = None;
        for i in -20..=20 {
            for j in -46..=-15 {
                let r = (x - i) * (x - i) + (z - j) * (z - j);
                if r < best
                    && walls.is_none_or(|cover| !crate::hunger::roof(cover, i, j))
                    && self.clear(i, j, feet)
                    && self.surface_at(i, j).is_some()
                {
                    best = r;
                    focus = Some([i, j]);
                }
            }
        }
        focus
    }
}
impl Game {
    fn target(&mut self, id: usize, f: &mut Flight) -> bool {
        self.target_using(id, f, |evidence, key| {
            Net::Prospector.condition(evidence, key)
        })
    }
    fn target_using(
        &mut self,
        id: usize,
        f: &mut Flight,
        route: impl FnOnce(usize, u64) -> f32,
    ) -> bool {
        let s = &mut self.s;
        let pit = &mut s.pit;
        let walls = self.hunger.as_ref().map(|h| h.walls.as_slice());
        let mut options = pit.columns(self.pos, walls);
        if options.is_empty()
            && pit.marker.is_none()
            && f.loads.is_empty()
            && !pit.fleet.iter().any(|f| f.moving())
            && let Some(next) = pit.new_field(self.pos, walls)
        {
            pit.field = next;
            options = pit.columns(self.pos, walls);
        }
        let Some(top) = options.iter().map(|p| p[1]).max() else {
            return false;
        };
        let hunger = self.hunger.is_some();
        let [x, z] = pit.focus();
        let goal = if s.tier > 0
            && s.cargo[s.job_kind as usize] < (s.job_load as u64) << (3 * s.tier.min(9))
        {
            s.job_kind
        } else {
            s.wants
        };
        let wanted = |p: Cell| {
            if let Some(h) = &self.hunger {
                crate::hunger::FOOD[h.wish as usize].2 == natural(p)
            } else {
                natural(p).ore().is_some_and(|(k, _)| k == goal as usize)
            }
        };
        let rich = |p: Cell| {
            natural(p).ore().is_some()
                || natural(p) == Tile::Gold
                || hunger && matches!(natural(p), Tile::Coal | Tile::Glow)
        };
        options.retain(|&p| p[1] >= top - 2 || hunger && p[1] >= top - 6 && (rich(p) || wanted(p)));
        if s.work == 0 && self.first_flight && options.iter().any(|&p| rich(p)) {
            options.retain(|&p| rich(p));
        }
        let evidence = if options.iter().any(|&p| wanted(p)) {
            3
        } else if options.iter().any(|&p| rich(p)) {
            2
        } else if !f.loads.is_empty() || top <= 95 {
            1
        } else {
            0
        };
        let key =
            hash(s.appearance ^ ((id as u64 + 1) << 36) ^ pit.cut as u64 ^ s.work.rotate_left(23));
        let direction = route(evidence, key);
        let mode = crate::nets::group(direction);
        // Use the continuous position within the predicted cluster to
        // vary how far the cutter will travel for a high-value surface.
        let offset = (direction - (mode as f32 * 0.6 - 0.9)).clamp(-0.2, 0.2);
        let penalty = if hunger {
            (5. + offset * 14.).round() as i32
        } else {
            6
        };
        f.mode = mode as u8;
        let [u, _, v] = if f.loads.is_empty() { [x, 0, z] } else { f.at };
        let p = options
            .into_iter()
            .max_by_key(|&p| {
                let gain = match mode {
                    0 => 35 * (p[1] - top),
                    1 => 8 * (top - p[1]),
                    2 => {
                        if rich(p) {
                            65
                        } else {
                            9 * (p[1] - top)
                        }
                    }
                    _ => {
                        if wanted(p) {
                            90
                        } else if rich(p) {
                            22
                        } else {
                            10 * (p[1] - top)
                        }
                    }
                };
                let d = (p[0] - u).abs() + (p[2] - v).abs();
                gain - d * penalty + (hash(key ^ index(p).unwrap() as u64) % 11) as i32
            })
            .unwrap();
        f.from = if f.loads.is_empty() { p } else { f.at };
        f.at = p;
        true
    }
    pub fn operate_fleet(&mut self, change: &mut Change<'_>) {
        if self.hunger.is_some() {
            self.swarm_tick(change);
            return;
        }
        let count = self.s.machines();
        let n = self.s.pit.fleet.len();
        if count == 0 && n == 0 {
            return;
        }
        let len = count.max(n);
        self.s.pit.fleet.resize_with(len, Default::default);
        let rush = self.hunger.as_ref().is_some_and(|h| h.boost(2));
        let cutting = self.s.trip_ticks(if rush { 7 } else { 13 });
        for i in 0..len {
            let mut f = std::mem::take(&mut self.s.pit.fleet[i]);
            let transit = |s: &Save, f: &Flight, live: bool| {
                if live {
                    let [bank, lift] = crate::haul::bank(i, f);
                    let cost =
                        29. + bank.abs() * 6. + lift * 3. + (f.at[2] + 15).abs() as f64 * 0.36;
                    s.trip_ticks((cost * if rush { 0.56 } else { 1. }).round() as u16)
                } else {
                    s.trip_ticks(38 + (i % 5) as u16 * 2)
                }
            };
            let leg = transit(&self.s, &f, self.hunger.is_some());
            let [x, z] = self.s.pit.focus();
            let in_field = (f.at[0] - x).abs() <= 2 && (f.at[2] - z).abs() <= 2;
            let active = i < count && !self.s.pit.paused && (!f.moving() || in_field);
            let recall = !active && f.moving();
            if recall {
                // A recall never makes an extra cut. An outbound drone
                // finishes its approach, a working drone comes straight back.
                if f.stage == CUT {
                    f.set(BACK, leg);
                }
            }
            if f.stage != DOCK {
                f.ticks += 1;
            }
            match f.stage {
                DOCK if active
                    && self.tools.rescan == 0
                    && (self.first_flight && self.s.work == 0
                        || self.s.active_ticks.wrapping_add(i as u64 * 7) % 13 == 0) =>
                {
                    if self.target(i, &mut f) {
                        f.set(OUT, transit(&self.s, &f, self.hunger.is_some()));
                        self.tools.striped = false;
                    } else if !self.s.pit.fleet.iter().any(|d| d.moving()) {
                        self.tools.striped = true;
                        // One survey for the whole crew, including when it has
                        // reached bedrock across the entire island.
                        self.tools.rescan = 40;
                    }
                }
                OUT if f.ticks >= f.length => {
                    if active {
                        f.set(CUT, cutting)
                    } else {
                        f.set(BACK, leg)
                    }
                }
                CUT if f.ticks >= f.length => {
                    let [x, _, z] = f.at;
                    let t = natural(f.at);
                    let pit = &mut self.s.pit;
                    let valid = self
                        .hunger
                        .as_ref()
                        .is_none_or(|h| !crate::hunger::roof(&h.walls, x, z))
                        && pit.clear(x, z, self.pos)
                        && pit.surface_at(x, z) == Some(f.at)
                        && !t.protected()
                        && pit.at(f.at) == t;
                    let took = valid && change(f.at, t, Tile::Air);
                    if took {
                        let j = index(f.at).unwrap();
                        pit.dig(j);
                        pit.cut += 1;
                        pit.gems += u32::from(t == Tile::Gold);
                        f.loads.push(j as u32);
                        self.tools.burst(f.at, t, true);
                        if pit.away > 0
                            && (self.pos[0] - x as f64).abs() < 11.
                            && (self.pos[2] - z as f64).abs() < 11.
                            && self.s.active_ticks % 4 == 0
                            && self.sound == Sound::Quiet
                        {
                            self.sound = Sound::Rotor;
                        }
                        // Passive cuts and trips share the periodic checkpoint.
                        // A normal save or quit still flushes the exact flight.
                    }
                    if took && f.loads.len() < self.s.pit.hold() && self.target(i, &mut f) {
                        f.set(CUT, cutting);
                    } else {
                        f.set(BACK, leg);
                    }
                }
                BACK if f.ticks >= f.length && !f.loads.is_empty() => {
                    f.set(DROP, self.s.trip_ticks(16));
                }
                DROP | BACK if f.ticks >= f.length => {
                    if !f.loads.is_empty() {
                        if self.hunger.as_ref().is_some_and(|h| !h.room(f.loads.len())) {
                            f.ticks = f.length - 1;
                            self.s.pit.fleet[i] = f;
                            continue;
                        }
                        self.land(i, &f.loads);
                    }
                    f = Flight::default();
                }
                _ => {}
            }
            self.s.pit.fleet[i] = f;
        }
        if count == 0 && self.s.pit.fleet.iter().all(|f| f.stage == DOCK) {
            self.s.pit.fleet.clear();
        }
    }
    pub(crate) fn land(&mut self, id: usize, loads: &[u32]) {
        let s = &mut self.s;
        s.work = s.work.saturating_add(1);
        if let Some(h) = self.hunger.as_mut() {
            for (n, &j) in loads.iter().enumerate() {
                let k = crate::hunger::mineral(map()[j as usize]).expect("edible terrain");
                h.send(
                    k,
                    crate::hunger::Source::Drone,
                    crate::haul::rack(crate::haul::bay(id), n),
                    n as u16 * 3,
                );
            }
            return;
        }
        self.tools.last = id as u8;
        self.tools.landed = 30;
        let loss = crate::below::levy(s.below.hunger);
        if loss > 0 && s.work % 5 != 0 && (s.work - s.work / 5) % loss == 0 {
            s.below.swallowed = s.below.swallowed.saturating_add(1);
            self.stolen = 14;
            self.tools.intercepted = id as u8;
            self.tools.delivery = format!("Pip took {} blocks", loads.len());
            if self.sound == Sound::Quiet
                && self.joy.left == 0
                && s.below.trip.is_none()
                && s.below.swallowed % 7 == 1
            {
                self.sound = Sound::Purr;
            }
            return;
        }
        let mut ore = 0u64;
        let mut waste = 0;
        let mut paid = 0;
        let mut traded = 0u64;
        let surge = s.rig.surge > 0;
        for &j in loads {
            let tile = map()[j as usize];
            if let Some((k, grade)) = tile.ore() {
                let add = s.drone_load()
                    << (grade - 1
                        + s.rig.levels[2]
                        + u8::from(surge)
                        + u8::from(s.tier >= 8 && k == s.wants as usize)
                        + u8::from(s.choices[0] == 2 && s.work % 3 == 0)
                        + u8::from(s.choices[4] == 2));
                s.cargo[k] = s.cargo[k].saturating_add(add);
                ore += add;
                if s.rig.route != 2 {
                    let keep = if s.rig.route == 1 {
                        0
                    } else {
                        s.portion() * 2
                            + if s.tier > 0 && k == s.job_kind as usize {
                                s.job_count()
                            } else {
                                0
                            }
                    };
                    let surplus = s.cargo[k].saturating_sub(keep).min(add);
                    s.cargo[k] -= surplus;
                    traded += surplus;
                    s.sold = s.sold.saturating_add(surplus);
                    paid += surplus as u128 * s.sale_price();
                }
            } else if tile == Tile::Gold {
                paid += 32 * s.unit() * s.output();
            } else {
                s.pit.deposit(tile);
                waste += 1;
                // The quarry pays for clearing overburden. It never turns
                // a shovelful of earth into the ore needed to fill an order.
                paid += (s.unit() * s.output()) << u8::from(s.choices[2] == 2);
            }
        }
        s.pay(paid);
        if surge {
            s.rig.surge -= 1;
        }
        let chip = s.work.is_power_of_two();
        if chip {
            self.tools.payout = 76;
            self.tools.earned_on = s.work;
        }
        self.tools.delivery = match (ore - traded, waste, paid) {
            (0, _, _) if traded > 0 => format!("Sold {}   +{}", a(traded), cash(paid)),
            (0, 0, _) => format!("Gold   +{}", cash(paid)),
            (_, _, 0) => format!("+{} ore", a(ore)),
            (0, _, _) => format!("{waste} spoil   +{}", cash(paid)),
            (kept, _, _) => format!("+{} ore   +{}", a(kept), cash(paid)),
        };
        self.tend();
        if surge {
            self.tools.delivery.insert_str(0, "x2   ");
        }
        if chip && self.sound == Sound::Quiet {
            self.sound = Sound::Coin;
        }
    }
}

/// Paired decisions use identical cells, wish, player, travel and tie-break
/// costs. Only the comparison branch ignores what this drone can see.
#[cfg(test)]
#[test]
fn prospecting_uses_the_target_and_terrain() {
    use crate::hunger::{AMETHYST, COAL, COPPER, DIAMOND, FOOD, GLOW, GOLD, Hunger, QUARTZ, STONE};
    let mut g = Game::new(Save::default());
    g.hunger = Some(Hunger::new());
    g.pos = crate::cove::HOME;
    g.s.pit.field = [2, -17];
    let mut offered = 0;
    let mut requested = [0; 2];
    let mut changed = 0;
    let mut modes = [0; 4];
    for n in 0..2400 {
        let wish = [COPPER, QUARTZ, AMETHYST, COAL, DIAMOND, GOLD, STONE, GLOW][(n / 5) % 8];
        g.hunger.as_mut().unwrap().wish = wish;
        let mut learned = Flight::default();
        let mut blind = Flight::default();
        let id = (n / 4) % 10;
        assert!(g.target(id, &mut learned));
        let mut seen = 0;
        assert!(g.target_using(id, &mut blind, |evidence, key| {
            seen = evidence;
            Net::Prospector.draw(key)[1]
        }));
        modes[learned.mode as usize] += 1;
        if seen == 3 {
            offered += 1;
            for (i, addr) in [learned.at, blind.at].into_iter().enumerate() {
                requested[i] += i32::from(natural(addr) == FOOD[wish as usize].2);
            }
        }
        changed += i32::from(learned.at != blind.at);
        let j = index(learned.at).unwrap();
        assert!(!g.s.pit.gone(j));
        g.s.pit.dig(j);
        g.s.pit.cut += 1;
        if n % 4 == 3 {
            g.s.work += 1;
        }
    }
    println!(
        "Prospector changed {changed}/2400 targets, orders filled {requested:?} of {offered} available, modes {modes:?}"
    );
    assert!(offered > 80 && changed > 400);
    assert!(requested[0] > requested[1] * 13 / 10);
    assert!(modes.into_iter().all(|v| v > 45));
}
