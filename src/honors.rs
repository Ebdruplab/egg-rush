use crate::game::{Game, Item};

pub const CATEGORIES: [&str; 6] = ["All", "Farm", "Style", "Taps", "Trials", "Lands"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Collection {
    Set,
    Realm,
    Slot,
}

enum Stat {
    Hunts,
    Boss,
    Resets,
    Feathers,
    Taps,
    Eggs,
    Tier,
    Wins,
    Best,
    Count,
    Clothes,
    Types,
    Producer(usize),
    Pair(usize, usize),
    Level(u32),
    Collection(Collection, Vec<String>),
}
impl Stat {
    fn parse(code: &str, items: &[Item]) -> Self {
        let collection = |kind, check: &dyn Fn(&Item) -> bool| {
            Self::Collection(
                kind,
                items
                    .iter()
                    .filter(|v| check(v))
                    .map(|v| v.id.clone())
                    .collect(),
            )
        };
        match code {
            "hunts" => Self::Hunts,
            "boss" => Self::Boss,
            "resets" => Self::Resets,
            "feathers" => Self::Feathers,
            "taps" => Self::Taps,
            "eggs" => Self::Eggs,
            "tier" => Self::Tier,
            "wins" => Self::Wins,
            "best" => Self::Best,
            "count" => Self::Count,
            "clothes" => Self::Clothes,
            "types" => Self::Types,
            _ => match code.split_once(':') {
                Some(("level", n)) => Self::Level(n.parse().expect("Invalid producer level")),
                Some(("pair", ids)) => {
                    let (a, b) = ids.split_once(',').expect("Expected two producers");
                    Self::Pair(a.parse().unwrap(), b.parse().unwrap())
                }
                Some(("set", prefix)) => collection(Collection::Set, &|v| v.id.starts_with(prefix)),
                Some(("realm", n)) => {
                    let tier: u32 = n.parse().expect("Invalid tier");
                    collection(Collection::Realm, &|v| v.tier == tier)
                }
                Some(("slot", slot)) => {
                    let i = ["body", "neck", "eyes", "hat"]
                        .iter()
                        .position(|v| *v == slot)
                        .expect("Invalid slot");
                    collection(Collection::Slot, &|v| v.slot == i)
                }
                _ => Self::Producer(
                    code.strip_prefix('p')
                        .expect("Unknown achievement stat")
                        .parse()
                        .expect("Invalid producer index"),
                ),
            },
        }
    }
}
pub struct Honor {
    pub title: String,
    pub label: String,
    pub goal: f64,
    stat: Stat,
}
// Between player actions, only lifetime egg production can unlock an honor.
// Check the next threshold in constant time, including after a long frame.
pub fn next_egg_goal(honors: &[Honor], total: f64) -> f64 {
    honors
        .iter()
        .filter(|h| matches!(h.stat, Stat::Eggs) && h.goal > total)
        .map(|h| h.goal)
        .fold(f64::INFINITY, f64::min)
}

impl Honor {
    pub fn collection(&self, kind: Collection) -> Option<&[String]> {
        match &self.stat {
            Stat::Collection(k, ids) if *k == kind => Some(ids),
            _ => None,
        }
    }
    pub fn category(&self) -> usize {
        match self.stat {
            Stat::Collection(..) | Stat::Clothes => 2,
            Stat::Best | Stat::Taps => 3,
            Stat::Wins | Stat::Boss | Stat::Hunts => 4,
            Stat::Tier | Stat::Resets | Stat::Feathers => 5,
            _ => 1,
        }
    }
    pub fn value(&self, g: &Game) -> f64 {
        let level = |i: usize| g.n.get(i).copied().unwrap_or_default();
        match &self.stat {
            Stat::Boss => g.boss_wins as f64,
            Stat::Resets => g.resets as f64,
            Stat::Feathers => g.feathers as f64,
            Stat::Taps => g.taps as f64,
            Stat::Eggs => g.total,
            Stat::Tier => g.tier as f64,
            Stat::Hunts => g.coop.wins as f64,
            Stat::Wins => g.wins as f64,
            Stat::Best => g.best as f64,
            Stat::Count => g.n.iter().map(|&v| v as f64).sum(),
            Stat::Clothes => g.owned.len() as f64,
            Stat::Types => g.n.iter().filter(|&&v| v > 0).count() as f64,
            Stat::Producer(i) => level(*i) as f64,
            Stat::Pair(a, b) => level(*a).min(level(*b)) as f64,
            Stat::Level(n) => g.n.iter().filter(|&v| v >= n).count() as f64,
            Stat::Collection(_, ids) => {
                ids.iter().filter(|id| g.owned.contains(*id)).count() as f64
            }
        }
    }
    pub fn earned(&self, g: &Game) -> bool {
        g.medals.contains(&self.title) || self.value(g) >= self.goal
    }
    pub fn progress(&self, g: &Game) -> f64 {
        if g.medals.contains(&self.title) {
            1.
        } else {
            (self.value(g) / self.goal).clamp(0., 1.)
        }
    }
}
pub fn catalog(items: &[Item]) -> Vec<Honor> {
    std::fs::read_to_string("honors.txt")
        .expect("Missing honors.txt")
        .lines()
        .filter(|s| !s.trim().is_empty() && !s.starts_with('#'))
        .map(|line| {
            let mut a = line.split('|');
            let title = a.next().unwrap().to_string();
            let stat = Stat::parse(a.next().expect("Missing achievement stat"), items);
            let goal: f64 = a.next().unwrap().parse().expect("Invalid target");
            assert!(goal.is_finite() && goal > 0.);
            Honor {
                title,
                stat,
                goal,
                label: a.next().expect("Missing label").into(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{clothes, producers};

    #[test]
    fn passive_production_can_cross_multiple_goals_at_once() {
        let list = catalog(&clothes());
        let mut g = Game {
            n: vec![0; producers().len()],
            ..Default::default()
        };
        let first = next_egg_goal(&list, g.total);
        let second = next_egg_goal(&list, first);
        assert!(first < second && second.is_finite());
        g.earn(second);
        assert!(g.collect(&list).is_some());
        assert!(next_egg_goal(&list, g.total) > second);
        assert!(g.collect(&list).is_none());
        assert!(next_egg_goal(&list, f64::MAX).is_infinite());
    }
    #[test]
    fn new_conditions_survive_reload() {
        let items = clothes();
        let p = producers();
        let list = catalog(&items);
        let titles: std::collections::BTreeSet<_> = list.iter().map(|h| &h.title).collect();
        assert_eq!(titles.len(), list.len());
        let find = |title: &str| list.iter().find(|h| h.title == title).unwrap();
        let mut g = Game {
            n: vec![0; p.len()],
            eggs: 10000.,
            ..Default::default()
        };
        g.n[0] = 24;
        g.n[9] = 19;
        assert_eq!(find("First helpers").value(&g), 19.);
        assert!(!find("First helpers").earned(&g));
        g.n[9] = 20;
        assert!(find("First helpers").earned(&g));
        assert!(!find("Silver trio").earned(&g));
        g.n[1] = 10;
        assert!(find("Silver trio").earned(&g));
        for v in items.iter().filter(|v| v.id.starts_with("picnic")) {
            g.wear(v);
            g.wear(v);
        }
        let restored = Game::decode(&g.encode(), &p).unwrap();
        assert!(restored.worn.iter().all(String::is_empty));
        assert!(find("Picnic ensemble").earned(&restored));
        assert_eq!(find("Barley finery").value(&restored), 4.);
        assert_eq!(find("Hat trick").value(&restored), 1.);
        assert!(list.iter().all(|h| h.earned(&restored) == h.earned(&g)));
    }
}
