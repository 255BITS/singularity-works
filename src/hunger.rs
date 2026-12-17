//! Mass comes from a successful swallow. Neither mining, taking an item
//! from a slot, nor a drone's landing by itself can award growth credit.
use crate::{
    economy::{Game, Save, Sound},
    geometry::V,
    nets::{Net, hash},
    strata::{Cell, Tile},
};
use serde::{Deserialize, Serialize};
pub const COPPER: u8 = 0;
pub const QUARTZ: u8 = 1;
pub const COAL: u8 = 2;
pub const AMETHYST: u8 = 3;
pub const DIAMOND: u8 = 4;
pub const STONE: u8 = 5;
pub const GOLD: u8 = 6;
pub const MOSS: u8 = 7;
pub const GLOW: u8 = 8;
#[derive(Clone, Copy)]
pub struct Food(pub &'static str, pub &'static str, pub Tile);
use Tile::*;
pub const FOOD: &[Food] = &[
    Food("copper_ore", "Copper ore", Copper),
    Food("nether_quartz_ore", "Quartz ore", Quartz),
    Food("coal_ore", "Coal ore", Coal),
    Food("amethyst_block", "Amethyst", Amethyst),
    Food("deepslate_diamond_ore", "Diamond ore", Prism),
    Food("stone", "Stone", Rock),
    Food("raw_gold_block", "Gold", Gold),
    Food("moss_block", "Moss", Turf),
    Food("shroomlight", "Shroomlight", Glow),
    Food("deepslate", "Deepslate", Slate),
    Food("granite", "Granite", Rust),
    Food("calcite", "Calcite", Chalk),
    Food("rooted_dirt", "Rooted dirt", Soil),
    Food("warped_stem", "Bluewood", Stem),
    Food("warped_wart_block", "Canopy", Crown),
    Food("cobblestone", "Cobblestone", Rock),
    Food("cobbled_deepslate", "Cobbled deepslate", Slate),
    Food("dirt", "Dirt", Soil),
    Food("tuff", "Tuff", Slate),
    Food("mossy_cobblestone", "Mossy stone", Turf),
    Food("raw_copper", "Raw copper", Copper),
    Food("quartz", "Quartz", Quartz),
    Food("coal", "Coal", Coal),
    Food("diamond", "Diamond", Prism),
    Food("amethyst_shard", "Amethyst shard", Amethyst),
    Food("blue_concrete", "Ocean", Ocean),
    Food("light_blue_concrete", "Shallows", Surf),
    Food("snow_block", "Snow", Ice),
    Food("sea_lantern", "Lantern", Lamp),
    Food("orange_concrete", "Mantle", Tangerine),
    Food("purple_concrete", "Basalt bloom", Plum),
    Food("ochre_froglight", "Core light", Light),
    Food("waxed_copper_block", "Copper block", CoreCopper),
];
pub fn food(id: &str) -> Option<u8> {
    let id = id.strip_prefix("minecraft:")?;
    FOOD.iter().position(|f| f.0 == id).map(|i| i as u8)
}
pub fn mineral(tile: Tile) -> Option<u8> {
    // Thousands of pieces in flight share this lookup. Some materials
    // have inventory aliases. Retain the first matching entry in FOOD.
    const BY_TILE: [u8; Plum as usize + 1] = {
        let mut id = [u8::MAX; Plum as usize + 1];
        let mut i = FOOD.len();
        while i > 0 {
            i -= 1;
            id[FOOD[i].2 as usize] = i as u8;
        }
        id
    };
    let id = BY_TILE[tile as usize];
    (id != u8::MAX).then_some(id)
}
pub fn flavor(kind: u8) -> u8 {
    mineral(FOOD[kind as usize].2).unwrap_or(kind)
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Gift,
    Pack,
    Drone,
    Ground,
    Wild,
    Drill,
    Planet,
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Bite {
    pub kind: u8,
    pub source: Source,
    pub from: [f32; 3],
    pub life: u16,
    pub span: u16,
    pub key: u32,
    #[serde(default)]
    pub stage: u8,
}
impl Bite {
    pub fn pos(&self) -> V {
        V::from(self.from.map(f64::from))
    }
    pub fn seed(&self) -> u64 {
        hash(self.key as u64 | (self.kind as u64) << 32 | (self.source as u64) << 40)
    }
    pub fn reach(&self) -> f64 {
        let context = match self.source {
            Source::Gift => 0,
            Source::Pack => 1,
            Source::Drone => 2,
            _ => 3,
        };
        Net::Reach.strength(context, self.seed())
    }
    pub fn pull(&self) -> f64 {
        Net::Pull.strength(self.stage as usize, self.seed())
    }
    pub fn grip(&self) -> [f64; 2] {
        Net::Grip.draw(self.seed()).map(f64::from)
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Offer {
    pub slot: u32,
    pub kind: u8,
    pub count: u32,
}
#[derive(Serialize, Deserialize, Default)]
pub struct Hunger {
    #[serde(default)]
    pub colony: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub garden: Option<crate::garden::Garden>,
    #[serde(skip)]
    pub invitation: bool,
    #[serde(default)]
    pub bored: u32,
    #[serde(default)]
    pub drilled: u32,
    pub born: bool,
    pub gifts: u32,
    pub pulled: u32,
    pub loose: u32,
    pub mined: u32,
    pub torn: u32,
    pub swallowed: u32,
    pub pleased: u32,
    pub credits: u32,
    pub bought: u8,
    pub wish: u8,
    pub wish_left: u8,
    pub previous: u8,
    pub launched: u32,
    pub buffer: Vec<Bite>,
    pub wait: u16,
    pub rest: u16,
    pub wild_wait: u16,
    pub gnaw: u32,
    // Edits in the new apron south of the original quarry. Inventory is
    // never copied here. This only distinguishes a new break from a rebuild.
    #[serde(default)]
    pub shore: Vec<u64>,
    #[serde(default)]
    pub walls: Vec<u8>,
    #[serde(default)]
    pub pulse: u16,
    #[serde(default)]
    pub bursts: u32,
    #[serde(default)]
    pub rush: u16,
    #[serde(default)]
    pub relay: u32,
    // Last six tastes and the state of the current craving. A 2-bit
    // history lets the next request recognise repeated offerings.
    #[serde(default)]
    pub tastes: u16,
    #[serde(default)]
    pub missed: u8,
    #[serde(default)]
    pub savor: u16,
    #[serde(default)]
    pub gift: u8,
    #[serde(default)]
    pub front: u8,
    #[serde(default)]
    pub return_slot: u8,
    #[serde(skip)]
    pub busy: bool,
    #[serde(skip)]
    pub close: bool,
    #[serde(skip)]
    pub crouch: bool,
    #[serde(skip)]
    pub offer: Option<Offer>,
    #[serde(skip)]
    pub pending: Vec<(Cell, Option<mod_api::BlockState>)>,
    #[serde(skip)]
    pub hush: u8,
    #[serde(skip)]
    pub last: u8,
    #[serde(skip)]
    pub level_flash: u16,
    #[serde(skip)]
    pub paid: u32,
    #[serde(skip)]
    pub echo: u16,
    #[serde(skip)]
    pub thump: u8,
    #[serde(skip)]
    pub missing: bool,
    #[serde(skip)]
    pub display_mass: f64,
    #[serde(skip)]
    pub warn: u8,
    // The voice, fingers and body share the sampled gesture. Do not play
    // it again on reload or let a concurrent machine sound borrow its key.
    #[serde(skip)]
    pub gesture: Option<(Sound, u64)>,
}
impl Hunger {
    pub fn new() -> Self {
        Self {
            colony: 1,
            wish_left: 2,
            ..Default::default()
        }
    }
    pub fn mass(&self) -> u32 {
        1 + self.swallowed + self.pleased
    }
    pub fn level(&self) -> u8 {
        self.mass().ilog2() as u8
    }
    pub fn reach(&self) -> f64 {
        if self.gifts < 4 {
            return 0.;
        }
        let stage = self.level() as usize;
        [0., 0., 5.2, 6.2, 7.8, 10., 14., 20., 28., 41., 62., 83.][stage.min(11)]
            * if self.boost(3) { 1.22 } else { 1. }
    }
    pub fn stage(&self) -> u8 {
        match self.level() {
            0..=3 => 0,
            4..=5 => 1,
            6..=7 => 2,
            _ => 3,
        }
    }
    pub fn boost(&self, system: u8) -> bool {
        (self.pulse > 0 && self.front == system) || (self.rush > 0 && self.gift == system)
    }
    pub fn pace(&self) -> u16 {
        let base =
            [44., 44., 40., 32., 24., 16., 10., 6., 4., 2., 1.][self.level().min(10) as usize];
        let strength =
            Net::Pull.strength(self.stage() as usize, hash(self.launched as u64 ^ 0xcaae));
        (base * (1.08 - strength * 0.29)).round().max(1.) as u16
    }
    pub fn shown(&self, dt: f64) -> f64 {
        let now = self.mass() as f64;
        if self.display_mass < 1. {
            now
        } else {
            now + (self.display_mass - now) * (1. - 0.18 * dt)
        }
    }
    pub fn size(&self, dt: f64) -> f64 {
        0.77 * self.shown(dt).cbrt()
    }
    pub fn center(&self, dt: f64) -> V {
        let r = self.size(dt) - 0.77;
        V::from(crate::cove::MOUTH) + V(0., r * 0.036, r * 2.73 + (r - 0.62).max(0.) * 0.92)
    }
    pub fn head(&self, eye: V, dt: f64) -> V {
        let at = self.center(dt);
        let space = 2.84 + (self.size(dt) - 0.77) * 3.28;
        let gap = (eye.0 - at.0).hypot(eye.2 - at.2);
        at + crate::geometry::Z * (space - gap).max(0.)
    }
    pub fn range(&self, pos: [f64; 3]) -> f64 {
        (V::from(pos) + crate::geometry::Y * 1.3 - V::from(crate::cove::MOUTH)).len()
    }
    pub fn price(&self) -> u32 {
        if self.bought >= 10 {
            0
        } else {
            1 << self.bought
        }
    }
    pub fn name(&self) -> &'static str {
        [
            "Pick x2",
            "Drop magnet",
            "First tendril + Drill",
            "2 tips + Twin jaw x2",
            "4 tips + Fang x4",
            "8 tips + Ripper x6",
            "16 tips + Maw x9",
            "32 tips + Crusher x13",
            "64 tips + Rift x18",
            "128 tips + Eater x25",
            "Sky bridge",
        ][self.bought as usize]
    }
    pub fn valid(&self, s: &Save) -> bool {
        self.colony == 1
            && self.swallowed <= 10_000_000
            && self.pleased <= self.swallowed
            && (self.bought < 3 || self.gifts >= 4 && s.pit.hand >= 16)
            && self
                .shore
                .iter()
                .chain(&s.pit.removed)
                .map(|x| u64::from(x.count_ones()))
                .sum::<u64>()
                == u64::from(s.pit.hand)
                    + u64::from(s.pit.cut)
                    + u64::from(self.gnaw)
                    + u64::from(self.bored)
            && self.bought <= 10
            && self.shore.len() <= 112
            && self.walls.len() <= 1960
            && self.bought <= self.level()
            && self
                .garden
                .as_ref()
                .is_none_or(|p| self.bought == 10 && p.valid(s))
            && self.credits as u64 + self.garden.as_ref().map_or(0, |p| p.spent() as u64)
                == ((1u32 << self.level()) - (1u32 << self.bought)) as u64
            && self.gifts as u64
                + self.pulled as u64
                + self.loose as u64
                + self.mined as u64
                + self.torn as u64
                + self.drilled as u64
                + self.garden.as_ref().map_or(0, |p| p.eaten as u64)
                == u64::from(self.swallowed)
            && self.drilled as u64
                + self
                    .buffer
                    .iter()
                    .filter(|b| b.source == Source::Drill)
                    .count() as u64
                == u64::from(self.bored)
            && (self.bored == 0 || self.bought >= 3)
            && self.swallowed as u64 == s.feeds
            && self.launched
                == self.swallowed
                    + self.buffer.len() as u32
                    + self.garden.as_ref().map_or(0, |p| p.cut - p.eaten)
            && self.mined as u64
                + self
                    .buffer
                    .iter()
                    .filter(|b| b.source == Source::Drone)
                    .count() as u64
                + s.pit
                    .fleet
                    .iter()
                    .map(|f| f.loads.len() as u64)
                    .sum::<u64>()
                == s.pit.cut as u64
            && self.torn as usize
                + self
                    .buffer
                    .iter()
                    .filter(|b| b.source == Source::Wild)
                    .count()
                == self.gnaw as usize
            && (self.gifts >= 4
                || self.pulled == 0 && self.mined == 0 && self.loose == 0 && self.torn == 0)
            && self.wish < 9
            && self.wish_left > 0
            && self.wish_left <= 8
            && self.previous < FOOD.len() as u8
            && self.gift < 4
            && self.front < 4
            && self.return_slot < 9
            && self.tastes < 4096
            && self.buffer.windows(2).all(|pair| pair[0].key < pair[1].key)
            && self.buffer.len() <= MAX_BITES
            && self.buffer.iter().all(|b| {
                b.kind < FOOD.len() as u8
                    && b.source != Source::Planet
                    && b.stage < 4
                    && b.key > 0
                    && b.key <= self.launched
                    && b.span >= 2
                    && b.span < 160
                    && b.life > 0
                    && b.life <= b.span + 120
                    && b.from.iter().all(|p| p.is_finite() && p.abs() <= 512.)
            })
            && s.tier == self.level().min(10)
            && s.drones == drones(self.bought)
            && s.rig.levels[1] == rotors(self.bought)
            && s.pit.valid(s.drones)
            && s.space.valid(s)
            && s.wants < 4
            && s.credits == 0
            && s.pit.away <= 1
    }
}
pub const MAX_BITES: usize = 148;
pub fn drones(tech: u8) -> u8 {
    if tech < 3 {
        0
    } else {
        1u8 << (tech.min(10) - 3)
    }
}
pub fn rotors(tech: u8) -> u8 {
    u8::from(tech >= 5) + u8::from(tech >= 7)
}
fn family(k: u8) -> usize {
    match flavor(k) {
        COPPER | GOLD => 0,
        QUARTZ | GLOW => 1,
        AMETHYST | DIAMOND => 3,
        _ => 2,
    }
}

impl Hunger {
    pub fn room(&self, n: usize) -> bool {
        self.buffer.len() + n <= MAX_BITES
    }
    pub fn send(&mut self, kind: u8, source: Source, from: V, delay: u16) {
        debug_assert!(self.room(1));
        let d = (from - V::from(crate::cove::MOUTH)).len();
        let mut b = Bite {
            kind,
            source,
            from: from.arr().map(|x| x as f32),
            life: 0,
            span: 0,
            key: self.launched + 1,
            stage: self.stage(),
        };
        // A real reach, grip and return occupy the time before digestion.
        // The timing is fixed at launch, even if another meal levels Pip up.
        let take = 3. + b.reach() * 9. + b.grip()[0] * 1.8;
        let pull = 1. - 0.44 * b.pull();
        let travel = match source {
            Source::Gift if self.gifts < 4 => 22.,
            Source::Drone => 15. + (d * 0.44).min(14.),
            Source::Drill => {
                16. + (d * (0.81 - 0.083 * self.bought.saturating_sub(3) as f64)).min(31.)
            }
            _ => 16. + (d * 0.81).min(50.),
        };
        let span = (take + travel * pull).round().clamp(12., 85.) as u16;
        b.life = span + delay;
        b.span = span;
        if source == Source::Gift && self.gifts < 4 {
            self.hush = span as u8 + 8;
        }
        self.launched += 1;
        self.buffer.push(b);
    }
    pub fn favorite_family(&self) -> usize {
        let mut weight = [0u8; 4];
        for i in 0..6.min(self.swallowed) {
            weight[((self.tastes >> (2 * i)) & 3) as usize] += if i == 0 { 3 } else { 2 };
        }
        (0..4).max_by_key(|i| weight[*i]).unwrap()
    }
    fn next_wish(&mut self, kind: u8) {
        let key = hash(
            self.swallowed as u64
                ^ ((self.pleased as u64) << 36)
                ^ ((kind as u64) << 28)
                ^ (self.tastes as u64).rotate_left(47),
        );
        self.missed = 0;
        self.previous = kind;
        if self.swallowed < 4 {
            self.wish = QUARTZ;
            self.wish_left = 2;
            return;
        }
        let options = match self.swallowed {
            0..=11 => [COPPER, QUARTZ, COAL, AMETHYST],
            12..=31 => [COPPER, QUARTZ, STONE, AMETHYST],
            32..=63 => [COPPER, GLOW, MOSS, AMETHYST],
            _ if key & 1 == 0 => [GOLD, QUARTZ, STONE, DIAMOND],
            _ => [COPPER, QUARTZ, COAL, AMETHYST],
        };
        let memory = self.favorite_family();
        self.wish = (0..8)
            .map(|n| options[Net::Appetite.respond(memory, hash(key + n))])
            .find(|&f| f != self.wish)
            .unwrap_or(options[(family(self.wish) + 1) % 4]);
        let [size, bonus] = Net::Charter.draw(key);
        let power = if size < -0.36 {
            1
        } else if size < 0.36 {
            2
        } else {
            3
        };
        self.wish_left = 1 << power.min((self.level() / 2).clamp(1, 3));
        self.savor = (96. + bonus as f64 * 48.).round() as u16;
    }
    pub fn digest(&mut self, b: Bite) -> (bool, u32) {
        let before = self.level();
        let favorite = flavor(b.kind) == self.wish;
        match b.source {
            Source::Gift => self.gifts += 1,
            Source::Pack => self.pulled += 1,
            Source::Ground => self.loose += 1,
            Source::Drone => self.mined += 1,
            Source::Wild => self.torn += 1,
            Source::Drill => self.drilled += 1,
            Source::Planet => self.garden.as_mut().unwrap().eaten += 1,
        }
        self.pleased += u32::from(favorite);
        self.swallowed += 1;
        self.tastes = ((self.tastes << 2) | family(b.kind) as u16) & 4095;
        self.last = b.kind;
        self.thump = 10;
        if favorite
            && (matches!(
                b.source,
                Source::Gift | Source::Pack | Source::Ground | Source::Drill
            ) || self.wish_left == 1)
        {
            let need = if self.bought < 2 {
                0
            } else if self.bought == 2 {
                1
            } else if self.level() < 7 {
                2
            } else {
                3
            };
            self.gift = Net::Instinct.respond(need, b.seed()) as u8;
            self.rush = (self.rush / 2 + self.savor.max(66)).min(300);
            self.bursts += 1;
        }
        if favorite || self.swallowed <= 4 {
            self.wish_left = self.wish_left.saturating_sub(1);
            self.missed = 0;
        } else {
            self.missed = self.missed.saturating_add(1)
        }
        if self.wish_left == 0 || self.missed >= 4 + self.level().min(8) {
            self.next_wish(b.kind)
        }
        let reward = (1u32 << self.level()) - (1u32 << before);
        self.credits += reward;
        if reward > 0 {
            self.level_flash = 46;
            self.paid = reward;
            let [wind, energy] = Net::Weather.draw(b.seed());
            self.front = crate::nets::group(wind) as u8;
            self.pulse = (110. + energy * 53.).round() as u16;
        }
        if b.source == Source::Gift && self.gifts <= 4 {
            self.wait = if self.gifts == 4 { 44 } else { 14 };
            self.rest = 10;
            if self.gifts == 4 {
                self.warn = 126
            }
        }
        (favorite, reward)
    }
}
impl Game {
    pub fn swallow(&mut self, b: Bite) {
        let h = self.hunger.as_mut().unwrap();
        let bursts = h.bursts;
        let (favorite, reward) = h.digest(b);
        let burst = h.bursts != bursts;
        self.s.feeds = h.swallowed as u64;
        self.s.tier = h.level().min(10);
        self.s.wants = FOOD[h.wish as usize].2.ore().map_or(0, |v| v.0) as u8;
        self.s.job_kind = self.s.wants;
        let main = b.source == Source::Gift || reward > 0;
        let voice = main || h.echo == 0;
        if voice {
            self.feeding = 16;
            h.echo = if main { 23 } else { 17 };
            self.sound = if reward > 0 {
                Sound::Grow
            } else if favorite {
                Sound::Feast
            } else {
                Sound::Bite
            };
            h.gesture = Some((self.sound, b.seed()));
        }
        if main || burst || self.joy.left == 0 {
            self.delight(if reward > 0 {
                3
            } else if favorite {
                2
            } else if b.source == Source::Drone {
                1
            } else {
                0
            });
            self.joy.prize = 0;
            // Each audible aftershock of a satisfied craving sustains the
            // chosen boost for another half second. The ledger is unchanged.
            if burst {
                let h = self.hunger.as_mut().unwrap();
                h.rush = (h.rush + u16::from(self.joy.echoes) * 10).min(300);
            }
        }
    }
    pub fn digest_tick(&mut self) {
        let h = self.hunger.as_mut().unwrap();
        let mass = h.mass() as f64;
        if h.display_mass < 1. {
            h.display_mass = mass
        }
        h.display_mass += (mass - h.display_mass) * 0.18;
        h.pulse = h.pulse.saturating_sub(1);
        h.warn = h.warn.saturating_sub(1);
        h.echo = h.echo.saturating_sub(1);
        h.hush = h.hush.saturating_sub(1);
        h.thump = h.thump.saturating_sub(1);
        h.rush = h.rush.saturating_sub(1);
        h.wait = h.wait.saturating_sub(1);
        h.rest = h.rest.saturating_sub(1);
        h.level_flash = h.level_flash.saturating_sub(1);
        let mut ready = Vec::new();
        h.buffer.retain_mut(|b| {
            b.life -= 1;
            if b.life == 0 {
                ready.push(*b);
                false
            } else {
                true
            }
        });
        for bite in ready {
            self.swallow(bite)
        }
    }
}

// The hand-built part of the island ends at z=-15. The far side is a
// regular height map. A player structure shields the whole column below it.
const COLS: usize = 41 * 32;
fn col(x: i32, z: i32) -> Option<usize> {
    ((-20..=20).contains(&x) && (-46..=-15).contains(&z))
        .then(|| ((x + 20) * 32 + (z + 46)) as usize)
}
pub fn roof(walls: &[u8], x: i32, z: i32) -> bool {
    (z == -15 && (-4..=1).contains(&x))
        || col(x, z).is_some_and(|i| walls.get(i).copied().unwrap_or(0) > 0)
}
impl Hunger {
    pub fn cover(&mut self, [x, _, z]: Cell, place: bool) {
        if let Some(i) = col(x, z) {
            if i >= self.walls.len() {
                self.walls.resize(i + 1, 0)
            }
            let v = &mut self.walls[i];
            *v = if place {
                v.saturating_add(1)
            } else {
                v.saturating_sub(1)
            };
        }
    }
    pub fn cut(&mut self, pit: &mut crate::quarry::Pit, p: Cell, id: &str) -> bool {
        let [x, y, z] = p;
        let Some(expected) = crate::cove::cove(p) else {
            return false;
        };
        if expected != id {
            return false;
        }
        if z <= -15 {
            let Some(i) = crate::strata::index(p) else {
                return false;
            };
            if pit.gone(i) {
                return false;
            }
            pit.dig(i);
        } else {
            if x.abs() > 10 || !(90..=111).contains(&y) || z > -3 {
                return false;
            }
            let idx = (((x + 10) * 12 + (z + 14)) * 22 + y - 90) as usize;
            if idx / 64 >= self.shore.len() {
                self.shore.resize(idx / 64 + 1, 0)
            }
            let bit = 1u64 << (idx % 64);
            if self.shore[idx / 64] & bit != 0 {
                return false;
            }
            self.shore[idx / 64] |= bit;
        }
        pit.hand += 1;
        if let Some((k, _)) = FOOD.iter().find(|f| f.0 == id).and_then(|f| f.2.ore()) {
            pit.samples |= 1 << k;
        }
        true
    }
    fn wild_point(&mut self, pit: &crate::quarry::Pit, feet: [f64; 3]) -> Option<Cell> {
        let center = V::from(crate::cove::MOUTH);
        let reach = self.reach();
        let key = hash(self.gnaw as u64 + 4150);
        let desired = FOOD[self.wish as usize].2;
        let mut score = f64::MIN;
        let mut choice = None;
        let mut n = 0;
        let [a, b] = Net::Geode.draw(key);
        let trace = V(a as f64 * reach * 0.56, 0., -(0.5 + b as f64 * 0.3) * reach);
        for _ in 0..COLS {
            self.relay = (self.relay + 157) % (COLS as u32);
            let x = self.relay as i32 / 32 - 20;
            let z = self.relay as i32 % 32 - 46;
            if roof(&self.walls, x, z)
                || !pit.clear(x, z, feet)
                || (feet[0] - x as f64 - 0.5).abs() < 2.3 && (feet[2] - z as f64 - 0.5).abs() < 2.3
            {
                continue;
            }
            let Some(p) = pit.surface_at(x, z) else {
                continue;
            };
            let v = V::from(crate::strata::center(p)) - center;
            if v.len() > reach {
                continue;
            }
            let k = crate::strata::natural(p);
            let grade = k.ore().map_or(0., |v| v.1 as f64);
            let s = -(v - trace).len()
                + f64::from(k == desired) * 15.
                + f64::from(k.ore().is_some_and(|(i, _)| i == crate::nets::group(a))) * 6.
                + grade * (1.4 + b as f64);
            if s > score {
                choice = Some(p);
                score = s
            }
            n += 1;
            if n >= 12 {
                break;
            }
        }
        choice
    }
}
impl Game {
    pub fn ravage(&mut self, change: &mut crate::quarry::Change<'_>) {
        let h = self.hunger.as_mut().unwrap();
        if h.level() < 6 || h.gifts < 4 {
            return;
        }
        if h.wild_wait > 0 {
            h.wild_wait -= 1;
            return;
        }
        let age = h.level().min(14);
        let force = Net::Pull.strength(h.stage() as usize, hash(h.gnaw as u64 ^ 0xcb7));
        let base = 36u16 >> (age - 6).min(6);
        let pace = (base as f64 * (1.1 - 0.48 * force)).round() as u16;
        h.wild_wait = pace.saturating_sub(1);
        for j in 0..=age.saturating_sub(12) {
            if !h.room(1) {
                return;
            }
            let Some(pos) = h.wild_point(&self.s.pit, self.pos) else {
                h.wild_wait = 44;
                break;
            };
            let tile = crate::strata::natural(pos);
            let Some(k) = mineral(tile) else { continue };
            if !change(pos, tile, Tile::Air) {
                continue;
            }
            self.s.pit.dig(crate::strata::index(pos).unwrap());
            h.gnaw += 1;
            h.send(
                k,
                Source::Wild,
                V::from(crate::strata::center(pos)),
                j as u16,
            );
            self.tools.burst(pos, tile, true);
            if self.s.active_ticks % 10 == 0 && self.sound == Sound::Quiet {
                self.sound = Sound::Break
            }
        }
    }
}
