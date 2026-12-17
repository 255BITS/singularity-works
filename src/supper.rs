//! Physical offerings and the progression from a gift to a feeding frenzy.
use crate::{
    cove,
    economy::{Game, Input, Sound},
    geometry::*,
    hunger::*,
    island,
    nets::{Net, hash},
    strata, worlds,
};
use mod_api::{ItemStack, PlayerRef, ServerHost};
fn pick(host: &mut dyn ServerHost, player: PlayerRef) -> Result<(), String> {
    let stack=host.item_from_snbt(r#"{id:"minecraft:diamond_pickaxe",count:1,components:{"minecraft:enchantments":{"minecraft:silk_touch":1},"minecraft:unbreakable":{}}}"#)
        .ok_or("Could not prepare the Silk Touch pick.")?;
    player
        .give_stack(host, stack)
        .map_err(|_| "Could not equip pick.".into())
}
pub fn open(
    host: &mut dyn ServerHost,
    s: crate::economy::Save,
    mut h: Hunger,
) -> Result<Game, String> {
    let mut g = Game::new(s);
    if !h.born {
        let player = host
            .players()
            .server_players()
            .first()
            .copied()
            .ok_or("Waiting for a player")?;
        cove::plant(host)?;
        cove::enter(host, false);
        pick(host, player)?;
        g.s.pit.visited = true;
        g.s.pit.away = 1;
        h.born = true;
    } else if h.on_planet() {
        if !host
            .players()
            .server_players()
            .first()
            .and_then(|p| p.entity().position(host))
            .is_some_and(|pos| crate::planet::on_deck(pos) || crate::planet::above_world(pos))
        {
            crate::planet::stand(host);
        }
    } else if g.s.space.away {
        worlds::manifest(host, &g.s.space)?;
        worlds::bridge(host)?;
        if !host
            .players()
            .server_players()
            .first()
            .and_then(|p| p.entity().position(host))
            .is_some_and(worlds::on_bridge)
        {
            worlds::arrive(host);
        }
    }
    h.display_mass = h.mass() as f64;
    if h.gifts < 4
        && let Some(b) = h.buffer.iter().find(|b| b.source == Source::Gift)
    {
        h.hush = b.life.saturating_add(8).min(255) as u8;
    }
    g.first_flight = g.s.drones != 0 && g.s.work == 0;
    g.hunger = Some(h);
    Ok(g)
}
pub fn forward(g: &Game) -> V {
    direction(g.tools.yaw, g.tools.pitch)
}
pub fn direction(yaw: f32, pitch: f32) -> V {
    let (s, c) = (yaw as f64).to_radians().sin_cos();
    let (p, q) = (pitch as f64).to_radians().sin_cos();
    V(-s * q, -p, c * q)
}
pub fn facing(g: &Game) -> bool {
    let h = g.hunger.as_ref().unwrap();
    let eye = V::from(g.pos) + Y * 1.48;
    let dist = h.head(eye, 0.) - eye;
    let dir = forward(g);
    let anchor = V::from(cove::MOUTH) - eye;
    anchor.len() < 4.95 && (dist.len() < 1.15 || dist.norm().dot(dir) > 0.69)
}
pub fn kind(host: &dyn ServerHost, stack: &ItemStack) -> Option<u8> {
    if stack.components().is_some() || stack.provenance_flagged() {
        return None;
    }
    food(&stack.item().id(host))
}
// Only voluntary offerings ever give preference to a selected stack as a
// rule. An automatic raid scores the actual available stacks in the context
// predicted by Forage. No tools, armour or items with custom data qualify.
pub(crate) fn priority(h: &Hunger, offer: Offer, held: u32, manual: bool) -> u32 {
    let selected = held == offer.slot;
    let wanted = flavor(offer.kind) == h.wish;
    if manual {
        return if selected {
            4
        } else if wanted {
            3
        } else {
            1
        };
    }
    let policy = Net::Forage.respond(
        h.stage() as usize,
        hash(h.launched as u64 ^ (h.tastes as u64) << 27),
    );
    let n = offer.count.min(64);
    let preferred = match policy {
        0 => {
            if wanted {
                128 + n
            } else {
                n
            }
        }
        1 => 2 * n + u32::from(wanted),
        2 => {
            if selected {
                128
            } else {
                n + u32::from(wanted) * 64
            }
        }
        _ => 65 - n,
    };
    preferred + 1
}
fn choose(
    host: &dyn ServerHost,
    player: PlayerRef,
    h: &Hunger,
    manual: bool,
) -> (Option<(Offer, ItemStack)>, bool) {
    let held = player.selected_slot(host).unwrap_or(0) as u32;
    let mut has_pick = false;
    let mut result = None;
    let mut best = 0;
    for (slot, stack) in player.inventory_slots(host).unwrap_or_default() {
        if slot > 35 {
            continue;
        }
        if stack.item().id(host).ends_with("_pickaxe") {
            has_pick = true
        }
        let Some(k) = kind(host, &stack) else {
            continue;
        };
        let offer = Offer {
            slot,
            kind: k,
            count: stack.count(),
        };
        let score = priority(h, offer, held, manual);
        if score > best {
            result = Some((offer, stack));
            best = score;
        }
    }
    (result, has_pick)
}
pub fn take_one(mut s: ItemStack) -> Option<ItemStack> {
    if s.count() == 1 {
        return None;
    }
    s.set_count(s.count() - 1).expect("positive smaller stack");
    Some(s)
}
fn from_hand(g: &Game) -> V {
    let f = forward(g);
    let eye = V::from(g.pos) + Y * 1.58;
    eye + f * 1.46 + f.cross(Y).norm() * 0.62 - Y * 0.34
}
pub fn action(g: &mut Game, host: &mut dyn ServerHost, p: PlayerRef, input: Input) {
    let here = facing(g);
    let crouch = p.entity().is_shift_key_down(host).unwrap_or(false);
    let hand = from_hand(g);
    let h = g.hunger.as_mut().unwrap();
    h.close = here;
    h.crouch = crouch;
    if h.busy || h.crouch {
        return;
    }
    let press = input.back && here;
    let auto = !crouch && h.gifts >= 4 && h.range(input.pos) <= h.reach() && h.wait == 0;
    if !here && !auto {
        h.offer = None;
        return;
    }
    let (mut item, has_pick) = choose(host, p, h, here);
    h.offer = item.as_ref().map(|v| v.0);
    h.missing = !has_pick;
    h.invitation = here
        && !h.missing
        && h.allow_planet()
        && p.inventory_slots(host).is_some_and(|bag| {
            bag.into_iter().any(|(slot, stack)| {
                slot as usize == input.slot && stack.item().id(host).ends_with("_pickaxe")
            })
        });
    if press && h.invitation {
        crate::garden::begin(g, host, input.slot);
        return;
    }
    if here && input.pressed {
        if !has_pick {
            let _ = pick(host, p);
        } else {
            if h.bought >= 10 {
                h.return_slot = input.slot.min(8) as u8
            }
            g.engineer()
        }
        return;
    }
    if h.rest > 0 || !h.room(1) || (!press && !auto) {
        return;
    }
    if h.gifts < 4 && !h.buffer.is_empty() {
        return;
    }
    if !press && here {
        item = choose(host, p, h, false).0;
    }
    if let Some((offer, stack)) = item {
        if p.set_inventory_slot(host, offer.slot, take_one(stack))
            .is_err()
        {
            return;
        }
        h.send(
            offer.kind,
            if press { Source::Gift } else { Source::Pack },
            hand,
            0,
        );
        h.wait = h.pace();
        if press {
            h.rest = if h.gifts < 4 { 28 } else { 6 }
        }
        if press || h.pace() >= 10 {
            g.sound = Sound::Eat;
            h.gesture = h.buffer.last().map(|b| (Sound::Eat, b.seed()));
        }
        h.offer = choose(host, p, h, true).0.map(|v| v.0);
    } else if press {
        g.sound = Sound::Hint
    }
}
impl Game {
    pub fn bridge_ready(&self) -> bool {
        self.hunger.as_ref().is_some_and(|h| {
            h.bought >= 10
                && (h.level() >= 14 || self.s.space.offered > 0 || self.tools.survey.empty)
        })
    }
    pub fn engineer(&mut self) {
        let bridge = self.bridge_ready();
        let h = self.hunger.as_mut().unwrap();
        if h.credits < h.price() || (h.bought == 2 && (self.s.pit.hand < 16 || h.gifts < 4)) {
            self.sound = Sound::Hint;
            return;
        }
        if h.bought >= 10 {
            if !bridge {
                self.say("Eat the island first.", "", 55, Sound::Hint);
                return;
            }
            self.s.pit.away = 0;
            self.tools.bore.stop();
            self.lift_off();
            return;
        }
        let name = h.name();
        h.credits -= h.price();
        h.bought += 1;
        self.s.drones = drones(h.bought);
        self.tools.rescan = 0;
        self.first_flight = self.s.drones > 0 && self.s.work == 0;
        if h.bought == 3 {
            // This face has exposed ore and a clear sightline from the
            // nest. Leave the actual address to Prospector.
            self.s.pit.field = [2, -17];
        }
        self.s.rig.levels[1] = rotors(h.bought);
        let tech = h.bought;
        self.delight(1);
        self.joy.prize = 0;
        if tech == 3 {
            self.say(
                "I grew us a hand.",
                "Hold LT with your pick.",
                80,
                Sound::Buy,
            );
        } else if tech == 10 {
            self.say(
                "128 hands. Eat the island.",
                "Hold LT. Every fourth bite doubles.",
                84,
                Sound::Feast,
            );
        } else {
            self.say(format!("{name} online"), "", 33, Sound::Buy)
        }
    }
}
pub fn tick(g: &mut Game, host: &mut dyn ServerHost, p: PlayerRef, input: Input) {
    g.pos = input.pos;
    g.s.active_ticks += 1;
    g.sound = Sound::Quiet;
    g.hunger.as_mut().unwrap().gesture = None;
    g.note_left = g.note_left.saturating_sub(1);
    g.feeding = g.feeding.saturating_sub(1);
    g.tools.update();
    g.joy_tick();
    // The first few drone flights give the networks time to map the
    // planet. A late save gets the same staged preparation on resume.
    if g.hunger.as_ref().unwrap().bought >= 3 && !crate::planet::ready() {
        g.tools.geology.warm();
    }
    if g.gardening() {
        crate::garden::step(g, host, input);
        return;
    }
    if g.s.space.away {
        if g.hunger.as_ref().unwrap().busy {
            g.tools.bore.stop();
        }
        g.orbit_tick(input, &mut |pos, was, to| {
            island::change(host, pos, was, to)
        });
        if !g.s.space.away {
            cove::enter(host, true);
            g.tools.bore.stop();
            g.s.pit.away = 1;
            g.tools.warp = None;
            g.to_slot = g.hunger.as_ref().map(|h| h.return_slot as usize);
        }
        return;
    }
    if g.pos[1] < 78.0 {
        cove::enter(host, true);
        return;
    }
    let level = host.level("minecraft:overworld").unwrap();
    let h = g.hunger.as_mut().unwrap();
    for (pos, old) in std::mem::take(&mut h.pending) {
        let Some(now) = level.block_state(host, pos) else {
            continue;
        };
        if let Some(was) = old {
            if now == was {
                continue;
            }
            let name = host.block_state_string(was).unwrap_or_default();
            let id = name.split('[').next().unwrap_or_default();
            let name = id.strip_prefix("minecraft:").unwrap_or(id);
            if h.cut(&mut g.s.pit, pos, name) {
                let tile = FOOD
                    .iter()
                    .find(|f| f.0 == name)
                    .map_or(strata::Tile::Rock, |f| f.2);
                g.sound = if tile.ore().is_some()
                    || matches!(tile, strata::Tile::Gold | strata::Tile::Coal)
                {
                    Sound::Gem
                } else {
                    Sound::Chip
                };
                h.gesture = Some((g.sound, crate::haul::fracture_key(pos)));
                g.tools.burst(pos, tile, false);
            } else {
                h.cover(pos, false)
            }
        } else if Some(now) != host.block_state_id("air") {
            h.cover(pos, true)
        }
    }
    g.digest_tick();
    action(g, host, p, input);
    if g.gardening() {
        return;
    }
    if !g.s.space.away {
        loose(g, host);
        let fire = g.tools.bore.held
            && g.hunger.as_ref().unwrap().bought >= 3
            && p.inventory_slots(host).is_some_and(|bag| {
                bag.into_iter().any(|(slot, stack)| {
                    slot as usize == input.slot && stack.item().id(host).ends_with("_pickaxe")
                })
            });
        let mut change = |p, from, to| island::change(host, p, from, to);
        if g.drill_tick(fire, &mut change) {
            cove::enter(host, true);
            return;
        }
        g.operate_fleet(&mut change);
        g.ravage(&mut change);
    }
}

// A magnet nudges loose native drops. Horizon still performs the pickup.
// Pip's longer reach can intercept unattended items, one unit per journey.
fn loose(g: &mut Game, host: &mut dyn ServerHost) {
    let h = g.hunger.as_mut().unwrap();
    if h.busy || h.crouch || g.s.active_ticks % 3 != 0 || (h.bought < 2 && h.level() < 5) {
        return;
    }
    let Some(level) = host.level("minecraft:overworld") else {
        return;
    };
    let Some(drops) = level.item_entities(host) else {
        return;
    };
    for (entity, stack) in drops.into_iter().take(80) {
        let Some(k) = kind(host, &stack) else {
            continue;
        };
        let Some(pos) = entity.position(host) else {
            continue;
        };
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let age = item.age(host).unwrap_or(0);
        if age < 4 || item.pickup_delay(host).is_none_or(|v| v > 10) {
            continue;
        }
        let diff = V::from(g.pos) + Y * 0.78 - V::from(pos);
        if h.bought >= 2 && diff.len() < if h.boost(1) { 10.1 } else { 6.75 } {
            let v = diff.norm() * (diff.len() * 0.22).clamp(0.09, 0.52);
            entity.set_velocity(host, (v + Y * 0.078).arr());
        } else if h.gifts >= 4
            && h.level() >= 5
            && age > 20
            && h.wait == 0
            && h.room(1)
            && (V::from(pos) - V::from(cove::MOUTH)).len() <= h.reach()
        {
            let ok = match take_one(stack) {
                None => entity.discard(host),
                Some(rest) => item.set_stack(host, rest).unwrap_or(false),
            };
            if ok {
                h.send(k, Source::Ground, V::from(pos), 0);
                h.wait = h.pace();
            }
        }
    }
}
