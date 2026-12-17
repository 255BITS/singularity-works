//! The Garden is a real, bounded volume in this campaign's void level.
//! The player, drone ray tests and cuts all use the same voxel addresses.
//! There are exactly 2^16 occupied cells, one for every possible u16.
use crate::{
    geometry::{V, Y},
    nets::{Net, hash},
    strata::{Cell, Tile, Tile::*, center},
};
use mod_api::HostBlockStates;
use std::sync::OnceLock;

pub const COUNT: usize = 1 << 16;
pub const ORIGIN: Cell = [15, 96, -320];
pub const DECK: V = V(0.5, ORIGIN[1] as f64 + 4., -379.5);
pub const R: i32 = 30;
const W: usize = (R * 2 + 1) as usize;
const VOID: u32 = COUNT as u32;
pub const DELTAS: [Cell; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];
pub fn offset(a: Cell, b: Cell) -> Cell {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn origin() -> V {
    V::from(center(ORIGIN))
}

#[derive(Copy, Clone, Debug)]
pub struct Site {
    pub pos: Cell,
    pub tile: Tile,
}
impl Site {
    pub fn at(self) -> V {
        center(self.pos).into()
    }
}

pub struct Atlas {
    pub sites: Vec<Site>,
    ids: Vec<u32>,
}
static MAP: OnceLock<Atlas> = OnceLock::new();
pub fn ready() -> bool {
    MAP.get().is_some()
}
pub fn atlas() -> &'static Atlas {
    #[cfg(test)]
    if !ready() {
        let mut seed = Seeder::default();
        while !ready() {
            seed.warm();
        }
    }
    MAP.get().expect("Garden geology was prepared before use")
}
fn index(p: Cell) -> Option<usize> {
    let [x, y, z] = std::array::from_fn(|i| (p[i] - ORIGIN[i] + R) as usize);
    if x >= W || y >= W || z >= W {
        return None;
    }
    Some((x * W + z) * W + y)
}
impl Atlas {
    pub fn id(&self, p: Cell) -> Option<u16> {
        let id = self.ids[index(p)?];
        (id != VOID).then_some(id as u16)
    }
    pub fn get(&self, i: u16) -> Site {
        self.sites[i as usize]
    }
    pub fn neighbors(&self, id: u16) -> impl Iterator<Item = u16> + '_ {
        let at = self.get(id).pos;
        DELTAS
            .into_iter()
            .filter_map(move |d| self.id(offset(at, d)))
    }
    /// Intersect a world-space ray with the bounding box before walking
    /// exact grid boundaries. The starting point can be on the surface.
    pub fn trace(&self, eye: V, ray: V, gone: &[u64]) -> Option<u16> {
        let a = eye.arr();
        let b = ray.arr();
        let mut near = 0f64;
        let mut far = 130.;
        for j in 0..3 {
            let lo = (ORIGIN[j] - R) as f64;
            let hi = lo + W as f64;
            if b[j].abs() < 1e-10 {
                if !(lo..hi).contains(&a[j]) {
                    return None;
                }
            } else {
                let t = (lo - a[j]) / b[j];
                let u = (hi - a[j]) / b[j];
                near = near.max(t.min(u));
                far = f64::min(far, t.max(u));
            }
        }
        if near >= far {
            return None;
        }
        let start = eye + ray * (near + 1e-6);
        let mut p = start.arr().map(|x| x.floor() as i32);
        let step = b.map(|v| if v < 0. { -1 } else { 1 });
        let dt = b.map(|v| {
            if v.abs() < 1e-10 {
                f64::INFINITY
            } else {
                1. / v.abs()
            }
        });
        let mut at: [f64; 3] = std::array::from_fn(|j| {
            if dt[j].is_finite() {
                ((p[j] + i32::from(step[j] > 0)) as f64 - a[j]).abs() * dt[j]
            } else {
                f64::INFINITY
            }
        });
        for _ in 0..3 * W + 1 {
            let id = self.ids[index(p)?] as usize;
            if id < COUNT && gone[id / 64] & (1 << (id % 64)) == 0 {
                return Some(id as u16);
            }
            let j = if at[0] <= at[1] && at[0] <= at[2] {
                0
            } else if at[1] <= at[2] {
                1
            } else {
                2
            };
            if at[j] > far {
                break;
            }
            p[j] += step[j];
            at[j] += dt[j];
        }
        None
    }
}

fn rock_key(p: Cell) -> u64 {
    hash(((p[0] + 50) as u64) * 65536 + ((p[1] + 50) as u64) * 256 + (p[2] + 50) as u64 + 0xceb710)
}
// The interpolating grid only has a few thousand knots. Evaluate each
// once, including rounding, before sharing it between neighboring voxels.
// Keep all products integral so a fresh WASM instance restores the exact
// same cell IDs, even where a mineral boundary straddles a chunk edge.
struct Field {
    period: i32,
    low: i32,
    stride: usize,
    values: Vec<i32>,
}
impl Field {
    fn new(net: Net, period: i32, axis: usize) -> Self {
        let low = (-R).div_euclid(period);
        let high = R.div_euclid(period) + 1;
        let stride = (high - low + 1) as usize;
        let mut values = Vec::with_capacity(stride.pow(3));
        for x in low..=high {
            for z in low..=high {
                for y in low..=high {
                    let sample = net.draw(rock_key([x, y, z]))[axis];
                    values.push((sample * 1024.).round() as i32);
                }
            }
        }
        Self {
            period,
            low,
            stride,
            values,
        }
    }
    fn at(&self, p: Cell) -> i32 {
        let d = self.period;
        let [x, y, z] = p.map(|v| (v.div_euclid(d) - self.low) as usize);
        let [a, b, c] = p.map(|v| v.rem_euclid(d));
        let h = self.stride;
        let i = (x * h + z) * h + y;
        let col = |j| self.values[j] * (d - b) + self.values[j + 1] * b;
        let face = |j| col(j) * (d - c) + col(j + h) * c;
        (face(i) * (d - a) + face(i + h * h) * a) / (d * d * d)
    }
}

// One bounded step per server tick. Never build the map inside a render
// hook. During a reload the deck is available while this cache warms up.
#[derive(Default)]
pub struct Seeder {
    fields: Vec<Field>,
    bodies: Vec<(u32, Cell, i32)>,
    x: usize,
    ids: Vec<u32>,
    sites: Vec<Site>,
}
impl Seeder {
    pub fn warm(&mut self) {
        if let Some(map) = self.advance() {
            let _ = MAP.set(map);
            *self = Self::default();
        }
    }
    fn advance(&mut self) -> Option<Atlas> {
        const GRIDS: [(Net, i32, usize); 5] = [
            (Net::Nursery, 13, 0),
            (Net::Geode, 6, 1),
            (Net::Roots, 4, 0),
            (Net::Vein, 5, 0),
            (Net::Rift, 7, 1),
        ];
        if let Some(&(net, d, axis)) = GRIDS.get(self.fields.len()) {
            self.fields.push(Field::new(net, d, axis));
            return None;
        }
        if self.x < W {
            if self.x == 0 {
                self.bodies.reserve(105000);
            }
            let stop = (self.x + 9).min(W);
            for i in self.x..stop {
                let x = i as i32 - R;
                for z in -R..=R {
                    for y in -R..=R {
                        let p = [x, y, z];
                        let r = x * x + y * y + z * z;
                        if r > 846 {
                            continue;
                        }
                        let land = if r < 390 {
                            0
                        } else {
                            self.fields[0].at(p)
                                + self.fields[1].at(p) / 2
                                + self.fields[2].at(p) / 4
                        };
                        let shelf = land.clamp(0, 1100);
                        let height = shelf * 95 / 1024 + shelf * shelf / 25000;
                        let score = (r - height) * 16 + (rock_key(p) % 53) as i32;
                        // Same tie break as sorting (score,[x,y,z]), with
                        // a distinct key for all 61^3 candidate locations.
                        let tie = (i * W + (y + R) as usize) * W + (z + R) as usize;
                        let key = ((score as u32) << 18) | tie as u32;
                        self.bodies.push((key, p, land));
                    }
                }
            }
            self.x = stop;
            return None;
        }
        if self.ids.is_empty() {
            // Select by height without scrambling the x,z,y order of
            // the cells. Save pages and cargo use this exact order.
            let mut ranks: Vec<_> = self.bodies.iter().map(|b| b.0).collect();
            let last = *ranks.select_nth_unstable(COUNT - 1).1;
            self.bodies.retain(|b| b.0 <= last);
            assert_eq!(self.bodies.len(), COUNT);
            self.ids = vec![VOID; W * W * W];
            for (k, &(_, p, _)) in self.bodies.iter().enumerate() {
                self.ids[index(offset(p, ORIGIN)).unwrap()] = k as u32;
            }
            self.sites.reserve(COUNT);
            return None;
        }
        let end = (self.sites.len() + 8192).min(COUNT);
        for &(packed, p, land) in &self.bodies[self.sites.len()..end] {
            let score = packed >> 18;
            let key = rock_key(p);
            let pos = offset(p, ORIGIN);
            let [x, y, z] = p;
            let r = x * x + y * y + z * z;
            let outer = DELTAS
                .iter()
                .any(|&d| index(offset(pos, d)).is_none_or(|i| self.ids[i] == VOID));
            let vein = self.fields[3].at(p);
            let quartz = self.fields[4].at(p);
            let tile = if outer || (r > 530 && score > 8496) {
                if y.abs() > 20 + (land / 300).clamp(-2, 3) || land > 890 {
                    Ice
                } else if land < -145 {
                    if quartz > 585 { Surf } else { Ocean }
                } else if land < -18 {
                    Surf
                } else if land < 85 {
                    Chalk
                } else if land > 642 {
                    if key % 4 == 0 { Chalk } else { Rock }
                } else if outer && key % 41 == 0 {
                    if key % 3 == 0 { Lamp } else { Glow }
                } else if quartz > 380 {
                    Crown
                } else {
                    Turf
                }
            } else if r < 40 {
                if key % 8 > 4 { Light } else { Gold }
            } else if r < 128 {
                if quartz > 30 || vein > 300 {
                    Glow
                } else if quartz < -310 {
                    Amethyst
                } else {
                    Tangerine
                }
            } else if r < 222 {
                if vein.abs() < 78 {
                    Glow
                } else if quartz > 300 {
                    Prism
                } else if vein > 80 {
                    Plum
                } else {
                    Slate
                }
            } else if r < 369 {
                if vein > 500 {
                    Amethyst
                } else if quartz.abs() < 82 {
                    Gold
                } else if key % 7 == 0 {
                    Glow
                } else if vein < -270 {
                    CoreCopper
                } else {
                    Rust
                }
            } else if r > 504 && land > 100 {
                if quartz > 600 {
                    Quartz
                } else if key % 9 == 0 {
                    Copper
                } else {
                    Soil
                }
            } else if quartz.abs() < 50 {
                Glow
            } else if vein > 610 {
                Prism
            } else if vein > 320 {
                Copper
            } else if vein < -450 {
                Quartz
            } else if quartz > 380 {
                Coal
            } else if r < 456 {
                Slate
            } else {
                Rock
            };
            self.sites.push(Site { pos, tile });
        }
        (end == COUNT).then(|| Atlas {
            sites: std::mem::take(&mut self.sites),
            ids: std::mem::take(&mut self.ids),
        })
    }
}

pub fn on_deck([x, y, z]: [f64; 3]) -> bool {
    (-23.0..=40.0).contains(&x)
        && ((DECK.1 - 1.)..=(DECK.1 + 5.)).contains(&y)
        && (-391.0..=-375.0).contains(&z)
}
pub fn above_world(pos: [f64; 3]) -> bool {
    let d = V::from(pos) - origin();
    d.0.abs() <= 32. && d.2.abs() <= 32. && (-31.0..=39.).contains(&d.1)
}
pub fn stand(host: &mut dyn mod_api::ServerHost) {
    let V(x, y, z) = DECK;
    host.commands()
        .run_command(&format!("tp @a {x} {y} {z} -3 4"));
}
pub fn land(host: &mut dyn mod_api::ServerHost, at: Cell) {
    let V(x, y, z) = V::from(center(at)) + Y * 0.51;
    host.commands()
        .run_command(&format!("tp @a {x} {y} {z} 54 23"));
}

fn write(
    host: &mut dyn mod_api::ServerHost,
    cells: impl Iterator<Item = Site>,
) -> Result<u64, String> {
    use mod_api::{BlockEdit, BlockRun};
    let mut plan = BlockEdit::default();
    let air = host.block_key("minecraft:air").ok_or("Air not available")?;
    plan.filters.push(
        mod_api::StatePredicate::block(&host.block_states(), air, &[])
            .map_err(|_| "Missing placement filter")?,
    );
    let mut table = [None; Plum as usize + 1];
    for Site {
        pos: [x, y, z],
        tile,
    } in cells
    {
        let slot = &mut table[tile as usize];
        let block = if let Some(id) = *slot {
            id
        } else {
            let b = host
                .block_state_id(tile.id())
                .ok_or_else(|| format!("Missing material {}", tile.id()))?;
            let id = plan.palette.len() as u32;
            plan.palette.push(b);
            *slot = Some(id);
            id
        };
        if let Some(last) = plan.runs.last_mut()
            && last.x == x
            && last.z == z
            && last.y + last.height as i32 == y
            && last.block == block
        {
            last.height += 1;
        } else {
            plan.runs.push(BlockRun {
                x,
                y,
                z,
                block,
                height: 1,
                surface: None,
                only: Some(0),
            });
        }
    }
    host.edit_blocks("minecraft:overworld", &plan)
}

pub fn deck(host: &mut dyn mod_api::ServerHost) -> Result<(), String> {
    let cells = (-22i32..=39).flat_map(|x| {
        (-390..=-376).map(move |z| {
            let edge = x == -22 || x == 39 || z == -390 || z == -376;
            let tile = if edge && (x + z).rem_euclid(5) == 1 {
                Light
            } else if edge && z != -376 {
                Girder
            } else if x.abs() == 3 || z == -383 || z == -386 {
                Stripe
            } else if z >= -379 || x % 7 != 0 && z <= -384 {
                Glass
            } else {
                Deck
            };
            Site {
                pos: [x, DECK.1 as i32 - 1, z],
                tile,
            }
        })
    });
    write(host, cells).map(|_| ())
}

// Initial construction uses bounded air-only batches. An interrupted
// arrival is resumable without ever repairing a mined planet. The saved
// 'planted' flag fences off this path permanently before cutting starts.
#[derive(Default)]
pub struct Planting {
    next: usize,
    verify_to: usize,
}
impl Planting {
    pub fn step(&mut self, host: &mut dyn mod_api::ServerHost) -> Result<bool, String> {
        let Some(level) = host.level("minecraft:overworld") else {
            return Ok(false);
        };
        let map = atlas();
        if self.next < self.verify_to {
            // Partial arrival or interrupted save. Preserve all existing
            // solids and inspect them before allowing a single work order.
            let stop = (self.next + 1024).min(self.verify_to);
            let mut states = [None; Plum as usize + 1];
            for q in &map.sites[self.next..stop] {
                let state = &mut states[q.tile as usize];
                if state.is_none() {
                    *state = host.block_state_id(q.tile.id());
                }
                let Some(actual) = level.block_state(host, q.pos) else {
                    return Ok(false);
                };
                if Some(actual) != *state {
                    return Err("Something is in the Garden. The swarm is on hold.".into());
                }
            }
            self.next = stop;
            return Ok(stop == COUNT);
        }
        // The bulk edit interface skips unloaded chunks. Probe every chunk
        // touched by the current batch, including the far hemisphere.
        let stop = (self.next + 16384).min(COUNT);
        let batch = &map.sites[self.next..stop];
        let mut probes = [false; 36];
        for q in batch {
            let [x, _, z] = q.pos;
            let c = ((x.div_euclid(16) + 1) * 6 + z.div_euclid(16) + 22) as usize;
            if probes[c] {
                continue;
            }
            probes[c] = true;
            if level.block_state(host, q.pos).is_none() {
                return Ok(false);
            }
        }
        if write(host, batch.iter().copied())? == batch.len() as u64 {
            self.next = stop;
        } else {
            self.verify_to = stop;
        }
        Ok(self.next == COUNT)
    }
}
