//! Each sky has 1,023 mineable blocks. The arriving fleet already owns
//! one unit. After ten launches the entire sky fits in the next seed.
use crate::{
    geometry::V,
    nets::{Net, hash},
    strata::{Cell, Tile, Tile::*, center},
};
use std::sync::OnceLock;

pub const TOTAL: usize = 1023;
pub const LAYERS: usize = 9;
pub const ORIGIN: Cell = [13, 224, 84];
pub const SEED: Cell = [5, 224, 79];
pub const TIERS: [u8; LAYERS] = [2, 4, 6, 8, 10, 10, 10, 10, 10];
pub const NAMES: [&str; LAYERS] = [
    "The copper belt",
    "Honeycomb moon",
    "Little blue",
    "The ringmaker",
    "Sunday system",
    "Binary nursery",
    "Pinwheel",
    "The deep field",
    "Everything",
];
pub const UNITS: [&str; LAYERS] = [
    "blocks", "belts", "moons", "worlds", "giants", "systems", "clusters", "galaxies", "skies",
];
pub const ONE: [&str; LAYERS] = [
    "block", "belt", "moon", "world", "giant", "system", "cluster", "galaxy", "sky",
];
pub const GREETING: [&str; LAYERS] = [
    "Look! The same hands. A much bigger rock.",
    "I found a moon with a soft middle.",
    "That little blue one has weather.",
    "I kept the ring. It fits around a tooth.",
    "You can fit a whole planet in one trip now.",
    "Both suns agreed to tick the same box.",
    "Ten thousand little lights. All thumbs up.",
    "I asked every galaxy. Nobody said no twice.",
    "I left the first block for you.",
];
pub const COLOR: [u32; LAYERS] = [
    0xffffa263, 0xffffd96c, 0xff62e4ff, 0xffff8c67, 0xffffe593, 0xffff92b0, 0xffaf95ff, 0xff8dffe3,
    0xffff8487,
];

#[derive(Copy, Clone, Debug)]
pub struct Site {
    pub pos: Cell,
    pub tile: Tile,
    /// On the orrery and in the binary nursery, a whole body or pair
    /// has exactly the mass of its corresponding launch.
    pub wave: u8,
}
impl Site {
    pub fn at(self) -> V {
        V::from(center(self.pos))
    }
}

static SKIES: [OnceLock<Vec<Site>>; LAYERS] = [const { OnceLock::new() }; LAYERS];
pub fn sky(layer: u8) -> &'static [Site] {
    SKIES[layer as usize].get_or_init(|| generate(layer))
}
fn roll([x, y, z]: Cell) -> u64 {
    hash(((x + 64) as u64) << 16 | ((y + 64) as u64) << 8 | (z + 64) as u64)
}
fn radius2([x, y, z]: Cell) -> i32 {
    x * x + y * y + z * z
}
fn plus(a: Cell, b: Cell) -> Cell {
    std::array::from_fn(|j| a[j] + b[j])
}
fn light(tile: Tile, seed: u64) -> Tile {
    match tile {
        Gold | Tangerine | Rust if seed % 7 == 2 => Light,
        Ocean | Ice | Chalk | Surf | Rose | Crown | Plum if seed % 11 == 4 => Lamp,
        _ => tile,
    }
}
fn generate(layer: u8) -> Vec<Site> {
    let mut s = Sky::new();
    match layer {
        0 => {
            for (i, (c, n)) in [
                ([3, 2, 3], 452),
                ([-5, -3, 0], 224),
                ([7, -4, -3], 130),
                ([-6, 5, 2], 90),
                ([0, -4, -6], 67),
                ([8, 5, -4], 33),
                ([-9, 0, -4], 18),
                ([-1, 6, -4], 9),
            ]
            .into_iter()
            .enumerate()
            {
                s.sphere(c, n, 0, |p| {
                    let k = roll(p) ^ hash(i as u64);
                    match k % 12 {
                        0 => Glow,
                        1 => Light,
                        2 | 3 => Copper,
                        4 => CoreCopper,
                        5 => Gold,
                        6 | 7 => Rust,
                        8 => Slate,
                        _ => Rock,
                    }
                });
            }
        }
        1 | 2 | 3 => {
            // Sample the rift network once per fault. Distances to these
            // points deform the moon and join patches into continents.
            let mut faults = Vec::new();
            for n in 0..34 {
                let [x, y] = Net::Rift.series(731, n as usize);
                faults.push((x * 6.5, y * 6.5, 1.25 + ((hash(n + 17) % 9) as f64) * 0.12));
            }
            let middle = if layer == 3 { 815 } else { TOTAL };
            let mut core = Vec::with_capacity(3375);
            for x in -7i32..=7 {
                for y in -7i32..=7 {
                    for z in -7i32..=7 {
                        let p = [x, y, z];
                        let r = radius2(p);
                        let k = roll(p);
                        let mut field = 999.;
                        if layer < 3 {
                            for &(u, v, w) in &faults {
                                let d = (u - x as f64).powi(2) + (v - y as f64).powi(2) - w * w;
                                if d < field {
                                    field = d;
                                }
                            }
                        }
                        let dent = if layer == 1 && field < -1.5 && z < 0 {
                            9
                        } else {
                            0
                        };
                        let mut tile = match layer {
                            1 if r < 20 => [Gold, Glow, Light, Gold, Tangerine][(k % 5) as usize],
                            1 if dent > 0 => {
                                if k % 4 == 0 {
                                    Light
                                } else {
                                    Slate
                                }
                            }
                            1 if field < 0.0 => {
                                if k % 3 == 0 {
                                    CoreCopper
                                } else {
                                    Rust
                                }
                            }
                            1 => [Chalk, Chalk, Rock, Ice, Chalk, CoreQuartz][(k % 6) as usize],
                            2 if y.abs() >= 5 || (y.abs() == 4 && k % 3 == 0) => Ice,
                            2 if r < 12 => Glow,
                            2 if field < -0.9 => {
                                if k % 4 == 0 {
                                    Crown
                                } else {
                                    Turf
                                }
                            }
                            2 if field < 0.9 => Surf,
                            2 => Ocean,
                            _ if (x - 2).pow(2) + 2 * (y + 1).pow(2) < 5 && z < 0 => Rose,
                            _ => [
                                CoreCopper, Ice, Tangerine, Gold, Rust, CoreCopper, Glow, Gold,
                                Ice, Tangerine, CoreCopper, Rust,
                            ][(y + 8) as usize % 12],
                        };
                        if layer == 2 && z < 0 && r >= 32 && (x + z - 2 * y).rem_euclid(11) == 3 {
                            tile = Ice;
                        }
                        core.push(((r + dent, k), p, light(tile, k)));
                    }
                }
            }
            core.select_nth_unstable_by_key(middle, |p| p.0);
            for &(_, p, tile) in core[..middle].iter() {
                s.add(p, tile, 0);
            }
            if layer == 3 {
                let mut band = Vec::new();
                for x in -10i32..=10 {
                    for z in -9i32..=9 {
                        let p = [x, (x * 3 - z * 2) / 10, z];
                        let d = (x * x + z * z - 76).abs();
                        band.push(((d, roll(p)), p));
                    }
                }
                band.sort_unstable_by_key(|p| p.0);
                for &((_, k), p) in &band {
                    s.add(p, [Lamp, Amethyst, Ice, Rose, Gold][(k % 5) as usize], 0);
                    if s.blocks.len() == TOTAL {
                        break;
                    }
                }
            }
        }
        4 => {
            // Every successive launch fits one complete planet. The final
            // sun alone weighs as much as all the other planets and the seed.
            let centers = [
                [9, 5, -5],
                [0, 7, -3],
                [-4, 6, 2],
                [9, -2, -6],
                [-9, 1, 1],
                [6, -6, -3],
                [-5, -5, -5],
                [5, 4, 1],
                [-2, 0, -7],
                [-1, -1, 4],
            ];
            let themes = [
                [Light, Glow, Ice],
                [Rose, Lamp, Plum],
                [Surf, Crown, Lamp],
                [Gold, Glow, Tangerine],
                [Rust, Tangerine, Light],
                [Rose, Ice, Amethyst],
                [Plum, Amethyst, Lamp],
                [Ice, Surf, Lamp],
                [Ocean, Turf, Surf],
                [Light, Glow, Tangerine],
            ];
            for (i, &c) in centers.iter().enumerate() {
                s.sphere(c, 1 << i, i as u8, |p| {
                    light(themes[i][(roll(p) % 3) as usize], roll(p))
                });
            }
        }
        5 => {
            // Twin stars take the same flight. Each pair is twice the mass of
            // its predecessor. Small stars float in front of the two giants.
            let centers = [
                [0, 7, 0],
                [-9, -4, 1],
                [0, -7, 0],
                [9, 2, 0],
                [-1, -3, -8],
                [-5, 6, -5],
                [5, -6, -5],
                [5, 4, 6],
                [-5, -4, 6],
                [0, 0, 0],
            ];
            for (i, &c) in centers.iter().enumerate() {
                for h in 0..if i == 0 { 1 } else { 2 } {
                    let side = if h == 0 { -1 } else { 1 };
                    let span = [0, 1, 1, 2, 2, 2, 3, 3, 4, 5][i];
                    let c = plus(c, [side * span, side * (span / 2), 0]);
                    s.sphere(c, 1 << i.saturating_sub(1), i as u8, |p| {
                        let bank = if h == 0 {
                            [Rose, Tangerine, Glow, Light]
                        } else {
                            [Ice, Surf, Lamp, Lamp]
                        };
                        bank[(roll(p) % 4) as usize]
                    });
                }
            }
        }
        6..=8 => {
            // The point clouds produce real blocks, with deterministic
            // collision resolution. Thin outskirts are visible from orbit.
            for i in 0u64..TOTAL as u64 {
                let k = hash(9004 + i);
                let [x, y] = if layer == 8 { Net::Rift } else { Net::Nursery }
                    .series(9004 + layer as u64, i as usize);
                let depth = (k % 700) as f64 / 100. - 3.5;
                let (a, b, c) = match layer {
                    6 => (
                        x * 10.5,
                        y * 7.3 + x * 2. + depth * 0.4,
                        y * 6. - depth * 0.77,
                    ),
                    7 => {
                        let center = [
                            [5., 4., 4.],
                            [-4., 3., -4.],
                            [1., -4., -2.],
                            [-7., -4., 6.],
                            [7., -2., -7.],
                            [0., 1., 8.],
                            [7., -5., 6.],
                        ][i as usize % 7];
                        (
                            center[0] + 4.4 * x,
                            center[1] + y * 3.4,
                            center[2] + depth * 0.65,
                        )
                    }
                    _ => (x * 10., y * 7.4, depth * 2.0 + 3.0 * (x * 4.).sin()),
                };
                let bank = match layer {
                    6 => [Amethyst, Plum, Lamp, Ocean, Rose, Ice, Surf],
                    7 => [Surf, Ice, Crown, Amethyst, Gold, Rose, Plum],
                    _ => [Rose, Tangerine, Amethyst, Light, Plum, Ice, Glow],
                };
                let tile = if i % 5 == 0 {
                    Lamp
                } else if layer == 7 {
                    bank[i as usize % 7]
                } else {
                    bank[(k % 7) as usize]
                };
                s.near([a.round() as i32, b.round() as i32, c.round() as i32], tile);
            }
        }
        _ => unreachable!(),
    }
    assert_eq!(s.blocks.len(), TOTAL);
    s.blocks
}

struct Sky {
    taken: Vec<bool>,
    blocks: Vec<Site>,
}
impl Sky {
    fn new() -> Self {
        Self {
            taken: vec![false; 23 * 17 * 23],
            blocks: Vec::with_capacity(TOTAL),
        }
    }
    fn add(&mut self, p: Cell, tile: Tile, wave: u8) -> bool {
        let [x, y, z] = p;
        if x.abs() > 11 || y.abs() > 8 || z.abs() > 11 || plus(ORIGIN, p) == SEED {
            return false;
        }
        let j = ((x + 11) * 17 * 23 + (y + 8) * 23 + z + 11) as usize;
        if self.taken[j] || self.blocks.len() == TOTAL {
            return false;
        }
        self.taken[j] = true;
        self.blocks.push(Site {
            pos: plus(ORIGIN, p),
            tile,
            wave,
        });
        true
    }
    fn sphere(&mut self, c: Cell, count: usize, wave: u8, tile: impl Fn(Cell) -> Tile) {
        let n = self.blocks.len();
        for &p in offsets() {
            let v = plus(p, c);
            if self.add(v, tile(v), wave) && self.blocks.len() == n + count {
                break;
            }
        }
    }
    fn near(&mut self, c: Cell, tile: Tile) {
        self.sphere(c, 1, 0, |_| tile);
    }
}
fn offsets() -> &'static [Cell] {
    static BALL: OnceLock<Vec<Cell>> = OnceLock::new();
    BALL.get_or_init(|| {
        let mut v = Vec::new();
        for i in -7..=7 {
            for j in -7..=7 {
                for k in -7..=7 {
                    v.push([i, j, k]);
                }
            }
        }
        v.sort_unstable_by_key(|&p| (radius2(p), roll(p)));
        v
    })
}

pub fn manifest(
    host: &mut dyn mod_api::ServerHost,
    v: &crate::orbit::Voyage,
) -> Result<(), String> {
    use mod_api::{BlockEdit, BlockRun};
    let mut plan = BlockEdit::default();
    let mut lookup = [None; Tile::Plum as usize + 1];
    let mut place = |tile: Tile, [x, y, z]: Cell, height: u32| -> Result<(), String> {
        let block = if let Some(id) = lookup[tile as usize] {
            id
        } else {
            let state = host
                .block_state_id(tile.id())
                .ok_or_else(|| format!("Unknown block {}", tile.id()))?;
            let i = plan.palette.len() as u32;
            plan.palette.push(state);
            lookup[tile as usize] = Some(i);
            i
        };
        plan.runs.push(BlockRun {
            x,
            z,
            y,
            height,
            surface: None,
            block,
            only: None,
        });
        Ok(())
    };
    // Reconstruct only the reserved theatre. Every air cell is intentional.
    // No space edits share cells with the lift, the home island or a build.
    let mut volume = [[[Air; 17]; 23]; 23];
    let put = |a: Cell| {
        [
            (a[0] - ORIGIN[0] + 11) as usize,
            (a[2] - ORIGIN[2] + 11) as usize,
            (a[1] - ORIGIN[1] + 8) as usize,
        ]
    };
    for (i, b) in sky(v.layer).iter().enumerate() {
        if !v.removed(i) {
            let [x, z, y] = put(b.pos);
            volume[x][z][y] = b.tile;
        }
    }
    if v.outcome == 0 {
        let [x, z, y] = put(SEED);
        volume[x][z][y] = Light;
    }
    for (i, col) in volume.iter().enumerate() {
        for (j, cells) in col.iter().enumerate() {
            let mut y = 0;
            while y < cells.len() {
                let a = y;
                while y < cells.len() && cells[y] == cells[a] {
                    y += 1;
                }
                place(
                    cells[a],
                    plus(ORIGIN, [i as i32 - 11, a as i32 - 8, j as i32 - 11]),
                    (y - a) as u32,
                )?;
            }
        }
    }
    // Invisible cabin behind the camera. Movement never drops the pilot
    // through the void while operating the fleet on a controller.
    let barrier = plan.palette.len() as u32;
    plan.palette
        .push(host.block_state_id("barrier").ok_or("Missing cabin")?);
    for x in -1..=1 {
        for z in 43..=45 {
            for (y, height) in if (x, z) == (0, 44) {
                [(224, 1), (227, 1)]
            } else {
                [(224, 3), (227, 1)]
            } {
                plan.runs.push(BlockRun {
                    x,
                    y,
                    z,
                    height,
                    surface: None,
                    block: barrier,
                    only: None,
                });
            }
        }
    }
    host.edit_blocks("minecraft:overworld", &plan).map(|_| ())
}
pub fn seat(host: &mut dyn mod_api::ServerHost) {
    host.commands().run_command("tp @a 0.5 225 44.5 0 5");
}
pub fn aboard([x, y, z]: [f64; 3]) -> bool {
    (x - 0.5).abs() <= 0.7 && (y - 225.).abs() < 1. && (z - 44.5).abs() <= 0.7
}

// The gantry is outside the reserved volume. It stays under the player's
// feet when the next physical world arrives. The old workshop keeps its
// camera and cabin. Hunger lets the player walk, look and fire freely.
pub fn bridge(host: &mut dyn mod_api::ServerHost) -> Result<(), String> {
    use mod_api::{BlockEdit, BlockRun};
    let mut plan = BlockEdit::default();
    for tile in [Deck, Stripe, Light, Girder, Glass] {
        plan.palette.push(
            host.block_state_id(tile.id())
                .ok_or("Missing bridge material")?,
        );
    }
    for x in -15i32..=22 {
        for z in 52i32..=70 {
            let edge = x == -15 || x == 22 || z == 52 || z == 70;
            let stripe = x == -3 || x == 3 || z == 61 || z == 57;
            let window = (-7..=19).contains(&x);
            let tile = if edge {
                if (x + z).rem_euclid(4) == 1 { 2 } else { 3 }
            } else if z >= 62 && window && x != -3 && x != 3 {
                4
            } else if stripe {
                if (x + z).rem_euclid(7) == 0 { 2 } else { 1 }
            } else if x.abs() > 3 && (58..66).contains(&z) && x.rem_euclid(5) != 0 {
                4
            } else {
                0
            };
            plan.runs.push(BlockRun {
                x,
                y: 223,
                z,
                height: 1,
                surface: None,
                block: tile,
                only: None,
            });
            // The forward firing line is open. In particular a beam
            // aimed low at the last seam must not hit an invisible rail.
            if edge && !(z == 70 && window) {
                plan.runs.push(BlockRun {
                    x,
                    y: 224,
                    z,
                    height: 1,
                    surface: None,
                    block: 4,
                    only: None,
                });
            }
        }
    }
    host.edit_blocks("minecraft:overworld", &plan).map(|_| ())
}
pub fn on_bridge([x, y, z]: [f64; 3]) -> bool {
    (-16.0..=24.).contains(&x) && (222.0..=230.).contains(&y) && (51.0..=71.4).contains(&z)
}
pub fn arrive(host: &mut dyn mod_api::ServerHost) {
    host.commands().run_command("tp @a 0.5 224 57.5 -2 3");
}

pub fn smooth(x: f64) -> f64 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub fn view(g: &crate::economy::Game, dt: f64) -> (V, V) {
    if g.hunger.is_some() {
        // The live camera belongs to the player. This point merely orients
        // the star field, independent of each trip and growth transition.
        let cam = V::from(g.pos) + crate::geometry::Y * 1.62;
        return (cam, cam + crate::geometry::Z * 30.);
    }
    // Travel from a single block to the whole field. Stay steady at the
    // controls. There is no head bob during a reaction or an echo catch.
    let v = &g.s.space;
    let t = &g.theater;
    let intro = if v.haul.is_some() || v.complete() {
        0.
    } else {
        1. - smooth((t.age as f64 + dt) / 46.)
    };
    let end = if v.last() {
        smooth((t.closing as f64 + dt - 30.) / 67.)
    } else {
        0.
    };
    let reveal = if v.outcome > 0 {
        smooth((t.epilogue as f64 + dt - 37.) / 63.)
    } else {
        0.
    };
    let tilt = [0.5, -1.5, 0., 1., -1., 2., 1., -0.75, 0.][v.layer as usize];
    let pull = if v.complete() && !v.last() {
        smooth((t.closing as f64 + dt - 20.) / 83.)
    } else {
        0.
    };
    let wide = if matches!(v.layer, 0 | 3 | 4 | 5 | 6 | 7 | 8) {
        3.45
    } else {
        0.65
    };
    let cam = V(0.5 + tilt, 228.8, 54.5 - wide - pull * 6.0)
        .mix(V(4., 225.6, 70.), intro)
        .mix(V(-0.2, 225.4, 60.), end)
        .mix(V(-6., 224.6, 63.), reveal);
    let look = V(0.4, 224., 84.5)
        .mix(V::from(center(SEED)), intro)
        .mix(V(-1., 224., 81.), end)
        .mix(V(-7., 224., 79.), reveal);
    (cam, look)
}
