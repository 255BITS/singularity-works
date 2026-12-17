use crate::{
    below::*,
    economy::{Game, HOME, Input, Save, Scene, Sound},
    geometry::V,
    sky,
};
fn dock(tier: u8) -> Game {
    Game::new(Save {
        tier,
        drill: tier * 3,
        price: tier * 2,
        drones: tier,
        feeds: 1,
        taps: 20,
        ..Default::default()
    })
}
fn step(g: &mut Game, pos: [f64; 3], pressed: bool) {
    g.tick(Input {
        pos,
        slot: 6,
        pressed,
        down: pressed,
        ..Default::default()
    });
}
fn book(g: &mut Game, slot: usize) {
    g.tick(Input {
        slot: 7,
        back: true,
        pos: HOME,
        ..Default::default()
    });
    g.tick(Input {
        slot,
        pressed: true,
        pos: HOME,
        ..Default::default()
    });
}
fn begin(g: &mut Game) {
    book(g, 2);
    assert!(matches!(g.scene, Scene::Record { .. }));
    g.tick(Input {
        slot: 2,
        pressed: true,
        pos: HOME,
        ..Default::default()
    });
    assert!(g.s.below.trip.is_some() && g.teleport);
    assert!(g.s.valid());
}
fn hit(g: &mut Game, steal: bool, shield: bool) {
    let r = g.s.below.trip.as_ref().unwrap().clone();
    let lane = if steal { r.aim } else { r.gold() };
    step(g, [X[lane as usize], FLOOR, r.target()], shield);
    assert!(g.s.valid(), "{:?}", g.s.below);
    assert_eq!(g.s.below.trip.as_ref().unwrap().row, r.row + 1);
}
fn exit(g: &mut Game, pip: bool) {
    let r = g.s.below.trip.as_ref().unwrap().clone();
    assert!(r.end(&g.s));
    let prior = g.s.credits;
    let reward = score(&g.s, r.power + u8::from(pip));
    step(g, [if pip { -3. } else { 4. }, FLOOR, r.target()], true);
    assert!(g.teleport && g.s.below.trip.is_none());
    assert!(g.s.credits >= prior + reward);
    assert_eq!(g.slot, 0);
    assert!(g.s.valid());
}

#[test]
fn lift_unlocks_with_a_meal_and_preserves_all_three_controls() {
    let mut g = Game::new(Save::default());
    book(&mut g, 2);
    g.tick(Input {
        slot: 2,
        pressed: true,
        pos: HOME,
        ..Default::default()
    });
    assert!(g.s.below.trip.is_none());
    let mut g = dock(2);
    begin(&mut g);
    let mut b = dock(2);
    book(&mut b, 0);
    for _ in 0..11 {
        b.tick(Input {
            pos: HOME,
            slot: 6,
            down: true,
            ..Default::default()
        });
    }
    step(&mut b, HOME, false);
    assert!(b.s.surveying && b.s.below.trip.is_none());
    let pad = crate::economy::PADS[b.s.beacon as usize];
    step(&mut b, pad, false);
    assert_eq!(b.s.signals, 1);
    book(&mut b, 0);
    for _ in 0..45 {
        b.tick(Input {
            pos: HOME,
            slot: 6,
            down: true,
            ..Default::default()
        });
    }
    step(&mut b, HOME, false);
    assert_eq!(b.s.signals, 2);
    assert!(b.s.below.trip.is_none());
}
#[test]
fn lost_timing_never_costs_wallet_and_exit_is_a_separate_press() {
    let mut g = dock(0);
    g.s.credits = 57;
    g.s.cargo = [10, 4, 2, 1];
    begin(&mut g);
    hit(&mut g, false, false);
    hit(&mut g, true, false);
    hit(&mut g, true, true);
    let r = g.s.below.trip.clone().unwrap();
    assert_eq!((r.wounds, r.power, g.s.below.pulls), (1, 3, 1));
    step(&mut g, [-3., FLOOR, r.target()], false);
    step(&mut g, [0.5, FLOOR, r.target()], true);
    assert_eq!(g.s.credits, 57);
    assert_eq!(g.s.cargo, [10, 4, 2, 1]);
    exit(&mut g, true);
    assert_eq!(
        (g.s.credits, g.s.below.hunger, g.s.ore, g.s.below.left),
        (73, 2, r.flavour, 16)
    );
    let mut prior = 0;
    for n in 0..16 {
        assert_eq!(g.s.ore, r.flavour);
        for _ in 0..9 {
            g.tick(Input {
                slot: 0,
                pos: HOME,
                down: true,
                ..Default::default()
            });
        }
        if g.s.taps == 20 {
            g.tick(Input {
                slot: 0,
                pos: HOME,
                down: false,
                ..Default::default()
            });
            continue;
        }
        assert!(g.s.taps > prior);
        prior = g.s.taps;
        assert!(g.s.below.left > 0 || n == 15);
    }
    while g.s.taps < 36 {
        g.tick(Input {
            slot: 0,
            pos: HOME,
            down: true,
            ..Default::default()
        });
    }
    assert_eq!(g.s.below.left, 0);
}
#[test]
fn all_tiers_can_take_both_exits_and_recover_recordings() {
    for tier in 0..=10 {
        let mut g = dock(tier);
        for round in 0..12 {
            begin(&mut g);
            for row in 0..rows(tier) {
                let r = g.s.below.trip.as_ref().unwrap().clone();
                assert_ne!(r.gold(), r.aim);
                assert_ne!(r.gold(), r.blocked());
                if round > 0 {
                    assert!(r.memory > 0);
                }
                if row % 2 == 0 && round % 2 == 0 {
                    for _ in 0..69 {
                        step(&mut g, r.home(), false);
                    }
                    hit(&mut g, true, true);
                } else {
                    hit(&mut g, false, false);
                }
            }
            exit(&mut g, round % 2 == 0);
            if round % 2 == 1 {
                assert_eq!(g.s.below.left, 0);
                assert!(g.s.job_ok() && g.s.bonus > 0);
            }
        }
        assert_eq!(g.s.below.dives, 12);
        assert_eq!(g.s.below.given, 6);
        assert_eq!(g.s.below.depth.count_ones(), tier as u32 + 1);
        if tier >= 2 {
            assert_eq!(g.s.scans, 12);
        }
    }
}
#[test]
fn jump_reflect_and_direct_contact_are_distinct() {
    for choice in 0..3 {
        let mut g = dock(4);
        begin(&mut g);
        hit(&mut g, false, false);
        let r = g.s.below.trip.as_ref().unwrap().clone();
        let home = r.home();
        let mut pos = home;
        pos[2] += 1.9;
        if choice == 1 {
            pos[1] += 0.81
        }
        for tick in 0..70 {
            step(&mut g, pos, choice == 2 && tick == 10);
            assert!(g.s.valid());
        }
        let r = g.s.below.trip.as_ref().unwrap();
        assert!(r.ripple);
        assert_eq!(r.power, choice);
        assert_eq!(r.wounds, u8::from(choice == 0));
    }
}
#[test]
fn four_actual_machine_effects_and_a_cooling_forge() {
    for mark in 0..4 {
        let mut g = dock(1);
        begin(&mut g);
        for _ in 0..rows(1) {
            hit(&mut g, false, false);
        }
        g.s.below.trip.as_mut().unwrap().offer = mark;
        let plain = g.s.clone();
        exit(&mut g, true);
        assert_eq!(g.s.below.mark, mark);
        match mark {
            0 => assert_eq!(g.s.sale_price(), plain.sale_price() * 4),
            1 => assert_eq!(g.s.next_yield(), plain.next_yield() * 4),
            2 => assert_eq!(g.s.trip_ticks(40), plain.trip_ticks(40) / 4),
            _ => {
                g.tick(Input {
                    pos: HOME,
                    slot: 0,
                    pressed: true,
                    down: true,
                    ..Default::default()
                });
                assert!(g.s.job_ok());
            }
        }
        begin(&mut g);
        for _ in 0..rows(1) {
            hit(&mut g, false, false);
        }
        exit(&mut g, false);
        assert_eq!((g.s.below.hunger, g.s.below.left), (1, 0));
    }
}
#[test]
fn a_pulse_protects_and_quitting_in_the_shaft_is_safe() {
    let mut g = dock(7);
    begin(&mut g);
    hit(&mut g, true, true);
    let s = g.s.clone();
    let mut g = Game::new(s.clone());
    let r = s.below.trip.unwrap();
    assert_eq!(g.slot, 6);
    step(&mut g, [0., 38., -11.], false);
    assert!(g.teleport);
    assert_eq!(g.s.below.trip.as_ref().unwrap().home(), r.home());
    let credits = g.s.credits;
    g.tick(Input {
        slot: 6,
        back: true,
        pos: r.home(),
        ..Default::default()
    });
    assert!(g.teleport && g.s.below.trip.is_none());
    assert_eq!((g.s.credits, g.s.below.dives), (credits, 0));
}
#[test]
fn rapture_varies_motion_and_rewards_by_context() {
    let mut all = [0.; 4];
    for k in 0..4 {
        let mut prize = [false; 9];
        for i in 0..900 {
            let j = crate::joy::Joy::new(k, i);
            all[k as usize] += j.level / 900.;
            prize[j.prize as usize] = true;
            assert!((55..=129).contains(&j.duration));
        }
        assert!(prize.iter().any(|&x| x));
    }
    println!("Rapture projected over 900 seeds per trigger {all:?}");
    assert!(all.windows(2).all(|p| p[1] > p[0] + 0.04));
    let mut g = dock(0);
    g.delight(3);
    for _ in 0..10 {
        g.tick(Input {
            pos: HOME,
            ..Default::default()
        });
    }
    let n = g.joy.prize;
    assert!(g.joy.catchable());
    g.tick(Input {
        pos: HOME,
        pressed: true,
        down: true,
        ..Default::default()
    });
    assert_eq!(n - 1, g.s.bonus);
    assert!(!g.joy.catchable());
    assert_eq!(g.sound, Sound::Charge);
}
#[test]
fn bonus_charges_for_timed_taps_but_not_holding() {
    let mut g = dock(0);
    for n in 0..4 {
        g.tick(Input {
            pos: HOME,
            slot: 0,
            pressed: true,
            down: true,
            ..Default::default()
        });
        if n > 0 {
            assert!(g.last_beat > 0)
        }
        for _ in 0..10 {
            g.tick(Input {
                pos: HOME,
                ..Default::default()
            });
        }
    }
    assert_eq!(g.last_beat, 2);
    for _ in 0..40 {
        g.tick(Input {
            pos: HOME,
            down: true,
            ..Default::default()
        });
    }
    assert_eq!(g.last_beat, 0);
}
#[test]
fn every_gate_fits_including_waves_and_pulses() {
    let mut peak = 0;
    for tier in [0, 1, 3, 6, 8, 9, 10] {
        let mut g = dock(tier);
        g.s.below.hunger = 6;
        begin(&mut g);
        for row in 0..=rows(tier) {
            let r = g.s.below.trip.as_ref().unwrap().clone();
            for (age, shield) in [(3, 0), (25, 21), (55, 0), (80, 0)] {
                let c = g.s.below.trip.as_mut().unwrap();
                c.ticks = age;
                c.shield = shield;
                g.s.active_ticks = age as u64 * 37;
                for x in [0.5, -3.6] {
                    let mesh = sky::assemble(&g, V(x, FLOOR + 1.62, r.target() - 5.), 0.3);
                    peak = peak.max(mesh.quads.len());
                    assert!(
                        mesh.quads.iter().all(|q| q
                            .corners
                            .iter()
                            .flatten()
                            .all(|v| v.is_finite()))
                    );
                }
            }
            if row < rows(tier) {
                hit(&mut g, false, false)
            }
        }
    }
    println!("Peak dive geometry {peak}/4096");
    assert!(peak <= 4096);
}
#[test]
fn bright_surface_with_maximum_dread_fits() {
    let mut peak = 0;
    let mut g = dock(10);
    g.s.below.hunger = 6;
    g.s.surveying = true;
    g.s.stars = 40;
    g.s.grade = 2;
    g.star_launch = 28;
    g.mine_flash = 7;
    g.glow = 33;
    g.feeding = 15;
    g.growth = 77;
    for i in 0..110u64 {
        g.s.active_ticks = i * 17;
        g.s.below.core = 1 + (i % 2) as u8;
        g.s.below.depth = 0x7ff;
        g.stolen = if i % 3 == 0 { 8 } else { 0 };
        g.reveal = 75;
        g.delight(3);
        g.joy.left -= if i % 4 == 2 {
            g.joy.duration * 7 / 10
        } else {
            28
        };
        let m = sky::assemble(&g, V(0.5, 98.62, -3.5), 0.5);
        peak = peak.max(m.quads.len());
    }
    println!("Peak joy geometry {peak}/4096");
    assert!(peak <= 4096);
}

#[test]
fn all_eleven_recordings_rewire_the_block_without_locking_the_choice() {
    let mut g = dock(10);
    let mut next = vec![10, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10];
    for i in 0..13 {
        assert_eq!(g.s.below.next_depth(10), next.remove(0));
        assert_eq!(g.s.below.unlocks_core(10), i >= 10);
        begin(&mut g);
        for _ in 0..rows(10) {
            hit(&mut g, false, false);
        }
        exit(&mut g, i % 2 == 0);
        assert!(g.s.valid());
        if i < 10 {
            assert_eq!(g.s.below.core, 0);
        } else {
            let living = i % 2 == 0;
            assert_eq!(g.s.below.core, if living { 2 } else { 1 });
            assert_eq!(g.s.drone_load(), g.s.scoop() << u8::from(!living));
            let mut plain = Game::new(g.s.clone());
            plain.s.below.core = 0;
            plain.delight(2);
            g.delight(2);
            assert_eq!(g.joy.echoes, plain.joy.echoes + u8::from(living));
            assert_eq!(g.joy.prize, plain.joy.prize << u16::from(living));
            g = Game::new(g.s.clone());
        }
    }
}
#[test]
fn recordings_can_be_revisited_in_field_guide() {
    let mut g = dock(4);
    g.s.lessons = 2;
    for slot in [7, 2, 2] {
        g.tick(Input {
            pos: HOME,
            slot,
            back: slot == 7,
            pressed: matches!(g.scene, Scene::Log { page: 5, .. }),
            ..Default::default()
        });
    }
    assert!(matches!(g.scene, Scene::Record { depth: 4, .. }));
}

#[test]
fn planning_at_a_relay_is_safe_until_you_move() {
    for level in [3, 8, 10] {
        let mut g = dock(level);
        begin(&mut g);
        hit(&mut g, false, false);
        let p = g.s.below.trip.as_ref().unwrap().home();
        for _ in 0..400 {
            step(&mut g, p, false);
        }
        let r = g.s.below.trip.unwrap();
        assert_eq!(
            (r.approaching, r.wounds, r.power, r.ripple),
            (0, 0, 1, false)
        );
    }
}

#[test]
fn toll_spares_freight_stored_cargo_and_the_wallet() {
    for (hunger, misses) in [(0, 0), (3, 0), (4, 4), (5, 4), (6, 8)] {
        let mut g = dock(1);
        g.s.credits = 127;
        g.s.below.hunger = hunger;
        g.s.cargo = [35, 10, 97, 6];
        for cycle in 1..=20 {
            let cargo = g.s.cargo;
            let eaten = g.s.below.swallowed;
            let wallet = g.s.credits;
            let stock = g.s.pit.stock;
            for _ in 0..180 {
                g.tick(Input {
                    pos: HOME,
                    ..Default::default()
                });
                if g.s.work == cycle {
                    break;
                }
            }
            assert_eq!(g.s.work, cycle);
            assert!(g.s.credits >= wallet);
            if cycle % 5 == 0 {
                assert_eq!(g.s.below.swallowed, eaten);
            }
            if g.s.below.swallowed > eaten {
                assert_eq!(cargo, g.s.cargo);
                assert_eq!(stock, g.s.pit.stock);
                assert_eq!(wallet, g.s.credits);
                assert_eq!(g.stolen, 14);
            } else {
                assert!(g.s.credits > wallet || g.s.cargo != cargo || stock != g.s.pit.stock);
            }
            assert!(cargo.iter().zip(g.s.cargo).all(|(&a, b)| b >= a));
        }
        assert_eq!(g.s.below.swallowed, misses);
    }
}

#[test]
fn loan_drone_works_before_buying_a_single_machine() {
    let mut g = dock(0);
    g.s.below.left = 16;
    g.s.below.mark = 2;
    assert_eq!(g.s.trip_ticks(40), 10);
    for _ in 0..68 {
        g.tick(Input {
            pos: HOME,
            ..Default::default()
        });
        if g.s.work == 1 {
            break;
        }
        assert_eq!(g.s.inventory(), 0);
    }
    assert!(g.s.pit.cut > 0);
    assert!(g.s.inventory() > 0 || g.s.credits > 0);
    g.s.below.left = 0;
    for _ in 0..60 {
        g.tick(Input {
            pos: HOME,
            ..Default::default()
        })
    }
    assert_eq!(g.s.work, 1);
}

#[test]
fn all_six_gates_still_matter_on_a_perfect_descent() {
    let mut g = dock(10);
    g.s.stars = 40;
    begin(&mut g);
    for i in 0..6 {
        let mut at = g.s.below.trip.as_ref().unwrap().home();
        for _ in 0..72 {
            step(&mut g, at, false)
        }
        at[2] += 3.7;
        step(&mut g, at, true);
        hit(&mut g, i < 3, false);
        let r = g.s.below.trip.as_ref().unwrap();
        assert_eq!(r.power, i + 1 + (i + 1).min(3) + i);
    }
    assert_eq!(g.s.below.trip.as_ref().unwrap().power, MAX_POWER);
    exit(&mut g, true);
    assert_eq!(g.s.below.best, 15);
    assert!(g.s.credits >= 1u128 << 105);
}

#[test]
fn catching_a_heart_when_the_drill_is_full_pays_exactly_once() {
    for core in [0, 2] {
        let mut g = dock(10);
        g.s.below.core = core;
        g.s.below.depth = 0x7ff;
        g.s.bonus = 60;
        g.s.stars = 40;
        g.delight(3);
        for _ in 0..9 {
            g.tick(Input {
                pos: HOME,
                ..Default::default()
            })
        }
        let before = g.s.credits;
        let prize = g.heart_sale().unwrap();
        assert_eq!(prize, g.s.unit() * g.joy.prize as u128);
        g.tick(Input {
            pos: HOME,
            pressed: true,
            down: true,
            ..Default::default()
        });
        assert_eq!((g.s.credits, g.s.bonus), (before + prize, 59));
        assert_eq!(g.sound, Sound::Charge);
        assert!(!g.joy.catchable());
        assert!(g.s.valid());
    }
}
