use crate::{
    economy::{Game, HOME, Input, Save},
    orbit::{END_TICK, GATE, RETURN},
    strata::Tile,
    worlds::{self, LAYERS, SEED, TIERS, TOTAL},
};
use std::collections::HashSet;

fn factory(tier: u8) -> Game {
    let mut g = Game::new(Save {
        tier,
        drill: 3 * tier,
        price: 2 * tier,
        drones: tier,
        feeds: 6,
        taps: 24,
        ..Default::default()
    });
    g.s.pit.visited = true;
    g.tools.live = true;
    g
}
fn idle() -> Input {
    Input {
        pos: HOME,
        ..Default::default()
    }
}

#[test]
fn exact_areas_and_whole_planets() {
    let mut sets = HashSet::new();
    for layer in 0..LAYERS as u8 {
        let sites = worlds::sky(layer);
        assert_eq!(sites.len(), TOTAL);
        let mut seen = HashSet::new();
        for s in sites {
            assert_ne!(s.tile, Tile::Air);
            assert_ne!(s.pos, SEED);
            assert!(seen.insert(s.pos));
            assert!(s.pos[1] >= 216 && s.pos[1] <= 232);
        }
        assert!(sets.insert(sites.iter().map(|s| s.pos).collect::<Vec<_>>()));
        if matches!(layer, 4 | 5) {
            for j in 0..10 {
                assert_eq!(sites.iter().filter(|s| s.wave == j).count(), 1 << j);
            }
        }
    }
}
#[test]
fn no_phantom_load_or_duplication_on_reopen() {
    let mut g = factory(10);
    g.tick(idle());
    for _ in 0..80 {
        g.tick(idle());
    }
    g.tick(Input {
        pressed: true,
        ..idle()
    });
    for _ in 0..48 {
        g.world_tick(idle(), &mut |_, _, _| false);
    }
    let v = &g.s.space;
    assert_eq!(v.count(), 0);
    assert_eq!(v.haul.as_ref().unwrap().cut, 0);
    assert_eq!(g.s.credits, 0);
    let mut edits = 0;
    for _ in 0..60 {
        g.world_tick(idle(), &mut |_, _, _| {
            edits += 1;
            true
        });
        if g.s.space.haul.as_ref().is_some_and(|h| h.phase == RETURN) {
            break;
        }
    }
    assert_eq!(edits, 1);
    assert_eq!(g.s.space.haul.as_ref().unwrap().cut, 1);
    g.tick(Input {
        back: true,
        ..idle()
    });
    assert!(!g.s.space.away && g.s.valid());
    g.tick(Input {
        slot: 6,
        pressed: true,
        ..idle()
    });
    assert!(g.s.space.away && g.s.valid());
    g = Game::new(g.s);
    for _ in 0..100 {
        g.world_tick(idle(), &mut |_, _, _| panic!("second cut"));
    }
    assert_eq!(g.s.space.round, 1);
    assert_eq!(g.s.space.count(), 1);
    assert_eq!(g.s.space.capital(), 2);
    assert!(g.s.valid());
}
#[test]
fn tour_and_two_endings() {
    let mut g = factory(10);
    let old = g.s.pit.clone();
    g.tick(idle());
    let mut removed = HashSet::new();
    let mut stages = Vec::new();
    let mut counts = [0u16; LAYERS];
    for _ in 0..15000 {
        assert!(g.s.space.away);
        let v = &g.s.space;
        if v.last() && g.theater.closing == GATE {
            break;
        }
        if stages.last() != Some(&v.layer) {
            stages.push(v.layer);
        }
        let (go, link) = (
            v.haul.is_none() && !v.complete() && g.theater.blink == 0,
            v.haul.as_ref().is_some_and(|h| h.catching()),
        );
        let lane = if v.signal() { v.request() } else { v.round % 4 };
        let n = (lane + 4 - g.theater.lane) % 4;
        let slot = (g.theater.dial + n as usize) % 9;
        let step = v.step();
        let layer = v.layer;
        let capital = v.capital();
        let press = go || link;
        g.world_tick(
            Input {
                pressed: press,
                slot,
                ..idle()
            },
            &mut |p, was, to| {
                assert_ne!(p, SEED);
                assert!(removed.insert((layer, p)));
                assert_ne!(was, Tile::Air);
                assert_eq!(to, Tile::Air);
                counts[layer as usize] += 1;
                true
            },
        );
        if g.s.space.step() != step {
            assert_eq!(g.s.space.capital(), capital * 2);
            assert_eq!(g.s.space.count() + 1, 1 << g.s.space.round);
        }
        assert_eq!(old, g.s.pit);
        assert!(g.s.valid(), "{:?}", g.s.space);
        if g.s.active_ticks % 99 == 0 {
            let repacked = serde_json::to_vec(&g.s).unwrap();
            let decoded: Save = serde_json::from_slice(&repacked).unwrap();
            assert_eq!(decoded, g.s);
            assert!(repacked.len() < 65536);
        }
    }
    assert_eq!(stages.len(), LAYERS);
    assert_eq!(counts, [1023; 9]);
    assert_eq!(g.s.space.capital(), 1u128 << 90);
    assert_eq!(g.s.space.links, 90);
    assert_eq!(g.s.space.relics, 511);
    assert!(g.s.credits > 0 && g.s.space.rescues > 0 && g.s.space.smiles > 0);
    let earned = g.s.credits;
    let pick = Input {
        slot: g.theater.dial,
        pressed: true,
        ..idle()
    };
    g.tick(pick);
    assert!(g.s.valid());
    assert_eq!(g.s.space.outcome, 1);
    for _ in 0..END_TICK + 10 {
        g.tick(idle());
    }
    g.tick(Input {
        pressed: true,
        ..idle()
    });
    assert_eq!(g.s.space.outcome, 0);
    g.tick(idle());
    g.tick(Input {
        pressed: true,
        ..idle()
    });
    assert_eq!(g.s.space.outcome, 2);
    assert_eq!(g.s.space.endings, 3);
    assert_eq!(g.s.credits, earned);
    assert!(g.s.valid());
    g.tick(Input {
        back: true,
        ..idle()
    });
    assert!(!g.s.space.away);
    assert_eq!(g.s.pit, old);
    assert!(g.s.valid());
    assert!(!g.s.orbit_due());
    println!(
        "All {} address checks, {} doubles, {} echo catches and both outcomes",
        removed.len(),
        g.s.space.step(),
        g.s.space.links
    );
}
#[test]
fn launch_is_offered_once_and_unlocks_follow_factories() {
    for tier in 0..=10 {
        let mut g = factory(tier);
        g.tick(idle());
        assert_eq!(g.s.space.away, tier >= 2);
        if tier < 2 {
            continue;
        }
        g.tick(Input {
            back: true,
            ..idle()
        });
        for _ in 0..25 {
            g.tick(idle());
        }
        assert!(!g.s.space.away);
        g.tick(Input {
            slot: 6,
            pressed: true,
            ..idle()
        });
        assert!(g.s.space.away);
        for _ in 0..14000 {
            g.tick(Input {
                down: g.theater.age > 10,
                ..idle()
            });
            if g.s.space.complete() && g.theater.closing == GATE {
                break;
            }
        }
        let limit = TIERS.iter().filter(|&&n| n <= tier).count();
        assert_eq!(g.s.space.step(), 10 * limit as u8);
        assert!(g.s.valid());
        if tier < 10 {
            assert!(!g.s.orbit_ready());
            g.tick(Input {
                back: true,
                ..idle()
            });
            assert!(!g.s.space.away);
            let next = TIERS[limit];
            g.s.tier = next;
            g.s.drill = next * 3;
            g.s.price = next * 2;
            g.s.drones = next;
            for _ in 0..20 {
                g.tick(idle());
            }
            assert!(g.s.space.away && g.s.valid());
            assert_eq!(g.s.space.layer, limit as u8);
            assert_eq!(g.s.space.round, 0);
        }
    }
}
#[test]
fn invalid_manifest_and_impossible_transfers_are_rejected() {
    let mut g = factory(4);
    g.tick(idle());
    for _ in 0..48 {
        g.tick(idle());
    }
    g.tick(Input {
        pressed: true,
        ..idle()
    });
    assert!(g.s.valid());
    let mut s = g.s.clone();
    s.space.haul.as_mut().unwrap().order[0] = 1023;
    assert!(!s.valid());
    s = g.s.clone();
    s.space.taken[0] = 1;
    assert!(!s.valid());
    s = g.s.clone();
    s.space.haul.as_mut().unwrap().lane = 255;
    assert!(!s.valid());
    s = g.s.clone();
    s.space.haul.as_mut().unwrap().order.clear();
    assert!(!s.valid());
    s = g.s.clone();
    s.space.layer = 255;
    assert!(!s.valid());
    s = g.s.clone();
    s.space.round = 10;
    assert!(!s.valid());
    s = g.s.clone();
    s.space.prediction = 4;
    assert!(!s.valid());
    s = g.s;
    s.space.outcome = 1;
    assert!(!s.valid());
}

#[test]
fn orbital_budget_and_motion() {
    use crate::orbit::{Haul, MINE, OUT};
    let mut peak = (0, 0, 0, 0);
    for layer in 0..LAYERS as u8 {
        let mut g = factory(10);
        g.tick(idle());
        g.s.space.layer = layer;
        g.s.space.smiles = 64;
        g.s.space.round = 9;
        g.s.below.core = 2;
        let order = g.s.space.order(3);
        g.delight(3);
        for frame in 0..90 {
            g.s.active_ticks = frame * 2 + 37;
            g.joy_tick();
            let phase = [OUT, MINE, RETURN, 3, 4, 5][frame as usize % 6];
            let v = &mut g.s.space;
            v.round = if phase < 3 { 9 } else { 10 };
            g.theater.age = 45;
            g.theater.closing = if phase == 3 {
                46
            } else if phase > 3 {
                GATE
            } else {
                0
            };
            v.outcome = if layer == 8 {
                phase.saturating_sub(3)
            } else {
                0
            };
            g.theater.epilogue = 128;
            v.haul = (phase < 3).then(|| Haul {
                phase,
                linked: phase == RETURN,
                cut: if phase == OUT { 0 } else { 512 },
                lane: 2,
                tick: 9,
                order: order.clone(),
                ..Default::default()
            });
            let (cam, _) = worlds::view(&g, 0.33);
            let m = crate::sky::assemble(&g, cam, 0.33);
            peak = peak.max((m.quads.len(), layer, phase, frame));
            assert!(m.quads.len() < 4096, "{peak:?}");
            assert!(
                m.quads
                    .iter()
                    .flat_map(|q| q.corners)
                    .flatten()
                    .all(|v| v.is_finite() && v.abs() < 650.)
            );
        }
    }
    println!("Orbit peak {:?} of 4096", peak);
}
