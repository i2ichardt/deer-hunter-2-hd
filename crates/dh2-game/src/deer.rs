//! One deer: what it is, and what it is doing.

use crate::gait;
use crate::vector::V;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum State {
    Forage = 1,
    /// The rut's three states exist, but the original never starts them: see
    /// [`crate::world::World::look_for_deer`].
    ChallengeBuck = 2,
    FleeFromBuck = 3,
    PursueDoe = 4,
    /// Has a handler, but nothing in the original was found to start it.
    FollowLeader = 5,
    SeekInterest = 6,
    Alerted = 7,
    LookAround = 8,
    Flee = 9,
    Scrape = 10,
    Wounded = 11,
    Dead = 12,
}

impl State {
    /// By the original's numbers, from 1.
    pub const ALL: [State; 12] = [
        State::Forage,
        State::ChallengeBuck,
        State::FleeFromBuck,
        State::PursueDoe,
        State::FollowLeader,
        State::SeekInterest,
        State::Alerted,
        State::LookAround,
        State::Flee,
        State::Scrape,
        State::Wounded,
        State::Dead,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Early,
    Rut,
    Late,
}

/// 0x4dbed0
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Time {
    Morning,
    Midday,
    Evening,
}

impl Time {
    /// The original looks at the hour and the minute separately, so 9:50 counts as midday.
    pub fn of(hour: u32, minute: u32) -> Time {
        if hour < 10 && minute < 45 {
            Time::Morning
        } else if hour > 14 {
            Time::Evening
        } else {
            Time::Midday
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Deer {
    pub male: bool,
    /// In pounds.
    pub weight: f64,
    /// Half for the lightest of its kind up to 1 for the heaviest.
    pub size: f64,
    /// Points on the antlers, 0 for a doe.
    pub points: i32,
    /// Which antlers it is drawn with; 15 is the rare set.
    pub antlers: i32,
    /// How much larger it is drawn than its pictures.
    pub scale: f64,
    /// Bold with other things on its mind.
    pub rutting: bool,
    /// The place it keeps returning to, for a large buck early in the season.
    pub home: Option<V>,

    pub position: V,
    /// Length 1.
    pub facing: V,
    pub target: V,
    /// How it moved in this tick.
    pub step: V,

    pub state: State,
    /// What the number means depends on the state; the movement depends on it too.
    pub sub: u32,
    /// Milliseconds until the state is thought over.
    pub timer: i32,

    /// 1 is unhurt; dead at 0.1.
    pub health: f64,
    /// 1 is rested.
    pub stamina: f64,
    /// Milliseconds of bleeding left, if it bleeds.
    pub bleeding: Option<i32>,
    /// The fall is over.
    pub lying: bool,

    pub herd: Option<usize>,
    /// Index of a source it wants to look into.
    pub interest: Option<usize>,
    /// The other deer in the rut's three states.
    pub other: Option<usize>,
    /// Sources it has seen through or run from.
    pub ignored: Vec<usize>,

    /// The movement shown, the picture in it, whether it runs backwards, and how long the
    /// picture still stays.
    pub clip: usize,
    /// The movement whose pictures are shown. Not the same after a wounded deer changed between
    /// running and walking, until the movement is over.
    pub shown: usize,
    pub picture: i32,
    pub backwards: bool,
    pub picture_ms: i32,

    pub sense_ms: i32,
    pub deer_ms: i32,
    pub lure_ms: i32,
    pub weaken_ms: i32,
    pub drip_ms: i32,
    pub dropping_ms: i32,
    pub track_ms: i32,
    pub track_distance: f64,
    /// While hits are being added up to choose one cry for them.
    pub cry: Option<(i32, f64)>,
    /// Set by the caller while the deer's last sound still plays: it then makes no other.
    pub calling: bool,
}

impl Deer {
    /// An ordinary small doe, for tests.
    pub fn blank() -> Deer {
        Deer {
            male: false,
            weight: 0.0,
            size: 0.5,
            points: 0,
            antlers: 1,
            scale: 2.0,
            rutting: false,
            home: None,
            position: [0.0; 3],
            facing: [0.0, 0.0, 1.0],
            target: [0.0; 3],
            step: [0.0; 3],
            state: State::Forage,
            sub: 5,
            timer: 0,
            health: 1.0,
            stamina: 1.0,
            bleeding: None,
            lying: false,
            herd: None,
            interest: None,
            other: None,
            ignored: Vec::new(),
            clip: gait::STAND,
            shown: gait::STAND,
            picture: 0,
            backwards: false,
            picture_ms: 0,
            sense_ms: 0,
            deer_ms: 0,
            lure_ms: 0,
            weaken_ms: 0,
            drip_ms: 0,
            dropping_ms: 0,
            track_ms: 0,
            track_distance: 0.0,
            cry: None,
            calling: false,
        }
    }

    /// 0x41b9f0
    pub(crate) fn set(&mut self, state: State, seconds: i32) {
        self.state = state;
        self.timer = seconds * 1000;
    }

    pub fn alive(&self) -> bool {
        self.state != State::Dead
    }

    /// Runs until out of breath, then walks until rested (0x41d490 and 0x4194e0).
    pub(crate) fn run_or_walk(&mut self) {
        let enough = if self.sub == 1 { 0.4 } else { 0.9 };
        self.sub = if self.stamina >= enough { 1 } else { 2 };
    }

    /// 0x41e5c0
    pub(crate) fn breathe(&mut self, seconds: f64) {
        let used = match self.clip {
            gait::RUN => 0.014,
            gait::WALK => -0.03,
            _ => -0.1,
        };
        self.stamina = (self.stamina - seconds * used).clamp(0.0, 1.0);
    }
}

/// 0x409ba0
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Herd {
    pub capacity: usize,
    pub members: Vec<usize>,
    pub leader: Option<usize>,
    /// The large buck that keeps near it.
    pub buck: Option<usize>,
}

impl Herd {
    fn consider(&mut self, i: usize, deer: &[Deer]) {
        let better = match self.leader.map(|l| &deer[l]) {
            None => true,
            Some(l) => l.size < deer[i].size || (!l.male && deer[i].male),
        };
        if better {
            self.leader = Some(i);
        }
    }

    /// 0x40a080. A full herd takes no more.
    pub fn join(&mut self, i: usize, id: usize, deer: &mut [Deer]) {
        if self.members.len() != self.capacity {
            self.members.push(i);
            deer[i].herd = Some(id);
            self.consider(i, deer);
        }
    }

    /// 0x40a0e0
    pub fn leave(&mut self, i: usize, deer: &mut [Deer]) {
        deer[i].herd = None;
        // The original chooses while the old leader is still on the list, so the largest,
        // and with it the one that just left, can be chosen again.
        if self.leader == Some(i) {
            self.leader = None;
            for m in self.members.clone() {
                self.consider(m, deer);
            }
        }
        self.members.retain(|&m| m != i);
    }
}
