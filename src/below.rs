//! A second, physical floor inside the factory. Game logic only needs the
//! server position and button edges. A run is checkpointed at every gate.
use crate::{
    economy::{Game, Input, Save, Sound, cash},
    nets::{Net, hash},
};
use serde::{Deserialize, Serialize};

// Six gates, three steals and five reflected waves. Feeding the result
// back to Pip can add one last doubling on top.
pub const MAX_POWER: u8 = 6 + 3 + 5;
pub const FLOOR: f64 = 64.;
pub const START: f64 = -16.5;
pub const GATE: f64 = 6.;
pub const X: [f64; 3] = [4.5, 0.5, -3.5]; // Left to right looking south
pub const LANE: [&str; 3] = ["Left", "Middle", "Right"];
pub const AMBER: u32 = 0xffffbf53;
pub const IRIS: u32 = 0xffe5a1ff;
pub const CORAL: u32 = 0xffff6569;
pub const ICE: u32 = 0xff81ffe6;
pub const MARKS: [&str; 4] = ["Gilt", "Fangs", "Swarm", "Echo"];
pub fn gift(mark: u8, s: &Save) -> &'static str {
    if mark == 2 && s.drones == 0 {
        "Fast loan drone"
    } else {
        GIFTS[mark as usize]
    }
}
pub fn levy(hunger: u8) -> u64 {
    match hunger {
        6.. => 2,
        4..=5 => 4,
        _ => 0,
    }
}
pub fn cost_text(hunger: u8) -> String {
    let taken = levy(hunger);
    if taken > 0 {
        format!("Pip eats 1 in {taken} spare loads")
    } else {
        "No drone loads taken".into()
    }
}
pub const GIFTS: [&str; 4] = [
    "Sale price x4",
    "Drill output x4",
    "Drone pace x4",
    "Every hit fills an order",
];
pub const NAMES: [&str; 11] = [
    "First knock",
    "The intake",
    "Spare lungs",
    "Switchboard",
    "The open eye",
    "Sluice",
    "The nest",
    "Choir",
    "Cold sun",
    "The old dock",
    "Behind the smile",
];
// A line recovered at each depth. These are played back in the log.
pub const TAPE: [&str; 11] = [
    "The lift went down with one passenger. Two came up.",
    "Every pipe leads in. Where does the smoke come from?",
    "The pressure gauge moves when Pip breathes.",
    "A second shift just clocked in. All of them are you.",
    "The eye on the left blinked before we installed it.",
    "We stopped the pumps. The walls kept swallowing.",
    "Someone has been making tiny copies of the dock.",
    "The alarm is singing the tune I taught the drill.",
    "It took eight minutes for the last star to go out.",
    "There is a worn patch where you always stand.",
    "The first block was a tooth.",
];

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    pub dives: u32,
    pub given: u32,
    pub depth: u16,
    pub seals: u16,
    pub hunger: u8,
    pub pulls: u32,
    pub best: u8,
    pub lane: u8,
    pub perfect: u32,
    #[serde(default, skip_serializing_if = "zero")]
    pub swallowed: u64,
    // The final recording changes the original block. Another completed
    // run can change it back, without using up a recording.
    #[serde(default, skip_serializing_if = "unbound")]
    pub core: u8,
    pub beat: u8,
    pub traces: [u8; 6],
    pub mark: u8,
    pub lock: u8,
    pub left: u8,
    pub trip: Option<Trip>,
}
fn zero(v: &u64) -> bool {
    *v == 0
}
fn unbound(v: &u8) -> bool {
    *v == 0
}
impl History {
    pub fn unlocks_core(&self, tier: u8) -> bool {
        tier == 10 && self.depth.count_ones() >= 10
    }
    pub fn next_depth(&self, tier: u8) -> u8 {
        if self.depth & (1 << tier) == 0 {
            tier
        } else {
            (0..tier)
                .find(|&d| self.depth & (1 << d) == 0)
                .unwrap_or(tier)
        }
    }
    pub fn core_label(core: u8) -> &'static str {
        match core {
            1 => "Forge core   /   Drone load x2",
            2 => "Living core   /   Heart catch x2",
            _ => "Return with 11 recordings to change the block",
        }
    }
    pub fn empty(&self) -> bool {
        *self == Self::default()
    }
    pub fn valid(&self, tier: u8) -> bool {
        self.depth < 1 << 11
            && (self.core == 0 || (self.core <= 2 && tier == 10 && self.depth == 0x7ff))
            && self.seals & !self.depth == 0
            && self.lane <= 2
            && self.given <= self.dives
            && self.hunger <= 6
            && self.best <= MAX_POWER + 1
            && self.perfect <= self.dives
            && self.left <= 16
            && self.lock < 4
            && self.mark < 4
            && self.traces.iter().all(|&x| x <= 3)
            && self.trip.as_ref().is_none_or(|r| {
                r.row <= rows(tier)
                    && r.power <= MAX_POWER
                    && r.last <= 2
                    && r.aim <= 2
                    && r.aim != r.blocked()
                    && r.blink < 130
                    && r.blink > 60
                    && r.memory <= 3
                    && r.offer < 4
                    && r.flavour < 4
                    && r.wounds <= r.row + u8::from(r.hit)
                    && r.extra <= 3
                    && r.shield <= 40
                    && r.refresh <= 68
            })
    }
    pub fn marked(&self, k: u8) -> bool {
        self.left > 0 && self.mark == k
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trip {
    pub row: u8,   // number of completed rows
    pub power: u8, // 2^power base strikes
    pub last: u8,
    pub aim: u8,
    pub extra: u8,
    pub wounds: u8,
    pub ticks: u16,
    pub shield: u8,
    pub refresh: u8,
    pub blink: u8,
    pub ripple: bool,
    pub hit: bool,
    pub memory: u8,
    pub sleepless: bool,
    pub offer: u8,
    pub flavour: u8,
    #[serde(default, skip_serializing_if = "no_motion")]
    pub approaching: u16,
}
fn no_motion(v: &u16) -> bool {
    *v == 0
}
pub fn rows(tier: u8) -> u8 {
    3 + (tier / 3).min(3)
}
pub fn z(row: u8) -> f64 {
    START + GATE * (row + 1) as f64
}
pub fn lane(x: f64) -> u8 {
    if x > 2.5 {
        0
    } else if x < -1.5 {
        2
    } else {
        1
    }
}
pub fn score(s: &Save, power: u8) -> u128 {
    s.unit() << power.min(MAX_POWER + 1)
}
pub fn hungry(s: &Save) -> f64 {
    let bite = if s.done() {
        0.
    } else {
        (s.meals as f64 / s.need_meals() as f64).min(1.)
    };
    (s.tier as f64 * 0.094
        + 0.07 * bite
        + s.below.hunger as f64 * 0.052
        + (s.feeds > 0) as u8 as f64 * 0.07)
        .min(1.)
}
impl Trip {
    pub fn new(s: &Save) -> Self {
        // The exit's trade is committed before the descent. Loading or
        // walking between the two outlets never changes it.
        let key = hash(s.appearance ^ 0x55ca2973 ^ (s.below.dives as u64) << 33 ^ s.feeds);
        let style = if s.tier > 0 && !s.job_ok() && s.jobs < s.need_orders() {
            3
        } else if s.work > s.taps {
            2
        } else if s.below.beat >= 2 {
            1
        } else {
            0
        };
        let mut r = Self {
            row: 0,
            power: 0,
            last: 1,
            aim: 0,
            extra: 0,
            wounds: 0,
            ticks: 0,
            shield: 0,
            refresh: 0,
            blink: 0,
            ripple: false,
            hit: false,
            memory: 0,
            approaching: 0,
            sleepless: false,
            offer: Net::Instinct.respond(style, key) as u8,
            flavour: Net::Appetite.respond(s.favourite(), hash(key)) as u8,
        };
        r.plan(s);
        r
    }
    fn plan(&mut self, s: &Save) {
        // Reflex uses the previous run's choice at this gate. If there
        // is no history yet, it uses the preceding pickup. Both choices
        // are signalled for the full approach. Outcome 3 keeps the eye open.
        let seed = hash(
            s.appearance
                ^ (s.below.dives as u64).rotate_left(29)
                ^ (s.tier as u64) << 16
                ^ self.row as u64,
        );
        self.memory = s.below.traces.get(self.row as usize).copied().unwrap_or(0);
        let prev = if self.memory > 0 {
            self.memory - 1
        } else if self.row == 0 {
            s.below.lane
        } else {
            self.last
        };
        let prediction = Net::Reflex.respond(prev as usize, seed) as u8;
        self.aim = if prediction < 3 { prediction } else { prev };
        self.sleepless = prediction == 3 && s.tier >= 2;
        if self.row == 0 && s.below.dives == 0 {
            self.aim = 0;
            self.sleepless = false;
        }
        let [pace, _] = Net::Pulse.draw(seed);
        self.blink = (88. + 16. * pace).round() as u8;
        self.ticks = 0;
        self.approaching = 0;
        self.ripple = false;
        self.hit = false;
    }
    pub fn blocked(&self) -> u8 {
        let dead = if self.row == 0 { 2 } else { self.last };
        if dead == self.aim {
            (dead + 2) % 3
        } else {
            dead
        }
    }
    pub fn gold(&self) -> u8 {
        3 - self.blocked() - self.aim
    }
    pub fn end(&self, s: &Save) -> bool {
        self.row >= rows(s.tier)
    }
    pub fn target(&self) -> f64 {
        z(self.row)
    }
    pub fn blink_left(&self) -> u8 {
        if self.sleepless {
            return 0;
        }
        // A quiet window during each breath. The first approach is slow.
        let len = self.blink.max(62);
        let at = (self.ticks % len as u16) as u8;
        if at >= len - 30 { len - at } else { 0 }
    }
    pub fn safe(&self) -> bool {
        self.shield > 0 || self.blink_left() > 0
    }
    pub fn wave(&self, s: &Save) -> bool {
        !self.end(s)
            && s.tier >= 3
            && self.row > 0
            && (self.row % 2 == 1 || s.tier >= 8)
            && !self.ripple
    }
    pub fn wave_z(&self, s: &Save) -> f64 {
        // A single approaching ridge. It cannot drain more than one point,
        // even when standing in the wave or pausing the game for a while.
        let delay = if s.tier >= 7 { 3. } else { 7. };
        self.target() + 0.6
            - ((self.approaching as f64 - delay).max(0.) * (0.16 + 0.009 * s.tier as f64)).min(10.)
    }
    pub fn outlet(&self, p: [f64; 3]) -> Option<u8> {
        if (p[2] - self.target()).abs() > 1.86 || (p[1] - FLOOR).abs() > 2. {
            return None;
        }
        if (p[0] - 4.0).abs() <= 1.85 {
            Some(0)
        } else if (p[0] + 3.).abs() <= 1.85 {
            Some(1)
        } else {
            None
        }
    }
    pub fn at(&self, p: [f64; 3]) -> Option<u8> {
        let k = lane(p[0]);
        // Don't miss a pickup by leaning against the far wall of a row.
        if (p[0] - X[k as usize]).abs() < 1.78
            && (p[2] - self.target()).abs() < 1.82
            && (p[1] - FLOOR).abs() < 2.15
            && k != self.blocked()
        {
            Some(k)
        } else {
            None
        }
    }
    pub fn home(&self) -> [f64; 3] {
        [X[self.last as usize], FLOOR, self.target() - GATE]
    }
}
impl Game {
    pub fn enter(&mut self) {
        if self.s.feeds == 0 || self.s.below.trip.is_some() {
            return;
        }
        self.s.surveying = false;
        self.s.below.trip = Some(Trip::new(&self.s));
        self.scout = 0;
        self.note_left = 0;
        self.growth = 0;
        self.joy = Default::default();
        self.thought = None;
        self.select(6);
        self.teleport = true;
        self.dirty = true;
        self.sound = Sound::Sink;
    }
    fn finish_dive(&mut self, r: &Trip, give: bool) {
        let s = &mut self.s;
        // A late starter can still hear every earlier recording.
        let depth = s.below.next_depth(s.tier);
        let sent = 1u16 << depth;
        let fresh = s.below.depth & sent == 0;
        let boost = if give { 0 } else { 6 + s.tier as u16 };
        let power = r.power + u8::from(give);
        let reward = score(s, power);
        let h = &mut s.below;
        h.depth |= sent;
        if h.depth == 0x7ff && s.tier == 10 {
            h.core = 1 + u8::from(give);
        }
        let core = h.core;
        if give {
            h.seals |= sent
        } else {
            h.seals &= !sent
        }
        h.dives = h.dives.saturating_add(1);
        h.given = h.given.saturating_add(u32::from(give));
        h.mark = r.offer;
        h.lock = r.flavour;
        h.left = if give { 16 } else { 0 };
        h.hunger = if give {
            (h.hunger + 2).min(6)
        } else {
            h.hunger.saturating_sub(1)
        };
        h.best = h.best.max(power);
        h.lane = r.last;
        h.perfect = h.perfect.saturating_add(u32::from(r.wounds == 0));
        s.pay(reward);
        if give {
            s.ore = r.flavour;
        } else {
            s.ore = s.job_kind;
        }
        s.bonus = (s.bonus.saturating_add(boost)).min(60);
        if s.tier >= 2 {
            s.scans = s.scans.saturating_add(1);
            s.signals = s
                .signals
                .saturating_add(if s.choices[2] == 1 { 2 } else { 1 });
        }
        let k = s.job_kind as usize;
        if !give {
            // Returning power to the forge also supplies the next shipment.
            s.cargo[k] = s.cargo[k].saturating_add(s.job_count());
        }
        let outcome = if give {
            "Pip took a piece of the lift."
        } else {
            "Drill charged. Order ore delivered."
        };
        let tier = depth as usize;
        self.select(0);
        self.teleport = true;
        self.dirty = true;
        self.reveal = if give { 130 } else { 68 };
        if give {
            self.delight(3);
        }
        self.say(
            format!(
                "{}   2^{}   +{}",
                if give { "Pip" } else { "Forge" },
                power,
                cash(reward)
            ),
            if fresh {
                TAPE[tier]
            } else if core > 0 {
                History::core_label(core)
            } else {
                outcome
            },
            if fresh { 126 } else { 80 },
            if give { Sound::Maw } else { Sound::Right },
        );
    }
    pub fn dive_tick(&mut self, input: Input) {
        let mut r = self.s.below.trip.take().expect("in transit");
        self.thought = None;
        if input.back {
            self.select(0);
            self.teleport = true;
            self.dirty = true;
            self.say(
                "Back on deck",
                "No cargo spent. Dive again any time.",
                53,
                Sound::Scan,
            );
            return;
        }
        let p = input.pos;
        if p[1] < FLOOR - 1.
            || p[1] > FLOOR + 5.
            || p[0].abs() > 8.
            || p[2] < START - 5.
            || p[2] > r.target() + 3.
        {
            self.teleport = true;
            self.s.below.trip = Some(r);
            return;
        }
        r.shield = r.shield.saturating_sub(1);
        r.refresh = r.refresh.saturating_sub(1);
        // Keep blinking when a player leaves the game open at a gate.
        r.ticks = (r.ticks % r.blink.max(62) as u16) + 1;
        if r.end(&self.s) {
            if input.pressed {
                if let Some(gate) = r.outlet(p) {
                    self.finish_dive(&r, gate == 1);
                    return;
                }
                self.say(
                    "Walk into a ring first",
                    "Left feeds the forge. Right feeds Pip.",
                    32,
                    Sound::Hint,
                );
            }
            self.s.below.trip = Some(r);
            return;
        }
        if input.pressed && r.refresh == 0 {
            r.shield = 40;
            r.refresh = 68;
            self.sound = Sound::Pulse;
        }
        if r.wave(&self.s) {
            // Planning at the previous socket is safe for as long as the
            // player wants. The wave wakes when they approach the next one.
            if p[2] > r.target() - 4.50 || r.approaching > 0 {
                r.approaching = r.approaching.saturating_add(1);
            }
            let gap = r.wave_z(&self.s) - p[2];
            if r.shield > 0 && gap < 3.2 && gap > -1. {
                r.ripple = true;
                let full = r.power == MAX_POWER;
                r.power = (r.power + 1).min(MAX_POWER);
                self.dirty = true;
                self.say(
                    if full {
                        "Wave reflected   /   Full"
                    } else {
                        "Wave reflected   x2"
                    },
                    "The pulse sent it back",
                    24,
                    Sound::Right,
                );
            } else if gap <= 0.38 {
                r.ripple = true;
                if p[1] > FLOOR + 0.50 || gap < -2. {
                    self.say("Clean jump", "The shadow passed under you", 23, Sound::Scan);
                } else {
                    r.hit = true;
                    r.wounds += 1;
                    r.power = r.power.saturating_sub(1);
                    self.say(
                        if r.power == 0 {
                            "Wave caught you   /   1 spark left"
                        } else {
                            "The wave halved your sparks"
                        },
                        "RT sends the next one back",
                        30,
                        Sound::Bite,
                    );
                }
                self.dirty = true;
            }
        }
        if let Some(k) = r.at(p) {
            let stolen = k == r.aim;
            let bitten = stolen && !r.safe();
            let extra = stolen && !bitten && r.extra < 3;
            if bitten {
                if !r.hit {
                    r.wounds += 1
                }
                self.say(
                    "It swallowed that charge",
                    "Pulse or wait until the eye shuts",
                    32,
                    Sound::Bite,
                );
            } else {
                let plus = 1 + u8::from(extra);
                if extra {
                    r.extra += 1
                }
                let prev = r.power;
                r.power = (r.power + plus).min(MAX_POWER);
                let delta = r.power - prev;
                let line = if delta == 0 {
                    "Charge full".into()
                } else {
                    format!(
                        "{} x {} = {} sparks",
                        1u32 << prev,
                        1 << delta,
                        1u32 << r.power
                    )
                };
                self.say(
                    line,
                    if stolen {
                        "The eye looked away."
                    } else {
                        "The gate opened."
                    },
                    20,
                    Sound::Charge,
                );
            }
            if stolen && !bitten {
                self.s.below.pulls = self.s.below.pulls.saturating_add(1);
            }
            self.s.below.traces[r.row as usize] = k + 1;
            r.row += 1;
            r.last = k;
            r.plan(&self.s);
            self.dirty = true;
        }
        self.s.below.trip = Some(r);
    }
}
