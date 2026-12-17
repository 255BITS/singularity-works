use crate::{economy::*, lessons::LESSONS};

fn input(slot: usize, pressed: bool) -> Input {
    Input {
        slot,
        pressed,
        down: pressed,
        back: false,
        pos: HOME,
    }
}
fn idle(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.tick(input(g.slot, false));
    }
}
fn press(g: &mut Game, slot: usize) {
    g.tick(input(slot, true));
}
fn book(g: &mut Game) {
    g.tick(Input {
        back: true,
        ..input(7, false)
    });
    assert_eq!(g.scene, Scene::Log { page: 1, slot: 7 });
}
fn sell(g: &mut Game) {
    g.tick(Input {
        back: true,
        ..input(0, false)
    });
}

#[test]
fn first_sale_double_and_no_overdraft() {
    let mut g = Game::default();
    press(&mut g, 0);
    assert_eq!(g.s.inventory(), 1);
    let old = g.s.credits;
    press(&mut g, 2);
    assert_eq!(g.s.drill, 0);
    assert_eq!(g.s.credits, old);
    while g.s.sale() < g.s.cost(2) {
        g.tick(Input {
            down: true,
            ..input(0, false)
        });
    }
    sell(&mut g);
    let price = g.s.cost(2);
    let start = g.s.credits;
    press(&mut g, 2);
    assert_eq!(g.s.scoop(), 2);
    assert_eq!(g.s.credits, start - price);
    assert_eq!(g.s.exponent(), 1);
    let n = g.s.drill;
    for _ in 0..100 {
        g.tick(Input {
            down: true,
            ..input(2, false)
        });
    }
    assert_eq!(g.s.drill, n, "no repeated purchases on held RT");
}
#[test]
fn wrong_settings_keep_resources_and_offer_a_hint() {
    for id in 0..20 {
        let mut g = Game::new(Save {
            tier: (id / 2) as u8,
            lessons: (id % 2) as u8,
            credits: 3700,
            ..Default::default()
        });
        g.s.cargo = [2, 3, 4, 5];
        book(&mut g);
        press(&mut g, 1);
        let i = (LESSONS[id].correct + 1) % 3;
        press(&mut g, (1 + i) % 9);
        assert!(matches!(g.scene, Scene::Lesson { wrong: true, .. }));
        assert_eq!(
            (g.s.credits, g.s.inventory(), g.s.lesson_id()),
            (3700, 14, id)
        );
        g.tick(Input {
            back: true,
            ..input((1 + i) % 9, false)
        });
        assert_eq!(g.scene, Scene::Normal);
        assert_eq!(g.to_slot, Some(7));
    }
}
#[test]
fn a_meal_never_needs_one_particular_ore() {
    let mut g = Game::default();
    g.s.wants = 3;
    g.s.cargo = [5, 1, 2, 0];
    press(&mut g, 1);
    assert_eq!(
        (g.s.feeds, g.s.meals, g.s.bonds, g.s.favourite()),
        (1, 1, 0, 0)
    );
    assert!(g.s.gifts.iter().sum::<u32>() == 1);
    assert!(g.s.inventory() < g.s.portion());
    g.s.cargo = [1; 4];
    idle(&mut g, 18);
    let stock = g.s.inventory();
    press(&mut g, 1);
    assert_eq!(g.s.inventory(), stock);
    assert_eq!(g.s.feeds, 1);
}
#[test]
fn each_material_keeps_appearing() {
    let mut g = Game::default();
    let mut last = [0; 4];
    let mut worst = 0;
    for tap in 1..=650 {
        let j = g.s.ore as usize;
        worst = worst.max(tap - last[j]);
        last[j] = tap;
        press(&mut g, 0);
        idle(&mut g, 8);
    }
    assert!(worst <= 13, "drought: {worst}");
    assert_eq!(g.s.taps, 650);
    assert!(g.s.front_no >= 5);
}
#[test]
fn a_walking_survey_and_a_remote_survey_both_work() {
    let base = Save {
        tier: 2,
        drill: 6,
        price: 4,
        drones: 2,
        signals: 0,
        ..Default::default()
    };
    let mut g = Game::new(base.clone());
    book(&mut g);
    press(&mut g, 0);
    assert!(g.s.surveying);
    g.tick(Input {
        pos: PADS[g.s.beacon as usize],
        ..input(6, false)
    });
    assert_eq!(g.s.signals, 1);
    let mut other = Game::new(base);
    book(&mut other);
    press(&mut other, 0);
    for _ in 0..42 {
        other.tick(Input {
            down: true,
            ..input(6, false)
        });
    }
    assert_eq!(other.s.signals, 1);
    assert_eq!(g.s.credits, 3 * other.s.credits);
}
#[test]
fn controller_campaign() {
    for run in 0..8 {
        // Every unit of inventory, credit and prerequisite is obtained by play.
        let mut g = Game::new(Save {
            appearance: 6108204737921953 + run,
            ..Default::default()
        });
        let mut report = vec![];
        for _ in 0..20_000 {
            if g.s.done() {
                break;
            }
            assert!(g.s.valid());
            let needed = g.s.needed().unwrap_or(8);
            match needed {
                1 if g.s.inventory() >= g.s.portion() => {
                    press(&mut g, 1);
                    idle(&mut g, 22);
                }
                6 => {
                    // Start by following the actual starter seam. This
                    // campaign never takes a lift or opens a circuit.
                    use crate::strata::{HEAD, index};
                    press(&mut g, 6);
                    assert_eq!(g.s.pit.away, 1);
                    for z in [-19, -20, -21] {
                        for (x, y) in [
                            (0, 98),
                            (0, 97),
                            (1, 98),
                            (1, 97),
                            (-1, 98),
                            (-1, 97),
                            (-2, 98),
                            (-2, 97),
                            (2, 98),
                        ] {
                            if g.s.pit.hand >= 16 {
                                break;
                            }
                            let p = [x, y, z];
                            if index(p).is_none() || g.s.pit.at(p).protected() {
                                continue;
                            }
                            g.tools.aim = Some(crate::quarry::Aim {
                                at: p,
                                face: [0, 0, 1],
                            });
                            for _ in 0..14 {
                                g.tick(Input {
                                    pos: HEAD,
                                    down: true,
                                    pressed: true,
                                    ..input(0, false)
                                });
                            }
                        }
                    }
                    assert_eq!(g.s.pit.hand, 16);
                    assert!(g.s.sale() + g.s.credits >= 22);
                    g.tick(Input {
                        pos: HEAD,
                        ..input(7, true)
                    });
                    assert_eq!(g.s.drones, 1);
                    let bridge = crate::strata::PLATFORM;
                    for _ in 0..165 {
                        g.tick(Input {
                            pos: bridge,
                            ..input(0, false)
                        });
                    }
                    assert!(g.s.work > 0);
                    g.tick(Input {
                        pos: bridge,
                        back: true,
                        ..input(0, false)
                    });
                    assert_eq!(g.s.pit.away, 0);
                }
                2 | 3 | 4 | 8 if g.s.credits >= g.s.cost(needed) => {
                    let cost = g.s.cost(needed);
                    let credits = g.s.credits;
                    let before = g.s.tier;
                    press(&mut g, needed);
                    if let Scene::Fork { choice, .. } = g.scene {
                        idle(&mut g, 50);
                        let target = ((run + before as u64 / 2) % 2) as usize;
                        press(&mut g, if choice == target { 8 } else { 0 });
                        assert_eq!(g.s.choices[before as usize / 2], (target + 1) as u8);
                    }
                    assert!(g.s.credits >= credits - cost);
                    if needed == 8 {
                        assert_eq!(g.s.tier, before + 1);
                        assert_eq!(g.s.exponent(), 5 * g.s.tier);
                        report.push((g.s.active_ticks / 20, g.s.taps));
                        idle(&mut g, 112);
                    } else {
                        idle(&mut g, 24);
                    }
                }
                2 | 3 | 4 | 8 if g.s.credits + g.s.sale() >= g.s.cost(needed) => {
                    sell(&mut g);
                    idle(&mut g, 14);
                }
                _ => {
                    for _ in 0..MINE_TICKS {
                        g.tick(Input {
                            down: true,
                            ..input(0, false)
                        });
                    }
                }
            }
        }
        assert!(
            g.s.done(),
            "stalled run {run} at {:?} {:?}",
            g.s.needed(),
            g.s
        );
        assert_eq!(g.s.mass(), 1024);
        assert_eq!(g.s.unit(), 1u128 << 50);
        assert!(g.s.feeds >= 40);
        assert_eq!(
            (g.s.shipments, g.s.scans, g.s.below.dives, g.s.lessons),
            (0, 0, 0, 0)
        );
        println!("Run {run} to singularity, cumulative (seconds, strikes) {report:?}");
        let price = g.s.cost(8);
        for _ in 0..5000 {
            if g.s.sale() + g.s.credits >= price {
                break;
            }
            g.tick(Input {
                down: true,
                ..input(0, false)
            });
        }
        sell(&mut g);
        press(&mut g, 8);
        assert_eq!(g.s.stars, 1);
        assert_eq!(g.s.cost(8), 2 * price);
        assert_eq!(g.s.tier, 10);
    }
}
#[test]
fn large_currency_and_long_saves_do_not_wrap() {
    assert_eq!(amount(1 << 50), "1.12Qa");
    assert_eq!(amount(1_250), "1.25k");
    assert_eq!(pretty(1 << 30), "1,073,741,824");
    assert!(!amount(u128::MAX).is_empty());
    let mut g = Game::new(Save {
        credits: u128::MAX - 4,
        tier: 10,
        drill: 30,
        price: 20,
        drones: 10,
        cargo: [u64::MAX; 4],
        ..Default::default()
    });
    sell(&mut g);
    assert_eq!(g.s.credits, u128::MAX);
    assert_eq!(g.s.inventory(), 0);
    assert!(g.s.valid());
}

#[test]
fn the_fortieth_star_is_playable_and_exact() {
    let mut g = Game::new(Save {
        tier: 10,
        drill: 30,
        price: 20,
        drones: 10,
        taps: 1000,
        ..Default::default()
    });
    let mut relative_cost = 0;
    for i in 0..40 {
        assert_eq!(g.s.unit(), 1u128 << (50 + i));
        if i == 0 {
            relative_cost = g.s.cost(8) / g.s.unit();
        }
        assert_eq!(g.s.cost(8) / g.s.unit(), relative_cost);
        for _ in 0..3000 {
            if g.s.credits + g.s.sale() >= g.s.cost(8) {
                break;
            }
            g.tick(Input {
                down: true,
                ..input(0, false)
            });
        }
        sell(&mut g);
        press(&mut g, 8);
        assert_eq!(g.s.stars, i + 1);
        assert!(g.s.valid());
    }
    assert_eq!(g.s.exponent(), 90);
    assert_eq!(pretty(g.s.unit()), "1,237,940,039,285,380,274,899,124,224");
    // A return flight can land on the same tick as a redundant purchase.
    // Compare against that same tick without pressing Buy.
    let mut without_purchase = Game::new(g.s.clone());
    without_purchase.tick(input(8, false));
    press(&mut g, 8);
    assert_eq!(g.s.stars, 40);
    assert_eq!(g.s.credits, without_purchase.s.credits);
}

#[test]
fn chart_switches_base_without_cost_and_wraps_at_zero() {
    let mut g = Game::new(Save {
        lessons: 2,
        credits: 5,
        ..Default::default()
    });
    book(&mut g);
    press(&mut g, 7);
    assert!(matches!(
        g.scene,
        Scene::Lab {
            power: 3,
            base: 2,
            ..
        }
    ));
    for slot in (3..=6).rev() {
        g.tick(input(slot, false));
    }
    assert!(matches!(
        g.scene,
        Scene::Lab {
            power: 12,
            base: 2,
            ..
        }
    ));
    press(&mut g, 3);
    assert!(matches!(
        g.scene,
        Scene::Lab {
            power: 12,
            base: 3,
            ..
        }
    ));
    sell(&mut g);
    assert!(matches!(g.scene, Scene::Log { page: 1, .. }));
    sell(&mut g);
    assert_eq!(g.scene, Scene::Normal);
    assert_eq!(g.to_slot, Some(7));
    assert_eq!(g.s.credits, 5);
}

#[test]
fn idle_thoughts_know_the_player_and_dont_touch_the_economy() {
    let mut g = Game::new(Save {
        feeds: 1,
        drill: 1,
        misses: 2,
        ..Save::default()
    });
    idle(&mut g, 97);
    assert!(g.thought.is_none());
    let mut expected = g.s.clone();
    expected.active_ticks += 1;
    idle(&mut g, 1);
    assert_eq!(g.s, expected);
    assert!(g.thought.as_ref().unwrap().0.contains("clue"));
    g.tick(input(1, false));
    assert!(g.thought.is_none());
    g.tick(input(0, false));
    idle(&mut g, 128);
    assert!(g.thought.is_none());
}

#[test]
fn every_abbreviation_has_a_matching_decimal_exponent() {
    for (n, suffix) in SCALE_NAMES.iter().enumerate() {
        let x = 10u128.pow(3 * n as u32);
        assert_eq!(amount(x), format!("1{suffix}"));
        assert_eq!(pretty(x).matches(',').count(), n);
    }
    let mut g = Game::new(Save {
        lessons: 2,
        ..Save::default()
    });
    book(&mut g);
    for (slot, page) in [
        (8, 2),
        (0, 3),
        (1, 4),
        (2, 5),
        (3, 0),
        (2, 5),
        (1, 4),
        (0, 3),
    ] {
        g.tick(input(slot, false));
        assert_eq!(g.scene, Scene::Log { slot, page });
    }
}

#[test]
fn holding_confirm_never_spends_a_strike_after_a_build() {
    let mut g = Game::new(Save {
        taps: 50,
        credits: 2000,
        drill: 3,
        price: 2,
        drones: 1,
        meals: 2,
        lessons: 2,
        weather_left: 10,
        ..Save::default()
    });
    press(&mut g, 8);
    assert_eq!((g.s.tier, g.slot), (1, 0));
    for _ in 0..30 {
        g.tick(Input {
            down: true,
            ..input(0, false)
        });
    }
    assert_eq!((g.s.taps, g.s.weather_left), (50, 10));
    idle(&mut g, 1);
    press(&mut g, 0);
    assert_eq!((g.s.taps, g.s.weather_left), (51, 9));
    for _ in 0..9 {
        g.tick(Input {
            down: true,
            ..input(0, false)
        });
    }
    assert_eq!(g.s.taps, 52);
}
