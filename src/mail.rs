//! Three independent chains of letters. Each reply advances only its own
//! chain, so a difficult request never blocks the other two.
use crate::coop::CHICKS;

pub const SLOTS: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Tap,
    Streak,
    Build,
    Hunt,
    Trial,
    Boss,
    Chest,
    Catch,
    Gold,
    Score,
    Chain,
}

pub struct Letter {
    pub task: Task,
    pub target: u32,
    pub message: &'static str,
    pub goal: &'static str,
}

const fn letter(task: Task, target: u32, message: &'static str, goal: &'static str) -> Letter {
    Letter {
        task,
        target,
        message,
        goal,
    }
}

// Keep the sender order aligned with CHICKS. The three columns cover farm
// chores, adventures and the fairground respectively.
use Task::*;
const LETTERS: [Letter; CHICKS.len()] = [
    letter(
        Tap,
        25,
        "Wake me when the eggs are ready.",
        "Tap the hen 25 times",
    ),
    letter(
        Hunt,
        1,
        "I saw something golden in the grass!",
        "Win an Egg hunt",
    ),
    letter(
        Catch,
        8,
        "Can eggs float like bubbles?",
        "Catch 8 eggs in Egg Catch",
    ),
    letter(
        Streak,
        20,
        "Keep the beat with me!",
        "Reach a 20-tap streak",
    ),
    letter(
        Trial,
        1,
        "A knight needs a worthy rival.",
        "Win a Knight's trial",
    ),
    letter(
        Gold,
        3,
        "My tiny hoard needs more gold.",
        "Catch 3 gold eggs in Egg Catch",
    ),
    letter(
        Build,
        10,
        "I need a bigger stage for my act.",
        "Buy 10 producer levels",
    ),
    letter(Boss, 1, "Something is blocking the stars.", "Defeat a boss"),
    letter(
        Score,
        15,
        "I bet you can fill that basket.",
        "Score 15 in one Egg Catch round",
    ),
    letter(
        Tap,
        50,
        "One peck for every tick, please.",
        "Tap the hen 50 times",
    ),
    letter(
        Chest,
        1,
        "Is there snow on the trail yet?",
        "Collect an adventure chest",
    ),
    letter(
        Chain,
        5,
        "Let's make our own luck.",
        "Catch 5 in a row in Egg Catch",
    ),
];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mail {
    pub replies: [u32; SLOTS],
    pub progress: [u32; SLOTS],
}

impl Mail {
    pub fn sender(&self, slot: usize) -> usize {
        slot + (self.replies[slot] as usize % (LETTERS.len() / SLOTS)) * SLOTS
    }

    pub fn letter(&self, slot: usize) -> &'static Letter {
        &LETTERS[self.sender(slot)]
    }

    pub fn ready(&self, slot: usize) -> bool {
        self.progress[slot] == self.letter(slot).target
    }

    pub fn waiting(&self) -> usize {
        (0..SLOTS).filter(|&i| self.ready(i)).count()
    }

    pub fn sent(&self) -> u64 {
        self.replies.iter().map(|&n| u64::from(n)).sum()
    }

    pub fn stamped(&self, id: usize) -> bool {
        self.replies[id % SLOTS] as usize > id / SLOTS
    }

    pub fn stamps(&self) -> usize {
        self.replies
            .iter()
            .map(|&n| (n as usize).min(LETTERS.len() / SLOTS))
            .sum()
    }

    pub fn record(&mut self, task: Task, value: u32) {
        for slot in 0..SLOTS {
            let letter = self.letter(slot);
            if letter.task == task {
                let progress = &mut self.progress[slot];
                *progress = match task {
                    Streak | Score | Chain => (*progress).max(value),
                    _ => progress.saturating_add(value),
                }
                .min(letter.target);
            }
        }
    }

    pub fn reply(&mut self, slot: usize) -> bool {
        if slot >= SLOTS || !self.ready(slot) || self.replies[slot] == u32::MAX {
            return false;
        }
        self.replies[slot] += 1;
        self.progress[slot] = 0;
        true
    }

    pub fn save(&self) -> String {
        let mut line = "mail".to_owned();
        for i in 0..SLOTS {
            line.push_str(&format!(" {}:{}", self.replies[i], self.progress[i]));
        }
        line
    }

    pub fn load(line: &str) -> Option<Self> {
        let mut fields = line.strip_prefix("mail ")?.split_whitespace();
        let mut mail = Self::default();
        for i in 0..SLOTS {
            let (replies, progress) = fields.next()?.split_once(':')?;
            mail.replies[i] = replies.parse().ok()?;
            mail.progress[i] = progress.parse().ok()?;
            if mail.progress[i] > mail.letter(i).target {
                return None;
            }
        }
        fields.next().is_none().then_some(mail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{producers, Game};

    #[test]
    fn replies_advance_independently_and_stamp_each_sender_once() {
        let mut m = Mail::default();
        assert!(!m.reply(0) && !m.reply(SLOTS));
        m.record(Tap, 26);
        assert!(m.reply(0));
        assert_eq!(m.sender(0), 3);
        assert!(!m.reply(0));
        m.record(Streak, 15);
        m.record(Streak, 6);
        assert_eq!(m.progress, [15, 0, 0]);
        for slot in 0..SLOTS {
            while m.replies[slot] < 4 {
                let id = m.sender(slot);
                assert!(!m.stamped(id));
                m.record(m.letter(slot).task, u32::MAX);
                assert!(m.reply(slot) && m.stamped(id));
            }
        }
        assert_eq!((m.stamps(), m.sent()), (12, 12));
        m.record(Tap, 25);
        assert!(m.reply(0));
        assert_eq!((m.stamps(), m.sent()), (12, 13));
        assert_eq!(Mail::load(&m.save()), Some(m));
    }

    #[test]
    fn progress_and_unspent_treats_survive_prestige_and_legacy_saves_load() {
        let p = producers();
        let mut g = Game {
            n: vec![0; p.len()],
            ..Default::default()
        };
        for _ in 0..25 {
            g.click(&p);
        }
        assert!(g.mail.reply(0));
        assert_eq!(g.treats(), 1);
        g.earn(crate::progression::prestige_goal(g.resets));
        g.start();
        for _ in 0..20 {
            g.click(&p);
        }
        g.tick(&p, 60.);
        assert!(g.mail.reply(0));
        g.buy(&p, 0, 1);
        assert!(g.mail.ready(0));
        assert!(g.prestige());
        let save = g.encode();
        let loaded = Game::decode(&save, &p).unwrap();
        assert_eq!(loaded.mail, g.mail);
        assert_eq!(loaded.treats(), 3);
        let old = save.split_once("mail ").unwrap().0;
        assert_eq!(Game::decode(old, &p).unwrap().mail, Mail::default());
        for bad in ["mail 0:30 0:0 0:0", "mail 1:0", "mail 0:0 0:0 0:0 junk"] {
            assert!(Game::decode(&format!("{old}{bad}\n"), &p).is_none());
        }
    }
}
