//! Singularity Works, an opt-in integrated single-player Horizon game mode.
//! Controller intentions flow to the simulation at 20 Hz. Drawing only reads
//! the resulting state and has no effect on payouts or model selection.
mod audio;
mod below;
mod chorus;
mod companion;
mod cosmic;
mod cove;
mod depths;
#[cfg(test)]
mod dive_tests;
mod drill;
mod economy;
mod excavation;
mod fleet;
mod garden;
#[cfg(test)]
mod garden_tests;
mod garden_view;
mod geometry;
mod haul;
mod hud;
mod hunger;
#[cfg(test)]
mod hunger_tests;
mod island;
mod joy;
mod lessons;
mod motion;
mod nerve;
mod nets;
mod orbit;
#[cfg(test)]
mod orbit_tests;
mod pip;
mod planet;
#[cfg(test)]
mod playtests;
mod quarry;
#[cfg(test)]
mod quarry_tests;
mod rig;
mod siphon;
mod sky;
mod storage;
mod strata;
mod supper;
mod swarm;
#[cfg(test)]
mod swarm_tests;
mod worlds;

use economy::{Game, Input, Sound};
use mod_api::{
    ClickInput, ClientClickInputEvent, ClientHost, ClientTickPostEvent, GuiRenderPostEvent, Hooks,
    HudMode, ServerHost, ServerStartingEvent, ServerStoppedEvent, ServerStoppingEvent,
    ServerTickEvent, ServerTickPhase, SubmitCustomGeometryEvent,
};
use std::sync::Mutex;

#[derive(Default)]
struct Session {
    checked: bool,
    game: Option<Game>,
    parked: Option<economy::Save>,
    seq: u64,
    error: Option<String>,
    input: Input,
    wait_neutral: bool,
    edge: bool,
    back_edge: bool,
    age: u64,
    sound: Option<(Sound, u64)>,
    // Buttons already down while entering or leaving the offering circle
    // cannot leak through as a purchase or as a block placement.
    lock_left: bool,
    lock_right: bool,
    saved_hud: Option<HudMode>,
    // Only the studio build can collect a sound cue sheet. Horizon exports
    // silent video. This lets the test mixer reproduce the same notes.
    cues: String,
}
impl Session {
    fn open(&mut self, host: &mut dyn ServerHost) {
        let Some(seed) = host.level("minecraft:overworld").and_then(|l| l.seed(host)) else {
            return;
        };
        self.checked = true;
        if seed == storage::SEED && storage::is_cove(host.world_data_files()) {
            match storage::load_cove(host) {
                Ok((seq, s, h)) => {
                    self.seq = seq;
                    match supper::open(host, s, h) {
                        Ok(g) => self.game = Some(g),
                        Err(e) => self.error = Some(e),
                    }
                }
                Err(_) => {
                    self.error = Some("Cannot read the cove. The island is protected.".into())
                }
            }
            return;
        }
        if seed != storage::SEED || !storage::marked(host.world_data_files()) {
            return;
        }
        let a = storage::load(host, false);
        let b = storage::load(host, true);
        let (second, (seq, s, backup), other) = match (a, b) {
            (Ok(a), Ok(b)) if b.0 > a.0 => (true, b, Some(a.1)),
            (Ok(a), Ok(b)) => (false, a, Some(b.1)),
            (Ok(a), Err(_)) if a.0 > 0 => (false, a, None),
            (Err(_), Ok(b)) if b.0 > 0 => (true, b, None),
            _ => {
                self.error = Some("Could not read the world checkpoints.".into());
                return;
            }
        };
        self.seq = seq;
        self.parked = other;
        self.arrive(host, s, second, backup);
    }
    fn arrive(&mut self, host: &mut dyn ServerHost, s: economy::Save, second: bool, backup: bool) {
        let mut g = Game::new(s);
        g.second = second;
        g.other_workshop = self.parked.as_ref().map(|p| (p.tier, p.pit.hand, p.drones));
        g.wait_for_release = true;
        g.tools.live = true;
        g.first_flight = g.s.pit.away == 2 && g.s.drones == 1 && g.s.work == 0;
        if !g.s.pit.visited
            && g.s.below.trip.is_none()
            && !g.s.surveying
            && !g.s.space.away
            && !g.s.orbit_due()
        {
            g.travel(1, false);
            g.sound = Sound::Quiet;
        }
        g.tools.grace = 14;
        self.age = 0;
        if let Err(reason) = island::restore_dock(host, &g.s, self.parked.as_ref())
            .and_then(|_| island::terrain(host, &g.s))
        {
            self.error = Some(reason);
            return;
        }
        if g.s.space.away {
            if let Err(reason) = worlds::manifest(host, &g.s.space) {
                self.error = Some(reason);
                return;
            }
            worlds::seat(host);
        } else if let Some(run) = &g.s.below.trip {
            if let Err(reason) = island::shaft(host, run.row, true) {
                self.error = Some(reason);
                return;
            }
            island::descend(host, run);
        } else {
            island::arrive(host, g.s.pit.away);
        }
        g.to_slot = Some(g.slot);
        if g.s.active_ticks > 0
            && g.s.feeds > 0
            && !backup
            && g.s.below.trip.is_none()
            && g.s.pit.away == 0
            && !g.s.space.away
        {
            let fav = economy::ORE[g.s.favourite()];
            g.say(
                if g.s.tier >= 3 || g.s.below.given > 0 {
                    "Pip: I kept your place."
                } else {
                    "Pip: You're back!"
                },
                if g.s.tier >= 5 {
                    format!("You still smell like {fav}.")
                } else {
                    if g.s.feeds == 1 {
                        format!("That first bite of {fav}...")
                    } else {
                        format!("I remember the {fav}.  {} meals so far.", g.s.feeds)
                    }
                },
                64,
                Sound::Quiet,
            );
        }
        if backup {
            g.say(
                "Backup recovered",
                "Resuming your last good checkpoint",
                85,
                Sound::Quiet,
            );
        }
        if g.s.pit.away == 1
            && g.s.pit.hand > 0
            && g.s.chips() > 0
            && g.s.rig.spent() == 0
            && !backup
        {
            g.tools.show(
                format!("{} rig chips earned   /   LT to dock", g.s.chips()),
                0xffffd272,
            );
            g.tools.pop_left = 120;
        }
        g.dirty = true;
        self.game = Some(g);
    }
    fn switch_workshop(&mut self, host: &mut dyn ServerHost) {
        // Close the old ledger before moving the player. Only an explicit
        // press on the last row of the Rig can open the other workshop.
        self.save(host);
        let Some(g) = self.game.as_mut() else { return };
        g.switching = false;
        if g.store_error {
            return;
        }
        let Some(next) = self.parked.replace(g.s.clone()) else {
            return;
        };
        let second = !g.second;
        self.wait_neutral = true;
        self.input = Input::default();
        self.cues.clear();
        self.arrive(host, next, second, false);
        if self.error.is_none() {
            self.save(host);
        }
    }
    fn save(&mut self, host: &mut dyn ServerHost) {
        if let Some(g) = self.game.as_mut() {
            g.store_error = if let Some(h) = &g.hunger {
                storage::stage_cove(host, &g.s, h, &mut self.seq).is_err()
            } else {
                storage::checkpoint(host, &g.s, &mut self.seq, g.second).is_err()
            };
            if option_env!("SW_STUDIO_CUES").is_some()
                && self.cues.len() < 32000
                && g.sound != Sound::Quiet
            {
                storage::cues(host, self.cues.as_bytes());
            }
            g.dirty = false;
        }
    }
    fn step(&mut self, host: &mut dyn ServerHost) {
        if self.checked && self.game.is_none() && self.error.is_none() {
            return;
        }
        let Some(player) = host.players().server_players().first().copied() else {
            return;
        };
        if !self.checked {
            self.open(host);
        }
        let Some(pos) = player.entity().position(host) else {
            return;
        };
        if self.error.is_some() {
            if pos[1] < 94. {
                island::home(host);
            }
            return;
        }
        let Some(g) = self.game.as_mut() else {
            return;
        };
        self.age = self.age.saturating_add(1);
        if g.hunger.is_some() {
            self.input.pos = pos;
            let before = g.s.space.away;
            supper::tick(g, host, player, self.input);
            self.input.back = false;
            self.input.pressed = false;
            if g.s.space.away {
                if g.theater.rebuild || g.theater.age == 20 {
                    if let Err(reason) = worlds::manifest(host, &g.s.space) {
                        self.error = Some(reason);
                        return;
                    }
                    g.theater.rebuild = false;
                }
                if !before {
                    if let Err(reason) = worlds::bridge(host) {
                        self.error = Some(reason);
                        return;
                    }
                    worlds::arrive(host);
                } else if !worlds::on_bridge(pos) {
                    worlds::arrive(host);
                }
            }
            if g.sound != Sound::Quiet {
                let cue = g
                    .hunger
                    .as_ref()
                    .and_then(|h| h.gesture)
                    .filter(|(sound, _)| *sound == g.sound)
                    .map_or(g.s.active_ticks ^ g.s.appearance, |(_, key)| key);
                self.sound = Some((g.sound, cue));
                if option_env!("SW_STUDIO_CUES").is_some() && self.cues.len() < 31900 {
                    use std::fmt::Write;
                    let _ = writeln!(self.cues, "{} {:?} {}", g.s.active_ticks, g.sound, cue);
                }
            }
            self.save(host);
            return;
        }
        let was = g.s.below.trip.as_ref().map(|r| r.row);
        let orbit = g.s.space.away;
        let recovering = !orbit
            && was.is_none()
            && g.s.pit.away == 0
            && g.tools.grace == 0
            && (pos[1] < 94.
                || pos[1] > 120.
                || pos[0].abs() > 28.
                || pos[2] > 30.
                || pos[2] < -54.);
        if recovering {
            island::home(host);
        }
        let old_ore = g.s.ore;
        let was_empty = g.tools.core_gap > 0;
        self.input.pos = pos;
        let recall = !orbit
            && was.is_none()
            && g.s.pit.away == 0
            && self.input.back
            && self.input.slot != 0
            && ((pos[0] - economy::HOME[0]).abs() > 1.5 || (pos[2] - economy::HOME[2]).abs() > 1.5);
        g.world_tick(self.input, &mut |p, from, to| {
            island::change(host, p, from, to)
        });
        self.input.back = false;
        self.input.pressed = false;
        if g.switching {
            self.switch_workshop(host);
            return;
        }
        if self.age == 24
            && let Err(message) = island::terrain(host, &g.s)
        {
            self.error = Some(message);
            return;
        }
        if was_empty && g.tools.core_gap == 0 && quarry::intersects(pos, [0, 97, 0]) {
            g.tools.core_gap = 1;
        }
        if g.jumped || self.age == 24 {
            if let Err(message) = island::rebuild(host, &g.s, g.tools.core_gap == 0) {
                self.error = Some(message);
                return;
            }
        } else if g.tools.core_gap == 0 && (old_ore != g.s.ore || was_empty) {
            island::ore(host, &g.s);
        }
        if g.s.space.away {
            if g.theater.rebuild || self.age == 24 || g.theater.age == 20 {
                if let Err(reason) = worlds::manifest(host, &g.s.space) {
                    self.error = Some(reason);
                    return;
                }
                g.theater.rebuild = false;
            }
            if !orbit || !worlds::aboard(pos) {
                worlds::seat(host);
            }
        } else if let Some(run) = &g.s.below.trip {
            if (was != Some(run.row) || self.age == 24)
                && let Err(reason) = island::shaft(host, run.row, was.is_none() || self.age == 24)
            {
                self.error = Some(reason);
                return;
            }
            if g.teleport {
                island::descend(host, run);
            }
        } else if let Some(place) = g.tools.warp {
            island::arrive(host, place);
        } else if g.s.pit.away == 0 && (recall || g.teleport || g.growth == 95 || g.growth == 230) {
            island::home(host);
        } else if recovering && self.age > 10 {
            g.say("Back on the dock", "Your cargo is safe", 35, Sound::Scan);
        }
        if g.sound != Sound::Quiet {
            self.sound = Some((g.sound, g.s.active_ticks ^ g.s.appearance));
            if option_env!("SW_STUDIO_CUES").is_some() && self.cues.len() < 31900 {
                use std::fmt::Write;
                let _ = writeln!(
                    self.cues,
                    "{} {:?} {}",
                    g.s.active_ticks,
                    g.sound,
                    g.s.active_ticks ^ g.s.appearance
                );
            }
        }
        // Stage the exact tick e.g. during an approaching drone's return.
        // No synchronous file writes inside the running game.
        self.save(host);
    }
    fn clear(&mut self) {
        let saved_hud = self.saved_hud.take();
        *self = Self {
            saved_hud,
            ..Default::default()
        };
    }
}

#[derive(Default)]
pub struct Mod {
    session: Mutex<Session>,
    blocks: Mutex<siphon::Blocks>,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn server_starting(&self, _: &mut dyn ServerHost, _: &mut ServerStartingEvent) {
        if let Ok(mut session) = self.session.try_lock() {
            session.clear();
        }
    }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(
            event.phase,
            ServerTickPhase::ServerTickEnd {
                world_running: true,
                ..
            }
        ) && let Ok(mut session) = self.session.try_lock()
        {
            session.step(host);
        }
    }
    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        if let Ok(mut session) = self.session.try_lock() {
            session.save(host);
            if let Some(g) = session.game.as_ref()
                && !g.store_error
                && g.hunger.is_none()
            {
                storage::archive(host.world_data_files(), &g.s, session.seq, g.second);
            }
        }
    }
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        if let Ok(mut session) = self.session.try_lock() {
            session.clear();
        }
    }
    fn break_block(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::BreakBlockEvent<'_>,
    ) -> mod_api::Flow {
        if let Ok(mut r) = self.session.try_lock()
            && let Some(g) = r.game.as_mut()
            && let Some(h) = g.hunger.as_mut()
        {
            if g.s.space.away || h.on_planet() || cove::protected(event.pos) {
                return mod_api::Flow::Cancel;
            }
            h.pending.push((event.pos, Some(event.state)));
        }
        mod_api::Flow::Continue
    }
    fn entity_place(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EntityPlaceEvent,
    ) -> mod_api::Flow {
        if let Ok(mut r) = self.session.try_lock()
            && let Some(g) = r.game.as_mut()
            && let Some(h) = g.hunger.as_mut()
        {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            if g.s.space.away || h.on_planet() || cove::reserved(pos) {
                return mod_api::Flow::Cancel;
            }
            if let mod_api::Placement::Multi(all) = &event.placement {
                if all
                    .iter()
                    .any(|b| cove::reserved([b.pos.x, b.pos.y, b.pos.z]))
                {
                    return mod_api::Flow::Cancel;
                }
                for b in all {
                    h.pending.push(([b.pos.x, b.pos.y, b.pos.z], None));
                }
            } else {
                h.pending.push((pos, None));
            }
        }
        mod_api::Flow::Continue
    }
    fn player_break_speed(
        &self,
        _: mod_api::HostSide,
        event: &mut mod_api::PlayerBreakSpeedEvent,
    ) -> mod_api::Flow {
        if let Ok(r) = self.session.try_lock()
            && let Some(g) = r.game.as_ref()
            && let Some(h) = g.hunger.as_ref()
        {
            if cove::protected(event.pos) || g.s.space.away || h.on_planet() {
                return mod_api::Flow::Cancel;
            }
            if h.bought > 0 {
                event.new_speed *= 2.;
            }
            if h.boost(0) && h.gifts >= 4 {
                event.new_speed *= 1.45;
            }
        }
        mod_api::Flow::Continue
    }
    fn standalone_models(
        &self,
        _: &mod_api::RegistrationContext,
        event: &mut mod_api::StandaloneModelsEvent<'_>,
    ) {
        siphon::register(event);
    }
    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut mod_api::ClientSetupEvent) {
        if let Ok(mut b) = self.blocks.try_lock() {
            b.resolve(host)
        }
    }
    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut mod_api::ClientResourcesReloadedEvent,
    ) {
        if let Ok(mut b) = self.blocks.try_lock() {
            b.resolve(host)
        }
    }
    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        if !host.playing() {
            return None;
        }
        let mut r = self.session.try_lock().ok()?;
        let g = r.game.as_ref()?;
        if let Some(h) = &g.hunger {
            let orbit = g.s.space.away;
            let planet = h.on_planet();
            let active = orbit || h.on_planet() || (h.close && !h.crouch);
            let c = event.vanilla;
            if !event.held_repeat {
                let drilling = !active && !r.lock_left && c.use_down && !c.attack_down;
                r.game.as_mut()?.tools.bore.held = drilling;
                r.input.slot = host
                    .local_player()
                    .and_then(|p| p.selected_slot(host))
                    .unwrap_or(0)
                    .min(8);
                if planet {
                    // A restored native hotbar slot is not a bumper tap.
                    // Synchronize the input baseline after the loading UI.
                    let slot = r.input.slot;
                    let pad = &mut r.game.as_mut()?.tools.garden;
                    if pad.samples < 2 {
                        pad.dial = slot;
                        pad.samples += 1;
                    }
                }
                if active {
                    r.input.pressed |= !r.edge && (c.attack_clicks > 0 || c.attack_down);
                    r.input.back |= !r.back_edge && (c.use_clicks > 0 || c.use_down);
                    r.input.down = c.attack_down;
                    r.lock_right = c.attack_down;
                    r.lock_left = c.use_down;
                } else {
                    r.input.down = false;
                    r.lock_right &= c.attack_down;
                    r.lock_left &= c.use_down;
                }
                r.edge = c.attack_down;
                r.back_edge = c.use_down;
            }
            if active || r.lock_left || r.lock_right {
                return Some(ClickInput::default());
            }
            return None;
        }
        if !event.held_repeat {
            let c = event.vanilla;
            if r.wait_neutral {
                // The workshop selection belongs to the old toolbar. Do
                // not reinterpret even a long confirmation as a pick swing.
                r.wait_neutral = c.attack_down || c.use_down;
                r.edge = c.attack_down;
                r.back_edge = c.use_down;
                return Some(ClickInput::default());
            }
            r.input.slot = host
                .local_player()
                .and_then(|p| p.selected_slot(host))
                .unwrap_or(0)
                .min(8);
            r.input.pressed |= c.attack_clicks > 0 || (!r.edge && c.attack_down);
            r.input.back |= c.use_clicks > 0 || (!r.back_edge && c.use_down);
            r.input.down = c.attack_down;
            r.edge = c.attack_down;
            r.back_edge = c.use_down;
        }
        Some(ClickInput::default())
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let Ok(mut r) = self.session.try_lock() else {
            return;
        };
        if r.game.is_none() {
            if let Some(mode) = r.saved_hud.take() {
                host.set_hud_mode(mode);
            }
            return;
        }
        if !host.playing() {
            if let Some(h) = r.game.as_mut().and_then(|g| g.hunger.as_mut()) {
                h.busy = true;
            }
            if let Some(g) = r.game.as_mut() {
                g.tools.bore.held = false;
                g.tools.bore.stop();
                g.tools.garden.samples = 0;
            }
            r.input.down = false;
            r.input.pressed = false;
            r.input.back = false;
            r.sound = None;
            return;
        }
        if r.game
            .as_ref()
            .is_some_and(|g| g.hunger.is_some() && !g.s.space.away && !g.gardening())
        {
            if let Some(mode) = r.saved_hud.take() {
                host.set_hud_mode(mode)
            }
            if let Some(slot) = r.game.as_mut().and_then(|g| g.to_slot.take()) {
                let _ = host.select_hotbar_slot(slot as u8);
                r.input.slot = slot;
            }
            if let Some(h) = r.game.as_mut().and_then(|g| g.hunger.as_mut()) {
                h.busy = false;
            }
            if let Some(c) = host.camera()
                && let Some(g) = r.game.as_mut()
            {
                g.tools.yaw = c.yaw;
                g.tools.pitch = c.pitch;
                let reach = drill::range(g.hunger.as_ref().unwrap().bought);
                g.tools.aim = if reach > 0. {
                    host.raycast(reach).map(quarry::Aim::hit)
                } else {
                    None
                };
            }
            if let Some((kind, key)) = r.sound.take() {
                audio::play(host, kind, key)
            }
            return;
        }
        if r.saved_hud.is_none() {
            r.saved_hud = Some(host.hud_mode());
        }
        if host.hud_mode() != HudMode::AllHidden {
            host.set_hud_mode(HudMode::AllHidden);
        }
        if let Some(h) = r.game.as_mut().and_then(|g| g.hunger.as_mut()) {
            h.busy = false;
        }
        if let Some(slot) = r.game.as_mut().and_then(|g| g.to_slot.take()) {
            let _ = host.select_hotbar_slot(slot as u8);
            r.input.slot = slot;
        }
        let slot = r.input.slot;
        if let Some(g) = r.game.as_mut() {
            if let Some(c) = host.camera() {
                g.tools.yaw = c.yaw;
                g.tools.pitch = c.pitch;
            }
            g.tools.aim = if g.gardening() {
                host.raycast(121.).map(quarry::Aim::hit)
            } else if g.hunger.is_some() && g.s.space.away {
                host.raycast(60.).map(quarry::Aim::hit)
            } else if g.s.below.trip.is_none()
                && !g.s.space.away
                && (g.s.pit.away == 1 || (g.s.pit.away == 0 && slot == 0))
            {
                let reach = if g.s.pit.away == 1 && slot == 6 {
                    36.
                } else {
                    5.65
                };
                host.raycast(reach).map(quarry::Aim::hit)
            } else {
                None
            };
        }
        if let Some((kind, key)) = r.sound.take() {
            audio::play(host, kind, key);
        }
    }
    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if !host.playing() {
            return;
        }
        let Ok(r) = self.session.try_lock() else {
            return;
        };
        if let Some(reason) = &r.error {
            hud::error(event.batch, reason);
        } else if let Some(g) = &r.game {
            if g.hunger.is_some() {
                if g.s.space.away || g.gardening() || host.hud_mode() == HudMode::AllVisible {
                    hud::meal(g, event.batch);
                }
            } else {
                hud::draw(g, event.batch);
            }
        }
    }
    fn camera_pose(&self, _: &dyn ClientHost, event: &mut mod_api::CameraPoseEvent<'_>) {
        if let Ok(r) = self.session.try_lock()
            && let Some(g) = &r.game
            && (g.s.pit.away == 2 || g.s.space.away)
            && g.hunger.is_none()
            && g.s.below.trip.is_none()
        {
            let dt = event.partial.clamp(0., 1.) as f64;
            let (cam, focus) = if g.s.space.away {
                worlds::view(g, dt)
            } else {
                excavation::vantage(g, dt)
            };
            let ray = focus - cam;
            *event.position = cam.arr();
            event.yaw = (-ray.0).atan2(ray.2).to_degrees() as f32;
            event.pitch = (-ray.1).atan2(ray.0.hypot(ray.2)).to_degrees() as f32;
        }
    }
    fn submit_custom_geometry(
        &self,
        host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        if let Ok(r) = self.session.try_lock()
            && let Some(g) = &r.game
        {
            if g.hunger.is_some() {
                if let Ok(b) = self.blocks.try_lock() {
                    siphon::draw(&b, g, event, host.camera())
                }
                return;
            }
            sky::draw(
                g,
                event,
                if g.s.pit.away == 1 {
                    host.camera()
                } else {
                    None
                },
            );
        }
    }
}

#[cfg(test)]
mod brand;
