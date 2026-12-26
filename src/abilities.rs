use crate::{game::Game, progression::BATTLE_SECONDS};

impl Game {
    fn phase(&self, period: f64) -> f64 {
        (BATTLE_SECONDS - self.battle) % period
    }
    // Called before an attack so the displayed damage includes the next hit's modifier.
    pub fn hit_factor(&self) -> f64 {
        if self.battle <= 0. {
            return 1.;
        }
        let fury = self.fury > 0.;
        match self.boss_id() {
            1 if self.phase(4.) >= 3. && !fury => 0.,
            2 if self.phase(5.) >= 3.5 => 2.,
            2 if self.phase(5.) < 1.5 => 0.5,
            3 if self.attack_count % 10 < 3 && !fury => 0.25,
            6 if self.exposed > 0 || self.attack_gap >= 0.8 => 2.,
            6 => 0.6,
            7 if self.attack_gap < 0.24 && self.attack_count > 0 && !fury => 0.45,
            8 if self.attack_count % 6 == 5 => 3.,
            9 if self.phase(4.) < 1. => 1.8,
            9 if self.phase(4.) >= 2.5 => 0.5,
            10 if !fury && self.hp < self.max_hp * 0.5 => 0.5,
            10 if fury && self.hp < self.max_hp * 0.5 => 1.5,
            11 if self.battle <= 5. => 2.,
            _ => 1.,
        }
    }
    // Apply after damage. For example, the first hit after a pause already
    // consumed one of Shell Mimic's four exposed hits, leaving three.
    pub fn on_attack(&mut self) {
        match self.boss_id() {
            5 => self.cooldown = (self.cooldown - 0.1).max(0.),
            6 if self.attack_gap >= 0.8 => self.exposed = 3,
            6 => self.exposed = self.exposed.saturating_sub(1),
            _ => {}
        }
        self.attack_count = self.attack_count.saturating_add(1);
        self.phase_hits = self.phase_hits.saturating_add(1);
        self.attack_gap = 0.;
    }
    pub fn tick_battle(&mut self, dt: f64) {
        if self.battle <= 0. {
            return;
        }
        let dt = dt.min(self.battle);
        let old = self.battle;
        self.battle = (old - dt).max(0.);
        self.fury = (self.fury - dt).max(0.);
        let thaw = if self.boss_id() == 5 { 0.6 } else { 1. };
        self.cooldown = (self.cooldown - thaw * dt).max(0.);
        self.attack_gap += dt;
        match self.boss_id() {
            0 => {
                let idle = (self.attack_gap - 0.9).clamp(0., dt);
                self.hp = (self.hp + idle * self.max_hp * 0.035).min(self.max_hp);
            }
            4 => {
                let first = ((BATTLE_SECONDS - old) / 5.).floor() as u32;
                let end = ((BATTLE_SECONDS - self.battle) / 5.).floor() as u32;
                for _ in first..end.min(3) {
                    if self.phase_hits < 10 {
                        self.hp = (self.hp + self.max_hp * 0.08).min(self.max_hp)
                    }
                    self.phase_hits = 0;
                }
            }
            11 if old > 10.
                && self.battle <= 10.
                && self.battle > 0.
                && self.hp > self.max_hp * 0.5 =>
            {
                self.hp = (self.hp + self.max_hp * 0.15).min(self.max_hp)
            }
            _ => {}
        }
        if self.battle == 0. {
            self.boss_losses = self.boss_losses.saturating_add(1);
        }
    }
    pub fn cue(&self) -> String {
        let fury = self.fury > 0.;
        match self.boss_id() {
            0 if self.attack_gap >= 0.9 => "Regrowing! Tap to stop healing".into(),
            0 => "Regrowth | Keep gaps below 0.9s".into(),
            1 if self.phase(4.) >= 3. => "Vanished | Only Fury can hit".into(),
            1 => format!("Vanish in {:.1}s | Save Fury", 3. - self.phase(4.)),
            2 if self.phase(5.) < 1.5 => "Hot scales | Half damage".into(),
            2 if self.phase(5.) >= 3.5 => "Venting | Double damage!".into(),
            2 => format!("Vents in {:.1}s | Prepare Fury", 3.5 - self.phase(5.)),
            3 if self.attack_count % 10 < 3 => format!(
                "Shield | {} hits left or use Fury",
                3 - self.attack_count % 10
            ),
            3 => format!("Exposed for {} more hits", 10 - self.attack_count % 10),
            4 if self.battle <= 5. => "Final curse broken | Attack!".into(),
            4 => format!(
                "Stop heal | {} / 10 hits in {:.1}s",
                self.phase_hits.min(10),
                5. - self.phase(5.)
            ),
            5 => "Frost | Tap to thaw Fury faster".into(),
            6 if self.attack_gap >= 0.8 => "Shell open | 4 double hits!".into(),
            6 if self.exposed > 0 => format!("Open | {} double hits left", self.exposed),
            6 => "Shell shut | Pause 0.8s to open".into(),
            7 if fury => "Fury pierces thorns | Tap fast!".into(),
            7 => "Thorns | Space hits 0.24s apart".into(),
            8 => format!("Weak eye | Triple hit in {}", 6 - self.attack_count % 6),
            9 if self.phase(4.) < 1. => "Grounded | 1.8x damage!".into(),
            9 if self.phase(4.) >= 2.5 => "Airborne | Half damage".into(),
            9 => "Storm rising | Save Fury for landing".into(),
            10 if self.hp >= self.max_hp * 0.5 => "Void armor below half HP | Save Fury".into(),
            10 => "Void armor | Fury gets 1.5x extra".into(),
            11 if self.battle > 10. => "Crow | Reach half HP before 10s".into(),
            11 if self.battle > 5. => "Last stand | Double hits at 5s".into(),
            _ => "Exhausted | Double damage!".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::game::*;
    #[test]
    fn boss_counterplay() {
        let p = producers();
        let battle = |id| {
            let mut g = Game {
                boss_wins: id,
                n: vec![0; p.len()],
                ..Default::default()
            };
            g.fight(&p);
            g
        };
        let mut g = battle(0);
        g.hp = 10.;
        g.tick(&p, 1.9);
        assert!((g.hp - 11.4).abs() < 0.001);
        let mut g = battle(1);
        g.tick(&p, 3.2);
        assert_eq!(g.damage(&p), 0.);
        g.enrage();
        assert!(g.damage(&p) > 0.);
        let mut g = battle(2);
        assert_eq!(g.hit_factor(), 0.5);
        g.tick(&p, 4.);
        assert_eq!(g.hit_factor(), 2.);
        let mut g = battle(3);
        assert_eq!(g.hit_factor(), 0.25);
        for _ in 0..3 {
            g.click(&p);
        }
        assert_eq!(g.hit_factor(), 1.);
        let mut g = battle(4);
        g.hp = 20.;
        g.tick(&p, 5.);
        assert!(g.hp > 20.);
        for _ in 0..10 {
            g.click(&p);
        }
        let hp = g.hp;
        g.tick(&p, 5.);
        assert_eq!(g.hp, hp);
        let mut g = battle(5);
        g.enrage();
        g.tick(&p, 1.);
        g.click(&p);
        assert!((g.cooldown - 5.3).abs() < 0.001);
        let mut g = battle(6);
        g.tick(&p, 0.9);
        for _ in 0..4 {
            assert_eq!(g.hit_factor(), 2.);
            g.click(&p);
        }
        assert_eq!(g.hit_factor(), 0.6);
        let mut g = battle(7);
        g.click(&p);
        assert_eq!(g.hit_factor(), 0.45);
        g.tick(&p, 0.25);
        assert_eq!(g.hit_factor(), 1.);
        let mut g = battle(8);
        for _ in 0..5 {
            g.click(&p);
        }
        assert_eq!(g.hit_factor(), 3.);
        let mut g = battle(9);
        assert_eq!(g.hit_factor(), 1.8);
        g.tick(&p, 3.);
        assert_eq!(g.hit_factor(), 0.5);
        let mut g = battle(10);
        g.hp = 10.;
        assert_eq!(g.hit_factor(), 0.5);
        g.enrage();
        assert_eq!(g.hit_factor(), 1.5);
        let mut g = battle(11);
        g.hp *= 0.6;
        g.tick(&p, 10.);
        assert!((g.hp / g.max_hp - 0.75).abs() < 0.001);
        g.tick(&p, 5.);
        assert_eq!(g.hit_factor(), 2.);
    }
}
