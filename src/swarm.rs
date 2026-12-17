//! The work rate comes from parallel aircraft. Each lease names one
//! exposed cell and stays with one machine until its cutter lands.
use crate::{
    economy::{Game, Sound},
    fleet::{BACK, CUT, DOCK, DROP, Flight, OUT},
    geometry::*,
    haul,
    hunger::{FOOD, Hunger, mineral, roof},
    nets::{Net, hash},
    quarry::{Aim, Change, Pit},
    strata::{self, Cell, Tile, center, index, natural},
    supper,
};

const WIDTH: usize = 41;
const DEPTH: usize = 32;
const N: usize = WIDTH * DEPTH;
pub fn column([x, _, z]: Cell) -> Option<usize> {
    ((-20..=20).contains(&x) && (-46..=-15).contains(&z))
        .then(|| (x + 20) as usize * DEPTH + (z + 46) as usize)
}

// Keep the old representation for legacy workshop checksums. A dense
// roster stores two linear addresses instead of six world coordinates.
pub(crate) mod roster {
    use super::*;
    use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeSeq};
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum One {
        Full(Flight),
        Packed((u8, usize, usize, u16, u16, u8, Vec<u32>)),
    }
    pub fn serialize<S: Serializer>(items: &[Flight], s: S) -> Result<S::Ok, S::Error> {
        if items.len() <= 10 {
            return items.serialize(s);
        }
        let mut seq = s.serialize_seq(Some(items.len()))?;
        for f in items {
            seq.serialize_element(&(
                f.stage,
                index(f.at).unwrap_or(strata::SIZE),
                index(f.from).unwrap_or(strata::SIZE),
                f.ticks,
                f.length,
                f.mode,
                &f.loads,
            ))?;
        }
        seq.end()
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Flight>, D::Error> {
        Vec::<One>::deserialize(d)?
            .into_iter()
            .map(|v| {
                Ok(match v {
                    One::Full(f) => f,
                    One::Packed((stage, a, b, ticks, length, mode, loads)) => {
                        let decode = |n| {
                            if n < strata::SIZE {
                                Ok(strata::cell(n))
                            } else if n == strata::SIZE && stage == DOCK {
                                Ok([0; 3])
                            } else {
                                Err(serde::de::Error::custom("bad flight position"))
                            }
                        };
                        Flight {
                            stage,
                            at: decode(a)?,
                            from: decode(b)?,
                            ticks,
                            length,
                            mode,
                            loads,
                        }
                    }
                })
            })
            .collect()
    }
}

#[derive(Clone, Copy)]
struct Spot {
    cell: Cell,
    rank: u8,
    weight: i32,
    ore: bool,
    col: usize,
}

#[derive(Default)]
pub struct Survey {
    candidates: Vec<Spot>,
    eye: V,
    look: V,
    stamp: u64,
    pub empty: bool,
}

pub fn safe(feet: [f64; 3], p: Cell) -> bool {
    (feet[0] - p[0] as f64 - 0.5).abs() >= 1.50 || (feet[2] - p[2] as f64 - 0.5).abs() >= 1.50
}

fn solid(pit: &Pit, h: &Hunger, p: Cell) -> bool {
    let [x, y, z] = p;
    if z <= -15 {
        if let Some(i) = column(p) {
            if h.walls.get(i).is_some_and(|&n| n != 0) && y <= strata::HIGH {
                return true;
            }
            return pit.at(p) != Tile::Air;
        }
        return false;
    }
    if crate::cove::cove(p).is_none() {
        return false;
    }
    if x.abs() > 10 || !(90..=111).contains(&y) || z > -3 {
        return true;
    }
    let i = (((x + 10) * 12 + (z + 14)) * 22 + y - 90) as usize;
    h.shore.get(i / 64).is_none_or(|b| b & (1 << (i % 64)) == 0)
}

// March voxel boundaries, not fixed length samples. A thin ridge or an
// overhead ledge between the player and a seam must occlude the back row.
pub fn sight(pit: &Pit, h: &Hunger, eye: V, target: Cell) -> bool {
    let d = V::from(center(target)) - eye;
    trace(pit, h, eye, d).is_none_or(|hit| hit.at == target)
}

// Sight checks and the jaw's short-range search share exactly the same
// boundary rules. A ray is a finite segment. It stops on any obstruction,
// including protected rock and the columns under player-built roofs.
pub fn trace(pit: &Pit, h: &Hunger, eye: V, d: V) -> Option<Aim> {
    let start = eye.arr();
    let dir = d.arr();
    let mut p = start.map(|a| a.floor() as i32);
    let step = dir.map(|a| if a < 0. { -1 } else { 1 });
    let dt = dir.map(|a| {
        if a.abs() < 1e-10 {
            f64::INFINITY
        } else {
            1. / a.abs()
        }
    });
    let mut next: [f64; 3] = std::array::from_fn(|i| {
        let edge = p[i] as f64 + if step[i] > 0 { 1. } else { 0. };
        if dt[i].is_finite() {
            (edge - start[i]).abs() * dt[i]
        } else {
            f64::INFINITY
        }
    });
    for _ in 0..134 {
        let j = if next[0] <= next[1] && next[0] <= next[2] {
            0
        } else if next[1] <= next[2] {
            1
        } else {
            2
        };
        if next[j] > 1. {
            return None;
        }
        p[j] += step[j];
        next[j] += dt[j];
        if solid(pit, h, p) {
            let mut face = [0; 3];
            face[j] = -step[j];
            return Some(Aim { at: p, face });
        }
    }
    None
}

impl Survey {
    fn scan(
        &mut self,
        pit: &Pit,
        h: &Hunger,
        feet: [f64; 3],
        look: V,
        aim: Option<Cell>,
        tick: u64,
    ) {
        self.candidates.clear();
        self.eye = V::from(feet) + Y * 1.62;
        self.look = look;
        self.stamp = tick;
        let right = if look.1.abs() > 0.99999 {
            X
        } else {
            look.cross(Y).norm()
        };
        let up = right.cross(look);
        let [fx, fz] = pit.focus();
        let focus = aim.filter(|&p| column(p).is_some());
        let goal = focus.unwrap_or([fx, 97, fz]);
        for x in -20..=20 {
            for z in -46..=-15 {
                if roof(&h.walls, x, z) {
                    continue;
                }
                let Some(p) = pit.surface_at(x, z) else {
                    continue;
                };
                let ore = natural(p);
                if !safe(feet, p) || mineral(ore).is_none() || crate::cove::protected(p) {
                    continue;
                }
                let d = V::from(center(p)) - self.eye;
                let depth = look.dot(d);
                // A small margin inside the 59 degree vertical TV frustum.
                let horizontal = right.dot(d).abs();
                let vertical = up.dot(d).abs();
                let on_screen =
                    depth > 0.25 && horizontal < depth * 0.94 && vertical < depth * 0.53;
                let rank = if on_screen && sight(pit, h, self.eye, p) {
                    2
                } else if on_screen {
                    1
                } else {
                    0
                };
                let dist = (x - goal[0]).abs() + (z - goal[2]).abs();
                let weight = if rank > 0 {
                    let angle = (horizontal + vertical * 1.6) / depth;
                    (angle * 24. + d.len() * 0.78).round() as i32
                        + if focus.is_some() { dist.min(25) * 2 } else { 0 }
                } else {
                    dist * 4 + (d.len() * 0.42) as i32
                };
                self.candidates.push(Spot {
                    cell: p,
                    rank,
                    weight,
                    ore: ore.ore().is_some() || matches!(ore, Tile::Coal | Tile::Glow | Tile::Gold),
                    col: column(p).unwrap(),
                });
            }
        }
        self.empty = self.candidates.is_empty();
        self.candidates
            .sort_unstable_by_key(|p| (2 - p.rank, p.weight, p.col));
    }
}

impl Game {
    fn dispatch(&mut self, id: usize, f: &mut Flight, claimed: &[bool; N]) -> bool {
        let look = supper::forward(self);
        let eye = V::from(self.pos) + Y * 1.62;
        let h = self.hunger.as_ref().unwrap();
        let pit = &self.s.pit;
        let survey = &mut self.tools.survey;
        let now = self.s.active_ticks;
        if survey.candidates.is_empty()
            || now.saturating_sub(survey.stamp) >= 4
            || look.dot(survey.look) < 0.96
            || (eye - survey.eye).len() > 0.88
        {
            survey.scan(pit, h, self.pos, look, self.tools.aim.map(|a| a.at), now);
        }
        let wanted = FOOD[h.wish as usize].2;
        let first = f.loads.is_empty();
        let mut pool = Vec::with_capacity(30);
        let mut rich = false;
        let mut wish = false;
        for spot in &survey.candidates {
            let p = spot.cell;
            if claimed[spot.col]
                || !safe(self.pos, p)
                || roof(&h.walls, p[0], p[2])
                || pit.gone(index(p).unwrap())
            {
                continue;
            }
            if !first {
                let delta = V::from(center(p)) - V::from(center(f.at));
                if delta.dot(delta) > 37. {
                    continue;
                }
            }
            if let Some(q) = pool.first() {
                let q: &Spot = q;
                if spot.rank < q.rank || (first && spot.weight > q.weight + 32) {
                    break;
                }
            }
            pool.push(*spot);
            rich |= spot.ore;
            wish |= natural(p) == wanted;
            if pool.len() >= 30 {
                break;
            }
        }
        if pool.is_empty() {
            return false;
        }
        let evidence = if wish {
            3
        } else if rich {
            2
        } else if !first || pool[0].cell[1] < 96 {
            1
        } else {
            0
        };
        let key = hash(
            self.s.appearance
                ^ ((id as u64 + 1) << 36)
                ^ pit.cut as u64
                ^ self.s.work.rotate_left(23),
        );
        let score = Net::Prospector.condition(evidence, key);
        let mode = crate::nets::group(score);
        let penalty =
            (5. + (score - (mode as f32 * 0.6 - 0.9)).clamp(-0.2, 0.2) * 14.).round() as i32;
        let call = self.tools.bore.call(now, eye, look);
        let mut best = i32::MIN;
        let mut chosen = pool[0].cell;
        let top = pool.iter().map(|p| p.cell[1]).max().unwrap();
        for q in pool {
            let p = q.cell;
            let dist = if first {
                0
            } else {
                (p[0] - f.at[0]).abs() + (p[1] - f.at[1]).abs() + (p[2] - f.at[2]).abs()
            };
            let gain = match mode {
                0 => 10 * (p[1] - top),
                1 => 6 * (top - p[1]),
                2 => i32::from(q.ore) * 58,
                _ => i32::from(natural(p) == wanted) * 94 + i32::from(q.ore) * 15,
            };
            // An actual double bite brings the nearby eyes down on the
            // wound. Choose only *after* checking sight, lease and footing.
            let response = call.map_or(0, |(at, key)| {
                let radius = 7.5 + Net::Reach.series(key, id)[0] * 2.;
                let offset = (at - V::from(center(p))).len();
                (crate::worlds::smooth(1. - offset / radius) * 125.).round() as i32
            });
            let pay = gain + response - q.weight - dist * penalty
                + (hash(key ^ q.col as u64) % 15) as i32
                + if self.s.work == 0 && q.ore { 95 } else { 0 };
            if pay > best {
                chosen = p;
                best = pay;
            }
        }
        f.mode = mode as u8;
        f.from = if first { chosen } else { f.at };
        f.at = chosen;
        true
    }

    pub fn swarm_tick(&mut self, edit: &mut Change<'_>) {
        let count = self.s.drones as usize;
        if count == 0 {
            return;
        }
        let mut claimed = [false; N];
        let h = self.hunger.as_ref().unwrap();
        let surge = h.boost(2);
        let power = h.bought;
        let pit = &mut self.s.pit;
        pit.fleet.resize_with(count, Default::default);
        for f in &pit.fleet {
            if f.moving()
                && let Some(i) = column(f.at)
            {
                claimed[i] = true
            }
        }
        let now = self.s.active_ticks;
        let mut cuts = 0;
        for i in 0..count {
            let mut f = std::mem::take(&mut self.s.pit.fleet[i]);
            if f.stage != DOCK {
                f.ticks += 1;
            }
            match f.stage {
                DOCK if !self.s.pit.paused
                    && self.tools.rescan == 0
                    && (i == 0 && self.s.work == 0 || (now + i as u64 * 11) % 7 == 0) =>
                {
                    if self.dispatch(i, &mut f, &claimed) {
                        f.set(OUT, haul::transit(i, &f));
                        claimed[column(f.at).unwrap()] = true;
                    } else if self.tools.survey.empty {
                        self.tools.rescan = 30;
                    }
                }
                OUT if f.ticks >= f.length => {
                    f.from = f.at;
                    f.set(CUT, haul::cut_time(&f, power, surge));
                }
                CUT if f.ticks >= f.length && cuts >= 9 => f.ticks = f.length - 1,
                CUT if f.ticks >= f.length => {
                    let p = f.at;
                    let [x, _, z] = p;
                    let tile = natural(p);
                    let pit = &mut self.s.pit;
                    if let Some(n) = column(p) {
                        claimed[n] = false;
                    }
                    let ok = !pit.paused
                        && safe(self.pos, p)
                        && column(p).is_some()
                        && !roof(&self.hunger.as_ref().unwrap().walls, x, z)
                        && !crate::cove::protected(p)
                        && mineral(tile).is_some()
                        && pit.surface_at(x, z) == Some(p)
                        && pit.at(p) == tile
                        && edit(p, tile, Tile::Air);
                    if ok {
                        let j = index(p).unwrap();
                        pit.dig(j);
                        pit.cut += 1;
                        pit.gems += u32::from(tile == Tile::Gold);
                        f.loads.push(j as u32);
                        cuts += 1;
                        self.tools.burst(p, tile, true);
                        if (V::from(self.pos) - V::from(center(p))).len() < 17.
                            && now % 3 == 0
                            && self.sound == Sound::Quiet
                        {
                            self.sound = Sound::Rotor;
                        }
                    }
                    if ok && f.loads.len() < self.s.pit.hold() && self.dispatch(i, &mut f, &claimed)
                    {
                        f.set(CUT, haul::cut_time(&f, power, surge));
                        claimed[column(f.at).unwrap()] = true;
                    } else {
                        f.from = f.at;
                        f.set(BACK, haul::transit(i, &f));
                    }
                }
                BACK if f.ticks >= f.length => {
                    if f.loads.is_empty() {
                        f = Flight::default();
                    } else {
                        f.set(DROP, 3 + (i % 4) as u16);
                    }
                }
                DROP if f.ticks >= f.length => {
                    // Leave room for the player's next drill strike.
                    let reserve = if self.tools.bore.charge > 0 {
                        2 * crate::drill::width(self.hunger.as_ref().unwrap().bought)
                    } else {
                        12
                    };
                    if self.hunger.as_ref().unwrap().room(f.loads.len() + reserve) {
                        self.land(i, &f.loads);
                        f = Flight::default();
                    } else {
                        f.ticks = f.length - 1;
                    }
                }
                _ => {}
            }
            self.s.pit.fleet[i] = f;
        }
    }
}
