//! The state machine behind the gardener who looks after the planet of servers.
//!
//! It knows nothing about drawing or geometry. The caller says what the
//! gardener can sense, and gets told when its mood changes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Wander,
    Nap,
    Notice,
    Hurry,
    Help,
    Celebrate,
    Dizzy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Thirsty,
    Hot,
    Unplugged,
    Lonely,
}

impl Need {
    pub const ALL: [Self; 4] = [Self::Thirsty, Self::Hot, Self::Unplugged, Self::Lonely];

    pub fn complaint(self) -> &'static str {
        match self {
            Self::Thirsty => "It's thirsty.",
            Self::Hot => "It's overheating.",
            Self::Unplugged => "Its cable fell out. It says it's fine.",
            Self::Lonely => "It hasn't had a visitor since Tuesday.",
        }
    }

    pub fn remedy(self) -> &'static str {
        match self {
            Self::Thirsty => "Watering a thirsty server.",
            Self::Hot => "Fanning a hot server.",
            Self::Unplugged => "Plugging it back in. It was not fine.",
            Self::Lonely => "Giving a lonely server a hug.",
        }
    }
}

impl Mood {
    /// The everyday loop, in order. The other two moods interrupt it.
    pub const ROUND: [Self; 5] = [
        Self::Wander,
        Self::Notice,
        Self::Hurry,
        Self::Help,
        Self::Celebrate,
    ];
    pub const ASIDES: [Self; 2] = [Self::Nap, Self::Dizzy];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Wander => "wander",
            Self::Nap => "nap",
            Self::Notice => "notice",
            Self::Hurry => "hurry",
            Self::Help => "help",
            Self::Celebrate => "celebrate",
            Self::Dizzy => "dizzy",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Wander => "Wander",
            Self::Nap => "Nap",
            Self::Notice => "Notice",
            Self::Hurry => "Hurry over",
            Self::Help => "Help",
            Self::Celebrate => "Celebrate",
            Self::Dizzy => "Dizzy",
        }
    }

    pub fn thought(self, need: Option<Need>) -> &'static str {
        match (self, need) {
            (Self::Wander, _) => "Everyone is happy, so it's having a wander.",
            (Self::Nap, _) => "Nothing is broken, so it's having a nap. This is the goal.",
            (Self::Notice, Some(need)) => need.complaint(),
            (Self::Notice, None) => "It noticed something.",
            (Self::Hurry, _) => "On its way, at a responsible speed.",
            (Self::Help, Some(need)) => need.remedy(),
            (Self::Help, None) => "Lending a hand.",
            (Self::Celebrate, _) => "All better. A small, dignified celebration.",
            (Self::Dizzy, _) => "Somebody spun the planet. It needs a moment.",
        }
    }
}

/// What the gardener can tell about the world this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Senses {
    /// Some server in view needs help.
    pub trouble: bool,
    /// The server it set out to help still needs it.
    pub target_waiting: bool,
    /// It is standing next to that server.
    pub arrived: bool,
    /// The turning planet has carried it towards the edge of the view.
    pub drifting_off: bool,
    pub spinning_fast: bool,
    pub settled: bool,
    /// Nobody is watching, so it can put its feet up until someone is.
    pub alone: bool,
    /// The visitor prefers reduced motion, so it never dozes off.
    pub calm: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gardener {
    pub mood: Mood,
    pub in_mood_ms: u32,
    awake_ms: u32,
}

impl Default for Gardener {
    fn default() -> Self {
        Self {
            mood: Mood::Wander,
            in_mood_ms: 0,
            awake_ms: 0,
        }
    }
}

const NOTICE_MS: u32 = 900;
const HELP_MS: u32 = 2_600;
const CELEBRATE_MS: u32 = 1_300;
const NAP_MS: u32 = 6_000;
const DIZZY_MS: u32 = 1_600;
const TIRED_AFTER_MS: u32 = 9_000;

impl Gardener {
    /// Advances time and returns the new mood if it changed.
    pub fn step(&mut self, dt_ms: u32, s: Senses) -> Option<Mood> {
        self.in_mood_ms = self.in_mood_ms.saturating_add(dt_ms);
        if self.mood == Mood::Wander {
            self.awake_ms = self.awake_ms.saturating_add(dt_ms);
        }
        if self.mood == Mood::Nap && s.alone {
            // Any peace and quiet counts as a full nap, so it's up as soon as
            // somebody comes back.
            self.in_mood_ms = self.in_mood_ms.max(NAP_MS);
        }
        let next = self.next(s)?;
        self.mood = next;
        self.in_mood_ms = 0;
        if next == Mood::Nap {
            self.awake_ms = 0;
        }
        Some(next)
    }

    fn next(&self, s: Senses) -> Option<Mood> {
        let after = |ms| self.in_mood_ms >= ms;
        if s.spinning_fast && self.mood != Mood::Dizzy {
            return Some(Mood::Dizzy);
        }
        match self.mood {
            Mood::Wander if s.trouble => Some(Mood::Notice),
            Mood::Wander if (s.alone || self.awake_ms >= TIRED_AFTER_MS) && !s.calm => {
                Some(Mood::Nap)
            }
            Mood::Nap if s.trouble => Some(Mood::Notice),
            Mood::Nap if !s.alone && (after(NAP_MS) || s.drifting_off) => Some(Mood::Wander),
            Mood::Notice | Mood::Hurry if !s.target_waiting => Some(Mood::Wander),
            Mood::Notice if after(NOTICE_MS) => Some(Mood::Hurry),
            Mood::Hurry if s.arrived => Some(Mood::Help),
            Mood::Help if after(HELP_MS) => Some(Mood::Celebrate),
            Mood::Celebrate if after(CELEBRATE_MS) => Some(if s.trouble {
                Mood::Notice
            } else {
                Mood::Wander
            }),
            Mood::Dizzy if after(DIZZY_MS) && s.settled => Some(Mood::Wander),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    fn run(g: &mut Gardener, ms: u32, s: Senses) -> Vec<Mood> {
        (0..ms / 50).filter_map(|_| g.step(50, s)).collect()
    }

    const TROUBLE: Senses = Senses {
        trouble: true,
        target_waiting: true,
        arrived: false,
        drifting_off: false,
        spinning_fast: false,
        settled: true,
        alone: false,
        calm: false,
    };

    #[test]
    fn helps_a_server_then_goes_back_to_wandering() {
        let mut g = Gardener::default();
        assert_eq!(run(&mut g, 2_000, TROUBLE), vec![Mood::Notice, Mood::Hurry]);
        let there = Senses {
            arrived: true,
            ..TROUBLE
        };
        assert_eq!(run(&mut g, 2_700, there), vec![Mood::Help, Mood::Celebrate]);
        assert_eq!(run(&mut g, 2_000, Senses::default()), vec![Mood::Wander]);
    }

    #[test]
    fn naps_only_when_nothing_is_wrong_and_wakes_for_trouble() {
        let mut g = Gardener::default();
        assert_eq!(run(&mut g, 9_500, Senses::default()), vec![Mood::Nap]);
        assert_eq!(g.step(50, TROUBLE), Some(Mood::Notice));
    }

    #[test]
    fn sleeps_through_until_somebody_comes_back() {
        let mut g = Gardener::default();
        let alone = Senses {
            alone: true,
            drifting_off: true,
            ..Senses::default()
        };
        assert_eq!(run(&mut g, 60_000, alone), vec![Mood::Nap]);
        assert_eq!(g.step(50, Senses::default()), Some(Mood::Wander));
    }

    #[test]
    fn finishes_helping_before_it_rests() {
        let mut g = Gardener {
            mood: Mood::Help,
            ..Gardener::default()
        };
        let alone = Senses {
            alone: true,
            ..Senses::default()
        };
        assert_eq!(
            run(&mut g, 5_000, alone),
            vec![Mood::Celebrate, Mood::Wander, Mood::Nap]
        );
    }

    #[test]
    fn stays_awake_when_motion_is_reduced() {
        let calm = Senses {
            calm: true,
            ..Senses::default()
        };
        assert!(run(&mut Gardener::default(), 60_000, calm).is_empty());
    }

    #[test]
    fn a_fast_spin_interrupts_anything_and_ends_once_settled() {
        for mood in Mood::ROUND {
            let mut g = Gardener {
                mood,
                ..Gardener::default()
            };
            let spin = Senses {
                spinning_fast: true,
                settled: false,
                ..TROUBLE
            };
            assert_eq!(run(&mut g, 5_000, spin), vec![Mood::Dizzy]);
            let settled = Senses {
                settled: true,
                ..Senses::default()
            };
            assert_eq!(g.step(50, settled), Some(Mood::Wander));
        }
    }
}
