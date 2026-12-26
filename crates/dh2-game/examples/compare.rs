//! Compares this port with the running original. `deer MS FILE` in tools/testrun.py saves the
//! original's deer from memory. Usage: compare FILE <game folder> <map> [quick]
use dh2_formats::{animal, animal::Species, export::Game, map};
use dh2_game::gait::{self, Clips};
use dh2_game::pictures::{self, Pictures};
use dh2_game::range::{Range, Struck};
use dh2_game::shooting::MAGNUM_44;
use dh2_game::trace::{Forest, Ground};
use dh2_game::vector::{add, distance, heading};
use dh2_game::wild::{Kind, Life, Wild};
use dh2_game::world::{Source, World};
use dh2_game::{Rand, deer::Season, spawn};
use std::f64::consts::{PI, TAU};

const PLAYER: [u8; 4] = 0x4a49ccu32.to_le_bytes();
/// How high the camera was in the running game, standing.
const EYE: f64 = 1.875;
const DEER: [u8; 4] = 0x4a2a3cu32.to_le_bytes();
const RECORD: usize = 8 + 12 + 0x9e0;
struct Record<'a>(&'a [u8]);
impl Record<'_> {
    fn seconds(&self) -> f32 {
        f32::from_le_bytes(self.0[..4].try_into().unwrap())
    }
    fn who(&self) -> i32 {
        i32::from_le_bytes(self.0[4..8].try_into().unwrap())
    }
    fn int(&self, at: usize) -> i32 {
        i32::from_le_bytes(self.0[20 + at..24 + at].try_into().unwrap())
    }
    fn num(&self, at: usize) -> f64 {
        f64::from_le_bytes(self.0[20 + at..28 + at].try_into().unwrap())
    }
}

/// Whether every movement follows the one before as in [`gait::next`].
fn movements(all: &[Record]) {
    let mut last = std::collections::HashMap::new();
    let (mut good, mut bad) = (0, std::collections::BTreeMap::new());
    for r in all {
        let now = [0x228, 0x22c, 0x2d8].map(|a| r.int(a) as usize);
        let Some(old) = last.insert(r.who(), now) else { continue };
        if old[2] == now[2] {
            continue;
        }
        // Up to four short ones can fit between two looks, and the deer can have changed its
        // mind before or after any of them.
        let follow = |set: Vec<usize>| -> Vec<usize> {
            let mut out = set.clone();
            for clip in set {
                for s in [old, now] {
                    out.push(match gait::next(s[0] as u32, s[1] as u32, clip) {
                        gait::Next::Play(n) | gait::Next::Back(n) => n,
                        gait::Next::Return => gait::STAND,
                        gait::Next::Hold => clip,
                    });
                }
            }
            out
        };
        if follow(follow(follow(follow(vec![old[2]])))).contains(&now[2]) {
            good += 1;
        } else {
            *bad.entry((old, now)).or_insert(0) += 1;
        }
    }
    println!("changes of movement: {good} as here, others {bad:?}");
}

/// A deer turns the same part of the way to its target in every step of the game, so between two
/// looks there must have been a whole number of steps.
fn turns(all: &[Record]) {
    let mut last = std::collections::HashMap::new();
    let (mut whole, mut other) = (0, 0);
    for (i, r) in all.iter().enumerate() {
        let Some(old) = last.insert(r.who(), i).map(|i| &all[i]) else { continue };
        let same = |at| old.num(at) == r.num(at);
        if old.int(0x2d8) != r.int(0x2d8) || ![1, 2].contains(&r.int(0x2d8)) || !same(0x918) || !same(0x928) {
            continue;
        }
        let left = |r: &Record| {
            let to = [r.num(0x918) - r.num(0x10), 0.0, r.num(0x928) - r.num(0x20)];
            let left = heading(to) - heading([r.num(0x70), 0.0, r.num(0x80)]);
            ((left + PI).rem_euclid(TAU) - PI, distance(to, [0.0; 3]))
        };
        let ((before, far), (after, _)) = (left(old), left(r));
        if far < 100.0 || before.abs() < 0.2 || before * after <= 0.0 {
            continue;
        }
        let steps = (after / before).ln() / (1.0 - 0.15 / PI).ln();
        *(if (steps - steps.round()).abs() < 0.1 { &mut whole } else { &mut other }) += 1;
    }
    println!("turns: {whole} in whole steps, {other} not");
}

/// For every shot in a recording: of the lines it can have taken, how many hit a deer here, and
/// whether one was hurt there.
fn shots(data: &[u8], ground: &Ground, game: &std::path::Path, species: &Species) -> Result<(), Box<dyn std::error::Error>> {
    let all: Vec<_> = data.as_chunks::<RECORD>().0.iter().map(|r| Record(r)).collect();
    let player = |r: &&Record| r.0[20..24] == PLAYER;
    let mut game = Game::open(game)?;
    let range = Range {
        foxes: None,
        crows: None,
        forest: Forest::new([]),
        bucks: Pictures::load(&mut game, pictures::BUCK)?,
        does: Pictures::load(&mut game, pictures::DOE)?,
    };
    let hunters: Vec<_> = all.iter().enumerate().filter(|r| player(&r.1)).collect();
    for w in hunters.windows(2) {
        let ((_, before), (at, now)) = (w[0], w[1]);
        if now.num(0x210) < before.num(0x210) + 0.5 {
            continue;
        }
        let hunter = [0x10, 0x18, 0x20].map(|a| now.num(a));
        let look: [f64; 3] = [0x70, 0x78, 0x80].map(|a| now.num(a));
        // The sight was drawn 76 pixels below the middle of the view, which is 380 high and
        // shows 60 degrees.
        let below = (76.0 / 190.0 * 30f64.to_radians().tan()).atan();
        let up = look[1].asin() - below;
        let flat = heading(look);
        let look = [flat.sin() * up.cos(), up.sin(), flat.cos() * up.cos()];
        // What each deer near by was in the last look at it before.
        let (mut deer, mut hurt) = (Vec::new(), Vec::new());
        let mut seen = std::collections::HashSet::new();
        for r in all[..at].iter().rev().take(42).filter(|r| r.0[20..24] == DEER && r.seconds() < now.seconds()) {
            let place: [f64; 3] = [0x10, 0x18, 0x20].map(|a| r.num(a));
            if !seen.insert(r.who()) || distance(place, hunter) > 60.0 || r.num(0x2e0) <= 0.0 {
                continue;
            }
            let mut d = spawn::deer(species, Season::Early, spawn::Licence { bucks: true, does: true }, hunter, &mut Rand(1));
            (d.position, d.facing) = (place, [0x70, 0x78, 0x80].map(|a| r.num(a)));
            (d.clip, d.male, d.scale) = (r.int(0x2d8) as usize, r.int(0x264) == 0, f32::from_bits(r.int(0x124) as u32) as f64);
            d.shown = (r.int(0x8e4) - r.who() - 0x304) as usize / 100;
            d.picture = i16::from_le_bytes([r.0[16], r.0[17]]) as i32;
            // A bullet hurts at once, bleeding only takes a twentieth.
            let after = all[at..].iter().filter(|n| n.who() == r.who()).take(3);
            hurt.push(after.map(|n| n.num(0x2e0)).fold(1.0, f64::min) < r.num(0x2e0) * 0.8);
            deer.push(d);
        }
        let mut world = World::new(Rand(1), vec![Source::hunter(hunter)], Clips::new(range.bucks.counts(), 15.65), species);
        (world.deer, world.ground) = (deer, Some(ground.clone()));
        let eye = add(hunter, [0.0, EYE, 0.0]);
        let mut hits = vec![0; hurt.len()];
        let mut vital = 0;
        let mut rand = Rand(7);
        for _ in 0..1000 {
            let off = MAGNUM_44.draw(&mut rand);
            let mut p = MAGNUM_44.fire(eye, look, look, off, &mut rand)[0];
            for _ in 0..4 {
                let from = p.fly(0.02, [0.0; 3]);
                let Some(hit) = range.trace(&world, from, p.position, heading(look)) else { continue };
                if let Struck::Deer { index, vital: v } = hit.what {
                    hits[index] += 1;
                    vital += v as u32;
                }
                break;
            }
        }
        let near: Vec<_> = hits.iter().zip(&hurt).map(|(h, there)| format!("{:.0}% here, {}", *h as f64 * 0.1, if *there { "hit" } else { "not" })).collect();
        println!("shot at {:.1} s: {near:?}, vital {:.0}%", now.seconds(), vital as f64 * 0.1);
    }
    Ok(())
}

/// Foxes and crows between two changes of mind: how far the recorded ones are from the way the
/// ones here take from the same start.
fn others(data: &[u8], ground: &Ground, species: &Species) {
    let mut each = std::collections::BTreeMap::<i32, Vec<Record>>::new();
    for r in data.as_chunks::<RECORD>().0.iter().map(|r| Record(r)) {
        each.entry(r.who()).or_default().push(r);
    }
    for (kind, class) in [(Kind::Fox, 0x4a2f0cu32), (Kind::Crow, 0x4a24a4)] {
        let (mut worst, mut heights, mut ways, mut looks, mut ends) = (0.0f64, Vec::new(), 0, 0, 0);
        for rs in each.values().filter(|rs| rs[0].0[20..24] == class.to_le_bytes()) {
            let v = |r: &Record, a: [usize; 3]| a.map(|a| r.num(a));
            let same = |a: &Record, b: &Record| {
                v(a, [0x918, 0x920, 0x928]) == v(b, [0x918, 0x920, 0x928]) && a.int(0x938) == 1 && b.int(0x938) == 1
            };
            for way in rs.chunk_by(same).filter(|w| w.len() > 20) {
                let r = &way[0];
                let mut w = World::new(Rand(1), vec![Source::hunter([4096.0, 0.0, 4096.0])], Clips::new([1; 15], 15.0), species);
                w.ground = Some(ground.clone());
                w.wild.push(Wild {
                    kind,
                    male: true,
                    weight: r.num(0x268),
                    size: r.num(0x270),
                    scale: 1.0,
                    position: v(r, [0x10, 0x18, 0x20]),
                    facing: v(r, [0x70, 0x78, 0x80]),
                    target: v(r, [0x918, 0x920, 0x928]),
                    life: Life::About,
                    timer: i32::MAX,
                    second: i32::MAX,
                    climb: r.num(0x220),
                    clip: r.int(0x2d8) as usize,
                    picture: 0,
                    picture_ms: 0,
                    speed: r.num(0x2d0),
                });
                let time = (way.last().unwrap().seconds() - r.seconds()) as f64 + 0.5;
                let path: Vec<_> = (0..(time * 60.0) as i32)
                    .map(|i| {
                        w.tick(16 + (i % 3 != 0) as i32, 1.0);
                        w.wild[0].position
                    })
                    .collect();
                for r in &way[1..] {
                    let at = v(r, [0x10, 0x18, 0x20]);
                    let near = path.iter().min_by(|a, b| distance(**a, at).total_cmp(&distance(**b, at))).unwrap();
                    worst = worst.max(distance(*near, at));
                    heights.push((near[1] - at[1]).abs());
                }
                ways += 1;
                looks += way.len();
                ends += (w.wild[0].target != v(r, [0x918, 0x920, 0x928])) as i32;
            }
        }
        if ways > 0 {
            // How fast a crow climbs goes by the steps of the game, which weren't recorded.
            heights.sort_by(f64::total_cmp);
            let [half, most] = [0.5, 0.95].map(|p| heights[(heights.len() as f64 * p) as usize]);
            println!("{kind:?}: {ways} ways in {looks} looks, off by {worst:.2} at the most and in height by {half:.2} for half and {most:.2} for 95% of them, {ends} arrived");
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [file, game, name, ..] = &args[..] else { return Err("compare FILE <game folder> <map>".into()) };
    let game = std::path::Path::new(game);
    let data = std::fs::read(file)?;
    let all: Vec<_> = data.as_chunks::<RECORD>().0.iter().map(|r| Record(r)).filter(|r| r.0[20..24] == DEER).collect();
    let species = animal::read(&std::fs::read(game.join("Whitetail Deer.adf"))?)?;
    let map = map::read(&std::fs::read(game.join(name).with_extension("gmx"))?)?.as_played();
    let ground = Ground::new(&map);

    let mut worst = 0.0f64;
    for r in all.iter().filter(|r| r.seconds() > 1.0) {
        let h = ground.height(r.num(0x10) * 8.0, r.num(0x20) * 8.0) / 8.0;
        worst = worst.max((h - r.num(0x18)).abs());
    }
    println!("height of the ground: off by {worst} at the most");

    movements(&all);
    turns(&all);
    others(&data, &ground, &species);
    shots(&data, &ground, game, &species)?;
    if args.len() > 3 {
        return Ok(());
    }

    // The deer are made one after another from the C library's random numbers, so one starting
    // number must give all of them, down to the last digit.
    let first: Vec<_> = all.iter().take_while(|r| r.seconds() == all[0].seconds()).collect();
    let licence = spawn::Licence { bucks: true, does: first.iter().any(|r| r.int(0x264) != 0) };
    // Where the player was isn't recorded. It only decides which places are too near.
    let places: Vec<_> = (0..256 * 256).map(|i| [(i % 256 * 32) as f64, 0.0, (i / 256 * 32) as f64]).collect();
    for season in [Season::Early, Season::Rut, Season::Late] {
        let mut best = (0, String::new());
        for start in &first {
            let at = [start.num(0x20), start.num(0x10)].map(|v| v as i32 / 32 - 50);
            let found = (0..1u32 << 31).find(|&seed| {
                let mut r = Rand(seed);
                (0..3).for_each(|_| _ = r.roll());
                (r.roll() % 157) as i32 == at[0]
                    && (r.roll() % 157) as i32 == at[1]
                    && spawn::deer(&species, season, licence, [-9000.0; 3], &mut Rand(seed)).weight == start.num(0x268)
            });
            let Some(seed) = found else { continue };
            for &place in &places {
                let mut rand = Rand(seed);
                let same = (0..first.len())
                    .take_while(|_| {
                        let d = spawn::deer(&species, season, licence, place, &mut rand);
                        first.iter().any(|r| {
                            let near = |at, v: f64| (r.num(at) - v).abs() < 1e-9;
                            near(0x10, d.position[0])
                                && near(0x20, d.position[2])
                                && near(0x268, d.weight)
                                && near(0x270, d.size)
                                && near(0x70, d.facing[0])
                                && near(0x80, d.facing[2])
                                && (r.int(0x278), r.int(0x960)) == (d.points, d.antlers)
                                && (r.int(0x27c) != 0, r.0[20 + 0x1e0] != 0) == (d.rutting, d.home.is_some())
                                && (f32::from_bits(r.int(0x124) as u32) - d.scale as f32).abs() < 1e-6
                        })
                    })
                    .count();
                if same > best.0 {
                    best = (same, format!("from {:#x} with {seed:#x}, player at {place:?}", start.who()));
                    if same == first.len() {
                        break;
                    }
                }
            }
        }
        println!("{season:?}: {} deer in a row the same of {}, {}", best.0, first.len(), best.1);
    }
    Ok(())
}
