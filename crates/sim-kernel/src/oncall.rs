//! The 3am incident: a small mystery with one real cause.

use alloc::format;
use alloc::string::String;

/// 3:02 in the morning, in minutes past midnight.
pub const START_MIN: u32 = 182;
/// Messages the tube holds before it is full.
pub const TUBE_SLOTS: usize = 14;
/// Messages the job needs to send before it can finish.
pub const MESSAGES_NEEDED: usize = 34;

pub const OPENING: &str = "An app keeps timing out. The job behind it hung for more than 90 minutes, so it was killed. It has been started again, and it's stuck again. Everyone says it's just slow. Is it?";
pub const REPLAY: &str = "Same night, same app, still timing out. This time you know something.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    CheckJob,
    CheckLoad,
    OpenTube,
    AskDuck,
    Restart,
    Wait,
    BiggerServer,
    ReadMessages,
}

impl Move {
    pub const CLUES: [Self; 4] = [
        Self::CheckJob,
        Self::CheckLoad,
        Self::OpenTube,
        Self::AskDuck,
    ];
    pub const ACTIONS: [Self; 4] = [
        Self::Restart,
        Self::Wait,
        Self::BiggerServer,
        Self::ReadMessages,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Self::CheckJob => "job",
            Self::CheckLoad => "load",
            Self::OpenTube => "tube",
            Self::AskDuck => "duck",
            Self::Restart => "restart",
            Self::Wait => "wait",
            Self::BiggerServer => "bigger",
            Self::ReadMessages => "read",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::CLUES
            .into_iter()
            .chain(Self::ACTIONS)
            .find(|m| m.slug() == slug)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CheckJob => "Check the job",
            Self::CheckLoad => "See how busy it is",
            Self::OpenTube => "Open the tube",
            Self::AskDuck => "Ask the duck",
            Self::Restart => "Restart it",
            Self::Wait => "Give it more time",
            Self::BiggerServer => "Get a bigger server",
            Self::ReadMessages => "Make the supervisor read as it goes",
        }
    }

    fn minutes(self) -> u32 {
        match self {
            Self::AskDuck => 1,
            Self::CheckJob | Self::CheckLoad => 4,
            Self::OpenTube => 6,
            Self::ReadMessages => 10,
            Self::Restart => 12,
            Self::BiggerServer => 25,
            Self::Wait => 60,
        }
    }

    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Case {
    pub clock_min: u32,
    used: u8,
}

impl Default for Case {
    fn default() -> Self {
        Self {
            clock_min: START_MIN,
            used: 0,
        }
    }
}

impl Case {
    pub fn used(&self, m: Move) -> bool {
        self.used & m.bit() != 0
    }

    pub fn tube_open(&self) -> bool {
        self.used(Move::OpenTube)
    }

    /// The fix is only on offer once the visitor has seen the cause, and
    /// everything except the duck can be tried once.
    pub fn allowed(&self, m: Move) -> bool {
        match m {
            Move::AskDuck => true,
            Move::ReadMessages => self.tube_open() && !self.used(m),
            _ => !self.used(m),
        }
    }

    /// Makes a move and returns what happened, or `None` if it isn't allowed.
    pub fn play(&mut self, m: Move) -> Option<&'static str> {
        if !self.allowed(m) {
            return None;
        }
        self.clock_min += m.minutes();
        self.used |= m.bit();
        Some(match m {
            Move::CheckJob => {
                "It says \"running\", and it has said that for more than 90 minutes. A normal run takes six minutes."
            }
            Move::CheckLoad => {
                "It's 0% busy. So it isn't slow. It isn't doing anything at all. It's waiting for something."
            }
            Move::OpenTube => {
                "The tube is packed with messages from the job. There's no room for another, and the supervisor hasn't read a single one."
            }
            Move::AskDuck if self.tube_open() => {
                "The duck looks at the full tube. Then at the supervisor. Then at you."
            }
            Move::AskDuck if self.used(Move::CheckLoad) => {
                "The duck says nothing, but it keeps looking at that covered tube."
            }
            Move::AskDuck => "The duck wonders whether \"slow\" and \"stuck\" are the same thing.",
            Move::Restart => {
                "It starts well, then stops at exactly the same place. Bad luck moves around. This doesn't."
            }
            Move::Wait => "An hour later, nothing has moved. You have aged. The job hasn't.",
            Move::BiggerServer => "Now you have a bigger, more expensive server. It's also stuck.",
            Move::ReadMessages => {
                "The supervisor starts reading, the tube empties, and the job carries on."
            }
        })
    }

    pub fn verdict(&self) -> String {
        let spent = self.clock_min - START_MIN;
        let note = match spent {
            0..30 => "Go back to bed. You've earned it.",
            30..80 => "You took the scenic route, and it still counts.",
            _ => "The sun is thinking about coming up, but it works.",
        };
        format!(
            "Fixed at {}, after {spent} minutes. {note}",
            clock(self.clock_min)
        )
    }
}

pub fn clock(minutes: u32) -> String {
    format!("{}:{:02}", minutes / 60 % 24, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fix_appears_only_after_the_cause_is_seen() {
        let mut c = Case::default();
        assert_eq!(c.play(Move::ReadMessages), None);
        assert_eq!(c.clock_min, START_MIN);
        c.play(Move::OpenTube);
        assert!(c.play(Move::ReadMessages).is_some());
        assert_eq!(
            c.verdict(),
            "Fixed at 3:18, after 16 minutes. Go back to bed. You've earned it."
        );
    }

    #[test]
    fn each_move_counts_once_except_the_duck() {
        let mut c = Case::default();
        assert!(c.play(Move::Wait).is_some());
        assert!(c.play(Move::Wait).is_none());
        assert_ne!(c.play(Move::AskDuck), None);
        assert_ne!(c.play(Move::AskDuck), None);
    }

    #[test]
    fn the_duck_hints_at_the_next_step() {
        let mut c = Case::default();
        assert!(c.play(Move::AskDuck).unwrap().contains("slow"));
        c.play(Move::CheckLoad);
        assert!(c.play(Move::AskDuck).unwrap().contains("covered tube"));
        c.play(Move::OpenTube);
        assert!(c.play(Move::AskDuck).unwrap().contains("supervisor"));
    }

    #[test]
    fn slugs_round_trip() {
        for m in Move::CLUES.into_iter().chain(Move::ACTIONS) {
            assert_eq!(Move::from_slug(m.slug()), Some(m));
        }
    }
}
