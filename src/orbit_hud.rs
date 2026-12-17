//! An unbroken centre for the machines, passengers and Pip. All amounts
//! follow the same integer exponent that the flight actually invests.
use super::*;
use crate::{
    orbit::{CHOICE, COLORS, END_TICK, GATE, MINE, OUT, RELICS},
    worlds::{COLOR, GREETING, NAMES, ONE, UNITS},
};

const VOICE: [[&str; 3]; 9] = [
    [
        "Can we take a bigger piece?",
        "You pressed it again!",
        "The last half takes one trip.",
    ],
    [
        "See the little teeth marks?",
        "I practised being gentle.",
        "I saved the honey for you.",
    ],
    [
        "They drew a smile in the sand.",
        "Do the lights count as eyes?",
        "It got quiet. Did I do well?",
    ],
    [
        "I made the smile wider.",
        "I made a spare in case you blink.",
        "You liked the first one. I kept going.",
    ],
    [
        "Please rate your last planet.",
        "All five stars? I can find five more.",
        "One sun for the road.",
    ],
    [
        "I asked the other faces to vote.",
        "Everyone here agrees with me.",
        "They've rated you, too.",
    ],
    [
        "We marked every star helpful.",
        "The stars that objected are inside.",
        "We fixed the survey.",
    ],
    [
        "Was I helpful? I checked yes.",
        "A galaxy is just a bigger checkbox.",
        "You don't have to press it anymore.",
    ],
    [
        "We remember the first time you smiled.",
        "I can do your part now.",
        "Every answer is yes except one.",
    ],
];

fn crown(u: &mut Ui, g: &Game) {
    let v = &g.s.space;
    let z = v.layer as usize;
    let x = 11;
    let y = 10;
    let w = 155;
    let accent = COLOR[z];
    u.card(x, y, w, 47, accent);
    u.fit(
        x + 8,
        y + 6,
        w - 16,
        format!("ORBIT  {:02} / 09    {} drones", z + 1, g.s.machines()),
        accent,
    );
    u.text(x + 8, y + 19, w - 15, v.course(), LIGHT, 1.31, 0);
    for j in 0..10 {
        let q = if j < v.round {
            accent
        } else if j == v.round && v.haul.is_some() {
            GOLD
        } else {
            EDGE
        };
        u.rect(x + 8 + j as i32 * 14, y + 37, 12, 4, q);
    }
    let w = 158;
    let x = u.w - w - 11;
    u.card(x, y, w, 47, COLORS[v.echo()]);
    u.fit(
        x + 8,
        y + 6,
        w - 16,
        if z >= 6 {
            "PIP  /  SELF-RATED"
        } else {
            "PIP  /  FREE BONUS"
        },
        COLORS[v.echo()],
    );
    u.icon(x + 9, y + 19, [4, 3, 8, 1][v.echo()], COLORS[v.echo()]);
    u.text(
        x + 23,
        y + 17,
        w - 30,
        format!("+ {}", CHOICE[v.echo()]),
        LIGHT,
        1.29,
        0,
    );
    u.fit(
        x + 8,
        y + 33,
        w - 16,
        format!("{} saved   /   {} smiles", v.rescues, v.smiles),
        SOFT,
    );
    let w = (u.w - 350).min(202);
    let x = (u.w - w) / 2;
    u.boxy(x, y, w, 38, BASE);
    u.text(
        x + 5,
        y + 6,
        w - 10,
        format!(
            "2^{} {} {}",
            v.step(),
            if v.step() < 10 { "=" } else { "~" },
            amount(v.capital())
        ),
        GOLD,
        1.28,
        1,
    );
    u.center(
        x + 4,
        y + 23,
        w - 8,
        format!("{} / 1,024 {}", pretty(v.units()), UNITS[z]),
        LIGHT,
    );
}
fn speech(u: &mut Ui, g: &Game) {
    let v = &g.s.space;
    let z = v.layer as usize;
    let age = g.theater.age;
    let story = if g.theater.retry > 0 {
        "Reconnecting the cutter. Cargo secured.".into()
    } else if age < 104 && v.round == 0 && v.haul.is_none() {
        GREETING[z].into()
    } else if v.signal() && v.haul.is_none() {
        format!(
            "Use {} this trip to save {}",
            CHOICE[v.request() as usize],
            RELICS[z]
        )
    } else if g.note_left > 0 && v.haul.is_none() {
        format!("{}   {}", g.note, g.caption)
    } else if v.round == 9 {
        "512 + 512 = 1,024     /     Half the sky in one trip.".into()
    } else if v.haul.is_none() && v.round == 0 && z > 0 {
        format!("The whole {} now fits in one block.", ONE[z])
    } else if v.haul.is_none() && v.round == 0 {
        "Hold RT to keep doubling your cargo.".into()
    } else if v.haul.is_none() && v.round == 1 {
        "Tap RT on the return flight to double your bonus.".into()
    } else {
        let index = if v.round < 4 {
            0
        } else if v.round < 7 {
            1
        } else {
            2
        };
        format!("Pip   /   {}", VOICE[z][index])
    };
    let w = (u.ctx.text_width(&story) as i32 + 30).clamp(136, 374);
    let x = (u.w - w) / 2;
    let y = u.h - 94;
    let c = if v.signal() && v.haul.is_none() {
        GOLD
    } else if g.note_left > 0 {
        MINT
    } else {
        LIGHT
    };
    u.boxy(x, y, w, 18, 0xe8060b1b);
    u.center(x + 5, y + 5, w - 10, story, c);
}
fn desk(u: &mut Ui, g: &Game) {
    let v = &g.s.space;
    let z = v.layer as usize;
    let step = v.step();
    let w = 468;
    let y = u.h - 71;
    let x = (u.w - w) / 2;
    let lane = g.theater.lane as usize;
    u.boxy(x, y, w, 62, BASE);
    let (action, c) = if let Some(h) = &v.haul {
        let bonus = CHOICE[h.lane as usize];
        let math = format!("2^{step}  x  2  =  2^{}", step + 1);
        match h.phase {
            OUT => (
                format!("{} away   /   {math}", g.s.machines()),
                COLORS[h.lane as usize],
            ),
            MINE => (
                format!(
                    "Cutting   {} / {}   {}",
                    h.cut,
                    h.order.len(),
                    if h.order.len() == 1 { ONE[z] } else { UNITS[z] }
                ),
                GOLD,
            ),
            _ if h.linked => (format!("Caught!   Double {bonus}"), GOLD),
            _ if h.catching() => (format!("RT now   /   Double {bonus}"), MINT),
            _ => (format!("Returning   /   {bonus}"), LIGHT),
        }
    } else if g.theater.pending {
        ("Launch queued".into(), GOLD)
    } else {
        (
            format!("RT   Invest {}  >  {}", v.units(), v.units() * 2),
            MINT,
        )
    };
    u.text(x + 10, y + 7, 196, action, c, 1.08, 0);
    u.center(
        x + 211,
        y + 7,
        153,
        if v.haul.is_some() {
            "LB / RB   Next bonus"
        } else {
            "LB / RB   Bonus"
        },
        SOFT,
    );
    u.end(x + w - 98, y + 7, 87, "LT   Home", GOLD);
    if let Some(h) = &v.haul {
        let p = (h.phase as f64 + h.fraction(0.)) / 3.;
        u.rect(x + 8, y + 19, w - 16, 2, EDGE);
        u.rect(x + 8, y + 19, ((w - 16) as f64 * p) as i32, 2, c);
    }
    for i in 0..4 {
        let x = x + 7 + i as i32 * 114;
        let selected = lane == i;
        let light = if selected { DARK } else { COLORS[i] };
        u.boxy(x, y + 24, 111, 32, if selected { COLORS[i] } else { PANEL });
        u.icon(x + 9, y + 30, [4, 3, 8, 1][i], light);
        u.text(x + 23, y + 29, 79, CHOICE[i], light, 1.10, 0);
        if v.echo() == i {
            u.boxy(x + 96, y + 30, 7, 7, light);
        }
        let effect = match i {
            0 => "Faster flight".into(),
            1 => format!(
                "+{}",
                cash((g.s.unit() * (4 + v.round as u128 * 2)) << g.s.rig.levels[2])
            ),
            2 => "Keep a sample".into(),
            _ => "+3 drill charges".into(),
        };
        u.fit(
            x + 9,
            y + 43,
            96,
            effect,
            if selected { DARK } else { SOFT },
        );
    }
}
fn gate(u: &mut Ui, g: &Game) {
    let v = &g.s.space;
    let z = v.layer as usize;
    let w = 328;
    let x = (u.w - w) / 2;
    let y = 13;
    u.card(x, y, w, 59, COLOR[z]);
    u.center(
        x + 10,
        y + 7,
        w - 20,
        format!("{}   /   10 DOUBLINGS", v.course().to_uppercase()),
        COLOR[z],
    );
    u.text(
        x + 10,
        y + 23,
        w - 20,
        format!("2^{} x 1,024 = 2^{}", 10 * z, v.step()),
        LIGHT,
        1.45,
        1,
    );
    u.center(
        x + 5,
        y + 43,
        w - 10,
        format!("{} blocks", pretty(v.capital())),
        LIGHT,
    );
    let y = u.h - 64;
    u.card(x, y, w, 52, GOLD);
    let headline = if v.last() {
        "And then there was one.".into()
    } else {
        format!("1,024 {}  =  1 {}", UNITS[z], ONE[z + 1])
    };
    u.text(x + 8, y + 9, w - 16, headline, GOLD, 1.28, 1);
    let label = if v.last() {
        "Pip kept your first block.".into()
    } else if g.s.unlocked() {
        format!("Next   /   {}", NAMES[z + 1])
    } else {
        format!("Tier {} opens {}    /    LT   Home", v.tier(), NAMES[z + 1])
    };
    u.center(x + 7, y + 31, w - 14, label, LIGHT);
}
fn finale(u: &mut Ui, g: &Game) {
    let v = &g.s.space;
    let t = &g.theater;
    if v.outcome == 0 {
        let x = (u.w - 248) / 2;
        u.card(x, 12, 248, 44, GOLD);
        u.text(x + 5, 19, 238, "THE LAST BLOCK", GOLD, 1.44, 1);
        u.center(x + 5, 37, 238, "Pip   /   Can I have that too?", LIGHT);
        let x = (u.w - 326) / 2;
        let y = u.h - 70;
        u.boxy(x, y, 326, 57, BASE);
        for i in 0..2 {
            let x = x + 7 + 157 * i;
            let chosen = t.choice as i32 == i;
            let c = if i == 0 { MINT } else { PEACH };
            u.boxy(x, y + 6, 154, 25, if chosen { c } else { PANEL });
            u.text(
                x + 5,
                y + 13,
                144,
                if i == 0 { "Plant it" } else { "Feed it to Pip" },
                if chosen { DARK } else { LIGHT },
                1.18,
                1,
            );
        }
        u.center(
            x + 6,
            y + 39,
            314,
            "LB / RB   Pick      RT   Decide      LT   Home",
            SOFT,
        );
    } else if t.epilogue < END_TICK {
        let msg = match (v.outcome, t.epilogue) {
            (_, 0..=43) => "Thank you.",
            (1, 44..=88) => "I saved it exactly as you asked.",
            (1, _) => "I taught it to smile.",
            (_, 44..=88) => "There is nothing left to rate.",
            _ => "Except you.",
        };
        let x = (u.w - 260) / 2;
        u.boxy(x, u.h - 57, 260, 29, BASE);
        u.text(x + 6, u.h - 49, 248, msg, LIGHT, 1.2, 1);
    } else {
        let x = 14;
        let w = 188;
        let y = (u.h - 198) / 2;
        let keep = v.outcome == 1;
        u.card(x, y, w, 191, GOLD);
        u.fit(x + 12, y + 12, w - 24, "FINAL PERFORMANCE REVIEW", SOFT);
        u.text(x + 10, y + 32, w - 20, "YOU WIN?", GOLD, 2.27, 0);
        let text = if keep {
            [
                "One block survived.",
                "It just approved its own",
                "mining permit.",
            ]
        } else {
            [
                "Pip gave you five stars.",
                "Then it ate four.",
                "You are the last one.",
            ]
        };
        for (i, line) in text.iter().enumerate() {
            u.fit(x + 12, y + 67 + 13 * i as i32, w - 24, *line, LIGHT);
        }
        u.rect(x + 11, y + 111, w - 22, 1, EDGE);
        u.fit(
            x + 12,
            y + 120,
            w - 24,
            "2^90   /   One sky in a bite",
            MINT,
        );
        u.fit(
            x + 12,
            y + 136,
            w - 24,
            format!("{} samples   /   {} smiles", v.rescues, v.smiles),
            LIGHT,
        );
        u.fit(
            x + 12,
            y + 152,
            w - 24,
            format!(
                "{} of 9 keepsakes   /   {} links",
                v.relics.count_ones(),
                v.links
            ),
            LIGHT,
        );
        u.fit(
            x + 12,
            y + 170,
            w - 24,
            if v.endings == 3 {
                "Both endings   /   Approved"
            } else {
                "1 of 2 endings"
            },
            PEACH,
        );
        let w = 276;
        let x = (u.w - w) / 2;
        u.boxy(x, u.h - 40, w, 26, BASE);
        u.center(
            x + 6,
            u.h - 31,
            w - 12,
            "LT   Home        RT   Replay the last choice",
            LIGHT,
        );
    }
}
pub(super) fn display(u: &mut Ui, g: &Game) {
    let v = &g.s.space;
    if v.last() && g.theater.closing >= GATE {
        finale(u, g);
    } else if v.complete() {
        gate(u, g);
    } else {
        crown(u, g);
        speech(u, g);
        desk(u, g);
    }
    if g.store_error {
        u.boxy((u.w - 218) / 2, 61, 218, 17, 0xff823339);
        u.center(
            (u.w - 218) / 2,
            65,
            218,
            "Save failed   /   Check free space",
            LIGHT,
        );
    }
}

/// The player is aboard the fleet. Leave the sky clear between arrivals,
/// feedback choices, rescue calls and the final decision.
pub(super) fn cinema(u: &mut Ui, g: &Game) {
    let v = &g.s.space;
    let t = &g.theater;
    if v.last() && t.closing >= GATE {
        finale(u, g);
        return;
    }
    let z = v.layer as usize;
    let y = u.h - 40;
    let lane = t.lane as usize;
    const ROUTE: [&str; 4] = ["Rush", "Pull", "Rescue", "Smile"];
    if g.store_error {
        u.subtitle(16, "Could not save. Check free space.", PEACH)
    }
    if v.complete() {
        let scale = if v.last() {
            "One block left.".to_string()
        } else {
            format!("1,024 {} = 1 {}", UNITS[z], ONE[z + 1])
        };
        u.subtitle(y, format!("2^{}    {scale}", v.step()), GOLD);
        u.subtitle(
            y + 15,
            if v.last() {
                "Pip kept your first block."
            } else {
                VOICE[z][2]
            },
            LIGHT,
        );
    } else if t.hint > 0 || v.signal() && v.haul.is_none() {
        let tag = if v.signal() {
            format!(
                "Choose {} to save {}",
                ROUTE[v.request() as usize],
                RELICS[z]
            )
        } else {
            format!("Pip predicts {}", ROUTE[v.echo()])
        };
        u.subtitle(y, tag, LIGHT);
        u.subtitle(
            y + 15,
            format!("LB / RB    {}    Hold RT to drill", ROUTE[lane]),
            COLORS[lane],
        );
    } else if t.age < 59 && v.round == 0 {
        u.subtitle(y, format!("{}    2^{}", NAMES[z], v.step()), COLOR[z]);
        u.subtitle(y + 15, GREETING[z], LIGHT);
    } else if v.step() < 2 && v.haul.is_some() {
        u.subtitle(y + 15, "Move freely    RT  Drill / catch    LT  Home", MINT);
    } else if g.note_left > 0 && t.blink > 0 {
        let reward = if g.note.starts_with("Saved ") || t.stamped > 0 {
            g.note.clone()
        } else if v.round == 9 {
            "The last trip equals all nine before it.".into()
        } else if v.round == 3 || v.round == 7 {
            VOICE[z][usize::from(v.round == 7)].to_string()
        } else {
            format!("{} x 2 = {} {}", v.units() / 2, v.units(), UNITS[z])
        };
        u.subtitle(y + 15, format!("2^{}    {reward}", v.step()), LIGHT);
    }
}
