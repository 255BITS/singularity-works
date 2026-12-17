//! The control room. Each choice represents a machine setting. No time
//! limits, no lost credits, and a worked example after an incorrect attempt.
pub struct Lesson {
    pub title: &'static str,
    pub prompt: &'static str,
    pub rule: &'static str,
    pub options: [&'static str; 3],
    pub correct: usize,
    pub example: &'static str,
}

macro_rules! lesson {
    ($title:literal, $question:literal, $rule:literal, [$($answer:literal),+], $n:expr, $example:literal) => {
        Lesson { title:$title, prompt:$question, rule:$rule, options:[$($answer),+], correct:$n, example:$example }
    }
}

// Each tier has two settings. They are small enough to work out mentally
// while seeing how they change the factory.
pub static LESSONS: [Lesson; 20] = [
    lesson!(
        "Cold start",
        "How much does a level 0 drill mine?",
        "Start with one. No doublings yet.",
        ["2^0 = 0", "2^0 = 1", "2^0 = 2"],
        1,
        "An empty row of doublers leaves 1 alone."
    ),
    lesson!(
        "Double the jaws",
        "Three doublers in a row. What comes out?",
        "Start with 1. Multiply by 2 three times.",
        ["6 ore", "9 ore", "8 ore"],
        2,
        "1 -> 2 -> 4 -> 8. That is 2^3."
    ),
    lesson!(
        "Four pistons",
        "A pump triples four times. Set its dial.",
        "3^4 means four factors of 3.",
        ["81", "12", "64"],
        0,
        "3 x 3 x 3 x 3 = 81. The base is 3."
    ),
    lesson!(
        "Crossed wires",
        "Which circuit delivers more energy?",
        "Order matters. Expand each power.",
        ["2^3", "3^2", "Same"],
        1,
        "2 x 2 x 2 = 8.  3 x 3 = 9."
    ),
    lesson!(
        "A joint venture",
        "2^3 ore at 2^2 credits each. Total?",
        "Multiplying powers of 2 adds the exponents.",
        ["2^6", "2^1", "2^5"],
        2,
        "8 x 4 = 32.  2^(3+2) = 2^5."
    ),
    lesson!(
        "Equal loads",
        "Two identical 2^7 batteries in parallel.",
        "Adding equal amounts doubles the amount.",
        ["2^8", "2^14", "4^7"],
        0,
        "128 + 128 = 256. One more doubling."
    ),
    lesson!(
        "Splitter",
        "Share 2^8 sparks between 2^3 lines.",
        "Divide like bases by subtracting exponents.",
        ["2^11", "2^5", "2^4"],
        1,
        "256 / 8 = 32.  2^(8-3) = 2^5."
    ),
    lesson!(
        "Backwards gear",
        "How much is one eighth of full power?",
        "A negative exponent divides instead.",
        ["2^-8", "2^3", "2^-3"],
        2,
        "2^-3 = 1 / (2 x 2 x 2) = 1/8."
    ),
    lesson!(
        "A factory of factories",
        "Each cycle makes x4. Run three cycles.",
        "A power of a power multiplies exponents.",
        ["2^6", "2^5", "2^9"],
        0,
        "(2^2)^3 = 4 x 4 x 4 = 64 = 2^6."
    ),
    lesson!(
        "The big square",
        "A solar panel doubles on both sides.",
        "Area is width times length.",
        ["x2 area", "x8 area", "x4 area"],
        2,
        "Two sides double. 2^2 = 4 times the area."
    ),
    lesson!(
        "Pip in three dimensions",
        "Pip doubles in width, depth and height.",
        "Mass scales like volume, in three directions.",
        ["x6 mass", "x8 mass", "x2 mass"],
        1,
        "2 x 2 x 2 = 8. That takes three tiers."
    ),
    lesson!(
        "Two crates",
        "Which has room for exactly 64 cells?",
        "Different bases can reach the same total.",
        ["Both", "Only 8^2", "Only 4^3"],
        0,
        "8 x 8 and 4 x 4 x 4 both make 64."
    ),
    lesson!(
        "Race the sun",
        "Which pays more after 10 rounds?",
        "Start at 1. Compare adding and doubling.",
        ["Add 50", "Double", "Same"],
        1,
        "1 + 10 x 50 = 501.  2^10 = 1,024."
    ),
    lesson!(
        "Find the breakpoint",
        "How many doublings take 1 to 512?",
        "Work back from 2^10 = 1,024.",
        ["8", "10", "9"],
        2,
        "Halving the output removes one doubling."
    ),
    lesson!(
        "A quieter signal",
        "A wave halves four times. What remains?",
        "Each half is a factor of 2^-1.",
        ["1/16", "1/8", "1/4"],
        0,
        "1 -> 1/2 -> 1/4 -> 1/8 -> 1/16."
    ),
    lesson!(
        "Mirror image",
        "Which gain cancels a loss of 2^-6?",
        "Matching opposite powers multiply to one.",
        ["2^3", "2^6", "2^-6"],
        1,
        "2^-6 x 2^6 = 2^0 = 1."
    ),
    lesson!(
        "Big numbers",
        "Set a freighter to one million units.",
        "Each factor of ten adds one zero.",
        ["10^5", "10^7", "10^6"],
        2,
        "A million is 1 followed by six zeroes."
    ),
    lesson!(
        "Bit budget",
        "Which is closest to one million?",
        "Square 2^10, which is about a thousand.",
        ["2^20", "2^12", "2^100"],
        0,
        "1,024 squared is 1,048,576."
    ),
    lesson!(
        "The last mirror",
        "Double every day. Full on day 30.",
        "On what day was the mirror half full?",
        ["Day 15", "Day 29", "Day 28"],
        1,
        "The last doubling takes half to full."
    ),
    lesson!(
        "Event horizon",
        "2^30 ore at 2^20 credits each.",
        "What is one plain strike worth?",
        ["2^600", "2^10", "2^50"],
        2,
        "2^50 is over one quadrillion credits."
    ),
];

pub const ERAS: [&str; 11] = [
    "First spark",
    "Copper mill",
    "Steamworks",
    "Switchyard",
    "Solar forge",
    "Mass driver",
    "Orbital lab",
    "Quantum loom",
    "Dyson swarm",
    "Gravity well",
    "Singularity",
];
pub const UNLOCKS: [&str; 11] = [
    "Pip found a rock. It's yours now.",
    "Buyers arrive. Orders pay a premium.",
    "Orbit opens. Take the fleet to the copper belt.",
    "New blueprints. A bigger crew.",
    "Orbit opens. A moon is waiting.",
    "Charged cargo pays bigger premiums.",
    "Orbit opens. A little blue planet.",
    "Resonance doubles a second time.",
    "Orbit opens. Even the rings are edible.",
    "Feed the last light into the well.",
    "The fleet can reach the last sky.",
];

/// A choice every other workshop. Both plans cost the posted workshop price.
/// Each is permanent. The final one changes the sky and the colour of the star garden.
pub struct Fork {
    pub question: &'static str,
    pub options: [(&'static str, &'static str, &'static str); 2],
}
pub const FORKS: [Fork; 5] = [
    Fork {
        question: "Pip found a second engine. Where does it go?",
        options: [
            ("Pulse bit", "Every 4th strike", "yields double ore."),
            ("Twin rotors", "Every 3rd drone cycle", "yields double ore."),
        ],
    },
    Fork {
        question: "Pip built a night market. Who gets the key?",
        options: [
            ("Stallholder", "Every 4th manual sale", "pays double."),
            ("Freighter", "Every order pays", "double credits."),
        ],
    },
    Fork {
        question: "Pip heard a voice out in the dark.",
        options: [
            ("Deep seams", "Every hand strike", "yields double ore."),
            ("Salvage", "Every load of rock", "pays double."),
        ],
    },
    Fork {
        question: "Pip wants to make the night shift easier.",
        options: [
            (
                "Sweet tooth",
                "A matched craving adds",
                "8 charged strikes.",
            ),
            ("Quiet shift", "Every drone cycle", "takes 25% less time."),
        ],
    },
    Fork {
        question: "Pip saved the last light. Where should it go?",
        options: [
            ("Tidal sky", "A sea of blue stars.", "Strikes pay double."),
            (
                "Amber sky",
                "An endless golden dusk.",
                "Drones mine double.",
            ),
        ],
    },
];
