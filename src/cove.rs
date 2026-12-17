//! Initial blocks only. As soon as the island is in place it belongs to
//! Horizon. Never reconstruct it from a second inventory or an excavation map.
use crate::strata::{self, Cell, Tile};
use mod_api::{BlockEdit, BlockRun, ServerHost};
use std::collections::BTreeMap;

pub const START: [f64; 3] = [0.5, 97., -14.5];
pub const MOUTH: [f64; 3] = [-3.5, 98.52, -6.6];
pub const HOME: [f64; 3] = [-3.5, 97., -10.5];
pub fn enter(host: &mut dyn ServerHost, home: bool) {
    let [x, y, z] = if home { HOME } else { START };
    let pitch = if home { -2. } else { 2.8 };
    host.commands()
        .run_command(&format!("tp @a {x} {y} {z} 0 {pitch}"));
}
pub fn protected([x, y, z]: Cell) -> bool {
    (y == 82 && strata::index([x, y, z]).is_some())
        || ((95..=96).contains(&y)
            && ((-4..=1).contains(&x) && (-15..=-7).contains(&z)
                || x.abs() <= 1 && (-16..=-15).contains(&z)))
        || (z >= -14 && z <= -4 && y <= 94 && x.abs() <= 9)
        || (z <= -15
            && strata::natural([x, y, z]).protected()
            && strata::natural([x, y, z]) != Tile::Air)
}
pub fn reserved([x, y, z]: Cell) -> bool {
    ((-5..=-3).contains(&x) && (-9..=-5).contains(&z) && (97..=102).contains(&y))
        || (([0, -15] == [x, z] || [-4, -11] == [x, z]) && (97..=98).contains(&y))
}
pub fn cove([x, y, z]: Cell) -> Option<&'static str> {
    if !(-20..=20).contains(&x) || !(-48..=-3).contains(&z) || !(82..=115).contains(&y) {
        return None;
    }
    if z <= -15 {
        return match strata::natural([x, y, z]) {
            Tile::Air => None,
            k => Some(k.id()),
        };
    }
    // A broken arc of moss and basalt around the tidal pool. The middle is
    // a level walk from the two copper blocks to the lip of the nest.
    let d = (x + 1).pow(2) * 2 + (z + 14).pow(2);
    let h = crate::nets::hash((x + 32) as u64 * 97 + (z + 90) as u64);
    if d > 126 + (h % 12) as i32 {
        return None;
    }
    let bowl = (x + 4).pow(2) + (z + 7).pow(2);
    if y < 96 {
        return (y >= 91 + (d / 34) + ((h % 2) as i32)).then_some(if y == 95 {
            "polished_basalt"
        } else {
            "deepslate"
        });
    }
    if y == 96 {
        return Some(match bowl {
            0..=2 => "ochre_froglight",
            3..=5 => "smooth_basalt",
            8..=10 if (x + z) % 2 == 0 => "waxed_oxidized_cut_copper",
            _ if (x, z) == (0, -14)
                || (x, z) == (-2, -13)
                || (x, z) == (-4, -11)
                || (x, z) == (-5, -10) =>
            {
                "shroomlight"
            }
            _ if (x, z) == (-3, -12) || (x, z) == (-3, -11) || (x, z) == (-1, -14) => {
                "mossy_cobblestone"
            }
            _ if d >= 110 => "tuff",
            _ => "moss_block",
        });
    }
    Some(match (x, y, z) {
        (0, 98, -12 | -11)
        | (0, 97, -12)
        | (1, 97, -12)
        | (2, 98, -12)
        | (2, 99, -11)
        | (3, 98, -11) => "copper_ore",
        (0, 98, -10) | (0, 97, -11) | (1, 98, -11) | (2, 97, -11) | (1, 99, -10) | (3, 97, -12) => {
            "nether_quartz_ore"
        }
        (1, 98, -12) | (1, 97, -10) | (2, 99, -12) | (3, 98, -12) | (3, 97, -11) => "coal_ore",
        (0, 97, -10) | (1, 97, -11) | (2, 98, -10) | (2, 97, -10) | (3, 98, -10) => {
            "amethyst_block"
        }
        (1..=3, 97..=98, -12..=-10) | (2, 99, -10) | (4, 97, -12..=-11) => "stone",
        (1..=2, 97, -13) | (3, 99, -11) | (4, 97, -10) => "calcite",
        (1, 99, -11) | (2, 100, -11) | (3, 99, -10) => "moss_block",
        (-6, 97..=99, -13) | (-7, 97..=98, -12) | (5, 97..=100, -12) => "warped_stem",
        (-6, 100, -13) | (5, 101, -12) => "shroomlight",
        (-7..=-5, 100..=101, -14..=-12) | (4..=6, 101..=102, -13..=-11) => "warped_wart_block",
        (-6, 97, -10) | (5, 97, -13) | (-5, 97, -8) => "small_amethyst_bud",
        (-5, 97, -12) | (-5, 97, -13) | (4, 97, -14) | (-1, 97, -9) => "azalea",
        (-2, 97, -9) | (4, 97, -9) => "moss_block",
        _ => return None,
    })
}
pub fn plant(host: &mut dyn ServerHost) -> Result<(), String> {
    let mut plan = BlockEdit::default();
    let mut keys = BTreeMap::new();
    for x in -20..=20 {
        for z in -48..=-3 {
            for y in 82..=115 {
                let Some(id) = cove([x, y, z]) else { continue };
                let block = if let Some(&n) = keys.get(id) {
                    n
                } else {
                    let n = plan.palette.len() as u32;
                    plan.palette.push(
                        host.block_state_id(id)
                            .ok_or_else(|| format!("Unknown block {id}"))?,
                    );
                    keys.insert(id, n);
                    n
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
        }
    }
    host.edit_blocks("minecraft:overworld", &plan).map(|_| ())
}
