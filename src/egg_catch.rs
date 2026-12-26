//! The whole schedule is fixed at the start of the round. Resolve catches
//! at the instant an egg crosses the rim, even when frames are far apart.
use crate::{
    game::{Game, Producer},
    mail::Task,
};

pub const SECONDS: f64 = 20.;
pub const LANES: [i32; 5] = [94, 221, 348, 475, 602];
pub const RIM: i32 = 516;
pub const BASKETS: [&str; 4] = ["Willow", "Berry", "Lagoon", "Royal"];
const DROPS: usize = 24;
const SPEED: f64 = 1000.;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    pub best: u32,
    pub treats: u64,
    pub style: usize,
}

impl Record {
    pub fn save(self) -> String {
        format!("catch {} {} {}", self.best, self.treats, self.style)
    }

    pub fn load(line: &str, stamps: usize) -> Option<Self> {
        let mut f = line.strip_prefix("catch ")?.split_whitespace();
        let best = f.next()?.parse().ok()?;
        let treats = f.next()?.parse().ok()?;
        let style = f.next()?.parse().ok()?;
        // Four groups of six contain 16 whites and 4 golds, plus up to
        // four uninterrupted five-egg bonuses.
        (best <= 36 && style <= stamps / 4 && f.next().is_none()).then_some(Self {
            best,
            treats,
            style,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    White,
    Gold,
    Rotten,
}

#[derive(Clone, Copy)]
pub struct Drop {
    pub lane: usize,
    pub kind: Kind,
    pub start: f64,
    pub impact: f64,
}

impl Drop {
    pub fn y(self, time: f64) -> Option<i32> {
        let f = (time - self.start) / (self.impact - self.start);
        (0.0..1.0)
            .contains(&f)
            .then(|| (196. + (f64::from(RIM) - 196.) * f * f).round() as i32)
    }
}

#[derive(Default, PartialEq, Debug, Clone, Copy)]
pub struct Score {
    pub points: u32,
    pub caught: u32,
    pub gold: u32,
    pub chain: u32,
    pub longest: u32,
}

impl Score {
    fn land(&mut self, kind: Kind, hit: bool) -> Option<&'static str> {
        if kind == Kind::Rotten {
            if !hit {
                return None;
            }
            self.chain = 0;
            self.points = self.points.saturating_sub(2);
            return Some("Rotten! -2");
        }
        if !hit {
            self.chain = 0;
            return Some("Miss");
        }
        self.caught += 1;
        self.gold += u32::from(kind == Kind::Gold);
        self.chain += 1;
        self.longest = self.longest.max(self.chain);
        let bonus = self.chain % 5 == 0;
        self.points += if kind == Kind::Gold { 3 } else { 1 };
        if bonus {
            self.points += 2;
        }
        Some(match (kind, bonus) {
            (Kind::Gold, true) => "Combo! +5",
            (_, true) => "Combo! +3",
            (Kind::Gold, false) => "Gold! +3",
            _ => "+1",
        })
    }

    fn pay(self, g: &mut Game, p: &[Producer]) -> Prize {
        let treats = u64::from(self.points >= 12) + u64::from(self.points >= 25);
        let eggs = (g.normal_eps(p).max(2.) * f64::from(self.points))
            .min(f64::MAX)
            .floor();
        let record = self.points > g.basket.best;
        g.basket.best = g.basket.best.max(self.points);
        g.basket.treats = g.basket.treats.saturating_add(treats);
        g.mail.record(Task::Catch, self.caught);
        g.mail.record(Task::Gold, self.gold);
        g.mail.record(Task::Score, self.points);
        g.mail.record(Task::Chain, self.longest);
        g.earn(eggs);
        Prize {
            eggs,
            treats,
            record,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Prize {
    pub eggs: f64,
    pub treats: u64,
    pub record: bool,
}

#[derive(Clone, Copy)]
pub enum Phase {
    Ready,
    Playing,
    Finished(Prize),
}

pub struct Round {
    pub drops: [Drop; DROPS],
    pub elapsed: f64,
    pub basket: f64,
    pub score: Score,
    pub phase: Phase,
    pub feedback: Option<(i32, f64, &'static str)>,
    last_mouse: i32,
    target: f64,
}

impl Round {
    pub fn new(mut seed: u32) -> Self {
        let mut lane = 2;
        let mut bonus = 0;
        let mut rotten = 0;
        let drops = std::array::from_fn(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            if i % 6 == 0 {
                bonus = (seed >> 12) as usize % 6;
                rotten = (bonus + 2 + (seed >> 20) as usize % 3) % 6;
            }
            lane = (lane + 1 + (seed >> 29) as usize % 4) % LANES.len();
            let kind = if i % 6 == bonus {
                Kind::Gold
            } else if i % 6 == rotten {
                Kind::Rotten
            } else {
                Kind::White
            };
            let n = i as f64;
            let start = 0.35 + n * (0.91 - 0.006 * n);
            Drop {
                lane,
                kind,
                start,
                impact: start + 1.65 - n * 0.017,
            }
        });
        Self {
            drops,
            elapsed: 0.,
            basket: 348.,
            target: 348.,
            last_mouse: -1,
            score: Score::default(),
            phase: Phase::Ready,
            feedback: None,
        }
    }

    pub fn start(&mut self) {
        if matches!(self.phase, Phase::Ready) {
            self.phase = Phase::Playing;
        }
    }

    // True exactly once, when this round has paid out and should be saved.
    pub fn advance(
        &mut self,
        g: &mut Game,
        p: &[Producer],
        dt: f64,
        mouse: i32,
        direction: i32,
    ) -> bool {
        if !matches!(self.phase, Phase::Playing) {
            return false;
        }
        let end = (self.elapsed + dt).min(SECONDS);
        if direction != 0 {
            self.target = (self.basket + f64::from(direction) * SPEED * (end - self.elapsed))
                .clamp(82., 614.);
        } else if self.last_mouse != mouse && (18..678).contains(&mouse) {
            self.target = f64::from(mouse).clamp(82., 614.);
        }
        self.last_mouse = mouse;
        let at = |t: f64| {
            let travel = SPEED * (t - self.elapsed);
            self.basket + (self.target - self.basket).clamp(-travel, travel)
        };
        for drop in &self.drops {
            if self.elapsed < drop.impact && drop.impact <= end {
                let x = LANES[drop.lane];
                let hit = (at(drop.impact) - f64::from(x)).abs() <= 56.;
                if let Some(text) = self.score.land(drop.kind, hit) {
                    self.feedback = Some((x, drop.impact, text));
                }
            }
        }
        self.basket = at(end);
        self.elapsed = end;
        if end == SECONDS {
            self.phase = Phase::Finished(self.score.pay(g, p));
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::producers;

    #[test]
    fn perfect_play_has_time_to_reach_every_lane_and_only_pays_once() {
        let p = producers();
        for seed in 0..50 {
            let mut g = Game {
                n: vec![0; p.len()],
                ..Default::default()
            };
            let mut r = Round::new(seed);
            r.start();
            for drop in r.drops {
                assert!(drop.start < drop.impact && drop.impact < SECONDS);
                let lane = if drop.kind == Kind::Rotten {
                    (drop.lane + 1) % 5
                } else {
                    drop.lane
                };
                assert!(!r.advance(&mut g, &p, drop.impact - r.elapsed + 0.0001, LANES[lane], 0));
            }
            assert_eq!(
                r.score,
                Score {
                    points: 36,
                    caught: 20,
                    gold: 4,
                    chain: 20,
                    longest: 20
                }
            );
            assert!(r.advance(&mut g, &p, 4., 348, 0));
            assert!(!r.advance(&mut g, &p, 24., 348, 0));
            assert_eq!((g.eggs, g.treats()), (72., 2));
            assert!(g.mail.ready(2));
            let saved = Game::decode(&g.encode(), &p).unwrap();
            assert_eq!((saved.basket.best, saved.treats()), (36, 2));
        }
    }

    #[test]
    fn slow_frames_and_fast_frames_agree_and_rotten_eggs_break_chains() {
        let p = producers();
        let run = |dt| {
            let mut g = Game {
                n: vec![0; p.len()],
                ..Default::default()
            };
            let mut r = Round::new(72);
            r.start();
            while !r.advance(&mut g, &p, dt, 475, 0) {}
            (r.score, g.eggs)
        };
        assert_eq!(run(1. / 120.), run(20.));
        let mut score = Score::default();
        for _ in 0..4 {
            score.land(Kind::White, true);
        }
        score.land(Kind::Rotten, false);
        score.land(Kind::Gold, true);
        assert_eq!(score.points, 9);
        score.land(Kind::Rotten, true);
        assert_eq!((score.points, score.chain, score.longest), (7, 0, 5));
        assert!(Record::load("catch 37 0 0", 0).is_none());
        assert!(Record::load("catch 12 1 1", 3).is_none());
    }
}
