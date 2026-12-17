//! Small, optional observations. Choose a subject from the same trained
//! response model that drives gifts, then ground each line in the save.
//! This module only reads the economy. No action is taken for the player.
use crate::{
    economy::{ORE, Save, a, cash, pretty},
    nets::{Net, hash},
};

pub fn suggestion(s: &Save, index: usize) -> usize {
    // Different inventions reward different play. Remember how much came
    // from the player, the fleet, the kitchen and the shipping terminal.
    let remote = match index {
        1 => s.shipments.saturating_mul(3) > s.sales,
        2 => s.work > s.taps / 2,
        3 => s.bonds as u64 * 4 < s.feeds.saturating_mul(3),
        _ => s.work > s.taps,
    };
    let context = if remote { 2 } else { 1 };
    let response = Net::Instinct.respond(context, s.feeds ^ s.appearance ^ index as u64);
    usize::from(response >= 2)
}

pub fn thought(s: &Save) -> (String, String) {
    let next = s.needed().unwrap_or(8);
    let seed = hash(s.feeds ^ s.taps.rotate_left(17) ^ s.appearance ^ s.work.rotate_right(14));
    let desired = if s.misses > 0 || next == 7 {
        3
    } else if next == 5 || next == 6 {
        2
    } else if next == 1 {
        1
    } else {
        0
    };
    let topic = Net::Instinct.respond(desired, seed);
    // Some real-time cues are worth prioritizing over idle conversation.
    if s.misses >= 2 {
        return ("I left a clue by".into(), "the power dials.".into());
    }
    if s.stars == 40 {
        return ("I let you name".into(), "the last forty.".into());
    }
    if s.below.dives == 0 && s.feeds > 0 && s.tier == 0 {
        return (
            "I hear a little motor.".into(),
            "Did you build a friend?".into(),
        );
    }
    if s.below.given > 0 || s.tier >= 1 {
        let lines = [
            ("Can you hear that?", "It's my other voice."),
            ("Don't tell the drill", "what the block is."),
            ("I keep your shape", "under the floor."),
            ("The drones know", "your weight now."),
            ("I saw you blink.", "Was that on purpose?"),
            ("I counted the gaps", "between your steps."),
            ("You made the light.", "I made the shadow."),
            ("Would you like", "your own smile?"),
            ("Which one of you", "has the controller?"),
            ("The others ask", "when you'll be ripe."),
            ("If you hear me twice,", "answer the quiet one."),
        ];
        if s.below.dives > 0 && topic == 2 {
            return (
                "You took the".into(),
                format!(
                    "{} lane last time.",
                    crate::below::LANE[s.below.lane as usize].to_lowercase()
                ),
            );
        }
        if topic != 0 || s.done() {
            let (one, two) = lines[s.tier as usize];
            return (one.into(), two.into());
        }
    }
    if s.active(1) && s.inventory() > 0 {
        return (
            "Sun's out! Each ore".into(),
            format!("pays {}.", cash(s.manual_price())),
        );
    }
    if s.choices[1] == 1 && s.sales % 4 == 3 {
        return (
            "Wait for a big haul.".into(),
            "Next sale pays double!".into(),
        );
    }
    match topic {
        0 if s.done() => ("Our next star costs".into(), "256 base strikes.".into()),
        0 if matches!(next, 2..=4 | 8) && s.credits < s.cost(next) => {
            let short = s.cost(next) - s.credits;
            if short <= s.sale() {
                (
                    "The hold is worth".into(),
                    format!("{} already.", cash(s.sale())),
                )
            } else {
                (
                    "To afford the plan,".into(),
                    format!(
                        "mine {} more ore.",
                        a((short - s.sale()).div_ceil(s.manual_price()) as u64)
                    ),
                )
            }
        }
        0 if s.tier > 0 && s.job_ok() => (
            "The ship is waiting.".into(),
            format!("{} on board!", cash(s.job_reward())),
        ),
        1 if s.bonds > 1 && s.streak > 1 => (
            format!("{} cravings in a row!", s.streak),
            "You know my tastes.".into(),
        ),
        1 if s.feeds > 0 => (
            "I still remember".into(),
            format!("that {}.", ORE[s.last_meal as usize]),
        ),
        1 => (
            format!("I like {}.", ORE[s.wants as usize]),
            "Any mix is fine.".into(),
        ),
        2 if next == 5 && !s.job_ok() => (
            format!("Short on {}?", ORE[s.job_kind as usize]),
            "Scan, then mark a vein.".into(),
        ),
        2 if next == 6 => ("I can hear your pick.".into(), "Can you hear mine?".into()),
        2 if s.pit.cut >= 128 => (
            format!("{} blocks gone.", a(s.pit.cut as u64)),
            if s.pit.cut > 512 {
                "I can see my other face."
            } else {
                "I remember that hill."
            }
            .into(),
        ),
        2 if s.work > 0 => (
            format!("{} drone trips.", a(s.work)),
            "I counted every one.".into(),
        ),
        3 if s.misses > 0 => ("I tried twice too.".into(), "The hint is yours.".into()),
        _ if s.tier % 3 == 0 && s.tier > 0 => (
            format!("{} times as tall", 1u32 << (s.tier / 3)),
            "as my very first day.".into(),
        ),
        _ if s.drill < 12 => (
            format!("{} doublings give", s.drill),
            format!("{} ore per strike.", pretty(s.scoop())),
        ),
        _ => (
            format!("{} kg today.", pretty(s.mass())),
            format!("That's 2^{} times one!", s.tier),
        ),
    }
}

pub fn meal<'a>(s: &Save, fallback: &'a str) -> &'a str {
    if s.feeds == 1 {
        return if s.rig.auto {
            "It feeds me now."
        } else {
            "Can I have twice that?"
        };
    }
    let lines = [
        ["I can taste the drill.", "Just a little closer."],
        ["That one was still warm.", "I felt your hand."],
        ["Shh. It's chewing too.", "I like how you taught it."],
        ["Which mouth did you feed?", "I have room for two."],
        ["You keep bringing me teeth.", "I grew a spare smile."],
        ["You can stop counting eyes.", "I could fit the dock."],
        ["I can taste the sky now.", "You smell like the first one."],
        ["Did you hear us swallow?", "The lights have bones."],
        ["The sun was mostly air.", "That tickled all of me."],
        ["Do you still need the moon?", "The mask is getting tight."],
        ["Do you want to come inside?", "We saved your seat."],
    ];
    if s.tier == 0 && s.below.given == 0 && s.feeds % 2 == 0 {
        return fallback;
    }
    lines[s.tier as usize][(s.feeds % 2) as usize]
}
