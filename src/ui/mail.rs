use super::*;
use crate::{egg_catch::BASKETS, mail::SLOTS};

const TOP: i32 = 142;
const STEP: i32 = 141;
const PAPER: u32 = 0xffdba0;

impl Ui {
    pub(super) fn activity_buttons(&mut self, g: &Game) {
        let waiting = g.mail.waiting();
        let ready = waiting > 0;
        self.panel(
            27,
            545,
            64,
            61,
            if self.tab == MAIL || ready {
                0x204846
            } else {
                0x402d49
            },
            if ready { GREEN } else { PAPER },
        );
        self.sprite(&fair::envelope(ready), 42, 551, 2);
        self.label((27, 596, 64), 15, TEXT, "Mail", true);
        if ready {
            self.panel(70, 538, 25, 24, 0x9b304b, GOLD);
            self.label((70, 555, 25), 14, TEXT, &waiting.to_string(), true);
        }
        if !g.busy() {
            self.panel(605, 545, 64, 61, 0x2d3456, 0xffcb70);
            // The mini basket sits under a small egg.
            self.rect(630, 555, 12, 12, 0xffedcd);
            self.rect(633, 552, 6, 16, 0xffedcd);
            self.sprite(&fair::basket(g.basket.style), 621, 561, 1);
            self.label((605, 596, 64), 15, TEXT, "Catch", true);
        }
    }

    pub(super) fn mail_input(&mut self, g: &mut Game, x: i32, y: i32) {
        if !(966..1074).contains(&x) {
            return;
        }
        for i in 0..SLOTS {
            let top = TOP + i as i32 * STEP + 85;
            if (top..top + 38).contains(&y) {
                let name = CHICKS[g.mail.sender(i)].0;
                let old = g.mail.stamps() / 4;
                if g.mail.reply(i) {
                    let style = g.mail.stamps() / 4;
                    if style > old {
                        g.basket.style = style;
                    }
                    if !g.busy() {
                        self.reactions.celebrate();
                    }
                    self.notify(if style > old {
                        format!("{} basket unlocked!   +1 treat", BASKETS[style])
                    } else {
                        format!("{name} sent you a treat!")
                    });
                }
                return;
            }
        }
    }

    pub(super) fn mail_panel(&mut self, g: &Game) {
        self.text(702, 104, 27, GOLD, "Flock mail");
        self.label(
            (901, 101, 181),
            16,
            GREEN,
            &format!("{} treats", g.treats()),
            true,
        );
        self.text(
            702,
            128,
            15,
            FADE,
            "Each reply earns a treat and brings a new letter.",
        );
        for i in 0..SLOTS {
            let y = TOP + i as i32 * STEP;
            let id = g.mail.sender(i);
            let request = g.mail.letter(i);
            let ready = g.mail.ready(i);
            let color = if ready { GREEN } else { CHICKS[id].1 };
            self.panel(
                700,
                y,
                384,
                132,
                if ready { 0x253d40 } else { 0x30273b },
                if ready { GREEN } else { 0x705568 },
            );
            // Small perforations along the postage stamp.
            self.rect(712, y + 12, 58, 60, PAPER);
            self.rect(715, y + 15, 52, 54, 0x322940);
            for k in 0..7 {
                for dx in [711, 768] {
                    self.rect(dx, y + 16 + k * 8, 4, 4, 0x30273b);
                }
            }
            self.sprite(&hatchling(id, g.coop.training[id]), 716, y + 17, 2);
            self.text(783, y + 29, 19, color, CHICKS[id].0);
            self.label((783, y + 52, 288), 15, TEXT, request.message, false);
            self.label((783, y + 74, 287), 14, FADE, request.goal, false);
            self.rect(714, y + 101, 172, 8, BG);
            self.rect(
                714,
                y + 101,
                (172 * g.mail.progress[i] / request.target) as i32,
                8,
                color,
            );
            self.label(
                (888, y + 110, 75),
                14,
                color,
                &format!("{} / {}", g.mail.progress[i], request.target),
                true,
            );
            self.panel(
                966,
                y + 85,
                108,
                38,
                if ready { 0x74324a } else { 0x29233b },
                if ready { GOLD } else { 0x655168 },
            );
            self.label(
                (966, y + 110, 108),
                16,
                if ready { GOLD } else { FADE },
                if ready { "Reply" } else { "Pending" },
                true,
            );
        }
        self.panel(700, 565, 384, 120, 0x282239, 0x655168);
        let stamps = g.mail.stamps();
        self.text(714, 591, 17, PAPER, &format!("Stamp book    {stamps} / 12"));
        self.label(
            (944, 590, 129),
            14,
            FADE,
            &format!("{} sent", g.mail.sent()),
            true,
        );
        for id in 0..CHICKS.len() {
            let x = 711 + id as i32 * 30;
            let stamped = g.mail.stamped(id);
            self.panel(x, 601, 28, 30, BG, if stamped { PAPER } else { 0x55435a });
            if stamped {
                self.sprite(&hatchling(id, 0), x + 2, 604, 1);
            } else {
                self.label((x, 622, 28), 14, 0x957886, "?", true);
            }
        }
        let next = (stamps / 4 + 1).min(3);
        self.sprite(&fair::basket(next), 714, 646, 1);
        let hint = if stamps == 12 {
            "All baskets unlocked in Egg Catch!".to_owned()
        } else {
            format!("{} stamps unlock the {} basket", next * 4, BASKETS[next])
        };
        self.label((757, 661, 315), 15, GOLD, &hint, false);
    }
}
