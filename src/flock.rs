use crate::{coop::Coop, game::Game};
pub const TRAITS: [(&str, &str, f64); 12] = [
    ("Double peck", "tap income", 5.),
    ("Green thumb", "producer output", 3.),
    ("Bubble time", "hunt seconds", 0.5),
    ("Sticky paws", "streak seconds", 0.2),
    ("Lance charge", "boss damage", 4.),
    ("Monster haul", "boss loot", 10.),
    ("Ember heart", "Fury seconds", 0.15),
    ("Moonlight", "rush seconds", 2.),
    ("Treasure nose", "hunt prize", 10.),
    ("Pocket watch", "trial seconds", 0.5),
    ("Quick thaw", "Fury cooldown", -0.15),
    ("Lucky kernel", "producer prices", -1.),
];
// Each step is either a level or a separate evolution purchase.
const COST: [u64; 11] = [1, 2, 3, 4, 6, 5, 6, 7, 8, 9, 12];
pub const FORMS: [&str; 3] = ["Chick", "Knight", "Royal"];
pub fn form(step: u8) -> usize {
    usize::from(step >= 5) + usize::from(step >= 11)
}
pub fn level(step: u8) -> u8 {
    1 + step - form(step) as u8
}
pub fn effect(id: usize, step: u8) -> f64 {
    TRAITS[id].2 * f64::from(level(step) + 3 * form(step) as u8)
}
pub fn description(id: usize, step: u8) -> String {
    let (_, label, _) = TRAITS[id];
    let unit = if label.ends_with(" seconds") || id == 10 {
        "s"
    } else {
        "%"
    };
    format!(
        "{:+}{} {}",
        (effect(id, step) * 100.).round() / 100.,
        unit,
        label.trim_end_matches(" seconds")
    )
}
impl Coop {
    pub fn perk(&self, id: usize) -> f64 {
        if self.buddy == id + 1 {
            effect(id, self.training[id])
        } else {
            0.
        }
    }
    pub fn factor(&self, id: usize) -> f64 {
        1. + self.perk(id) / 100.
    }
    pub fn cost(&self, id: usize) -> Option<u64> {
        COST.get(self.training[id] as usize).copied()
    }
}
impl Game {
    // Derive the balance from permanent records. Old saves get credit for
    // earlier victories without a migration flag or a second currency ledger.
    pub fn treats(&self) -> u64 {
        let earned = self.taps / 50
            + u64::from(self.wins)
            + 2 * u64::from(self.coop.wins)
            + 3 * u64::from(self.boss_wins);
        let spent = self
            .coop
            .training
            .iter()
            .map(|&s| COST[..s as usize].iter().sum::<u64>())
            .sum();
        earned
            .saturating_add(self.adventures.treats)
            .saturating_add(self.mail.sent())
            .saturating_add(self.basket.treats)
            .saturating_sub(spent)
    }
    pub fn busy(&self) -> bool {
        self.battle > 0. || self.rush > 0. || self.timer > 0. || self.coop.remaining > 0.
    }
    pub fn toggle_buddy(&mut self, id: usize) -> bool {
        if self.busy() || id >= self.coop.flock() || self.adventures.away(id) {
            return false;
        }
        self.coop.buddy = if self.coop.buddy == id + 1 { 0 } else { id + 1 };
        true
    }
    pub fn train(&mut self, id: usize) -> bool {
        if self.busy()
            || id >= self.coop.flock()
            || self.adventures.away(id)
            || self.coop.cost(id).is_none_or(|cost| self.treats() < cost)
        {
            return false;
        }
        self.coop.training[id] += 1;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art::hatchling, game::*, ui::Ui};
    #[test]
    fn progression_and_migration() {
        let p = producers();
        let items = clothes();
        let mut g = Game {
            n: vec![0; p.len()],
            ..Default::default()
        };
        g.coop = Coop::load("coop 15 6 20 0").unwrap();
        assert_eq!(g.treats(), 40);
        assert!(!g.train(6));
        g.coop.wins = 45;
        let mut ui = Ui::new(0, &items);
        ui.input(&mut g, &p, &items, 75, 210);
        ui.input(&mut g, &p, &items, 850, 345);
        ui.input(&mut g, &p, &items, 730, 566);
        assert_eq!(g.coop.buddy, 11);
        for step in 1..=11 {
            ui.input(&mut g, &p, &items, 900, 570);
            assert_eq!(g.coop.training[10], step);
            if step == 10 {
                ui.draw(&g, &p, &items, 0., 0.);
                ui.img.save("target/flock.png").unwrap();
            }
        }
        assert_eq!(g.treats(), 27);
        assert!(!g.train(10));
        g.earn(crate::progression::prestige_goal(g.resets));
        assert!(g.prestige());
        let mut saved = Game::decode(&g.encode(), &p).unwrap();
        assert_eq!(saved.treats(), 27);
        assert_eq!(saved.coop.training[10], 11);
        saved.fight(&p);
        assert!(!saved.train(0));
        let mut art = std::collections::BTreeSet::new();
        for i in 0..12 {
            for step in [0, 5, 11] {
                assert!(art.insert(hatchling(i, step).into_raw()));
            }
        }
        assert!(Coop::load("coop 0 1 1 0 12,0,0,0,0,0,0,0,0,0,0,0").is_none());
    }
    #[test]
    fn all_abilities() {
        let p = producers();
        let make = |buddy| Game {
            n: vec![0; p.len()],
            coop: Coop {
                wins: 45,
                buddy,
                training: [11; 12],
                ..Default::default()
            },
            ..Default::default()
        };
        assert!(make(1).tap(&p) > make(0).tap(&p));
        assert!(make(2).unit(&p, 0) > make(0).unit(&p, 0));
        let mut g = make(3);
        g.hunt();
        assert_eq!(g.coop.remaining, 18.);
        let mut g = make(4);
        g.click(&p);
        g.tick(&p, 4.);
        assert_eq!(g.streak, 1);
        let mut g = make(5);
        g.fight(&p);
        assert!(g.damage(&p) > g.power(&p) * 1.6);
        let mut g = make(6);
        g.fight(&p);
        g.hp = 1.;
        g.strike(&p);
        assert_eq!(g.loot, 260.);
        let mut g = make(7);
        g.fight(&p);
        g.enrage();
        assert_eq!(g.fury, 4.4);
        let mut g = make(8);
        g.start();
        for _ in 0..g.target() {
            g.click(&p);
        }
        assert_eq!(g.rush, 62.);
        let mut g = make(9);
        g.hunt();
        for _ in 0..5 {
            let (x, y) = g.coop.target();
            g.catch(&p, x, y);
        }
        assert_eq!(g.coop.prize, 195.);
        assert_eq!(make(10).trial_seconds(), 20.);
        let mut g = make(11);
        g.fight(&p);
        g.enrage();
        assert_eq!(g.cooldown, 3.6);
        assert_eq!(make(12).quote(&p, 1, 0).1, 84.);
    }
}
