//! Field engineering. Physical breaks and completed deliveries are the two
//! ways to earn chips. A placement, a menu visit and the renewable nucleus
//! never count. Purchases are separate from the escalating credit economy.
use crate::{
    economy::{Game, Save, Scene, Sound, cash},
    strata::Tile,
};
use serde::{Deserialize, Serialize};

pub const PLAN: u32 = 16;
pub const KITS: [&str; 4] = ["Seam pick", "Rotors", "Crusher", "Steward"];
pub const ROUTES: [&str; 3] = ["Balance", "Market", "Stockpile"];
pub const CAPACITY: u8 = 32;
pub const PACK: u8 = 16;
fn zero(n: &u8) -> bool {
    *n == 0
}
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Rig {
    pub levels: [u8; 4],
    pub route: u8,
    pub auto: bool,
    #[serde(default, skip_serializing_if = "zero")]
    pub surge: u8,
    #[serde(default, skip_serializing_if = "zero")]
    pub packs: u8,
}
impl Rig {
    pub fn empty(&self) -> bool {
        self == &Self::default()
    }
    pub fn spent(&self) -> u8 {
        self.packs
            .saturating_add(self.levels.iter().map(|j| (1u8 << j) - 1).sum())
    }
    pub fn valid(&self, s: &Save) -> bool {
        self.route < 3
            && self.levels.iter().all(|&n| n <= 2)
            && self.surge <= CAPACITY
            && (s.drones > 0 || self.packs == 0 && self.surge == 0)
            && self.spent() <= s.earned()
            && (!self.auto || self.levels[3] > 0)
            && (s.drones > 0 || self.levels[1..] == [0; 3] && self.route == 0)
    }
}
impl Save {
    pub fn earned(&self) -> u8 {
        let hand = (self.pit.hand / 4).checked_ilog2().map_or(0, |n| n + 1);
        let fleet = self.work.checked_ilog2().map_or(0, |n| n + 1);
        (hand + fleet) as u8
    }
    pub fn chips(&self) -> u8 {
        self.earned().saturating_sub(self.rig.spent())
    }
    pub fn ready_drone(&self) -> bool {
        self.drones > 0 || self.pit.hand >= PLAN
    }
    pub fn pick_time(&self, tile: Tile) -> u8 {
        let n = tile.effort(self.drill);
        if self.pit.hand >= 4 {
            n.div_ceil(2).max(2)
        } else {
            n
        }
    }
    pub fn capacity(&self) -> u8 {
        1 << self.rig.levels[0]
    }
    pub fn output(&self) -> u128 {
        1 << (self.rig.levels[2] + u8::from(self.rig.surge > 0))
    }
    pub fn rig_cost(&self, i: usize) -> u8 {
        1 << self.rig.levels[i]
    }
    pub fn rig_effect(&self, i: usize, n: u8) -> String {
        let x = 1u8 << n;
        match i {
            0 => format!("{x} ore blocks per swing"),
            1 => format!("x{x} flight and cutting speed"),
            2 => format!("x{x} fleet yield and salvage"),
            _ if n == 0 => "Manual feeding".into(),
            _ if n == 1 => "Feed Pip from deliveries".into(),
            _ => "Feed Pip and fill orders".into(),
        }
    }
    pub fn first_cost(&self) -> String {
        if self.credits < self.cost(4) && self.credits.saturating_add(self.sale()) >= self.cost(4) {
            "Trade & build".into()
        } else {
            format!("Buy for {}", cash(self.cost(4)))
        }
    }
    pub fn trade_count(&self) -> u64 {
        self.cost(4)
            .saturating_sub(self.credits)
            .div_ceil(self.manual_price()) as u64
    }
}
impl Game {
    /// A field sample overdrives one loaded delivery, even if the aircraft
    /// is already on its way home. Depositing scenery never charges it.
    pub fn energize(&mut self, n: u8) -> u8 {
        if self.s.drones == 0 {
            return 0;
        }
        let add = n.min(CAPACITY - self.s.rig.surge);
        self.s.rig.surge += add;
        add
    }
    pub fn kit(&mut self, i: usize) {
        if i > 0 && self.s.drones == 0 {
            self.say(
                "Needs a drone",
                "Mine 16 blocks by hand first",
                42,
                Sound::Hint,
            );
            return;
        }
        if self.s.rig.levels[i] == 2 {
            self.say("Fully upgraded", "No chips spent", 32, Sound::Scan);
            return;
        }
        let cost = self.s.rig_cost(i);
        if self.s.chips() < cost {
            self.say(
                format!("Costs {cost} chips"),
                "Double your cuts or trips for a chip",
                42,
                Sound::Hint,
            );
            return;
        }
        self.s.rig.levels[i] += 1;
        if i == 3 {
            self.s.rig.auto = true;
        }
        self.dirty = true;
        self.jumped = true;
        self.glow = 30;
        self.delight(1);
        self.say(
            format!("{} installed", KITS[i]),
            self.s.rig_effect(i, self.s.rig.levels[i]),
            35,
            Sound::Buy,
        );
    }
    pub fn configure(&mut self, i: usize) {
        if i == 7 {
            if self.store_error || self.other_workshop.is_none() {
                self.say(
                    "Save unavailable",
                    "Check the workshop files",
                    50,
                    Sound::Hint,
                );
            } else {
                self.switching = true;
            }
            return;
        }
        if i < 4 {
            self.kit(i);
            return;
        }
        if self.s.drones == 0 {
            self.say(
                "Build the first drone",
                "Mine 16 natural blocks",
                35,
                Sound::Hint,
            );
            return;
        }
        if i == 6 {
            if self.s.rig.surge > CAPACITY - PACK {
                self.say("Over half full", "No chip spent", 34, Sound::Hint);
                return;
            }
            if self.s.chips() == 0 {
                self.say(
                    "Needs one chip",
                    "Mine ore to charge for free",
                    34,
                    Sound::Hint,
                );
                return;
            }
            self.s.rig.packs += 1;
            self.energize(PACK);
            self.say(
                "16 double deliveries",
                "A full trip now pays twice",
                40,
                Sound::Charge,
            );
        } else if i == 4 {
            self.s.rig.route = (self.s.rig.route + 1) % 3;
            self.say(
                ROUTES[self.s.rig.route as usize],
                "Delivery route changed",
                30,
                Sound::Scan,
            );
        } else if self.s.rig.levels[3] > 0 {
            self.s.rig.auto = !self.s.rig.auto;
            self.say(
                if self.s.rig.auto {
                    "Steward on"
                } else {
                    "Steward off"
                },
                "Current hold unaffected",
                30,
                Sound::Scan,
            );
        } else {
            self.say(
                "Install a steward first",
                "Choose Steward above",
                35,
                Sound::Hint,
            );
            return;
        }
        self.dirty = true;
    }
    /// Cargo is credited exactly once by land(). Only that event can trigger
    /// this automation. It cannot create free meals or an idle-income loop.
    pub fn tend(&mut self) {
        if !self.s.rig.auto
            || self.s.rig.levels[3] == 0
            || self.s.below.trip.is_some()
            || self.s.space.away
            || self.scene != Scene::Normal
            || self.growth > 0
            || self.feeding > 0
            || self.s.rig.route == 2
            || self.sound != Sound::Quiet
        {
            return;
        }
        if !self.s.done()
            && self.s.meals < self.s.need_meals()
            && self.s.inventory() >= self.s.portion()
        {
            self.feed();
            self.tools.delivery = "Pip ate a meal".into();
        } else if self.s.rig.levels[3] == 2 && self.s.tier > 0 && self.s.job_ok() {
            self.ship();
            self.tools.delivery = "Order shipped".into();
        }
    }

    pub fn buy_first(&mut self) {
        if self.s.drones > 0 {
            return;
        }
        if !self.s.ready_drone() {
            let a = PLAN - self.s.pit.hand;
            let msg = format!("Mine {a} more blocks by hand");
            if self.s.pit.away == 1 {
                self.tools.show(msg, 0xffffd272);
                self.sound = Sound::Hint;
            } else {
                self.say(msg, "RT on Quarry with the pick", 45, Sound::Hint);
            }
            return;
        }
        let cost = self.s.cost(4);
        if self.s.credits < cost && self.s.credits.saturating_add(self.s.sale()) >= cost {
            // Trade the smallest possible amount. Preserve Pip's favourite
            // and rarer material in the hold for the first meals.
            let s = &mut self.s;
            let n = s.trade_count();
            let paid = n as u128 * s.manual_price();
            let mut left = n;
            for k in (0..4)
                .filter(|&k| k != s.wants as usize)
                .chain([s.wants as usize])
            {
                let trade = left.min(s.cargo[k]);
                s.cargo[k] -= trade;
                left -= trade;
            }
            s.sales = s.sales.saturating_add(1);
            s.sold = s.sold.saturating_add(n);
            s.pay(paid);
        }
        if self.s.credits < cost {
            let line = format!(
                "Need {} more",
                cash(cost - self.s.credits.saturating_add(self.s.sale()))
            );
            if self.s.pit.away == 1 {
                self.tools.show(line, 0xffffd272);
                self.sound = Sound::Hint;
            } else {
                self.say(line, "Mine a vein and sell your hold", 45, Sound::Hint);
            }
            return;
        }
        self.s.credits -= cost;
        self.s.drones = 1;
        self.s.pit.paused = false;
        if self.s.work == 0 && self.s.pit.field == [0, 0] && self.s.pit.marker.is_none() {
            // An exposed copper shelf, adjacent to the player's first cut.
            // A player-specified marker always wins.
            self.s.pit.field = [2, -17];
        }
        self.tools.rescan = 0;
        self.travel(2, true);
        self.first_flight = true;
        if self.s.trip_ticks(38) >= 24 {
            self.tools.view = 3;
        }
        self.glow = 32;
        self.jumped = true;
        self.delight(1);
        self.say(
            "Drone 01   /   Online",
            "It mines while you build.",
            86,
            Sound::Grow,
        );
    }
}
