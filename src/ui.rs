use crate::coop::{CHICKS, LOOKS};
use crate::honors::CATEGORIES;
use crate::progression::{prestige_goal, BOSSES};
use crate::skills::{Skill, COST, NODES};
use crate::{art::*, game::*};
use fontdue::{Font, Metrics};
use image::RgbaImage;
use std::{cell::OnceCell, collections::HashMap};
mod adventures;
mod egg_catch;
mod mail;
mod reactions;
mod wardrobe;
const ADVENTURES: usize = 8;
const MAIL: usize = 9;

fn rate(v: f64) -> String {
    if v < 1000. {
        format!("{v:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    } else {
        fmt(v)
    }
}
const BG: u32 = 0x171628;
const GOLD: u32 = 0xffce68;
const TEXT: u32 = 0xfff0ce;
const WOOD: u32 = 0x39263a;
const GREEN: u32 = 0x66edb9;
const FADE: u32 = 0xc9b4ae;
const SLOTS: [&str; 4] = ["Outfit", "Neck", "Eyes", "Hat"];
const CLOTHES_FILTERS: [&str; 5] = ["All", "Outfits", "Neck", "Eyes", "Hats"];
pub struct Ui {
    pub honors: Vec<crate::honors::Honor>,
    pub honor_filter: usize,
    category: usize,
    pub img: RgbaImage,
    pub pointer: (i32, i32),
    wardrobe: Option<wardrobe::Wardrobe>,
    removed_preview: Option<usize>,
    quit_until: f64,
    catch: Option<crate::egg_catch::Round>,
    fonts: [Font; 2],
    pub tab: usize,
    page: usize,
    filter: usize,
    mode: usize,
    realm: String,
    backdrop: RgbaImage,
    scenery: farm::Scenery,
    producers: OnceCell<Vec<usize>>,
    clothes: [Vec<usize>; 5],
    glyphs: HashMap<(i32, char), (Metrics, Vec<u8>)>,
    pub tier: u32,
    pub notice: String,
    pub message: f64,
    pub last: f64,
    pet: usize,
    recall: Option<(usize, f64)>,
    reactions: reactions::Reactions,
    choice: Option<usize>,
    confirm: f64,
}
// Save files retain catalog order. Only the displayed shop is sorted.
fn farm_order(p: &[Producer]) -> Vec<usize> {
    let mut ids: Vec<_> = (0..p.len()).collect();
    ids.sort_by(|&a, &b| p[a].cost.total_cmp(&p[b].cost));
    ids
}
impl Ui {
    pub fn new(t: u32, items: &[Item]) -> Self {
        let (realm, backdrop, scenery) = Self::backdrop(t);
        let mut clothes: [Vec<usize>; 5] = Default::default();
        for (i, item) in items.iter().enumerate() {
            clothes[0].push(i);
            clothes[item.slot + 1].push(i);
        }
        Self {
            img: RgbaImage::new(1100, 700),
            pointer: (-1, -1),
            wardrobe: None,
            removed_preview: None,
            quit_until: 0.,
            catch: None,
            honors: crate::honors::catalog(items),
            category: 0,
            honor_filter: 0,
            fonts: [
                include_bytes!("../fonts/body.ttf").as_slice(),
                include_bytes!("../fonts/title.ttf").as_slice(),
            ]
            .map(|b| Font::from_bytes(b, Default::default()).unwrap()),
            tab: 0,
            page: 0,
            filter: 0,
            mode: 0,
            realm,
            backdrop,
            scenery,
            producers: OnceCell::new(),
            clothes,
            glyphs: HashMap::new(),
            tier: t,
            notice: String::new(),
            message: 0.,
            last: 0.,
            pet: 0,
            recall: None,
            reactions: Default::default(),
            choice: None,
            confirm: 0.,
        }
    }
    // Build the unchanging part of each realm once per tier.
    fn backdrop(tier: u32) -> (String, RgbaImage, farm::Scenery) {
        let (realm, land, palette) = scene(tier);
        let mut img = RgbaImage::new(1100, 700);
        box_at(&mut img, 0, 0, 1100, 700, BG);
        box_at(&mut img, 18, 73, 660, 546, 0xbe874b);
        box_at(&mut img, 15, 76, 666, 540, 0xbe874b);
        box_at(&mut img, 17, 75, 662, 542, WOOD);
        (realm, img, farm::Scenery::new(land, palette))
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        box_at(&mut self.img, x, y, w, h, c)
    }
    fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, border: u32) {
        // Paint just the four beveled edges, then fill the interior once.
        self.rect(x + 3, y, w - 6, 2, border);
        self.rect(x + 3, y + h - 2, w - 6, 2, border);
        self.rect(x, y + 3, 2, h - 6, border);
        self.rect(x + w - 2, y + 3, 2, h - 6, border);
        self.rect(x + 2, y + 2, w - 4, h - 4, c)
    }
    fn text(&mut self, x: i32, y: i32, size: i32, c: u32, s: &str) {
        let f = &self.fonts[(size >= 23) as usize];
        let mut left = x;
        let [_, r, g, b] = c.to_be_bytes();
        let stride = self.img.width() as usize;
        let height = self.img.height() as i32;
        let (pixels, _) = self.img.as_mut().as_chunks_mut::<4>();
        for ch in s.chars() {
            let (m, a) = self
                .glyphs
                .entry((size, ch))
                .or_insert_with(|| f.rasterize(ch, size as f32));
            let x0 = left + m.xmin;
            let y0 = y - m.ymin - m.height as i32;
            left += m.advance_width.round() as i32;
            let start = x0.max(0);
            let end = (x0 + m.width as i32).min(stride as i32);
            if start >= end {
                continue;
            }
            let width = (end - start) as usize;
            for row in y0.max(0)..(y0 + m.height as i32).min(height) {
                let src = (row - y0) as usize * m.width + (start - x0) as usize;
                let dst = row as usize * stride + start as usize;
                for (&alpha, pixel) in a[src..src + width]
                    .iter()
                    .zip(&mut pixels[dst..dst + width])
                {
                    match alpha {
                        0 => (),
                        255 => *pixel = [r, g, b, 255],
                        _ => {
                            let alpha = u32::from(alpha);
                            for (channel, color) in pixel.iter_mut().zip([r, g, b]) {
                                *channel = ((u32::from(color) * alpha
                                    + u32::from(*channel) * (255 - alpha))
                                    / 255) as u8;
                            }
                        }
                    }
                }
            }
        }
    }
    // Fit custom names without spilling into the adjacent price or tile.
    fn label(
        &mut self,
        (x, y, width): (i32, i32, i32),
        size: i32,
        color: u32,
        text: &str,
        center: bool,
    ) {
        let font = &self.fonts[(size >= 23) as usize];
        let advance = |c| font.metrics(c, size as f32).advance_width.round() as i32;
        let mut len: i32 = text.chars().map(advance).sum();
        if len > width {
            let mut s = text.to_owned();
            len += 3 * advance('.');
            while len > width {
                let Some(c) = s.pop() else { break };
                len -= advance(c);
            }
            s.push_str("...");
            self.text(x, y, size, color, &s);
            return;
        }
        self.text(
            if center { x + (width - len) / 2 } else { x },
            y,
            size,
            color,
            text,
        )
    }

    fn sprite(&mut self, im: &RgbaImage, x: i32, y: i32, scale: i32) {
        // A row of flat pixel art usually contains only a few color runs.
        // Scale each run in one fill, preserving hard edges and transparency.
        for (j, row) in im
            .as_raw()
            .chunks_exact(im.width() as usize * 4)
            .enumerate()
        {
            let (pixels, _) = row.as_chunks::<4>();
            let mut left = x;
            for run in pixels.chunk_by(|a, b| a == b) {
                let width = run.len() as i32 * scale;
                let [r, g, b, a] = run[0];
                if a != 0 {
                    self.rect(
                        left,
                        y + j as i32 * scale,
                        width,
                        scale,
                        u32::from_be_bytes([0, r, g, b]),
                    );
                }
                left += width;
            }
        }
    }
    pub fn notify(&mut self, s: String) {
        self.notice = s;
        self.message = 2.4
    }
    // Both catalogs are immutable for the lifetime of a game session.
    fn listings(&self, p: &[Producer]) -> &[usize] {
        match self.tab {
            0 => self.producers.get_or_init(|| farm_order(p)),
            1 => &self.clothes[self.filter],
            _ => &[],
        }
    }
    fn shop_row(x: i32, y: i32) -> Option<usize> {
        if !(700..1084).contains(&x) || !(122..625).contains(&y) {
            return None;
        }
        let offset = (y - 122) as usize;
        (offset % 85 < 78).then_some(offset / 85)
    }
    fn honor_ids(&self, g: &Game) -> (Vec<usize>, usize) {
        let mut earned = 0;
        let mut ids = Vec::with_capacity(self.honors.len());
        for (i, h) in self.honors.iter().enumerate() {
            let done = h.earned(g);
            earned += usize::from(done);
            if (self.category == 0 || h.category() == self.category)
                && !(self.honor_filter == 1 && done || self.honor_filter == 2 && !done)
            {
                ids.push(i);
            }
        }
        if self.honor_filter == 1 {
            // These are all unearned, so no further medal lookups are needed.
            ids.sort_by_cached_key(|&i| {
                let h = &self.honors[i];
                std::cmp::Reverse((h.value(g) / h.goal).to_bits())
            })
        }
        (ids, earned)
    }
    fn skill_tree(&mut self, g: &Game) {
        self.text(702, 101, 25, TEXT, "Skill tree");
        self.text(
            856,
            99,
            16,
            GOLD,
            &format!("{} feathers available", g.available()),
        );
        self.text(
            703,
            127,
            14,
            FADE,
            &format!(
                "{} spent of {} earned. Your +{}% bonus stays.",
                g.spent(),
                g.feathers,
                g.feathers * 25
            ),
        );
        let colors = [0xffad73, GREEN, 0xc3a3ff];
        self.rect(762, 147, 260, 3, GOLD);
        self.rect(888, 141, 8, 14, GOLD);
        for (i, title) in ["TAPPING", "FARMING", "COMBAT"].iter().enumerate() {
            let x = 700 + i as i32 * 130;
            self.rect(x + 60, 147, 3, 424, 0x775775);
            self.panel(x + 7, 157, 110, 30, BG, colors[i]);
            self.text(x + 26, 178, 14, colors[i], title);
        }
        for (i, (name, desc)) in NODES.iter().enumerate() {
            let col = i % 3;
            let row = i / 3;
            let x = 700 + col as i32 * 130;
            let y = 199 + row as i32 * 98;
            let open = i < 3 || g.learned(i - 3);
            let cost = COST[row];
            let owned = g.learned(i);
            let border = if self.choice == Some(i) {
                GOLD
            } else if owned || open {
                colors[col]
            } else {
                0x5b4554
            };
            if open {
                self.rect(x + 60, y - 12, 3, 12, colors[col])
            }
            self.panel(
                x,
                y,
                124,
                84,
                if owned {
                    0x204244
                } else if open {
                    WOOD
                } else {
                    0x262238
                },
                border,
            );
            self.text(x + 9, y + 24, 16, if open { TEXT } else { FADE }, name);
            self.text(x + 9, y + 45, 13, FADE, desc);
            let label = if owned {
                "Learned".to_owned()
            } else if !open {
                format!("Locked / {cost}")
            } else if cost == 1 {
                "1 feather".into()
            } else {
                format!("{cost} feathers")
            };
            self.text(
                x + 9,
                y + 69,
                14,
                if owned {
                    GREEN
                } else if open {
                    GOLD
                } else {
                    FADE
                },
                &label,
            );
        }
        let (detail, can) = if let Some(i) = self.choice {
            let cost = COST[i / 3];
            if g.learned(i) {
                (format!("{} is permanent", NODES[i].0), false)
            } else if i >= 3 && !g.learned(i - 3) {
                (format!("Learn {} first", NODES[i - 3].0), false)
            } else if g.available() < cost {
                (format!("Prestige for {} more", cost - g.available()), false)
            } else {
                (
                    format!(
                        "Learn {} for {} feather{}",
                        NODES[i].0,
                        cost,
                        if cost == 1 { "" } else { "s" }
                    ),
                    true,
                )
            }
        } else {
            ("Select a skill above".into(), false)
        };
        self.text(
            707,
            611,
            14,
            FADE,
            if self.choice == Some(Skill::Night as usize) {
                "Earn up to 16 hours of farm income while away."
            } else {
                "Learn from top to bottom. Purchases are permanent."
            },
        );
        self.panel(
            700,
            627,
            384,
            54,
            if can { 0x245345 } else { WOOD },
            if can { GREEN } else { 0x775775 },
        );
        self.text(725, 661, 18, if can { GREEN } else { TEXT }, &detail);
    }
    fn colors(&mut self, g: &Game, _clock: f64) {
        let c = &g.coop;
        self.text(702, 106, 26, GOLD, "Feather salon");
        self.text(939, 101, 16, GREEN, &format!("{} / 16 looks", c.unlocked()));
        self.text(
            702,
            132,
            15,
            FADE,
            &format!("{} hunts won   /   Win hunts to unlock colors", c.wins),
        );
        for (i, &(name, color, goal)) in LOOKS.iter().enumerate() {
            let x = 700 + (i % 2) as i32 * 196;
            let y = 145 + (i / 2) as i32 * 46;
            let locked = c.wins < goal;
            let selected = c.look == i;
            self.panel(
                x,
                y,
                188,
                42,
                if selected { 0x204846 } else { 0x30273b },
                if selected { GREEN } else { 0x594457 },
            );
            self.rect(x + 10, y + 11, 20, 20, color);
            if i >= 8 {
                self.rect(
                    x + 16,
                    y + 11,
                    7,
                    20,
                    [
                        0x342136, 0x44cc72, 0x61364a, 0x8c542d, 0x55dfdb, 0xffffb0, 0xffdc41,
                        0x55dfdb,
                    ][i - 8],
                );
            }
            self.text(x + 38, y + 26, 15, if locked { FADE } else { TEXT }, name);
            if locked {
                self.text(x + 143, y + 26, 13, GOLD, &format!("{goal}w"))
            } else if selected {
                self.text(x + 150, y + 26, 14, GREEN, "On")
            }
        }
        self.panel(700, 530, 384, 74, 0x204846, GREEN);
        self.text(
            716,
            560,
            20,
            TEXT,
            &format!("Open flock    {} / 12 chicks", c.flock()),
        );
        self.text(
            716,
            586,
            15,
            GREEN,
            &format!("Train and evolve    +{}% production", c.flock() * 5),
        );
        self.text(703, 639, 15, FADE, "Each hatch adds 5%, even when resting.");
        self.text(
            703,
            668,
            15,
            TEXT,
            "5 eggs in 10 seconds. Tap Egg hunt to play.",
        );
    }
    fn flock(&mut self, g: &Game) {
        use crate::flock::*;
        let c = &g.coop;
        self.text(702, 104, 25, GOLD, "The flock");
        self.text(
            842,
            101,
            17,
            GREEN,
            &format!("{} treats", fmt(g.treats() as f64)),
        );
        self.adventure_link(g);
        self.text(
            702,
            130,
            14,
            FADE,
            &format!(
                "{} hunts won    /    +{}% permanent production",
                c.wins,
                c.flock() * 5
            ),
        );
        for (i, &(name, _, wins)) in CHICKS.iter().enumerate() {
            let x = 700 + (i % 3) as i32 * 130;
            let y = 143 + (i / 3) as i32 * 62;
            let active = c.buddy == i + 1;
            let locked = c.wins < wins;
            let away = g.adventures.away(i);
            self.panel(
                x,
                y,
                124,
                57,
                if active { 0x204846 } else { WOOD },
                if i == self.pet {
                    GOLD
                } else if active {
                    GREEN
                } else {
                    0x655168
                },
            );
            self.sprite(&hatchling(i, c.training[i]), x + 1, y + 2, 2);
            self.text(x + 51, y + 23, 14, if locked { FADE } else { TEXT }, name);
            self.text(
                x + 51,
                y + 43,
                13,
                if away {
                    0x9bdcff
                } else if active {
                    GREEN
                } else {
                    GOLD
                },
                &if locked {
                    format!("{wins} wins")
                } else if away {
                    "On trip".into()
                } else {
                    format!(
                        "Lv {}{}",
                        level(c.training[i]),
                        if active { " On" } else { "" }
                    )
                },
            );
        }
        let i = self.pet;
        let (name, _, wins) = CHICKS[i];
        let step = c.training[i];
        let locked = c.wins < wins;
        self.panel(700, 399, 384, 134, 0x29233b, 0x655168);
        self.sprite(&hatchling(i, step), 704, 410, 4);
        self.text(
            814,
            427,
            19,
            GOLD,
            &format!("{}   {}   Lv {}", name, FORMS[form(step)], level(step)),
        );
        self.text(814, 454, 16, TEXT, TRAITS[i].0);
        self.text(814, 482, 16, GREEN, &description(i, step));
        self.text(
            814,
            511,
            14,
            FADE,
            &if locked {
                format!("Unlock at {wins} hunt wins")
            } else if step == 11 {
                "Fully evolved".into()
            } else {
                format!("Next   {}", description(i, step + 1))
            },
        );
        if g.adventures.away(i) {
            self.panel(700, 545, 384, 48, 0x253448, 0x9bdcff);
            self.text(718, 575, 17, TEXT, "On an adventure    /    View trip  >");
        } else if locked || g.busy() {
            self.text(
                707,
                573,
                16,
                GOLD,
                if locked {
                    "Win more egg hunts to hatch this chick."
                } else {
                    "Finish the current event to change your flock."
                },
            );
        } else {
            self.panel(700, 545, 124, 48, 0x204846, GREEN);
            self.text(
                719,
                575,
                17,
                TEXT,
                if c.buddy == i + 1 {
                    "Rest"
                } else {
                    "Bring along"
                },
            );
            let cost = c.cost(i);
            let can = cost.is_some_and(|v| g.treats() >= v);
            self.panel(
                830,
                545,
                254,
                48,
                if can { 0x713052 } else { WOOD },
                if can { GOLD } else { FADE },
            );
            self.text(
                846,
                575,
                16,
                if can { GOLD } else { FADE },
                &if let Some(v) = cost {
                    format!(
                        "{}   {} treat{}",
                        if matches!(step, 4 | 10) {
                            "Evolve"
                        } else {
                            "Level up"
                        },
                        v,
                        if v == 1 { "" } else { "s" }
                    )
                } else {
                    "Royal rank reached".into()
                },
            );
        }
        self.trick_card(g, i);
        self.text(
            702,
            681,
            14,
            FADE,
            "Treats    50 taps +1    Trial +1    Hunt +2    Boss +3",
        );
    }
    fn stats(&mut self, g: &Game, p: &[Producer], items: &[Item]) {
        self.panel(700, 78, 384, 537, 0x282239, 0x765468);
        self.text(718, 113, 25, GOLD, "Farm records");
        let labels = [
            ("Eggs this run", fmt(g.run_eggs)),
            ("Lifetime eggs", fmt(g.total)),
            (
                "Current / peak per sec",
                format!("{} / {}", rate(g.eps(p)), fmt(g.peak_rate.max(g.eps(p)))),
            ),
            (
                "Taps / best streak",
                format!("{} / {}", fmt(g.taps as f64), g.best),
            ),
            (
                "Play time",
                format!(
                    "{}h {}m {}s",
                    g.play_secs as u64 / 3600,
                    g.play_secs as u64 / 60 % 60,
                    g.play_secs as u64 % 60
                ),
            ),
            ("Highest tier", format!("T{}", g.highest.max(g.tier))),
            (
                "Offline earnings limit",
                format!("{} hours", g.offline_cap() / 3600),
            ),
            ("Producers owned", g.n.iter().sum::<u32>().to_string()),
            ("Wardrobe", format!("{} / {}", g.owned.len(), items.len())),
            ("Trials won", g.wins.to_string()),
            (
                "Boss wins / losses",
                format!("{} / {}", g.boss_wins, g.boss_losses),
            ),
            ("Boss bonus", format!("+{}%", g.boss_wins as u64 * 2)),
            (
                "Honors (+1% each)",
                format!("{} / {}", g.medals.len(), self.honors.len()),
            ),
            ("Prestige count", g.resets.to_string()),
            (
                "Feathers earned",
                format!("{}  (+{}%)", g.feathers, g.feathers * 25),
            ),
            ("Total multiplier", format!("{:.2}x", g.boost())),
        ];
        for (i, (name, v)) in labels.iter().enumerate() {
            let y = 148 + i as i32 * 29;
            self.text(718, y, 16, FADE, name);
            self.text(
                920,
                y,
                if v.len() > 15 { 13 } else { 16 },
                if i > 10 { GREEN } else { TEXT },
                v,
            )
        }
        self.panel(700, 628, 384, 57, 0x754078, GOLD);
        self.text(716, 653, 19, TEXT, "Prestige");
        self.text(
            716,
            675,
            15,
            GOLD,
            &match g.payout() {
                0 => format!(
                    "{} / {} eggs earned this run",
                    fmt(g.run_eggs),
                    fmt(prestige_goal(g.resets))
                ),
                1 => "Review reset   /   +1 golden feather".into(),
                n => format!("Review reset   /   +{n} golden feathers"),
            },
        );
    }
    fn prestige_panel(&mut self, g: &Game) {
        let payout = g.payout();
        let goal = fmt(prestige_goal(g.resets));
        let next = fmt(prestige_goal(g.resets.saturating_add(1)));
        self.panel(700, 78, 384, 607, 0x282239, GOLD);
        self.text(718, 122, 30, GOLD, "Golden feathers");
        self.text(
            718,
            160,
            17,
            TEXT,
            &format!("This run    {} / {goal} eggs", fmt(g.run_eggs)),
        );
        self.text(
            718,
            192,
            17,
            TEXT,
            &format!("Next run    {next} eggs to prestige"),
        );
        self.text(718, 217, 16, FADE, "1 feather at goal, then +1 per 10x.");
        self.text(
            718,
            261,
            21,
            GREEN,
            &format!(
                "+{} {}   /   +{}%",
                payout,
                if payout == 1 { "feather" } else { "feathers" },
                payout * 25
            ),
        );
        self.text(
            718,
            290,
            16,
            TEXT,
            &format!(
                "Feather bonus: +{}% to +{}%",
                g.feathers * 25,
                (g.feathers + payout) * 25
            ),
        );
        self.text(718, 337, 18, 0xffac8a, "You reset");
        self.text(718, 364, 16, TEXT, "Egg balance, producers and realm tier.");
        self.text(718, 407, 18, GREEN, "You keep");
        for (j, s) in [
            "Clothes, honors and all permanent boosts,",
            "boss progress, records and feathers.",
        ]
        .iter()
        .enumerate()
        {
            self.text(718, 436 + j as i32 * 24, 15, TEXT, s)
        }
        let ready = payout > 0 && !g.busy();
        self.panel(
            720,
            504,
            345,
            57,
            if ready { 0x713052 } else { WOOD },
            if ready { GOLD } else { FADE },
        );
        self.text(
            741,
            539,
            17,
            TEXT,
            &if ready {
                "Confirm prestige and reset farm".into()
            } else if payout == 0 {
                format!("Earn {goal} eggs to unlock")
            } else {
                "Finish the current event first".into()
            },
        );
        self.panel(720, 584, 345, 48, WOOD, FADE);
        self.text(840, 614, 17, TEXT, "Go back");
    }
    // Esc backs out of a separate activity before it can request a quit.
    pub fn escape(&mut self, clock: f64) -> bool {
        if self.catch.take().is_some() || self.close_wardrobe() {
            return false;
        }
        if self.tab == MAIL {
            self.tab = 0;
            self.page = 0;
            return false;
        }
        if clock < self.quit_until {
            return true;
        }
        self.quit_until = clock + 4.;
        false
    }

    pub fn input(&mut self, g: &mut Game, p: &[Producer], items: &[Item], x: i32, y: i32) {
        self.quit_until = 0.;
        let hit = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
        if self.catch.is_some() {
            self.catch_input(g, x, y);
            return;
        }
        if self.wardrobe_open() {
            self.wardrobe_input(g, items, x, y);
            return;
        }
        if g.coop.remaining > 0. {
            let before = g.coop.wins;
            g.catch(p, x, y);
            if g.coop.wins > before {
                self.reactions.celebrate();
            }
            return;
        }
        if g.battle <= 0. && hit(27, 545, 64, 61) {
            self.tab = if self.tab == MAIL { 0 } else { MAIL };
            self.page = 0;
            return;
        }
        if !g.busy() && hit(605, 545, 64, 61) {
            self.catch = Some(crate::egg_catch::Round::new((g.play_secs * 1000.) as u32));
            return;
        }
        if (g.battle <= 0. && hit(546, 155, 118, 43))
            || (self.tab == 7
                && (hit(962, 77, 122, 34)
                    || (g.adventures.away(self.pet) && hit(700, 545, 384, 48))))
        {
            self.open_adventures(g);
            return;
        }
        if g.battle <= 0. && g.timer <= 0. && hit(32, 238, 117, 41) {
            self.scenery.paint(&mut self.backdrop, g, 0., true);
            self.wardrobe = Some(wardrobe::Wardrobe::new(&self.backdrop));
            return;
        }
        if g.battle <= 0. && hit(32, 191, 117, 41) {
            self.tab = 7;
            self.pet = g.coop.buddy.saturating_sub(1);
            return;
        }
        if g.battle <= 0. && hit(32, 94, 117, 43) {
            self.tab = 6;
            return;
        }
        if g.battle <= 0. && hit(32, 144, 117, 41) {
            g.hunt();
            if g.coop.remaining <= 0. {
                self.notify("Wait for the trial, rush or cooldown.".into())
            }
            return;
        }
        if hit(493, 17, 100, 40) {
            self.tab = 3;
            self.page = 0;
            return;
        }
        if g.payout() > 0 && g.battle <= 0. && hit(546, 99, 118, 48) {
            self.tab = 4;
            return;
        }
        if hit(18, 76, 660, 540) {
            let wins = (g.boss_wins, g.wins);
            self.reactions.tap(g, x, y);
            self.last = g.click(p);
            if wins != (g.boss_wins, g.wins) {
                self.reactions.celebrate();
            }
            return;
        }
        if hit(168, 626, 173, 60) {
            if g.battle > 0. {
                g.enrage()
            } else {
                g.fight(p)
            }
            return;
        }
        if hit(18, 626, 145, 58) {
            g.start()
        }
        if hit(352, 626, 326, 58) {
            if g.tier == MAX_TIER {
                self.notify("Final tier reached.".into())
            } else if g.eggs < g.goal() {
                self.notify("Bank the full cost to double production.".into())
            } else if self.confirm > 0. {
                g.upgrade();
                self.confirm = 0.;
                self.notify("New realm! All production doubled.".into())
            } else {
                self.confirm = 4.
            }
        }
        if hit(600, 17, 75, 37) {
            g.mute = !g.mute
        }
        for i in 0..3 {
            if hit(700 + i * 98, 18, 90, 44) {
                self.tab = i as usize;
                self.page = 0
            }
            if self.tab == 0 && hit(907 + i * 61, 77, 55, 32) {
                self.mode = i as usize
            }
        }
        if hit(994, 18, 90, 44) {
            self.tab = 5;
            self.choice = None;
            return;
        }
        if self.tab == ADVENTURES {
            self.adventure_input(g, p, x, y);
            return;
        }
        if self.tab == MAIL {
            self.mail_input(g, x, y);
            return;
        }
        if self.tab == 6 {
            for (i, look) in LOOKS.iter().enumerate() {
                if hit(
                    700 + (i % 2) as i32 * 196,
                    145 + (i / 2) as i32 * 46,
                    188,
                    42,
                ) {
                    if i < g.coop.unlocked() {
                        g.coop.look = i;
                    } else {
                        self.notify(format!("Win {} hunts to unlock {}", look.2, look.0));
                    }
                }
            }
            if hit(700, 530, 384, 74) {
                self.tab = 7;
                self.pet = g.coop.buddy.saturating_sub(1);
            }
            return;
        }
        if self.tab == 7 {
            for i in 0..12 {
                if hit(700 + i % 3 * 130, 143 + i / 3 * 62, 124, 57) {
                    self.pet = i as usize;
                    self.reactions.stop_preview();
                }
            }
            if self.pet < g.coop.flock() && !g.busy() && !g.adventures.away(self.pet) {
                if hit(700, 545, 124, 48) {
                    g.toggle_buddy(self.pet);
                    self.reactions.stop_preview();
                    if g.coop.buddy > 0 {
                        self.reactions.watch(self.pet);
                    }
                }
                if hit(984, 613, 90, 38) {
                    self.reactions.watch(self.pet);
                }
                if hit(830, 545, 254, 48) && g.coop.cost(self.pet).is_some() {
                    if g.train(self.pet) {
                        let step = g.coop.training[self.pet];
                        self.notify(format!(
                            "{} {}!",
                            CHICKS[self.pet].0,
                            if matches!(step, 5 | 11) {
                                "evolved"
                            } else {
                                "leveled up"
                            }
                        ));
                    } else {
                        self.notify("Earn more treats from taps and wins.".into());
                    }
                }
            }
            return;
        }
        if self.tab == 5 {
            for i in 0..NODES.len() {
                if hit(
                    700 + (i % 3) as i32 * 130,
                    199 + (i / 3) as i32 * 98,
                    124,
                    84,
                ) {
                    self.choice = Some(i);
                    return;
                }
            }
            if hit(700, 627, 384, 54) {
                if let Some(i) = self.choice {
                    if g.learn(i) {
                        self.notify(format!("Learned {}", NODES[i].0))
                    }
                }
            }
            return;
        }
        if self.tab == 3 {
            if hit(700, 628, 384, 57) {
                self.tab = 4;
            }
            return;
        }
        if self.tab == 4 {
            if hit(720, 584, 345, 48) {
                self.tab = 3;
            }
            if hit(720, 504, 345, 57) && g.payout() > 0 {
                g.collect(&self.honors);
                if g.prestige() {
                    self.tab = 3;
                    self.confirm = 0.;
                }
            }
            return;
        }
        if self.tab == 1 {
            for j in 0..5 {
                if hit(700 + j * 77, 77, 74, 32) {
                    self.filter = j as usize;
                    self.page = 0;
                }
            }
        }
        if self.tab == 2 {
            for j in 0..CATEGORIES.len() {
                if hit(700 + j as i32 * 65, 115, 60, 28) {
                    self.category = j;
                    self.page = 0;
                }
            }
            for j in 0..3 {
                if hit(817 + 90 * j, 77, 86, 32) {
                    self.honor_filter = j as usize;
                    self.page = 0;
                }
            }
        }
        if hit(700, 634, 100, 46) {
            self.page = self.page.saturating_sub(1)
        }
        if hit(983, 634, 101, 46) {
            let len = if self.tab == 2 {
                self.honor_ids(g).0.len()
            } else {
                self.listings(p).len()
            };
            if (self.page + 1) * 6 < len {
                self.page += 1
            }
        }
        if let Some(j) = Self::shop_row(x, y) {
            let i = self.page * 6 + j;
            if let Some(&id) = self.listings(p).get(i) {
                if self.tab == 0 {
                    g.buy(p, id, self.mode)
                } else {
                    self.shop_clothing(g, id, &items[id])
                }
            }
        }
    }
    pub fn draw(&mut self, g: &Game, p: &[Producer], items: &[Item], dt: f64, clock: f64) {
        self.message -= dt;
        self.reactions
            .tick(dt, g, self.tab == 7 && !self.wardrobe_open());
        self.confirm -= dt;
        self.recall = self
            .recall
            .and_then(|(route, left)| (left > dt).then_some((route, left - dt)));
        if g.tier != self.tier {
            (self.realm, self.backdrop, self.scenery) = Self::backdrop(g.tier);
            self.tier = g.tier
        }
        if self.wardrobe_open() {
            self.draw_wardrobe(g, items, clock);
            return;
        }
        self.scenery
            .paint(&mut self.backdrop, g, clock, self.catch.is_some());
        self.img.as_mut().copy_from_slice(self.backdrop.as_raw());
        if let Some(round) = self.catch.take() {
            self.catch_screen(g, &round, clock);
            self.catch = Some(round);
            return;
        }
        self.text(20, 52, 40, GOLD, "Egg Rush");
        self.text(
            215,
            45,
            19,
            TEXT,
            &format!("T{}   /   {}", g.tier, self.realm),
        );
        self.panel(
            493,
            17,
            100,
            40,
            if self.tab == 3 || self.tab == 4 {
                0x316059
            } else {
                WOOD
            },
            if g.payout() > 0 { GOLD } else { FADE },
        );
        self.text(
            507,
            43,
            17,
            if g.payout() > 0 { GOLD } else { TEXT },
            if g.payout() > 0 { "Stats  +" } else { "Stats" },
        );
        if cfg!(feature = "sound") {
            self.text(608, 43, 15, FADE, if g.mute { "Muted" } else { "Sound" })
        }
        let bounce = if g.gap < 0.15 {
            (18. * (g.gap * 21.).sin()) as i32
        } else {
            (clock * 3.).sin().round() as i32 * 2
        };
        let hover = if g.battle <= 0. && g.coop.remaining <= 0. {
            Self::shop_row(self.pointer.0, self.pointer.1)
                .and_then(|row| self.listings(p).get(self.page * 6 + row).copied())
        } else {
            None
        };
        let try_on = hover.filter(|_| self.tab == 1);
        if try_on != self.removed_preview {
            self.removed_preview = None;
        }
        let farm_hint = hover.filter(|_| self.tab == 0).and_then(farm::description);
        if g.battle > 0. {
            if g.boss_id() == 1 && g.hit_factor() == 0. {
                self.panel(240, 341, 216, 68, 0x2d1f42, 0xc79af2);
                self.text(284, 385, 24, 0xc79af2, "Vanished");
            } else {
                self.sprite(&boss(g.boss_id(), g.gap < 0.08), 190, 239 - bounce / 3, 6);
            }
            self.panel(111, 188, 473, 58, 0x241733, 0xec9462);
            self.text(126, 211, 17, GOLD, BOSSES[g.boss_id()].0);
            self.text(
                297,
                211,
                15,
                TEXT,
                &format!("{} / {} HP", rate(g.hp), fmt(g.max_hp)),
            );
            self.text(511, 211, 16, TEXT, &format!("{:.1}s", g.battle));
            self.rect(126, 221, 441, 13, WOOD);
            self.rect(126, 221, (441. * g.hp / g.max_hp) as i32, 13, 0xef5259);
        } else if let Some(i) = try_on {
            let mut layers = worn_layers(g, items);
            let preview = self.removed_preview != Some(i) && g.worn[items[i].slot] != items[i].id;
            if preview {
                layers[items[i].slot] = Some(&items[i]);
            }
            self.sprite(&dressed_hen(g.coop.look, layers, clock), 43, 322, 5);
            self.panel(89, 286, 160, 34, 0x241e35, GOLD);
            self.label(
                (89, 309, 160),
                16,
                GOLD,
                if preview {
                    "Try-on preview"
                } else {
                    "Wearing now"
                },
                true,
            );
        } else {
            self.draw_flock(g, items, bounce, clock);
        }
        self.panel(161, 92, 374, 88, 0x231e35, 0xdbab64);
        self.text(
            187,
            134,
            36,
            TEXT,
            &format!(
                "{} {}",
                fmt(g.eggs),
                if g.eggs.floor() == 1. { "egg" } else { "eggs" }
            ),
        );
        self.text(
            188,
            163,
            17,
            GOLD,
            &format!("{} / sec     +{} / tap", rate(g.eps(p)), rate(g.tap(p))),
        );
        if g.payout() > 0 && g.battle <= 0. && g.coop.remaining <= 0. {
            self.panel(546, 99, 118, 48, 0x754078, GOLD);
            self.text(559, 129, 18, GOLD, "Prestige");
        }
        if g.battle <= 0. {
            if g.coop.remaining <= 0. {
                self.adventure_button(g, clock);
                self.activity_buttons(g);
            }
            self.panel(
                32,
                94,
                117,
                43,
                if self.tab == 6 { 0x225342 } else { WOOD },
                GOLD,
            );
            for (i, c) in [0xf77a94, 0xffcf55, 0x66edb9, 0x9996fb].iter().enumerate() {
                self.rect(42 + i as i32 * 5, 106, 5, 18, *c)
            }
            self.text(69, 122, 17, TEXT, "Colors");
            self.panel(32, 191, 117, 41, 0x204846, GREEN);
            self.text(61, 218, 17, TEXT, "Flock");
            if g.timer <= 0. && g.coop.remaining <= 0. {
                self.panel(32, 238, 117, 41, 0x50335a, 0xe7adef);
                self.text(44, 265, 17, TEXT, "Wardrobe");
            }
            self.panel(32, 144, 117, 41, 0x37436b, 0xffcf55);
            self.text(
                46,
                170,
                16,
                GOLD,
                &if g.coop.remaining > 0. {
                    format!("{:.1}s", g.coop.remaining)
                } else if g.coop.cooldown > 0. {
                    format!("Wait {:.0}s", g.coop.cooldown.ceil())
                } else {
                    "Egg hunt".into()
                },
            );
        }
        if g.streak > 0 && g.battle > 0. {
            self.panel(38, 99, 106, 38, WOOD, GOLD);
            self.text(48, 124, 15, TEXT, &format!("Streak {}", g.streak))
        }
        if g.gap < 0.55 && g.taps > 0 && g.battle <= 0. {
            let y = 346 - (g.gap * 155.) as i32;
            self.text(491, y + 2, 29, WOOD, &format!("+{}", fmt(self.last)));
            self.text(489, y, 29, TEXT, &format!("+{}", fmt(self.last)));
            self.rect(437, y + 12, 18, 27, 0xfffcde);
            self.rect(433, y + 19, 26, 17, 0xfffcde)
        }
        if g.battle > 0. {
            let color = if g.hit_factor() < 1. {
                0xff976c
            } else if g.hit_factor() > 1. {
                GREEN
            } else {
                GOLD
            };
            self.panel(79, 532, 538, 73, 0x211c33, color);
            self.text(100, 560, 19, color, &g.cue());
        } else {
            self.panel(99, 551, 498, 48, 0x211c33, 0xbd8652);
        }
        if g.coop.remaining > 0. {
            let (x, y) = g.coop.target();
            let pulse = (clock * 6.).sin().mul_add(5., 40.) as i32;
            for d in [-1, 1] {
                let u = x + d * pulse;
                self.rect(u - 6, y - 2, 13, 4, 0xfff394);
                self.rect(u - 2, y - 7, 4, 14, 0xfff394);
            }
            self.sprite(&golden_egg(), x - 33, y - 37, 3);
        }
        let hint = if clock < self.quit_until {
            "Quit Egg Rush? Press Esc again to save and exit.".into()
        } else if g.coop.remaining > 0. {
            format!(
                "Catch the golden egg!     {} / 5     {:.1}s left",
                g.coop.caught, g.coop.remaining
            )
        } else if g.battle > 0. {
            format!(
                "{}   {} damage per tap   /   Space or click",
                if g.fury > 0. { "Fury!" } else { "Attack!" },
                rate(g.damage(p))
            )
        } else if g.timer > 0. {
            format!(
                "Tap!   {} / {}      {:.1}s left",
                g.hits,
                g.target(),
                g.timer
            )
        } else if g.rush > 0. {
            format!("Golden rush!   3x production   {:.0}s", g.rush.ceil())
        } else if self.message > 0. {
            self.notice.clone()
        } else if let Some(description) = farm_hint {
            description.into()
        } else if g.streak > 0 {
            format!(
                "{}x tap power   /   Keep tapping to build your streak!",
                g.streak_multiplier()
            )
        } else if self.tab == 1 {
            "Hover to try on clothes. Open Wardrobe to see yours.".into()
        } else {
            "Tap the hen or press Space to lay eggs".into()
        };
        if g.battle > 0. {
            self.text(100, 589, 18, TEXT, &hint);
        } else {
            self.label((109, 582, 478), 18, TEXT, &hint, true);
        }
        self.panel(18, 628, 143, 57, 0x823345, 0xed9d55);
        self.text(29, 653, 17, TEXT, "Knight's trial");
        self.text(
            29,
            674,
            13,
            GOLD,
            &format!("{}s  /  {} won", g.trial_seconds(), g.wins),
        );
        self.panel(
            168,
            628,
            173,
            57,
            if g.fury > 0. && g.battle > 0. {
                0x9e3929
            } else {
                0x5c305a
            },
            GOLD,
        );
        let (action, desc) = if g.battle > 0. {
            (
                "Fury  3x",
                if g.fury > 0. {
                    format!("Active  {:.1}s", g.fury)
                } else if g.cooldown > 0. {
                    format!(
                        "Ready in {:.1}s",
                        g.cooldown / if g.boss_id() == 5 { 0.6 } else { 1. }
                    )
                } else {
                    "Click to boost!".into()
                },
            )
        } else {
            (
                "Fight boss",
                if g.timer > 0. || g.rush > 0. {
                    "After trial / rush".into()
                } else {
                    BOSSES[g.boss_id()].0.into()
                },
            )
        };
        self.text(181, 653, 18, TEXT, action);
        self.text(181, 674, 14, GOLD, &desc);
        self.panel(351, 628, 327, 57, 0x253448, GOLD);
        self.text(
            364,
            653,
            19,
            GOLD,
            if g.tier == MAX_TIER {
                "Final realm"
            } else if self.confirm > 0. {
                "Click again to spend eggs"
            } else {
                "Upgrade realm    2x boost"
            },
        );
        self.text(
            364,
            674,
            14,
            TEXT,
            &if g.tier == MAX_TIER {
                format!("Tier {} complete", g.tier)
            } else {
                format!(
                    "{} / {} eggs    >    T{}",
                    fmt(g.eggs),
                    fmt(g.goal()),
                    g.tier + 1
                )
            },
        );
        self.rect(
            353,
            680,
            if g.tier == MAX_TIER {
                322
            } else {
                (322. * (g.eggs / g.goal()).min(1.)) as i32
            },
            4,
            GREEN,
        );
        for (i, name) in ["Farm", "Clothes", "Honors", "Skills"].iter().enumerate() {
            let x = 700 + i as i32 * 98;
            let active = self.tab == if i == 3 { 5 } else { i };
            self.panel(x, 18, 90, 44, if active { GOLD } else { WOOD }, 0xb28555);
            self.text(x + 13, 47, 17, if active { BG } else { TEXT }, name)
        }
        if self.tab == ADVENTURES {
            self.adventure_panel(g, p, clock);
            return;
        }
        if self.tab == MAIL {
            self.mail_panel(g);
            return;
        }
        if self.tab == 7 {
            self.flock(g);
            return;
        }
        if self.tab == 6 {
            self.colors(g, clock);
            return;
        }
        if self.tab == 5 {
            self.skill_tree(g);
            return;
        }
        if self.tab == 3 {
            self.stats(g, p, items);
            return;
        }
        if self.tab == 4 {
            self.prestige_panel(g);
            return;
        }
        let (honors, earned) = if self.tab == 2 {
            self.honor_ids(g)
        } else {
            (Vec::new(), 0)
        };
        let ids = if self.tab == 2 {
            &honors
        } else {
            self.listings(p)
        };
        let len = ids.len();
        let page = self.page.min(len.saturating_sub(1) / 6);
        let shown = &ids[page * 6..len.min((page + 1) * 6)];
        let mut rows = [0; 6];
        let rows = &mut rows[..shown.len()];
        rows.copy_from_slice(shown);
        self.page = page;
        match self.tab {
            0 => {
                self.text(702, 98, 17, TEXT, "2x every 10 owned");
                for (i, label) in ["x1", "x10", "Max"].iter().enumerate() {
                    let x = 907 + i as i32 * 61;
                    self.panel(
                        x,
                        77,
                        55,
                        32,
                        WOOD,
                        if self.mode == i { GOLD } else { 0x5b4554 },
                    );
                    self.text(x + 10, 99, 15, TEXT, label)
                }
            }
            1 => {
                for (j, title) in CLOTHES_FILTERS.iter().enumerate() {
                    let x = 700 + j as i32 * 77;
                    self.panel(
                        x,
                        77,
                        74,
                        32,
                        WOOD,
                        if self.filter == j { GOLD } else { 0x5b4554 },
                    );
                    self.text(
                        x + 11,
                        99,
                        15,
                        if self.filter == j { GOLD } else { TEXT },
                        title,
                    );
                }
            }
            _ => {
                self.text(
                    702,
                    99,
                    17,
                    GOLD,
                    &format!("{} / {}", earned, self.honors.len()),
                );
                for (j, label) in ["All", "Closest", "Earned"].iter().enumerate() {
                    let x = 817 + 90 * j as i32;
                    let selected = j == self.honor_filter;
                    self.panel(x, 77, 86, 32, WOOD, if selected { GOLD } else { 0x5b4554 });
                    self.text(x + 12, 99, 15, if selected { GOLD } else { TEXT }, label)
                }
                for (j, name) in CATEGORIES.iter().enumerate() {
                    let x = 700 + j as i32 * 65;
                    let active = self.category == j;
                    self.panel(
                        x,
                        115,
                        60,
                        28,
                        if active { GOLD } else { WOOD },
                        if active { GOLD } else { 0x5b4554 },
                    );
                    self.text(x + 9, 134, 14, if active { BG } else { TEXT }, name);
                }
                if len == 0 {
                    self.text(
                        705,
                        180,
                        18,
                        TEXT,
                        if self.honor_filter == 1 {
                            "All matching honors earned!"
                        } else {
                            "No matching honors earned yet."
                        },
                    )
                }
            }
        }
        for (j, &i) in rows.iter().enumerate() {
            let y = if self.tab == 2 {
                149 + j as i32 * 81
            } else {
                122 + j as i32 * 85
            };
            let (title, sub, right, active) = match self.tab {
                0 => {
                    let (n, c) = g.quote(p, i, self.mode);
                    (
                        format!("{}   Lv. {}", p[i].name, g.n[i]),
                        format!("+{} / sec each", rate(g.unit(p, i))),
                        format!("{}  x{}", fmt(c), n),
                        g.eggs >= c,
                    )
                }
                1 => {
                    let v = &items[i];
                    let own = g.owned.contains(&v.id);
                    (
                        v.name.clone(),
                        format!("{}   /   T{}", SLOTS[v.slot], v.tier),
                        if g.tier < v.tier && !own {
                            format!("T{} locked", v.tier)
                        } else if g.worn[v.slot] == v.id {
                            "Remove".into()
                        } else if own {
                            "Wear".into()
                        } else {
                            format!("Buy {}", fmt(v.cost))
                        },
                        own || (g.tier >= v.tier && g.eggs >= v.cost),
                    )
                }
                _ => {
                    let h = &self.honors[i];
                    let done = h.earned(g);
                    (
                        h.title.clone(),
                        format!(
                            "{}   {} / {}",
                            h.label,
                            fmt(if done { h.goal } else { h.value(g) }),
                            fmt(h.goal)
                        ),
                        if done {
                            "Earned".into()
                        } else {
                            format!("{}%", (100. * h.progress(g)).floor() as u32)
                        },
                        done,
                    )
                }
            };
            let hovering = hover == Some(i);
            self.panel(
                700,
                y,
                384,
                78,
                if active { 0x253d40 } else { 0x30273b },
                if hovering {
                    GOLD
                } else if active {
                    0x61b18c
                } else {
                    0x594457
                },
            );
            self.panel(711, y + 12, 54, 54, 0x1e1b30, 0x815b49);
            if self.tab == 1 {
                self.garment(&items[i], 738, y + 39, 50, 50);
                if hovering {
                    self.shop_details(g, items, i);
                }
            } else if self.tab == 0 {
                self.sprite(&building(i), 714, y + 14, 2);
            } else {
                let c = if active { GOLD } else { 0x846777 };
                for offset in [0, 14] {
                    self.rect(
                        726 + offset,
                        y + 37,
                        10,
                        20,
                        if active { 0xd34454 } else { 0x57455b },
                    );
                }
                self.rect(722, y + 25, 32, 19, c);
                self.rect(728, y + 19, 20, 31, c);
                self.rect(725, y + 22, 26, 25, c);
                self.rect(735, y + 25, 6, 19, WOOD);
                self.rect(729, y + 31, 18, 6, WOOD);
                let width = (295. * self.honors[i].progress(g)) as i32;
                self.rect(777, y + 65, 295, 4, BG);
                self.rect(777, y + 65, width, 4, if active { GREEN } else { GOLD });
            }
            self.text(
                777,
                y + 33,
                if title.len() > 18 { 15 } else { 18 },
                TEXT,
                &title,
            );
            self.text(777, y + 55, if self.tab == 2 { 14 } else { 15 }, FADE, &sub);
            self.text(
                974,
                if self.tab == 2 { y + 32 } else { y + 45 },
                if right.len() > 12 { 12 } else { 15 },
                if active { GREEN } else { GOLD },
                &right,
            )
        }
        self.panel(700, 637, 100, 43, WOOD, 0x755543);
        self.text(717, 665, 16, TEXT, "< Prev");
        self.text(
            848,
            665,
            17,
            FADE,
            &format!("{} / {}", self.page + 1, len.div_ceil(6).max(1)),
        );
        self.panel(983, 637, 101, 43, WOOD, 0x755543);
        self.text(1002, 665, 16, TEXT, "Next >");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escape_requires_a_second_press_after_leaving_activities() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(0, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            ..Default::default()
        };
        assert!(!ui.escape(0.));
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/quit.png").unwrap();
        assert!(!ui.escape(4.1)); // The first prompt expired.
        ui.input(&mut g, &p, &items, 835, 39);
        assert!(!ui.escape(4.2)); // The tab click cancelled the prompt.
        ui.input(&mut g, &p, &items, 70, 258);
        assert!(ui.wardrobe_open());
        assert!(!ui.escape(4.3));
        assert!(!ui.wardrobe_open());
        assert_eq!(ui.tab, 1);
        assert!(!ui.escape(4.4));
        assert!(ui.escape(4.5));
    }

    #[test]
    fn categories_partition_catalog_and_combine_with_status() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(0, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            taps: 20,
            ..Default::default()
        };
        ui.tab = 2;
        let mut all = vec![];
        for category in 1..CATEGORIES.len() {
            ui.input(&mut g, &p, &items, 710 + 65 * category as i32, 125);
            assert_eq!(ui.category, category);
            let (ids, _) = ui.honor_ids(&g);
            assert!(!ids.is_empty());
            all.extend(ids)
        }
        all.sort_unstable();
        assert_eq!(all, (0..ui.honors.len()).collect::<Vec<_>>());
        ui.input(&mut g, &p, &items, 905, 125);
        for filter in [1, 2] {
            ui.input(&mut g, &p, &items, 825 + filter * 90, 90);
            let (ids, _) = ui.honor_ids(&g);
            assert!(!ids.is_empty());
            assert!(ids
                .iter()
                .all(|&id| ui.honors[id].category() == 3
                    && ui.honors[id].earned(&g) == (filter == 2)));
        }
    }
}

// Generate the artist's coordinate sheet from the actual game sprite. This
// keeps the guide aligned if the hen's proportions change in a later edition.
#[test]
fn clothing_sheet() {
    let mut ui = Ui::new(0, &[]);
    ui.rect(0, 0, 1100, 700, BG);
    ui.text(38, 45, 29, GOLD, "Hen pixel guide");
    ui.text(345, 43, 17, FADE, "48 columns   /   44 rows");
    let base = hen(&Game::default(), &[], 0.);
    for x in 0..48 {
        if x % 4 == 0 {
            ui.text(52 + x * 13, 82, 13, GREEN, &x.to_string());
        }
        for y in 0..44 {
            if x == 0 && y % 4 == 0 {
                ui.text(24, 101 + y * 13, 13, GREEN, &y.to_string());
            }
            let [r, g, b, a] = base.get_pixel(x as u32, y as u32).0;
            let color = if a != 0 {
                u32::from_be_bytes([0, r, g, b])
            } else if (x / 4 + y / 4) % 2 == 0 {
                0x342d4a
            } else {
                0x29233b
            };
            ui.rect(52 + x * 13, 91 + y * 13, 12, 12, color);
        }
    }
    ui.panel(703, 32, 368, 633, 0x262039, 0x675573);
    ui.text(725, 78, 26, GOLD, "Star Wizard");
    ui.text(725, 111, 17, TEXT, "25-hat-StarWizard-t0.pix");
    let it = item(
        "25-hat-StarWizard-t0",
        include_str!("../clothing-kit/25-hat-StarWizard-t0.pix"),
    )
    .unwrap();
    let mut model = Game::default();
    model.worn[3] = it.id.clone();
    ui.sprite(&hen(&model, &[it], 0.), 720, 117, 7);
    ui.text(725, 472, 18, GREEN, "starwizard 4 0");
    ui.text(725, 501, 15, TEXT, "Start at column 4, row 0.");
    ui.text(725, 526, 15, TEXT, "Move right one cell per character.");
    for (i, c) in [0x30203e, 0x493599, 0x7862e3, 0xb393ff, 0xffc03d, 0xfff1a6]
        .into_iter()
        .enumerate()
    {
        let x = 726 + i as i32 * 54;
        ui.rect(x, 548, 42, 32, c);
        ui.text(x + 15, 602, 16, TEXT, &i.to_string());
    }
    ui.text(
        725,
        636,
        15,
        FADE,
        "A dot leaves the original pixel visible.",
    );
    ui.img.save("target/guide.png").unwrap();
}
