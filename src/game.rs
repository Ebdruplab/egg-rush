use crate::{mail::Task, skills::Skill};
use std::{
    collections::BTreeSet,
    fs,
    time::{SystemTime, UNIX_EPOCH},
};
pub const MAX_TIER: u32 = 298;
const FIRST_REALM_COST: f64 = 10_000_000_000.;
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn fmt(n: f64) -> String {
    if n < 1000. {
        return format!("{:.0}", n.floor());
    }
    for (i, u) in ["K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "Dc"]
        .iter()
        .enumerate()
    {
        let v = n / 1000f64.powi(i as i32 + 1);
        let v = if (v - v.round()).abs() < 1e-10 {
            v.round()
        } else {
            v
        };
        if v < 1000. {
            return format!("{:.2}", (v * 100. + 1e-10).floor() / 100.)
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
                + u;
        }
    }
    format!("{n:.2e}")
}
pub struct Producer {
    pub name: String,
    pub cost: f64,
    pub rate: f64,
}
const PRICE_INCREASE: f64 = 0.15;

// powi can round differently for constant and runtime exponents. Use the same
// multiplication order so fixed and Max quotes agree at the purchase boundary.
fn price_multiplier(mut levels: u32) -> f64 {
    let mut result = 1.;
    let mut factor = 1. + PRICE_INCREASE;
    while levels > 0 {
        if levels & 1 != 0 {
            result *= factor;
        }
        factor *= factor;
        levels >>= 1;
    }
    result
}

pub fn producers() -> Vec<Producer> {
    fs::read_to_string("producers.txt")
        .expect("Missing producers.txt")
        .lines()
        .map(|l| {
            let a: Vec<_> = l.split('|').collect();
            let cost: f64 = a[1].parse().expect("Invalid price in producers.txt");
            let rate: f64 = a[2].parse().expect("Invalid rate in producers.txt");
            assert!(
                cost.is_finite() && cost >= 1. && rate.is_finite() && rate > 0.,
                "Invalid producer values"
            );
            Producer {
                name: a[0].into(),
                cost,
                rate,
            }
        })
        .collect()
}
pub struct Item {
    pub id: String,
    pub slot: usize,
    pub name: String,
    pub cost: f64,
    pub tier: u32,
    pub bounds: (i32, i32, i32, i32),
    pub pixels: Vec<(i32, i32, u32)>,
}
fn price(s: &str) -> Option<f64> {
    for (unit, m) in [
        ("qa", 1e15),
        ("qi", 1e18),
        ("sx", 1e21),
        ("sp", 1e24),
        ("oc", 1e27),
        ("no", 1e30),
        ("dc", 1e33),
    ] {
        if let Some(n) = s.strip_suffix(unit) {
            let v = n.parse::<f64>().ok()? * m;
            return (v.is_finite() && v >= 0.).then_some(v);
        }
    }
    let (n, m) = match s.chars().last()? {
        'k' => (&s[..s.len() - 1], 1e3),
        'm' => (&s[..s.len() - 1], 1e6),
        'b' => (&s[..s.len() - 1], 1e9),
        't' => (&s[..s.len() - 1], 1e12),
        _ => (s, 1.),
    };
    let v = n.parse::<f64>().ok()? * m;
    (v.is_finite() && v >= 0.).then_some(v)
}
// The filename controls listing and price. Only the ID inside the file is
// persisted, so players keep purchases after a rename or balance change.
pub(crate) fn item(stem: &str, body: &str) -> Option<Item> {
    let a: Vec<_> = stem.split('-').collect();
    if a.len() != 4 {
        return None;
    }
    let mut lines = body.lines();
    let mut head = lines.next()?.split_whitespace();
    let id = head.next()?.to_string();
    if id.contains('|') {
        return None;
    }
    let x = head.next()?.parse::<i32>().ok()?;
    let y = head.next()?.parse::<i32>().ok()?;
    let colors: Vec<_> = lines
        .next()?
        .split_whitespace()
        .map(|s| u32::from_str_radix(s, 16))
        .collect::<Result<_, _>>()
        .ok()?;
    let mut pixels = vec![];
    for (j, l) in lines.enumerate() {
        for (i, c) in l.chars().enumerate() {
            if c != '.' {
                pixels.push((
                    x.checked_add(i.try_into().ok()?)?,
                    y.checked_add(j.try_into().ok()?)?,
                    *colors.get(c.to_digit(16)? as usize)?,
                ))
            }
        }
    }
    // Clip to the actual hen canvas before computing thumbnail bounds.
    pixels.retain(|&(x, y, _)| (0..48).contains(&x) && (0..44).contains(&y));
    let left = pixels.iter().map(|p| p.0).min()?;
    let top = pixels.iter().map(|p| p.1).min()?;
    let width = pixels.iter().map(|p| p.0).max()? - left + 1;
    let height = pixels.iter().map(|p| p.1).max()? - top + 1;
    Some(Item {
        id,
        slot: ["body", "neck", "eyes", "hat"]
            .iter()
            .position(|v| *v == a[1])?,
        name: a[2]
            .chars()
            .enumerate()
            .fold(String::new(), |mut s, (i, c)| {
                if i > 0 && c.is_uppercase() {
                    s.push(' ')
                }
                s.push(c);
                s
            }),
        cost: price(a[0])?,
        tier: a[3].strip_prefix('t')?.parse().ok()?,
        bounds: (left, top, width, height),
        pixels,
    })
}
pub fn clothes() -> Vec<Item> {
    let mut items = Vec::new();
    let mut ids = BTreeSet::new();
    for e in fs::read_dir("clothes").unwrap().flatten() {
        let p = e.path();
        if p.extension().and_then(|v| v.to_str()) != Some("pix") {
            continue;
        }
        if let Some(i) = item(
            &p.file_stem().unwrap().to_string_lossy(),
            &fs::read_to_string(&p).unwrap_or_default(),
        ) {
            if ids.insert(i.id.clone()) {
                items.push(i);
                continue;
            }
        }
        eprintln!("Skipped invalid or duplicate item {}", p.display())
    }
    items.sort_by(|a, b| a.tier.cmp(&b.tier).then(a.cost.total_cmp(&b.cost)));
    items
}
#[derive(Default)]
pub struct Game {
    pub coop: crate::coop::Coop,
    pub adventures: crate::adventures::Adventures,
    pub mail: crate::mail::Mail,
    pub basket: crate::egg_catch::Record,
    pub eggs: f64,
    pub total: f64,
    pub taps: u64,
    pub tier: u32,
    pub n: Vec<u32>,
    pub owned: BTreeSet<String>,
    pub worn: [String; 4],
    pub wins: u32,
    pub streak: u32,
    pub best: u32,
    pub gap: f64,
    pub timer: f64,
    pub hits: u32,
    pub rush: f64,
    pub mute: bool,
    pub medals: BTreeSet<String>,
    pub run_eggs: f64,
    pub feathers: u64,
    pub skills: u16,
    pub attack_count: u32,
    pub attack_gap: f64,
    pub phase_hits: u32,
    pub exposed: u32,
    pub resets: u32,
    pub highest: u32,
    pub boss_wins: u32,
    pub boss_losses: u32,
    pub hp: f64,
    pub max_hp: f64,
    pub cooldown: f64,
    pub fury: f64,
    pub battle: f64,
    pub loot: f64,
    pub play_secs: f64,
    pub peak_rate: f64,
    pub away_seconds: u64,
}
impl Game {
    pub fn goal(&self) -> f64 {
        FIRST_REALM_COST * 10f64.powi(self.tier as i32)
    }
    fn normal_boost(&self) -> f64 {
        self.bonus() * 2f64.powi(self.tier as i32) * (1. + self.wins as f64 * 0.1)
    }
    pub fn boost(&self) -> f64 {
        self.normal_boost() * if self.rush > 0. { 3. } else { 1. }
    }
    // These bonuses are common to every farm. Compute them once per income
    // calculation, since a single frame can request several independent quotes.
    fn producer_bonus(&self, boost: f64) -> f64 {
        self.coop.factor(1)
            * (if self.has(Skill::Feed) { 1.25 } else { 1. })
            * (if self.has(Skill::Bounty) { 2. } else { 1. })
            * boost
    }
    fn output(rate: f64, count: u32, bonus: f64) -> f64 {
        rate * bonus * 2f64.powi((count / 10) as i32)
    }
    pub fn unit(&self, p: &[Producer], i: usize) -> f64 {
        Self::output(p[i].rate, self.n[i], self.producer_bonus(self.boost()))
    }
    pub fn eps(&self, p: &[Producer]) -> f64 {
        self.production(p, self.boost())
    }
    pub fn normal_eps(&self, p: &[Producer]) -> f64 {
        self.production(p, self.normal_boost())
    }
    fn production(&self, p: &[Producer], boost: f64) -> f64 {
        let bonus = self.producer_bonus(boost);
        self.n
            .iter()
            .enumerate()
            .filter(|(_, n)| **n != 0)
            .map(|(i, &n)| n as f64 * Self::output(p[i].rate, n, bonus))
            .fold(0., |total, income| total + income)
    }
    pub fn tap(&self, p: &[Producer]) -> f64 {
        (self.boost() + self.eps(p) * 0.05)
            * self.coop.factor(0)
            * self.streak_multiplier() as f64
            * if self.has(Skill::Beak) { 1.5 } else { 1. }
    }
    pub fn earn(&mut self, v: f64) {
        self.run_eggs = (self.run_eggs + v).min(f64::MAX);
        self.eggs = (self.eggs + v).min(f64::MAX);
        self.total = (self.total + v).min(f64::MAX)
    }
    pub fn collect_offline(&mut self, p: &[Producer]) -> (u64, f64) {
        let paid = std::mem::take(&mut self.away_seconds).min(self.offline_cap());
        let eggs = (paid as f64 * self.normal_eps(p)).min(f64::MAX);
        self.earn(eggs);
        (paid, eggs)
    }
    pub fn quote(&self, p: &[Producer], i: usize, mode: usize) -> (u32, f64) {
        let first = p[i].cost * self.coop.factor(11) * price_multiplier(self.n[i]);
        let mut n = match mode {
            0 => 1,
            1 => 10,
            _ => ((self.eggs * PRICE_INCREASE / first).ln_1p() / (1. + PRICE_INCREASE).ln())
                .floor()
                .max(1.) as u32,
        };
        // Do not introduce geometric-series rounding into a one-unit quote.
        let cost = |q| {
            if q == 1 {
                first.ceil()
            } else {
                (first * ((price_multiplier(q) - 1.) / PRICE_INCREASE) - 1e-7).ceil()
            }
        };
        // Logarithms can round either way at an exact purchase boundary.
        if mode == 2 && cost(n + 1) <= self.eggs {
            n += 1;
        }
        while n > 1 && mode == 2 && cost(n) > self.eggs {
            n -= 1
        }
        (n, cost(n))
    }
    pub fn buy(&mut self, p: &[Producer], i: usize, mode: usize) {
        let (n, c) = self.quote(p, i, mode);
        if self.eggs >= c {
            self.eggs -= c;
            self.n[i] += n;
            self.mail.record(Task::Build, n);
        }
    }
    pub fn wear(&mut self, v: &Item) {
        if self.tier < v.tier && !self.owned.contains(&v.id) {
            return;
        }
        if !self.owned.contains(&v.id) {
            if self.eggs < v.cost {
                return;
            }
            self.eggs -= v.cost;
            self.owned.insert(v.id.clone());
        }
        let s = &mut self.worn[v.slot];
        *s = if *s == v.id {
            String::new()
        } else {
            v.id.clone()
        }
    }
    pub fn upgrade(&mut self) {
        if self.eggs >= self.goal() && self.tier < MAX_TIER {
            self.eggs -= self.goal();
            self.tier += 1;
            self.highest = self.highest.max(self.tier)
        }
    }
    pub fn target(&self) -> u32 {
        20 + self.wins.min(20)
    }
    pub fn streak_window(&self) -> f64 {
        self.coop.perk(3) + if self.has(Skill::Patience) { 2.5 } else { 1.3 }
    }
    pub fn start(&mut self) {
        if self.coop.remaining <= 0. && self.battle <= 0. && self.timer <= 0. && self.rush <= 0. {
            self.timer = self.trial_seconds();
            self.hits = 0
        }
    }
    pub fn click(&mut self, p: &[Producer]) -> f64 {
        self.gap = 0.;
        self.streak = self.streak.saturating_add(1);
        self.best = self.best.max(self.streak);
        self.taps = self.taps.saturating_add(1);
        self.mail.record(Task::Tap, 1);
        self.mail.record(Task::Streak, self.streak);
        let v = self.tap(p);
        self.earn(v);
        self.strike(p);
        if self.timer > 0. {
            self.hits += 1;
            if self.hits >= self.target() {
                self.timer = 0.;
                self.wins = self.wins.saturating_add(1);
                self.mail.record(Task::Trial, 1);
                self.rush = self.coop.perk(7) + if self.has(Skill::Golden) { 60. } else { 30. }
            }
        }
        v
    }
    pub fn tick(&mut self, p: &[Producer], dt: f64) {
        self.play_secs += dt;
        self.coop.tick(dt);
        self.adventures.tick(dt);
        self.tick_battle(dt);
        self.gap += dt;
        if self.gap > self.streak_window() {
            self.streak = 0
        }
        let dt = dt.min(self.offline_cap() as f64);
        // A frame can straddle the end of a 3x rush. If it expires, the
        // new rate is unboosted, so credit two extra copies of the overlap.
        let bonus = self.rush.min(dt);
        self.rush = (self.rush - dt).max(0.);
        self.timer = (self.timer - dt).max(0.);
        let rate = self.eps(p);
        self.peak_rate = self.peak_rate.max(rate);
        self.earn(rate * if self.rush > 0. { dt } else { dt + bonus * 2. })
    }
    pub fn encode(&self) -> String {
        format!(
            "{} {} {} {} {} {} {} {}\n{}\n{}\n{}\nv3 {} {} {} {} {} {} {} {} {}\n{}\n{}\n{}\n{}\n{}\n",
            now(),
            self.eggs,
            self.total,
            self.taps,
            self.tier,
            self.wins,
            self.mute,
            self.best,
            self.n
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(" "),
            self.owned.iter().cloned().collect::<Vec<_>>().join(" "),
            self.worn.join("|"),
            self.run_eggs,
            self.feathers,
            self.resets,
            self.highest,
            self.boss_wins,
            self.boss_losses,
            self.play_secs,
            self.peak_rate,
            self.skills,
            self.medals.iter().cloned().collect::<Vec<_>>().join("|"),
            self.coop.save(),
            self.adventures.save(),
            self.mail.save(),
            self.basket.save()
        )
    }
    pub fn decode(text: &str, p: &[Producer]) -> Option<Self> {
        let mut l = text.lines();
        let mut a = l.next()?.split_whitespace();
        let time = a.next()?.parse().ok()?;
        let mut g = Self {
            eggs: a.next()?.parse().ok()?,
            total: a.next()?.parse().ok()?,
            taps: a.next()?.parse().ok()?,
            tier: a.next()?.parse().ok()?,
            wins: a.next()?.parse().ok()?,
            mute: a.next()?.parse().ok()?,
            best: a.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            n: l.next()?
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?,
            owned: l.next()?.split_whitespace().map(String::from).collect(),
            worn: l
                .next()?
                .split('|')
                .map(String::from)
                .collect::<Vec<_>>()
                .try_into()
                .ok()?,
            ..Default::default()
        };
        // Old saves can gain new rows, but never silently discard progress.
        if g.n.is_empty()
            || g.n.len() > p.len()
            || g.tier > MAX_TIER
            || !g.eggs.is_finite()
            || g.eggs < 0.
            || !g.total.is_finite()
            || g.total < 0.
            // Larger levels cannot be bought at the 15% price curve with finite balances.
            || g.n.iter().any(|&v| v > 5100)
        {
            return None;
        }
        g.n.resize(p.len(), 0);
        if let Some(extra) = l.next() {
            let mut fields = extra.split_whitespace();
            let version = fields.next()?;
            if !matches!(version, "v2" | "v3") {
                return None;
            }
            g.run_eggs = fields.next()?.parse().ok()?;
            g.feathers = fields.next()?.parse().ok()?;
            g.resets = fields.next()?.parse().ok()?;
            g.highest = fields.next()?.parse().ok()?;
            g.boss_wins = fields.next()?.parse().ok()?;
            g.boss_losses = fields.next()?.parse().ok()?;
            g.play_secs = fields.next()?.parse().ok()?;
            g.peak_rate = fields.next()?.parse().ok()?;
            if version == "v3" {
                g.skills = fields.next()?.parse().ok()?;
                if !g.valid_skills() {
                    return None;
                }
            }
            g.medals = l
                .next()?
                .split('|')
                .filter(|v| !v.is_empty())
                .map(String::from)
                .collect();
            if let Some(line) = l.next() {
                g.coop = crate::coop::Coop::load(line)?;
                if let Some(trips) = l.next() {
                    g.adventures = crate::adventures::Adventures::load(trips, &g.coop)?;
                    if let Some(mail) = l.next().filter(|s| !s.trim().is_empty()) {
                        g.mail = crate::mail::Mail::load(mail)?;
                        g.basket = crate::egg_catch::Record::load(l.next()?, g.mail.stamps())?;
                    }
                }
            }
            if [g.run_eggs, g.play_secs, g.peak_rate]
                .iter()
                .any(|v| !v.is_finite() || *v < 0.)
                || g.highest > MAX_TIER
            {
                return None;
            }
        } else {
            g.run_eggs = g.total;
            g.highest = g.tier;
        }
        if !g.eps(p).is_finite() {
            return None;
        }
        g.gap = 5.;
        // The earnings cap only limits eggs. Timers use the full absence.
        g.away_seconds = now().saturating_sub(time);
        g.coop.cooldown = (g.coop.cooldown - g.away_seconds as f64).max(0.);
        g.adventures.tick(g.away_seconds as f64);
        Some(g)
    }
}
