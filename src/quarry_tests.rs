//! In-memory world with the same compare-before-write semantics as LevelRef.
//! Integrated tests separately read Horizon's live block and save data.
use crate::{
    economy::{Game, HOME, Input, Save},
    fleet::*,
    quarry::*,
    strata::*,
};

struct Sandbox {
    game: Game,
    blocks: Vec<Tile>,
    edits: Vec<(Cell, Tile, Tile)>,
}
impl Sandbox {
    fn new(fleet: u8) -> Self {
        let mut game = Game::new(Save {
            drones: fleet,
            ..Default::default()
        });
        game.s.pit.visited = true;
        Self {
            game,
            blocks: map().to_vec(),
            edits: vec![],
        }
    }
    fn tick(&mut self, input: Input) {
        let Self {
            game,
            blocks,
            edits,
        } = self;
        game.world_tick(input, &mut |p, old, new| {
            let i = index(p).unwrap();
            if blocks[i] != old {
                return false;
            }
            assert!(!old.protected() || old == Tile::Air);
            assert_ne!(old, new);
            blocks[i] = new;
            edits.push((p, old, new));
            true
        });
    }
    fn wait(&mut self, t: u32) {
        for _ in 0..t {
            self.tick(Input {
                pos: HOME,
                ..Default::default()
            });
        }
    }
    fn point(&mut self, slot: usize, p: Cell, count: usize) {
        self.game.s.pit.away = 1;
        self.game.tools.aim = Some(Aim {
            at: p,
            face: [0, 0, 1],
        });
        for j in 0..count {
            self.tick(Input {
                pos: HEAD,
                slot,
                pressed: j == 0,
                down: true,
                ..Default::default()
            });
        }
    }
}
#[test]
fn geology_is_stable_walkable_and_has_real_deposits() {
    for i in 0..SIZE {
        assert_eq!(index(cell(i)), Some(i));
        if reserved(cell(i)) {
            assert_eq!(map()[i], Tile::Air);
        }
    }
    for k in [
        Tile::Copper,
        Tile::Quartz,
        Tile::Amethyst,
        Tile::Prism,
        Tile::Coal,
    ] {
        assert!(map().iter().filter(|&&t| t == k).count() > 60, "{k:?}");
    }
    assert_eq!(map().iter().filter(|&&t| t == Tile::Gold).count(), 8);
    for z in -17..=-11 {
        assert_ne!(natural([0, 96, z]), Tile::Air);
    }
    assert_eq!(natural([0, 98, -19]), Tile::Copper);
    assert_eq!(natural([0, 98, -20]), Tile::Copper);
    assert_eq!(natural([0, 98, -21]), Tile::Quartz);
    for j in 0..=9 {
        let y = 97 - j / 2;
        let z = -20 - j;
        // Keep both shoulders of the entrance clear, even while stepping
        // down. Deeper in the chamber the glowcaps flank the central path.
        let half = if j <= 5 { 1 } else { 0 };
        for x in -5 - half..=-5 + half {
            for b in 0..=2 {
                let p = [x, y + b, z];
                assert_eq!(natural(p), Tile::Air, "{p:?}");
            }
        }
    }
}
#[test]
fn holding_on_air_or_a_stale_target_cannot_make_ore() {
    let mut run = Sandbox::new(0);
    let p = [0, 98, -19];
    run.blocks[index(p).unwrap()] = Tile::Air;
    run.point(0, p, 35);
    assert!(run.edits.is_empty());
    assert_eq!(run.game.s.inventory(), 0);
    run.blocks[index(p).unwrap()] = Tile::Copper;
    run.point(0, p, 55);
    assert_eq!(run.edits.len(), 1);
    assert_eq!(run.game.s.cargo, [4, 0, 0, 0]);
    assert_eq!(run.game.s.pit.hand, 1);
    run.point(0, [0, 96, -14], 50);
    assert_eq!(run.edits.len(), 1);
}
#[test]
fn tool_progress_restarts_on_a_different_face_and_placements_cannot_print_ore() {
    let mut run = Sandbox::new(0);
    run.point(0, [1, 98, -19], 6);
    run.point(0, [0, 98, -19], 6);
    assert!(run.edits.is_empty());
    run.point(0, [-1, 98, -19], 7);
    assert_eq!(run.game.s.pit.stock, [0, 0, 3, 0]);
    run.point(3, [-1, 98, -20], 1);
    assert_eq!(run.game.s.pit.stock, [0, 0, 2, 0]);
    assert_eq!(run.game.s.pit.at([-1, 98, -19]), Tile::Lamp);
    run.point(0, [-1, 98, -19], 6);
    assert_eq!(run.game.s.pit.stock, [0, 0, 3, 0]);
    assert_eq!(run.game.s.pit.hand, 1);
    assert_eq!(run.game.s.inventory(), 0);
    assert!(run.game.s.pit.builds.is_empty());
    assert!(intersects(HEAD, [0, 97, -15]));
    assert!(intersects(HEAD, [0, 98, -15]));
    assert!(!intersects(HEAD, [0, 96, -15]));
}

fn set_to_cut(run: &mut Sandbox, at: Cell) {
    run.game.s.pit.fleet = vec![Flight {
        stage: CUT,
        at,
        from: at,
        length: 13,
        ticks: 12,
        ..Default::default()
    }];
}
#[test]
fn feet_roofs_obsolete_targets_and_unloaded_chunks_cancel_the_cut() {
    for cause in 0..4 {
        let mut run = Sandbox::new(1);
        let mut pos = HOME;
        let p = run.game.s.pit.surface_at(4, -19).unwrap();
        let i = index(p).unwrap();
        set_to_cut(&mut run, p);
        match cause {
            0 => {
                pos = center(p);
                pos[1] += 0.5;
            }
            1 => {
                let upper = i + 1;
                run.game.s.pit.builds.insert(upper as u32, 2);
                run.blocks[upper] = Tile::Lamp;
            }
            2 => {
                run.blocks[i] = Tile::Air;
                run.game.s.pit.dig(i);
            }
            _ => run.blocks[i] = Tile::Air,
        }
        run.tick(Input {
            pos,
            ..Default::default()
        });
        run.game.s.pit.paused = true;
        run.wait(95);
        assert!(run.edits.is_empty(), "cause {cause}");
        assert_eq!(run.game.s.pit.cut, 0);
        assert_eq!(run.game.s.work, 0);
        assert_eq!(run.game.s.credits + run.game.s.inventory() as u128, 0);
    }
}
#[test]
fn a_landing_resumes_exactly_once_even_if_recalled() {
    let mut run = Sandbox::new(1);
    run.game.s.pit.marker = Some(BEGIN);
    let x = run.game.s.pit.surface_at(4, -19).unwrap();
    assert_eq!(natural(x), Tile::Copper);
    set_to_cut(&mut run, x);
    run.wait(1);
    assert_eq!(run.game.s.pit.cut, 1);
    assert_eq!(run.game.s.inventory(), 0);
    run.game.s.pit.paused = true;
    run.wait(39);
    let s = &run.game.s;
    assert!(s.valid());
    assert_eq!(s.pit.fleet[0].stage, DROP);
    assert_eq!(s.work, 0);
    let bytes = serde_json::to_vec(&run.game.s).unwrap();
    run.game = Game::new(serde_json::from_slice(&bytes).unwrap());
    run.wait(99);
    assert_eq!(run.game.s.cargo, [2, 0, 0, 0]);
    assert_eq!(run.game.s.work, 1);
    assert_eq!(run.game.s.pit.cut, 1);
    assert_eq!(run.game.s.pit.at(x), Tile::Air);
    assert_eq!(run.edits.len(), 1);
}
#[test]
fn a_marked_exhausted_strip_stops_paying_even_with_ten_drones() {
    let mut run = Sandbox::new(10);
    run.game.s.pit.marker = Some(BEGIN);
    let [x, z] = BEGIN;
    let top = run.game.s.pit.surface_at(x, z).unwrap();
    let roof = index(top).unwrap() + 1;
    run.game.s.pit.builds.insert(roof as u32, 0);
    run.blocks[roof] = Tile::Paving;
    run.wait(4000);
    assert!(run.edits.len() > 330);
    for (p, k, after) in &run.edits {
        assert!((p[0] - x).abs() <= 2 && (p[2] - z).abs() <= 2);
        assert!(p[0] != x || p[2] != z);
        assert_eq!(*after, Tile::Air);
        assert_eq!(natural(*p), *k);
    }
    for i in x - 2..=x + 2 {
        for j in z - 2..=z + 2 {
            assert_eq!(run.game.s.pit.surface_at(i, j), None);
        }
    }
    assert_eq!(run.game.s.pit.cut as usize, run.edits.len());
    assert_eq!(run.blocks[roof], Tile::Paving);
    assert_eq!(run.blocks[roof - 1], natural(top));
    let before = run.game.s.clone();
    run.wait(480);
    assert_eq!(before.cargo, run.game.s.cargo);
    assert_eq!(before.credits, run.game.s.credits);
    assert_eq!(before.work, run.game.s.work);
    assert_eq!(before.pit, run.game.s.pit);
    run.game.s.pit.marker = None;
    run.wait(180);
    assert!(run.game.s.pit.cut > before.pit.cut);
}
#[test]
fn host_accepted_edits_and_delivered_manifest_balance() {
    let mut run = Sandbox::new(1);
    run.wait(6850);
    run.game.s.pit.paused = true;
    run.wait(100);
    let s = &run.game.s;
    assert!(s.work >= 40);
    let mut bag = [0u64; 4];
    let mut payment = 0;
    let mut q = Pit::default();
    for (p, k, _) in &run.edits {
        assert_eq!(s.pit.at(*p), Tile::Air);
        if let Some((index, grade)) = k.ore() {
            bag[index] += 1 << (grade - 1);
        } else if *k == Tile::Gold {
            payment += 32;
        } else {
            q.deposit(*k);
            payment += 1;
        }
    }
    assert_eq!(s.pit.stock, q.stock);
    let reserve = s.portion() * 2;
    let sold = bag.iter().map(|n| n.saturating_sub(reserve)).sum::<u64>();
    assert_eq!(s.sold, sold);
    assert_eq!(bag.map(|n| n.min(reserve)), s.cargo);
    assert_eq!(s.credits, payment + sold as u128);
    assert_eq!(s.pit.cut as usize, run.edits.len());
}

#[test]
fn same_tick_pick_wins_and_fleet_cannot_duplicate_the_ore() {
    let mut run = Sandbox::new(1);
    let p = run.game.s.pit.surface_at(4, -19).unwrap();
    set_to_cut(&mut run, p);
    run.game.tools.struck = Some(p);
    run.game.tools.progress = Tile::Copper.effort(0) - 1;
    run.point(0, p, 1);
    run.game.s.pit.paused = true;
    run.game.s.pit.away = 0;
    run.wait(88);
    assert_eq!(run.edits.len(), 1);
    assert_eq!((run.game.s.pit.hand, run.game.s.pit.cut), (1, 0));
    assert_eq!(run.game.s.cargo, [4, 0, 0, 0]);
    assert_eq!(run.game.s.work, 0);
}
#[test]
fn a_new_marker_or_a_recall_cancels_old_claims_before_they_land() {
    for tool in [6, 7] {
        let mut run = Sandbox::new(1);
        let p = run.game.s.pit.surface_at(4, -19).unwrap();
        set_to_cut(&mut run, p);
        run.point(tool, [-2, 98, -19], 1);
        assert!(run.edits.is_empty());
        assert_eq!(run.game.s.pit.fleet[0].stage, BACK);
        assert_eq!(run.game.s.pit.cut, 0);
        run.game.s.pit.away = 0;
        run.wait(400);
        assert_eq!(run.game.s.pit.at(p), natural(p));
        if tool == 6 {
            assert!(run.game.s.pit.cut > 0);
            assert!(run.edits.iter().all(|(p, _, _)| (-4..=0).contains(&p[0])));
        } else {
            assert_eq!(run.game.s.pit.cut, 0);
        }
    }
}
#[test]
fn the_last_tier_fits_every_quarry_camera_while_cutting() {
    use crate::geometry::V;
    let mut run = Sandbox::new(10);
    let s = &mut run.game.s;
    s.drill = 30;
    s.price = 20;
    s.tier = 10;
    s.stars = 40;
    s.feeds = 100;
    let mut peak = 0;
    let mut modes = [false; 4];
    for i in 0..480 {
        run.wait(1);
        let game = &mut run.game;
        assert!(game.s.valid());
        for (j, f) in game.s.pit.fleet.iter().enumerate() {
            modes[f.mode as usize] = true;
            assert!(
                crate::excavation::pose(j, f, 0.3)
                    .arr()
                    .iter()
                    .all(|x| x.is_finite())
            );
        }
        if i % 7 != 0 {
            continue;
        }
        game.s.pit.away = 2;
        game.track();
        for view in 0..4 {
            game.tools.view = view;
            let (cam, aim) = crate::excavation::vantage(game, 0.54);
            assert!((cam - aim).len() > 1.);
            if view == 3 {
                game.s.pit.away = 1;
            }
            let m = crate::sky::assemble(
                game,
                if view == 3 { V(0.5, 98.62, -14.5) } else { cam },
                0.54,
            );
            peak = peak.max(m.quads.len());
            assert!(
                m.quads.len() < if view == 3 { 3990 } else { 4096 },
                "view {view} needs {}",
                m.quads.len()
            );
        }
        game.s.pit.away = 0;
    }
    assert_eq!(modes, [true; 4]);
    println!("Quarry camera peak {peak}/4096");
}
#[test]
fn excavation_mask_and_all_placed_blocks_fit_one_checkpoint() {
    let mut s = Save {
        tier: 10,
        drill: 30,
        price: 20,
        drones: 10,
        stars: 40,
        ..Default::default()
    };
    let q = &mut s.pit;
    q.visited = true;
    // A maximally fragmented player build in completely mined-out terrain.
    for i in (0..SIZE).rev() {
        if !map()[i].protected() {
            q.dig(i);
            q.cut += 1;
        }
        if q.builds.len() < MAX_BUILD && !reserved(cell(i)) && (q.gone(i) || map()[i] == Tile::Air)
        {
            q.builds.insert(i as u32, (i % 4) as u8);
        }
    }
    q.fleet = vec![Flight::default(); 10];
    assert!(s.valid());
    let bytes = serde_json::to_vec(&s).unwrap();
    println!("Large quarry checkpoint {} bytes", bytes.len());
    assert!(bytes.len() < 55000);
    let loaded: Save = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(s, loaded);
}

#[test]
fn full_auto_strip_depletes_all_reachable_land_and_then_comes_to_rest() {
    let mut run = Sandbox::new(10);
    run.game.s.tier = 10;
    run.game.s.drill = 30;
    run.game.s.price = 20;
    // Independent oracle: a column stops at its first fixed structure.
    // The foundations under the arrival platform must survive.
    let mut expected = run.blocks.clone();
    let mut total = 0;
    for x in -LIMIT..=LIMIT {
        for z in FAR..=NEAR {
            for y in (LOW..=HIGH).rev() {
                let i = index([x, y, z]).unwrap();
                if expected[i] == Tile::Air {
                    continue;
                }
                if expected[i].protected() {
                    break;
                }
                expected[i] = Tile::Air;
                total += 1;
            }
        }
    }
    let mut frame = 0;
    while frame < 155000 && run.edits.len() < total {
        run.wait(100);
        frame += 100;
    }
    run.wait(160);
    assert_eq!(run.edits.len(), total);
    assert_eq!(run.game.s.pit.gems, 8);
    assert!(run.game.s.pit.fleet.iter().all(|d| d.stage == DOCK));
    assert_eq!(run.game.s.pit.cut as usize, total);
    assert_eq!(run.blocks.len(), expected.len());
    for (i, (actual, wanted)) in run.blocks.iter().zip(&expected).enumerate() {
        assert_eq!(actual, wanted, "cell {i}");
    }
    let s = run.game.s.clone();
    run.wait(95);
    assert_eq!(s.work, run.game.s.work);
    assert_eq!(s.cargo, run.game.s.cargo);
    assert_eq!(s.credits, run.game.s.credits);
    assert_eq!(s.pit, run.game.s.pit);
    assert!(s.valid());
    run.game.tools.live = true;
    let mut core = crate::island::nucleus(s.ore);
    run.game.world_tick(
        Input {
            slot: 0,
            pressed: true,
            down: true,
            pos: HOME,
            back: false,
        },
        &mut |p, k, next| {
            assert_eq!(p, [0, 97, 0]);
            assert_eq!(k, core);
            core = next;
            true
        },
    );
    assert_eq!(core, Tile::Air);
    assert!(run.game.s.inventory() > s.inventory());
    assert_eq!(run.game.s.work, s.work);
    println!(
        "Exhaustion {total} natural blocks in {frame} ticks / {} trips",
        s.work
    );
}

fn starter() -> Sandbox {
    let mut sim = Sandbox::new(0);
    let ore = Tile::Copper;
    let base = sim.game.s.pick_time(ore);
    for (n, p) in [
        [0, 98, -19],
        [0, 98, -20],
        [0, 98, -21],
        [1, 98, -19],
        [1, 97, -19],
        [0, 97, -19],
        [-1, 97, -19],
        [-1, 97, -20],
        [-1, 98, -19],
        [-2, 98, -19],
        [-2, 97, -19],
        [1, 99, -19],
        [1, 98, -20],
        [1, 97, -20],
        [2, 98, -19],
        [2, 97, -19],
    ]
    .into_iter()
    .enumerate()
    {
        assert!(!sim.game.s.pit.at(p).protected());
        sim.point(0, p, 16);
        let q = &sim.game.s;
        assert_eq!(q.pit.hand, n as u32 + 1);
        assert_eq!(
            q.chips(),
            match n {
                0..=2 => 0,
                3..=6 => 1,
                7..=14 => 2,
                _ => 3,
            }
        );
        assert_eq!(
            q.pick_time(ore),
            if n < 3 { base } else { base.div_ceil(2) }
        );
        if n == 7 {
            assert!(sim.game.tools.scan > 0 && sim.game.tools.ping.is_some());
        }
        if n == 14 {
            assert!(q.sale() >= 22);
            sim.game.buy_first();
            assert_eq!((sim.game.s.sold, sim.game.s.drones), (0, 0));
        }
    }
    assert_eq!(sim.game.s.pit.cut, 0);
    assert_eq!(sim.game.s.cost(4), 22);
    sim
}

#[test]
fn the_16th_break_builds_a_drone_and_the_lens_tracks_the_first_haul() {
    let mut sim = starter();
    let count = sim.game.s.inventory();
    sim.point(7, [0, 98, -19], 1);
    assert_eq!(
        (sim.game.s.inventory(), sim.game.s.credits),
        (count - 22, 0)
    );
    assert_eq!((sim.game.s.drones, sim.game.s.sold), (1, 22));
    assert_eq!(sim.game.tools.view, 3);
    let mut stages = [false; 5];
    for _ in 0..165 {
        let g = &sim.game;
        if g.s.work > 0 {
            break;
        }
        assert_eq!((g.s.inventory(), g.s.credits), (count - 22, 0));
        let f = &g.s.pit.fleet[0];
        stages[f.stage as usize] = true;
        for dt in [0., 0.5] {
            let (cam, _) = crate::excavation::vantage(g, dt);
            let airframe = crate::excavation::pose(0, f, dt);
            for j in 0..=36 {
                let p = cam
                    .mix(airframe, j as f64 / 36.)
                    .arr()
                    .map(|x| x.floor() as i32);
                assert_eq!(
                    g.s.pit.at(p),
                    Tile::Air,
                    "obstructed at {p:?}, phase {} tick {}",
                    f.stage,
                    f.ticks
                );
            }
        }
        sim.tick(Input {
            pos: PLATFORM,
            ..Default::default()
        });
    }
    assert_eq!(stages, [false, true, true, true, true]);
    let s = &sim.game.s;
    assert_eq!((s.work, s.pit.cut, s.chips()), (1, 4, 4));
    assert!(s.credits + s.sale() >= (count - 22) as u128 + 7);
    assert_eq!(sim.edits.len(), 20);
    assert!(s.valid());
    // Staying to watch several flights must not time out the Dock & Rig shortcut.
    for _ in 0..540 {
        sim.tick(Input {
            pos: PLATFORM,
            ..Default::default()
        });
    }
    assert!(sim.game.s.work >= 4 && sim.game.first_flight);
    sim.tick(Input {
        pos: PLATFORM,
        back: true,
        ..Default::default()
    });
    assert_eq!(sim.game.slot, 7);
    assert!(!sim.game.first_flight);
}

#[test]
fn a_seam_pick_follows_contiguous_ore_and_never_duplicates_on_failure() {
    let mut sim = Sandbox::new(0);
    for p in [[-1, 98, -19], [-2, 98, -19], [-2, 97, -19], [-1, 97, -19]] {
        sim.point(0, p, 16);
    }
    sim.game.kit(0);
    assert_eq!(sim.game.s.capacity(), 2);
    let before = sim.game.s.inventory();
    sim.point(0, [0, 98, -19], 8);
    assert_eq!(
        (sim.game.s.pit.hand, sim.game.s.inventory()),
        (6, before + 8)
    );
    assert_eq!(sim.blocks[index([0, 98, -20]).unwrap()], Tile::Air);
    assert_eq!(sim.blocks[index([0, 98, -21]).unwrap()], Tile::Quartz);
    // Invalidate the one connected neighbour in the host, not in the mod.
    sim.blocks[index([1, 99, -19]).unwrap()] = Tile::Air;
    sim.point(0, [1, 98, -19], 8);
    assert_eq!(
        (sim.game.s.pit.hand, sim.game.s.inventory()),
        (7, before + 12)
    );
    assert!(sim.game.s.valid());
}

#[test]
fn a_new_factory_can_finish_all_ten_workshops_without_another_pick_swing() {
    for seed in 0..4 {
        let mut sim = starter();
        let g = &mut sim.game;
        g.s.appearance = 6108204737921953 + seed;
        let hand = g.s.pit.hand;
        let taps = g.s.taps;
        g.buy_first();
        for _ in 0..155 {
            sim.tick(Input {
                pos: PLATFORM,
                ..Default::default()
            });
        }
        sim.tick(Input {
            pos: PLATFORM,
            back: true,
            ..Default::default()
        });
        let mut times = vec![];
        let mut max_wait = 0;
        let mut waited = 0;
        for i in 0..3600 {
            let g = &mut sim.game;
            if g.s.done() {
                break;
            }
            let s = &g.s;
            assert!(s.valid());
            let next = s.needed().unwrap_or(8);
            let mut input = Input {
                slot: g.slot,
                pos: HOME,
                ..Default::default()
            };
            // Idle for a half second between decisions. Spend chip awards
            // on logistics. No mine, sale, order, feed or side activity input.
            let mut bought = false;
            for k in [3, 1, 2, 2, 1, 3] {
                let now = g.s.rig.levels[k];
                if now >= 2 || (now == 1 && g.s.rig.levels[1..].contains(&0)) {
                    continue;
                }
                if k == 3 && now == 1 && (g.s.rig.levels[1..3].contains(&1)) {
                    continue;
                }
                if g.s.chips() >= g.s.rig_cost(k) {
                    g.kit(k);
                    bought = true;
                    break;
                }
            }
            let t = g.s.tier;
            if !bought && next != 1 && g.s.credits >= g.s.cost(next) {
                input.slot = next;
                input.down = true;
                input.pressed = true;
                max_wait = max_wait.max(waited);
                waited = 0;
            } else {
                waited += 1
            }
            sim.tick(input);
            if sim.game.s.tier != t {
                times.push((i / 2, sim.game.s.work, sim.game.s.pit.cut));
            }
            for _ in 0..9 {
                sim.tick(Input {
                    pos: HOME,
                    slot: sim.game.slot,
                    ..Default::default()
                });
            }
        }
        let g = &sim.game;
        println!(
            "Factory {seed} (seconds/trips/cut) {times:?} longest wait {}s",
            max_wait / 2
        );
        assert_eq!(g.s.pit.hand, hand);
        assert_eq!(g.s.taps, taps);
        assert!(
            g.s.valid() && g.s.done(),
            "tier {} work {} meals {} levels {:?}, earned {}, cash {} ore {:?} need {:?} active {:?}",
            g.s.tier,
            g.s.work,
            g.s.meals,
            g.s.rig.levels,
            g.s.earned(),
            g.s.credits,
            g.s.cargo,
            g.s.needed(),
            g.scene
        );
        assert_eq!((g.s.below.dives, g.s.scans, g.s.total_misses), (0, 0, 0));
        assert!(g.s.pit.cut < 16000 && g.s.work > 0);
    }
}

#[test]
fn surge_can_only_pay_for_a_loaded_trip_and_chip_purchases_are_bounded() {
    let mut sim = starter();
    sim.game.buy_first();
    sim.game.s.pit.paused = true;
    // The core and player-made structures do not count as field samples.
    sim.game.mine(true);
    assert_eq!(sim.game.s.rig.surge, 0);
    sim.game.s.pit.stock[0] = 1;
    sim.point(1, [0, 97, -19], 1);
    assert_eq!(sim.game.s.rig.surge, 0);
    sim.point(0, [-3, 98, -21], 13);
    assert_eq!(sim.game.s.rig.surge, 1);
    sim.point(0, [-5, 92, -33], 13);
    assert_eq!(sim.game.s.rig.surge, 9);
    sim.game.configure(6);
    assert_eq!((sim.game.s.rig.surge, sim.game.s.chips()), (25, 2));
    sim.game.configure(6);
    assert_eq!((sim.game.s.rig.surge, sim.game.s.chips()), (25, 2));
    let g = &mut sim.game;
    g.s.rig.route = 2;
    for expected in (0..25).rev() {
        let previous = g.s.inventory();
        g.land(0, &[index([0, 98, -19]).unwrap() as u32]);
        assert_eq!(g.s.inventory() - previous, 4);
        assert_eq!(g.s.rig.surge, expected);
    }
    let previous = g.s.inventory();
    g.land(0, &[index([0, 98, -19]).unwrap() as u32]);
    assert_eq!(g.s.inventory() - previous, 2);
    assert!(g.s.valid());
    let mut invalid = g.s.clone();
    invalid.rig.packs = 250;
    assert!(!invalid.valid());
    invalid.rig.levels[0] = 127;
    assert!(!invalid.valid());
}
#[test]
fn three_routes_have_distinct_destinations_and_keep_the_players_own_hold() {
    let mut sim = starter();
    sim.game.buy_first();
    let incoming = index([0, 98, -19]).unwrap() as u32;
    let g = &mut sim.game;
    for route in 0..3 {
        g.s.rig.route = route;
        g.s.cargo = [15, 2, 6, 3];
        g.s.credits = 0;
        g.land(0, &[incoming]);
        assert_eq!(&g.s.cargo[1..], &[2, 6, 3]);
        assert_eq!(
            (g.s.cargo[0], g.s.credits),
            [(16, 1), (15, 2), (17, 0)][route as usize]
        );
    }
    g.kit(3);
    g.sound = Default::default();
    g.land(0, &[incoming]);
    assert_eq!(g.s.meals, 0, "Stockpile suppresses the Steward");
    g.configure(4);
    g.sound = Default::default();
    g.land(0, &[incoming]);
    assert_eq!(g.s.meals, 1);
    assert!(g.s.valid());
}
#[test]
fn failed_or_partial_trade_never_charges_more_than_the_drone_price() {
    let mut sim = starter();
    let g = &mut sim.game;
    g.s.price = 2;
    g.s.drill = 3;
    g.s.credits = 1;
    g.s.cargo = [2, 1, 1, 1];
    let initial = g.s.clone();
    g.buy_first();
    assert_eq!(g.s, initial);
    g.s.cargo = [3, 3, 2, 1];
    g.s.wants = 3;
    g.buy_first();
    assert_eq!((g.s.credits, g.s.sold, g.s.drones), (3, 6, 1));
    assert_eq!(g.s.cargo, [0, 0, 2, 1]);
    assert!(g.s.valid());
}

#[test]
fn only_new_hand_samples_expand_the_fleet_and_the_eight_block_manifest_reloads() {
    let mut sim = starter();
    let first = sim.game.s.pit.samples.count_ones();
    assert!((2..=3).contains(&first));
    while sim.game.s.pit.samples != 15 {
        sim.point(5, [0, 98, -19], 1);
        let p = sim.game.tools.ping.unwrap();
        let k = sim.game.s.pit.at(p).ore().unwrap().0;
        let old = sim.game.s.pit.samples;
        assert_eq!(old & (1 << k), 0);
        assert_eq!(sim.game.s.pit.hold(), 4);
        sim.point(0, p, 17);
        assert_eq!(sim.game.s.pit.samples, old | (1 << k));
    }
    assert_eq!(sim.game.s.pit.hold(), 8);
    sim.game.buy_first();
    sim.game.s.pit.away = 0;
    for _ in 0..270 {
        sim.wait(1);
        if sim.game.s.pit.fleet[0].loads.len() == 8 {
            break;
        }
    }
    assert_eq!(sim.game.s.pit.fleet[0].loads.len(), 8);
    assert_eq!((sim.game.s.pit.cut, sim.game.s.work), (8, 0));
    let body = serde_json::to_vec(&sim.game.s).unwrap();
    let mut saved: Save = serde_json::from_slice(&body).unwrap();
    assert!(saved.valid());
    saved.pit.samples = 3;
    assert!(!saved.valid());
    saved.pit.samples = 15;
    saved.pit.paused = true;
    sim.game = Game::new(saved);
    sim.wait(200);
    assert_eq!((sim.game.s.pit.cut, sim.game.s.work), (8, 1));
    assert!(sim.game.s.pit.fleet[0].loads.is_empty());
}

#[test]
fn samples_are_optional_for_older_pits_and_never_awarded_for_a_drone_or_core() {
    let mut sim = Sandbox::new(1);
    sim.game.s.pit.field = [2, -17];
    sim.wait(470);
    assert!(sim.game.s.pit.cut > 4);
    assert_eq!(sim.game.s.pit.samples, 0);
    sim.game.mine(false);
    assert_eq!(sim.game.s.pit.samples, 0);
    let body = serde_json::to_string(&sim.game.s.pit).unwrap();
    assert!(!body.contains("samples"));
    let mut q: Pit = serde_json::from_str(&body).unwrap();
    assert!(q.valid(1));
    q.samples = 1;
    assert!(!q.valid(1));
    q.hand = 5;
    q.samples = 16;
    assert!(!q.valid(1));
}
