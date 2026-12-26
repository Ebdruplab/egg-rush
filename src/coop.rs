use crate::game::{Game, Producer};
use image::RgbaImage;

pub const LOOKS: [(&str, u32, u32); 16] = [
    ("Vanilla", 0xfff8de, 0),
    ("Chestnut", 0xbf683f, 0),
    ("Buttercup", 0xffd343, 0),
    ("Slate", 0x8792b2, 0),
    ("Strawberry", 0xff8eae, 0),
    ("Mint", 0x65efbd, 0),
    ("Plum", 0xc891fa, 0),
    ("Sky", 0x7ad8ff, 0),
    ("Cow Print", 0xfffbed, 1),
    ("Watermelon", 0xf45160, 2),
    ("Bumblehen", 0xffcc34, 3),
    ("Kiwi", 0xb5e451, 5),
    ("Disco", 0xff60cb, 7),
    ("Galaxy", 0x574996, 10),
    ("Lava", 0xff7034, 15),
    ("Rainbow", 0xff5757, 20),
];
pub const CHICKS: [(&str, u32, u32); 12] = [
    ("Nugget", 0xffd23c, 1),
    ("Pickle", 0x9bea51, 3),
    ("Bubbles", 0x82e8ff, 5),
    ("Pudding", 0xff9ec5, 8),
    ("Sir Peep", 0xc6b0ff, 12),
    ("Yolkzilla", 0x4defbc, 20),
    ("Cinder", 0xff8049, 23),
    ("Luna", 0x91aaff, 26),
    ("Truffle", 0xc98d72, 30),
    ("Ticktock", 0xffbe56, 35),
    ("Frosty", 0x80e4ff, 40),
    ("Clover", 0x62d68c, 45),
];
const RAINBOW: [u32; 7] = [
    0xff6577, 0xff983d, 0xffe854, 0x84e363, 0x55dfdb, 0x77a4ff, 0xd78aff,
];
#[derive(Default)]
pub struct Coop {
    pub training: [u8; 12],
    pub look: usize,
    pub buddy: usize,
    pub wins: u32,
    pub remaining: f64,
    pub cooldown: f64,
    pub caught: u32,
    pub seed: u32,
    pub prize: f64,
}
impl Coop {
    pub fn flock(&self) -> usize {
        CHICKS.iter().filter(|v| v.2 <= self.wins).count()
    }
    pub fn unlocked(&self) -> usize {
        LOOKS.iter().filter(|v| v.2 <= self.wins).count()
    }
    pub fn tick(&mut self, dt: f64) {
        self.remaining = (self.remaining - dt).max(0.);
        self.cooldown = (self.cooldown - dt).max(0.);
    }
    pub fn target(&self) -> (i32, i32) {
        let t = self.remaining as f32;
        let i = (self.seed.wrapping_add(self.caught * 5) % 9) as i32;
        (
            125 + (i % 3) * 218 + (t * 2.7).sin().mul_add(33., 0.) as i32,
            235 + (i / 3) * 125 + ((t * 3.1).cos() * 18.) as i32,
        )
    }
    pub fn save(&self) -> String {
        format!(
            "coop {} {} {} {} {}",
            self.look,
            self.buddy,
            self.wins,
            self.cooldown,
            self.training
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
    }
    pub fn load(line: &str) -> Option<Self> {
        let mut a = line.split_whitespace();
        if a.next()? != "coop" {
            return None;
        }
        let mut c = Self {
            look: a.next()?.parse().ok()?,
            buddy: a.next()?.parse().ok()?,
            wins: a.next()?.parse().ok()?,
            cooldown: a.next()?.parse().ok()?,
            ..Default::default()
        };
        // Older salons ended at cooldown. A present training row must be
        // complete and valid before it can index the evolution tables.
        if let Some(row) = a.next() {
            c.training = row
                .split(',')
                .map(str::parse)
                .collect::<Result<Vec<u8>, _>>()
                .ok()?
                .try_into()
                .ok()?;
            if c.training.iter().any(|&v| v > 11) || c.training[c.flock()..].iter().any(|&v| v != 0)
            {
                return None;
            }
        }
        (c.look < c.unlocked() && c.buddy <= c.flock() && (0.0..=30.).contains(&c.cooldown))
            .then_some(c)
    }
}
impl Game {
    pub fn hunt(&mut self) {
        if self.battle <= 0.
            && self.timer <= 0.
            && self.rush <= 0.
            && self.coop.remaining <= 0.
            && self.coop.cooldown <= 0.
        {
            self.coop.remaining = 10. + self.coop.perk(2);
            self.coop.caught = 0;
            self.coop.seed = (self.play_secs * 1000.) as u32 % 9;
        }
    }
    pub fn catch(&mut self, p: &[Producer], x: i32, y: i32) -> bool {
        if self.coop.remaining <= 0. {
            return false;
        }
        let (u, v) = self.coop.target();
        if (x - u).abs() > 36 || (y - v).abs() > 42 {
            return false;
        }
        self.coop.caught += 1;
        if self.coop.caught == 5 {
            let before = self.coop.flock();
            self.coop.wins = self.coop.wins.saturating_add(1);
            self.mail.record(crate::mail::Task::Hunt, 1);
            if before == 0 && self.coop.flock() > before {
                self.coop.buddy = self.coop.flock();
            }
            self.coop.prize = (self.eps(p) * 30.)
                .max(75.)
                .mul_add(self.coop.factor(8), 0.)
                .floor();
            self.earn(self.coop.prize);
            self.coop.remaining = 0.;
            self.coop.cooldown = 30.;
        }
        true
    }
}
// Recolor only feather pixels before adding facial details and clothing.
pub fn dye(im: &mut RgbaImage, look: usize, clock: f64) {
    if look == 0 {
        return;
    }
    let frame = (clock * 3.) as u32;
    for (x, y, p) in im.enumerate_pixels_mut() {
        let [r, g, b, a] = p.0;
        let shade = match u32::from_be_bytes([0, r, g, b]) {
            0xfff8de => 100,
            0xfff0cc => 95,
            0xecc295 => 78,
            0xe6b889 => 75,
            0xffdfa1 => 88,
            0xb77250 => 55,
            _ => continue,
        };
        let spot = (x * 13 + y * 7 + x * y) % 41;
        let color = match look {
            8 if ((x as i32 - 29).pow(2) + (y as i32 - 29).pow(2) < 16)
                || ((x as i32 - 18).pow(2) + (y as i32 - 11).pow(2) < 24)
                || ((x as i32 - 12).pow(2) + (y as i32 - 32).pow(2) < 22)
                || x > 38 =>
            {
                0x493451
            }
            9 if y > 34 || x > 36 => 0x44cc72,
            9 if spot < 2 => 0x582741,
            10 if ((x + y / 3) / 5) % 2 == 0 => 0x61364a,
            11 if y > 34 || x > 35 => 0x8c542d,
            11 if spot < 3 => 0x34472d,
            12 => RAINBOW[((x / 4 + y / 4 * 3 + frame) % 7) as usize],
            13 if spot == 0 => 0xffffb0,
            13 if (x + y) % 11 < 4 => 0x886ae2,
            14 if (x + y / 2) % 8 < 2 => 0xffdc41,
            14 if (x + y / 2) % 8 > 4 => 0x8c2239,
            15 => RAINBOW[((x / 5 + y / 8 + frame) % 7) as usize],
            _ => LOOKS[look].1,
        };
        let [_, r, g, b] = color.to_be_bytes();
        let dark = |v: u8| (v as u32 * shade / 100) as u8;
        p.0 = [dark(r), dark(g), dark(b), a];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art::hen, game::*, ui::Ui};
    #[test]
    fn egg_hunt_rewards_and_old_saves() {
        let p = producers();
        let items = clothes();
        let mut ui = Ui::new(0, &items);
        let g = Game {
            gap: 5.,
            n: vec![0; p.len()],
            ..Default::default()
        };
        let raw = g.encode();
        let mut g = Game::decode(raw.split("coop ").next().unwrap(), &p).unwrap();
        assert_eq!(g.coop.unlocked(), 8);
        ui.input(&mut g, &p, &items, 75, 120);
        assert_eq!(ui.tab, 6);
        ui.input(&mut g, &p, &items, 950, 485);
        assert_eq!(g.coop.look, 0);
        g.hunt();
        g.tick(&p, 11.);
        assert_eq!(g.coop.wins, 0);
        for win in 1..=20 {
            ui.input(&mut g, &p, &items, 75, 160);
            assert!(g.coop.remaining > 0.);
            g.start();
            g.fight(&p);
            assert_eq!(g.battle + g.timer, 0.);
            assert!(!g.catch(&p, 10, 10));
            for _ in 0..5 {
                g.tick(&p, 0.65);
                let (x, y) = g.coop.target();
                ui.input(&mut g, &p, &items, x, y);
            }
            assert_eq!(g.coop.wins, win);
            g.hunt();
            assert_eq!(g.coop.remaining, 0.);
            g.tick(&p, 30.1);
        }
        assert_eq!(g.eggs, 1500.);
        assert_eq!(g.coop.flock(), 6);
        assert_eq!(g.bonus(), 1.3);
        ui.input(&mut g, &p, &items, 950, 485);
        assert_eq!(g.coop.look, 15);
        g.earn(crate::progression::prestige_goal(g.resets));
        assert!(g.prestige());
        let mut loaded = Game::decode(&g.encode(), &p).unwrap();
        assert_eq!(
            (loaded.coop.look, loaded.coop.wins, loaded.coop.buddy),
            (15, 20, 1)
        );
        loaded.eggs = 650.;
        ui.notify("Yolkzilla hatched! +5%   +75 eggs".into());
        loaded.wear(items.iter().find(|it| it.id == "bow").unwrap());
        ui.draw(&loaded, &p, &items, 0., 0.);
        ui.img.save("target/colors.png").unwrap();
        loaded.hunt();
        ui.draw(&loaded, &p, &items, 0., 0.);
        ui.img.save("target/hunt.png").unwrap();
    }
    #[test]
    fn distinct_colors_and_animated_patterns() {
        let mut g = Game::default();
        let mut sprites = std::collections::BTreeSet::new();
        for i in 0..LOOKS.len() {
            g.coop.look = i;
            let a = hen(&g, &[], 0.);
            assert_eq!(a == hen(&g, &[], 1.), !matches!(i, 12 | 15));
            assert!(sprites.insert(a.into_raw()));
        }
    }
}
