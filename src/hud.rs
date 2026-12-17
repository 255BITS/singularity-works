//! Living-room display. All positions are logical GUI pixels. Labels use the
//! game's measured font, including on a scaled-down view. A single paint list
//! crosses the guest boundary per frame.
use crate::{
    economy::*,
    lessons::{ERAS, FORKS, LESSONS, UNLOCKS},
};
use mod_api::{DrawContext, GuiDraw, Text, client::hud_layout::PoseOp};
#[path = "orbit_hud.rs"]
mod orbit_hud;
const BASE: u32 = 0xeb101929;
const PANEL: u32 = 0xf11a273a;
const EDGE: u32 = 0xff35506a;
const LIGHT: u32 = 0xfffff4de;
const SOFT: u32 = 0xffb7cbd9;
const MINT: u32 = 0xff76f2d2;
const GOLD: u32 = 0xffffcc66;
const PEACH: u32 = 0xffffad80;
const VIOLET: u32 = 0xffcbb6ff;
const DARK: u32 = 0xff0c1724;
const ICONS: [[u8; 7]; 9] = [
    [0x1c, 0x3e, 0x7f, 0x55, 0x5d, 0x36, 0x1c], // ore
    [0x36, 0x7f, 0x7f, 0x7f, 0x3e, 0x1c, 8],    // heart
    [0x3e, 0x7f, 0x2a, 0x3e, 0x14, 0x1c, 8],    // drill
    [0x07, 0x03, 0x15, 0x28, 0x40, 0x00, 0x7f], // price
    [0x77, 0x22, 0x7f, 0x5d, 0x7f, 0x14, 0x22], // drone
    [0x1c, 0x7f, 0x49, 0x7f, 0x49, 0x49, 0x7f], // order
    [0x08, 0x3e, 0x22, 0x6b, 0x22, 0x3e, 0x08], // locator
    [0x49, 0x5d, 0x49, 0x4b, 0x69, 0x49, 0x49], // circuit
    [0x18, 0x3c, 0x7e, 0x7e, 0x18, 0x18, 0x18], // ascend
];
struct Ui<'a> {
    ctx: &'a mut dyn DrawContext,
    ops: Vec<GuiDraw>,
    w: i32,
    h: i32,
}
impl<'a> Ui<'a> {
    fn new(ctx: &'a mut dyn DrawContext) -> Self {
        let [width, height] = ctx.size();
        let zoom = (width / 509.).min(height / 294.).clamp(0.20, 1.40);
        let zoom = if (1.0..1.30).contains(&zoom) {
            1.
        } else {
            zoom
        };
        let mut ops = Vec::with_capacity(500);
        ops.push(GuiDraw::Push(vec![PoseOp::Scale(zoom, zoom)]));
        Self {
            ctx,
            ops,
            w: (width / zoom) as i32,
            h: (height / zoom) as i32,
        }
    }
    fn finish(mut self) {
        self.ops.push(GuiDraw::Pop);
        let _ = self.ctx.gui_paint(&self.ops);
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        if w > 0 && h > 0 {
            self.ops.push(GuiDraw::Fill {
                x0: x,
                y0: y,
                x1: x + w,
                y1: y + h,
                color: c,
            });
        }
    }
    fn boxy(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.rect(x + 2, y, w - 4, 1, c);
        self.rect(x + 1, y + 1, w - 2, 1, c);
        self.rect(x, y + 2, w, h - 4, c);
        self.rect(x + 1, y + h - 2, w - 2, 1, c);
        self.rect(x + 2, y + h - 1, w - 4, 1, c);
    }
    fn card(&mut self, x: i32, y: i32, w: i32, h: i32, accent: u32) {
        self.boxy(x + 1, y + 2, w, h, 0x58050810);
        self.boxy(x, y, w, h, BASE);
        self.rect(x + 3, y, w - 6, 1, EDGE);
        self.rect(x + 4, y, 24, 1, accent);
    }
    fn label(&mut self, x: i32, y: i32, line: impl AsRef<str>, color: u32) {
        self.ops.push(GuiDraw::Text {
            text: Text::literal(line.as_ref()),
            x,
            y,
            color,
            shadow: false,
        });
    }
    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        txt: impl AsRef<str>,
        color: u32,
        size: f32,
        align: i32,
    ) {
        let line = txt.as_ref();
        let pixels = self.ctx.text_width(line).max(1.);
        let k = size.min(w as f32 / pixels);
        let offset = match align {
            1 => (w as f32 - pixels * k) * 0.5,
            2 => w as f32 - pixels * k,
            _ => 0.,
        };
        if (k - 1.).abs() < 0.01 {
            self.label(x + offset.round() as i32, y, line, color);
        } else {
            self.ops.push(GuiDraw::Push(vec![
                PoseOp::Translate((x as f32 + offset).round(), y as f32),
                PoseOp::Scale(k, k),
            ]));
            self.label(0, 0, line, color);
            self.ops.push(GuiDraw::Pop);
        }
    }
    fn fit(&mut self, x: i32, y: i32, w: i32, s: impl AsRef<str>, c: u32) {
        self.text(x, y, w, s, c, 1., 0);
    }
    fn center(&mut self, x: i32, y: i32, w: i32, s: impl AsRef<str>, c: u32) {
        self.text(x, y, w, s, c, 1., 1);
    }
    fn end(&mut self, x: i32, y: i32, w: i32, s: impl AsRef<str>, c: u32) {
        self.text(x, y, w, s, c, 1., 2);
    }
    fn icon(&mut self, x: i32, y: i32, id: usize, c: u32) {
        for (line, &mask) in ICONS[id].iter().enumerate() {
            let mut start = 0;
            for n in 0..=7 {
                if mask & (1 << (7 - n)) == 0 {
                    if n > start {
                        self.rect(x + start, y + line as i32, n - start, 1, c);
                    }
                    start = n + 1;
                }
            }
            if start < 8 {
                self.rect(x + start, y + line as i32, 8 - start, 1, c);
            }
        }
    }
    fn bar(&mut self, x: i32, y: i32, w: i32, at: u128, all: u128, c: u32) {
        self.rect(x, y, w, 3, EDGE);
        let n = at.min(all) * w as u128 / all.max(1);
        self.rect(x, y, n as i32, 3, c);
    }
}

fn directive(s: &Save, slot: usize) -> (String, String) {
    if slot == 6 && s.orbit_ready() {
        return (
            "RT   Launch fleet".into(),
            format!("Orbit   /   2^{} in hold", s.space.step()),
        );
    }
    if s.drones == 0 {
        if !s.ready_drone() {
            return (
                format!("Mine   {} / 16 by hand", s.pit.hand),
                "RT on Quarry to dig".into(),
            );
        }
        return (
            "Build your first drone".into(),
            format!("Drone    /    {}", s.first_cost()),
        );
    }
    if s.done() {
        return (
            format!("{} / 40 stars", s.stars),
            if s.stars < 40 {
                format!("Next star   {}", cash(s.cost(8)))
            } else {
                if s.below.core > 0 {
                    crate::below::History::core_label(s.below.core).into()
                } else {
                    format!("Orbit   /   {} keepsakes", s.space.relics.count_ones())
                }
            },
        );
    }
    let next = s.needed().unwrap_or(8);
    let title = match next {
        1 => format!("Feed Pip  {}/{}", s.meals, s.need_meals()),
        2 if s.drill == 0 && slot == 0 && s.credits >= s.cost(2) => "RB twice   >   Drill".into(),
        2 if s.drill == 0 && slot == 1 && s.credits >= s.cost(2) => "RB   >   Drill".into(),
        2 if s.drill == 0 && slot == 2 && s.credits >= s.cost(2) => "RT   Buy first drill".into(),
        2 => format!("Upgrade drill to {}", s.drill + 1),
        3 => format!("Raise price to Lv {}", s.price + 1),
        4 => "Buy a drone upgrade".into(),
        5 => format!("Ship orders  {}/{}", s.jobs, s.need_orders()),
        6 => "Mine 16 natural blocks".into(),
        7 => format!("Spend {} chips", s.chips()),
        _ => "Build next workshop".into(),
    };
    let details = match next {
        1 => format!("{} ore per meal", a(s.portion())),
        5 => format!("{} {}", a(s.job_count()), ORE[s.job_kind as usize]),
        6 => "RT on Quarry to dig".into(),
        7 => "RT on Rig to upgrade".into(),
        _ if s.credits >= s.cost(next) => format!("Ready   |   {}", cash(s.cost(next))),
        _ if s.credits.saturating_add(s.sale()) >= s.cost(next) => "Mine > LT to sell".into(),
        _ => format!("Need {} more", cash(s.cost(next) - s.credits)),
    };
    (title, details)
}
fn header(u: &mut Ui, g: &Game) {
    let s = &g.s;
    let l = 12;
    let y = 10;
    let w = 141;
    u.card(l, y, w, 65, GOLD);
    u.boxy(l + 8, y + 9, 11, 11, GOLD);
    u.rect(l + 13, y + 11, 1, 7, 0xff956431);
    u.text(l + 24, y + 8, w - 31, cash(s.credits), GOLD, 1.43, 0);
    u.icon(l + 8, y + 28, 0, MINT);
    u.fit(
        l + 22,
        y + 28,
        w - 30,
        format!("{} ore in hold", a(s.inventory())),
        LIGHT,
    );
    u.rect(l + 8, y + 40, w - 16, 1, EDGE);
    u.fit(
        l + 8,
        y + 47,
        w - 16,
        format!(
            "2^{} x 2^{} = 2^{}",
            s.drill,
            s.market_power(),
            s.exponent()
        ),
        MINT,
    );
    let x = u.w - 166;
    u.card(x, y, 154, 65, MINT);
    u.fit(
        x + 9,
        y + 8,
        136,
        format!(
            "{:02}   /   {}",
            s.tier,
            ERAS[s.tier as usize].to_uppercase()
        ),
        MINT,
    );
    u.fit(
        x + 9,
        y + 22,
        89,
        format!("Pip   {} kg", pretty(s.mass() as u64)),
        LIGHT,
    );
    if !s.done() {
        let count = s.need_meals() as i32;
        for i in 0..count {
            u.boxy(
                x + 146 - (count - i) * 8,
                y + 23,
                6,
                6,
                if i < s.meals as i32 { GOLD } else { EDGE },
            );
        }
    }
    let (goal, sub) = directive(s, g.slot);
    u.fit(x + 9, y + 37, 136, goal, LIGHT);
    u.fit(x + 9, y + 49, 136, sub, GOLD);
    if s.weather_left > 0 || s.bonus > 0 {
        let txt = if s.weather_left > 0 {
            format!(
                "{}   /   {} hit{}",
                WEATHER[s.forecast as usize],
                s.weather_left,
                if s.weather_left == 1 { "" } else { "s" }
            )
        } else {
            format!(
                "{} charged hit{}",
                s.bonus,
                if s.bonus == 1 { "" } else { "s" }
            )
        };
        u.boxy(x, 79, 154, 17, BASE);
        u.center(x + 6, 84, 142, txt, VIOLET);
    }
    if s.below.left > 0 {
        let y = if s.weather_left > 0 || s.bonus > 0 {
            100
        } else {
            79
        };
        let b = &s.below;
        u.card(x, y, 154, 43, crate::below::CORAL);
        u.fit(
            x + 8,
            y + 6,
            138,
            format!(
                "PIP  /  {}     {} hit{}",
                crate::below::MARKS[b.mark as usize],
                b.left,
                if b.left == 1 { "" } else { "s" }
            ),
            PEACH,
        );
        u.fit(x + 8, y + 18, 138, crate::below::gift(b.mark, s), LIGHT);
        u.fit(
            x + 8,
            y + 30,
            138,
            if b.mark == 0 && b.left <= 4 {
                "Sell before lock ends!".into()
            } else {
                format!("Locked to {}", ORE[b.lock as usize])
            },
            VIOLET,
        );
    }
}

fn detail(u: &mut Ui, g: &Game) {
    let slot = g.slot;
    let s = &g.s;
    let x = 12;
    let y = 81;
    let w = 155;
    let ix = x + 9;
    let width = w - 18;
    if slot == 0 {
        if s.taps == 0 && s.pit.hand == 0 && s.drones == 0 {
            u.card(x, y, w, 50, PEACH);
            u.fit(ix, y + 8, width, "PIP  /  SHOGGOTH", PEACH);
            u.fit(ix, y + 22, width, "That block grows back.", LIGHT);
            u.fit(ix, y + 34, width, "Save me a bite?", LIGHT);
        } else if s.drones == 0 {
            u.card(x, y, w, 52, GOLD);
            u.fit(ix, y + 7, width, "YOUR FIRST DRONE", GOLD);
            u.fit(
                ix,
                y + 20,
                width,
                if s.ready_drone() {
                    "RT on Drone"
                } else {
                    "Quarry   /   Dig by hand"
                },
                LIGHT,
            );
            u.bar(ix, y + 36, width, s.pit.hand as u128, 16, MINT);
        } else if s.drill == 0 && s.sold > 0 {
            u.card(x, y, w, 48, GOLD);
            u.fit(ix, y + 8, width, "FIRST DOUBLER", GOLD);
            u.fit(ix, y + 22, width, "A drill doubles each hit.", LIGHT);
            u.fit(ix, y + 33, width, "Look for the gold dot.", SOFT);
        } else if let Some((first, second)) = &g.thought {
            u.card(x, y, w, 50, PEACH);
            u.fit(ix, y + 8, width, "PIP  /  SHOGGOTH", PEACH);
            u.fit(ix, y + 22, width, first, LIGHT);
            u.fit(ix, y + 34, width, second, LIGHT);
        } else if s.orbit_ready()
            && g.beat_age > 35
            && (s.space.outcome == 0 || s.active_ticks % 190 < 105)
        {
            u.card(x, y, w, 49, GOLD);
            u.fit(
                ix,
                y + 8,
                width,
                if s.space.endings > 0 {
                    "YOU WIN?"
                } else {
                    "ORBIT  /  READY"
                },
                GOLD,
            );
            u.fit(
                ix,
                y + 21,
                width,
                format!("2^{}   /   {} saved", s.space.step(), s.space.rescues),
                LIGHT,
            );
            u.fit(ix, y + 33, width, "RT on Orbit to return", MINT);
        } else if s.below.core > 0 && g.beat_age > 35 {
            u.card(x, y, w, 48, if s.below.core == 2 { PEACH } else { MINT });
            u.fit(ix, y + 8, width, "11 / 11   BLOCK AWAKE", GOLD);
            u.fit(
                ix,
                y + 21,
                width,
                crate::below::History::core_label(s.below.core),
                LIGHT,
            );
            u.fit(ix, y + 33, width, "Other exit to switch", SOFT);
        } else if s.chips() > 0 && g.beat_age > 30 {
            u.card(x, y, w, 49, VIOLET);
            u.fit(ix, y + 8, width, "RIG   /   READY", VIOLET);
            u.fit(
                ix,
                y + 21,
                width,
                format!("{} upgrade chips", s.chips()),
                LIGHT,
            );
            u.fit(ix, y + 33, width, "LB twice to Rig", GOLD);
        } else if s.taps > 1 && g.beat_age <= 35 {
            u.card(x, y, w, 51, MINT);
            u.fit(
                ix,
                y + 8,
                width,
                if g.beat_count > 0 {
                    format!("STREAK {}   /   x{}", g.beat_count, 1 << g.last_beat)
                } else {
                    "TAP ON GREEN".into()
                },
                MINT,
            );
            u.fit(ix, y + 22, width, "Time RT for up to x4", LIGHT);
            u.rect(ix, y + 37, width, 5, EDGE);
            u.rect(ix + width * 9 / 25, y + 37, width * 11 / 25, 5, MINT);
            u.rect(
                ix + width * (g.beat_age as i32).min(25) / 25 - 1,
                y + 35,
                3,
                9,
                GOLD,
            );
        }
        return;
    }
    u.card(x, y, w, 131, if slot == 1 { PEACH } else { MINT });
    match slot {
        1 => {
            u.fit(
                ix,
                y + 9,
                width,
                if s.feeds == 0 {
                    "PIP'S KITCHEN"
                } else {
                    "PIP  /  STILL HUNGRY"
                },
                PEACH,
            );
            let k = s.wants as usize;
            u.text(
                ix,
                y + 25,
                width,
                format!("{} ore", a(s.portion())),
                LIGHT,
                1.37,
                0,
            );
            u.fit(ix, y + 43, width, "Any mix makes a meal", SOFT);
            u.bar(
                ix,
                y + 56,
                width,
                s.inventory() as u128,
                s.portion() as u128,
                MINT,
            );
            u.fit(
                ix,
                y + 67,
                width,
                format!("Craving   {}", ORE[k]),
                ORE_COLOR[k],
            );
            u.fit(
                ix,
                y + 80,
                width,
                if s.cargo[k] > 0 {
                    "Double gift ready"
                } else {
                    "Add one for a bonus"
                },
                GOLD,
            );
            u.rect(ix, y + 94, width, 1, EDGE);
            u.fit(
                ix,
                y + 102,
                width,
                format!("Favourite   {}", ORE[s.favourite()]),
                SOFT,
            );
            u.fit(
                ix,
                y + 115,
                width,
                if s.rig.auto && s.rig.route != 2 {
                    "Steward on duty".into()
                } else {
                    format!("Meals   {}    Likes   {}", s.feeds, s.bonds)
                },
                LIGHT,
            );
        }
        2..=4 => {
            let rank = if slot == 3 {
                s.market_power()
            } else {
                s.rank(slot)
            };
            let cap = s.cap(slot) + if slot == 3 { s.stars } else { 0 };
            let limit = rank >= cap;
            let title = ["DOUBLING DRILL", "MARKET RATE", "RELAY DRONE"][slot - 2];
            u.fit(ix, y + 9, width, title, MINT);
            u.text(
                ix,
                y + 24,
                width,
                format!("Level {rank} / {cap}"),
                LIGHT,
                1.30,
                0,
            );
            let mut stat = String::new();
            let summary = if slot == 4 {
                if rank == 0 {
                    stat = "Strip mine the quarry".into();
                    format!("Up to {} blocks per trip", s.pit.hold())
                } else {
                    stat = format!("{} dug   /   {} trips", a(s.pit.cut as u64), a(s.work));
                    if limit {
                        if s.pit.paused {
                            "RT   Resume crew".into()
                        } else {
                            "RT   Watch the fleet".into()
                        }
                    } else {
                        format!("{}   >   {} drones", rank, rank + 1)
                    }
                }
            } else {
                let kind = if slot == 2 { "ore / hit" } else { "cr / ore" };
                stat.push_str(&format!("{} {kind}", pretty(1u64 << rank)));
                if limit {
                    format!("2^{rank} = {}", pretty(1u64 << rank))
                } else {
                    format!("2^{rank}  ->  2^{} = {}", rank + 1, pretty(2u64 << rank))
                }
            };
            u.fit(ix, y + 43, width, stat, LIGHT);
            u.fit(ix, y + 57, width, summary, MINT);
            u.rect(ix, y + 73, width, 1, EDGE);
            if slot == 4 && s.drones == 0 {
                u.fit(
                    ix,
                    y + 84,
                    width,
                    format!("{} / 16 by hand", s.pit.hand.min(16)),
                    GOLD,
                );
                u.bar(ix, y + 98, width, s.pit.hand as u128, 16, GOLD);
                u.fit(
                    ix,
                    y + 110,
                    width,
                    if !s.ready_drone() {
                        "Dig at the quarry".into()
                    } else if s.credits.saturating_add(s.sale()) < s.cost(4) {
                        format!("Short   {}", cash(s.cost(4) - s.credits - s.sale()))
                    } else {
                        "Ready   /   22 credits".into()
                    },
                    LIGHT,
                );
            } else if limit {
                u.fit(ix, y + 85, width, "Fully upgraded", GOLD);
                u.fit(
                    ix,
                    y + 102,
                    width,
                    if s.done() {
                        "Pip approves."
                    } else {
                        "Build to raise the cap"
                    },
                    SOFT,
                );
            } else {
                let cost = s.cost(slot);
                u.text(ix, y + 83, width, cash(cost), GOLD, 1.26, 0);
                u.bar(ix, y + 101, width, s.credits, cost, GOLD);
                let ready = s.credits >= cost;
                u.fit(
                    ix,
                    y + 111,
                    width,
                    if ready {
                        "Ready to buy".into()
                    } else {
                        format!("{} to go", cash(cost - s.credits))
                    },
                    if ready { MINT } else { SOFT },
                );
            }
        }
        5 => {
            u.fit(ix, y + 9, width, "FREIGHT DOCK", MINT);
            if s.tier == 0 {
                u.fit(ix, y + 31, width, "Opens with Copper mill", LIGHT);
                u.fit(ix, y + 46, width, "Orders pay a premium.", SOFT);
                return;
            }
            let kind = s.job_kind as usize;
            u.text(
                ix,
                y + 25,
                width,
                format!("{} {}", a(s.job_count()), ORE[kind]),
                ORE_COLOR[kind],
                1.3,
                0,
            );
            u.fit(
                ix,
                y + 43,
                width,
                format!("Pays {}", cash(s.job_reward())),
                GOLD,
            );
            u.bar(
                ix,
                y + 57,
                width,
                s.cargo[kind] as u128,
                s.job_count() as u128,
                MINT,
            );
            for k in 0..4 {
                u.fit(ix, y + 69 + k as i32 * 13, 82, ORE[k], ORE_COLOR[k]);
                u.end(
                    ix + 82,
                    y + 69 + k as i32 * 13,
                    width - 82,
                    a(s.cargo[k]),
                    LIGHT,
                );
            }
        }
        6 => {
            if s.surveying {
                u.fit(ix, y + 9, width, "BEACON", GOLD);
                u.fit(
                    ix,
                    y + 28,
                    width,
                    format!("Go to {}", PAD_NAMES[s.beacon as usize]),
                    LIGHT,
                );
                u.fit(ix, y + 48, width, "Or hold RT to scout", MINT);
                u.bar(
                    ix,
                    y + 64,
                    width,
                    g.scout as u128,
                    s.scout_time() as u128,
                    GOLD,
                );
            } else if s.orbit_ready() {
                let v = &s.space;
                u.fit(ix, y + 9, width, "ORBIT", VIOLET);
                let z = v.layer as usize + usize::from(v.complete() && !v.last());
                u.text(ix, y + 26, width, crate::worlds::NAMES[z], LIGHT, 1.27, 0);
                u.fit(
                    ix,
                    y + 45,
                    width,
                    format!("{} of 90 doublings", v.step()),
                    GOLD,
                );
                u.bar(ix, y + 57, width, v.step() as u128, 90, GOLD);
                u.fit(
                    ix,
                    y + 72,
                    width,
                    format!("{} keepsakes", v.relics.count_ones()),
                    MINT,
                );
                u.fit(ix, y + 92, width, "Same drones, bigger sky.", LIGHT);
                u.fit(ix, y + 108, width, "LT   Return to quarry", SOFT);
            } else {
                u.fit(ix, y + 9, width, "QUARRY", GOLD);
                u.text(
                    ix,
                    y + 27,
                    width,
                    format!("{} by hand", a(s.pit.hand as u64)),
                    LIGHT,
                    1.32,
                    0,
                );
                u.fit(
                    ix,
                    y + 48,
                    width,
                    format!("{} by drone", a(s.pit.cut as u64)),
                    MINT,
                );
                u.fit(
                    ix,
                    y + 64,
                    width,
                    format!("{} of 8 gold", s.pit.gems),
                    PEACH,
                );
                u.fit(ix, y + 90, width, "RT   Take your pick", LIGHT);
                u.fit(
                    ix,
                    y + 108,
                    width,
                    format!("Orbit opens at tier {}", s.space.tier()),
                    VIOLET,
                );
            }
        }
        7 => {
            u.fit(ix, y + 9, width, "RIG   /   CHIP SHOP", VIOLET);
            u.text(
                ix,
                y + 25,
                width,
                format!("{} chips", s.chips()),
                GOLD,
                1.3,
                0,
            );
            u.fit(ix, y + 44, width, "Earn on each doubling", SOFT);
            let hand = s.pit.hand.saturating_add(1).max(4).next_power_of_two();
            let next = s
                .work
                .saturating_add(1)
                .checked_next_power_of_two()
                .unwrap_or(u64::MAX);
            u.fit(
                ix,
                y + 60,
                width,
                format!("Pick   {} / {hand}", s.pit.hand),
                LIGHT,
            );
            u.fit(
                ix,
                y + 73,
                width,
                format!("Fleet   {} / {next} trips", a(s.work)),
                LIGHT,
            );
            u.rect(ix, y + 90, width, 1, EDGE);
            u.fit(ix, y + 101, width, "RT   Fit upgrades", MINT);
            u.fit(ix, y + 114, width, "LT   Field notes", SOFT);
        }
        _ if s.done() => {
            u.fit(ix, y + 9, width, "EVENT HORIZON", VIOLET);
            u.text(ix, y + 28, width, "Pip is home", LIGHT, 1.4, 0);
            u.fit(ix, y + 47, width, "Stars double sale prices.", SOFT);
            u.fit(ix, y + 69, width, format!("Stars   {} / 40", s.stars), MINT);
            if s.stars < 40 {
                u.fit(
                    ix,
                    y + 86,
                    width,
                    format!("Next   {}", cash(s.cost(8))),
                    GOLD,
                );
                u.bar(ix, y + 105, width, s.credits, s.cost(8), GOLD);
            }
        }
        _ => {
            u.fit(
                ix,
                y + 8,
                width,
                format!("BUILD   {}", ERAS[s.tier as usize + 1]),
                MINT,
            );
            let list = [
                ("Meals", s.meals, s.need_meals()),
                ("Drill", s.drill as u16, s.cap(2) as u16),
                ("Price", s.price as u16, s.cap(3) as u16),
                ("Drone", s.drones as u16, s.cap(4) as u16),
                (
                    "Pick",
                    if s.drones > 0 {
                        16
                    } else {
                        s.pit.hand.min(16) as u16
                    },
                    16,
                ),
            ];
            for (i, (label, n, max)) in list.iter().enumerate() {
                let cy = y + 24 + i as i32 * 11;
                let c = if n >= max { MINT } else { LIGHT };
                u.rect(ix, cy + 2, 4, 4, if n >= max { MINT } else { EDGE });
                u.label(ix + 9, cy, *label, c);
                u.end(
                    ix + 73,
                    cy,
                    width - 73,
                    if *max == 0 {
                        "--".into()
                    } else {
                        format!("{} / {}", n.min(max), max)
                    },
                    c,
                );
            }
            u.fit(
                ix,
                y + 87,
                width,
                format!("Rig   /   {} chips", s.chips()),
                VIOLET,
            );
            u.fit(
                ix,
                y + 105,
                width,
                format!("Cost   {}", cash(s.cost(8))),
                GOLD,
            );
            u.bar(ix, y + 119, width, s.credits, s.cost(8), GOLD);
        }
    }
}
fn commands(g: &Game) -> (String, String) {
    let s = &g.s;
    let action = match g.slot {
        0 if g.tools.live && !g.faces_core() && !g.joy.catchable() => "RT   Enter quarry".into(),
        0 => format!("Hold RT   {}  +{}", ORE[s.ore as usize], a(s.next_yield())),
        1 => "RT   Feed Pip".into(),
        4 if !s.ready_drone() => "Dig 16 blocks first".into(),
        4 if s.drones == 0 => format!("RT   {}", s.first_cost()),
        4 if s.drones >= s.cap(4) && s.pit.paused => "RT   Resume crew".into(),
        4 if s.drones >= s.cap(4) => "RT   Watch the fleet".into(),
        2..=4 if s.rank(g.slot) >= s.cap(g.slot) => "Tier limit reached".into(),
        2..=4 => format!("RT   Buy for {}", cash(s.cost(g.slot))),
        5 if s.tier == 0 => "Opens at tier 1".into(),
        5 => "RT   Ship order".into(),
        6 if s.surveying => "Hold RT   Scout".into(),
        6 if s.orbit_ready() => "RT   Fly to orbit".into(),
        6 => "RT   Go to quarry".into(),
        7 => "RT   Fit upgrades".into(),
        _ if s.done() && (s.credits < s.cost(8) || s.stars >= 40) => "RT   Your journey".into(),
        _ if s.done() => "RT   Buy a star".into(),
        _ => {
            if let Some(id) = s.needed() {
                format!("RT   Go to {}", SLOTS[id])
            } else if s.fork().is_some() && s.credits >= s.cost(8) {
                "RT   Pick an invention".into()
            } else {
                format!("RT   Build for {}", cash(s.cost(8)))
            }
        }
    };
    let back = if g.slot == 7 {
        "LT   Field notes".into()
    } else if g.slot == 6 && s.surveying {
        "LT   Cancel".into()
    } else if g.slot == 6 && s.orbit_ready() {
        "LT   Quarry".into()
    } else if g.slot == 4 && s.machines() > 0 {
        "LT   Watch fleet".into()
    } else if g.slot == 0 && s.inventory() == 0 {
        "LT   Enter quarry".into()
    } else if g.slot == 0 {
        format!("LT   Sell {}", cash(s.sale()))
    } else {
        "LT   Back to Mine".into()
    };
    (action, back)
}
fn tools(u: &mut Ui, g: &Game) {
    let s = &g.s;
    let y = u.h - 40;
    let start = (u.w - 440) / 2;
    let glow = if g.slot == 1 { PEACH } else { MINT };
    let guide = s.needed().unwrap_or(8);
    u.boxy(start - 6, y - 25, 452, 56, BASE);
    let (a, b) = commands(g);
    u.text(start + 3, y - 18, 159, a, glow, 1.07, 0);
    u.center(start + 162, y - 18, 110, "LB / RB   Select", SOFT);
    u.text(start + 273, y - 18, 162, b, GOLD, 1.07, 2);
    for (i, name) in SLOTS.iter().enumerate() {
        let x = start + i as i32 * 49;
        let chosen = i == g.slot;
        let locked = (i == 5 && s.tier == 0) || (i == 4 && !s.ready_drone());
        let c = if chosen {
            DARK
        } else if locked {
            0xff8794aa
        } else {
            LIGHT
        };
        u.boxy(x, y - 2, 47, 28, if chosen { glow } else { PANEL });
        u.icon(
            x + 19,
            y + 2,
            i,
            if chosen {
                DARK
            } else if locked {
                0xff8896ae
            } else {
                SOFT
            },
        );
        let label = if i == 6 && s.orbit_ready() {
            "Orbit"
        } else if i == 6 && s.surveying {
            "Beacon"
        } else {
            *name
        };
        u.center(x + 1, y + 13, 45, label, c);
        if i == guide && !s.done() && s.taps > 0 {
            u.boxy(x + 36, y + 1, 5, 5, if chosen { DARK } else { GOLD });
        }
        if i == 7 && s.chips() > 0 || i == 6 && s.orbit_ready() {
            u.boxy(x + 6, y + 1, 5, 5, if chosen { DARK } else { VIOLET });
        }
    }
}
fn notice(u: &mut Ui, g: &Game) {
    let h = u.h;
    let mid = u.w / 2;
    if g.store_error {
        u.boxy(mid - 76, 9, 152, 18, 0xff962c41);
        u.center(mid - 71, 14, 142, "Save error - retrying", LIGHT);
    } else if g.s.drones > 0 && g.growth == 0 {
        let (line, c) = if g.tools.payout > 0 {
            (
                format!("Trip {}    +1 rig chip", a(g.tools.earned_on)),
                GOLD,
            )
        } else if g.tools.landed > 0 {
            (
                format!("#{}   {}", g.tools.last + 1, g.tools.delivery),
                MINT,
            )
        } else if g.s.pit.paused {
            ("Recalled   /   LT on Drone".into(), GOLD)
        } else if g.s.rig.surge > 0 {
            (
                format!("Crew x2   /   {} trips left", g.s.rig.surge),
                VIOLET,
            )
        } else {
            (String::new(), SOFT)
        };
        if !line.is_empty() {
            u.boxy(mid - 80, 10, 152, 19, BASE);
            u.icon(mid - 75, 16, 4, c);
            u.center(mid - 63, 16, 129, line, c);
        }
    }
    let w = 154;
    let x = u.w - 166;
    let mut y = 79;
    if g.s.weather_left > 0 || g.s.bonus > 0 {
        y += 21;
    }
    if g.s.below.left > 0 {
        y += 47;
    }
    if crate::below::levy(g.s.below.hunger) > 0 {
        u.boxy(x, y, w, 17, BASE);
        u.center(
            x + 4,
            y + 5,
            w - 8,
            crate::below::cost_text(g.s.below.hunger),
            if g.stolen > 4 { GOLD } else { PEACH },
        );
        y += 21;
    }
    if g.joy.catchable() && !g.store_error {
        u.card(x, y, w, 23, PEACH);
        u.icon(x + 7, y + 6, 1, crate::below::CORAL);
        let prize = if let Some(amount) = g.heart_sale() {
            cash(amount)
        } else {
            format!("{} hits", g.joy.prize)
        };
        u.center(
            x + 17,
            y + 6,
            w - 23,
            format!(
                "{}  +{}",
                if g.slot == 0 {
                    "RT   Catch"
                } else if matches!(g.slot, 4 | 7) || g.slot == 6 && g.s.orbit_ready() {
                    "Mine > RT"
                } else {
                    "LT then RT"
                },
                prize
            ),
            LIGHT,
        );
        u.bar(
            x + 6,
            y + 17,
            w - 12,
            g.joy.left as u128,
            g.joy.duration as u128,
            PEACH,
        );
    }
    if g.note_left > 0 {
        let w = if g.slot > 0 { u.w - 191 } else { 266 };
        let x = if g.slot > 0 { 176 } else { mid - w / 2 };
        let y = h - 107;
        let mark = if g.growth > 0 { GOLD } else { MINT };
        u.card(x, y, w, 37, mark);
        u.text(x + 7, y + 6, w - 14, &g.note, mark, 1.19, 1);
        u.center(x + 6, y + 22, w - 12, &g.caption, LIGHT);
    } else if g.slot == 0 && g.s.taps > 0 {
        let s = &g.s;
        let txt = if s.surveying {
            format!(
                "{} beacon   /   follow the gold trail",
                PAD_NAMES[s.beacon as usize]
            )
        } else if g.mine_flash > 0 {
            format!(
                "+{} ore   /   {} per unit",
                a(g.last_yield),
                cash(s.manual_price())
            )
        } else if s.drones > 0 && s.rig.surge == 0 && s.active_ticks % 360 < 115 {
            if s.pit.paused {
                "Drone > LT   /   RT to release crew".into()
            } else {
                "Hand mine a vein to double drone yields".into()
            }
        } else if s.drones > 0 && s.active_ticks % 200 < 100 {
            format!(
                "{} blocks cut   /   Drone > LT to watch",
                a(s.pit.cut as u64)
            )
        } else {
            "Turn around   /   RT to enter quarry".into()
        };
        let w = (u.ctx.text_width(&txt) as i32 + 18).clamp(115, 245);
        u.boxy(mid - w / 2, h - 88, w, 17, BASE);
        u.center(mid - w / 2 + 4, h - 83, w - 8, txt, LIGHT);
    }
}
fn panel(u: &mut Ui, title: &str, sub: &str) -> (i32, i32, i32) {
    let w = 358;
    let x = (u.w - w) / 2;
    let y = (u.h - 192) / 2;
    u.rect(0, 0, u.w, u.h, 0x77070e1b);
    u.card(x, y, w, 192, MINT);
    u.text(x + 16, y + 14, w - 32, title, MINT, 1.4, 0);
    u.fit(x + 16, y + 34, w - 32, sub, SOFT);
    u.rect(x + 16, y + 50, w - 32, 1, EDGE);
    (x, y, w)
}
fn modal(u: &mut Ui, g: &Game) {
    let s = &g.s;
    match g.scene {
        Scene::Rig { choice, .. } => rig_panel(u, g, choice),
        Scene::Fork {
            choice,
            recommended,
            ..
        } => {
            let Some(index) = s.fork() else {
                return;
            };
            let fork = &FORKS[index];
            let (x, y, w) = panel(
                u,
                "Pip's workshop",
                &format!(
                    "PICK ONE   /   {}   /   BOTH COST {}",
                    ERAS[(s.tier + 1) as usize].to_uppercase(),
                    cash(s.cost(8))
                ),
            );
            u.text(x + 15, y + 61, w - 30, fork.question, LIGHT, 1.14, 1);
            for (i, (name, line1, line2)) in fork.options.iter().enumerate() {
                let bx = x + 13 + i as i32 * 169;
                let c = if choice == i { DARK } else { LIGHT };
                u.boxy(bx, y + 84, 162, 63, if choice == i { MINT } else { EDGE });
                u.text(bx + 5, y + 94, 152, *name, c, 1.28, 1);
                u.center(bx + 5, y + 114, 152, *line1, c);
                u.center(bx + 5, y + 126, 152, *line2, c);
            }
            u.center(
                x + 9,
                y + 155,
                w - 18,
                format!(
                    "Pip likes {}. Your pick is permanent.",
                    fork.options[recommended].0
                ),
                GOLD,
            );
            u.center(
                x + 9,
                y + 173,
                w - 18,
                "LB / RB   Choose       RT   Buy & build       LT   Back",
                SOFT,
            );
        }
        Scene::Lesson { choice, wrong, .. } => {
            let q = s.lesson();
            let (x, y, w) = panel(
                u,
                q.title,
                &format!(
                    "POWER LAB    /    {}    /    CIRCUIT {} OF 2",
                    ERAS[s.tier as usize].to_uppercase(),
                    s.lessons + 1
                ),
            );
            u.text(x + 16, y + 62, w - 32, q.prompt, LIGHT, 1.23, 1);
            u.center(x + 13, y + 82, w - 26, q.rule, GOLD);
            for (i, line) in q.options.iter().enumerate() {
                let bx = x + 16 + 110 * i as i32;
                u.boxy(bx, y + 102, 105, 32, if i == choice { MINT } else { EDGE });
                u.text(
                    bx + 4,
                    y + 113,
                    97,
                    *line,
                    if i == choice { DARK } else { LIGHT },
                    1.20,
                    1,
                );
            }
            let clue = if wrong || s.misses > 0 || s.insight > 0 {
                q.example
            } else {
                "Pip: Experiment. Wrong turns are free."
            };
            u.center(
                x + 14,
                y + 145,
                w - 28,
                clue,
                if wrong { PEACH } else { VIOLET },
            );
            u.rect(x + 14, y + 163, w - 28, 1, EDGE);
            u.center(
                x + 14,
                y + 173,
                w - 28,
                "LB / RB   Choose      RT   Set      LT   Back",
                SOFT,
            );
        }
        Scene::Result { index } => {
            let q = &LESSONS[index];
            let (x, y, w) = panel(u, "Circuit online", &g.note);
            u.text(x + 12, y + 66, w - 24, q.options[q.correct], GOLD, 1.94, 1);
            u.text(x + 12, y + 102, w - 24, q.example, LIGHT, 1.13, 1);
            u.center(
                x + 12,
                y + 127,
                w - 24,
                if s.lessons == 2 {
                    "Both circuits are ready for the next workshop."
                } else {
                    "One more circuit for this workshop."
                },
                MINT,
            );
            u.center(
                x + 12,
                y + 168,
                w - 24,
                if s.lessons == 2 {
                    "RT   View build plan     LT   Back"
                } else {
                    "RT   Next circuit     LT   Back"
                },
                SOFT,
            );
        }
        Scene::Lab { power, base, .. } => {
            let (x, y, w) = panel(
                u,
                "Growth lab",
                "Start at 1. Compare adding a fixed amount to multiplying each round.",
            );
            let total = base.pow(power as u32);
            let linear = 1 + (base - 1) * power as u64;
            let left = x + 17;
            let floor = y + 141;
            u.rect(left, floor, 177, 1, EDGE);
            for n in 0..=power {
                let col = left + n as i32 * 14;
                let repeated = base.pow(n as u32);
                let added = 1 + (base - 1) * n as u64;
                let height = |v: u64| ((v * 76 / total) as i32).max(1);
                let linear_h = height(added);
                let power_h = height(repeated);
                u.rect(col, floor - linear_h, 5, linear_h, GOLD);
                u.rect(col + 5, floor - power_h, 5, power_h, MINT);
                if n % 3 == 0 || n == power {
                    u.center(col - 1, floor + 4, 12, n.to_string(), SOFT);
                }
            }
            u.fit(x + 210, y + 64, 130, format!("{} rounds", power), LIGHT);
            u.fit(x + 210, y + 82, 130, format!("Multiply by {base}"), MINT);
            u.text(
                x + 210,
                y + 95,
                130,
                format!("{base}^{power} = {}", pretty(total)),
                MINT,
                1.26,
                0,
            );
            u.fit(
                x + 210,
                y + 119,
                130,
                format!("Add {} each time", base - 1),
                GOLD,
            );
            u.text(
                x + 210,
                y + 132,
                130,
                format!("1 + {} x {power} = {linear}", base - 1),
                GOLD,
                1.10,
                0,
            );
            u.center(
                x + 12,
                y + 171,
                w - 24,
                "LB / RB   Rounds     RT   Change base     LT   Back",
                SOFT,
            );
        }
        Scene::Log { page, .. } => {
            let (x, y, w) = panel(
                u,
                [
                    "Your journey",
                    "Engineering notes",
                    "Pip's field notes",
                    "Your inventions",
                    "Reading big numbers",
                    "Below the smile",
                ][page],
                "SINGULARITY WORKS    /    FIELD GUIDE",
            );
            let likely = (0..4).max_by_key(|&i| s.gifts[i]).unwrap();
            let lines = match page {
                5 => [
                    format!(
                        "{} dives   /   {} clean runs",
                        s.below.dives, s.below.perfect
                    ),
                    format!(
                        "Record   2^{} base hits    /    {} steals",
                        s.below.best, s.below.pulls
                    ),
                    format!(
                        "{} gifts to Pip   /   Hunger {} of 6",
                        s.below.given, s.below.hunger
                    ),
                    format!(
                        "Best streak   {}   /   Drone loads eaten   {}",
                        s.below.beat, s.below.swallowed
                    ),
                    if s.below.core > 0 {
                        crate::below::History::core_label(s.below.core).into()
                    } else {
                        format!(
                            "{} of 11 recordings. Finish to change the block.",
                            s.below.depth.count_ones()
                        )
                    },
                ],
                4 => std::array::from_fn(|i| {
                    if i == 0 {
                        return format!("{} on hand. Each step is x1,000.", cash(s.credits));
                    }
                    let lookup = |n: usize| format!("1{} = 10^{}", SCALE_NAMES[n], 3 * n);
                    let n = i * 3 - 2;
                    format!("{}     {}     {}", lookup(n), lookup(n + 1), lookup(n + 2))
                }),
                3 => std::array::from_fn(|i| match s.choices[i] {
                    0 => format!("Tier {}    /    Undiscovered", i * 2 + 2),
                    n => {
                        let (title, a, b) = FORKS[i].options[n as usize - 1];
                        format!("{title}   /   {a} {b}")
                    }
                }),
                0 => [
                    format!(
                        "{}    /    {} kg",
                        ERAS[s.tier as usize],
                        pretty(s.mass() as u64)
                    ),
                    format!("{} earned   /   {} ore sold", cash(s.lifetime), a(s.sold)),
                    format!("{} strikes   /   {} drone cycles", s.taps, s.work),
                    format!("{} orders   /   {} surveys", s.shipments, s.scans),
                    format!(
                        "{} hand cuts    /    {} blocks by drone",
                        a(s.pit.hand as u64),
                        a(s.pit.cut as u64)
                    ),
                ],
                1 => [
                    format!("Drill   2^{} = {} ore", s.drill, pretty(s.scoop())),
                    format!(
                        "Market   2^{} = {} cr",
                        s.market_power(),
                        pretty(s.price_one())
                    ),
                    format!(
                        "Together   2^({} + {}) = 2^{}",
                        s.drill,
                        s.market_power(),
                        s.exponent()
                    ),
                    format!("That is {} cr per base strike.", pretty(s.unit())),
                    if s.stars == 40 {
                        "All 40 stars are shining. You filled the sky.".into()
                    } else {
                        UNLOCKS[s.tier as usize].to_string()
                    },
                ],
                _ => [
                    format!("{} meals   /   {} matched cravings", s.feeds, s.bonds),
                    format!(
                        "Favourite   {}     /     Wants   {}",
                        ORE[s.favourite()],
                        ORE[s.wants as usize]
                    ),
                    if s.feeds == 0 {
                        "No gifts yet. Try feeding Pip.".into()
                    } else {
                        format!("Most common gift   {}", GIFTS[likely])
                    },
                    "Pip doubles in mass at each tier.".into(),
                    "Every three tiers, Pip is twice as tall.".into(),
                ],
            };
            for (i, line) in lines.iter().enumerate() {
                u.text(
                    x + 16,
                    y + 63 + 18 * i as i32,
                    w - 32,
                    line,
                    if i == 0 { GOLD } else { LIGHT },
                    1.12,
                    0,
                );
            }
            u.center(
                x + 12,
                y + 169,
                w - 24,
                format!(
                    "LB / RB   Page {} of {GUIDE_PAGES}      RT   {}      LT   Back",
                    page + 1,
                    if page == 1 {
                        "Growth lab"
                    } else if page == 3 && s.tier >= 2 {
                        "Survey"
                    } else if page == 4 && s.lessons < 2 && !s.done() {
                        "Puzzle"
                    } else if page == 5 {
                        "Records"
                    } else {
                        "Mine"
                    }
                ),
                SOFT,
            );
        }
        Scene::Record { depth, .. } => {
            let b = &s.below;
            let (x, y, w) = panel(
                u,
                crate::below::NAMES[depth],
                "LIFT RECORDER    /    BELOW THE SMILE",
            );
            for k in 0..11 {
                let hue = if b.depth & (1 << k) == 0 {
                    EDGE
                } else if b.seals & (1 << k) != 0 {
                    crate::below::CORAL
                } else {
                    MINT
                };
                u.boxy(x + 21 + k * 29, y + 66, 22, 9, hue);
                if k as usize == depth {
                    u.rect(x + 21 + k * 29, y + 79, 22, 2, GOLD);
                }
            }
            let known = b.depth & (1 << depth) != 0;
            u.center(
                x + 12,
                y + 92,
                w - 24,
                format!(
                    "RECORDING {:02}   /   {}",
                    depth + 1,
                    if !known {
                        "MISSING"
                    } else if b.seals & (1 << depth) != 0 {
                        "PIP"
                    } else {
                        "FORGE"
                    }
                ),
                GOLD,
            );
            u.text(
                x + 14,
                y + 116,
                w - 28,
                if known {
                    crate::below::TAPE[depth]
                } else {
                    "Ride the lift and return with a charge."
                },
                LIGHT,
                1.23,
                1,
            );
            if b.core > 0 {
                u.center(
                    x + 12,
                    y + 144,
                    w - 24,
                    "Take the other exit to switch cores.",
                    MINT,
                );
            }
            u.center(
                x + 12,
                y + 169,
                w - 24,
                if s.feeds > 0 {
                    "LB / RB   Recording      RT   Enter lift      LT   Back"
                } else {
                    "LB / RB   Recording      Feed Pip to enter      LT   Back"
                },
                SOFT,
            );
        }
        Scene::Normal => {}
    }
}
pub fn draw(g: &Game, ctx: &mut dyn DrawContext) {
    let mut u = Ui::new(ctx);
    if g.s.space.away {
        orbit_hud::display(&mut u, g);
    } else if let Some(r) = &g.s.below.trip {
        lift(&mut u, g, r);
    } else if g.scene == Scene::Normal {
        if g.s.pit.away == 2 {
            watch_panel(&mut u, g);
            u.finish();
            return;
        } else if g.s.pit.away > 0 {
            quarry_panel(&mut u, g);
            u.finish();
            return;
        }
        header(&mut u, g);
        detail(&mut u, g);
        notice(&mut u, g);
        tools(&mut u, g);
    } else {
        modal(&mut u, g);
    }
    u.finish();
}
pub fn error(ctx: &mut dyn DrawContext, why: &str) {
    let mut u = Ui::new(ctx);
    let (x, y, w) = panel(&mut u, "Workshop paused", "The save is protected");
    u.center(x + 12, y + 78, w - 24, why, PEACH);
    u.center(
        x + 12,
        y + 115,
        w - 24,
        "Close the world and restore a known good checkpoint.",
        LIGHT,
    );
    u.finish();
}

fn lift(u: &mut Ui, g: &Game, r: &crate::below::Trip) {
    use crate::below::{AMBER, CORAL, ICE, IRIS, LANE, MARKS, NAMES, rows, score};
    let s = &g.s;
    let mid = u.w / 2;
    let h = u.h;
    let done = r.end(s);
    let danger = !done && r.wave(s);
    let open = r.safe();
    let glow = if open { ICE } else { IRIS };
    let n = rows(s.tier);
    u.card(12, 10, 150, 51, IRIS);
    u.fit(
        20,
        17,
        134,
        format!(
            "{:02}   /   {}",
            s.below.next_depth(s.tier),
            NAMES[s.below.next_depth(s.tier) as usize].to_uppercase()
        ),
        IRIS,
    );
    u.fit(
        20,
        31,
        134,
        if done {
            "Two ways out".into()
        } else {
            format!("Gate  {} / {}", r.row + 1, n)
        },
        LIGHT,
    );
    for k in 0..n as i32 {
        let step = 134 / n as i32;
        u.boxy(
            20 + k * step,
            46,
            step - 3,
            6,
            if k < r.row as i32 {
                MINT
            } else if k == r.row as i32 {
                GOLD
            } else {
                EDGE
            },
        );
    }
    let x = u.w - 161;
    u.card(x, 10, 149, 51, AMBER);
    u.fit(x + 8, 17, 132, "CHARGE", GOLD);
    u.text(
        x + 8,
        29,
        133,
        format!(
            "2^{} = {} {}",
            r.power,
            1 << r.power,
            if r.power == 0 { "spark" } else { "sparks" }
        ),
        LIGHT,
        1.22,
        0,
    );
    u.fit(
        x + 8,
        44,
        133,
        format!("Worth {}", cash(score(s, r.power))),
        MINT,
    );
    if g.store_error {
        u.card(mid - 79, 10, 158, 19, CORAL);
        u.center(mid - 75, 16, 150, "Save error - retrying", LIGHT);
    }
    if done {
        // Both terms stay on the screen. The outlet underfoot brightens.
        let chosen = r.outlet(g.pos);
        let width = 186;
        for side in 0..2 {
            let x = if side == 0 { 12 } else { u.w - 12 - width };
            let core = s.below.unlocks_core(s.tier);
            let height = if core { 101 } else { 86 };
            let y = h - 40 - height;
            let col = if side == 0 { ICE } else { CORAL };
            let active = chosen == Some(side);
            u.card(x, y, width, height, col);
            u.fit(
                x + 9,
                y + 8,
                width - 18,
                if side == 0 {
                    "LEFT   /   THE FORGE"
                } else {
                    "RIGHT   /   FEED PIP"
                },
                col,
            );
            u.text(
                x + 9,
                y + 22,
                width - 18,
                format!("+{}", cash(score(s, r.power + side))),
                GOLD,
                1.22,
                0,
            );
            if side == 0 {
                u.fit(
                    x + 9,
                    y + 39,
                    width - 18,
                    match (6 + s.tier as u16).min(60 - s.bonus.min(60)) {
                        0 => "Drill full. Get order ore".into(),
                        1 => "+1 charged hit & order ore".into(),
                        n => format!("+{n} charged hits & order ore"),
                    },
                    LIGHT,
                );
                u.fit(
                    x + 9,
                    y + 53,
                    width - 18,
                    "Clear Pip's lock. Hunger -1",
                    SOFT,
                );
            } else {
                u.fit(
                    x + 9,
                    y + 39,
                    width - 18,
                    format!(
                        "{}   /   {}",
                        MARKS[r.offer as usize],
                        crate::below::gift(r.offer, s)
                    ),
                    LIGHT,
                );
                u.fit(
                    x + 9,
                    y + 53,
                    width - 18,
                    format!("{} only for 16 hits. Hunger +2", ORE[r.flavour as usize]),
                    SOFT,
                );
            }
            let hunger = if side == 1 {
                (s.below.hunger + 2).min(6)
            } else {
                s.below.hunger.saturating_sub(1)
            };
            u.fit(
                x + 9,
                y + 66,
                width - 18,
                format!("{hunger}/6   {}", crate::below::cost_text(hunger)),
                if hunger >= 4 { PEACH } else { SOFT },
            );
            if core {
                u.fit(
                    x + 9,
                    y + 81,
                    width - 18,
                    crate::below::History::core_label(side + 1),
                    col,
                );
            }
            if active {
                u.rect(x + 4, y + height - 4, width - 8, 3, col);
            }
        }
        let instruction = match chosen {
            Some(0) => "RT   Send power to the forge",
            Some(_) => "RT   Give it to Pip",
            None => "Walk into the left or right ring",
        };
        u.card(
            mid - 162,
            h - 33,
            324,
            23,
            if chosen == Some(1) { CORAL } else { ICE },
        );
        u.center(
            mid - 156,
            h - 26,
            312,
            format!("{instruction}     /     LT   Leave empty"),
            LIGHT,
        );
    } else {
        let y = h - 62;
        let active = crate::below::lane(g.pos[0]) as usize;
        let factor = if r.extra >= 3 || r.power + 1 >= crate::below::MAX_POWER {
            2
        } else {
            4
        };
        let step = 132;
        let start = mid - step * 3 / 2;
        for k in 0..3 {
            let x = start + k * step;
            let (color, line) = if k as u8 == r.gold() {
                (
                    GOLD,
                    if r.power == crate::below::MAX_POWER {
                        "Amber   Full".into()
                    } else {
                        "Amber   x2".into()
                    },
                )
            } else if k as u8 == r.aim {
                if r.power == crate::below::MAX_POWER {
                    (glow, "Full".into())
                } else if open {
                    let left = r.shield.max(r.blink_left()) as f32 / 20.;
                    (glow, format!("Steal x{factor}   {left:.1}s"))
                } else if r.refresh > 0 {
                    (PEACH, "Wait for pulse".into())
                } else {
                    (glow, format!("Eye   RT for x{factor}"))
                }
            } else {
                (EDGE, "Closed".into())
            };
            u.boxy(x + 1, y, step - 3, 27, BASE);
            u.rect(x + 5, y, step - 11, 2, color);
            u.center(
                x + 4,
                y + 9,
                step - 9,
                line,
                if color == EDGE { SOFT } else { color },
            );
            if active == k as usize {
                u.rect(x + step / 2 - 9, y + 22, 18, 3, LIGHT);
            }
        }
        let (left, c) = if r.shield > 0 {
            (format!("Pulse   {:.1}s", r.shield as f32 / 20.), MINT)
        } else if r.refresh > 0 {
            (format!("Recharge   {:.1}s", r.refresh as f32 / 20.), SOFT)
        } else {
            ("RT   Pulse".into(), ICE)
        };
        u.card(start + 1, h - 32, step * 3 - 3, 22, c);
        u.fit(start + 10, h - 25, 98, left, c);
        u.center(
            mid - 88,
            h - 25,
            176,
            "Left stick   Walk into a light",
            LIGHT,
        );
        u.end(mid + 90, h - 25, 97, "LT   Return", GOLD);
        if r.shield > 0 {
            u.bar(start + 10, h - 15, 81, r.shield as u128, 40, ICE);
        }
        if danger {
            u.card(mid - 89, 66, 178, 33, CORAL);
            u.center(mid - 83, 72, 166, "INCOMING WAVE", CORAL);
            u.center(mid - 83, 84, 166, "Jump or use RT to reflect", LIGHT);
        } else if r.memory > 0 || r.sleepless {
            u.boxy(12, 65, 150, 30, BASE);
            u.fit(
                20,
                71,
                134,
                if r.memory > 0 {
                    format!("Last time   {}", LANE[r.memory as usize - 1])
                } else {
                    "Pip stopped blinking.".into()
                },
                SOFT,
            );
            u.fit(
                20,
                82,
                134,
                if r.sleepless {
                    "Sleepless   /   Use RT".to_string()
                } else {
                    format!("Watching   {}", LANE[r.aim as usize])
                },
                IRIS,
            );
        }
        if g.note_left > 0 {
            u.boxy(mid - 120, y - 34, 240, 29, BASE);
            u.center(
                mid - 114,
                y - 29,
                228,
                &g.note,
                if g.sound == Sound::Bite { CORAL } else { LIGHT },
            );
            u.center(mid - 114, y - 17, 228, &g.caption, SOFT);
        } else if r.row == 0 && s.below.dives == 0 {
            u.boxy(mid - 125, y - 24, 250, 18, BASE);
            u.center(
                mid - 121,
                y - 19,
                242,
                "Walk forward to collect your first doubler",
                AMBER,
            );
        }
    }
}

fn quarry_panel(u: &mut Ui, g: &Game) {
    use crate::{
        fleet::{self, ROUTES},
        strata::*,
    };
    let s = &g.s;
    let q = &s.pit;
    let w = u.w;
    let center = w / 2;
    let cy = u.h / 2;
    let tile = g.tools.aim.map(|p| q.at(p.at)).unwrap_or_default();
    let c = if tile.ore().is_some() || tile == Tile::Gold {
        tile.color()
    } else {
        MINT
    };
    let tally = matches!(g.slot, 5 | 8);
    u.card(12, 12, 121, if tally { 113 } else { 46 }, MINT);
    u.fit(
        20,
        20,
        106,
        format!("THE CUT   /   Y {}", g.pos[1].floor() as i32),
        MINT,
    );
    u.fit(20, 33, 60, format!("{} ore", a(s.inventory())), LIGHT);
    u.end(76, 33, 49, cash(s.credits), GOLD);
    u.fit(
        20,
        45,
        105,
        format!("{} by hand    {} / 8 gold", a(q.hand as u64), q.gems),
        SOFT,
    );
    if tally {
        u.rect(20, 58, 105, 1, EDGE);
        for k in 0..4 {
            let y = 64 + 12 * k as i32;
            u.fit(20, y, 55, ORE[k], ORE_COLOR[k]);
            u.end(77, y, 48, a(s.cargo[k]), LIGHT);
        }
        if s.tier > 0 {
            let r = s.job_kind as usize;
            let need = s.job_count().saturating_sub(s.cargo[r]);
            let hint = if need == 0 {
                "Order ready at dock".into()
            } else {
                format!("Need {} {}", a(need), ORE[r])
            };
            u.fit(20, 113, 105, hint, if need == 0 { MINT } else { GOLD });
        } else {
            u.fit(
                20,
                113,
                105,
                format!("Pip wants {}", ORE[s.wants as usize]),
                PEACH,
            );
        }
    }
    if g.slot == 5 || g.tools.sample_time > 0 {
        let y = if tally { 129 } else { 62 };
        let n = q.samples.count_ones();
        u.card(12, y, 121, 43, if n == 4 { GOLD } else { VIOLET });
        u.fit(20, y + 7, 105, format!("Pick samples    {n} / 4"), LIGHT);
        for k in 0..4 {
            let x = 20 + k as i32 * 27;
            u.rect(
                x,
                y + 20,
                24,
                4,
                if q.missing(k) { EDGE } else { ORE_COLOR[k] },
            );
        }
        let msg = if n == 4 {
            "Fleet holds   4 -> 8"
        } else if g.slot == 5 {
            "Find all for x2 holds"
        } else {
            "Scan for x2 holds"
        };
        u.fit(20, y + 28, 105, msg, if n == 4 { GOLD } else { MINT });
    }
    let x = w - 145;
    let n = s.machines();
    if n > 0 || !q.fleet.is_empty() {
        let busy = q.fleet.iter().filter(|d| d.stage != 0).count();
        let loaded: usize = q.fleet.iter().map(|f| f.loads.len()).sum();
        let selected = q
            .fleet
            .iter()
            .find(|f| f.stage == fleet::CUT)
            .or_else(|| q.fleet.iter().find(|f| f.stage != 0));
        let status = if q.paused {
            "Recalled"
        } else if g.tools.striped {
            "Clear"
        } else if let Some(f) = selected {
            match f.stage {
                fleet::OUT => "Outbound",
                fleet::CUT => ROUTES[f.mode as usize],
                fleet::BACK => "Hauling",
                fleet::DROP => "Unloading",
                _ => "Ready",
            }
        } else {
            "Ready"
        };
        u.card(x, 12, 133, 47, GOLD);
        u.fit(
            x + 8,
            20,
            117,
            format!("FLEET   {busy}/{n}   /   {status}"),
            GOLD,
        );
        u.fit(
            x + 8,
            33,
            117,
            format!("{} cut    {loaded} in flight", a(q.cut as u64)),
            LIGHT,
        );
        let next = if g.tools.landed > 0 {
            g.tools.delivery.clone()
        } else if s.rig.surge > 0 {
            format!("x2   /   {} trips left", s.rig.surge)
        } else if q.marker.is_some() {
            "Marked   /   5 x 5".into()
        } else {
            format!("{} trips   /   Auto", a(s.work))
        };
        u.fit(
            x + 8,
            45,
            117,
            next,
            if g.stolen > 0 { PEACH } else { SOFT },
        );
    } else {
        let total = s.credits.saturating_add(s.sale());
        let unlocked = s.ready_drone() && total >= s.cost(4);
        u.card(x, 12, 133, 54, GOLD);
        u.fit(
            x + 8,
            19,
            117,
            if unlocked {
                "DRONE   /   READY"
            } else {
                "FIRST DRONE"
            },
            GOLD,
        );
        u.fit(
            x + 8,
            31,
            117,
            format!("{} / 16 cuts    {} / 22 cr", q.hand.min(16), total.min(22)),
            LIGHT,
        );
        u.bar(x + 8, 43, 117, q.hand as u128, 16, MINT);
        for p in [4, 8] {
            u.rect(x + 8 + p * 117 / 16, 42, 1, 5, DARK);
        }
        let caption = if q.hand < 4 {
            "4   /   Faster pick"
        } else if q.hand < 8 {
            "8   /   Ore radar"
        } else if !s.ready_drone() {
            "16   /   Drone plans"
        } else if !unlocked {
            "Find more minerals"
        } else if g.slot == 7 {
            "RT   Build here"
        } else if g.slot == 8 {
            "LB to Drone"
        } else if g.slot != 0 {
            "Select Drone"
        } else {
            "LB twice to Drone"
        };
        u.fit(x + 8, 51, 117, caption, if unlocked { GOLD } else { SOFT });
    }
    // Milestone, targeted block and bearing share one vertical stack.
    let mut top = 15;
    if g.tools.prize > 0 && !g.store_error {
        let k = g.tools.milestone;
        let prize = match k {
            4 => "Pick speed x2",
            8 => "Ore radar online",
            16 if s.drones == 0 => "Drone plans ready",
            _ => "Extra upgrade chip",
        };
        u.card(center - 81, 12, 162, 33, VIOLET);
        u.center(center - 74, 19, 148, prize, MINT);
        u.center(
            center - 74,
            31,
            148,
            format!("{k} cuts   /   +1 rig chip"),
            GOLD,
        );
        top = 50;
    }
    if g.store_error {
        u.boxy(center - 72, 12, 144, 21, BASE);
        u.center(
            center - 69,
            19,
            138,
            "Could not save   /   Check disk",
            PEACH,
        );
        top = 38;
    } else if tile != Tile::Air {
        let name = if let Some((_, b)) = tile.ore() {
            format!("{}   x{}", tile.label(), 1 << b)
        } else {
            tile.label().to_string()
        };
        let len = (u.ctx.text_width(&name) as i32 + 26).clamp(65, 164);
        u.boxy(center - len / 2, top, len, 21, BASE);
        u.center(center - len / 2 + 4, top + 7, len - 8, name, c);
        top += 24;
    }
    if g.tools.scan > 0
        && let Some(p) = g.tools.ping
    {
        let [x, y, z] = crate::strata::center(p);
        let k = q.at(p);
        if k.ore().is_some() || k == Tile::Gold {
            let dx = x - g.pos[0];
            let dz = z - g.pos[2];
            let dy = y - g.pos[1] - 1.6;
            let angle = (-dx).atan2(dz).to_degrees();
            let diff = (angle - g.tools.yaw as f64 + 180.).rem_euclid(360.) - 180.;
            let turn = if diff.abs() < 11. {
                "Ahead"
            } else if diff > 0. {
                "Right >"
            } else {
                "< Left"
            };
            let h = if dy < -1. {
                "down"
            } else if dy > 1. {
                "up"
            } else {
                "level"
            };
            let hint = format!(
                "{}   /   {turn}   {:.1} m   {h}",
                k.label(),
                dx.hypot(dz).hypot(dy)
            );
            u.boxy(center - 79, top, 158, 17, BASE);
            u.center(center - 76, top + 5, 152, hint, k.color());
        }
    }
    // Narrow gap at centre keeps the precise impact point readable.
    for (d, k) in [(1, DARK), (0, LIGHT)] {
        for i in [-1, 1] {
            u.rect(center + 4 * i - 1 - d, cy - d, 3 + 2 * d, 1 + 2 * d, k);
            u.rect(center - d, cy + 4 * i - 1 - d, 1 + 2 * d, 3 + 2 * d, k);
        }
    }
    if g.tools.progress > 0 {
        u.boxy(center - 18, cy + 10, 37, 6, BASE);
        u.bar(
            center - 16,
            cy + 11,
            33,
            g.tools.progress as u128,
            s.pick_time(tile) as u128,
            c,
        );
    }
    let y = u.h - 40;
    let start = (w - 440) / 2;
    let (line, color) = if g.tools.pop_left > 0 {
        (g.tools.pop.clone(), g.tools.pop_color)
    } else if g.note_left > 0 {
        (g.note.clone(), PEACH)
    } else if g.slot == 0
        && s.drones == 0
        && s.ready_drone()
        && s.credits.saturating_add(s.sale()) >= 22
    {
        ("LB twice   >   Drone   /   RT to build".into(), GOLD)
    } else if g.slot == 0 && q.hand == 0 {
        ("Hold RT to follow the copper seam".into(), LIGHT)
    } else if g.slot == 0 && s.drones == 0 && tile == Tile::Air {
        ("Look around the seam with the right stick".into(), MINT)
    } else if g.slot == 0 && s.drones == 0 && g.tools.scan > 0 && g.tools.ping.is_some() {
        ("Follow the diamond to a rich vein".into(), VIOLET)
    } else if g.slot == 0 && s.drones > 0 && s.rig.surge == 0 {
        ("One mineral block powers one x2 trip".into(), VIOLET)
    } else if g.slot == 8 && s.tier > 0 && s.job_ok() {
        ("Selling will empty your order cargo".into(), GOLD)
    } else if g.slot == 6 {
        (
            "Aim at land to assign   /   Aim at sky for auto".into(),
            GOLD,
        )
    } else if g.slot == 7 && s.drones == 0 {
        (
            if !s.ready_drone() {
                format!("{} / 16   Dig natural blocks with the pick", q.hand)
            } else if s.credits < 22 && s.credits.saturating_add(s.sale()) >= 22 {
                format!(
                    "Trade {} ore   /   Keep {} for Pip",
                    a(s.trade_count()),
                    a(s.inventory() - s.trade_count())
                )
            } else if s.credits.saturating_add(s.sale()) < 22 {
                "Mine more ore or sell at a higher price".into()
            } else {
                "It cuts real blocks and earns credits".into()
            },
            MINT,
        )
    } else if g.slot == 7 {
        ("A roof protects the ground below".into(), MINT)
    } else if g.slot == 5 {
        ("Find gold, orders and Pip's favourites".into(), VIOLET)
    } else if (1..=4).contains(&g.slot) && q.stock[g.slot - 1] == 0 {
        (
            [
                "Mine stone or soil",
                "Cut a blue tree",
                "Mine coal or glowcaps",
                "Mine white calcite",
            ][g.slot - 1]
                .to_string(),
            SOFT,
        )
    } else {
        (String::new(), SOFT)
    };
    if !line.is_empty() {
        let len = (u.ctx.text_width(&line) as i32 + 24).clamp(88, 252);
        u.boxy(center - len / 2, y - 48, len, 17, BASE);
        u.center(center - len / 2 + 5, y - 43, len - 10, line, color);
    }
    let action = match g.slot {
        0 if tile != Tile::Air && tile.protected() => "Protected floor".into(),
        0 => "Hold RT   Break block".into(),
        1..=4 => format!("RT   Place {}", BARS[g.slot - 1]),
        5 => "RT   Scan for ore".into(),
        6 => "RT   Set strip".into(),
        7 if !s.ready_drone() => format!("{} more cuts", 16 - s.pit.hand),
        7 if s.drones == 0 => format!("RT   {}", s.first_cost()),
        7 if q.paused => "RT   Resume mining".into(),
        7 => "RT   Recall drones".into(),
        _ => format!("RT   Sell {}", cash(s.sale())),
    };
    u.boxy(start - 6, y - 25, 452, 56, BASE);
    u.text(start + 3, y - 18, 159, action, MINT, 1.07, 0);
    u.center(start + 162, y - 18, 110, "LB / RB   Select", SOFT);
    u.text(
        start + 273,
        y - 18,
        162,
        if g.slot == 0 {
            "LT   Dock & upgrades"
        } else {
            "LT   Back to pick"
        },
        GOLD,
        1.07,
        2,
    );
    for (i, name) in [
        "Pick",
        "Stone",
        "Planks",
        "Lamp",
        "Glass",
        "Scan",
        "Mark",
        if s.drones == 0 { "Drone" } else { "Fleet" },
        "Sell",
    ]
    .iter()
    .enumerate()
    {
        let x = start + i as i32 * 49;
        let on = i == g.slot;
        let hue = if (1..=4).contains(&i) {
            MATERIALS[i - 1].color()
        } else if i >= 6 {
            GOLD
        } else {
            MINT
        };
        let color = if on { DARK } else { hue };
        u.boxy(x, y - 2, 47, 28, if on { hue } else { PANEL });
        if (1..=4).contains(&i) {
            u.center(
                x + 1,
                y + 2,
                45,
                q.stock[i - 1].to_string(),
                if !on && q.stock[i - 1] == 0 {
                    0xff7e95aa
                } else {
                    color
                },
            );
        } else if i == 0 {
            for j in 0..7 {
                u.rect(x + 20 + j, y + 8 - j, 2, 2, color);
            }
            u.rect(x + 21, y + 2, 5, 2, color);
            u.rect(x + 25, y + 3, 2, 4, color);
        } else {
            u.icon(x + 19, y + 2, [0, 0, 0, 0, 0, 6, 8, 4, 3][i], color);
        }
        u.center(x + 1, y + 13, 45, *name, if on { DARK } else { LIGHT });
    }
}

fn watch_panel(u: &mut Ui, g: &Game) {
    use crate::fleet::*;
    let q = &g.s.pit;
    let n = g.s.machines();
    let moving = q.fleet.iter().filter(|d| d.stage != DOCK).count();
    let loaded: usize = q.fleet.iter().map(|d| d.loads.len()).sum();
    let cutter = q.fleet.iter().find(|f| f.stage == CUT);
    let c = if q.paused { PEACH } else { GOLD };
    let view = [
        "01   /   OPEN PIT",
        "02   /   FLIGHT PATH",
        "03   /   UNLOADING",
        "04   /   FOLLOW 01",
    ][g.tools.view];
    u.card(12, 12, 132, 47, c);
    u.fit(20, 20, 116, view, c);
    u.fit(
        20,
        33,
        116,
        format!("{} cut   /   {} trips", a(q.cut as u64), a(g.s.work)),
        LIGHT,
    );
    let line = if g.store_error {
        "Check disk   /   Save failed".into()
    } else if q.paused {
        "Fleet recalled".into()
    } else if g.tools.striped {
        "No targets   /   Mark land".into()
    } else if let Some(f) = cutter {
        format!(
            "{}   /   {}",
            ROUTES[f.mode as usize],
            crate::strata::natural(f.at).label()
        )
    } else if q.fleet.iter().any(|f| f.stage == DROP) {
        "Unloading".into()
    } else if loaded > 0 {
        "Returning to bay".into()
    } else {
        "In transit".into()
    };
    u.fit(20, 45, 116, line, if g.store_error { PEACH } else { SOFT });
    let x = u.w - 148;
    u.card(x, 12, 136, 47, MINT);
    u.fit(
        x + 8,
        20,
        120,
        format!("{moving}/{n} active    {loaded} aboard"),
        MINT,
    );
    u.fit(
        x + 8,
        33,
        120,
        format!("{} ore    {}", a(g.s.inventory()), cash(g.s.credits)),
        LIGHT,
    );
    let detail = if g.tools.landed > 0 {
        format!("#{}   {}", g.tools.last + 1, g.tools.delivery)
    } else if g.s.rig.surge > 0 {
        format!("x2   /   {} trips left", g.s.rig.surge)
    } else if q.marker.is_some() {
        "Marked strip   /   5 x 5".into()
    } else if g.s.work > 0 {
        format!(
            "Next chip   /   {} trips",
            a(g.s
                .work
                .saturating_add(1)
                .checked_next_power_of_two()
                .unwrap_or(u64::MAX))
        )
    } else {
        "Automatic excavation".into()
    };
    u.fit(
        x + 8,
        45,
        120,
        detail,
        if g.stolen > 0 { PEACH } else { SOFT },
    );
    if g.first_flight || g.tools.payout > 0 {
        let center = u.w / 2;
        let y = u.h - 84;
        let (headline, line) = if g.s.work == 0 {
            (
                "DRONE 01   /   ONLINE".into(),
                if q.paused {
                    "RT to resume the first run".into()
                } else if loaded == q.hold() {
                    format!("Hauling {loaded} blocks to the bay")
                } else if q.hold() == 8 {
                    "Four samples   /   8 blocks per trip".into()
                } else {
                    "It mines while you build.".into()
                },
            )
        } else if g.first_flight && g.s.work == 1 {
            (
                "FIRST DELIVERY   /   +1 RIG CHIP".into(),
                format!("{}   /   LT to Rig", g.tools.delivery),
            )
        } else if g.first_flight {
            (
                format!("{} trips   /   {} rig chips", a(g.s.work), g.s.chips()),
                "LT to dock   /   RT on Rig to upgrade".into(),
            )
        } else {
            (
                format!("{} TRIPS   /   +1 RIG CHIP", a(g.tools.earned_on)),
                format!("{} spent   /   {} available", g.s.rig.spent(), g.s.chips()),
            )
        };
        u.card(center - 113, y, 226, 42, GOLD);
        u.center(center - 107, y + 8, 214, headline, GOLD);
        u.center(center - 107, y + 21, 214, line, LIGHT);
        let segments = q.hold() as i32;
        let width = 160 / segments;
        for i in 0..segments {
            u.rect(
                center - 78 + i * width,
                y + 34,
                width - 4,
                2,
                if g.s.work > 0 || i < loaded as i32 {
                    MINT
                } else {
                    EDGE
                },
            );
        }
    }
    let left = (u.w - 360) / 2;
    let y = u.h - 34;
    u.boxy(left, y, 360, 22, BASE);
    u.center(left + 7, y + 7, 111, "LB / RB   Camera", LIGHT);
    u.center(
        left + 123,
        y + 7,
        111,
        if q.paused {
            "RT   Resume"
        } else {
            "RT   Recall drones"
        },
        c,
    );
    u.center(
        left + 246,
        y + 7,
        102,
        if g.first_flight {
            "LT   Dock & Rig"
        } else {
            "LT   Dock"
        },
        MINT,
    );
}

fn rig_panel(u: &mut Ui, g: &Game, i: usize) {
    use crate::rig::{KITS, ROUTES};
    let s = &g.s;
    let (x, y, w) = panel(
        u,
        if g.second { "Workshop B" } else { "Workshop A" },
        "Earn chips at 4, 8, 16 hand cuts and 1, 2, 4 drone trips. Keep doubling.",
    );
    u.text(
        x + w - 105,
        y + 15,
        90,
        format!("{} chips", s.chips()),
        GOLD,
        1.22,
        2,
    );
    let route = s.rig.route as usize;
    for (j, name) in KITS
        .into_iter()
        .chain(["Route", "Automation", "Surge", "Workshop"])
        .enumerate()
    {
        let a = x + 14;
        let b = y + 54 + j as i32 * 14;
        let col = if i == j { DARK } else { LIGHT };
        let value = if j < 4 {
            format!("{}/2", s.rig.levels[j])
        } else if j == 4 {
            ROUTES[route].into()
        } else if j == 6 {
            format!("{}/32", s.rig.surge)
        } else if j == 7 {
            if g.second {
                "Open A".into()
            } else {
                "Open B".into()
            }
        } else if s.rig.auto {
            "On".into()
        } else {
            "Off".into()
        };
        u.boxy(a, b, 140, 13, if i == j { MINT } else { PANEL });
        u.fit(a + 6, b + 3, 73, name, col);
        u.end(a + 73, b + 3, 60, value, if i == j { DARK } else { SOFT });
    }
    let a = x + 166;
    let width = w - 180;
    u.card(a, y + 56, width, 106, GOLD);
    let a = a + 9;
    let width = width - 18;
    let (title, one, two, three, action) = if i < 4 {
        let now = s.rig.levels[i];
        let line = match i {
            0 => "Mine connected minerals.",
            1 => "Faster orbital flights too.",
            2 => "Boosts orbital trade too.",
            _ => "Uses cargo after a trip.",
        };
        let stat = if now < 2 {
            format!("Next   {}", s.rig_effect(i, now + 1))
        } else {
            "Maximum level".into()
        };
        let pay = if now == 2 {
            "Installed".into()
        } else if i != 0 && s.drones == 0 {
            "Build a drone first".into()
        } else {
            let cost = s.rig_cost(i);
            format!(
                "{}   /   {cost} {}",
                if cost <= s.chips() {
                    "RT   Buy"
                } else {
                    "Cost"
                },
                if cost == 1 { "chip" } else { "chips" }
            )
        };
        (KITS[i], line, s.rig_effect(i, now), stat, pay)
    } else if i == 4 {
        (
            "Delivery route",
            "New drone cargo only.",
            ROUTES[route].into(),
            [
                "Keep food and order ore. Sell the rest.",
                "Sell all ore as it lands.",
                "Keep every mineral. No steward.",
            ][route]
                .into(),
            "RT   Change route".into(),
        )
    } else if i == 7 {
        let title = if g.second { "Workshop A" } else { "Workshop B" };
        match g.other_workshop {
            None => (
                title,
                "Save unavailable.",
                "Check both saves.".into(),
                "".into(),
                "LT   Back".into(),
            ),
            Some((0, 0, 0)) => (
                title,
                "Both workshops stay saved.",
                "Start with a fresh quarry.".into(),
                "Return here to switch back.".into(),
                "RT   Open new workshop".into(),
            ),
            Some((t, cuts, drones)) => (
                title,
                "Both workshops stay saved.",
                format!("Tier {t}   /   {cuts} hand cuts"),
                format!("{drones} drones on site"),
                "RT   Switch workshops".into(),
            ),
        }
    } else if i == 6 {
        (
            "Surge",
            "Double the crew's next loads.",
            "Mine ore for 1. Gold gives 8.".into(),
            format!("{} doubled trips left", s.rig.surge),
            if s.drones == 0 {
                "Build a drone first".into()
            } else if s.rig.surge > 16 {
                "Over half full".into()
            } else {
                "RT   Add 16 for 1 chip".into()
            },
        )
    } else {
        (
            "Steward",
            "Comes with the Steward kit.",
            "Feeds one meal per trip.".into(),
            "Level 2 fills orders too.".into(),
            if s.rig.levels[3] == 0 {
                "Install a steward".into()
            } else if s.rig.auto {
                "RT   Turn off".into()
            } else {
                "RT   Turn on".into()
            },
        )
    };
    u.text(a, y + 65, width, title, GOLD, 1.18, 0);
    u.fit(a, y + 83, width, one, SOFT);
    u.fit(a, y + 98, width, two, LIGHT);
    u.fit(a, y + 112, width, three, MINT);
    u.rect(a, y + 128, width, 1, EDGE);
    u.fit(
        a,
        y + 141,
        width,
        if g.note_left > 0 {
            g.note.clone()
        } else {
            action
        },
        GOLD,
    );
    u.center(
        x + 8,
        y + 173,
        w - 16,
        "LB / RB   Choose       RT   Apply       LT   Back",
        SOFT,
    );
}

// Only the approach to Pip borrows the action bar. Keep both native hands,
// the crosshair, the whole face and all nine inventory slots unobstructed.
impl Ui<'_> {
    fn subtitle(&mut self, y: i32, line: impl AsRef<str>, color: u32) {
        let line = line.as_ref();
        if line.is_empty() {
            return;
        }
        let width = (self.ctx.text_width(line).ceil() as i32 + 16).min(self.w - 12);
        let x = (self.w - width) / 2;
        self.boxy(x, y - 3, width, 13, 0xb6090a16);
        self.center(x + 5, y, width - 10, line, color);
    }
}
pub fn meal(g: &Game, ctx: &mut dyn DrawContext) {
    let h = g.hunger.as_ref().unwrap();
    if h.on_planet() {
        garden(g, ctx);
        return;
    }
    if g.s.space.away {
        let mut u = Ui::new(ctx);
        orbit_hud::cinema(&mut u, g);
        u.finish();
        return;
    }
    if g.store_error {
        let mut u = Ui::new(ctx);
        u.subtitle(15, "Could not save. Check free space.", PEACH);
        u.finish();
        return;
    }
    if !h.close || h.crouch || h.busy || h.hush > 0 {
        return;
    }
    let gui_height = ctx.size()[1];
    let mut u = Ui::new(ctx);
    let want = crate::hunger::FOOD[h.wish as usize].1;
    // Leave room for the temporary selected-item name as well as the
    // native hotbar and hearts, even when the caption scales separately.
    let y = u.h - (28 + (64. * u.h as f32 / gui_height.max(1.)).ceil() as i32).max(85);
    let title = if g.note_left > 0 {
        g.note.clone()
    } else if h.level_flash > 0 {
        format!(
            "{} kg    Reached 2^{} = {}    +{} cr",
            h.mass(),
            h.level(),
            1u32 << h.level(),
            h.paid
        )
    } else if h.warn > 0 {
        "Pip can reach your pack. Crouch to stop it.".into()
    } else if h.gifts == 3 {
        "One more. Then I can reach.".into()
    } else if h.gifts == 0 {
        format!("Pip wants {want}    1 kg")
    } else if h.gifts < 4 {
        format!("Pip wants {want}    {} kg    {} cr", h.mass(), h.credits)
    } else {
        format!(
            "Pip wants {want} x{}    {} kg    {} cr",
            h.wish_left,
            h.mass(),
            h.credits
        )
    };
    u.subtitle(y, title, if h.level_flash > 0 { GOLD } else { LIGHT });
    if h.bought >= 3 && h.bought <= 10 && g.note_left > 0 && !h.missing {
        let text = if h.bought == 10 {
            "Face the land. Hold LT with your pick."
        } else if h.bought == 3 || h.bought % 2 == 1 {
            "Turn around. Hold LT with your pick to drill."
        } else {
            "Aim high and hold LT to return here."
        };
        u.subtitle(y - 14, text, MINT);
    }
    let mut actions = Vec::new();
    if h.invitation {
        let visit = if h.garden.is_some() {
            "Resume Garden"
        } else {
            "Eat a planet"
        };
        actions.push(format!("LT  {visit}"))
    } else if let Some(v) = h.offer {
        actions.push(format!(
            "LT  Give 1 {}  ({} left)",
            crate::hunger::FOOD[v.kind as usize].1,
            v.count
        ))
    } else if h.gifts < 4 {
        actions.push("Mine a block for Pip".into())
    } else if !h.missing && h.allow_planet() {
        actions.push("Select your pick for the Garden".into())
    }
    if h.missing {
        actions.push("RT  Spare pick".into())
    } else if h.bought == 2 && g.s.pit.hand < 16 {
        actions.push(format!(
            "First tendril    Mine {} more by hand",
            16 - g.s.pit.hand
        ))
    } else if h.bought == 2 && h.gifts < 4 {
        actions.push(format!(
            "First tendril    Give {} more by hand",
            4 - h.gifts
        ))
    } else if h.bought >= 10 {
        if g.bridge_ready() {
            actions.push("RT  Sky bridge".into())
        } else {
            actions.push("Sky bridge at 16,384 kg".into())
        }
    } else if h.credits >= h.price() {
        actions.push(format!("RT  Buy {}   {} cr", h.name(), h.price()))
    } else if h.bought > 0 {
        actions.push(format!("{} at {} kg", h.name(), 1u32 << (h.bought + 1)))
    }
    u.subtitle(y + 14, actions.join("     "), MINT);
    u.finish();
}

fn garden(g: &Game, ctx: &mut dyn DrawContext) {
    use crate::planet::COUNT;
    let h = g.hunger.as_ref().unwrap();
    let p = h.garden.as_ref().unwrap();
    let shift = &g.tools.garden;
    let mut u = Ui::new(ctx);
    let (x, y) = (u.w / 2, u.h / 2);
    if !p.empty() {
        let locked = g.tools.bore.target.is_some();
        let c = if locked { GOLD } else { LIGHT };
        u.rect(x - 3, y - 1, 7, 3, 0x78030b12);
        u.rect(x - 1, y - 3, 3, 7, 0x78030b12);
        u.rect(x - 3, y, 7, 1, c);
        u.rect(x, y - 3, 1, 7, c);
    }
    let bottom = u.h - 32;
    let status = || {
        format!(
            "{} tips    {} eaten    {} in flight",
            p.fleet(),
            p.eaten,
            p.cut - p.eaten
        )
    };
    if g.store_error || shift.error.is_some() {
        u.subtitle(
            bottom,
            shift.error.as_deref().unwrap_or("Could not save."),
            PEACH,
        );
        u.subtitle(bottom + 14, "LT   Return home", MINT);
    } else if !shift.ready {
        u.subtitle(bottom, "The Garden    2^16 = 65,536 blocks", GOLD);
        u.subtitle(bottom + 14, "Mapping the planet...     LT  Home", MINT);
    } else if p.empty() {
        let line = match shift.end {
            0..=64 => "You cleaned your plate.",
            65..=141 => "That was the last place it rained.",
            _ => "2^16   All 65,536 blocks swallowed.",
        };
        u.subtitle(bottom, line, GOLD);
        if shift.end > 100 {
            u.subtitle(bottom + 14, "RT  Sky bridge     LT  Home", MINT)
        }
    } else if shift.age < 129 {
        if p.cut == 0 {
            u.subtitle(bottom, "The Garden    2^16 = 65,536 blocks", GOLD);
        } else {
            u.subtitle(bottom, status(), GOLD);
        }
        u.subtitle(
            bottom + 14,
            "RT  Drill     LB  Upgrade     RB  Land / recall     LT  Home",
            MINT,
        );
    } else if shift.prompt > 0 {
        u.subtitle(
            bottom,
            if shift.at_surface {
                "RB   Recall to the bridge"
            } else {
                "RB   Land on the planet"
            },
            MINT,
        );
    } else if shift.upgrade > 0 {
        u.subtitle(
            bottom,
            format!(
                "{} x 2 = {} tips     Jaw x{}",
                p.fleet() / 2,
                p.fleet(),
                crate::drill::planet_width(p.rank)
            ),
            GOLD,
        );
        u.subtitle(
            bottom + 14,
            [
                "",
                "The roots are all mine.",
                "They all have your hands.",
                "They all want a turn.",
            ][p.rank as usize],
            LIGHT,
        );
    } else if shift.at_surface && COUNT - p.cut as usize <= 64 {
        u.subtitle(bottom, "RB   Recall to let go of the last blocks", GOLD);
    } else if p.eaten > 0
        && (shift.notice > 0
            || (p.tick % 240 < 68 && p.next().is_some_and(|(goal, _)| p.eaten >= goal)))
    {
        u.subtitle(bottom, status(), GOLD);
        if let Some((goal, price)) = p.next() {
            let line = if p.eaten >= goal && h.credits >= price {
                format!(
                    "LB  Grow {} tips    {} cr    You have {}",
                    p.fleet() * 2,
                    price,
                    h.credits
                )
            } else {
                format!("Next doubling at {} blocks eaten    {} cr", goal, price)
            };
            u.subtitle(bottom + 14, line, MINT);
        } else {
            u.subtitle(
                bottom + 14,
                format!(
                    "{} blocks left    RT  Drill    LT  Home",
                    COUNT - p.cut as usize
                ),
                MINT,
            );
        }
    }
    u.finish();
}
