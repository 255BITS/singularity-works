//! The Last Block. Invest one, get two. The next seed is exactly as
//! expensive as the entire sky that preceded it. There are no float balances.
use crate::{
    economy::{Game, Input, Save, Scene, Sound},
    nets::{Net, hash},
    quarry::Change,
    strata::Tile,
    worlds::{self, LAYERS, NAMES, ORIGIN, SEED, TIERS, TOTAL},
};
use serde::{Deserialize, Serialize};

pub const OUT: u8 = 0;
pub const MINE: u8 = 1;
pub const RETURN: u8 = 2;
pub const CHOICE: [&str; 4] = ["Rush", "Trade", "Rescue", "Smile"];
pub const COLORS: [u32; 4] = [0xff76dbff, 0xffffcb56, 0xff79f1ac, 0xffff8fb0];
pub const RELICS: [&str; LAYERS] = [
    "a fossil",
    "a queen bee",
    "the last whale",
    "a wedding ring",
    "a radio song",
    "a twin sunrise",
    "a lost dog",
    "a library",
    "the word NO",
];
pub const END_TICK: u16 = 140;
pub const GATE: u16 = 102;
const REVEAL: u16 = 45;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Haul {
    pub order: Vec<u16>,
    pub phase: u8,
    pub tick: u16,
    pub cut: u16,
    pub lane: u8,
    pub linked: bool,
    pub thrust: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotors: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub suction: u8,
    // Prefix lengths before the last five simulation updates. A fast
    // jaw can clear several mining steps at once. Cargo still lifts at
    // its own speed, including across a mid-haul save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifts: Option<[u16; 5]>,
}
fn is_zero(n: &u8) -> bool {
    *n == 0
}
impl Haul {
    fn advance_lifts(&mut self) {
        let n = self.order.len() as u16;
        let span = self.phase_span(MINE);
        let tick = self.tick + if self.phase == RETURN { span } else { 0 };
        let recent = self.lifts.get_or_insert_with(|| {
            std::array::from_fn(|i| tick.saturating_sub(i as u16 + 1).min(span) * n / span)
        });
        recent.rotate_right(1);
        recent[0] = self.cut;
    }
    pub fn lift_age(&self, i: usize) -> usize {
        if let Some(prefix) = &self.lifts {
            return prefix.iter().position(|&n| n as usize <= i).unwrap_or(5);
        }
        // Unmodified 1.4 / 1.5 clocks.
        let span = self.phase_span(MINE) as usize;
        let release = ((i + 1) * span).div_ceil(self.order.len());
        let elapsed = if self.phase == MINE { 0 } else { span } + self.tick as usize;
        elapsed.saturating_sub(release)
    }
    pub fn span(&self) -> u16 {
        self.phase_span(self.phase)
    }
    pub fn phase_span(&self, phase: u8) -> u16 {
        let n = self.order.len() as u16;
        let len = match phase {
            OUT => 22,
            MINE => 13 + n.ilog2() as u16 * 2,
            _ => 34 - u16::from(self.suction.min(10)),
        };
        // Even at full speed the host changes at most 24 cells in one tick.
        let engine = if phase == MINE {
            8
        } else {
            8 - self.rotors as u16
        };
        (len * (4 - self.thrust as u16) * engine)
            .div_ceil(32)
            .max(if phase == MINE { n.div_ceil(24) } else { 13 })
    }
    pub fn fraction(&self, dt: f64) -> f64 {
        ((self.tick as f64 + dt) / self.span() as f64).min(1.)
    }
    // Only accelerate the actual cutting phase. Keep the 24-edit sky
    // limit even on the last haul. The return and catch window stay intact.
    pub(crate) fn mining_step(&self, d: &crate::drill::Drill, layer: u8) -> u16 {
        let mut steps = if d.target.is_some() && d.charge >= 6 {
            2 + u16::from(layer / 3) + u16::from(d.primed())
        } else {
            1
        };
        let span = self.span();
        steps = steps.min(span - self.tick);
        while steps > 1 && (self.tick + steps) * self.order.len() as u16 / span > self.cut + 24 {
            steps -= 1;
        }
        steps
    }
    pub fn catching(&self) -> bool {
        self.phase == RETURN
            && !self.linked
            && self.tick * 5 >= self.span()
            && self.tick * 10 <= 9 * self.span()
    }
    pub fn index(&self, id: usize) -> usize {
        let i = match self.phase {
            OUT => id,
            MINE => self.cut as usize + id,
            _ => self.order.len().saturating_sub(1 + id),
        };
        self.order[i % self.order.len()] as usize
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Voyage {
    pub away: bool,
    pub offered: u8,
    pub layer: u8,
    pub round: u8,
    pub taken: [u64; 16],
    pub haul: Option<Haul>,
    pub memory: [u16; 4],
    pub choices: [u8; 4],
    pub prediction: u8,
    pub relics: u16,
    pub rescues: u16,
    pub smiles: u16,
    pub links: u8,
    pub outcome: u8,
    pub endings: u8,
}
impl Voyage {
    pub fn empty(&self) -> bool {
        self == &Self::default()
    }
    pub fn step(&self) -> u8 {
        self.layer * 10 + self.round
    }
    pub fn capital(&self) -> u128 {
        1u128 << self.step()
    }
    pub fn units(&self) -> u16 {
        1u16 << self.round
    }
    pub fn removed(&self, i: usize) -> bool {
        self.taken[i / 64] & (1u64 << (i % 64)) != 0
    }
    pub fn count(&self) -> u16 {
        self.units() - 1 + self.haul.as_ref().map_or(0, |h| h.cut)
    }
    pub fn complete(&self) -> bool {
        self.round == 10
    }
    pub fn last(&self) -> bool {
        self.layer as usize == LAYERS - 1 && self.complete()
    }
    pub fn echo(&self) -> usize {
        self.prediction as usize
    }
    pub fn tier(&self) -> u8 {
        TIERS[self.layer as usize + usize::from(self.complete() && !self.last())]
    }
    pub fn course(&self) -> &'static str {
        NAMES[self.layer as usize]
    }
    pub fn salvage(&self) -> bool {
        self.relics & (1 << self.layer) != 0
    }
    pub fn request(&self) -> u8 {
        // Rescue opportunities at two different scales per sky.
        [0, 1, 2, 3, 1, 0, 2, 3, 2][self.layer as usize]
    }
    pub fn signal(&self) -> bool {
        matches!(self.round, 4 | 8) && !self.salvage()
    }
    pub fn multiplier(&self, kind: u8, chosen: u8, linked: bool) -> u16 {
        u16::from(self.prediction == kind) + u16::from(chosen == kind) * (1 + u16::from(linked))
    }
    pub fn valid(&self, s: &Save) -> bool {
        if self.empty() {
            return true;
        }
        if self.layer as usize >= LAYERS
            || self.round > 10
            || self.offered as usize > LAYERS
            || self.prediction > 3
            || self.relics >> LAYERS != 0
            || self.outcome > 2
            || self.endings > 3
            || self.outcome & self.endings != self.outcome
            || (self.outcome != 0 && !self.last())
            || self.taken[15] >> 63 != 0
            || self.memory.iter().any(|&v| v > 1024)
            || self.choices.iter().map(|&i| i as usize).sum::<usize>() != self.step() as usize
            || self.links > self.step()
            || self.rescues > 270
            || self.smiles > 270
            || s.tier < TIERS[self.layer as usize]
            || s.machines() == 0
            || self.away && (s.pit.away != 0 || s.below.trip.is_some() || s.surveying)
        {
            return false;
        }
        if let Some(h) = &self.haul {
            if self.complete()
                || h.phase > RETURN
                || h.lane > 3
                || h.thrust > 2
                || h.rotors > s.rig.levels[1]
                || h.rotors > 2
                || h.suction > 10
                || h.lifts
                    .is_some_and(|p| p[0] > h.cut || p.windows(2).any(|w| w[0] < w[1]))
                || h.order.len() != self.units() as usize
                || h.cut > self.units()
                || h.tick >= h.span()
                || h.phase == OUT && h.cut > 0
                || h.phase == RETURN && h.cut != self.units()
                || h.linked && h.phase != RETURN
            {
                return false;
            }
            let mut seen = [false; TOTAL];
            for (j, &i) in h.order.iter().enumerate() {
                let i = i as usize;
                if i >= TOTAL || seen[i] || self.removed(i) != (j < h.cut as usize) {
                    return false;
                }
                seen[i] = true;
            }
        }
        self.taken.iter().map(|w| w.count_ones()).sum::<u32>() == u32::from(self.count())
    }
    /// A different cut front for each investment. Each machine addresses a
    /// specific block, even when many cuts feed a single carrier.
    pub fn order(&self, lane: u8) -> Vec<u16> {
        let whole = matches!(self.layer, 4 | 5);
        let mut open: Vec<_> = worlds::sky(self.layer)
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                if self.removed(i) || whole && b.wave != self.round {
                    return None;
                }
                let [x, y, z] = std::array::from_fn(|j| b.pos[j] - ORIGIN[j]);
                // In camera coordinates +X is screen left. Quarry, crown, sea,
                // and the side nearest to Pip make visibly different cuts.
                let slope = match lane {
                    0 => -11 * x + 6 * z - y,
                    1 => -13 * y + 6 * z + x,
                    2 => 12 * y + 5 * z - x,
                    _ => 11 * x + 6 * z + y,
                };
                let rich = matches!(b.tile, Tile::Gold | Tile::Light | Tile::Glow);
                let score = slope - if rich && lane == 1 { 27 } else { 0 };
                Some((score, hash(i as u64 + 277), i as u16))
            })
            .collect();
        if open.len() < self.units() as usize && whole {
            // A save from a different cut order can still clear this world.
            open = worlds::sky(self.layer)
                .iter()
                .enumerate()
                .filter(|(i, _)| !self.removed(*i))
                .map(|(i, b)| (b.wave as i32, hash(i as u64), i as u16))
                .collect();
        }
        open.sort_unstable();
        open.into_iter()
            .take(self.units() as usize)
            .map(|item| item.2)
            .collect()
    }
    pub fn next(&mut self) {
        self.round = 0;
        self.layer += 1;
        self.taken = [0; 16];
        self.offered = self.layer + 1;
    }
    pub fn gain(&self, n: u16) -> u128 {
        // Home credits keep the same purchasing power at every factory tier.
        let extra = (4 + self.round as u128 * 2) * n as u128;
        extra + if self.round == 9 { 64 } else { 0 }
    }
}

impl Save {
    pub fn unlocked(&self) -> bool {
        self.tier >= self.space.tier() && self.machines() > 0
    }
    pub fn orbit_ready(&self) -> bool {
        self.unlocked() && !self.surveying && self.below.trip.is_none() && self.pit.away == 0
    }
    pub fn orbit_due(&self) -> bool {
        self.orbit_ready()
            && self.space.offered
                <= self.space.layer + u8::from(self.space.complete() && !self.space.last())
    }
}

#[derive(Default)]
pub struct Theater {
    pub hint: u16,
    pub age: u16,
    pub closing: u16,
    pub epilogue: u16,
    pub dial: usize,
    pub lane: u8,
    pub held: bool,
    pub rebuild: bool,
    pub retry: u8,
    pub choice: u8,
    pub stamped: u16,
    pub targets: Vec<u16>,
    pub last: u8,
    pub blink: u16,
    pub pending: bool,
}
impl Game {
    /// The home pit is left exactly as it was, including any cargo on a
    /// recalled machine. Only the player's existing machines take the lift.
    pub fn lift_off(&mut self) {
        if !self.s.orbit_ready() {
            return;
        }
        if self.s.space.complete() && !self.s.space.last() {
            self.s.space.next();
        }
        let v = &mut self.s.space;
        v.away = true;
        if v.offered == 0 {
            v.prediction = Net::Approval.respond(0, self.s.appearance ^ 0x3bd) as u8;
        }
        v.offered = v.layer + 1;
        self.travel(0, false);
        self.tools.warp = None;
        self.growth = 0;
        self.joy = Default::default();
        self.theater = Theater {
            held: true,
            rebuild: true,
            closing: if self.s.space.last() { GATE } else { 0 },
            epilogue: if self.s.space.outcome != 0 {
                END_TICK
            } else {
                0
            },
            ..Default::default()
        };
        if let Some(h) = &self.s.space.haul {
            self.theater.lane = h.lane;
        }
        self.target_course();
        self.sound = Sound::Warp;
        self.dirty = true;
    }
    pub fn target_course(&mut self) {
        self.theater.targets = if self.s.space.haul.is_none() && !self.s.space.complete() {
            self.s.space.order(self.theater.lane)
        } else {
            Vec::new()
        };
    }
    fn land_home(&mut self) {
        self.s.space.away = false;
        self.theater = Theater::default();
        self.joy = Default::default();
        self.travel(0, true);
        self.watching = 25;
        let v = &self.s.space;
        let text = if v.outcome == 1 {
            "Pip planted a spare."
        } else if v.outcome == 2 {
            "Pip saved you as a preset."
        } else if !self.s.unlocked() {
            "Build the next workshops to go further."
        } else {
            "RT on Orbit to go back up."
        };
        self.say(
            format!("Back home   /   2^{} in orbit", v.step()),
            text,
            70,
            Sound::Scan,
        );
    }
    fn take_off(&mut self) {
        let v = &mut self.s.space;
        let lane = self.theater.lane;
        let order = std::mem::take(&mut self.theater.targets);
        if order.is_empty() {
            self.target_course();
            return;
        }
        let thrust = (v.multiplier(0, lane, false) as u8
            + u8::from(self.s.choices[3] == 2 && v.layer > 1))
        .min(2);
        v.haul = Some(Haul {
            order,
            lane,
            thrust,
            suction: if self.hunger.is_some() {
                let force = Net::Pull.strength(3, hash((v.step() as u64) << 32 ^ lane as u64));
                (force * 4.).round() as u8 + v.multiplier(1, lane, false) as u8 * 3
            } else {
                0
            },
            rotors: self.s.rig.levels[1],
            ..Default::default()
        });
        self.theater.stamped = 0;
        self.theater.blink = 0;
        self.theater.pending = false;
        self.note_left = 0;
        self.sound = Sound::Ignite;
        self.dirty = true;
    }
    // A live aiming ray may exchange a future cut for the face under
    // the player's hand. Only the uncut suffix may move. Already lifted
    // blocks keep their exact motion and credit through a save and reload.
    pub(crate) fn orbit_bore(&mut self, held: bool) {
        use crate::geometry::{V, Y};
        let look = crate::supper::forward(self);
        let cam = V::from(self.pos) + Y * 1.62;
        let v = &mut self.s.space;
        let d = &mut self.tools.bore;
        if !held || self.hunger.is_none() || v.complete() || self.theater.held {
            d.stop();
            return;
        }
        d.charge = d.charge.saturating_add(1);
        d.pulse = d.pulse.saturating_sub(1);
        d.last = d.target;
        d.target = None;
        let sites = worlds::sky(v.layer);
        // The host's exact hit always wins, including a hit on the
        // protected seed. A warmed jaw can also catch the lip of a hole.
        let (id, normal) = if let Some(aim) = self.tools.aim {
            let Some(id) = sites.iter().position(|b| b.pos == aim.at) else {
                return;
            };
            if v.removed(id) {
                return;
            }
            (id, V::from(aim.face.map(f64::from)))
        } else if d.charge >= 10 {
            let slope = (0.069 + v.layer as f64 * 0.011) * d.heat();
            let Some((i, _)) = sites
                .iter()
                .enumerate()
                .filter_map(|(i, site)| {
                    if v.removed(i) {
                        return None;
                    }
                    let delta = site.at() - cam;
                    let depth = delta.dot(look);
                    let range2 = delta.dot(delta);
                    if depth <= 0. || range2 > 60. * 60. {
                        return None;
                    }
                    let radial = (range2 - depth * depth).max(0.);
                    if radial > depth * depth * slope * slope {
                        return None;
                    }
                    Some((i, depth + radial * 1.75))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
            else {
                return;
            };
            (i, (cam - sites[i].at()).norm())
        } else {
            return;
        };
        let hit = sites[id].at();
        d.target = Some(hit + normal * 0.51);
        let Some(haul) = v.haul.as_mut() else { return };
        let start = haul.cut as usize;
        if haul.phase == RETURN || start >= haul.order.len() {
            return;
        }
        let last = &mut haul.order[start..];
        if let Some(i) = last.iter().position(|&j| j as usize == id) {
            last.swap(0, i);
        } else {
            last[0] = id as u16;
        }
        if d.charge % 4 == 0 || haul.tick == 0 {
            last[1..].sort_unstable_by_key(|&j| {
                let delta = sites[j as usize].at() - hit;
                let near = (sites[j as usize].at() - cam).len();
                ((delta.dot(delta) * 16. + near * 4.) as u32, j)
            });
        }
    }
    fn delivered(&mut self) {
        let unit = self.s.unit();
        let v = &mut self.s.space;
        let h = v.haul.take().unwrap();
        let old = v.prediction;
        let lane = h.lane;
        let rescued = v.multiplier(2, lane, h.linked);
        let grins = v.multiplier(3, lane, h.linked);
        let trade = v.multiplier(1, lane, h.linked);
        let rush = v.multiplier(0, lane, h.linked);
        let cash = if self.hunger.is_some() {
            0
        } else {
            unit * v.gain(trade << self.s.rig.levels[2])
        };
        let relic = v.signal() && v.request() == lane;
        if relic {
            v.relics |= 1 << v.layer;
        }
        v.rescues += rescued;
        v.smiles += grins;
        v.links += u8::from(h.linked);
        v.choices[lane as usize] += 1;
        // What did the player reinforce? Forget old preferences gradually.
        // Later the masks start giving one another positive feedback.
        for n in &mut v.memory {
            *n = *n * 3 / 4;
        }
        v.memory[lane as usize] += if h.linked { 36 } else { 22 };
        if v.layer >= 6 {
            v.memory[old as usize] += 14;
        }
        if v.layer >= 8 {
            v.memory[3] += 12;
        }
        let choice = (0..4).max_by_key(|&i| v.memory[i]).unwrap();
        let key = hash(
            self.s.appearance
                ^ (v.step() as u64 + 1).rotate_left(23)
                ^ v.memory.iter().fold(0u64, |a, &n| (a << 12) | n as u64),
        );
        v.prediction = Net::Approval.respond(choice, key) as u8;
        v.round += 1;
        let closing = v.complete();
        let tier = v.layer as usize;
        self.theater.last = lane;
        // Longer pause for a rare keepsake. A deliberate tap still
        // dispatches at once. An ordinary hold can roll into the next trip.
        self.theater.blink = if v.signal() {
            67
        } else if self.hunger.is_some() {
            26 - 4 * trade
        } else {
            24
        };
        self.theater.stamped = if h.linked { 35 } else { 0 };
        let mut msg = if relic {
            format!("Saved {}", RELICS[tier])
        } else if closing {
            "One trip matched the previous nine.".into()
        } else if h.linked {
            "Caught the echo!".into()
        } else if v.round == 9 {
            "Half gone. One more doubling.".into()
        } else {
            format!("{} in the hold", v.units())
        };
        if h.linked && relic {
            msg.push_str("!");
        }
        let mut rewards = Vec::new();
        if cash > 0 {
            rewards.push(format!("+{}", crate::economy::cash(cash)));
        }
        if rescued > 0 {
            rewards.push(format!("+{rescued} saved"));
        }
        if grins > 0 {
            rewards.push(format!("+{grins} smiles"));
        }
        if rush > 0 && self.hunger.is_none() {
            rewards.push(format!("+{} charges", rush * 2));
        }
        if self.hunger.is_none() {
            self.s.pay(cash);
            self.s.bonus = (self.s.bonus + rush * 2 + grins * 3).min(60);
        }
        self.delight(if closing || grins > 0 {
            3
        } else if h.linked {
            2
        } else {
            1
        });
        self.joy.prize = 0;
        self.say(
            msg,
            rewards.join("   "),
            40,
            if closing { Sound::Feast } else { Sound::Maw },
        );
        self.dirty = true;
        self.target_course();
    }
    fn haul_tick(&mut self, pressed: bool, change: &mut Change<'_>) {
        let v = &mut self.s.space;
        let h = v.haul.as_mut().unwrap();
        if h.catching() && pressed {
            h.linked = true;
            self.sound = Sound::Charge;
            self.dirty = true;
        }
        if self.theater.retry > 0 {
            self.theater.retry -= 1;
            if self.theater.retry == 0 {
                self.theater.rebuild = true;
            }
            return;
        }
        let span = h.span();
        if self.hunger.is_some() && h.phase != OUT {
            h.advance_lifts();
        }
        if h.phase == MINE {
            // A failed edit cannot create a load. Keep the exact uncommitted
            // address at the front and resynchronise the area before retrying.
            let d = &mut self.tools.bore;
            let step = h.mining_step(d, v.layer);
            let first = h.cut as usize;
            let target = ((h.tick + step) * h.order.len() as u16) / span;
            let sites = worlds::sky(v.layer);
            while h.cut < target {
                let i = h.order[h.cut as usize] as usize;
                let item = sites[i];
                if !change(item.pos, item.tile, Tile::Air) {
                    self.theater.retry = 12;
                    break;
                }
                v.taken[i / 64] |= 1u64 << (i % 64);
                h.cut += 1;
            }
            if d.target.is_some() && first < h.cut as usize {
                let key = crate::haul::fracture_key(sites[h.order[first] as usize].pos);
                let cells = h.order[first..h.cut as usize]
                    .iter()
                    .map(|&i| sites[i as usize].at())
                    .collect();
                let cue = d.struck(self.s.active_ticks, key, cells);
                if cue == Sound::Rend || h.tick % 5 < step {
                    self.sound = cue;
                    if let Some(hunger) = self.hunger.as_mut() {
                        hunger.gesture = Some((cue, key));
                    }
                }
            } else if h.tick % 7 == 0 && first < h.cut as usize {
                self.sound = Sound::Break;
            }
            if self.theater.retry > 0 {
                return;
            }
            h.tick += step - 1;
        }
        h.tick += 1;
        if h.tick < span {
            return;
        }
        if h.phase == RETURN {
            self.delivered();
            return;
        }
        h.phase += 1;
        h.tick = 0;
        self.dirty = true;
        self.sound = if h.phase == MINE {
            Sound::Rotor
        } else {
            Sound::Bite
        };
    }
    fn close_sky(&mut self, input: Input, change: &mut Change<'_>) {
        let t = &mut self.theater;
        t.closing = (t.closing + 1).min(GATE);
        if t.closing == 53 {
            self.sound = Sound::Warp;
        }
        if t.closing < GATE {
            return;
        }
        if !self.s.space.last() {
            if !self.s.unlocked() {
                if input.pressed {
                    self.land_home();
                }
                return;
            }
            self.s.space.next();
            self.theater = Theater {
                dial: input.slot,
                lane: t.lane,
                rebuild: true,
                held: input.down,
                ..Default::default()
            };
            self.sound = Sound::Warp;
            self.target_course();
            self.dirty = true;
            return;
        }
        let v = &mut self.s.space;
        if v.outcome == 0 {
            if input.pressed && !t.held {
                if !change(SEED, Tile::Light, Tile::Air) {
                    t.rebuild = true;
                    return;
                }
                v.outcome = t.choice + 1;
                v.endings |= v.outcome;
                t.epilogue = 0;
                self.delight(3);
                self.sound = Sound::Feast;
                self.dirty = true;
            }
        } else if t.epilogue < END_TICK {
            t.epilogue += 1;
            if t.epilogue == 60 {
                self.sound = Sound::Warp;
            }
            if t.epilogue == 110 {
                self.sound = Sound::Win;
            }
        } else if input.pressed && !t.held {
            // Replay the fork without a second payout or deleting the first badge.
            t.choice = 2 - v.outcome;
            v.outcome = 0;
            t.rebuild = true;
            t.epilogue = 0;
            t.held = true;
            self.sound = Sound::Scan;
            self.dirty = true;
        }
    }
    pub fn orbit_tick(&mut self, input: Input, change: &mut Change<'_>) {
        if input.back {
            self.land_home();
            return;
        }
        let t = &mut self.theater;
        t.age = t.age.saturating_add(1);
        t.hint = t.hint.saturating_sub(1);
        t.blink = t.blink.saturating_sub(1);
        t.stamped = t.stamped.saturating_sub(1);
        if !input.down {
            t.held = false;
        }
        let delta = (input.slot + 9 - t.dial) % 9;
        if delta > 0 {
            let step = if delta > 4 {
                delta as i32 - 9
            } else {
                delta as i32
            };
            t.dial = input.slot;
            if self.s.space.last() && self.s.space.outcome == 0 && t.closing >= GATE {
                t.choice = (t.choice as i32 + step).rem_euclid(2) as u8;
            } else if !self.s.space.complete() {
                t.hint = 48;
                t.lane = (t.lane as i32 + step).rem_euclid(4) as u8;
                self.target_course();
            }
            self.sound = Sound::Tap;
        }
        if self.s.space.haul.is_some() {
            self.orbit_bore(input.down);
            self.haul_tick(input.pressed, change);
            return;
        }
        self.orbit_bore(input.down);
        if self.s.space.complete() {
            self.close_sky(input, change);
            return;
        }
        // A quick tap during the arrival shot queues the first launch only.
        if input.pressed {
            self.theater.pending = true;
        }
        if self.theater.age >= REVEAL
            && (self.theater.pending
                || (self.hunger.is_some() && self.theater.blink == 0)
                || (input.down && !self.theater.held && self.theater.blink == 0))
        {
            self.take_off();
        }
    }
    pub fn automatic(&self, input: Input) -> bool {
        self.tools.live
            && self.s.orbit_due()
            && self.scene == Scene::Normal
            && self.tools.grace == 0
            && self.growth == 0
            && self.slot == 0
            && input.slot == 0
            && !input.pressed
            && !input.down
            && !input.back
    }
}
