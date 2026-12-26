use super::*;
use crate::art::personality::{companion, Action, Face, PERSONALITIES};

const TRICK_SECONDS: f64 = 4.5;
const CHEER_SECONDS: f64 = 2.2;

// These timers are visual only. They never enter the save or change a perk.
#[derive(Default)]
pub(super) struct Reactions {
    show: Option<(usize, f64)>,
    buddy_pos: Option<(i32, i32)>,
    rapid: u8,
    annoyed: f64,
    cheer: f64,
}

impl Reactions {
    pub(super) fn watch(&mut self, id: usize) {
        self.show = Some((id, 0.));
        self.cheer = 0.;
    }

    pub(super) fn stop_preview(&mut self) {
        self.show = None;
    }

    pub(super) fn celebrate(&mut self) {
        self.cheer = CHEER_SECONDS;
        self.rapid = 0;
        self.annoyed = 0.;
        self.show = None;
    }

    pub(super) fn tap(&mut self, g: &Game, x: i32, y: i32) {
        if g.busy() || self.cheer > 0. {
            return;
        }
        self.rapid = if g.gap <= 0.25 {
            self.rapid.saturating_add(1)
        } else {
            1
        };
        if self.rapid >= 6 {
            self.annoyed = 1.4;
        }
        if let Some((u, v)) = self.buddy_pos {
            if g.coop.buddy > 0 && (u..u + 125).contains(&x) && (v..v + 125).contains(&y) {
                self.watch(g.coop.buddy - 1);
            }
        }
    }

    pub(super) fn tick(&mut self, dt: f64, g: &Game, in_flock: bool) {
        self.buddy_pos = None;
        self.annoyed = (self.annoyed - dt).max(0.);
        self.cheer = (self.cheer - dt).max(0.);
        if g.battle > 0. || g.timer > 0. || g.coop.remaining > 0. {
            *self = Self::default();
            return;
        }
        if let Some((id, elapsed)) = self.show {
            let visible = g.coop.buddy == id + 1 || (in_flock && g.resting(id));
            self.show = (visible && elapsed + dt < TRICK_SECONDS).then_some((id, elapsed + dt));
        }
    }

    fn face(&self, g: &Game, clock: f64) -> Face {
        if self.cheer > 0. {
            Face::Happy
        } else if self.annoyed > 0. {
            Face::Grumpy
        } else if !g.busy() && clock % 4.7 > 4.54 {
            Face::Sleepy
        } else {
            Face::Normal
        }
    }
}

impl Ui {
    pub(super) fn trick_card(&mut self, g: &Game, id: usize) {
        let (title, habit) = PERSONALITIES[id];
        let can = !g.busy() && id < g.coop.flock() && !g.adventures.away(id);
        let watching = self.reactions.show.is_some_and(|(i, _)| id == i);
        self.panel(700, 603, 384, 58, 0x29233b, 0x655168);
        self.text(713, 626, 16, GOLD, title);
        self.label((713, 648, 263), 14, TEXT, habit, false);
        self.panel(
            984,
            613,
            90,
            38,
            if can { 0x204846 } else { WOOD },
            if can { GREEN } else { 0x655168 },
        );
        self.label(
            (984, 638, 90),
            15,
            if can { GREEN } else { FADE },
            if watching { "Replay" } else { "Watch" },
            true,
        );
    }

    pub(super) fn draw_flock(&mut self, g: &Game, items: &[Item], bounce: i32, clock: f64) {
        let face = self.reactions.face(g, clock);
        let shake = if face == Face::Grumpy {
            (clock * 40.).sin().round() as i32 * 4
        } else {
            0
        };
        let jump = if face == Face::Happy {
            ((clock * 7.).sin().abs() * 22.) as i32
        } else {
            bounce
        };
        self.sprite(
            &expressive_hen(g.coop.look, worn_layers(g, items), clock, face),
            180 + shake,
            228 - jump,
            7,
        );
        if face == Face::Grumpy {
            // A red comic anger mark stays visible even behind sunglasses.
            let x = 373 + shake;
            let y = 266 - jump;
            for dx in [-1, 1] {
                for dy in [-1, 1] {
                    for (inset, color) in [(0, WOOD), (2, 0xff5142)] {
                        self.rect(
                            x + dx * 10 - 8 + inset,
                            y + dy * 6 - 4 + inset,
                            16 - inset * 2,
                            8 - inset * 2,
                            color,
                        );
                        self.rect(
                            x + dx * 6 - 4 + inset,
                            y + dy * 10 - 8 + inset,
                            8 - inset * 2,
                            16 - inset * 2,
                            color,
                        );
                    }
                }
            }
        }
        let show = self.reactions.show;
        if let Some(id) = show.map(|(i, _)| i).or(g.coop.buddy.checked_sub(1)) {
            let phase = (clock + id as f64 * 1.7) % 13.;
            let action = if self.reactions.cheer > 0. {
                Action::Cheer
            } else if let Some((_, elapsed)) = show {
                Action::Trick(elapsed)
            } else if !g.busy() && phase < TRICK_SECONDS {
                Action::Trick(phase)
            } else {
                Action::Idle
            };
            let (bird, x, y) = companion(id, g.coop.training[id], clock, action);
            self.sprite(&bird, 461, 343, 5);
            if g.coop.buddy == id + 1 {
                self.reactions.buddy_pos = Some((461 + 5 * x, 343 + 5 * y));
            } else {
                let title = format!("{} preview", CHICKS[id].0);
                self.panel(493, 304, 171, 33, 0x241e35, GOLD);
                self.label((498, 326, 161), 15, GOLD, &title, true);
            }
        }
        if self.reactions.cheer > 0. {
            self.victory(g, clock);
        }
    }

    fn victory(&mut self, g: &Game, clock: f64) {
        // The companion cheers beside the hen. Only chicks at home join in.
        for (i, id) in (0..g.coop.flock())
            .filter(|&id| g.resting(id))
            .take(3)
            .enumerate()
        {
            let jump = ((7. * clock + i as f64).sin().abs() * 30.) as i32;
            let bird = expressive_chick(id, g.coop.training[id], Face::Happy);
            self.sprite(&bird, 22 + i as i32 * 63, 472 - jump, 3);
        }
        let t = CHEER_SECONDS - self.reactions.cheer;
        for i in 0..52 {
            let elapsed = t - (i % 7) as f64 * 0.08;
            if elapsed < 0. {
                continue;
            }
            let x = 42 + (i * 89 % 600) + ((clock * 5. + i as f64).sin() * 12.) as i32;
            let y = 179 + (elapsed * 126. + elapsed * elapsed * 84.) as i32 + i * 31 % 80;
            if y < 527 {
                let color = [GOLD, GREEN, 0xff7897, 0x9bdcff, 0xffffff][i as usize % 5];
                let w = if (i + (t * 10.) as i32) % 2 == 0 {
                    4
                } else {
                    9
                };
                self.rect(x, y, w, 12 - w, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (Game, Ui, Vec<Producer>, Vec<Item>) {
        let p = producers();
        let items = clothes();
        let mut g = Game {
            n: vec![0; p.len()],
            gap: 5.,
            eggs: 2500.,
            ..Default::default()
        };
        g.n[9] = 4;
        g.n[10] = 1;
        g.coop.buddy = 1;
        g.coop.wins = 45;
        (g, Ui::new(0, &items), p, items)
    }

    #[test]
    fn each_personality_has_a_distinct_animated_scene() {
        let (_, mut ui, _, _) = setup();
        ui.rect(0, 0, 1100, 700, BG);
        let mut art = std::collections::BTreeSet::new();
        for (id, (title, _)) in PERSONALITIES.iter().enumerate() {
            let t = [1.3, 0.6, 1.2, 0.9, 1.25, 0.55, 1.6, 2.0, 0.6, 1.3, 1.2, 2.5][id];
            let (bird, _, _) = companion(id, 0, t, Action::Trick(t));
            let (next, _, _) = companion(id, 0, t + 0.39, Action::Trick(t + 0.39));
            assert!(next != bird, "{}", CHICKS[id].0);
            assert!(art.insert(bird.clone().into_raw()));
            let x = 14 + (id % 4) as i32 * 271;
            let y = 10 + (id / 4) as i32 * 230;
            ui.panel(x, y, 258, 217, 0x34304a, 0x655168);
            ui.text(x + 14, y + 28, 19, GOLD, CHICKS[id].0);
            ui.label((x + 101, y + 27, 149), 14, TEXT, title, true);
            ui.sprite(&bird, x + 44, y + 44, 4);
            for step in [0, 5, 11] {
                for frame in 0..45 {
                    let t = frame as f64 / 10.;
                    let (_, u, v) = companion(id, step, t, Action::Trick(t));
                    assert!((0..=18).contains(&u) && (0..=16).contains(&v));
                }
            }
        }
        ui.img.save("target/personalities.png").unwrap();
    }

    #[test]
    fn watching_and_tapping_never_swap_or_train_a_chick() {
        let (mut g, mut ui, p, items) = setup();
        g.coop.training[4] = 5;
        ui.input(&mut g, &p, &items, 75, 210);
        ui.input(&mut g, &p, &items, 880, 230);
        let before = g.encode();
        ui.input(&mut g, &p, &items, 1020, 630);
        ui.draw(&g, &p, &items, 1.25, 1.25);
        assert_eq!(ui.reactions.show, Some((4, 1.25)));
        assert_eq!(
            g.encode().split_once(' ').unwrap().1,
            before.split_once(' ').unwrap().1
        );
        ui.img.save("target/duel.png").unwrap();
        ui.draw(&g, &p, &items, 5., 6.25);
        assert!(ui.reactions.show.is_none());
        assert!(g.send(0, 4));
        ui.input(&mut g, &p, &items, 1020, 630);
        assert!(ui.reactions.show.is_none());
        let (x, y) = ui.reactions.buddy_pos.unwrap();
        ui.input(&mut g, &p, &items, x + 60, y + 60);
        assert_eq!(g.taps, 1);
        assert_eq!(g.coop.buddy, 1);
        assert_eq!(ui.reactions.show, Some((0, 0.)));
    }

    #[test]
    fn tapping_and_victories_have_temporary_reactions() {
        let (mut g, mut ui, p, items) = setup();
        for _ in 0..6 {
            g.tick(&p, 0.18);
            ui.input(&mut g, &p, &items, 340, 350);
        }
        assert_eq!(g.taps, 6);
        ui.draw(&g, &p, &items, 0.02, 0.9);
        assert_eq!(ui.reactions.face(&g, 0.), Face::Grumpy);
        ui.img.save("target/grumpy.png").unwrap();
        ui.draw(&g, &p, &items, 2., 2.9);
        assert_eq!(ui.reactions.face(&g, 0.), Face::Normal);
        g.fight(&p);
        g.hp = 1.;
        ui.input(&mut g, &p, &items, 340, 350);
        assert_eq!(g.boss_wins, 1);
        ui.draw(&g, &p, &items, 0.9, 3.8);
        assert_eq!(ui.reactions.face(&g, 0.), Face::Happy);
        ui.img.save("target/celebration.png").unwrap();
        g.hunt();
        ui.draw(&g, &p, &items, 0.1, 3.9);
        assert_eq!(ui.reactions.face(&g, 0.), Face::Normal);
        for _ in 0..5 {
            let (x, y) = g.coop.target();
            ui.input(&mut g, &p, &items, x, y);
        }
        assert_eq!(ui.reactions.face(&g, 0.), Face::Happy);
        ui.draw(&g, &p, &items, 3., 6.9);
        assert_eq!(ui.reactions.face(&g, 0.), Face::Normal);
    }
}
