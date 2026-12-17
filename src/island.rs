//! The walkable factory. The footprint grows monotonically. Each stage can
//! be rebuilt from the campaign checkpoint, even after a partial chunk save.
use crate::economy::{HOME, Save};
use mod_api::{BlockEdit, BlockRun, ServerHost};
use std::collections::BTreeMap;
const BASE: i32 = 96;
const DEEP: &str = "polished_blackstone";
const BRASS: &str = "waxed_cut_copper";
const PATINA: &str = "waxed_oxidized_cut_copper";
const LIGHT: &str = "sea_lantern";
const AMBER: &str = "ochre_froglight";
const STEEL: &str = "polished_deepslate";
const GLASS: &str = "cyan_stained_glass";
pub fn nucleus(k: u8) -> crate::strata::Tile {
    use crate::strata::Tile::*;
    [CoreCopper, CoreQuartz, Amethyst, Lamp][k as usize]
}

#[derive(Default)]
struct Works(BTreeMap<(i32, i32, i32), &'static str>);
impl Works {
    fn tile(&mut self, x: i32, y: i32, z: i32, id: &'static str) {
        self.0.insert((x, z, BASE + y), id);
    }
    fn post(&mut self, x: i32, z: i32, lo: i32, hi: i32, id: &'static str) {
        for y in lo..=hi {
            self.tile(x, y, z, id);
        }
    }
    fn dock(&mut self, s: &Save) {
        let t = i32::from(s.tier);
        if s.taps == 0 {
            // A single visible block, with an invisible catch floor on arrival.
            for x in -2..=2 {
                for z in -6..=0 {
                    self.tile(x, 0, z, "barrier");
                }
            }
            return;
        }
        for x in -2i32..=2 {
            for z in -6i32..=0 {
                let edge = x.abs() == 2 || z == 0 || z == -6;
                let top = if (x.abs() == 2 && (z == 0 || z == -6)) || (z == -4 && x == 0) {
                    AMBER
                } else if edge && (z % 2 == 0 || x % 2 == 0) {
                    BRASS
                } else if edge {
                    PATINA
                } else if x == 0 && z >= -3 {
                    if z % 2 == 0 { BRASS } else { LIGHT }
                } else if x.abs() == 1 && z >= -1 {
                    STEEL
                } else {
                    DEEP
                };
                self.tile(x, 0, z, top);
                self.tile(x, -1, z, if edge { STEEL } else { DEEP });
            }
        }
        self.tile(0, 0, 0, LIGHT);
        for sign in [-1, 1] {
            // Variable winding stacks flank the regenerating ore.
            for j in 0..s.drill.min(3) as i32 {
                self.tile(sign * 2, -2 - j, 0, if j == 2 { AMBER } else { BRASS });
            }
            if s.price > 0 {
                // Let the shoggoth fill the skyline as it grows. Keep the
                // lanterns on the deck instead of obscuring its tentacles.
                self.tile(sign * 2, 1, 0, if s.price > 1 { AMBER } else { LIGHT });
                self.tile(sign * 2, 2, 0, "air");
            }
            if t >= 1 {
                for i in 3..=6 {
                    for j in -1..=1 {
                        self.tile(
                            sign * i,
                            0,
                            j - 4,
                            if j == 0 {
                                STEEL
                            } else if i % 2 == 0 {
                                PATINA
                            } else {
                                BRASS
                            },
                        );
                        self.tile(sign * i, -1, j - 4, DEEP);
                    }
                }
            }
        }
        if t >= 1 {
            for z in -10..=-7 {
                for x in -1..=1 {
                    self.tile(x, 0, z, if x == 0 { STEEL } else { BRASS });
                    self.tile(x, -1, z, DEEP);
                }
            }
        }
        if t < 2 {
            return;
        }
        for (x, z) in [(-5, -4), (5, -4), (0, -9)] {
            for dx in -1i32..=1 {
                for dz in -1i32..=1 {
                    let d = dx.abs() + dz.abs();
                    self.tile(
                        x + dx,
                        0,
                        z + dz,
                        if d == 0 {
                            LIGHT
                        } else if d == 1 {
                            PATINA
                        } else {
                            AMBER
                        },
                    );
                    if d > 0 {
                        self.tile(x + dx, -2, z + dz, DEEP);
                    }
                }
            }
            self.post(x, z, -4, -1, BRASS);
            self.tile(x, -5, z, LIGHT);
        }
        // Side bays become workshops without covering the return route.
        for side in [-1, 1] {
            for i in 3..=5 {
                for z in -2..=0 {
                    self.tile(side * i, 0, z, if (i + z) % 2 == 0 { STEEL } else { DEEP });
                }
            }
            self.post(side * 5, 0, 1, 2, BRASS);
            self.tile(side * 5, 3, 0, LIGHT);
            self.tile(side * 4, 1, 0, "waxed_chiseled_copper");
            if t >= 3 {
                self.post(side * 5, 0, 4, 4 + t / 3, GLASS);
                self.tile(side * 5, 5 + t / 3, 0, PATINA);
                for x in 3..=6 {
                    for z in -8..=-6 {
                        self.tile(side * x, 0, z, if z == -8 || x == 6 { BRASS } else { DEEP });
                    }
                }
                for z in -9..=-7 {
                    self.tile(side * 2, 0, z, PATINA);
                }
            }
            if t >= 4 {
                self.post(side * 6, -8, 1, 3, STEEL);
                self.tile(side * 6, 4, -8, LIGHT);
                for x in 4..=8 {
                    for z in -10..=-8 {
                        self.tile(
                            side * x,
                            5,
                            -18 - z,
                            if x == 6 {
                                PATINA
                            } else {
                                "blue_glazed_terracotta"
                            },
                        );
                    }
                }
            }
            if t >= 6 {
                for z in -6..=-2 {
                    for i in 7..=9 {
                        self.tile(side * i, 0, z, if i == 9 { BRASS } else { DEEP });
                    }
                }
                for z in [-6, -2] {
                    self.post(side * 9, z, 1, t - 2, STEEL);
                    self.tile(side * 9, t - 1, z, LIGHT);
                    self.tile(side * 9, t, z, BRASS);
                }
            }
        }
    }
    fn skyline(&mut self, s: &Save) {
        // Copper heat exchangers and tidal towers, built out in the void.
        for n in 0..i32::from(s.tier) {
            let sign = if n % 2 == 0 { 1 } else { -1 };
            let x = sign * (7 + 4 * (n / 2));
            let z = 6 + 4 * (n / 2);
            let h = 2 + n / 2;
            for dx in -2i32..=2 {
                for dz in -2i32..=2 {
                    let d = dx * dx + dz * dz;
                    if d > 5 {
                        continue;
                    }
                    self.tile(x + dx, -1, z + dz, if d >= 4 { BRASS } else { PATINA });
                    self.tile(x + dx, -2, z + dz, if d >= 4 { DEEP } else { STEEL });
                    if d <= 2 {
                        self.tile(x + dx, 0, z + dz, STEEL);
                        self.tile(x + dx, -3, z + dz, BRASS);
                    }
                }
            }
            self.post(x, z, -7, -4, PATINA);
            self.tile(x, -8, z, LIGHT);
            self.post(x, z, 1, h + 1, if n % 2 == 0 { LIGHT } else { AMBER });
            for j in [-1, 1] {
                self.post(x + j, z, 1, h, if n % 2 == 0 { GLASS } else { BRASS });
                self.tile(x + j, h + 1, z, BRASS);
            }
            self.tile(x, h + 2, z, DEEP);
            if n > 2 {
                self.tile(x, h + 3, z, LIGHT);
            }
        }
    }
    fn commit(&self, host: &mut dyn ServerHost) -> Result<(), String> {
        let mut plan = BlockEdit::default();
        let mut kinds = BTreeMap::new();
        for (&(x, z, y), &id) in &self.0 {
            let index = match kinds.get(id) {
                Some(&i) => i,
                None => {
                    let state = host
                        .block_state_id(id)
                        .ok_or_else(|| format!("Unknown tile {id}"))?;
                    let i = plan.palette.len() as u32;
                    plan.palette.push(state);
                    kinds.insert(id, i);
                    i
                }
            };
            if let Some(r) = plan.runs.last_mut()
                && r.x == x
                && r.z == z
                && r.block == index
                && r.y + r.height as i32 == y
            {
                r.height += 1;
            } else {
                plan.runs.push(BlockRun {
                    x,
                    z,
                    y,
                    height: 1,
                    surface: None,
                    block: index,
                    only: None,
                });
            }
        }
        host.edit_blocks("minecraft:overworld", &plan).map(|_| ())
    }
}
fn blueprint(s: &Save, core: bool) -> Works {
    let mut w = Works::default();
    w.dock(s);
    if s.tier == 0 {
        for z in -10..=-7 {
            for x in -1..=1 {
                w.tile(x, 0, z, if x == 0 { STEEL } else { BRASS });
            }
        }
    }
    w.skyline(s);
    for i in 0..s.drones {
        let [x, _, z] = crate::excavation::bay(i as usize)
            .arr()
            .map(|v| v.floor() as i32);
        w.tile(x, -1, z, STEEL);
        w.tile(x, 0, z, AMBER);
        w.tile(x, 1, z, "hopper");
        w.tile(x, 0, z - 1, BRASS);
        w.tile(x, 0, z + 1, STEEL);
    }
    if core {
        w.tile(0, 1, 0, nucleus(s.ore).id());
    }
    w
}
pub fn rebuild(host: &mut dyn ServerHost, s: &Save, core: bool) -> Result<(), String> {
    blueprint(s, core).commit(host)
}
/// The prefab dock grows monotonically within each workshop. On switching,
/// remove just the previous prefab's extra coordinates. The quarry is
/// independently rebuilt from that workshop's mining and construction data.
pub fn restore_dock(
    host: &mut dyn ServerHost,
    s: &Save,
    prior: Option<&Save>,
) -> Result<(), String> {
    let mut w = blueprint(s, true);
    if let Some(old) = prior.filter(|p| p.active_ticks > 0) {
        for pos in blueprint(old, true).0.into_keys() {
            w.0.entry(pos).or_insert("air");
        }
    }
    w.commit(host)
}
pub fn ore(host: &mut dyn ServerHost, s: &Save) {
    host.commands().run_command(&format!(
        "setblock 0 97 0 minecraft:{}",
        nucleus(s.ore).id()
    ));
}
pub fn home(host: &mut dyn ServerHost) {
    let [x, y, z] = HOME;
    host.commands()
        .run_command(&format!("tp @a {x} {y} {z} 0 5.5"));
}
#[cfg(test)]
#[test]
fn dock_is_safe_every_tier() {
    for t in 0..=10 {
        let s = Save {
            tier: t,
            taps: 1,
            ..Save::default()
        };
        let mut w = Works::default();
        w.dock(&s);
        w.skyline(&s);
        assert!(w.0.contains_key(&(0, -4, 96)));
        assert!(!w.0.contains_key(&(0, -4, 97)));
        if t >= 2 {
            for i in -5..=5 {
                assert!(w.0.contains_key(&(i, -4, 96)));
                assert!(!w.0.contains_key(&(i, -4, 97)));
            }
            for z in -9..=-4 {
                assert!(w.0.contains_key(&(0, z, 96)));
            }
        }
    }
}

// The lift descends thirty-three blocks below the factory into a separate,
// enclosed collision floor. Its custom lit mesh is submitted only on a dive.
// The currently closed shutter keeps the player alongside the two pickups.
pub fn shaft(host: &mut dyn ServerHost, row: u8, entering: bool) -> Result<(), String> {
    let mut w = Works::default();
    let deck = crate::below::FLOOR as i32 - BASE;
    if entering {
        for x in -7i32..=7 {
            for z in -20..=29 {
                w.tile(x, deck - 1, z, "barrier");
                if x.abs() == 7 || z == -20 || z == 29 {
                    w.post(x, z, deck, deck + 3, "barrier");
                }
            }
        }
    }
    for j in 0..=6 {
        if !entering && j != row && j + 1 != row {
            continue;
        }
        let z = crate::below::z(j).floor() as i32 + 2;
        for x in -6..=6 {
            w.post(
                x,
                z,
                deck,
                deck + 3,
                if j == row { "barrier" } else { "air" },
            );
        }
    }
    w.commit(host)
}
pub fn descend(host: &mut dyn ServerHost, run: &crate::below::Trip) {
    let [x, y, z] = run.home();
    host.commands()
        .run_command(&format!("tp @a {x} {y} {z} 0 6"));
}

// The only bulk write to the quarry happens on world open. Reconstruct
// even the air cells so chunk files and the most recent valid checkpoint
// agree after a crash, including a break/placement next to a save.
pub fn terrain(host: &mut dyn ServerHost, s: &Save) -> Result<(), String> {
    use crate::strata::*;
    let mut plan = BlockEdit::default();
    let mut ids = [None; crate::strata::Tile::Plum as usize + 1];
    for i in 0..SIZE {
        let tile = s.pit.tile(i);
        let [x, y, z] = cell(i);
        let k = tile as usize;
        let block = match ids[k] {
            Some(index) => index,
            None => {
                let id = tile.id();
                let state = host
                    .block_state_id(id)
                    .ok_or_else(|| format!("Unknown quarry block {id}"))?;
                let index = plan.palette.len() as u32;
                plan.palette.push(state);
                ids[k] = Some(index);
                index
            }
        };
        if let Some(r) = plan.runs.last_mut()
            && r.x == x
            && r.z == z
            && r.block == block
            && r.y + r.height as i32 == y
        {
            r.height += 1;
        } else {
            plan.runs.push(BlockRun {
                x,
                y,
                z,
                height: 1,
                surface: None,
                block,
                only: None,
            });
        }
    }
    host.edit_blocks("minecraft:overworld", &plan).map(|_| ())
}

pub fn change(
    host: &mut dyn ServerHost,
    p: crate::strata::Cell,
    from: crate::strata::Tile,
    to: crate::strata::Tile,
) -> bool {
    use mod_api::BlockUpdateFlags;
    let Some(level) = host.level("minecraft:overworld") else {
        return false;
    };
    let Some(was) = host.block_state_id(from.id()) else {
        return false;
    };
    if level.block_state(host, p) != Some(was) {
        return false;
    }
    let Some(next) = host.block_state_id(to.id()) else {
        return false;
    };
    matches!(
        level.set_block(host, p, next, BlockUpdateFlags::CLIENTS),
        Ok(true)
    )
}

pub fn arrive(host: &mut dyn ServerHost, place: u8) {
    match place {
        0 => home(host),
        1 | 2 => {
            let (loc, pitch) = if place == 1 {
                (crate::strata::HEAD, 6.)
            } else {
                (crate::strata::PLATFORM, 34.)
            };
            let [x, y, z] = loc;
            host.commands()
                .run_command(&format!("tp @a {x} {y} {z} 180 {pitch}"));
        }
        _ => {}
    }
}
