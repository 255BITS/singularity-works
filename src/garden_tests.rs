use crate::{
    garden::Garden,
    garden_view,
    geometry::{Mesh, V, Y},
    hunger::mineral,
    planet::{self, COUNT, atlas},
    quarry::Aim,
    siphon::Batches,
    storage::{pack_cove, read_cove},
    strata::Tile,
    swarm_tests::colony,
};
use std::collections::HashSet;
#[test]
fn the_garden_is_a_complete_voxel_map() {
    let map = atlas();
    let mut addresses = HashSet::new();
    let mut materials = HashSet::new();
    let mut signature = 0xcbf29ce484222325u64;
    for i in 0..=u16::MAX {
        let site = map.get(i);
        assert!(addresses.insert(site.pos));
        assert_eq!(map.id(site.pos), Some(i));
        assert!(mineral(site.tile).is_some(), "{:?}", site.tile);
        materials.insert(site.tile.id());
        for b in site
            .pos
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .chain(site.tile.id().bytes())
            .chain([0])
        {
            signature = (signature ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }
    assert_eq!(addresses.len(), COUNT);
    assert!(materials.len() >= 18);
    println!("garden signature {signature:016x}");
    // The address order and material of every cell are part of the save format.
    assert_eq!(signature, 0x307c243210d9da68);
    println!(
        "garden topology {} real addresses, {} materials",
        addresses.len(),
        materials.len()
    );
    let mut live = vec![0u64; COUNT / 64];
    let eye = planet::DECK + Y * 1.62;
    let dir = (planet::origin() - eye).norm();
    let mut along = 0;
    while let Some(id) = map.trace(eye, dir, &live) {
        assert_eq!(live[id as usize / 64] & (1 << (id % 64)), 0);
        live[id as usize / 64] |= 1 << (id % 64);
        along += 1;
    }
    assert!((39..90).contains(&along));
}

#[test]
fn the_planet_visits_the_mouth_exactly_once_including_after_a_reload() {
    let mut g = colony();
    g.pos = planet::DECK.arr();
    g.tools.yaw = -14.;
    g.tools.pitch = 5.;
    let mut p = Garden::new();
    p.planted = true;
    g.hunger.as_mut().unwrap().garden = Some(p);
    let map = atlas();
    let mut gone = vec![0u64; COUNT / 64];
    let start = g.s.feeds;
    let mut accepted = 0u32;
    let mut peak = 0;
    let mut saved = 0;
    let mut busy = 0;
    let mut arrivals = Vec::new();
    let mut rejects = 0;
    let mut upgraded = Vec::new();
    let mut bites = [0; 4];
    let mut assisted = 0;
    for t in 0..12000 {
        g.s.active_ticks += 1;
        let h = g.hunger.as_ref().unwrap();
        let planet = h.garden.as_ref().unwrap();
        let prior_drilled = planet.drilled;
        if planet.empty() {
            break;
        }
        if planet.next().is_some_and(|(n, _)| planet.eaten >= n) {
            upgraded.push((t, planet.fleet() * 2));
            g.grow_fleet();
        }
        let eye = V::from(g.pos) + Y * 1.62;
        let mut target = planet::origin() - eye;
        target.0 += 10. * (t as f64 * 0.007).sin();
        target.1 += 8. * (t as f64 * 0.015).sin();
        g.tools.aim = map.trace(eye, target.norm(), &gone).map(|id| Aim {
            at: map.get(id).pos,
            face: [0, 0, -1],
        });
        g.joy_tick();
        g.digest_tick();
        g.reap(true, &mut |pos, from, to| {
            let i = map.id(pos).unwrap() as usize;
            assert_eq!(map.get(i as u16).tile, from);
            assert_eq!(to, Tile::Air);
            assert_eq!(gone[i / 64] & (1 << (i % 64)), 0, "duplicate {pos:?}");
            if t % 113 == 0 && t < 1100 {
                rejects += 1;
                return false;
            }
            gone[i / 64] |= 1 << (i % 64);
            accepted += 1;
            true
        });
        let h = g.hunger.as_ref().unwrap();
        let w = h.garden.as_ref().unwrap();
        let bite = w.drilled - prior_drilled;
        let rank = w.rank as usize;
        assert!(bite <= 2 * crate::drill::planet_width(w.rank) as u32);
        bites[rank] = bites[rank].max(bite);
        if g.tools
            .garden
            .volleys
            .back()
            .is_some_and(|v| v.called && v.started == w.tick)
        {
            assisted += 1;
        }
        if arrivals.is_empty() && w.eaten > 0 {
            arrivals.push(t)
        }
        assert_eq!(accepted, w.cut);
        assert_eq!(g.s.feeds - start, w.eaten as u64);
        assert_eq!(w.gone, gone);
        if t % 59 == 0 || w.empty() {
            assert!(h.valid(&g.s));
            let mut mesh = Mesh::new(eye);
            mesh.gaze = Some(target.norm());
            let mut out = Batches::new();
            garden_view::draw(&mut mesh, &mut out, &g, t as f64 / 20., 0.5);
            let count = out.0.iter().map(Vec::len).sum::<usize>();
            let total = count + out.1.iter().map(Vec::len).sum::<usize>();
            assert_eq!(count, (w.cut - w.eaten) as usize);
            busy = busy.max(count);
            assert!(mesh.quads.len() <= 4096 && total < 16384, "{total} meshes");
            assert!(
                out.0
                    .iter()
                    .chain(&out.1)
                    .flatten()
                    .all(|p| p.transform.iter().all(|n| n.is_finite()))
            );
            peak = peak.max(total);
            let bytes = pack_cove(&g.s, h, 42).unwrap();
            saved = saved.max(bytes.len());
            let (_, s, copy) = read_cove(&bytes).expect("resume in transit");
            assert_eq!(copy.garden.as_ref().unwrap().gone, w.gone);
            if t % 413 == 0 && t > 0 {
                g.s = s;
                g.hunger = Some(copy);
                g.tools.garden = Default::default();
            }
        }
    }
    let h = g.hunger.as_ref().unwrap();
    let p = h.garden.as_ref().unwrap();
    println!(
        "garden harvest {} blocks, {} drilled, {} deliveries outstanding, {} ticks, upgrades {upgraded:?}, {rejects} denied, peak {peak} instances {busy} incoming, {saved} bytes",
        p.cut,
        p.drilled,
        p.cut - p.eaten,
        p.tick
    );
    assert_eq!(p.cut, COUNT as u32);
    println!("largest successful jaw per rank {bites:?}, {assisted} responding volleys");
    assert_eq!(bites, [50, 60, 72, 88]);
    assert!(assisted > 250);
    assert!(p.empty() && p.rank == 3 && p.drilled > 2000 && rejects > 0);
    assert!(arrivals[0] >= 56);
    assert!(h.valid(&g.s));
    assert!(gone.iter().all(|&n| n == u64::MAX));
}

#[test]
fn the_hole_catches_a_rim_but_never_reaches_behind_the_player() {
    let mut g = colony();
    let mut p = Garden::new();
    p.planted = true;
    g.pos = planet::DECK.arr();
    let eye = V::from(g.pos) + Y * 1.62;
    let look = (planet::origin() - eye).norm();
    g.tools.yaw = (-look.0).atan2(look.2).to_degrees() as f32;
    g.tools.pitch = (-look.1).asin().to_degrees() as f32;
    let map = atlas();
    while let Some(id) = map.trace(eye, look, &p.gone) {
        p.gone[id as usize / 64] |= 1u64 << (id % 64);
        p.cut += 1;
        p.eaten += 1;
    }
    assert!(atlas().trace(eye, look, &p.gone).is_none());
    g.hunger.as_mut().unwrap().garden = Some(p);
    g.tools.bore.charge = 33;
    let mut entries = Vec::new();
    g.reap(true, &mut |cell, _, _| {
        entries.push(cell);
        true
    });
    assert!(!entries.is_empty());
    let ray = (V::from(crate::strata::center(entries[0])) - eye).norm();
    assert!(look.dot(ray) > 0.97);
    g.tools.yaw += 180.;
    g.tools.bore.wait = 0;
    g.reap(true, &mut |_, _, _| {
        panic!("an unseen planet behind the player is out of reach")
    });
    assert!(g.tools.bore.target.is_none());
}

#[test]
fn a_pilot_per_cell_and_one_witness() {
    use crate::cosmic;
    let assignments: HashSet<_> = (0..10)
        .flat_map(|round| (0..(1 << round)).map(move |j| cosmic::pilot_id(round, j, 1024)))
        .collect();
    assert_eq!(assignments.len(), 1023);
    assert!(!assignments.contains(&1023));
    let mut g = colony();
    let mut w = Garden::new();
    w.active = false;
    w.rank = 3;
    g.hunger.as_mut().unwrap().garden = Some(w);
    assert_eq!(cosmic::formation(&g), 1024);
    let mut speed = 0f64;
    let w = g.hunger.as_ref().unwrap().garden.as_ref().unwrap();
    for i in 0..8 {
        let time = i as f64 * 2.96;
        let at = cosmic::patrol(&g, time, 0.);
        let next = cosmic::patrol(&g, time + 1. / 60., 0.);
        let a = garden_view::pilots(w, time);
        let b = garden_view::pilots(w, time + 1. / 60.);
        for id in 0..1024 {
            speed = speed.max((next[id] - at[id]).len() * 60.);
            speed = speed.max((a[id] - b[id]).len() * 60.);
        }
    }
    println!("garden patrol speed {speed:.3}");
    assert!(speed <= 12.4);
}

#[test]
fn the_real_fleet_forms_the_last_smile_without_a_jump() {
    let mut g = Garden::new();
    g.planted = true;
    g.gone.fill(u64::MAX);
    g.eaten = COUNT as u32;
    g.cut = g.eaten;
    let mut speed = 0f64;
    for rank in 0..=3 {
        g.rank = rank;
        for tick in [3149u64, 7100, 11391] {
            g.tick = tick;
            let berths = garden_view::assemble(&g);
            assert_eq!(berths.len(), g.fleet());
            let mut span = [0usize; 4];
            let start = garden_view::pilots(&g, tick as f64 / 20.);
            for (id, b) in berths.iter().enumerate() {
                let mut prev = start[id];
                assert!((prev - b.position(0.)).len() < 1e-6);
                for j in 1..=540 {
                    let at = b.position(j as f64 / 60.);
                    speed = speed.max((at - prev).len() * 60.);
                    prev = at;
                }
                let d = prev - planet::origin();
                assert!((-22.0..22.).contains(&d.0) && (-22.0..22.).contains(&d.1));
                span[2 * usize::from(d.0 > 0.) + usize::from(d.1 > 0.)] += 1;
            }
            assert!(span.iter().all(|q| *q >= g.fleet() / 6));
        }
    }
    println!("salute speed {speed:.3}");
    assert!(speed < 12.4);
}
