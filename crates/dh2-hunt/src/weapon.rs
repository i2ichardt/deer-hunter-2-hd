//! The weapon in the hunter's hands: raised, fired, loaded and lowered with the original's
//! pictures, times and sounds.

use dh2_game::shooting::{self, Weapon};
use dh2_preview::held::Rounds;

/// What a weapon is besides its flight.
pub struct Kind {
    pub weapon: Weapon,
    /// Its name in the string table.
    pub name: u32,
    pub raise: &'static str,
    /// Cocking it, or drawing a bow.
    pub cock: Option<&'static str>,
    pub fire: &'static str,
    pub load: Option<&'static str>,
    pub clip: u32,
    /// How much its scope enlarges.
    pub scope: Option<f32>,
    pub firearm: bool,
    /// It is down once it has fired: the next arrow comes with raising it again.
    pub ends_low: bool,
    /// Number of a sound, and the state and picture it comes with.
    sounds: &'static [(u32, State, usize)],
    /// Pictures that stay for another time than 100 ms.
    times: &'static [(State, usize, u32)],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    Down,
    Raise,
    Ready,
    Fire,
    Cock,
    Load,
    Lower,
}
use State::*;

const RIFLE: Kind = Kind {
    weapon: shooting::RIFLE_3006,
    name: 11030,
    raise: "rifle3006raise",
    cock: None,
    fire: "rifle3006fire",
    load: Some("rifle3006load"),
    clip: 4,
    scope: Some(3.0),
    firearm: true,
    ends_low: false,
    sounds: &[(23, Fire, 0), (22, Fire, 8), (22, Fire, 17), (24, Load, 13), (22, Load, 4), (22, Load, 7)],
    times: &[(Fire, 21, 200), (Load, 17, 300)],
};

/// In the order of the weapon screen.
pub const KINDS: [Kind; 9] = [
    RIFLE,
    Kind {
        weapon: shooting::RIFLE_243,
        name: 11020,
        raise: "rifle243raise",
        cock: Some("rifle243cock"),
        fire: "rifle243fire",
        load: Some("rifle243load"),
        clip: 7,
        scope: None,
        sounds: &[(27, Fire, 0), (26, Fire, 10), (25, Cock, 0), (28, Load, 8)],
        times: &[(Fire, 1, 200), (Fire, 8, 200), (Load, 5, 300)],
        ..RIFLE
    },
    Kind {
        weapon: shooting::PUMP_SHOTGUN,
        name: 11000,
        raise: "12gshtpumpraise",
        fire: "12gshtpumpfire",
        load: Some("12gshtpumpload"),
        clip: 5,
        scope: None,
        sounds: &[(30, Fire, 0), (29, Fire, 6), (31, Load, 6)],
        times: &[(Fire, 1, 200), (Fire, 6, 200), (Load, 4, 300)],
        ..RIFLE
    },
    Kind {
        weapon: shooting::AUTO_SHOTGUN,
        name: 11010,
        raise: "12gshtautoraise",
        fire: "12gshtautofire",
        load: Some("12gshtautoload"),
        clip: 5,
        scope: None,
        sounds: &[(32, Fire, 0), (33, Load, 7)],
        times: &[(Fire, 4, 200), (Load, 4, 300)],
        ..RIFLE
    },
    Kind {
        weapon: shooting::RECURVE_BOW,
        name: 11050,
        raise: "BowRecurveRaise",
        cock: Some("BowRecurveDraw"),
        fire: "BowRecurveFire",
        load: None,
        clip: 1,
        scope: None,
        firearm: false,
        ends_low: true,
        sounds: &[(20, Fire, 0), (21, Cock, 0)],
        times: &[],
    },
    Kind {
        weapon: shooting::COMPOUND_BOW,
        name: 11040,
        raise: "BowCompoundRaise",
        cock: Some("BowCompoundDraw"),
        fire: "BowCompoundFire",
        load: None,
        clip: 1,
        scope: None,
        firearm: false,
        ends_low: true,
        sounds: &[(7, Fire, 0), (8, Cock, 0)],
        times: &[(Fire, 0, 20), (Fire, 1, 20), (Fire, 2, 20), (Fire, 3, 500), (Fire, 9, 500)],
    },
    Kind {
        weapon: shooting::CROSSBOW,
        name: 11060,
        raise: "CrossBowRaise",
        cock: None,
        fire: "CrossBowFire",
        load: None,
        clip: 1,
        scope: Some(3.0),
        firearm: false,
        ends_low: true,
        sounds: &[(11, Fire, 0), (10, Raise, 9), (9, Raise, 11)],
        times: &[(Fire, 1, 500), (Fire, 8, 500)],
    },
    Kind {
        weapon: shooting::FLINTLOCK,
        name: 11070,
        raise: "MuzRaise",
        cock: Some("MuzCock"),
        fire: "MuzFire",
        load: Some("MuzLoad"),
        clip: 1,
        scope: None,
        ends_low: false,
        sounds: &[(13, Fire, 0), (12, Cock, 0), (14, Load, 11), (15, Load, 26)],
        times: &[(Fire, 1, 300), (Load, 7, 300), (Load, 11, 500), (Load, 15, 300), (Load, 19, 300)],
        ..RIFLE
    },
    Kind {
        weapon: shooting::MAGNUM_44,
        name: 11080,
        raise: "44Raise",
        cock: Some("44Cock"),
        fire: "44Fire",
        load: Some("44Load"),
        clip: 6,
        scope: Some(2.0),
        sounds: &[(18, Fire, 0), (17, Cock, 2), (19, Load, 7), (19, Load, 11), (19, Load, 15), (19, Load, 19), (19, Load, 23), (19, Load, 27)],
        times: &[(Fire, 1, 300)],
        ..RIFLE
    },
];

impl Kind {
    /// The longbow has none: one aims along the arrow.
    pub fn sights(&self) -> bool {
        self.raise != "BowRecurveRaise"
    }

    pub fn sequence(&self, s: State) -> Option<&'static str> {
        match s {
            Raise | Lower => Some(self.raise),
            Fire => Some(self.fire),
            Cock => self.cock,
            Load => self.load,
            Down | Ready => None,
        }
    }
}

/// What the hunter wants from it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wish {
    pub up: bool,
    pub fire: bool,
    pub reload: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Did {
    Raised,
    Fired,
    Lowered,
    Sound(u32),
}

pub struct Gun {
    pub kind: &'static Kind,
    pub state: State,
    pub frame: usize,
    /// What is left of the time of this picture.
    left_ms: f32,
    /// How long this picture stays.
    full_ms: f32,
    pub loaded: u32,
    /// How many pictures each sequence has: raise, cock, fire, load.
    counts: [usize; 4],
    /// Loads one round after the other, unlike the original, which fills it at once.
    rounds: Option<Rounds>,
    /// How many there were when loading began.
    kept: u32,
}

impl Gun {
    /// `count` says how many pictures a sequence has.
    pub fn new(kind: &'static Kind, count: impl Fn(&str) -> usize, rounds: Option<Rounds>) -> Gun {
        let of = |s| kind.sequence(s).map_or(0, &count);
        Gun { kind, state: Down, frame: 0, left_ms: 0.0, full_ms: 100.0, loaded: kind.clip, counts: [of(Raise), of(Cock), of(Fire), of(Load)], rounds, kept: 0 }
    }

    fn count(&self, s: State) -> usize {
        match s {
            Raise | Lower => self.counts[0],
            Cock => self.counts[1],
            Fire => self.counts[2],
            Load => self.counts[3],
            Down | Ready => 1,
        }
    }

    /// The sequence and picture to show. Lowering is raising backwards.
    pub fn shown(&self) -> Option<(&'static str, usize)> {
        let last = |s| Some((self.kind.sequence(s)?, self.count(s) - 1));
        match self.state {
            Down => None,
            Ready => last(Cock).or(last(Raise)),
            Lower => Some((self.kind.raise, self.count(Lower) - 1 - self.frame)),
            s => Some((self.kind.sequence(s)?, self.frame)),
        }
    }

    /// The same for a model, which moves between the pictures: the sequence, and how many of its
    /// pictures have passed. A weapon that is down is at the start of being raised.
    pub fn moment(&self) -> Option<(&'static str, f32)> {
        let part = self.frame as f32 + 1.0 - (self.left_ms / self.full_ms).clamp(0.0, 1.0);
        match self.state {
            Down => Some((self.kind.raise, 0.0)),
            Ready => self.shown().map(|(s, i)| (s, i as f32 + 1.0)),
            Lower => Some((self.kind.raise, (self.count(Raise) as f32 - part).max(0.0))),
            s => Some((self.kind.sequence(s)?, part)),
        }
    }

    /// Whether loading puts in one round after the other, so that they can be counted.
    pub fn one_by_one(&self) -> bool {
        self.rounds.is_some()
    }

    /// How many rounds were in it when it began to load.
    pub fn kept(&self) -> u32 {
        if self.state == Load { self.kept } else { 0 }
    }

    /// The picture after this one, or none after the last.
    fn next(&self) -> Option<usize> {
        let next = self.frame + 1;
        if let (Load, Some(r)) = (self.state, &self.rounds) {
            let missing = (self.kind.clip - self.loaded) as usize;
            if next == r.from {
                return Some(r.from + r.each * r.made.saturating_sub(missing));
            }
            if next == r.from + r.each * r.made && missing > 0 {
                return Some(r.from);
            }
        }
        (next < self.count(self.state)).then_some(next)
    }

    fn enter(&mut self, s: State, frame: usize, did: &mut Vec<Did>) {
        (self.state, self.frame) = (s, frame);
        let rounds = self.rounds.as_ref().filter(|_| s == Load);
        let time = self.kind.times.iter().filter(|_| rounds.is_none()).find(|t| (t.0, t.1) == (s, frame)).map_or(100, |t| t.2);
        self.full_ms = if s == Lower { 60.0 } else { time as f32 };
        self.left_ms += self.full_ms;
        if let Some(r) = rounds {
            did.extend(r.sounds.iter().filter(|x| x.1 == frame).map(|x| Did::Sound(x.0)));
            let n = frame.wrapping_sub(r.from);
            if n < r.each * r.made && n % r.each == r.full {
                self.loaded = (self.loaded + 1).min(self.kind.clip);
            }
        }
        did.extend(self.kind.sounds.iter().filter(|_| s != Load || self.rounds.is_none()).filter(|x| (x.1, x.2) == (s, frame)).map(|x| Did::Sound(x.0)));
        if frame == 0 {
            match s {
                Raise => {
                    did.push(Did::Raised);
                    if self.kind.load.is_none() {
                        self.loaded = self.kind.clip;
                    }
                }
                Lower => did.push(Did::Lowered),
                Fire => {
                    did.push(Did::Fired);
                    self.loaded -= 1;
                }
                Load => self.kept = self.loaded,
                _ => (),
            }
        }
    }

    /// What comes after the last picture of a sequence.
    fn after(&self, s: State) -> State {
        let cocked = if self.kind.cock.is_some() { Cock } else { Ready };
        match s {
            Raise if self.loaded == 0 => Load,
            Raise => cocked,
            // The flintlock's last picture shows it away from the shoulder.
            Load if self.kind.clip == 1 => Raise,
            Load => cocked,
            Fire if self.kind.ends_low => Down,
            Fire if self.loaded == 0 => Load,
            Fire => cocked,
            Lower => Down,
            Cock | Ready | Down => Ready,
        }
    }

    pub fn step(&mut self, ms: f32, wish: Wish) -> Vec<Did> {
        let mut did = Vec::new();
        let can_load = self.kind.load.is_some() && self.loaded < self.kind.clip;
        match self.state {
            Down | Ready => {
                self.left_ms = 0.0;
                match self.state {
                    _ if wish.reload && can_load => self.enter(Load, 0, &mut did),
                    Down if wish.up => self.enter(Raise, 0, &mut did),
                    Ready if wish.fire && self.loaded > 0 => self.enter(Fire, 0, &mut did),
                    Ready if !wish.up => self.enter(Lower, 0, &mut did),
                    _ => return did,
                }
                // It starts now, and not when this step began.
                return did;
            }
            Raise if !wish.up => {
                let f = self.count(Raise) - 1 - self.frame;
                (self.state, self.frame) = (Lower, f);
            }
            Lower if wish.up => {
                let f = self.count(Raise) - 1 - self.frame;
                (self.state, self.frame) = (Raise, f);
            }
            _ => (),
        }
        self.left_ms -= ms;
        while self.left_ms <= 0.0 && !matches!(self.state, Down | Ready) {
            if let Some(next) = self.next() {
                self.enter(self.state, next, &mut did);
            } else {
                if self.state == Load {
                    self.loaded = self.kind.clip;
                }
                let mut next = self.after(self.state);
                if next == Raise && !wish.up {
                    next = Down;
                }
                self.enter(next, 0, &mut did);
            }
        }
        did
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gun(i: usize) -> Gun {
        Gun::new(&KINDS[i], |_| 5, None)
    }
    const UP: Wish = Wish { up: true, fire: false, reload: false };

    fn run(g: &mut Gun, ms: u32, wish: Wish) -> Vec<Did> {
        (0..ms / 10).flat_map(|_| g.step(10.0, wish)).collect()
    }

    #[test]
    fn a_rifle_fires_its_clip_and_loads_itself() {
        let mut g = gun(0);
        run(&mut g, 700, UP);
        assert_eq!((g.state, g.loaded), (Ready, 4));
        for left in (0..4).rev() {
            assert!(g.step(10.0, Wish { fire: true, ..UP }).contains(&Did::Fired));
            assert_eq!(g.loaded, left);
            // Holding the button down does nothing.
            assert!(!run(&mut g, 300, Wish { fire: true, ..UP }).contains(&Did::Fired));
            run(&mut g, 300, UP);
            assert_eq!(g.state, if left > 0 { Ready } else { Load });
        }
        run(&mut g, 600, UP);
        assert_eq!((g.state, g.loaded), (Ready, 4));
        run(&mut g, 700, Wish::default());
        assert_eq!(g.state, Down);
    }

    #[test]
    fn a_bow_takes_another_arrow_when_it_is_raised() {
        for i in [4, 5, 6] {
            let mut g = gun(i);
            run(&mut g, 1500, UP);
            assert_eq!(g.state, Ready);
            let did = [g.step(10.0, Wish { fire: true, ..UP }), run(&mut g, 1500, Wish::default())].concat();
            assert_eq!(did.iter().filter(|d| **d == Did::Fired).count(), 1);
            assert_eq!((g.state, g.loaded), (Down, 0));
            run(&mut g, 1500, UP);
            assert_eq!((g.state, g.loaded), (Ready, 1));
        }
    }

    #[test]
    fn every_weapon_can_fire_twice() {
        for i in 0..KINDS.len() {
            let mut g = gun(i);
            for _ in 0..2 {
                run(&mut g, 6000, UP);
                assert_eq!(g.state, Ready, "{i}");
                assert!(g.step(10.0, Wish { fire: true, ..UP }).contains(&Did::Fired));
            }
        }
    }

    #[test]
    fn lowering_it_halfway_goes_back_from_there() {
        let mut g = gun(0);
        run(&mut g, 250, UP);
        assert_eq!(g.shown().unwrap().1, 2);
        g.step(1.0, Wish::default());
        assert_eq!((g.state, g.shown().unwrap().1), (Lower, 2));
        g.step(1.0, UP);
        assert_eq!((g.state, g.shown().unwrap().1), (Raise, 2));
    }

    #[test]
    fn each_missing_round_is_loaded_with_its_sound() {
        // One movement that is repeated, or one for each round.
        for made in [1, 4] {
            for missing in 1..=4 {
                let r = Rounds { from: 3, each: 4, full: 2, made, stay: vec![], sounds: (0..made).map(|k| (24, 5 + 4 * k)).collect() };
                let mut g = Gun::new(&KINDS[0], |s| if s == "rifle3006load" { 5 + 4 * made } else { 5 }, Some(r));
                run(&mut g, 700, UP);
                g.loaded = 4 - missing;
                let mut did = g.step(10.0, Wish { reload: true, ..UP });
                let mut seen = vec![g.loaded];
                let mut ms = 0;
                while g.state == Load {
                    did.extend(g.step(10.0, UP));
                    seen.push(g.loaded);
                    ms += 10;
                }
                seen.dedup();
                assert_eq!(seen, (4 - missing..=4).collect::<Vec<_>>());
                assert_eq!(did, vec![Did::Sound(24); missing as usize]);
                assert_eq!(ms, 500 + 400 * missing);
            }
        }
    }

    #[test]
    fn loading_by_hand_fills_the_clip() {
        let mut g = gun(8);
        run(&mut g, 2000, UP);
        g.step(10.0, Wish { fire: true, ..UP });
        run(&mut g, 2000, UP);
        assert_eq!(g.loaded, 5);
        g.step(10.0, Wish { reload: true, ..UP });
        run(&mut g, 2000, UP);
        assert_eq!((g.state, g.loaded), (Ready, 6));
    }
}
