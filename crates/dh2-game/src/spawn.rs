//! Filling the hunting area with deer.

use crate::deer::{Deer, Herd, Season};
use crate::vector::{V, add, distance, turned};
use crate::{Rand, below, fraction};
use dh2_formats::animal::Species;

/// Units in a mile (0x4a0e10 holds 1/1610).
const MILE: f64 = 1610.0;
/// Width of a map.
pub const MAP: f64 = 8192.0;

/// How many of a species live on a map (0x40b5d0). `density` is the map's property
/// `DH2-DeerDensity`, `DH2-FoxDensity` or `DH2-CrowDensity`, or 1 if the map doesn't say
/// (`WA3.gmx` has nothing for crows).
pub fn count(species: &Species, density: f64) -> i32 {
    (MAP / MILE * (MAP / MILE) * density * species.crowding as f64 * 0.1) as i32
}

/// What the player may shoot, which decides which deer there are at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Licence {
    pub bucks: bool,
    pub does: bool,
}

/// A whole number from `lo` to `hi` (none of them if they're the wrong way round).
fn whole(rand: &mut Rand, lo: i32, hi: i32) -> i32 {
    if lo < hi { below(rand, (hi - lo + 1) as u32) + lo } else { 0 }
}

fn size(weight: f64, species: &Species) -> f64 {
    let [min, max] = species.weight.map(f64::from);
    if max > min { (weight - min) / (max - min) * 0.5 + 0.5 } else { 0.5 }
}

/// What all animals start with.
pub(crate) struct Body {
    pub male: bool,
    pub weight: f64,
    pub size: f64,
    pub position: V,
    pub facing: V,
}

/// 0x408420
pub(crate) fn body(species: &Species, player: V, rand: &mut Rand) -> Body {
    let male = below(rand, 101) < species.males;
    let weight = whole(rand, species.weight[0], species.weight[1]) as f64;
    let mut position = [0.0; 3];
    for _ in 0..100 {
        let (z, x) = (below(rand, 157), below(rand, 157));
        position = [((x + 50) * 32) as f64, 0.0, ((z + 50) * 32) as f64];
        if distance(position, player) >= 1000.0 {
            break;
        }
    }
    // The whole random number is taken as an angle in radians.
    let facing = turned([0.0, 0.0, 1.0], rand.roll() as f64);
    Body { male, weight, size: size(weight, species), position, facing }
}

/// One new deer, at least 1000 units from the player (0x418de0, 0x408420, then 0x419000).
pub fn deer(species: &Species, season: Season, licence: Licence, player: V, rand: &mut Rand) -> Deer {
    let mut d = Deer::blank();
    // How long it stays interested in something, which the original counts down and never reads.
    rand.roll();
    let [min, max] = species.weight;
    let b = body(species, player, rand);
    (d.male, d.position, d.facing) = (b.male, b.position, b.facing);

    if !licence.bucks {
        d.male = false;
    } else if !licence.does {
        d.male = true;
    }
    let rank = 1.0 + 99.0 * fraction(rand);
    let large = if d.male {
        d.points = match rank as i32 {
            ..=5 => 4,
            6..=15 => 6,
            16..=25 => 8,
            26..=40 => 10,
            41..=60 => 12,
            61..=75 => 14,
            76..=90 => 16,
            _ => 18,
        };
        1.0
    } else {
        0.85
    } + 0.15 * fraction(rand);
    // The more points, the heavier: both come from the rank.
    d.weight = ((rank * 0.01 * (max - min) as f64) as i32 + min) as f64 * large;
    d.weight += -5.0 + 10.0 * fraction(rand);
    d.weight = d.weight.clamp(min as f64, max as f64);
    d.size = size(d.weight, species);
    // Which of two coats or poses this picks hasn't been found out.
    rand.roll();
    d.antlers = if !d.male {
        1
    } else if d.points >= 18 && below(rand, 100) < 25 {
        15
    } else {
        (d.points - 4) / 2 + 4
    };
    match season {
        Season::Early => d.home = (d.male && d.size > 0.75).then_some(d.position),
        Season::Rut => d.rutting = true,
        Season::Late => d.rutting = (1.0 + 99.0 * fraction(rand)) * d.size < 12.5,
    }
    d.scale = d.size * 0.55 + 1.75;
    d
}

/// A point near the herd's leader, or its middle if it has none (0x409cd0).
pub(crate) fn near_herd(herd: &Herd, deer: &[Deer], range: f64, rand: &mut Rand) -> V {
    let middle = match herd.leader {
        Some(l) => deer[l].position,
        None => {
            let all = herd.members.iter().fold([0.0; 3], |a, &m| add(a, deer[m].position));
            all.map(|v| v / herd.members.len().max(1) as f64)
        }
    };
    let mut near = |v: f64| {
        let (lo, hi) = ((v - range).max(480.0), (v + range).min(7712.0));
        if lo < hi { (hi - lo) * fraction(rand) + lo } else { 0.0 }
    };
    let x = near(middle[0]);
    [x, 0.0, near(middle[2])]
}

struct Forming<'a> {
    herds: Vec<Herd>,
    deer: &'a mut [Deer],
    rand: &'a mut Rand,
}

impl Forming<'_> {
    /// Puts a deer in the herd being formed, or a new one of 2 to 5. True once it is full.
    fn place(&mut self, open: &mut Option<usize>, i: usize) -> bool {
        let id = *open.get_or_insert_with(|| {
            self.herds.push(Herd { capacity: ((self.rand.roll() & 3) + 2) as usize, ..Default::default() });
            self.herds.len() - 1
        });
        let herd = &mut self.herds[id];
        herd.join(i, id, self.deer);
        // 0x409f00
        if herd.leader.is_some_and(|l| l != i) {
            self.deer[i].position = near_herd(herd, self.deer, 3.0, self.rand);
        }
        let full = herd.members.len() >= herd.capacity;
        if full {
            *open = None;
        }
        full
    }
}

/// Puts some of the deer in herds (0x40bd80): does with small does, young bucks together, and
/// early in the season a large buck near a herd of does.
pub fn herds(deer: &mut [Deer], season: Season, rand: &mut Rand) -> Vec<Herd> {
    let bucks = deer.iter().filter(|d| d.male).count() as u32;
    let does = deer.len() as u32 - bucks;
    let mut upto = |n: u32| if n < 1 { 0 } else { below(rand, n + 1) };
    // The original leaves a number unset when there are no deer of a kind; none is meant.
    let (doe_herds, buck_herds) = match season {
        Season::Early => {
            let a = if does == 0 { 0 } else { upto(does / 4) };
            (a, if bucks == 0 { 0 } else { upto(bucks / 3) })
        }
        Season::Rut => {
            let a = if does / 3 < 2 { 0 } else { upto(does / 3 - 1) + 1 };
            (a, if bucks == 0 { 0 } else { upto(bucks / 3) })
        }
        Season::Late => {
            let n = deer.len() as u32 / 4;
            (if does == 0 || n < 2 { 0 } else { upto(n - 1) + 1 }, 0)
        }
    };
    let mut f = Forming { herds: Vec::new(), deer, rand };
    if doe_herds == 0 && buck_herds == 0 {
        return f.herds;
    }
    let (mut open_does, mut open_bucks): (Option<usize>, Option<usize>) = (None, None);
    let (mut full_does, mut full_bucks) = (0, 0);
    for i in 0..f.deer.len() {
        let (male, points, small) = (f.deer[i].male, f.deer[i].points, f.deer[i].size < 0.75);
        if season == Season::Early && male {
            // Only the first test looks at how many herds there may be.
            if (full_bucks < buck_herds && points < 7)
                || (points < 9 && below(f.rand, 3) != 0)
                || (points < 11 && below(f.rand, 3) == 0)
            {
                full_bucks += f.place(&mut open_bucks, i) as i32;
            } else if points > 11
                && let Some(id) = open_does
                && f.herds[id].buck.is_none()
            {
                // 0x409fc0
                f.herds[id].join(i, id, f.deer);
                f.herds[id].buck = Some(i);
                f.deer[i].position = near_herd(&f.herds[id], f.deer, 50.0, f.rand);
            }
            continue;
        }
        if season == Season::Rut && male && full_bucks < buck_herds {
            if points < 7 && below(f.rand, 3) != 0 {
                full_bucks += f.place(&mut open_bucks, i) as i32;
            }
            continue;
        }
        let joins = full_does < doe_herds
            && match season {
                Season::Early => small && below(f.rand, 3) == 0,
                Season::Rut => small && below(f.rand, 10) == 0,
                Season::Late => {
                    !f.deer[i].rutting && {
                        // One doe in four is put to the bucks' test, which she passes
                        // half the time and otherwise two times in three.
                        let tested = male || f.rand.roll() & 3 == 0;
                        !tested
                            || (points < 7 && f.rand.roll() & 1 != 0)
                            || (points <= 8 && below(f.rand, 3) != 0)
                    }
                }
            };
        if joins {
            full_does += f.place(&mut open_does, i) as i32;
        }
    }
    for id in [open_does, open_bucks].into_iter().flatten() {
        if let [only] = f.herds[id].members[..] {
            f.herds[id].leave(only, f.deer);
        }
    }
    f.herds
}
