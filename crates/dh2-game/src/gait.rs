//! Which movement follows which: the table at 0x4dc740 (filled in by 0x41e7f0) and the rules
//! for what it leaves out (0x41f6c0).

/// Movements, by the original's numbers.
pub const STAND: usize = 0;
pub const RUN: usize = 1;
pub const WALK: usize = 2;
/// A crow's flight.
pub const FLY: usize = 3;
/// The start of a feeding movement; it is played backwards to lift the head again.
pub const FEED: usize = 4;
pub const FALL: usize = 8;
pub const HEAD_DOWN: usize = 11;
/// Between standing and running.
pub const TROT: usize = 12;
/// Between standing and walking.
pub const STEP: usize = 13;
/// A crow that was shot.
pub const DROP: usize = 14;
pub const COUNT: usize = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// From its first picture.
    Play(usize),
    /// Set to run backwards, but from its first picture, so that is all there is of it.
    Back(usize),
    /// The same one backwards; if it already was, whatever follows it (standing).
    Return,
    /// Stay on the last picture.
    Hold,
}
use Next::*;

/// After movement `now`, for an animal in a state and sub-state (see [`crate::deer::State`]).
pub fn next(state: u32, sub: u32, now: usize) -> Next {
    table(state, sub, now).unwrap_or_else(|| rules(state, sub, now))
}

#[rustfmt::skip]
#[allow(clippy::manual_range_patterns)] // Lists are easier to compare with the original.
fn table(state: u32, sub: u32, now: usize) -> Option<Next> {
    Some(match (state, sub, now) {
        (2, 2 | 3, 0) | (6, 4, 0) | (10, 0 | 1, 0) => Play(0),
        (1, 4, 0) => Play(11),
        (1, 1, 0) | (2, 0, 0) | (3, 0, 0) | (4, 0, 0) | (6, 2, 0) | (9, 1, 0) | (11, 1, 0) => Play(12),
        (1, 2, 0) | (2, 1, 0) | (6, 0 | 1, 0) | (9, 2, 0) | (10, 2, 0) | (11, 2, 0) => Play(13),
        (1, 5, 0) => Play(5),
        (6, 3, 0) | (7, 0 | 1 | 3 | 4 | 5, 0) => Play(6),
        (8, 0, 0) => Play(7),
        (1, 1, 1) | (2, 0, 1) | (3, 0, 1) | (4, 0, 1) | (6, 2, 1) | (9, 1, 1) | (11, 1, 1) => Play(1),
        (1, 2 | 4 | 5, 1) | (2, 1 | 2 | 3, 1) | (6, 0 | 1 | 3 | 4, 1) | (7, 0 | 1 | 3 | 4 | 5, 1) | (8, 0, 1) | (9, 2, 1) | (10, 0 | 1 | 2, 1) | (11, 2, 1) => Play(12),
        (1, 1 | 4 | 5, 2) | (2, 0 | 2 | 3, 2) | (3, 0, 2) | (4, 0, 2) | (6, 2 | 3 | 4, 2) | (7, 0 | 1 | 3 | 4 | 5, 2) | (8, 0, 2) | (9, 1, 2) | (10, 0 | 1, 2) | (11, 1, 2) => Play(13),
        (1, 2, 2) | (2, 1, 2) | (6, 0 | 1, 2) | (9, 2, 2) | (10, 2, 2) | (11, 2, 2) => Play(2),
        (1, 1 | 2 | 5, 4) | (2, 0 | 1 | 2 | 3, 4) | (3, 0, 4) | (4, 0, 4) | (6, 0 | 1 | 2 | 3, 4) | (7, 0 | 1 | 3 | 4 | 5, 4) | (8, 0, 4) | (9, 1 | 2, 4) | (10, 0 | 1 | 2, 4) | (11, 1 | 2, 4) => Back(11),
        (1, 4, 4) | (6, 4, 4) => Play(4),
        (1, 1 | 2 | 4 | 5, 5) | (2, 0 | 1 | 2 | 3, 5) | (3, 0, 5) | (4, 0, 5) | (6, 0 | 1 | 2 | 3 | 4, 5) | (7, 0 | 1 | 3 | 4 | 5, 5) | (8, 0, 5) | (9, 1 | 2, 5) | (10, 0 | 1 | 2, 5) | (11, 1 | 2, 5) => Play(0),
        (6, 3, 6) | (7, 0 | 1 | 3 | 4 | 5, 6) => Hold,
        (1, 1 | 2 | 4 | 5, 6) | (2, 0 | 1 | 2 | 3, 6) | (3, 0, 6) | (4, 0, 6) | (6, 0 | 1 | 2 | 4, 6) | (8, 0, 6) | (9, 1 | 2, 6) | (10, 0 | 1 | 2, 6) | (11, 1 | 2, 6) => Return,
        (8, 0, 7) => Hold,
        (1, 1 | 2 | 4 | 5, 7) | (2, 0 | 1 | 2 | 3, 7) | (3, 0, 7) | (4, 0, 7) | (6, 0 | 1 | 2 | 3 | 4, 7) | (7, 0 | 1 | 3 | 4 | 5, 7) | (9, 1 | 2, 7) | (10, 0 | 1 | 2, 7) | (11, 1 | 2, 7) => Return,
        (1, 1 | 2 | 4 | 5, 8) | (2, 0 | 1 | 2 | 3, 8) | (3, 0, 8) | (4, 0, 8) | (6, 0 | 1 | 2 | 3 | 4, 8) | (7, 0 | 1 | 3 | 4 | 5, 8) | (8, 0, 8) | (9, 2, 8) | (10, 0 | 1 | 2, 8) | (11, 1 | 2, 8) => Play(0),
        (9, 1, 8) => Play(12),
        (1, 4, 11) => Play(4),
        (1, 1 | 2 | 5, 11) | (2, 0 | 1 | 2 | 3, 11) | (3, 0, 11) | (4, 0, 11) | (6, 0 | 1 | 2 | 3 | 4, 11) | (7, 0 | 1 | 3 | 4 | 5, 11) | (8, 0, 11) | (9, 1 | 2, 11) | (10, 0 | 1 | 2, 11) | (11, 1 | 2, 11) => Return,
        (1, 2 | 4 | 5, 12) | (2, 1 | 2 | 3, 12) | (6, 0 | 1 | 3 | 4, 12) | (7, 0 | 1 | 3 | 4 | 5, 12) | (8, 0, 12) | (9, 2, 12) | (10, 0 | 1 | 2, 12) | (11, 2, 12) => Play(0),
        (1, 1, 12) | (2, 0, 12) | (3, 0, 12) | (4, 0, 12) | (6, 2, 12) | (9, 1, 12) | (11, 1, 12) => Play(1),
        (1, 1 | 4 | 5, 13) | (2, 0 | 2 | 3, 13) | (3, 0, 13) | (4, 0, 13) | (6, 2 | 3 | 4, 13) | (7, 0 | 1 | 3 | 4 | 5, 13) | (8, 0, 13) | (9, 1, 13) | (10, 0 | 1, 13) | (11, 1, 13) => Play(0),
        (1, 2, 13) | (2, 1, 13) | (6, 0 | 1, 13) | (9, 2, 13) | (10, 2, 13) | (11, 2, 13) => Play(2),        _ => return None,
    })
}

fn rules(state: u32, sub: u32, now: usize) -> Next {
    match (state, now) {
        (_, FEED) => Back(HEAD_DOWN),
        (12, STAND | WALK) => Play(TROT),
        // The run is first cut to one picture, then falls.
        (12, RUN | TROT) => Play(FALL),
        (12, FALL) => Hold,
        (2..=4, STAND) => Play(if sub == 0 { TROT } else if sub == 1 { STEP } else { STAND }),
        (2..=4, RUN) => Play(if sub == 0 { RUN } else { TROT }),
        (2..=4, WALK) => Play(if sub == 1 { WALK } else { STEP }),
        (2..=4, TROT) => Play(if sub == 0 { RUN } else { STAND }),
        (2..=4, STEP) => Play(if sub == 1 { WALK } else { STAND }),
        (11, STAND | WALK) => Play(TROT),
        (11, TROT) => Play(RUN),
        (_, STAND) => Play(TROT),
        (_, RUN) => Play(STEP),
        (_, 6 | 7 | HEAD_DOWN) => Return,
        _ => Play(STAND),
    }
}

/// How many pictures a movement has and how long each is shown, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clips(pub [(i32, i32); COUNT]);

impl Clips {
    /// With the original's timing (0x41d3d0) for movements of these many pictures.
    pub fn new(pictures: [i32; COUNT], run_speed: f64) -> Clips {
        let ms = |clip| match clip {
            // 0x40a4d0
            RUN => (0.1 / run_speed / pictures[RUN].max(1) as f64 * 1000.0) as i32,
            WALK => 157,
            FEED | 5 => 120,
            6 => 50,
            7 => 25,
            FALL => 75,
            _ => 100,
        };
        Clips(std::array::from_fn(|c| (pictures[c].max(1), ms(c))))
    }

    /// How long a picture stays. The original has room for the times of eight, so the ninth of
    /// a walking deer is gone at the next step of the game (0x40a4a0).
    pub fn time(&self, clip: usize, picture: i32) -> i32 {
        if picture < 8 { self.0[clip].1 } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ninth_picture_is_gone_at_once() {
        let mut pictures = [1; COUNT];
        pictures[WALK] = 9;
        let clips = Clips::new(pictures, 15.65);
        assert_eq!((clips.time(WALK, 7), clips.time(WALK, 8)), (157, 0));
    }

    #[test]
    fn a_frightened_deer_gets_up_to_a_run_and_keeps_running() {
        assert_eq!(next(9, 1, STAND), Play(TROT));
        assert_eq!(next(9, 1, TROT), Play(RUN));
        assert_eq!(next(9, 1, RUN), Play(RUN));
        assert_eq!(next(9, 2, RUN), Play(TROT));
    }

    #[test]
    fn every_movement_leads_to_a_fall_once_dead() {
        for start in [STAND, RUN, WALK, FEED, 5, 6, 7, HEAD_DOWN, TROT, STEP] {
            let (mut now, mut back) = (start, false);
            for _ in 0..8 {
                (now, back) = match next(12, 0, now) {
                    Play(n) => (n, false),
                    Back(n) => (n, true),
                    Return if back => (STAND, false),
                    Return => (now, true),
                    Hold => break,
                };
            }
            assert_eq!(now, FALL, "from {start}");
        }
    }
}
