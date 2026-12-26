use crate::skills::Skill;
use crate::{game::*, honors::Honor};
pub const BOSSES: [(&str, u32, u32); 12] = [
    ("Moss King", 0x6ab745, 0xf6cd4a),
    ("Night Fang", 0x72549d, 0xc79af2),
    ("Cinder Drake", 0xdb4934, 0xffac35),
    ("Iron Warden", 0x637397, 0xc8ddf1),
    ("Bog Witch", 0x52863e, 0xb978ef),
    ("Frost Wolf", 0x64b2dd, 0xdaf6ff),
    ("Shell Mimic", 0xe4b980, 0xfff0cc),
    ("Thorn Stag", 0x944f35, 0xf6c482),
    ("Ruby Cyclops", 0xb43e6a, 0xff9672),
    ("Storm Roc", 0x356391, 0x55eed8),
    ("Void Knight", 0x493071, 0xed72f9),
    ("Dread Rooster", 0xdc692b, 0xffdb51),
];
pub const BATTLE_SECONDS: f64 = 20.;
const FIRST_PRESTIGE_GOAL: f64 = 1_000_000_000_000.;

// Count completed resets, independent of how many feathers each one paid.
pub fn prestige_goal(resets: u32) -> f64 {
    FIRST_PRESTIGE_GOAL * (f64::from(resets) + 1.).powi(2)
}

impl Game {
    pub fn bonus(&self) -> f64 {
        (1. + self.medals.len() as f64 * 0.01)
            * (1. + self.feathers as f64 * 0.25)
            * (1. + self.boss_wins as f64 * 0.02)
            * (1. + self.coop.flock() as f64 * 0.05)
    }
    pub fn collect(&mut self, honors: &[Honor]) -> Option<String> {
        let mut first = None;
        let old = self.medals.len();
        for h in honors {
            if !self.medals.contains(&h.title) && h.value(self) >= h.goal {
                self.medals.insert(h.title.clone());
                first.get_or_insert(&h.title);
            }
        }
        let count = self.medals.len() - old;
        first.map(|title| {
            if count == 1 {
                format!("{title}   +1% production")
            } else {
                format!("{count} honors earned   +{count}% production")
            }
        })
    }
    pub fn boss_id(&self) -> usize {
        self.boss_wins as usize % BOSSES.len()
    }
    pub fn power(&self, p: &[Producer]) -> f64 {
        (self.boost() + self.eps(p) * 0.05).min(1e300)
    }
    pub fn fight(&mut self, p: &[Producer]) {
        if self.coop.remaining <= 0. && self.timer <= 0. && self.battle <= 0. && self.rush <= 0. {
            // Snapshot the initial farm strength. Upgrades during a fight help immediately.
            let difficulty =
                40. + 3. * self.boss_wins.min(20) as f64 + self.tier.min(24) as f64 * 0.5;
            self.max_hp = (self.power(p) * difficulty).ceil();
            self.attack_count = 0;
            self.attack_gap = 0.;
            self.phase_hits = 0;
            self.exposed = 0;
            self.hp = self.max_hp;
            self.battle = BATTLE_SECONDS;
            self.fury = 0.;
            self.cooldown = 0.;
        }
    }
    pub fn enrage(&mut self) {
        if self.battle > 0. && self.cooldown <= 0. {
            self.fury = self.coop.perk(6) + if self.has(Skill::Rage) { 3. } else { 2. };
            self.cooldown = self.coop.perk(10) + if self.has(Skill::Quick) { 5. } else { 6. };
        }
    }
    pub fn damage(&self, p: &[Producer]) -> f64 {
        self.power(p)
            * self.coop.factor(4)
            * self.hit_factor()
            * (if self.has(Skill::Talons) { 1.25 } else { 1. })
            * if self.fury > 0. { 3. } else { 1. }
    }
    pub fn strike(&mut self, p: &[Producer]) {
        if self.battle <= 0. {
            return;
        }
        let damage = self.damage(p);
        self.on_attack();
        self.hp = (self.hp - damage).max(0.);
        if self.hp <= self.max_hp * 1e-12 {
            self.hp = 0.;
            self.battle = 0.;
            self.loot = (self.eps(p) * 60.).max(100.).floor()
                * self.coop.factor(5)
                * if self.has(Skill::Spoils) { 2. } else { 1. };
            self.earn(self.loot);
            self.boss_wins = self.boss_wins.saturating_add(1);
            self.mail.record(crate::mail::Task::Boss, 1);
        }
    }
    pub fn payout(&self) -> u64 {
        let mut feathers = 0;
        let mut threshold = prestige_goal(self.resets);
        while threshold.is_finite() && self.run_eggs >= threshold {
            feathers += 1;
            threshold *= 10.;
        }
        feathers
    }
    pub fn prestige(&mut self) -> bool {
        let reward = self.payout();
        if reward == 0 || self.busy() {
            return false;
        }
        self.feathers = self.feathers.saturating_add(reward);
        self.resets = self.resets.saturating_add(1);
        self.eggs = 0.;
        self.run_eggs = 0.;
        self.tier = 0;
        self.n.fill(0);
        self.streak = 0;
        self.gap = 5.;
        self.hp = 0.;
        self.hits = 0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art::boss, honors::catalog, ui::Ui};
    fn fresh() -> Game {
        Game {
            n: vec![0; producers().len()],
            gap: 10.,
            ..Default::default()
        }
    }
    #[test]
    fn scaling_and_repeatable_fury() {
        let p = producers();
        let mut g = fresh();
        g.fight(&p);
        let base = g.hp;
        g.tick(&p, 21.);
        assert_eq!(g.boss_losses, 1);
        g.n[5] = 12;
        g.tier = 2;
        g.fight(&p);
        assert!(g.hp > base * 100.);
        let initial = g.max_hp;
        g.n[5] += 1;
        assert_eq!(initial, g.max_hp);
        let normal = g.damage(&p);
        g.enrage();
        assert_eq!(g.damage(&p), 3. * normal);
        g.tick(&p, 2.1);
        g.enrage();
        assert_eq!(g.damage(&p), normal);
        g.tick(&p, 4.);
        g.enrage();
        assert_eq!(g.damage(&p), normal * 3.);
        g.start();
        assert_eq!(g.timer, 0.);
    }
    #[test]
    fn all_bosses_and_rewards() {
        let p = producers();
        let mut g = fresh();
        let mut art = std::collections::BTreeSet::new();
        for i in 0..12 {
            assert_eq!(g.boss_id(), i);
            art.insert(boss(i, false).into_raw());
            g.fight(&p);
            for _ in 0..80 {
                if g.battle <= 0. {
                    break;
                }
                g.enrage();
                g.click(&p);
                g.tick(&p, 0.24);
            }
            assert_eq!(g.boss_wins, i as u32 + 1);
            assert!(g.loot >= 100.);
        }
        assert_eq!(art.len(), 12);
        assert_eq!(g.boss_id(), 0);
        let loaded = Game::decode(&g.encode(), &p).unwrap();
        assert_eq!(loaded.boss_wins, 12);
    }
    #[test]
    fn prestige_counts_run_earnings_and_resets_the_milestones() {
        let mut g = fresh();
        g.earn(1e12 - 1.);
        g.upgrade();
        assert_eq!(g.payout(), 0);
        assert!(!g.prestige());
        g.earn(1.);
        assert!(g.eggs < 1e12);
        assert_eq!(g.payout(), 1);
        g.earn(9e12 - 1.);
        assert_eq!(g.payout(), 1);
        g.earn(1.);
        assert_eq!(g.payout(), 2);
        g.earn(9e13);
        assert_eq!(g.payout(), 3);
        assert!(g.prestige());
        assert_eq!((g.payout(), g.feathers), (0, 3));
        g.earn(1e9);
        assert!(!g.prestige());
    }

    #[test]
    fn prestige_cost_tracks_completed_resets_across_saves() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(0, &items);
        let mut g = fresh();
        for (i, goal) in [1e12_f64, 4e12, 9e12, 16e12, 25e12].into_iter().enumerate() {
            g = Game::decode(&g.encode(), &p).unwrap();
            assert_eq!(g.resets, i as u32);
            assert_eq!(prestige_goal(g.resets), goal);
            g.earn(goal - 1.);
            ui.input(&mut g, &p, &items, 520, 30);
            ui.input(&mut g, &p, &items, 850, 650);
            ui.input(&mut g, &p, &items, 850, 525);
            assert_eq!(g.resets, i as u32);
            assert_eq!(g.payout(), 0);
            g.earn(1.);
            assert_eq!(g.payout(), 1);
            g.earn(9. * goal);
            assert_eq!(g.payout(), 2);
            ui.input(&mut g, &p, &items, 850, 525);
            assert_eq!(g.resets, i as u32 + 1);
            assert_eq!(g.feathers, 2 * (i as u64 + 1));
            assert_eq!(g.run_eggs, 0.);
        }
        assert!(prestige_goal(u32::MAX).is_finite());
    }

    #[test]
    fn legacy_rewards_and_explicit_prestige() {
        let p = producers();
        let items = clothes();
        let honors = catalog(&items);
        let mut g = fresh();
        assert!(!g.prestige());
        let crown = items.iter().find(|i| i.id == "crown").unwrap();
        g.earn(10. * FIRST_PRESTIGE_GOAL);
        g.upgrade();
        g.n[0] = 100;
        g.wear(crown);
        assert_eq!(g.worn[3], "crown");
        let legacy = g.encode().lines().take(4).collect::<Vec<_>>().join("\n");
        let mut g = Game::decode(&legacy, &p).unwrap();
        g.collect(&honors);
        let old = g.medals.clone();
        assert!(old.contains("New lands"));
        assert!(g.collect(&honors).is_none());
        assert_eq!(g.payout(), 2);
        assert_eq!(g.feathers, 0);
        assert_eq!(g.boost(), 2. * (1. + old.len() as f64 / 100.));
        let mut ui = Ui::new(1, &items);
        ui.input(&mut g, &p, &items, 520, 30);
        assert_eq!(ui.tab, 3);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/stats.png").unwrap();
        ui.input(&mut g, &p, &items, 850, 650);
        assert_eq!(ui.tab, 4);
        ui.draw(&g, &p, &items, 0., 0.);
        ui.img.save("target/prestige.png").unwrap();
        ui.input(&mut g, &p, &items, 850, 600);
        assert_eq!(g.resets, 0);
        ui.input(&mut g, &p, &items, 850, 650);
        ui.input(&mut g, &p, &items, 850, 525);
        g.collect(&honors);
        assert_eq!(g.feathers, 2);
        assert_eq!(g.tier, 0);
        assert_eq!(g.eggs, 0.);
        assert_eq!(g.run_eggs, 0.);
        assert!(g.n.iter().all(|n| *n == 0));
        assert!(!g.prestige());
        assert!(old.is_subset(&g.medals));
        let mut h = Game::decode(&g.encode(), &p).unwrap();
        assert_eq!(h.medals, g.medals);
        assert_eq!(h.feathers, 2);
        assert_eq!(h.highest, 1);
        let hat = items.iter().find(|i| i.id == "crown").unwrap();
        h.wear(hat);
        h.wear(hat);
        assert_eq!(h.worn[3], "crown");
        h.boss_wins = 2;
        h.fight(&p);
        h.click(&p);
        h.tick(&p, 0.4);
        ui.draw(&h, &p, &items, 0., 0.);
        ui.img.save("target/fight.png").unwrap();
    }
}
