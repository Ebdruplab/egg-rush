use super::*;
use crate::adventures::{bonus, ROUTES};
use crate::flock::level;

const SKY: u32 = 0x9bdcff;
const CARD_TOP: i32 = 223;
const CARD_STEP: i32 = 147;

fn time(seconds: f64) -> String {
    let s = seconds.ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

impl Ui {
    pub(super) fn open_adventures(&mut self, g: &Game) {
        self.tab = ADVENTURES;
        self.recall = None;
        if !g.resting(self.pet) {
            self.pet = (0..g.coop.flock()).find(|&id| g.resting(id)).unwrap_or(0);
        }
    }

    fn resting_chick(&self, g: &Game) -> Option<usize> {
        (0..g.coop.flock())
            .cycle()
            .skip(self.pet)
            .take(g.coop.flock())
            .find(|&id| g.resting(id))
    }

    pub(super) fn adventure_input(&mut self, g: &mut Game, p: &[Producer], x: i32, y: i32) {
        let hit = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
        let selected = self.resting_chick(g);
        if hit(980, 77, 104, 34) {
            self.tab = 7;
            self.pet = selected.unwrap_or(g.coop.buddy.saturating_sub(1));
            return;
        }
        if hit(700, 144, 384, 68) && g.adventures.trips.iter().all(Option::is_some) {
            return;
        }
        if let Some(id) = selected {
            if hit(700, 144, 48, 68) || hit(1036, 144, 48, 68) {
                let count = g.coop.flock();
                let step = if x < 748 { count - 1 } else { 1 };
                self.pet = (1..=count)
                    .map(|n| (id + n * step) % count)
                    .find(|&next| g.resting(next))
                    .unwrap_or(id);
            }
        } else if g.coop.buddy > 0 && hit(954, 154, 120, 48) {
            let id = g.coop.buddy - 1;
            if g.toggle_buddy(id) {
                self.pet = id;
            }
        }
        for (i, route) in ROUTES.iter().enumerate() {
            if !hit(957, CARD_TOP + i as i32 * CARD_STEP + 94, 117, 36) {
                continue;
            }
            match g.adventures.trips[i] {
                None => {
                    if let Some(id) = selected {
                        if g.send(i, id) {
                            self.notify(format!("{} set off for {}!", CHICKS[id].0, route.name));
                        }
                    }
                }
                Some(trip) if trip.remaining == 0. => {
                    if let Some((id, eggs, treats)) = g.claim(p, i) {
                        self.pet = id;
                        self.reactions.celebrate();
                        self.notify(format!(
                            "{} found {} eggs and {} treat{}!",
                            CHICKS[id].0,
                            fmt(eggs),
                            treats,
                            if treats == 1 { "" } else { "s" }
                        ));
                    }
                }
                Some(_) if self.recall.is_some_and(|(r, _)| r == i) => {
                    if let Some(id) = g.recall(i) {
                        self.pet = id;
                        self.notify(format!("{} returned without treasure.", CHICKS[id].0));
                    }
                }
                Some(_) => {
                    self.recall = Some((i, 4.));
                    return;
                }
            }
            self.recall = None;
        }
    }

    pub(super) fn adventure_button(&mut self, g: &Game, clock: f64) {
        let ready = g.adventures.ready();
        let active = self.tab == ADVENTURES || ready > 0;
        self.panel(
            546,
            155,
            118,
            43,
            if active { 0x204846 } else { 0x2d3456 },
            if ready > 0 { GOLD } else { SKY },
        );
        if ready > 0 {
            self.sprite(
                &trail::chest(true),
                552,
                164 - (clock * 5.).sin().round() as i32 * 2,
                2,
            );
            self.text(592, 182, 15, GOLD, &format!("{ready} ready"));
        } else if let Some(next) = g
            .adventures
            .trips
            .iter()
            .flatten()
            .map(|t| t.remaining)
            .reduce(f64::min)
        {
            self.label((546, 173, 118), 15, TEXT, "Adventures", true);
            self.label(
                (546, 191, 118),
                14,
                GREEN,
                &format!("{} left", time(next)),
                true,
            );
        } else {
            self.label((546, 182, 118), 16, TEXT, "Adventures", true);
        }
    }

    pub(super) fn adventure_link(&mut self, g: &Game) {
        self.panel(962, 77, 122, 34, 0x253448, SKY);
        let ready = g.adventures.ready() > 0;
        self.label(
            (962, 100, 122),
            15,
            if ready { GOLD } else { TEXT },
            if ready {
                "Loot ready  >"
            } else {
                "Adventures  >"
            },
            true,
        );
    }

    fn picker(&mut self, g: &Game, selected: Option<usize>) {
        self.panel(700, 144, 384, 68, 0x282239, 0x655168);
        if g.adventures.trips.iter().all(Option::is_some) {
            self.text(717, 172, 17, SKY, "All three routes have explorers.");
            self.text(
                717,
                195,
                15,
                TEXT,
                "Collect a chest or recall a chick to open a route.",
            );
        } else if let Some(id) = selected {
            let step = g.coop.training[id];
            let more = (0..g.coop.flock()).any(|i| i != id && g.resting(i));
            for (x, arrow) in [(700, "<"), (1036, ">")] {
                self.panel(x, 144, 48, 68, WOOD, if more { GOLD } else { 0x655168 });
                self.label(
                    (x, 185, 48),
                    21,
                    if more { GOLD } else { FADE },
                    arrow,
                    true,
                );
            }
            self.sprite(&hatchling(id, step), 758, 152, 2);
            self.text(
                824,
                172,
                18,
                TEXT,
                &format!("{}    Lv {}", CHICKS[id].0, level(step)),
            );
            self.text(
                824,
                195,
                14,
                GREEN,
                &if step == 0 {
                    "Resting   /   Ready to go".into()
                } else {
                    format!("Resting   /   +{}% eggs", bonus(step))
                },
            );
        } else if g.coop.flock() == 0 {
            self.text(
                717,
                172,
                17,
                GOLD,
                "Your first explorer is in a golden egg.",
            );
            self.text(717, 195, 15, TEXT, "Win an Egg hunt to hatch Nugget.");
        } else if g.coop.buddy != 0 {
            let id = g.coop.buddy - 1;
            self.sprite(&hatchling(id, g.coop.training[id]), 707, 152, 2);
            self.text(764, 172, 16, TEXT, &format!("{} is with you", CHICKS[id].0));
            self.text(
                764,
                195,
                14,
                FADE,
                if g.busy() {
                    "Finish the event first."
                } else {
                    "Rest to send on a trip."
                },
            );
            self.panel(954, 154, 120, 48, WOOD, if g.busy() { FADE } else { GOLD });
            self.label((954, 184, 120), 16, TEXT, "Rest", true);
        } else {
            self.text(717, 172, 17, SKY, "All your chicks are exploring.");
            self.text(
                717,
                195,
                15,
                TEXT,
                "Collect treasure or recall a chick to free it.",
            );
        }
    }

    pub(super) fn adventure_panel(&mut self, g: &Game, p: &[Producer], clock: f64) {
        self.text(702, 104, 25, GOLD, "Flock Adventures");
        self.panel(980, 77, 104, 34, WOOD, FADE);
        self.text(1000, 100, 15, TEXT, "<  Flock");
        self.text(
            702,
            130,
            15,
            FADE,
            "Send resting chicks. Trips continue offline.",
        );
        let selected = self.resting_chick(g);
        self.picker(g, selected);
        for (i, route) in ROUTES.iter().enumerate() {
            let y = CARD_TOP + i as i32 * CARD_STEP;
            let slot = g.adventures.trips[i];
            let ready = slot.is_some_and(|trip| trip.remaining == 0.);
            let recall = !ready && slot.is_some() && self.recall.is_some_and(|(r, _)| r == i);
            let accent = [GREEN, 0xc3a3ff, 0xffad73][i];
            let step = slot
                .map(|trip| trip.chick)
                .or(selected)
                .map_or(0, |id| g.coop.training[id]);
            self.panel(
                700,
                y,
                384,
                138,
                0x29233b,
                if ready { GOLD } else { 0x655168 },
            );
            self.text(713, y + 24, 18, accent, route.name);
            let status = match slot {
                Some(t) if ready => format!("{}   /   Ready!", CHICKS[t.chick].0),
                Some(t) => format!("{}   /   {}", CHICKS[t.chick].0, time(t.remaining)),
                None => format!("{} min", route.seconds / 60),
            };
            self.label(
                (914, y + 23, 158),
                15,
                if ready { GOLD } else { TEXT },
                &status,
                true,
            );
            self.sprite(&trail::landscape(i), 708, y + 33, 2);
            if let Some(trip) = slot {
                let progress = 1. - trip.remaining / f64::from(route.seconds);
                let x = 711 + (progress * 275.) as i32;
                let hop = if ready {
                    0
                } else {
                    ((clock * 6.).sin().abs() * 5.) as i32
                };
                self.sprite(&hatchling(trip.chick, step), x, y + 34 - hop, 2);
                self.rect(708, y + 86, (368. * progress) as i32, 3, accent);
            }
            let bounce = if ready {
                (clock * 5.).sin().round() as i32 * 2
            } else {
                0
            };
            self.sprite(&trail::chest(ready), 1037, y + 54 - bounce, 2);
            let reward = format!(
                "{} eggs   +   {} treat{}",
                fmt(g.treasure(p, route, step)),
                route.treats,
                if route.treats == 1 { "" } else { "s" }
            );
            self.text(
                714,
                y + 118,
                15,
                if recall { 0xffad73 } else { TEXT },
                if recall {
                    "Return without treasure?"
                } else {
                    &reward
                },
            );
            let (action, fill, border) = if ready {
                ("Collect", 0x713052, GOLD)
            } else if recall {
                ("Yes, recall", 0x823345, 0xffad73)
            } else if slot.is_some() {
                ("Recall", WOOD, FADE)
            } else if selected.is_some() {
                ("Send", 0x204846, GREEN)
            } else {
                ("Send", 0x30273b, 0x806a7d)
            };
            self.panel(957, y + 94, 117, 36, fill, border);
            self.label((957, y + 118, 117), 16, border, action, true);
        }
        self.text(
            702,
            681,
            14,
            FADE,
            "Eggs scale with normal farm output at collection.",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn send_recall_and_collect_from_the_farm() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(0, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            gap: 5.,
            ..Default::default()
        };
        ui.input(&mut g, &p, &items, 600, 175);
        assert_eq!(ui.tab, ADVENTURES);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/adventures-empty.png").unwrap();
        ui.input(&mut g, &p, &items, 1000, 330);
        assert!(g.adventures.trips[0].is_none());
        g.coop.wins = 1;
        g.coop.buddy = 1;
        ui.input(&mut g, &p, &items, 1000, 175);
        assert_eq!(g.coop.buddy, 0);
        ui.input(&mut g, &p, &items, 1000, 330);
        assert!(g.adventures.away(0));
        ui.input(&mut g, &p, &items, 1020, 90);
        assert_eq!(ui.tab, 7);
        ui.input(&mut g, &p, &items, 730, 570);
        assert_eq!(ui.tab, ADVENTURES);
        assert_eq!(g.coop.buddy, 0);
        ui.input(&mut g, &p, &items, 1000, 330);
        assert!(g.adventures.away(0));
        ui.input(&mut g, &p, &items, 1000, 330);
        assert!(g.resting(0));
        g.coop.wins = 12;
        g.coop.buddy = 1;
        ui.input(&mut g, &p, &items, 1060, 175);
        assert_eq!(ui.pet, 2);
        ui.input(&mut g, &p, &items, 1000, 330);
        ui.input(&mut g, &p, &items, 1000, 480);
        assert!(g.adventures.away(2) && g.adventures.away(3));
        ui.input(&mut g, &p, &items, 730, 175);
        assert_eq!(ui.pet, 1);
        g.tick(&p, 60.);
        ui.input(&mut g, &p, &items, 1000, 330);
        assert_eq!(g.eggs, 50.);
        assert!(g.resting(2));
        assert_eq!(ui.pet, 2);
    }

    #[test]
    fn render_growing_farm_and_adventures() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(0, &items);
        let mut g = Game {
            n: vec![0; p.len()],
            gap: 5.,
            eggs: 4300.,
            ..Default::default()
        };
        for id in [0, 1, 2, 9, 10, 11] {
            g.n[id] = if id == 0 { 10 } else { 2 };
        }
        g.coop.wins = 12;
        g.coop.buddy = 2;
        g.coop.training[4] = 5;
        ui.draw(&g, &p, &items, 0., 0.9);
        ui.img.save("target/living-farm.png").unwrap();
        g.n[5] = 1;
        assert!(g.send(0, 0));
        assert!(g.send(1, 2));
        g.tick(&p, 143.);
        ui.input(&mut g, &p, &items, 600, 175);
        ui.input(&mut g, &p, &items, 1060, 175);
        ui.draw(&g, &p, &items, 0., 7.45);
        ui.img.save("target/adventures.png").unwrap();
        g.n.fill(20);
        g.run_eggs = 1e30;
        g.eggs = 1e30;
        ui.tab = 0;
        for (t, clock) in [(0, 0.3), (4, 4.5), (21, 10.1), (23, 16.)] {
            g.tier = t;
            ui.draw(&g, &p, &items, 0., clock);
            ui.img.save(format!("target/busy-farm-{t}.png")).unwrap();
        }
    }
}
