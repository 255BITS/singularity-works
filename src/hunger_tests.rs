//! Play the same state transitions as the server. The only synthetic part
//! is the block-state comparison which the Bazzite tests exercise in Horizon.
use crate::{
    cove,
    economy::{Game, Input, Save, Sound},
    geometry::*,
    hunger::*,
    nets::Net,
    orbit::{END_TICK, GATE},
    storage::{pack_cove, read_cove},
    strata::{self, Tile},
    supper, worlds,
};
use std::collections::HashSet;
pub(super) fn fresh() -> Game {
    let mut g = Game::new(Save::default());
    g.pos = cove::HOME;
    g.s.pit.away = 1;
    g.s.pit.visited = true;
    let mut h = Hunger::new();
    h.born = true;
    g.hunger = Some(h);
    g
}
fn h(g: &Game) -> &Hunger {
    g.hunger.as_ref().unwrap()
}
fn hunger(g: &mut Game) -> &mut Hunger {
    g.hunger.as_mut().unwrap()
}
pub(super) fn saved(g: &Game) -> Game {
    assert!(
        h(g).valid(&g.s),
        "invalid at mass {} on tick {}",
        h(g).mass(),
        g.s.active_ticks
    );
    let data = pack_cove(&g.s, h(g), 42).unwrap();
    let (n, s, mut state) = read_cove(&data).expect("round trip");
    assert_eq!(n, 42);
    assert_eq!(state.buffer.len(), h(g).buffer.len());
    state.display_mass = state.mass() as f64;
    let mut copy = Game::new(s);
    copy.hunger = Some(state);
    copy.pos = g.pos;
    copy
}
fn feed(g: &mut Game, k: u8) {
    let from = V::from(cove::HOME) + Y * 1.51 + Z;
    hunger(g).send(k, Source::Gift, from, 0);
    let span = h(g).buffer.last().unwrap().span;
    for _ in 0..span {
        g.digest_tick()
    }
}
pub(super) fn starter(g: &mut Game) {
    let mut bag = Vec::new();
    for p in [
        [0, 98, -12],
        [0, 98, -11],
        [0, 98, -10],
        [0, 97, -11],
        [0, 97, -12],
        [0, 97, -10],
        [1, 98, -12],
        [1, 97, -12],
        [1, 97, -11],
        [1, 98, -11],
        [1, 97, -10],
        [1, 99, -10],
        [2, 98, -12],
        [2, 99, -12],
        [2, 97, -11],
        [2, 99, -11],
    ] {
        let id = cove::cove(p).unwrap();
        let k = food(&format!("minecraft:{id}")).unwrap();
        assert!(g.hunger.as_mut().unwrap().cut(&mut g.s.pit, p, id));
        bag.push(k);
    }
    assert_eq!(h(g).credits, 0);
    assert_eq!(g.s.pit.hand, 16);
    for (i, k) in bag.into_iter().enumerate() {
        if i < 4 {
            feed(g, k)
        } else {
            hunger(g).send(k, Source::Pack, V::from(cove::HOME), 0);
            let span = h(g).buffer[0].span;
            for _ in 0..span {
                g.digest_tick()
            }
        }
        if h(g).bought < 3 && h(g).credits >= h(g).price() {
            g.engineer()
        }
    }
    assert_eq!(g.s.drones, 1);
    assert_eq!(h(g).gifts, 4);
    assert_eq!(h(g).pulled, 12);
    assert!(h(g).valid(&g.s));
}
#[test]
fn no_growth_before_contact_and_no_double_count_on_resume() {
    let mut g = fresh();
    assert!(supper::facing(&g));
    g.tools.yaw = 180.;
    assert!(!supper::facing(&g));
    g.tools.yaw = 0.;
    g.pos = cove::START;
    assert!(!supper::facing(&g));
    let p = [0, 98, -12];
    assert!(!g.hunger.as_mut().unwrap().cut(&mut g.s.pit, p, "stone"));
    assert!(
        g.hunger
            .as_mut()
            .unwrap()
            .cut(&mut g.s.pit, p, "copper_ore")
    );
    assert!(
        !g.hunger
            .as_mut()
            .unwrap()
            .cut(&mut g.s.pit, p, "copper_ore")
    );
    assert_eq!(g.s.pit.hand, 1);
    hunger(&mut g).send(COPPER, Source::Gift, V::from(cove::HOME), 0);
    let span = h(&g).buffer[0].span;
    assert!((26..=38).contains(&span));
    for i in 1..span {
        g.digest_tick();
        if i == span / 2 {
            g = saved(&g)
        }
        assert_eq!((h(&g).credits, h(&g).mass(), g.s.feeds), (0, 1, 0));
        assert_eq!(h(&g).reach(), 0.);
    }
    g.digest_tick();
    assert_eq!((h(&g).credits, h(&g).mass(), g.s.feeds), (1, 3, 1));
    assert_eq!(h(&g).shown(0.), 1.);
    assert!(g.joy.level > 0.5);
    g.engineer();
    assert_eq!((h(&g).credits, h(&g).bought), (0, 1));
    feed(&mut g, COPPER);
    assert_eq!(h(&g).wish, QUARTZ);
    g.engineer();
    feed(&mut g, QUARTZ);
    assert_eq!(h(&g).reach(), 0.);
    feed(&mut g, QUARTZ);
    assert!(h(&g).reach() > 5.);
    assert_eq!(h(&g).wait, 44);
    assert_eq!((h(&g).credits, h(&g).pleased), (4, 4));
    g.engineer();
    assert_eq!(g.s.drones, 0, "first machine requires manual work");
    g = saved(&g);
    for _ in 0..99 {
        g.digest_tick()
    }
    assert_eq!((h(&g).mass(), g.s.feeds, g.s.credits), (9, 4, 0));
}

#[test]
fn learned_selectors_respond_to_real_stacks_and_previous_meals() {
    let mut h = Hunger::new();
    let offers = [
        Offer {
            slot: 1,
            kind: COPPER,
            count: 3,
        },
        Offer {
            slot: 2,
            kind: QUARTZ,
            count: 26,
        },
        Offer {
            slot: 3,
            kind: STONE,
            count: 2,
        },
        Offer {
            slot: 4,
            kind: COAL,
            count: 1,
        },
    ];
    let pick = |s: &Hunger, manual| {
        offers
            .iter()
            .max_by_key(|v| supper::priority(s, **v, 3, manual))
            .unwrap()
            .slot
    };
    assert_eq!(pick(&h, true), 3);
    let mut counts = [[0u16; 4]; 2];
    for (i, mass) in [6, 255].into_iter().enumerate() {
        h.swallowed = mass;
        for j in 0..2048 {
            h.launched = j;
            counts[i][pick(&h, false) as usize - 1] += 1;
        }
    }
    assert!(counts[0][0] > 1430 && counts[1][0] < 750, "{counts:?}");
    assert!(counts[1].iter().all(|&n| n > 250));
    println!("Forage selections from the same four stacks, early then late {counts:?}");
    let mut a = fresh();
    let mut b = fresh();
    for _ in 0..7 {
        feed(&mut a, AMETHYST);
        feed(&mut b, QUARTZ)
    }
    assert_eq!(super::hunger_tests::h(&a).favorite_family(), 3);
    assert_eq!(super::hunger_tests::h(&b).favorite_family(), 1);
    assert!(food("minecraft:diamond_pickaxe").is_none());
    assert!(food("othermod:copper_ore").is_none());
    assert_eq!(flavor(food("minecraft:raw_copper").unwrap()), COPPER);
    assert_eq!(flavor(food("minecraft:amethyst_shard").unwrap()), AMETHYST);
}

#[test]
fn joint_laws_have_meaningful_gameplay_separation() {
    let mean = |model: Net, i| (0..2048).map(|j| model.strength(i, j)).sum::<f64>() / 2048.;
    for net in [Net::Pull, Net::Rapture] {
        println!(
            "{net:?} means by context {:?}",
            [0, 1, 2, 3].map(|i| mean(net, i))
        );
        for i in 0..3 {
            assert!(mean(net, i + 1) > mean(net, i) + 0.10, "{net:?} {i}")
        }
    }
    assert!(mean(Net::Reach, 0) > mean(Net::Reach, 2) + 0.5);
    let mut h = Hunger::new();
    h.gifts = 4;
    let mut last = 0.;
    let mut slow = 90;
    for i in 2..=10 {
        h.swallowed = (1 << i) - 1;
        let near = h.reach();
        println!("Hunger level {i} reach {near:.1} interval {}", h.pace());
        assert!(near > last);
        assert!(h.pace() < slow);
        last = near;
        slow = h.pace();
    }
    assert_eq!(slow, 1);
    assert_eq!(last, 62.);
    h.swallowed = 2047;
    assert_eq!(h.reach(), 83.);
    assert_eq!(h.pace(), 1);
}

pub(super) fn tick(g: &mut Game, blocks: &mut [Tile]) -> usize {
    let mut changed = 0;
    g.s.active_ticks += 1;
    g.tools.update();
    g.joy_tick();
    g.digest_tick();
    let mut edit = |p, old, new| {
        let i = strata::index(p).unwrap();
        assert_eq!(blocks[i], old, "{p:?}");
        assert_eq!(new, Tile::Air);
        assert!(!old.protected());
        assert!(mineral(old).is_some());
        blocks[i] = new;
        changed += 1;
        true
    };
    g.operate_fleet(&mut edit);
    g.ravage(&mut edit);
    changed
}

#[test]
fn actual_blocks_and_all_ten_upgrades_balance_to_the_unit() {
    let mut g = fresh();
    starter(&mut g);
    let mut blocks = strata::map().to_vec();
    let mut edits = 0;
    let mut pace = Vec::new();
    let mut max_buffer = 0;
    let mut peak = 0;
    let mut peak_saved = 0;
    for i in 0..20000 {
        edits += tick(&mut g, &mut blocks);
        max_buffer = max_buffer.max(h(&g).buffer.len());
        if i % 43 == 0 || (i < 182 && i % 4 == 0) {
            let mut scene = Mesh::new(V::from(g.pos) + Y * 1.62);
            let mut out = crate::siphon::Batches::new();
            crate::siphon::scene(&mut out, &mut scene, &g, i as f64 / 20., 0.4);
            peak = peak.max(scene.quads.len());
            let models = out.0.iter().map(|v| v.len()).sum::<usize>();
            assert_eq!(
                models,
                h(&g).buffer.len() + g.s.pit.fleet.iter().map(|f| f.loads.len()).sum::<usize>()
            );
            assert!(
                scene
                    .quads
                    .iter()
                    .all(|q| q.corners.iter().flatten().all(|x| x.is_finite()))
            );
            peak_saved = peak_saved.max(pack_cove(&g.s, h(&g), 3987).unwrap().len());
            g = saved(&g);
        }
        if h(&g).bought < 10 && h(&g).credits >= h(&g).price() {
            let mass = h(&g).mass();
            let old = h(&g).bought;
            pace.push((old + 1, i, mass));
            g.engineer();
            assert_eq!(h(&g).bought, old + 1);
        }
        assert_eq!(g.s.credits, 0);
        assert_eq!(edits, g.s.pit.cut as usize + h(&g).gnaw as usize);
        if h(&g).bought == 10 {
            break;
        }
    }
    println!("upgrades {pace:?}, peak {peak} quads, {max_buffer} in transit, {peak_saved} bytes");
    assert!(!g.s.space.away && h(&g).mass() >= 1024 && g.s.drones == 128);
    assert!(h(&g).torn > 0 && h(&g).mined > 0);
    assert!(edits > 480);
    assert!(g.s.active_ticks > 600 && g.s.active_ticks < 11000);
    assert!(h(&g).valid(&g.s));
}

#[test]
fn rejected_edits_cannot_grow_pip_and_roofs_survive() {
    let mut g = fresh();
    starter(&mut g);
    for i in 0..500 {
        g.s.active_ticks = i;
        g.operate_fleet(&mut |_, _, _| false);
    }
    assert_eq!(g.s.pit.cut, 0);
    assert!(h(&g).buffer.is_empty());
    let center = [4, 103, -19];
    hunger(&mut g).cover(center, true);
    hunger(&mut g).cover(center, true);
    hunger(&mut g).cover(center, false);
    assert!(roof(&h(&g).walls, 4, -19));
    let mut blocks = strata::map().to_vec();
    let initial = blocks.clone();
    for _ in 0..3200 {
        tick(&mut g, &mut blocks);
    }
    for y in strata::LOW..=strata::HIGH {
        let k = strata::index([4, y, -19]).unwrap();
        assert_eq!(initial[k], blocks[k]);
    }
    hunger(&mut g).cover(center, false);
    assert!(!roof(&h(&g).walls, 4, -19));
    assert!(h(&g).valid(&g.s));
}

#[test]
fn in_flight_checkpoint_rejects_corruption_and_has_headroom() {
    let mut g = fresh();
    starter(&mut g);
    for n in 0..MAX_BITES {
        let p = V(-10.123456, 105.41231, -23.64567);
        hunger(&mut g).send((n % FOOD.len()) as u8, Source::Pack, p, (n % 22) as u16);
    }
    assert!(!h(&g).room(1));
    let mut data = pack_cove(&g.s, h(&g), 1).unwrap();
    assert!(read_cove(&data).is_some());
    let k = data.len() / 2;
    data[k] ^= 1;
    assert!(read_cove(&data).is_none());
    let mut bad = saved(&g);
    hunger(&mut bad).buffer[1].key = h(&bad).buffer[0].key;
    assert!(!h(&bad).valid(&bad.s));
    hunger(&mut g).walls = vec![254; 41 * 32];
    let worst = vec![u64::MAX; strata::WORDS];
    g.s.pit.removed = worst;
    hunger(&mut g).shore = vec![u64::MAX; 112];
    let len = pack_cove(&g.s, h(&g), u64::MAX).unwrap().len();
    println!("worst case encoded fields {len}");
    assert!(len < 61000);
}

#[test]
fn the_colony_counts_every_orbital_block_and_the_last_seed() {
    // 9 skies of 1023 cells, plus the last seed. Each trip must remove
    // precisely what it carries, up to the 512-block final return.
    let mut g = fresh();
    starter(&mut g);
    while h(&g).level() < 10 {
        feed(&mut g, STONE)
    }
    while h(&g).bought < 10 {
        g.engineer()
    }
    g.tools.survey.empty = true;
    g.engineer();
    assert!(g.s.space.away);
    let credits = h(&g).credits;
    let mut removed = HashSet::new();
    let mut peak = 0;
    let mut longest = 0;
    let mut checks = 0;
    for k in 0..15500u32 {
        let layer = g.s.space.layer;
        let slot = (layer as usize + g.s.space.round as usize) % 4;
        let catching = g.s.space.haul.as_ref().is_some_and(|a| a.catching()) && k % 2 == 0;
        let input = Input {
            slot,
            pressed: catching,
            ..Default::default()
        };
        g.s.active_ticks += 1;
        g.joy_tick();
        g.orbit_tick(input, &mut |pos, from, to| {
            assert_eq!(to, Tile::Air);
            assert!(removed.insert((layer, pos)));
            assert_ne!(from, Tile::Air);
            true
        });
        assert_eq!(g.s.credits, 0);
        assert_eq!(h(&g).credits, credits);
        assert!(h(&g).valid(&g.s));
        if k % 27 == 0
            || g.s
                .space
                .haul
                .as_ref()
                .is_some_and(|a| a.phase == 2 && a.tick == 1)
        {
            let mut out = crate::siphon::Batches::new();
            let mut m = Mesh::new(worlds::view(&g, 0.45).0);
            crate::cosmic::render(&mut m, &g, k as f64 / 20., 0.45, Some(&mut out));
            let n = out.0.iter().map(|v| v.len()).sum::<usize>();
            assert_eq!(n, g.s.space.haul.as_ref().map_or(0, |a| a.cut as usize));
            assert!(
                m.quads
                    .iter()
                    .all(|q| q.corners.iter().flatten().all(|x| x.is_finite()))
            );
            assert!(
                out.0
                    .iter()
                    .flatten()
                    .all(|v| v.transform.iter().all(|x| x.is_finite()))
            );
            peak = peak.max(m.quads.len());
            longest = longest.max(n);
            checks += 1;
        }
        if k % 809 == 213 && g.s.space.haul.is_some() {
            g = saved(&g);
        }
        if g.s.space.last() && g.theater.closing >= GATE {
            break;
        }
    }
    println!(
        "orbit frames {checks}, largest {longest}, peak {peak}, time {}",
        g.s.active_ticks
    );
    assert_eq!(removed.len(), 9 * 1023);
    assert_eq!(longest, 512);
    assert_eq!(g.s.space.capital(), 1_u128 << 90);
    assert!(g.s.space.last());
    assert!(g.theater.closing >= GATE);
    for ending in 1..=2 {
        let mut state = saved(&g);
        state.theater.held = false;
        state.theater.choice = ending - 1;
        state.orbit_tick(
            Input {
                pressed: true,
                ..Default::default()
            },
            &mut |pos, old, to| {
                assert_eq!((pos, old, to), (worlds::SEED, Tile::Light, Tile::Air));
                true
            },
        );
        assert_eq!(state.s.space.outcome, ending);
        for _ in 0..END_TICK {
            state.orbit_tick(Input::default(), &mut |_, _, _| false)
        }
        assert_eq!(state.theater.epilogue, END_TICK);
        assert_eq!(state.sound, Sound::Win);
        assert!(h(&state).valid(&state.s));
    }
}

#[test]
fn when_the_player_stays_home_the_island_can_run_out() {
    let mut g = fresh();
    starter(&mut g);
    let mut blocks = strata::map().to_vec();
    let mut old = 0;
    let mut unchanged = 0;
    let mut peak = 0;
    let mut expected = 0;
    for i in 0..65000 {
        expected += tick(&mut g, &mut blocks);
        if h(&g).bought < 10 && h(&g).credits >= h(&g).price() {
            g.engineer()
        }
        let n = h(&g).swallowed;
        if n == old {
            unchanged += 1
        } else {
            unchanged = 0
        }
        old = n;
        if i % 201 == 0 {
            assert!(h(&g).valid(&g.s));
            let bytes = pack_cove(&g.s, h(&g), u64::MAX).unwrap();
            peak = peak.max(bytes.len());
        }
        if unchanged > 512 {
            break;
        }
    }
    println!("cleared {expected}, peak save {peak}");
    assert!(expected > 12000);
    assert_eq!(h(&g).mined + h(&g).torn, expected as u32);
    assert!(h(&g).buffer.is_empty());
    assert!(h(&g).valid(&g.s));
    assert!(unchanged > 512);
    assert!(peak < 65536);
}
