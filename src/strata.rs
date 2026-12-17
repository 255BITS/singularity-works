//! The Long Cut. Immutable geology plus a checkpointed excavation mask.
//! Rendering never decides where a deposit is. Both miners and aircraft
//! work against this same volume, using the host's actual block states.
use crate::nets::{Net, hash};
use std::sync::OnceLock;

pub type Cell = [i32; 3];
pub const LIMIT: i32 = 24;
pub const LOW: i32 = 82;
pub const HIGH: i32 = 115;
pub const NEAR: i32 = -11;
pub const FAR: i32 = -50;
pub const HEAD: [f64; 3] = [0.5, 97., -14.5];
pub const PLATFORM: [f64; 3] = [4.5, 103., -12.5];
pub const BEGIN: [i32; 2] = [4, -19];
pub const SIZE: usize = ((LIMIT * 2 + 1) * (NEAR - FAR + 1) * (HIGH - LOW + 1)) as usize;
pub const WORDS: usize = SIZE.div_ceil(64);
pub const MAX_BUILD: usize = 2000;
const H: i32 = HIGH - LOW + 1;
const D: i32 = NEAR - FAR + 1;

pub fn index([x, y, z]: Cell) -> Option<usize> {
    if !(-LIMIT..=LIMIT).contains(&x) || !(FAR..=NEAR).contains(&z) || !(LOW..=HIGH).contains(&y) {
        return None;
    }
    Some((((x + LIMIT) * D + (z - FAR)) * H + (y - LOW)) as usize)
}
pub fn cell(i: usize) -> Cell {
    let j = i as i32;
    [j / H / D - LIMIT, j % H + LOW, j / H % D + FAR]
}
pub fn center([x, y, z]: Cell) -> [f64; 3] {
    [x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Tile {
    #[default]
    Air,
    Rock,
    Slate,
    Rust,
    Chalk,
    Soil,
    Turf,
    Stem,
    Crown,
    Glow,
    Coal,
    Copper,
    Quartz,
    Amethyst,
    Prism,
    Gold,
    Root,
    Deck,
    Stripe,
    Light,
    Girder,
    Paving,
    Wood,
    Lamp,
    Glass,
    CoreCopper,
    CoreQuartz,
    Ocean,
    Ice,
    Tangerine,
    Rose,
    Surf,
    Plum,
}
use Tile::*;
pub const MATERIALS: [Tile; 4] = [Paving, Wood, Lamp, Glass];
pub const BARS: [&str; 4] = ["Stone", "Planks", "Lamp", "Glass"];
impl Tile {
    pub fn id(self) -> &'static str {
        match self {
            Air => "air",
            Rock => "stone",
            Slate => "deepslate",
            Rust => "granite",
            Chalk => "calcite",
            Soil => "rooted_dirt",
            Turf => "moss_block",
            Stem => "warped_stem",
            Crown => "warped_wart_block",
            Glow => "shroomlight",
            Coal => "coal_ore",
            Copper => "copper_ore",
            Quartz => "nether_quartz_ore",
            Amethyst => "amethyst_block",
            Prism => "deepslate_diamond_ore",
            Gold => "raw_gold_block",
            Root => "bedrock",
            Deck => "polished_deepslate",
            Stripe => "waxed_cut_copper",
            Light => "ochre_froglight",
            // The gantry is fixed. Unsealed copper weathers between
            // checkpoints and would turn bright again on every reload.
            Girder => "waxed_chiseled_copper",
            Paving => "stone_bricks",
            Wood => "spruce_planks",
            Lamp => "sea_lantern",
            Glass => "light_blue_stained_glass",
            CoreCopper => "waxed_copper_block",
            CoreQuartz => "quartz_bricks",
            Ocean => "blue_concrete",
            Ice => "snow_block",
            Tangerine => "orange_concrete",
            Rose => "pink_concrete",
            Surf => "light_blue_concrete",
            Plum => "purple_concrete",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Air => "Air",
            Rock => "Stone",
            Slate => "Deep slate",
            Rust => "Granite",
            Chalk => "Calcite",
            Soil => "Earth",
            Turf => "Moss",
            Stem => "Bluewood",
            Crown => "Canopy",
            Glow => "Glowcap",
            Coal => "Coal",
            Copper => "Copper",
            Quartz => "Quartz",
            Amethyst => "Amethyst",
            Prism => "Diamond prism",
            Gold => "Native gold",
            Root => "Bedrock",
            Deck | Stripe | Light | Girder => "Gantry",
            Paving => "Stone brick",
            Wood => "Planks",
            Lamp => "Lamp",
            Glass => "Glass",
            CoreCopper | CoreQuartz => "Nucleus",
            Ocean | Surf => "Ocean",
            Ice => "Ice cap",
            Tangerine | Rose | Plum => "Stardust",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Ocean => 0xff315be1,
            Surf => 0xff2cc8ff,
            Ice => 0xfff7fbff,
            Tangerine => 0xffff6921,
            Rose => 0xffff78bd,
            Plum => 0xff8847ca,
            Copper => 0xffff9950,
            Quartz => 0xffffecd0,
            Amethyst => 0xffc595ff,
            Prism => 0xff52fcf1,
            Gold | Glow | Light => 0xffffc030,
            Coal => 0xff42566c,
            Stem | Crown => 0xff30b5a5,
            Soil | Wood => 0xffcf8658,
            Turf => 0xff92cd57,
            Lamp | Glass => 0xff87ebff,
            Rust | Girder | Stripe => 0xffec9169,
            Root | Slate => 0xff6d7285,
            _ => 0xffc1cccf,
        }
    }
    pub fn protected(self) -> bool {
        matches!(self, Air | Root | Deck | Stripe | Light | Girder)
    }
    pub fn ore(self) -> Option<(usize, u8)> {
        // Real deposits are more concentrated than the renewable nucleus.
        match self {
            Copper => Some((0, 2)),
            Quartz => Some((1, 2)),
            Amethyst => Some((2, 3)),
            Prism => Some((3, 4)),
            _ => None,
        }
    }
    pub fn stock(self) -> (usize, u16) {
        match self {
            Stem => (1, 4),
            Crown | Wood => (1, 1),
            Glow | Coal => (2, 3),
            Lamp => (2, 1),
            Chalk => (3, 2),
            Glass => (3, 1),
            _ => (0, 1),
        }
    }
    pub fn effort(self, drill: u8) -> u8 {
        let n: u8 = match self {
            Turf | Soil | Crown => 4,
            Rock | Rust | Chalk | Stem => 7,
            Slate => 9,
            Gold | Prism => 13,
            Copper | Quartz | Amethyst => 9,
            Paving | Wood | Lamp | Glass => 3,
            _ => 6,
        };
        n.saturating_sub((drill / 3).min(5)).max(3)
    }
}

pub fn reserved([x, y, z]: Cell) -> bool {
    // Keep the two arrival areas and the approach from the dock clear.
    (x.abs() <= 1 && z >= -16 && (97..=100).contains(&y))
        || ((3..=5).contains(&x) && z >= -14 && (103..=105).contains(&y))
}
fn noise(x: i32, y: i32, z: i32) -> u64 {
    hash(((x + 128) as u64) << 32 ^ ((z + 128) as u64) << 16 ^ (y + 128) as u64 ^ 0x68cd_2026)
}
fn fill(a: &mut [Tile], p: Cell, k: Tile) {
    if let Some(i) = index(p) {
        a[i] = k;
    }
}
pub fn natural(p: Cell) -> Tile {
    index(p).map(|i| map()[i]).unwrap_or(Air)
}
pub fn map() -> &'static [Tile] {
    static GEO: OnceLock<Vec<Tile>> = OnceLock::new();
    GEO.get_or_init(generate)
}
fn height(x: i32, z: i32) -> i32 {
    let f = x as f32;
    let d = (-z - 16) as f32;
    let base =
        98.8 + (d * 0.41 + f * 0.34).sin() * 1.8 + (f * 0.7 - d * 0.19).cos() * 1.18 + d * 0.14;
    let h = (base + (noise(x, 0, z) % 100) as f32 * 0.008).floor() as i32;
    if x.abs() <= 2 && z >= -18 {
        96
    } else if (-7..=-3).contains(&x) && z >= -20 {
        96
    } else if x.abs() <= 2 && z >= -22 {
        99 + i32::from(z <= -21)
    } else if (3..=7).contains(&x) && z >= -22 {
        98 + i32::from(z <= -18) + i32::from(x >= 6)
    } else {
        h.min(106)
    }
}
fn generate() -> Vec<Tile> {
    let mut a = vec![Air; SIZE];
    // A broken rim with two cut-throughs and a descending adit from the landing.
    for x in -20i32..=20 {
        for z in -46i32..=-15 {
            let rim = x * x * 3 + (z + 30).pow(2) * 4;
            if rim > 1090 + (noise(x, 2, z) % 110) as i32 || (x.abs() >= 4 && z == -15) {
                continue;
            }
            let h = height(x, z);
            for y in LOW..=h {
                let n = noise(x, y, z);
                let r = (x as f32 * 0.47).sin() * 1.8 + ((z - y) as f32 * 0.22).cos() * 1.25;
                let dip = (y as f32 + r).round() as i32;
                let cave = ((x + 5).pow(2) * 3 + (z + 29).pow(2) * 2 + (y - 93).pow(2) * 4 < 82)
                    || ((x - 6).pow(2) * 2 + (z + 34).pow(2) * 2 + (y - 88).pow(2) * 4 < 77)
                    || ((x - 2).abs() <= 1 && (-33..=-27).contains(&z) && (89..=92).contains(&y))
                    || ((x + 5).abs() <= 1
                        && (-29..=-19).contains(&z)
                        && (y - 97 + (-z - 20).max(0) / 2).abs_diff(1) <= 1)
                    || ((x + 12).abs() <= 1 && z < -25 && z > -41 && y > 88 + (-z - 29).abs() / 3);
                let k = if y == LOW {
                    Root
                } else if cave {
                    Air
                } else if y == h {
                    Turf
                } else if y == h - 1 || y == h - 2 && n % 3 == 0 {
                    Soil
                } else if n % 83 == 0 {
                    Coal
                } else if dip <= 90 {
                    Slate
                } else if dip == 94 || dip == 95 {
                    Rust
                } else if dip == 97 && n % 4 != 0 {
                    Chalk
                } else {
                    Rock
                };
                fill(&mut a, [x, y, z], k);
            }
        }
    }
    // Sample distinct particles along each seam. Geode supplies the main
    // mineral and size of the deposit. Group adjacent voxels so a miner
    // following a branch with the pick can uncover its next face.
    for j in 0..153u64 {
        let key = hash(85 + j);
        let x = (key % 37) as i32 - 18;
        let z = -16 - ((key >> 10) % 29) as i32;
        let y = 84 + ((key >> 21) % 18) as i32;
        let [family, grade] = Net::Geode.draw(key);
        let ore = match (y, crate::nets::group(family)) {
            (..=89, 2..=3) => Prism,
            (..=94, 0 | 3) => Amethyst,
            (_, 0) => Coal,
            (_, 1) => Quartz,
            (_, 2) => Copper,
            _ => Amethyst,
        };
        let (sn, cs) = ((key % 23) as f64 * 0.275).sin_cos();
        let mut seam: Vec<Cell> = Vec::new();
        for l in 0..(34. + grade * 13.) as usize {
            let r = hash(key ^ l as u64);
            let [u, v] = Net::Vein.series(key, l);
            let off = ((r >> 17) % 3) as f64 * 0.56 - 0.56;
            let p = [
                x + (cs * u * 4.2 - sn * off).round() as i32,
                y + (v * 2.6).round() as i32,
                z + (sn * u * 4.2 + cs * off).round() as i32,
            ];
            if let Some(i) = index(p)
                && matches!(a[i], Rock | Rust | Slate | Chalk | Soil)
            {
                a[i] = ore;
                // Fill a single face gap, never a cave or a different
                // mineral. Searching the sampled seam bounds the work.
                if let Some(q) = seam
                    .iter()
                    .find(|q| (0..3).map(|k| (p[k] - q[k]).abs()).sum::<i32>() == 2)
                {
                    let mut joint = p;
                    let dim = (0..3).find(|&k| q[k] != p[k]).unwrap();
                    joint[dim] += (q[dim] - p[dim]).signum();
                    if let Some(k) = index(joint)
                        && matches!(a[k], Rock | Rust | Slate | Chalk | Soil)
                    {
                        a[k] = ore
                    }
                }
                seam.push(p);
            }
        }
    }
    for (x, z) in [
        (-10, -21),
        (-14, -26),
        (-6, -32),
        (2, -30),
        (10, -26),
        (6, -21),
        (14, -34),
        (-8, -39),
        (8, -41),
        (-4, -40),
        (1, -42),
    ] {
        let h = height(x, z);
        for dy in 1..=5 {
            fill(&mut a, [x, h + dy, z], Stem);
        }
        for i in -2i32..=2 {
            for j in -2i32..=2 {
                let d = i.abs() + j.abs();
                if d <= 3 {
                    let n = noise(x + i, h, z + j);
                    fill(
                        &mut a,
                        [x + i, h + 5, z + j],
                        if n % 5 == 0 { Glow } else { Crown },
                    );
                    if d <= 1 || (d == 2 && n % 2 == 0) {
                        fill(&mut a, [x + i, h + 6, z + j], Crown);
                    }
                    if d == 2 && n % 4 == 0 {
                        fill(&mut a, [x + i, h + 4, z + j], Glow)
                    }
                }
            }
        }
    }
    // Visible starting face and an illuminated way down. Drills can reach
    // every one of these cells, including the lights and the last nugget.
    for (k, points) in [
        (
            Copper,
            vec![
                [0, 98, -19],
                [0, 97, -19],
                [1, 98, -19],
                [1, 99, -19],
                [0, 98, -20],
                [-1, 97, -20],
                [4, 99, -19],
                [4, 99, -18],
                [5, 99, -19],
                [3, 99, -19],
                [6, 100, -20],
            ],
        ),
        (
            Quartz,
            vec![
                [-2, 98, -19],
                [-2, 97, -19],
                [-1, 97, -19],
                [0, 98, -21],
                [1, 97, -21],
                [4, 98, -18],
                [5, 98, -18],
                [-3, 97, -24],
            ],
        ),
        (
            Coal,
            vec![[2, 97, -19], [2, 98, -19], [-1, 98, -19], [3, 98, -17]],
        ),
        (
            Amethyst,
            vec![
                [-3, 98, -21],
                [-3, 99, -21],
                [-3, 97, -22],
                [-7, 95, -25],
                [-8, 94, -26],
                [-8, 93, -26],
                [0, 98, -23],
            ],
        ),
        (
            Prism,
            vec![
                [-5, 89, -29],
                [-4, 89, -29],
                [1, 89, -32],
                [6, 84, -35],
                [7, 84, -35],
            ],
        ),
        (
            Glow,
            vec![
                [-3, 97, -20],
                [-6, 96, -21],
                [-7, 96, -24],
                [-5, 92, -26],
                [-5, 91, -28],
                [-8, 91, -29],
                [-2, 94, -32],
                [0, 92, -29],
                [3, 90, -32],
                [7, 85, -34],
                [8, 89, -38],
                [2, 97, -18],
                [-2, 96, -17],
            ],
        ),
        (
            Gold,
            vec![
                [-5, 92, -33],
                [7, 87, -37],
                [-12, 90, -35],
                [12, 92, -21],
                [-9, 85, -31],
                [0, 89, -19],
                [13, 85, -32],
                [1, 96, -42],
            ],
        ),
    ] {
        for p in points {
            fill(&mut a, p, k);
        }
    }
    for x in -1i32..=1 {
        for z in -16..=NEAR {
            fill(
                &mut a,
                [x, 96, z],
                if x == 0 {
                    if z % 3 == 0 { Light } else { Deck }
                } else {
                    Stripe
                },
            );
            fill(&mut a, [x, 95, z], Deck);
            for y in 97..=100 {
                fill(&mut a, [x, y, z], Air);
            }
        }
    }
    for x in 2..=6 {
        for z in -14..=-12 {
            fill(
                &mut a,
                [x, 102, z],
                if x == 4 {
                    Light
                } else if z == -14 {
                    Stripe
                } else {
                    Deck
                },
            );
            if x == 6 && z == -12 || x == 2 && z == -12 {
                for y in 92..=101 {
                    fill(&mut a, [x, y, z], if y == 92 { Light } else { Girder });
                }
            }
        }
    }
    a
}
