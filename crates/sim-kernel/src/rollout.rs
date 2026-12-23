//! Pure timeline for the "one bad update" illustration on the home page.

pub const FLEET: u32 = 3_000;
pub const TEST_GROUP: u32 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RolloutMode {
    AllAtOnce,
    Staged,
}

/// Servers are counted from the start of the grid: the first `count` are in
/// `state`, and every later one is still waiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RolloutFrame {
    pub state: ServerState,
    pub count: u32,
    pub message: &'static str,
    pub finished: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerState {
    Updating,
    Broken,
    Healthy,
}

const fn frame(state: ServerState, count: u32, message: &'static str) -> RolloutFrame {
    RolloutFrame {
        state,
        count,
        message,
        finished: false,
    }
}

fn ramp(from: u32, to: u32, t: u64, start: u64, end: u64) -> u32 {
    let span = end - start;
    let done = t.clamp(start, end) - start;
    from + (u64::from(to - from) * done / span) as u32
}

pub fn rollout_frame(mode: RolloutMode, t: u64) -> RolloutFrame {
    use ServerState::{Broken, Healthy, Updating};
    match mode {
        RolloutMode::AllAtOnce => match t {
            0..500 => frame(Updating, 0, "3,000 servers are waiting for an update."),
            500..2_000 => frame(
                Updating,
                ramp(0, FLEET, t, 500, 1_800),
                "Updating every server at the same time.",
            ),
            _ => RolloutFrame {
                finished: true,
                ..frame(
                    Broken,
                    FLEET,
                    "The update had a mistake in it. All 3,000 servers now think they are teapots.",
                )
            },
        },
        RolloutMode::Staged => match t {
            0..700 => frame(Updating, 0, "3,000 servers are waiting for an update."),
            700..2_700 => frame(Updating, TEST_GROUP, "Trying it on 30 servers first."),
            2_700..5_700 => frame(
                Broken,
                TEST_GROUP,
                "The update had a mistake in it. 30 servers think they are teapots, so we stop here.",
            ),
            5_700..7_700 => frame(
                Updating,
                TEST_GROUP,
                "Mistake fixed. Gently trying the same 30 again.",
            ),
            7_700..9_700 => frame(
                Healthy,
                TEST_GROUP,
                "The 30 are servers again, so it is safe to carry on.",
            ),
            9_700..14_000 => frame(
                Healthy,
                ramp(TEST_GROUP, FLEET, t, 9_700, 13_800),
                "Updating the rest in waves.",
            ),
            _ => RolloutFrame {
                finished: true,
                ..frame(
                    Healthy,
                    FLEET,
                    "All 3,000 servers are updated. Only 30 were ever teapots, and they have quite the story.",
                )
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worst_breakage(mode: RolloutMode) -> u32 {
        (0..20_000)
            .step_by(16)
            .map(|t| rollout_frame(mode, t))
            .filter(|f| f.state == ServerState::Broken)
            .map(|f| f.count)
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn staging_limits_breakage_to_the_test_group() {
        assert_eq!(worst_breakage(RolloutMode::AllAtOnce), FLEET);
        assert_eq!(worst_breakage(RolloutMode::Staged), TEST_GROUP);
    }

    #[test]
    fn both_timelines_settle_on_a_full_fleet() {
        for (mode, state) in [
            (RolloutMode::AllAtOnce, ServerState::Broken),
            (RolloutMode::Staged, ServerState::Healthy),
        ] {
            let end = rollout_frame(mode, u64::MAX);
            assert!(end.finished);
            assert_eq!((end.state, end.count), (state, FLEET));
        }
    }
}
