//! Regression tests for physical extraction, steering and per-item saves.
use crate::{
    cove, drill,
    economy::{Game, Input},
    fleet::{BACK, Flight, OUT},
    geometry::{Mesh, V, Y},
    haul,
    hunger::{Hunger, MAX_BITES, STONE, Source},
    hunger_tests::{fresh, saved, starter, tick},
    orbit::{Haul, MINE},
    quarry::Aim,
    siphon,
    storage::{pack_cove, read_cove},
    strata::{self, Tile, center, index},
    supper, swarm, worlds,
};
use std::collections::HashSet;
fn h(g: &Game) -> &Hunger {
    g.hunger.as_ref().unwrap()
}
pub(super) fn colony() -> Game {
    let mut g = fresh();
    starter(&mut g);
    // Fast-forward the incoming inventory only. Each additional item
    // still has to be digested before an upgrade can be bought.
    while h(&g).level() < 10 {
        for _ in 0..64 {
            g.hunger
                .as_mut()
                .unwrap()
                .send(STONE, Source::Pack, cove::HOME.into(), 0);
        }
        while !h(&g).buffer.is_empty() {
            g.digest_tick()
        }
    }
    while h(&g).bought < 10 {
        g.engineer()
    }
    assert!(h(&g).valid(&g.s));
    assert_eq!(g.s.drones, 128);
    g
}
#[test]
fn a_changed_view_reassigns_new_leases_to_unobstructed_blocks() {
    let mut g = colony();
    g.pos = [0.5, 111., -14.5];
    g.tools.pitch = 32.;
    let eye = V::from(g.pos) + Y * 1.62;
    let mut hits = 0;
    let mut left = 0;
    let mut total = 0;
    let mut last = Vec::new();
    for yaw in [138., -138.] {
        g.tools.yaw = yaw;
        g.s.pit.fleet.clear();
        let look = supper::forward(&g);
        let mut cols = HashSet::new();
        let mut active = Vec::new();
        for _ in 0..7 {
            g.s.active_ticks += 1;
            g.operate_fleet(&mut |_, _, _| panic!("cut during takeoff"));
        }
        for ship in &g.s.pit.fleet {
            assert_eq!(ship.stage, OUT);
            let p = ship.at;
            assert!(cols.insert(swarm::column(p).unwrap()));
            let ray = (V::from(center(p)) - eye).norm();
            let visible = look.dot(ray) > 0.66 && swarm::sight(&g.s.pit, h(&g), eye, p);
            hits += usize::from(visible);
            left += usize::from((p[0] as f32) * yaw < 0.);
            total += 1;
            active.push(p);
        }
        assert_ne!(last, active);
        last = active;
    }
    println!("front cuts {hits}/{total} unoccluded in view, {left} on requested side");
    assert_eq!(total, 256);
    assert!(hits >= 240 && left >= 212);
}
#[test]
fn flight_positions_are_continuous_between_ticks_and_across_sorties() {
    let mut g = colony();
    let mut world = strata::map().to_vec();
    g.tools.yaw = 180.;
    let mut fastest = 0f64;
    let mut transitions = 0;
    let mut n = 0usize;
    for t in 0..280 {
        let previous = g.s.pit.fleet.clone();
        tick(&mut g, &mut world);
        for (id, (a, b)) in previous.iter().zip(&g.s.pit.fleet).enumerate() {
            assert!(
                (haul::position(id, a, 1.) - haul::position(id, b, 0.)).len() < 1e-6,
                "step {t} ship {id} from {a:?} to {b:?}"
            );
            transitions += usize::from(a.stage != b.stage);
            if (id + t) % 7 == 0 {
                let mut prev = haul::position(id, b, 0.);
                for j in 1..=3 {
                    let next = haul::position(id, b, j as f64 / 3.);
                    fastest = fastest.max((next - prev).len() * 60.);
                    prev = next;
                    n += 1;
                }
            }
        }
    }
    println!(
        "flight speed {fastest:.3} blocks/s over {n} frame intervals and {transitions} handoffs"
    );
    assert!(fastest < 12.4 && transitions > 450);
    assert!(g.s.pit.cut > 300 && h(&g).mined > 150);
    assert!(h(&g).valid(&g.s));
}
#[test]
fn rejections_roofs_and_the_players_footing_are_not_drill_food() {
    let mut g = colony();
    let p = g.s.pit.surface_at(-4, -25).unwrap();
    g.tools.aim = Some(Aim {
        at: p,
        face: [0, 1, 0],
    });
    let mut rejects = 0;
    g.tools.bore.charge = 35;
    g.drill_tick(true, &mut |a, _, _| {
        assert_eq!(a, p);
        rejects += 1;
        false
    });
    assert_eq!(rejects, 1);
    assert_eq!(h(&g).bored, 0);
    let safe = g.pos;
    g.pos = (V::from(center(p)) + Y * 1.5).arr();
    g.tools.bore.wait = 0;
    g.drill_tick(true, &mut |_, _, _| panic!("hit player column"));
    g.pos = safe;
    let roof = [p[0], p[1] + 5, p[2]];
    g.hunger.as_mut().unwrap().cover(roof, true);
    g.tools.bore.wait = 0;
    g.drill_tick(true, &mut |_, _, _| panic!("hit a roof"));
    g.hunger.as_mut().unwrap().cover(roof, false);
    let mut removed = Vec::new();
    let was = h(&g).mass();
    g.tools.bore.wait = 0;
    g.drill_tick(true, &mut |a, from, to| {
        assert_eq!(strata::natural(a), from);
        assert_eq!(to, Tile::Air);
        assert!(!removed.contains(&a));
        removed.push(a);
        true
    });
    assert_eq!(removed[0], p);
    assert!((2..=25).contains(&removed.len()));
    assert_eq!(h(&g).mass(), was);
    assert_eq!(h(&g).bored as usize, removed.len());
    for (v, cut) in h(&g).buffer.iter().zip(removed.iter()) {
        assert_eq!(v.source, Source::Drill);
        assert_eq!(v.pos().arr(), center(*cut));
        assert!(g.s.pit.gone(index(*cut).unwrap()));
    }
    let mut restored = saved(&g);
    restored.tools.aim = g.tools.aim;
    for _ in 0..90 {
        restored.drill_tick(true, &mut |_, _, _| panic!("re-mined an excavated block"));
        restored.digest_tick();
    }
    assert_eq!(h(&restored).drilled as usize, removed.len());
    assert!(h(&restored).valid(&restored.s));
}
#[test]
fn drill_progression_and_recall_are_deliberate() {
    assert_eq!([2, 3, 5, 7, 9, 10].map(drill::width), [0, 1, 4, 9, 18, 25]);
    let mut g = fresh();
    starter(&mut g);
    g.pos = [4.5, 83., -28.5];
    g.tools.pitch = -89.;
    for _ in 0..19 {
        assert!(!g.drill_tick(true, &mut |_, _, _| false));
    }
    assert!(!g.drill_tick(false, &mut |_, _, _| false));
    for _ in 0..24 {
        assert!(!g.drill_tick(true, &mut |_, _, _| false));
    }
    assert!(g.drill_tick(true, &mut |_, _, _| false));
    assert_eq!(g.tools.bore.charge, 0);
}

#[test]
fn a_full_legacy_roster_migrates_without_reissuing_its_cargo() {
    let mut g = colony();
    g.s.drones = 10;
    g.hunger.as_mut().unwrap().colony = 0;
    for _ in 0..70 {
        g.s.active_ticks += 1;
        g.operate_fleet(&mut |_, _, _| true);
    }
    assert_eq!(g.s.pit.fleet.len(), 10);
    assert!(g.s.pit.fleet.iter().any(|f| !f.loads.is_empty()));
    let bytes = pack_cove(&g.s, h(&g), 8).unwrap();
    let (n, s, new) = read_cove(&bytes).unwrap();
    assert_eq!(s.drones, 128);
    assert_eq!(s.pit, g.s.pit);
    assert_eq!(new.mass(), h(&g).mass());
    assert!(new.valid(&s));
    assert_eq!(n, 8);
    g.s.drones = 9;
    assert!(read_cove(&pack_cove(&g.s, h(&g), 8).unwrap()).is_none());
}

#[test]
fn full_racks_a_full_mouth_and_a_planet_fit_in_one_page() {
    let mut g = colony();
    let mut addresses = (0..strata::SIZE)
        .rev()
        .filter(|&i| !strata::map()[i].protected());
    g.s.pit.samples = 15;
    for _ in 0..128 {
        let mut f = Flight::default();
        for _ in 0..8 {
            let i = addresses.next().unwrap();
            f.at = strata::cell(i);
            f.from = f.at;
            f.loads.push(i as u32);
            g.s.pit.dig(i);
            g.s.pit.cut += 1;
        }
        f.set(BACK, 130);
        f.ticks = 109;
        g.s.pit.fleet.push(f);
    }
    for n in 0..MAX_BITES {
        g.hunger.as_mut().unwrap().send(
            STONE,
            Source::Pack,
            V(-12.216785, 101.187625, -21.221322),
            (n % 16) as u16,
        );
    }
    g.tools.survey.empty = true;
    g.engineer();
    let v = &mut g.s.space;
    v.round = 9;
    v.choices = [3, 2, 2, 2];
    for j in 0..511 {
        v.taken[j / 64] |= 1 << (j % 64);
    }
    v.haul = Some(Haul {
        phase: MINE,
        order: (511..1023).collect(),
        ..Default::default()
    });
    assert!(h(&g).valid(&g.s));
    let mut other = saved(&g);
    assert_eq!(g.s.pit.fleet, other.s.pit.fleet);
    other.s.pit.fleet[0].loads[3] = other.s.pit.fleet[1].loads[5];
    assert!(!h(&other).valid(&other.s));
    // Stress even unreachable maxima for every variable sized mask.
    g.s.pit.removed = vec![u64::MAX; strata::WORDS];
    g.hunger.as_mut().unwrap().shore = vec![u64::MAX; 112];
    g.hunger.as_mut().unwrap().walls = vec![254; 1960];
    let data = pack_cove(&g.s, h(&g), u64::MAX).unwrap();
    println!(
        "worst case simultaneous 1024 rack items, 148 inbound, 512 sky and full masks {} bytes",
        data.len()
    );
    assert!(data.len() < 65536);
}

#[test]
fn launch_is_voluntary_and_the_drill_can_steer_a_live_sky_cut() {
    let mut g = colony();
    g.engineer();
    assert!(!g.s.space.away);
    assert_eq!(g.s.pit.away, 1);
    g.tools.survey.empty = true;
    assert!(g.bridge_ready());
    g.engineer();
    assert!(g.s.space.away);
    g.pos = [0.5, 224., 57.5];
    for _ in 0..50 {
        g.orbit_tick(Input::default(), &mut |_, _, _| true);
    }
    let first = g.s.space.haul.as_ref().unwrap().order[0];
    let idx = (first as usize + 7) % worlds::TOTAL;
    let p = worlds::sky(0)[idx].pos;
    g.tools.aim = Some(Aim {
        at: p,
        face: [0, 0, -1],
    });
    let mut cuts = Vec::new();
    for _ in 0..55 {
        g.orbit_tick(
            Input {
                down: true,
                ..Default::default()
            },
            &mut |a, _, _| {
                cuts.push(a);
                true
            },
        );
        if !cuts.is_empty() {
            break;
        }
        assert_eq!(g.s.space.haul.as_ref().unwrap().order[0] as usize, idx);
    }
    assert_eq!(cuts, vec![p]);
    assert!(g.s.space.removed(idx));
    assert!(h(&g).valid(&g.s));
    let mut s = saved(&g);
    s.pos[0] += 4.;
    assert_eq!(worlds::view(&s, 0.).0.0, 4.5);
}

#[test]
fn a_crowded_scene_retains_every_address_and_stays_inside_host_limits() {
    let mut g = colony();
    let mut world = strata::map().to_vec();
    let mut peak = 0;
    let mut airborne = 0;
    for i in 0..520 {
        g.tools.yaw = if i % 160 < 80 { 178. } else { 10. };
        g.tools.pitch = 4.;
        tick(&mut g, &mut world);
        if i % 20 != 0 {
            continue;
        }
        let mut m = Mesh::new(V::from(g.pos) + Y * 1.62);
        m.gaze = Some(supper::forward(&g));
        let mut out = siphon::Batches::new();
        siphon::scene(&mut out, &mut m, &g, i as f64 / 20., 0.66);
        let loads = g.s.pit.fleet.iter().map(|d| d.loads.len()).sum::<usize>();
        let count = out.0.iter().map(Vec::len).sum::<usize>();
        let total = count + out.1.iter().map(Vec::len).sum::<usize>();
        assert_eq!(count, h(&g).buffer.len() + loads);
        assert!(
            out.0
                .iter()
                .chain(&out.1)
                .flatten()
                .all(|p| p.transform.iter().all(|v| v.is_finite()))
        );
        assert!(m.quads.len() <= 4096 && total <= 16384);
        peak = peak.max(total);
        airborne = airborne.max(count);
        g = saved(&g);
    }
    println!("metrics peak {peak} native instances, {airborne} cargo");
    assert!(airborne >= 130);
}

#[test]
fn fourth_hit_is_a_real_deep_crater_and_a_miss_preserves_it() {
    use crate::economy::Sound;
    let mut g = colony();
    g.tools.bore.charge = 40;
    for j in 0..3 {
        let p = g.s.pit.surface_at(-12, -22 - 6 * j).unwrap();
        g.tools.aim = Some(Aim {
            at: p,
            face: [0, 1, 0],
        });
        g.tools.bore.wait = 0;
        let mut count = 0;
        g.drill_tick(true, &mut |_, _, _| {
            count += 1;
            true
        });
        assert!((1..=25).contains(&count));
        assert_eq!(g.tools.bore.streak as i32, j + 1);
        assert_ne!(g.sound, Sound::Rend);
    }
    let p = g.s.pit.surface_at(8, -28).unwrap();
    g.tools.aim = Some(Aim {
        at: p,
        face: [0, 1, 0],
    });
    g.tools.bore.wait = 0;
    assert!(g.tools.bore.primed());
    let before = h(&g).bored;
    g.drill_tick(true, &mut |_, _, _| false);
    assert_eq!(h(&g).bored, before);
    assert!(g.tools.bore.primed());
    g.tools.bore.wait = 0;
    let mut cuts = HashSet::new();
    g.drill_tick(true, &mut |a, from, to| {
        assert_eq!(from, strata::natural(a));
        assert_eq!(to, Tile::Air);
        assert!(cuts.insert(a));
        true
    });
    println!(
        "charged crater {} actual edits, {} distinct layers",
        cuts.len(),
        cuts.iter().map(|a| a[1]).collect::<HashSet<_>>().len()
    );
    assert!((26..=50).contains(&cuts.len()));
    assert!(cuts.iter().any(|a| a[1] < p[1]));
    assert_eq!(h(&g).bored - before, cuts.len() as u32);
    assert_eq!(g.sound, Sound::Rend);
    assert_eq!(g.tools.bore.streak, 0);
    assert!(h(&g).valid(&g.s));
    let r = saved(&g);
    assert_eq!(h(&r).bored, h(&g).bored);
    assert_eq!(h(&r).buffer.len(), h(&g).buffer.len());
}

#[test]
fn jaw_upgrades_and_sky_steps_stay_within_the_real_edit_budgets() {
    let mut g = colony();
    let d = &mut g.tools.bore;
    d.charge = 20;
    for tech in 4..=10 {
        assert!(drill::width(tech) > drill::width(tech - 1));
        assert!(drill::range(tech) > drill::range(tech - 1));
        assert!(drill::period(tech) <= drill::period(tech - 1));
    }
    assert_eq!(drill::width(10), drill::planet_width(0));
    for rank in 0..=3 {
        let w = drill::planet_width(rank);
        if rank > 0 {
            assert!(w > drill::planet_width(rank - 1));
        }
        d.streak = 0;
        assert_eq!(d.bite(w), w);
        d.streak = 3;
        assert_eq!(d.bite(w), w * 2);
    }
    d.target = Some(V::default());
    for exp in 0..=9 {
        let n = 1u16 << exp;
        for thrust in 0..=2 {
            let mut h = Haul {
                order: (0..n).collect(),
                phase: MINE,
                thrust,
                ..Default::default()
            };
            let span = h.span();
            for tick in 0..span {
                h.tick = tick;
                h.cut = tick * n / span;
                let step = h.mining_step(d, 8);
                assert!((1..=5).contains(&step) && tick + step <= span);
                assert!((tick + step) * n / span - h.cut <= 24);
                if exp == 4 && tick == 0 && thrust == 0 {
                    assert_eq!(step, 5);
                }
            }
        }
    }
    d.stop();
    assert_eq!(d.streak, 0);
    assert!(!d.primed());
}

#[test]
fn all_living_cutters_have_a_path_to_the_body() {
    for count in [128, 256, 512, 1024] {
        let mut roots = [0; 16];
        for i in 0..count {
            let mut at = i;
            let mut depth = 1;
            while let Some(next) = crate::nerve::parent(at) {
                assert!(next < at);
                depth += 1;
                at = next;
            }
            roots[at] += 1;
            assert!(depth <= 3);
        }
        assert_eq!(roots, [count / 16; 16]);
    }
}

#[test]
fn sky_jaw_lifts_every_new_cell_without_speeding_up_the_return() {
    use crate::orbit::RETURN;
    let mut g = colony();
    g.tools.survey.empty = true;
    g.engineer();
    assert!(g.s.space.away);
    let v = &mut g.s.space;
    v.round = 6;
    v.taken[0] = (1 << 63) - 1;
    v.choices = [2, 2, 1, 1];
    v.haul = Some(Haul {
        order: (63..127).collect(),
        phase: MINE,
        ..Default::default()
    });
    let nominal = v.haul.as_ref().unwrap().span();
    let return_ticks = v.haul.as_ref().unwrap().phase_span(RETURN);
    g.theater.held = false;
    g.tools.bore.charge = 25;
    let mut cut = Vec::new();
    let mut born = Vec::new();
    for tick in 0..nominal {
        let flight = g.s.space.haul.as_ref().unwrap();
        if flight.phase == RETURN {
            break;
        }
        let next = flight.order[flight.cut as usize] as usize;
        g.tools.aim = Some(Aim {
            at: worlds::sky(0)[next].pos,
            face: [0, 0, -1],
        });
        let prior = cut.len();
        g.s.active_ticks += 1;
        g.orbit_tick(
            Input {
                down: true,
                ..Default::default()
            },
            &mut |a, _, to| {
                assert_eq!(to, Tile::Air);
                assert!(!cut.contains(&a));
                born.push(tick);
                cut.push(a);
                true
            },
        );
        assert!((1..=24).contains(&(cut.len() - prior)));
        assert!(h(&g).valid(&g.s));
        let resumed = saved(&g);
        let after = resumed.s.space.haul.as_ref().unwrap();
        assert_eq!(after.cut as usize, cut.len());
        for (i, &start) in born.iter().enumerate() {
            assert_eq!(after.lift_age(i), usize::from((tick - start).min(5)));
        }
    }
    assert_eq!(cut.len(), 64);
    assert!(born.last().unwrap() + 1 < nominal);
    assert_eq!(g.s.space.haul.as_ref().unwrap().phase, RETURN);
    let mut len = 0;
    while g.s.space.haul.is_some() {
        g.orbit_tick(Input::default(), &mut |_, _, _| panic!("return cut a cell"));
        len += 1;
        assert!(len <= return_ticks);
    }
    println!(
        "sky jaw 64 cuts in {} vs {nominal} ticks, return {len}",
        born.last().unwrap() + 1
    );
    assert_eq!(len, return_ticks);
}

#[test]
fn targeting_is_limited_by_the_open_face_and_direction_of_view() {
    let mut g = colony();
    let p = g.s.pit.surface_at(-4, -25).unwrap();
    let target = V::from(center(p));
    let above = target + Y * 7.;
    assert!(swarm::trace(&g.s.pit, h(&g), above, Y * (-5.)).is_none());
    let hit = swarm::trace(&g.s.pit, h(&g), above, Y * (-11.)).unwrap();
    assert_eq!(hit.at, p);
    assert_eq!(hit.face, [0, 1, 0]);
    g.tools.bore.charge = 30;
    g.tools.bore.streak = 3;
    g.tools
        .bore
        .struck(45, 17, vec![target, target + crate::geometry::X]);
    assert!(g.tools.bore.call(46, above, Y * (-1.)).is_some());
    assert!(g.tools.bore.call(46, above, Y).is_none());
    assert!(g.tools.bore.call(64, above, Y * (-1.)).is_none());
    g.tools.bore.stop();
    assert!(g.tools.bore.call(46, above, Y * (-1.)).is_none());
}
