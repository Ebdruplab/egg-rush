use crate::{
    coop::Coop,
    flock::{form, level},
    game::{Game, Producer},
};

pub struct Route {
    pub name: &'static str,
    pub seconds: u32,
    pub treats: u64,
    production: f64,
    minimum: f64,
}

// Each route has a single slot. Keep this order stable in saves.
pub const ROUTES: [Route; 3] = [
    Route {
        name: "Clover Trail",
        seconds: 60,
        treats: 1,
        production: 15.,
        minimum: 50.,
    },
    Route {
        name: "Crystal Caverns",
        seconds: 300,
        treats: 3,
        production: 90.,
        minimum: 300.,
    },
    Route {
        name: "Dragon Peak",
        seconds: 900,
        treats: 7,
        production: 300.,
        minimum: 1000.,
    },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trip {
    pub chick: usize,
    pub remaining: f64,
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Adventures {
    pub trips: [Option<Trip>; ROUTES.len()],
    pub treats: u64,
}

impl Adventures {
    pub fn away(&self, id: usize) -> bool {
        self.trips.iter().flatten().any(|trip| trip.chick == id)
    }

    pub fn ready(&self) -> usize {
        self.trips
            .iter()
            .flatten()
            .filter(|trip| trip.remaining == 0.)
            .count()
    }

    pub fn tick(&mut self, dt: f64) {
        for trip in self.trips.iter_mut().flatten() {
            trip.remaining = (trip.remaining - dt).max(0.);
        }
    }

    pub fn save(&self) -> String {
        let mut line = format!("adventures {}", self.treats);
        for slot in self.trips {
            match slot {
                Some(trip) => line.push_str(&format!(" {}:{}", trip.chick, trip.remaining)),
                None => line.push_str(" -"),
            }
        }
        line
    }

    pub fn load(line: &str, coop: &Coop) -> Option<Self> {
        let mut fields = line.split_whitespace();
        if fields.next()? != "adventures" {
            return None;
        }
        let mut adventures = Self {
            treats: fields.next()?.parse().ok()?,
            ..Default::default()
        };
        for (i, route) in ROUTES.iter().enumerate() {
            let slot = fields.next()?;
            if slot == "-" {
                continue;
            }
            let (id, time) = slot.split_once(':')?;
            let chick = id.parse().ok()?;
            let remaining = time.parse().ok()?;
            if chick >= coop.flock()
                || coop.buddy == chick + 1
                || adventures.away(chick)
                || !(0.0..=f64::from(route.seconds)).contains(&remaining)
            {
                return None;
            }
            adventures.trips[i] = Some(Trip { chick, remaining });
        }
        fields.next().is_none().then_some(adventures)
    }
}

pub fn bonus(step: u8) -> u8 {
    (level(step) - 1) * 5 + form(step) as u8 * 15
}

impl Game {
    pub fn resting(&self, id: usize) -> bool {
        id < self.coop.flock() && self.coop.buddy != id + 1 && !self.adventures.away(id)
    }

    pub fn send(&mut self, route: usize, chick: usize) -> bool {
        if !self.resting(chick) || !matches!(self.adventures.trips.get(route), Some(None)) {
            return false;
        }
        self.adventures.trips[route] = Some(Trip {
            chick,
            remaining: f64::from(ROUTES[route].seconds),
        });
        true
    }

    pub fn recall(&mut self, route: usize) -> Option<usize> {
        let slot = self.adventures.trips.get_mut(route)?;
        let trip = slot.as_ref()?;
        if trip.remaining == 0. {
            return None;
        }
        slot.take().map(|t| t.chick)
    }

    // Quote and pay from the current farm, so old trips cannot skip a new
    // prestige run. A temporary rush never changes the value of the chest.
    pub fn treasure(&self, p: &[Producer], route: &Route, step: u8) -> f64 {
        let eggs = (self.normal_eps(p) * route.production).max(route.minimum);
        (eggs * (1. + f64::from(bonus(step)) / 100.))
            .min(f64::MAX)
            .floor()
    }

    pub fn claim(&mut self, p: &[Producer], route: usize) -> Option<(usize, f64, u64)> {
        let trip = (*self.adventures.trips.get(route)?)?;
        if trip.remaining > 0. {
            return None;
        }
        let reward = &ROUTES[route];
        let eggs = self.treasure(p, reward, self.coop.training[trip.chick]);
        self.adventures.trips[route] = None;
        self.adventures.treats = self.adventures.treats.saturating_add(reward.treats);
        self.mail.record(crate::mail::Task::Chest, 1);
        self.earn(eggs);
        Some((trip.chick, eggs, reward.treats))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::producers;

    fn game(p: &[Producer]) -> Game {
        Game {
            n: vec![0; p.len()],
            coop: Coop {
                wins: 8,
                buddy: 1,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn only_resting_chicks_can_travel_and_each_returns_once() {
        let p = producers();
        let mut g = game(&p);
        assert!(!g.send(0, 0)); // active companion
        assert!(!g.send(0, 4)); // not hatched
        assert!(!g.send(3, 1));
        assert!(g.send(0, 1));
        assert!(!g.send(1, 1));
        assert!(!g.send(0, 2));
        assert!(g.send(1, 2));
        assert!(g.send(2, 3));
        assert!(!g.toggle_buddy(1));
        assert!(!g.train(1));
        assert_eq!(g.claim(&p, 0), None);
        assert_eq!(g.recall(2), Some(3));
        assert!(g.resting(3));
        assert_eq!(g.treats(), 16);
        g.start();
        assert!(g.timer > 0.);
        g.tick(&p, 60.);
        assert_eq!(g.adventures.ready(), 1);
        assert_eq!(g.recall(0), None);
        assert_eq!(g.claim(&p, 0), Some((1, 50., 1)));
        assert_eq!(g.claim(&p, 0), None);
        assert_eq!((g.eggs, g.total, g.run_eggs), (50., 50., 50.));
        assert_eq!(g.treats(), 17);
        assert!(g.train(1));
        assert!(g.toggle_buddy(1));
        assert_eq!(g.adventures.trips[1].unwrap().remaining, 240.);
    }

    #[test]
    fn old_saves_offline_completion_and_prestige() {
        let p = producers();
        let mut g = game(&p);
        let old = g.encode().split_once("adventures").unwrap().0.to_owned();
        assert_eq!(
            Game::decode(&old, &p).unwrap().adventures,
            Adventures::default()
        );
        g.n[0] = 10;
        g.coop.training[1] = 5;
        let eggs = g.treasure(&p, &ROUTES[0], 5);
        assert_eq!(eggs, 486.);
        assert!(g.send(0, 1));
        assert!(g.send(2, 2));
        g.rush = 10.;
        assert_eq!(g.treasure(&p, &ROUTES[0], 5), eggs);
        g.tick(&p, 60.);
        assert_eq!(g.claim(&p, 0), Some((1, eggs, 1)));
        let mut g = Game::decode(&g.encode(), &p).unwrap();
        assert!(g.adventures.trips[2].unwrap().remaining > 0.);
        assert_eq!(g.adventures.treats, 1);
        g.earn(crate::progression::prestige_goal(g.resets));
        assert!(g.prestige());
        // Timestamp zero simulates a long absence without sleeping in tests.
        let raw = g.encode();
        let overnight = format!("0 {}", raw.split_once(' ').unwrap().1);
        let mut g = Game::decode(&overnight, &p).unwrap();
        assert!(g.adventures.away(2));
        assert_eq!(g.adventures.ready(), 1);
        assert_eq!(g.claim(&p, 2), Some((2, 1000., 7)));
        let g = Game::decode(&g.encode(), &p).unwrap();
        assert_eq!((g.eggs, g.adventures.treats, g.treats()), (1000., 8, 8));
        assert_eq!(g.adventures.ready(), 0);
    }

    #[test]
    fn corrupt_trips_cannot_create_rewards_or_invalid_chicks() {
        let p = producers();
        let g = game(&p);
        for invalid in [
            "1:NaN - -",
            "1:61 - -",
            "2:-1 - -",
            "0:0 - -",
            "4:4 - -",
            "1:1 1:2 -",
            "1:0 -",
            "garbage - -",
            "- - - 0:0",
        ] {
            let raw = g
                .encode()
                .replace("adventures 0 - - -", &format!("adventures 0 {invalid}"));
            assert!(Game::decode(&raw, &p).is_none(), "{invalid}");
        }
    }
}
