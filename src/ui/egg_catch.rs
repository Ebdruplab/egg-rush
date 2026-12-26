use super::*;
use crate::egg_catch::{Kind, Phase, Round, BASKETS, LANES, RIM, SECONDS};

const SKY: u32 = 0x9bdcff;
const PINK: u32 = 0xff9cb5;

impl Ui {
    #[cfg(feature = "sound")]
    pub fn catch_count(&self) -> u32 {
        self.catch.as_ref().map_or(0, |round| round.score.caught)
    }

    pub fn space_target(&self) -> (i32, i32) {
        if self.catch.is_some() {
            (890, 574)
        } else {
            (340, 350)
        }
    }

    pub fn advance_catch(&mut self, g: &mut Game, p: &[Producer], dt: f64, direction: i32) -> bool {
        self.catch
            .as_mut()
            .is_some_and(|round| round.advance(g, p, dt, self.pointer.0, direction))
    }

    pub(super) fn catch_input(&mut self, g: &mut Game, x: i32, y: i32) {
        if (914..1084).contains(&x) && (18..62).contains(&y) {
            self.catch = None;
            return;
        }
        if (700..1084).contains(&x) && (623..685).contains(&y) {
            g.basket.style = (g.basket.style + 1) % (1 + g.mail.stamps() / 4);
        }
        if (700..1084).contains(&x) && (545..605).contains(&y) {
            let round = self.catch.as_mut().unwrap();
            if matches!(round.phase, Phase::Finished(_)) {
                *round = Round::new((g.play_secs * 1000.) as u32);
            }
            round.start();
        }
    }

    // Keep game input and score independent of refresh rate. Rendering only
    // reads the round, including after its one-time payout.
    pub(super) fn catch_screen(&mut self, g: &Game, round: &Round, clock: f64) {
        let playing = matches!(round.phase, Phase::Playing);
        let style = g.basket.style;
        let score = round.score;
        self.text(20, 52, 40, GOLD, "Egg Catch");
        self.text(
            247,
            45,
            17,
            TEXT,
            "Move the basket with your mouse or arrow keys",
        );
        self.panel(914, 18, 170, 44, WOOD, FADE);
        self.label(
            (914, 47, 170),
            17,
            TEXT,
            if playing {
                "Leave round"
            } else {
                "Back to farm"
            },
            true,
        );
        // The flock perches above the five drop lanes.
        self.rect(18, 162, 660, 17, 0x54283a);
        self.rect(18, 165, 660, 8, 0xa6543d);
        self.rect(18, 165, 660, 3, 0xffbd63);
        for i in 0..15 {
            let x = 33 + i * 43;
            let col = [0xe85165, 0xffbf47, 0x42c3b0, 0x895bbf][i as usize % 4];
            for j in 0..6 {
                self.rect(x + 3 * j, 179 + j * 3, 33 - j * 6, 3, col);
            }
        }
        for (i, &x) in LANES.iter().enumerate() {
            let active = round.drops.iter().find(|d| {
                d.lane == i && playing && (d.start - 0.33..d.start + 0.18).contains(&round.elapsed)
            });
            let jump = if active.is_some() {
                9
            } else {
                ((clock * 3. + i as f64).sin() * 2.).round() as i32
            };
            let id = [1, 3, 0, 2, 4][i];
            let face = if active.is_some() {
                personality::Face::Happy
            } else {
                personality::Face::Normal
            };
            self.sprite(
                &expressive_chick(id, g.coop.training[id], face),
                x - 37,
                90 - jump,
                3,
            );
            self.rect(x - 24, 172, 8, 4, 0xe88444);
        }
        // Visual landing marks are directly below the falling eggs.
        for drop in &round.drops {
            if let Some(y) = drop.y(round.elapsed) {
                let x = LANES[drop.lane];
                let tint = match drop.kind {
                    Kind::Gold => GOLD,
                    Kind::Rotten => 0x905890,
                    Kind::White => TEXT,
                };
                let radius = 7 + (y - 196) / 21;
                self.rect(x - radius, RIM + 12, radius * 2, 5, WOOD);
                self.rect(x - radius + 3, RIM + 12, radius * 2 - 6, 3, tint);
                self.sprite(&fair::egg(drop.kind), x - 22, y - 45, 3);
                if drop.kind == Kind::Gold {
                    for side in [-1, 1] {
                        let u = x + side * 30;
                        let v = y - 24 + (side as f64 * (clock * 11.).sin() * 9.) as i32;
                        self.rect(u - 6, v - 1, 13, 3, 0xfffa99);
                        self.rect(u - 1, v - 6, 3, 13, 0xfffa99);
                    }
                }
            }
        }
        let bx = round.basket.round() as i32;
        let bob = round.feedback.map_or(
            0,
            |(_, when, _)| if round.elapsed - when < 0.12 { 4 } else { 0 },
        );
        self.rect(bx - 52, RIM + 50, 104, 8, 0x795335);
        self.sprite(&fair::basket(style), bx - 62, RIM - 16 + bob, 4);
        if let Some((x, time, text)) = round.feedback {
            let age = round.elapsed - time;
            if age < 0.48 && playing {
                let y = 439 - (age * 80.) as i32;
                self.panel(x - 60, y, 120, 33, BG, WOOD);
                self.label(
                    (x - 60, y + 23, 120),
                    17,
                    if text.contains('+') { GOLD } else { PINK },
                    text,
                    true,
                );
            }
        }
        match round.phase {
            Phase::Ready => {
                self.panel(125, 260, 446, 145, 0x27223c, GOLD);
                self.label((125, 304, 446), 31, GOLD, "Ready, steady, catch!", true);
                self.label(
                    (125, 338, 446),
                    18,
                    TEXT,
                    "Catch the eggs. Dodge the purple ones.",
                    true,
                );
                self.label(
                    (125, 377, 446),
                    18,
                    GREEN,
                    "Press Space or choose Start round",
                    true,
                );
            }
            Phase::Finished(prize) => {
                self.panel(132, 244, 432, 180, 0x27223c, GOLD);
                self.label(
                    (132, 289, 432),
                    30,
                    GOLD,
                    if prize.record {
                        "New personal best!"
                    } else {
                        "Round complete!"
                    },
                    true,
                );
                self.label(
                    (132, 327, 432),
                    20,
                    TEXT,
                    &format!(
                        "{} points    /    Best combo {}",
                        score.points, score.longest
                    ),
                    true,
                );
                self.label(
                    (132, 362, 432),
                    19,
                    GREEN,
                    &format!(
                        "+{} eggs    +{} {}",
                        fmt(prize.eggs),
                        prize.treats,
                        if prize.treats == 1 { "treat" } else { "treats" }
                    ),
                    true,
                );
                self.label(
                    (132, 397, 432),
                    16,
                    FADE,
                    if g.mail.waiting() > 0 {
                        "Flock mail is ready back on the farm!"
                    } else {
                        "Rewards added to your farm"
                    },
                    true,
                );
            }
            Phase::Playing => {}
        }
        let seconds = SECONDS - round.elapsed;
        self.panel(18, 628, 660, 57, 0x29233b, 0x705568);
        self.text(34, 663, 19, TEXT, &format!("{seconds:.1}s"));
        self.rect(115, 649, 544, 15, BG);
        self.rect(
            115,
            649,
            (544. * seconds / SECONDS).round() as i32,
            15,
            if seconds < 5. { PINK } else { GREEN },
        );
        self.panel(700, 75, 384, 145, 0x282239, 0x725878);
        for (x, label, value, color) in [
            (715, "Score", score.points, GOLD),
            (837, "Combo", score.chain, GREEN),
            (954, "Best", g.basket.best, SKY),
        ] {
            self.label((x, 108, 110), 16, FADE, label, true);
            self.label((x, 151, 110), 35, color, &value.to_string(), true);
        }
        self.rect(716, 167, 352, 2, 0x57455b);
        self.label(
            (708, 198, 368),
            16,
            TEXT,
            &format!(
                "{} caught     /     {} gold     /     {} treats",
                score.caught,
                score.gold,
                g.treats()
            ),
            true,
        );
        self.panel(700, 231, 384, 236, 0x30273b, 0x705568);
        for (i, (kind, title, note, color)) in [
            (Kind::White, "Fresh egg", "+1 point", TEXT),
            (Kind::Gold, "Golden egg", "+3 points", GOLD),
            (
                Kind::Rotten,
                "Rotten egg",
                "Lose 2 points and your combo",
                PINK,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 244 + i as i32 * 58;
            self.sprite(&fair::egg(kind), 723, y + 5, 2);
            self.text(775, y + 20, 18, color, title);
            self.text(775, y + 41, 15, FADE, note);
        }
        self.label(
            (704, 446, 376),
            16,
            GREEN,
            "Every 5 in a row scores 2 extra points",
            true,
        );
        for (i, target) in [12, 25].into_iter().enumerate() {
            let x = 700 + 196 * i as i32;
            let won = score.points >= target;
            self.panel(
                x,
                479,
                188,
                52,
                if won { 0x204846 } else { 0x29233b },
                if won { GREEN } else { 0x655168 },
            );
            self.label(
                (x, 510, 188),
                16,
                if won { GREEN } else { TEXT },
                &format!("{target} pts    +1 treat"),
                true,
            );
            self.rect(
                x + 3,
                523,
                (182 * score.points.min(target) / target) as i32,
                4,
                GREEN,
            );
        }
        self.panel(
            700,
            545,
            384,
            60,
            if playing { 0x29233b } else { 0x74324a },
            if playing { 0x655168 } else { GOLD },
        );
        self.label(
            (700, 582, 384),
            20,
            if playing { SKY } else { GOLD },
            match round.phase {
                Phase::Ready => "Start round    /    Space",
                Phase::Playing => "Move with mouse, A / D or arrows",
                Phase::Finished(_) => "Play again    /    Space",
            },
            true,
        );
        let can_switch = g.mail.stamps() >= 4;
        if can_switch {
            self.panel(700, 623, 384, 62, 0x29233b, GREEN);
        }
        self.sprite(&fair::basket(style), 708, 636, 2);
        self.text(787, 646, 17, GOLD, &format!("{} basket", BASKETS[style]));
        self.text(
            787,
            670,
            15,
            FADE,
            if can_switch {
                "Click to switch baskets"
            } else {
                "Collect stamps in Flock mail"
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::Task;

    fn setup() -> (Game, Ui, Vec<Producer>, Vec<Item>) {
        let p = producers();
        let items = clothes();
        let ui = Ui::new(0, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            gap: 5.,
            eggs: 2500.,
            play_secs: 1.42,
            ..Default::default()
        };
        g.n[0] = 12;
        g.n[9] = 1;
        g.n[10] = 1;
        g.coop.wins = 8;
        g.coop.buddy = 2;
        (g, ui, p, items)
    }

    #[test]
    fn basket_unlock_selection_and_reload() {
        let (mut g, mut ui, p, items) = setup();
        g.mail.replies = [1, 1, 1];
        g.mail.record(Task::Streak, 20);
        ui.input(&mut g, &p, &items, 49, 566);
        ui.input(&mut g, &p, &items, 1000, 244);
        assert_eq!((g.mail.stamps(), g.basket.style), (4, 1));
        ui.input(&mut g, &p, &items, 634, 575);
        for expected in [0, 1] {
            ui.input(&mut g, &p, &items, 800, 640);
            assert_eq!(
                Game::decode(&g.encode(), &p).unwrap().basket.style,
                expected
            );
        }
    }

    #[test]
    fn mail_clicks_pay_once_and_never_tap_the_farm() {
        let (mut g, mut ui, p, items) = setup();
        g.mail.record(Task::Tap, 25);
        g.mail.record(Task::Catch, 5);
        ui.input(&mut g, &p, &items, 49, 566);
        assert_eq!(ui.tab, MAIL);
        ui.draw(&g, &p, &items, 0.01, 0.5);
        ui.img.save("target/mail.png").unwrap();
        let treats = g.treats();
        for _ in 0..2 {
            ui.input(&mut g, &p, &items, 1000, 244);
        }
        assert_eq!(g.treats(), treats + 1);
        assert_eq!(g.mail.stamps(), 1);
        assert_eq!(g.taps, 0);
        g.mail.replies = [2, 1, 1];
        g.basket.style = 1;
        g.mail.progress = [6, 1, 2];
        ui.draw(&g, &p, &items, 0.8, 1.3);
        ui.img.save("target/mail-stamps.png").unwrap();
        assert!(!ui.escape(1.3));
        assert_eq!(ui.tab, 0);
        ui.draw(&g, &p, &items, 3., 4.3);
        ui.img.save("target/fair-farm.png").unwrap();
    }

    #[test]
    fn egg_catch_controls_rewards_and_background_production() {
        let (mut g, mut ui, p, items) = setup();
        assert!(g.send(0, 0));
        ui.input(&mut g, &p, &items, 634, 575);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/catch-start.png").unwrap();
        let (x, y) = ui.space_target();
        ui.input(&mut g, &p, &items, x, y);
        let old = g.eggs;
        ui.advance_catch(&mut g, &p, 0.12, -1);
        assert!(ui.catch.as_ref().unwrap().basket < 348.);
        let mut paid = 0;
        for i in 1..=1200 {
            let round = ui.catch.as_ref().unwrap();
            if let Some(drop) = round.drops.iter().find(|d| d.impact > round.elapsed) {
                let offset = usize::from(drop.kind == Kind::Rotten);
                ui.pointer.0 = LANES[(drop.lane + offset) % LANES.len()];
            }
            g.tick(&p, 1. / 60.);
            paid += usize::from(ui.advance_catch(&mut g, &p, 1. / 60., 0));
            if [297, 500, 711, 891].contains(&i) {
                ui.draw(&g, &p, &items, 1. / 60., i as f64 / 60.);
                ui.img.save(format!("target/catch-{i}.png")).unwrap();
            }
        }
        ui.draw(&g, &p, &items, 1. / 60., 20.);
        ui.img.save("target/catch-result.png").unwrap();
        assert_eq!(
            (paid, g.basket.best, g.basket.treats, g.taps),
            (1, 36, 2, 0)
        );
        assert!(g.mail.ready(2));
        assert!(g.eggs > old + 19. * g.eps(&p));
        assert!(g.adventures.trips[0].unwrap().remaining < 41.);
        ui.input(&mut g, &p, &items, x, y);
        assert!(matches!(ui.catch.as_ref().unwrap().phase, Phase::Playing));
        assert!(!ui.escape(20.));
        assert_eq!(ui.space_target(), (340, 350));
        assert!(ui.catch.is_none());
        assert_eq!(g.basket.treats, 2);
        g.start();
        ui.input(&mut g, &p, &items, 634, 575);
        assert!(ui.catch.is_none());
    }
}
