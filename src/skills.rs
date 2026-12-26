use crate::game::Game;

// Each column is a branch. Keep these positions stable in saved games.
pub const NODES: [(&str, &str); 12] = [
    ("Sharp Beak", "Tap eggs +50%"),
    ("Rich Feed", "Farm rate +25%"),
    ("Talons", "Damage +25%"),
    ("Patience", "2.5s streak gap"),
    ("Night Shift", "Offline 8h to 16h"),
    ("Quick Fury", "5s cooldown"),
    ("Flurry", "8x streak cap"),
    ("Golden Hour", "60s gold rush"),
    ("Rage", "3s Fury"),
    ("Champion", "18s trials"),
    ("Bounty", "Double farm rate"),
    ("Spoils", "Double boss loot"),
];
pub const COST: [u64; 4] = [1, 2, 3, 5];
#[repr(usize)]
#[derive(Clone, Copy)]
pub enum Skill {
    Beak,
    Feed,
    Talons,
    Patience,
    Night,
    Quick,
    Flurry,
    Golden,
    Rage,
    Champion,
    Bounty,
    Spoils,
}
impl Game {
    pub fn has(&self, skill: Skill) -> bool {
        self.learned(skill as usize)
    }
    pub fn learned(&self, index: usize) -> bool {
        index < NODES.len() && self.skills & (1 << index) != 0
    }
    pub fn spent(&self) -> u64 {
        (0..NODES.len())
            .filter(|&i| self.learned(i))
            .map(|i| COST[i / 3])
            .sum()
    }
    pub fn available(&self) -> u64 {
        self.feathers.saturating_sub(self.spent())
    }
    pub fn valid_skills(&self) -> bool {
        self.skills >> NODES.len() == 0
            && self.spent() <= self.feathers
            && (3..NODES.len()).all(|i| !self.learned(i) || self.learned(i - 3))
    }
    pub fn learn(&mut self, i: usize) -> bool {
        if i >= NODES.len()
            || self.learned(i)
            || (i >= 3 && !self.learned(i - 3))
            || self.available() < COST[i / 3]
        {
            return false;
        }
        self.skills |= 1 << i;
        true
    }
    pub fn streak_multiplier(&self) -> u32 {
        1 + self
            .streak
            .min(if self.has(Skill::Flurry) { 70 } else { 40 })
            / 10
    }
    pub fn trial_seconds(&self) -> f64 {
        self.coop.perk(9) + if self.has(Skill::Champion) { 18. } else { 12. }
    }
    pub fn offline_cap(&self) -> u64 {
        let hours = if self.has(Skill::Night) { 16 } else { 8 };
        hours * 3600
    }
}

#[cfg(test)]
mod tests {
    use crate::{game::*, ui::Ui};
    #[test]
    fn old_feathers_and_permanent_skills() {
        let p = producers();
        let mut g = Game {
            n: vec![0; p.len()],
            feathers: 3,
            ..Default::default()
        };
        let raw = g.encode();
        let mut lines: Vec<_> = raw.lines().collect();
        lines[4] = lines[4].rsplit_once(' ').unwrap().0;
        g = Game::decode(&(lines.join("\n").replace("v3 ", "v2 ") + "\n"), &p).unwrap();
        assert_eq!(g.available(), 3);
        assert!(!g.learn(3));
        let bonus = g.bonus();
        assert!(g.learn(0));
        assert!(!g.learn(0));
        assert!(g.learn(3));
        assert_eq!(g.available(), 0);
        assert!(!g.learn(1));
        assert_eq!(g.bonus(), bonus);
        assert_eq!(g.tap(&p), bonus * 1.5);
        g.earn(crate::progression::prestige_goal(g.resets));
        assert!(g.prestige());
        let h = Game::decode(&g.encode(), &p).unwrap();
        assert_eq!(h.available(), 1);
        assert!(h.learned(0) && h.learned(3));
        assert!(!h.learned(1));
    }
    #[test]
    fn night_shift_only_pays_for_extra_time_away() {
        let p = producers();
        let mut g = Game {
            n: vec![0; p.len()],
            feathers: 3,
            ..Default::default()
        };
        g.n[0] = 1;
        assert!(g.learn(super::Skill::Feed as usize));
        let rate = g.normal_eps(&p);
        for limit in [8, 16] {
            if limit == 16 {
                assert!(g.learn(super::Skill::Night as usize));
            }
            assert_eq!(g.normal_eps(&p), rate);
            for hours in [0, 2, 8, 10, 16, 24] {
                let mut loaded = Game::decode(&g.encode(), &p).unwrap();
                loaded.away_seconds = hours * 3600;
                let seconds = hours.min(limit) * 3600;
                let eggs = seconds as f64 * rate;
                assert_eq!(loaded.collect_offline(&p), (seconds, eggs));
                assert_eq!(loaded.collect_offline(&p), (0, 0.));
                assert_eq!(
                    (loaded.eggs, loaded.run_eggs, loaded.total),
                    (eggs, eggs, eggs)
                );
            }
        }
    }

    #[test]
    fn full_tree() {
        let p = producers();
        let mut g = Game {
            n: vec![0; p.len()],
            feathers: 33,
            ..Default::default()
        };
        g.n[0] = 1;
        let base = g.eps(&p);
        for id in 0..12 {
            assert!(g.learn(id));
        }
        assert_eq!(g.available(), 0);
        assert_eq!(g.eps(&p), base * 2.5);
        assert_eq!(g.offline_cap(), 57600);
        g.streak = 70;
        g.tick(&p, 2.);
        assert_eq!(g.streak_multiplier(), 8);
        g.start();
        assert_eq!(g.timer, 18.);
        for _ in 0..20 {
            g.click(&p);
        }
        assert_eq!(g.rush, 60.);
        g.tick(&p, 61.);
        g.fight(&p);
        assert_eq!(g.damage(&p), g.power(&p) * 1.25);
        g.enrage();
        assert_eq!((g.cooldown, g.fury), (5., 3.));
        let expected = (g.eps(&p) * 60.).floor() * 2.;
        while g.battle > 0. {
            g.click(&p);
        }
        assert_eq!(g.loot, expected);
    }
    #[test]
    fn learn_requires_confirmation() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(0, &items);
        let mut g = Game {
            feathers: 9,
            n: vec![0; p.len()],
            gap: 5.,
            ..Default::default()
        };
        ui.input(&mut g, &p, &items, 1040, 34);
        assert_eq!(ui.tab, 5);
        ui.input(&mut g, &p, &items, 720, 236);
        assert_eq!(g.available(), 9);
        ui.input(&mut g, &p, &items, 774, 651);
        assert_eq!(g.available(), 8);
        g.learn(2);
        g.learn(5);
        ui.input(&mut g, &p, &items, 860, 325);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/tree.png").unwrap();
    }
}
