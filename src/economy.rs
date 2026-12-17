use crate::{
    lessons::{ERAS, LESSONS, Lesson, UNLOCKS},
    nets::{Net, group, hash},
};
use serde::{Deserialize, Serialize};

pub const FINAL: u8 = 10;
pub const ORE: [&str; 4] = ["Copper", "Quartz", "Amethyst", "Prism"];
pub const ORE_COLOR: [u32; 4] = [0xffffa76d, 0xfff4e8d8, 0xffceacff, 0xff6cf4db];
pub const SLOTS: [&str; 9] = [
    "Mine", "Feed", "Drill", "Price", "Drone", "Orders", "Quarry", "Rig", "Build",
];
pub const WEATHER: [&str; 4] = ["Rich seam", "Sun sale", "Comet dust", "Overdrive"];
pub const GIFTS: [&str; 4] = ["a tip", "charged ore", "a supply drop", "a bright idea"];
pub const PADS: [[f64; 3]; 3] = [[-4.5, 97., -3.5], [5.5, 97., -3.5], [0.5, 97., -8.5]];
pub const HOME: [f64; 3] = [0.5, 97., -3.5];
pub const PAD_NAMES: [&str; 3] = ["West", "East", "North"];
pub const BODY_Y: f64 = 99.15;
pub const MINE_TICKS: u8 = 9;
pub const GUIDE_PAGES: usize = 6;
pub const SCALE_NAMES: [&str; 13] = [
    "", "k", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "Dc", "Ud",
];

/// Three drill doublings and two price doublings per workshop. This keeps
/// currency integral, including past 2^50. No floats determine prices.
pub fn amount(n: u128) -> String {
    if n < 1000 {
        return n.to_string();
    }
    let mut unit = 1u128;
    let mut ix = 0;
    while n / unit >= 1000 && ix + 1 < SCALE_NAMES.len() {
        unit *= 1000;
        ix += 1;
    }
    let main = n / unit;
    let hundredths = (n % unit) / (unit / 100);
    let f = if main >= 100 || hundredths == 0 {
        format!("{main}")
    } else if main >= 10 || hundredths % 10 == 0 {
        format!("{}.{:01}", main, hundredths / 10)
    } else {
        format!("{main}.{hundredths:02}")
    };
    format!("{f}{}", SCALE_NAMES[ix])
}
pub fn a(n: u64) -> String {
    amount(n as u128)
}
pub fn cash(n: u128) -> String {
    format!("{} cr", amount(n))
}
pub fn pretty(n: impl std::fmt::Display) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Save {
    pub version: u8,
    pub tier: u8,
    pub drill: u8,
    pub price: u8,
    pub drones: u8,
    pub credits: u128,
    pub lifetime: u128,
    pub cargo: [u64; 4],
    pub taps: u64,
    pub sold: u64,
    pub feeds: u64,
    pub shipments: u64,
    pub scans: u64,
    pub meals: u16,
    pub jobs: u16,
    pub signals: u16,
    pub lessons: u8,
    pub stars: u8,
    pub active_ticks: u64,
    pub drone_ticks: u32,
    pub work: u64,
    pub ore: u8,
    pub grade: u8,
    pub drought: [u8; 4],
    pub wants: u8,
    pub tastes: [u16; 4],
    pub gifts: [u32; 4],
    pub bonds: u32,
    pub streak: u8,
    pub bonus: u16,
    pub insight: u8,
    pub forecast: u8,
    pub weather_left: u8,
    pub front_in: u8,
    pub front_no: u64,
    pub job_kind: u8,
    pub job_load: u8,
    pub job_mult: u8,
    pub beacon: u8,
    pub surveying: bool,
    pub misses: u16,
    pub total_misses: u32,
    pub last_meal: u8,
    pub appearance: u64,
    #[serde(default, skip_serializing_if = "no_choices")]
    pub choices: [u8; 5],
    #[serde(default, skip_serializing_if = "no_sales")]
    pub sales: u64,
    // Omitting a pristine history also preserves the byte-level checksum
    // of existing 1.0 checkpoints when they are deserialized and checked.
    #[serde(default, skip_serializing_if = "crate::below::History::empty")]
    pub below: crate::below::History,
    #[serde(default, skip_serializing_if = "crate::quarry::Pit::empty")]
    pub pit: crate::quarry::Pit,
    #[serde(default, skip_serializing_if = "crate::orbit::Voyage::empty")]
    pub space: crate::orbit::Voyage,
    #[serde(default, skip_serializing_if = "crate::rig::Rig::empty")]
    pub rig: crate::rig::Rig,
}
fn no_choices(b: &[u8; 5]) -> bool {
    *b == [0; 5]
}
fn no_sales(n: &u64) -> bool {
    *n == 0
}
impl Default for Save {
    fn default() -> Self {
        let mut s = Self {
            choices: [0; 5],
            sales: 0,
            below: Default::default(),
            pit: Default::default(),
            space: Default::default(),
            rig: Default::default(),
            version: 1,
            tier: 0,
            drill: 0,
            price: 0,
            drones: 0,
            credits: 0,
            lifetime: 0,
            cargo: [0; 4],
            taps: 0,
            sold: 0,
            feeds: 0,
            shipments: 0,
            scans: 0,
            meals: 0,
            jobs: 0,
            signals: 0,
            lessons: 0,
            stars: 0,
            active_ticks: 0,
            drone_ticks: 0,
            work: 0,
            ore: 0,
            grade: 0,
            drought: [0; 4],
            wants: 0,
            tastes: [0; 4],
            gifts: [0; 4],
            bonds: 0,
            streak: 0,
            bonus: 0,
            insight: 0,
            forecast: 0,
            weather_left: 0,
            front_in: 25,
            front_no: 0,
            job_kind: 0,
            job_load: 0,
            job_mult: 0,
            beacon: 0,
            surveying: false,
            misses: 0,
            total_misses: 0,
            last_meal: 0,
            appearance: 6108204737921953,
        };
        s.new_job();
        s
    }
}
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Sound {
    #[default]
    Quiet,
    Tap,
    Coin,
    Eat,
    Buy,
    Right,
    Hint,
    Scan,
    Grow,
    Star,
    Sink,
    Maw,
    Pulse,
    Bite,
    Charge,
    Heart,
    Beat,
    Purr,
    Chip,
    Break,
    Place,
    Gem,
    Rotor,
    Ignite,
    Rend,
    Warp,
    Feast,
    Win,
}
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Scene {
    #[default]
    Normal,
    Rig {
        choice: usize,
        slot: usize,
    },
    Lesson {
        choice: usize,
        slot: usize,
        wrong: bool,
    },
    Fork {
        choice: usize,
        recommended: usize,
        slot: usize,
    },
    Result {
        index: usize,
    },
    Lab {
        power: usize,
        base: u64,
        slot: usize,
    },
    Log {
        page: usize,
        slot: usize,
    },
    Record {
        depth: usize,
        slot: usize,
    },
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Input {
    pub slot: usize,
    pub pressed: bool,
    pub down: bool,
    pub back: bool,
    pub pos: [f64; 3],
}
#[derive(Default)]
pub struct Game {
    // None leaves both legacy workshop slots on their original rules.
    pub hunger: Option<crate::hunger::Hunger>,
    pub s: Save,
    pub second: bool,
    pub other_workshop: Option<(u8, u32, u8)>,
    pub switching: bool,
    pub slot: usize,
    pub scene: Scene,
    pub sound: Sound,
    pub note: String,
    pub caption: String,
    pub note_left: u16,
    pub mine_flash: u8,
    pub last_yield: u64,
    pub feeding: u8,
    pub growth: u16,
    pub scout: u8,
    pub cooldown: u8,
    pub wait_for_release: bool,
    pub to_slot: Option<usize>,
    pub dirty: bool,
    pub jumped: bool,
    pub idle_ticks: u16,
    pub thought: Option<(String, String)>,
    pub chat_cooldown: u16,
    pub glow: u8,
    pub star_launch: u8,
    pub store_error: bool,
    pub pos: [f64; 3],
    pub teleport: bool,
    pub reveal: u16,
    pub beat_count: u8,
    pub beat_age: u8,
    pub last_beat: u8,
    pub next_heart: u16,
    pub watching: u8,
    pub joy: crate::joy::Joy,
    pub stolen: u8,
    pub tools: crate::quarry::Tools,
    pub first_flight: bool,
    pub theater: crate::orbit::Theater,
}
impl Save {
    pub fn valid(&self) -> bool {
        self.version == 1
            && self.choices.iter().all(|&c| c <= 2)
            && self.tier <= FINAL
            && self.below.valid(self.tier)
            && self.pit.valid(self.drones)
            && self.space.valid(self)
            && self.rig.valid(self)
            && self.drill <= 30
            && self.price <= 20
            && self.drones <= 10
            && self.drill >= self.tier * 3
            && self.drill <= self.tier * 3 + 3
            && self.price >= self.tier * 2
            && self.price <= self.tier * 2 + 2
            && self.drones >= self.tier
            && self.drones <= self.tier + 1
            && self.ore < 4
            && self.grade < 3
            && self.wants < 4
            && self.last_meal < 4
            && self.forecast < 4
            && self.job_kind < 4
            && self.job_load < 20
            && self.job_load > 0
            && (3..=12).contains(&self.job_mult)
            && self.beacon < 3
            && self.lessons <= 2
            && self.stars <= 40
            && (self.done() || self.stars == 0)
    }
    pub fn done(&self) -> bool {
        self.tier == FINAL
    }
    pub fn exponent(&self) -> u8 {
        self.drill + self.market_power()
    }
    pub fn unit(&self) -> u128 {
        1u128 << self.exponent()
    }
    pub fn scoop(&self) -> u64 {
        1u64 << self.drill
    }
    pub fn drone_load(&self) -> u64 {
        self.scoop() << u8::from(self.below.core == 1)
    }
    pub fn market_power(&self) -> u8 {
        self.price + self.stars
    }
    pub fn price_one(&self) -> u128 {
        1u128 << self.market_power()
    }
    pub fn active(&self, weather: u8) -> bool {
        self.forecast == weather && self.weather_left > 0
    }
    pub fn fork(&self) -> Option<usize> {
        let i = self.tier as usize / 2;
        (self.tier % 2 == 1 && i < self.choices.len() && self.choices[i] == 0).then_some(i)
    }
    pub fn scout_time(&self) -> u8 {
        if self.choices[2] == 2 { 21 } else { 42 }
    }
    pub fn next_yield(&self) -> u64 {
        self.scoop()
            << (self.grade
                + u8::from(self.choices[0] == 1 && self.taps % 4 == 3)
                + u8::from(self.choices[4] == 1)
                + u8::from(self.choices[2] == 1)
                + u8::from(self.active(0))
                + 2 * u8::from(self.below.marked(1))
                + u8::from(self.bonus > 0) * (1 + u8::from(self.tier >= 7)))
    }
    pub fn inventory(&self) -> u64 {
        self.cargo.iter().copied().fold(0, u64::saturating_add)
    }
    pub fn sale_price(&self) -> u128 {
        self.price_one() << (u8::from(self.active(1)) + 2 * u8::from(self.below.marked(0)))
    }
    pub fn manual_price(&self) -> u128 {
        self.sale_price() << u8::from(self.choices[1] == 1 && self.sales % 4 == 3)
    }
    pub fn sale(&self) -> u128 {
        self.inventory() as u128 * self.manual_price()
    }
    pub fn portion(&self) -> u64 {
        1u64 << (3 * self.tier.min(9) + 3)
    }
    pub fn need_meals(&self) -> u16 {
        2 + self.tier as u16 / 2
    }
    pub fn need_orders(&self) -> u16 {
        match self.tier {
            0 => 0,
            1..=3 => 1,
            4..=7 => 2,
            _ => 3,
        }
    }
    pub fn cap(&self, slot: usize) -> u8 {
        (self.tier + 1).min(FINAL)
            * match slot {
                2 => 3,
                3 => 2,
                _ => 1,
            }
    }
    pub fn rank(&self, slot: usize) -> u8 {
        match slot {
            2 => self.drill,
            3 => self.price,
            4 => self.drones,
            _ => 0,
        }
    }
    pub fn cost(&self, slot: usize) -> u128 {
        // The first kit has a fixed price. A better pick cannot move the
        // goalposts on a player who chose to improve it before automating.
        if slot == 4 && self.drones == 0 {
            return 22;
        }
        let t = self.tier as u128;
        self.unit()
            * match slot {
                2 => 8 + 5 * t,
                3 => 13 + 6 * t,
                4 => 22 + 9 * t,
                8 if self.done() => 256,
                8 => 48 + 32 * t + 2 * t * t,
                _ => 0,
            }
    }
    pub fn job_count(&self) -> u64 {
        (self.job_load as u64) << (3 * self.tier.min(9))
    }
    pub fn job_reward(&self) -> u128 {
        self.job_count() as u128
            * self.price_one()
            * (if self.choices[1] == 2 { 2 } else { 1 })
            * (self.job_mult as u128 + if self.tier >= 5 { 3 } else { 0 })
    }
    pub fn job_ok(&self) -> bool {
        self.cargo[self.job_kind as usize] >= self.job_count()
    }
    pub fn needed(&self) -> Option<usize> {
        if self.done() {
            return None;
        }
        if self.drones == 0 {
            return Some(if self.ready_drone() { 4 } else { 6 });
        }
        if self.drill == self.tier * 3 {
            return Some(2);
        }
        if self.meals == 0 {
            return Some(1);
        }
        if self.price == self.tier * 2 {
            return Some(3);
        }
        if self.drones == self.tier {
            return Some(4);
        }
        if self.drill < self.cap(2) {
            return Some(2);
        }
        if self.price < self.cap(3) {
            return Some(3);
        }
        if self.meals < self.need_meals() {
            return Some(1);
        }
        None
    }
    pub fn lesson_id(&self) -> usize {
        self.tier.min(9) as usize * 2 + self.lessons.min(1) as usize
    }
    pub fn lesson(&self) -> &'static Lesson {
        &LESSONS[self.lesson_id()]
    }
    pub fn new_job(&mut self) {
        let key = hash(self.appearance ^ self.shipments ^ ((self.tier as u64) << 32));
        let [size, margin] = Net::Charter.draw(key);
        self.job_load = if size < -0.35 {
            4
        } else if size < 0.35 {
            8
        } else {
            16
        };
        self.job_mult = (6. + margin * 2.5).round().clamp(4., 9.) as u8;
        self.job_kind = group(Net::Geode.draw(key ^ 91)[0]) as u8;
    }
    pub fn pay(&mut self, n: u128) {
        self.credits = self.credits.saturating_add(n);
        self.lifetime = self.lifetime.saturating_add(n);
    }
    fn next_ore(&mut self) {
        let [x, y] = Net::Geode.draw(self.appearance ^ self.taps);
        self.ore = group(x) as u8;
        self.grade = if y < -0.34 {
            0
        } else if y < 0.36 {
            1
        } else {
            2
        };
        for d in &mut self.drought {
            *d = d.saturating_add(1);
        }
        let j = self
            .drought
            .iter()
            .enumerate()
            .max_by_key(|&(_, v)| v)
            .unwrap()
            .0;
        if self.drought[j] >= 10 {
            self.ore = j as u8;
        }
        self.drought[self.ore as usize] = 0;
    }
    pub fn favourite(&self) -> usize {
        let mut fav = self.last_meal as usize;
        for i in 0..4 {
            if self.tastes[i] > self.tastes[fav] {
                fav = i;
            }
        }
        fav
    }
    pub fn mass(&self) -> u32 {
        1 << self.tier
    }
}

impl Game {
    pub fn new(s: Save) -> Self {
        let slot = if s.below.trip.is_some() { 6 } else { 0 };
        let mut g = Self {
            s,
            slot,
            next_heart: 154,
            beat_age: u8::MAX,
            pos: HOME,
            ..Default::default()
        };
        if g.s.space.away {
            g.theater.held = true;
            g.theater.rebuild = true;
            g.theater.lane = g.s.space.haul.as_ref().map_or(0, |h| h.lane);
            if g.s.space.complete() {
                g.theater.closing = crate::orbit::GATE;
            }
            if g.s.space.outcome != 0 {
                g.theater.epilogue = crate::orbit::END_TICK;
            }
            g.target_course();
        }
        g
    }
    pub fn say(
        &mut self,
        main: impl Into<String>,
        sub: impl Into<String>,
        ticks: u16,
        sound: Sound,
    ) {
        self.note = main.into();
        self.caption = sub.into();
        self.note_left = ticks;
        self.sound = sound;
    }
    pub fn select(&mut self, slot: usize) {
        // A confirm that returns to Mine belongs to that menu only.
        // Don't spend a weather charge or break ore with the same press.
        self.wait_for_release = slot == 0;
        self.to_slot = Some(slot);
        self.slot = slot;
        self.scene = Scene::Normal;
        self.scout = 0;
    }
    #[cfg(test)]
    pub fn tick(&mut self, input: Input) {
        self.world_tick(input, &mut |_, _, _| true);
    }
    pub fn world_tick(&mut self, input: Input, change: &mut crate::quarry::Change<'_>) {
        // An aimed strike, a new roof or a recall wins a same-tick race.
        let flying = self.s.space.away;
        self.player_tick(input, change);
        if !self.s.space.away && !flying {
            self.operate_fleet(change);
        }
    }
    fn player_tick(&mut self, input: Input, change: &mut crate::quarry::Change<'_>) {
        self.tools.update();
        self.sound = Sound::Quiet;
        if !input.down || input.pressed {
            self.wait_for_release = false;
        }
        self.jumped = false;
        self.teleport = false;
        self.pos = input.pos;
        self.reveal = self.reveal.saturating_sub(1);
        self.watching = self.watching.saturating_sub(1);
        self.stolen = self.stolen.saturating_sub(1);
        self.beat_age = self.beat_age.saturating_add(1);
        if self.beat_age > 19 {
            self.beat_count = 0;
        }
        self.note_left = self.note_left.saturating_sub(1);
        self.growth = self.growth.saturating_sub(1);
        self.mine_flash = self.mine_flash.saturating_sub(1);
        self.feeding = self.feeding.saturating_sub(1);
        self.glow = self.glow.saturating_sub(1);
        self.star_launch = self.star_launch.saturating_sub(1);
        self.cooldown = self.cooldown.saturating_sub(1);
        self.s.active_ticks = self.s.active_ticks.saturating_add(1);
        self.joy_tick();
        if self.s.space.away {
            self.orbit_tick(input, change);
            return;
        }
        if self.automatic(input) {
            self.lift_off();
            return;
        }
        let trip = self.s.below.trip.is_some();
        if trip || self.s.feeds > 0 {
            self.next_heart = self.next_heart.saturating_sub(1);
            if self.next_heart == 0 {
                let [pace, _] = Net::Pulse.draw(self.s.active_ticks ^ self.s.appearance);
                let depth = crate::below::hungry(&self.s);
                self.next_heart = if trip {
                    (79. + pace * 16.) as u16
                } else {
                    (494. - depth * 329. + pace as f64 * 55.) as u16
                };
                self.watching = if trip { 28 } else { 64 };
                if self.scene == Scene::Normal
                    && (trip || self.s.tier > 0 || self.s.below.dives > 0)
                {
                    self.sound = Sound::Heart;
                }
            }
        }
        if trip {
            self.dive_tick(input);
            return;
        }
        if self.surface(input, change) {
            return;
        }
        let slot = input.slot.min(8);
        self.chat_cooldown = self.chat_cooldown.saturating_sub(1);
        if slot != 0
            || self.scene != Scene::Normal
            || input.pressed
            || input.down
            || input.back
            || self.note_left > 0
            || self.s.feeds == 0
            || self.s.drill == 0
        {
            self.thought = None;
            self.idle_ticks = 0;
        } else {
            self.idle_ticks = self.idle_ticks.saturating_add(1);
            if self.idle_ticks == 98 && self.chat_cooldown == 0 {
                self.thought = Some(crate::companion::thought(&self.s));
                self.chat_cooldown = 840;
            } else if self.idle_ticks > 232 {
                self.thought = None;
            }
        }
        let nudge = |start: usize, raw: usize, count: usize| {
            let change = (raw + 9 - start) % 9;
            if change >= 5 {
                (count - (9 - change) % count) % count
            } else {
                change % count
            }
        };
        if !matches!(self.scene, Scene::Normal) {
            if input.back {
                if matches!(self.scene, Scene::Lab { .. }) {
                    self.scene = Scene::Log { page: 1, slot };
                    return;
                }
                if matches!(self.scene, Scene::Record { .. }) {
                    self.scene = Scene::Log { page: 5, slot };
                    return;
                }
                // The scene keeps track of the physical slot as a dial.
                // The toolbar selection stays on the original action.
                self.select(self.slot);
                self.note_left = 0;
                return;
            }
            match self.scene {
                Scene::Rig {
                    choice,
                    slot: start,
                } => {
                    let next = (choice + nudge(start, slot, 8)) % 8;
                    if choice != next {
                        self.sound = Sound::Tap;
                        self.note_left = 0;
                    }
                    self.scene = Scene::Rig { choice: next, slot };
                    if input.pressed {
                        self.configure(next);
                    }
                }
                Scene::Fork {
                    choice,
                    recommended,
                    slot: start,
                } => {
                    let choice = (choice + nudge(start, slot, 2)) % 2;
                    self.scene = Scene::Fork {
                        choice,
                        recommended,
                        slot,
                    };
                    if input.pressed
                        && let Some(i) = self.s.fork()
                        && self.s.credits >= self.s.cost(8)
                    {
                        self.s.choices[i] = (choice + 1) as u8;
                        self.build();
                    }
                }
                Scene::Lesson {
                    choice,
                    slot: start,
                    wrong,
                } => {
                    let choice = (choice + nudge(start, slot, 3)) % 3;
                    self.scene = Scene::Lesson {
                        choice,
                        slot,
                        wrong,
                    };
                    if input.pressed {
                        self.answer(choice);
                    }
                }
                Scene::Result { .. } => {
                    if input.pressed {
                        self.note_left = 0;
                        if self.s.lessons < 2 {
                            self.scene = Scene::Lesson {
                                choice: 0,
                                slot,
                                wrong: false,
                            };
                        } else {
                            self.select(8);
                        }
                    }
                }
                Scene::Log { page, slot: start } => {
                    let current = (page + nudge(start, slot, GUIDE_PAGES)) % GUIDE_PAGES;
                    self.scene = Scene::Log {
                        page: current,
                        slot,
                    };
                    if input.pressed {
                        if current == 1 {
                            self.scene = Scene::Lab {
                                power: 3,
                                base: 2,
                                slot,
                            };
                        } else if current == 3 && self.s.tier >= 2 {
                            self.select(6);
                            self.survey();
                        } else if current == 4 && !self.s.done() && self.s.lessons < 2 {
                            self.scene = Scene::Lesson {
                                choice: 0,
                                slot,
                                wrong: false,
                            };
                        } else if current == 5 {
                            self.scene = Scene::Record {
                                depth: self.s.tier as usize,
                                slot,
                            };
                        } else {
                            self.select(0);
                        }
                    }
                }
                Scene::Lab {
                    power,
                    base,
                    slot: start,
                } => {
                    let power = (power + nudge(start, slot, 13)) % 13;
                    let base = if input.pressed { 5 - base } else { base };
                    if input.pressed || start != slot {
                        self.sound = Sound::Tap;
                    }
                    self.scene = Scene::Lab { power, base, slot };
                }
                Scene::Record { depth, slot: start } => {
                    let current = (depth + nudge(start, slot, 11)) % 11;
                    if input.pressed && self.s.feeds > 0 {
                        self.select(6);
                        self.enter();
                    } else {
                        self.scene = Scene::Record {
                            depth: current,
                            slot,
                        };
                    }
                }
                _ => {}
            }
            return;
        }
        if slot != self.slot {
            self.note_left = 0;
            self.scout = 0;
            self.slot = slot;
        }
        if input.back {
            if slot == 7 {
                self.note_left = 0;
                self.scene = Scene::Log { page: 1, slot };
            } else if slot == 6 && self.s.surveying {
                self.s.surveying = false;
                self.dirty = true;
                self.select(0);
            } else if slot == 6 && self.s.orbit_ready() {
                self.travel(1, true);
            } else if self.tools.live && slot == 4 && self.s.machines() > 0 {
                self.travel(2, true);
            } else if slot != 0 {
                self.note_left = 0;
                self.select(0);
            } else if self.s.inventory() == 0 && self.tools.live {
                self.travel(1, true);
            } else {
                self.sell();
            }
            return;
        }
        if self.s.surveying {
            let [x, y, z] = PADS[self.s.beacon as usize];
            let pos = input.pos;
            let close =
                (pos[0] - x).powi(2) + (pos[2] - z).powi(2) < 1.32 && (pos[1] - y).abs() < 2.;
            if input.down && slot == 6 {
                self.scout = self.scout.saturating_add(1);
            } else {
                self.scout = 0;
            }
            if close || self.scout >= self.s.scout_time() {
                self.complete_signal();
                return;
            }
        }
        if slot == 0
            && !self.wait_for_release
            && (input.down || input.pressed)
            && self.cooldown == 0
        {
            if self.tools.live && !self.faces_core() && !(input.pressed && self.joy.catchable()) {
                if input.pressed {
                    self.travel(1, true);
                }
                return;
            }
            if self.tools.live {
                if self.tools.core_gap > 0 {
                    return;
                }
                if !change(
                    [0, 97, 0],
                    crate::island::nucleus(self.s.ore),
                    crate::strata::Tile::Air,
                ) {
                    self.tools.core_gap = 1;
                    return;
                }
                self.tools.core_gap = 4;
            }
            self.mine(input.pressed);
            return;
        }
        if !input.pressed {
            return;
        }
        match slot {
            1 => self.feed(),
            4 if self.s.drones == 0 => self.buy_first(),
            4 if self.s.drones >= self.s.cap(4) && self.s.pit.paused => {
                self.s.pit.paused = false;
                self.tools.rescan = 0;
                self.dirty = true;
                self.say("Crew released", "LT on Drone to watch", 39, Sound::Rotor);
            }
            4 if self.s.drones >= self.s.cap(4) && self.tools.live => self.travel(2, true),
            2..=4 => self.buy(slot),
            5 => self.ship(),
            6 if self.s.surveying => {}
            6 if self.s.orbit_ready() => self.lift_off(),
            6 => self.travel(1, true),
            7 => {
                self.note_left = 0;
                self.scene = Scene::Rig {
                    choice: usize::from(self.s.drones > 0),
                    slot,
                };
            }
            8 => self.build(),
            _ => {}
        }
    }

    pub(crate) fn mine(&mut self, pressed: bool) {
        self.mine_flash = 9;
        self.cooldown = MINE_TICKS;
        self.sound = Sound::Tap;
        if pressed && self.joy.catchable() {
            let count = self.joy.prize;
            let price = self.heart_sale();
            self.joy.prize = 0;
            self.dirty = true;
            if let Some(amount) = price {
                self.s.pay(amount);
                self.say(
                    format!("Heart sold   +{}", cash(amount)),
                    format!("No room. You got {count} base hits in cash."),
                    37,
                    Sound::Charge,
                );
            } else {
                self.s.bonus += count;
                self.say(
                    format!("Caught it!  {count} charged hits"),
                    "Pip gave a little back.",
                    29,
                    Sound::Charge,
                );
            }
        }
        let s = &mut self.s;
        // Deliberate taps in a broad, controller-friendly beat window
        // advance a streak. Automatic held strikes keep the normal rate.
        self.beat_count = if pressed && s.taps > 0 && self.beat_age <= 19 {
            self.beat_count.saturating_add(1)
        } else {
            0
        };
        self.beat_age = 0;
        self.last_beat = match self.beat_count {
            0 => 0,
            1..=2 => 1,
            _ => 2,
        };
        if self.last_beat > 0 {
            if self.sound == Sound::Tap {
                self.sound = Sound::Beat;
            }
            s.below.beat = s.below.beat.max(self.beat_count);
        }
        let n = s.next_yield() << self.last_beat;
        self.last_yield = n;
        let k = s.ore as usize;
        s.cargo[k] = s.cargo[k].saturating_add(n);
        if s.below.marked(3) {
            let j = s.job_kind as usize;
            s.cargo[j] = s.cargo[j].saturating_add(s.job_count());
        }
        if s.active(2) {
            let j = s.wants as usize;
            s.cargo[j] = s.cargo[j].saturating_add(s.scoop());
        }
        s.taps = s.taps.saturating_add(1);
        s.bonus = s.bonus.saturating_sub(1);
        s.below.left = s.below.left.saturating_sub(1);
        s.next_ore();
        if s.below.left > 0 {
            s.ore = s.below.lock;
        }
        if s.taps == 1 {
            self.dirty = true;
            self.jumped = true;
        }
        if s.weather_left > 0 {
            s.weather_left -= 1;
        } else {
            s.front_in = s.front_in.saturating_sub(1);
            if s.front_in == 0 {
                s.front_no = s.front_no.saturating_add(1);
                let [x, y] = Net::Weather.draw(s.appearance ^ s.front_no);
                s.forecast = group(x) as u8;
                if s.forecast == 3 && s.drones == 0 {
                    s.forecast = 0;
                }
                if s.forecast == 1 && s.tier < 4 {
                    s.forecast = 2;
                }
                s.weather_left = (12. + 4. * y).round() as u8;
                s.front_in = (36. + 10. * y).round() as u8;
                let line = [
                    "Double yield on every strike",
                    "Sell now for double credits",
                    "Pip's favourite drops too",
                    "Drones cycle twice as fast",
                ][s.forecast as usize];
                let front = WEATHER[s.forecast as usize];
                self.say(front, line, 55, Sound::Scan);
            }
        }
    }
    pub(crate) fn sell(&mut self) {
        let n = self.s.inventory();
        let money = self.s.sale();
        let each = self.s.manual_price();
        if n == 0 {
            self.say(
                "Cargo hold is empty",
                "Hold RT at Mine to gather ore",
                35,
                Sound::Hint,
            );
            return;
        }
        self.s.sales = self.s.sales.saturating_add(1);
        self.s.sold = self.s.sold.saturating_add(n);
        self.s.cargo = [0; 4];
        self.s.pay(money);
        self.dirty = true;
        self.say(
            format!("+{}", cash(money)),
            format!("{} ore  x  {} each", a(n), cash(each)),
            35,
            Sound::Coin,
        );
    }
    pub(crate) fn feed(&mut self) {
        if self.feeding > 0 {
            return;
        }
        let s = &mut self.s;
        let size = s.portion();
        if s.inventory() < size {
            let more = a(size - s.inventory());
            self.say(
                format!("Gather {more} more ore"),
                "LT returns to the block",
                44,
                Sound::Hint,
            );
            return;
        }
        // Eat the desired flavour first, then fill the rest from the biggest pile.
        let wanted = s.wants as usize;
        let hit = s.cargo[wanted] > 0;
        let mut left = size;
        let mut main = 0;
        let mut most = 0;
        for i in 0..5 {
            if left == 0 {
                break;
            }
            let k = if i == 0 {
                wanted
            } else {
                (0..4).max_by_key(|&j| s.cargo[j]).unwrap()
            };
            let n = left.min(s.cargo[k]);
            s.cargo[k] -= n;
            left -= n;
            if n > most {
                most = n;
                main = k;
            }
        }
        s.feeds = s.feeds.saturating_add(1);
        s.meals = s.meals.saturating_add(1);
        s.last_meal = main as u8;
        s.bonds = s.bonds.saturating_add(u32::from(hit));
        s.streak = if hit { s.streak.saturating_add(1) } else { 0 };
        for (i, v) in s.tastes.iter_mut().enumerate() {
            *v = (*v as u32 * 7 / 8) as u16 + if i == main { 100 } else { 0 };
        }
        let key = hash(s.feeds ^ s.appearance ^ s.taps.rotate_left(17));
        s.wants = Net::Appetite.respond(s.favourite(), key) as u8;
        let pending = s.needed().unwrap_or(8);
        let short_order = s.tier > 0 && s.jobs < s.need_orders() && !s.job_ok();
        let need = if s.misses > 0 {
            3
        } else if short_order && s.work > 1 {
            2
        } else if matches!(pending, 2 | 3 | 4 | 8)
            && s.credits.saturating_add(s.sale()) < s.cost(pending)
        {
            0
        } else if s.work > s.taps / 2 {
            2
        } else {
            1
        };
        let mut gift = Net::Instinct.respond(need, key);
        // A second opinion only when a player has been stuck or is missing
        // an entire shipment material. Other meals stay more surprising.
        if gift != need
            && (s.misses > 1 || (need == 2 && short_order && s.cargo[s.job_kind as usize] == 0))
        {
            gift = Net::Instinct.respond(need, hash(key));
        }
        s.gifts[gift] = s.gifts[gift].saturating_add(1);
        let factor = if hit { 2 } else { 1 };
        if hit && s.choices[3] == 1 {
            s.bonus = s.bonus.saturating_add(8).min(60);
        }
        let detail = match gift {
            0 => {
                let tip = s.unit() * 3 * factor;
                s.pay(tip);
                format!("Pip tipped you {}", cash(tip))
            }
            1 => {
                s.bonus = s.bonus.saturating_add(3 * factor as u16).min(60);
                format!("{} charged strikes", s.bonus)
            }
            2 => {
                for b in &mut s.cargo {
                    *b = b.saturating_add((size / 8) * factor as u64);
                }
                if short_order {
                    let j = s.job_kind as usize;
                    s.cargo[j] = s.cargo[j].saturating_add(s.job_count() / 2);
                    format!("Pip found extra {} for the order", ORE[j])
                } else {
                    "Pip shared four kinds of ore".into()
                }
            }
            _ => {
                s.insight = s.insight.saturating_add(factor as u8).min(5);
                s.bonus = s.bonus.saturating_add(2 * factor as u16).min(60);
                "Pip charged your pick".into()
            }
        };
        let quip = if need == 3 && gift == 3 {
            "Let's try the dial again."
        } else if short_order && gift == 2 {
            "I saw the cargo list."
        } else if need == 0 && gift == 0 {
            "A little for the workshop."
        } else if hit && s.streak > 2 {
            "You remembered again!"
        } else if hit {
            "My favourite!"
        } else if need == 3 {
            "Let's work it out together."
        } else {
            [
                "Crunchy.",
                "I saved you a bit.",
                "I like the shiny ones.",
                "A little more, please.",
            ][(key % 4) as usize]
        };
        self.feeding = 16;
        self.reveal = 65;
        self.dirty = true;
        let first = s.feeds == 1;
        let dread = crate::below::hungry(s);
        let quip = crate::companion::meal(s, quip);
        self.delight(if hit { 2 } else { 0 });
        self.say(
            format!("Pip: {quip}"),
            if first {
                "Tap RT on Mine to catch the heart.".into()
            } else {
                detail
            },
            if first { 94 } else { 60 },
            if dread > 0.35 { Sound::Maw } else { Sound::Eat },
        );
    }
    fn buy(&mut self, slot: usize) {
        let s = &mut self.s;
        if s.rank(slot) >= s.cap(slot) {
            self.say(
                "At workshop limit",
                if self.s.done() {
                    "All the machines are complete"
                } else {
                    "Build the next tier to raise it"
                },
                42,
                Sound::Hint,
            );
            return;
        }
        let price = s.cost(slot);
        if s.credits < price {
            let rest = cash(price - s.credits);
            self.say(
                format!("Need {rest} more"),
                "LT to Mine, then LT to sell",
                38,
                Sound::Hint,
            );
            return;
        }
        s.credits -= price;
        let blurb = match slot {
            2 => {
                s.drill += 1;
                format!("2^{} = {} ore per hit", s.drill, a(s.scoop()))
            }
            3 => {
                s.price += 1;
                format!("2^{} = {} each", s.price, cash(s.price_one()))
            }
            _ => {
                s.drones += 1;
                if s.pit.paused {
                    "Crew recalled   /   LT to watch, RT there to resume".into()
                } else {
                    "LT to watch the cut".into()
                }
            }
        };
        self.dirty = true;
        self.jumped = true;
        self.glow = 28;
        self.delight(1);
        self.say(
            format!("{} level {}", SLOTS[slot], self.s.rank(slot)),
            blurb,
            40,
            Sound::Buy,
        );
    }
    pub(crate) fn ship(&mut self) {
        let s = &mut self.s;
        if s.tier == 0 {
            self.say(
                "The docks open at tier 1",
                "Build the copper mill first",
                43,
                Sound::Hint,
            );
            return;
        }
        let k = s.job_kind as usize;
        if !s.job_ok() {
            let n = a(s.job_count() - s.cargo[k]);
            self.say(
                format!("Need {n} more {}", ORE[k]),
                "Scan the quarry for order ore",
                46,
                Sound::Hint,
            );
            return;
        }
        let reward = s.job_reward();
        s.cargo[k] -= s.job_count();
        s.pay(reward);
        s.jobs = s.jobs.saturating_add(1);
        s.shipments = s.shipments.saturating_add(1);
        s.new_job();
        self.dirty = true;
        self.glow = 24;
        self.say(
            format!("Freighter paid {}", cash(reward)),
            "A new order is waiting",
            45,
            Sound::Coin,
        );
    }
    pub(crate) fn survey(&mut self) {
        let s = &mut self.s;
        if s.tier < 2 {
            self.say(
                "Feed Pip once to open the lift",
                "Any kind of ore will do",
                44,
                Sound::Hint,
            );
            return;
        }
        if !s.surveying {
            let [x, y] = Net::Lattice.draw(s.appearance ^ s.scans);
            let mut pad = if y < -0.2 { 2 } else { usize::from(x > 0.) };
            if s.scans > 0 && pad == s.beacon as usize {
                pad = (pad + 1) % 3;
            }
            s.beacon = pad as u8;
            s.surveying = true;
            self.dirty = true;
            self.sound = Sound::Scan;
        }
    }
    fn complete_signal(&mut self) {
        let s = &mut self.s;
        s.scans = s.scans.saturating_add(1);
        let remote = self.scout >= s.scout_time();
        s.signals = s
            .signals
            .saturating_add(if !remote && s.choices[2] == 1 { 2 } else { 1 });
        s.surveying = false;
        let reward = s.unit() * if remote { 6 } else { 18 } * if s.tier >= 6 { 2 } else { 1 };
        s.pay(reward);
        self.scout = 0;
        self.dirty = true;
        self.glow = 36;
        let b = PAD_NAMES[s.beacon as usize];
        self.say(
            format!("{b} signal  +{}", cash(reward)),
            "The beacon sent a packet home",
            45,
            Sound::Scan,
        );
    }
    fn answer(&mut self, choice: usize) {
        let s = &mut self.s;
        let index = s.lesson_id();
        if choice == s.lesson().correct {
            let pay = s.unit() * (8 + 2 * s.tier as u128);
            s.pay(pay);
            s.lessons = (s.lessons + 1).min(2);
            s.misses = 0;
            s.insight = s.insight.saturating_sub(1);
            self.scene = Scene::Result { index };
            self.glow = 35;
            self.say(
                format!("Tuned  +{}", cash(pay)),
                LESSONS[index].example,
                60,
                Sound::Right,
            );
        } else {
            s.misses = s.misses.saturating_add(1);
            s.total_misses = s.total_misses.saturating_add(1);
            if let Scene::Lesson { ref mut wrong, .. } = self.scene {
                *wrong = true;
            }
            self.sound = Sound::Hint;
        }
        self.dirty = true;
    }
    fn build(&mut self) {
        if let Some(slot) = self.s.needed() {
            self.select(slot);
            self.sound = Sound::Scan;
            return;
        }
        let s = &mut self.s;
        let cost = s.cost(8);
        if s.done() && (s.credits < cost || s.stars >= 40) {
            self.scene = Scene::Log { page: 0, slot: 8 };
            return;
        }
        if s.credits < cost {
            let rest = cash(cost - s.credits);
            self.say(
                format!("Still need {rest}"),
                "Sell ore or fill another order",
                45,
                Sound::Hint,
            );
            return;
        }
        if let Some(i) = s.fork() {
            let choice = crate::companion::suggestion(s, i);
            self.scene = Scene::Fork {
                choice,
                recommended: choice,
                slot: 8,
            };
            self.sound = Sound::Scan;
            return;
        }
        s.credits -= cost;
        if s.done() {
            s.stars += 1;
            let star = s.stars;
            self.dirty = true;
            self.glow = 60;
            self.star_launch = 48;
            self.delight(if star == 40 { 3 } else { 2 });
            if star == 40 {
                self.say(
                    "Pip: We made a whole sky!",
                    "40 stars   /   2^90 credits per base strike",
                    156,
                    Sound::Star,
                );
            } else {
                self.say(
                    format!("Star {star} joined the sky"),
                    "Your prices and star costs just doubled",
                    65,
                    Sound::Star,
                );
            }
            return;
        }
        let from = s.mass();
        s.tier += 1;
        s.meals = 0;
        s.jobs = 0;
        s.signals = 0;
        s.lessons = 0;
        s.misses = 0;
        s.surveying = false;
        s.new_job();
        let phase = s.tier as usize;
        let name = ERAS[phase];
        let mass = s.mass();
        let finished = s.done();
        self.growth = if finished { 230 } else { 95 };
        self.delight(3);
        self.dirty = true;
        self.jumped = true;
        self.select(0);
        self.say(
            format!("{name}   {from} -> {mass} kg"),
            UNLOCKS[phase],
            self.growth,
            Sound::Grow,
        );
    }
}
