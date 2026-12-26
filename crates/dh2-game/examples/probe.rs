//! Repeats what the original did, as written down by its own functions with `DH2_PROBE=FILE`
//! (crates/dh2-ddraw/src/probe.rs), from the same random numbers. Usage: probe FILE
//! [<game folder> <map>]
use dh2_formats::{animal::{self, Species}, export::Game, map};
use dh2_game::calls::{self, Caller, Scent, Usage};
use dh2_game::deer::{Deer, Herd, Season, State, Time};
use dh2_game::gait::Clips;
use dh2_game::spawn::Licence;
use dh2_game::shooting::{Projectile, WEAPONS, Weapon};
use dh2_game::pictures::{self, Pictures, view};
use dh2_game::trace::{Ground, Line, Picture};
use dh2_game::vector::*;
use dh2_game::wild::{Kind, Life, Wild};
use dh2_game::wind::Wind;
use dh2_game::world::{Source, Stride, World};
use dh2_game::Rand;
use std::collections::{BTreeMap, HashMap};

const SEASONS: [Season; 3] = [Season::Early, Season::Rut, Season::Late];

struct Numbers<'a>(std::str::SplitWhitespace<'a>);
impl Numbers<'_> {
    fn n(&mut self) -> f64 {
        self.0.next().unwrap().parse().unwrap()
    }
    fn i(&mut self) -> i32 {
        self.n() as i64 as i32
    }
    fn rand(&mut self) -> Rand {
        Rand(self.n() as u32)
    }
    fn many<const N: usize>(&mut self) -> [f64; N] {
        std::array::from_fn(|_| self.n())
    }
    fn deer(&mut self) -> Known {
        let id = self.n() as usize;
        let (position, facing) = (self.many(), self.many());
        let [weight, size, health, stamina, hurt, x, z] = self.many();
        let [male, points, antlers, rutting, state, sub, timer, clip, cry_ms] = self.many::<9>().map(|v| v as i32);
        let [interest, crying, herd, leader] = self.many::<4>().map(|v| v as usize);
        let d = Deer {
            position,
            facing,
            weight,
            size,
            health,
            stamina,
            target: [x, 0.0, z],
            male: male == 0,
            points,
            antlers,
            rutting: rutting != 0,
            state: State::ALL[state as usize - 1],
            sub: sub as u32,
            timer,
            clip: clip as usize,
            shown: clip as usize,
            interest: (interest != 0).then_some(0),
            cry: (crying != 0).then_some((cry_ms, hurt)),
            ..Deer::blank()
        };
        Known { id, d, herd, leader }
    }
    fn all_deer(&mut self, n: usize) -> Vec<Known> {
        (0..n).map(|_| self.deer()).collect()
    }
}

struct Known {
    id: usize,
    d: Deer,
    herd: usize,
    leader: usize,
}

fn world(rand: Rand, hunter: V) -> World {
    World::new(rand, vec![Source::hunter(hunter)], Clips::new([1; 15], 15.0), &Species::default())
}

fn add_deer(w: &mut World, all: &[Known]) {
    w.deer = all.iter().map(|k| k.d.clone()).collect();
    let mut herds = BTreeMap::<usize, Herd>::new();
    for (i, k) in all.iter().enumerate().filter(|k| k.1.herd != 0) {
        let h = herds.entry(k.herd).or_default();
        h.members.push(i);
        h.leader = all.iter().position(|l| l.id == k.leader);
        w.deer[i].herd = Some(k.herd);
    }
    for (n, (id, h)) in herds.into_iter().enumerate() {
        w.deer.iter_mut().filter(|d| d.herd == Some(id)).for_each(|d| d.herd = Some(n));
        w.herds.push(h);
    }
}

/// What the wind was changing to shows in how it changed; then the next change is known.
fn blows([a, b, c]: [V; 3]) -> Option<String> {
    let goal = 2.0 * length(b) - length(a);
    // a + goal / 5 lies along b, as far as this:
    let along = (a[0] * b[0] + a[2] * b[2]) / length(b);
    let root = (goal * goal / 25.0 - length(a) * length(a) + along * along).max(0.0).sqrt();
    let tries = [along + root, along - root].map(|t| {
        let way = scale(sub(scale(b, t / length(b)), a), 5.0);
        length(sub(Wind::blowing(b, way).settled().now, c))
    });
    let off = tries[0].min(tries[1]);
    (off > 1e-6).then(|| format!("{off} off: {a:?} {b:?} {c:?}"))
}

/// The animals a map gets at the start.
fn spawned(l: &mut Numbers, game: &std::path::Path, name: &str, ground: &Ground, clips: [Clips; 2]) -> Option<String> {
    let read = |n: &str| std::fs::read(game.join(n)).unwrap();
    let species = |n: &str| animal::read(&read(n)).unwrap();
    let map = map::read(&read(&format!("{name}.gmx"))).unwrap();
    let much = |n: &str| map.property(n).map_or(1.0, |v| v.trim().parse().unwrap());
    let (deer, fox, crow) = (species("Whitetail Deer.adf"), species("Fox.adf"), species("Crow.adf"));
    let rand = l.rand();
    let season = SEASONS[l.i() as usize];
    let mut w = World::new(rand, vec![Source::hunter(l.many())], Clips::new([1; 15], deer.run), &deer);
    (w.season, w.ground, w.wild_clips) = (season, Some(ground.clone()), clips);
    let others = [(Kind::Fox, fox, much("DH2-FoxDensity")), (Kind::Crow, crow, much("DH2-CrowDensity"))];
    w.populate_all(&deer, much("DH2-DeerDensity"), Licence { bucks: true, does: true }, &others, name.starts_with("WA"));
    let (seed, track_every, n) = (l.n(), l.i(), l.i());
    let mut wrong = vec![
        differ("deer", w.deer.len() as f64, n as f64),
        differ("time between tracks", w.track_every as f64, track_every as f64),
    ];
    let all: Vec<_> = (0..n).map(|_| (l.deer(), l.many::<3>(), l.n() as usize)).collect();
    let index = |id: usize| all.iter().position(|(k, ..)| k.id == id);
    for (i, (a, (k, home, buck))) in w.deer.iter().zip(&all).enumerate() {
        let b = &k.d;
        let herd = a.herd.map(|h| &w.herds[h]);
        let mates = |of: usize| all.iter().filter(|(o, ..)| of != 0 && o.herd == of).count() as f64;
        let at = |i: Option<usize>| i.map_or(-1.0, |i| i as f64);
        let pairs = [
            ("x", a.position[0], b.position[0]),
            ("z", a.position[2], b.position[2]),
            ("facing", a.facing[0], b.facing[0]),
            ("doe", !a.male as i32 as f64, !b.male as i32 as f64),
            ("weight", a.weight, b.weight),
            ("size", a.size, b.size),
            ("points", a.points as f64, b.points as f64),
            ("antlers", if a.male { a.antlers as f64 } else { 0.0 }, if a.male { b.antlers as f64 } else { 0.0 }),
            ("rutting", a.rutting as i32 as f64, b.rutting as i32 as f64),
            ("has a home", a.home.is_some() as i32 as f64, home[0]),
            ("home", a.home.map_or(0.0, |h| h[0]), if home[0] == 0.0 { 0.0 } else { home[1] }),
            ("herd's leader", at(herd.and_then(|h| h.leader)), at(index(k.leader))),
            ("herd's size", herd.map_or(0.0, |h| h.members.len() as f64), mates(k.herd)),
            ("herd's buck", at(herd.and_then(|h| h.buck)), at(index(*buck))),
        ];
        wrong.extend(pairs.into_iter().map(|(n, a, b)| differ(n, a, b).map(|t| format!("deer {i} {t}"))));
    }
    for (i, a) in w.wild.iter().enumerate() {
        let b = l.many::<12>();
        l.many::<7>();
        let pairs = [("x", a.position[0], b[0]), ("height", a.position[1], b[1]), ("z", a.position[2], b[2]), ("facing", a.facing[0], b[3])];
        wrong.extend(pairs.into_iter().map(|(n, a, b)| differ(n, a, b).map(|t| format!("{:?} {i} {t}", w.wild[i].kind))));
    }
    wrong.push(l.0.next().map(|_| "more other animals".into()));
    wrong.push(differ("seed", w.rand.0 as f64, seed));
    first(wrong)
}

/// What differs, or nothing.
fn differ(what: &str, here: f64, there: f64) -> Option<String> {
    let near = (here - there).abs() <= 1e-9 * (1.0 + there.abs());
    (!near).then(|| format!("{what} {here} not {there}"))
}

fn differ_deer(here: &Deer, there: &Known) -> Option<String> {
    let t = &there.d;
    let nums = [("health", here.health, t.health), ("timer", here.timer as f64, t.timer as f64), ("sub", here.sub as f64, t.sub as f64)];
    let all = [("state", here.state as u32 as f64, t.state as u32 as f64), ("target x", here.target[0], t.target[0]), ("target z", here.target[2], t.target[2])];
    let mut out: Vec<_> = nums.iter().chain(&all).filter_map(|(n, a, b)| differ(n, *a, *b)).collect();
    if here.interest != t.interest {
        out.push(format!("interest {:?} not {:?}", here.interest, t.interest));
    }
    if here.cry.is_some() != t.cry.is_some() {
        out.push(format!("cry {:?} not {:?}", here.cry, t.cry));
    }
    (!out.is_empty()).then(|| out.join(", "))
}

/// A deer with the numbers only a whole step needs, and the buck of its herd.
fn whole_deer(l: &mut Numbers, sources: &[usize]) -> (Known, usize) {
    let mut k = l.deer();
    let d = &mut k.d;
    let [height, x, y, z, track_distance] = l.many();
    (d.target[1], d.track_distance) = (height, track_distance);
    let [sense, deer, lure, weaken, bleeds, bleeding, drip, dropping, track, _, _, calling] = l.many::<12>().map(|v| v as i32);
    (d.sense_ms, d.deer_ms, d.lure_ms, d.weaken_ms) = (sense, deer, lure, weaken);
    d.bleeding = (bleeds != 0).then_some(bleeding);
    (d.drip_ms, d.dropping_ms, d.track_ms, d.calling) = (drip, dropping, track, calling != 0);
    let [lying, _, picture_ms, home, _, forwards, picture, shown] = l.many::<8>().map(|v| v as i32);
    (d.lying, d.picture_ms, d.backwards) = (lying != 0, picture_ms, forwards == 0);
    (d.picture, d.shown) = (picture, shown as usize);
    d.home = (home != 0).then_some([x, y, z]);
    let buck = l.n() as usize;
    let source = |l: &mut Numbers| {
        let id = l.n() as usize;
        sources.iter().position(|&s| s == id)
    };
    d.interest = source(l);
    let n = l.i();
    d.ignored = (0..n).filter_map(|_| source(l)).collect();
    (k, buck)
}

fn differ_whole(a: &Deer, b: &Deer) -> Option<String> {
    let numbers = |d: &Deer| {
        [
            ("x", d.position[0]),
            // The original puts it on the ground after this.
            ("z", d.position[2]),
            ("facing x", d.facing[0]),
            ("facing z", d.facing[2]),
            ("stamina", d.stamina),
            ("time to look", d.sense_ms as f64),
            ("time to deer", d.deer_ms as f64),
            ("time to lures", d.lure_ms as f64),
            ("weakening", d.weaken_ms as f64),
            ("bleeding", d.bleeding.unwrap_or(0) as f64),
            ("drip", d.drip_ms as f64),
            ("dropping", d.dropping_ms as f64),
            ("track time", d.track_ms as f64),
            ("track distance", d.track_distance),
            ("clip", d.clip as f64),
            ("shown", d.shown as f64),
            ("picture", d.picture as f64),
            ("picture time", d.picture_ms as f64),
            ("lying", d.lying as i32 as f64),
            ("ignored", d.ignored.len() as f64),
        ]
    };
    first(numbers(a).into_iter().zip(numbers(b)).map(|((n, a), (_, b))| differ(n, a, b)))
}

#[derive(Default)]
struct Tally(BTreeMap<String, (u32, u32, Vec<String>)>);
impl Tally {
    fn add(&mut self, what: &str, wrong: Option<String>) {
        let t = self.0.entry(what.into()).or_default();
        match wrong {
            None => t.0 += 1,
            Some(w) => {
                t.1 += 1;
                if t.2.len() < 4 {
                    t.2.push(w);
                }
            }
        }
    }
}

fn first(all: impl IntoIterator<Item = Option<String>>) -> Option<String> {
    let all: Vec<_> = all.into_iter().flatten().collect();
    (!all.is_empty()).then(|| all.join(", "))
}

fn wild(l: &mut Numbers, kind: Kind, ground: &Ground, clips: [Clips; 2]) -> Option<String> {
    let rand = l.rand();
    l.n();
    let (ms, _, speed) = (l.i(), l.n(), l.n());
    let mut w = world(rand, l.many());
    w.ground = Some(ground.clone());
    w.wild_clips = clips;
    let mut read = || {
        let (position, facing, target) = (l.many(), l.many(), l.many());
        let [climb, speed, _] = l.many();
        let [clip, picture_ms, a, b, state, c, d, picture] = l.many::<8>().map(|v| v as i32);
        let (life, timer, second) = match kind {
            Kind::BigFoot => (1, a, b),
            Kind::Fox => (state, c, 0),
            Kind::Crow => (state, c, d),
        };
        let life = [Life::About, Life::About, Life::Struck, Life::Dead][life as usize];
        Wild {
            kind,
            male: true,
            weight: 1.0,
            size: 0.5,
            scale: 1.0,
            position,
            facing,
            target,
            life,
            timer,
            second,
            climb,
            clip: clip as usize,
            picture,
            picture_ms,
            speed,
        }
    };
    let mut before = read();
    let after = read();
    // The original works out the speed as it moves, half of it for one that was hit.
    before.speed = match kind {
        Kind::Fox => 6.7056,
        Kind::Crow => 8.9408,
        Kind::BigFoot => 2.2352,
    };
    if before.picture_ms == 0 && before.picture == 0 && ms > 1000 {
        before.picture = -1;
    }
    if kind == Kind::Fox && before.clip == 0 {
        // The original starts to run only in the first step.
        before.clip = 1;
    }
    let was = (before.clip, before.picture, before.picture_ms);
    w.wild.push(before);
    w.tick(ms, speed);
    let here = &w.wild[0];
    let seed = l.n();
    first([
        differ("x", here.position[0], after.position[0]),
        // The original puts the others on the ground after this.
        differ("height", if kind == Kind::Crow { here.position[1] } else { 0.0 }, if kind == Kind::Crow { after.position[1] } else { 0.0 }),
        differ("z", here.position[2], after.position[2]),
        differ("facing", here.facing[0], after.facing[0]),
        differ("target x", here.target[0], after.target[0]),
        differ("target height", if kind == Kind::Crow { here.target[1] } else { 0.0 }, if kind == Kind::Crow { after.target[1] } else { 0.0 }),
        differ("target z", here.target[2], after.target[2]),
        differ("climb", here.climb, after.climb),
        differ("clip", here.clip as f64, after.clip as f64),
        differ("picture", if kind == Kind::BigFoot { 0.0 } else { here.picture as f64 }, if kind == Kind::BigFoot { 0.0 } else { after.picture as f64 }),
        differ("life", here.life as i32 as f64, after.life as i32 as f64),
        differ("timer", if here.life == Life::About { here.timer as f64 } else { 0.0 }, if here.life == Life::About { after.timer as f64 } else { 0.0 }),
        differ("second", if kind == Kind::Fox { 0.0 } else { here.second as f64 }, after.second as f64),
        differ("seed", w.rand.0 as f64, seed),
    ])
    .map(|t| format!("{t} [was picture {was:?}, ms {ms} speed {speed} clip {} life {:?}]", w.wild[0].clip, after.life))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut winds: Vec<V> = Vec::new();
    let args: Vec<_> = std::env::args().skip(1).collect();
    let text = std::fs::read_to_string(&args[0])?;
    let ground = match &args[1..] {
        [game, name, ..] => Some(Ground::new(&map::read(&std::fs::read(std::path::Path::new(game).join(name).with_extension("gmx"))?)?.as_played())),
        _ => None,
    };
    let mut pictures = [1; 15];
    (pictures[1], pictures[8], pictures[3], pictures[14]) = (9, 9, 8, 9);
    let clips = [Clips::fox(pictures), Clips::crow(pictures, 8.9408)];
    let mut tally = Tally::default();
    let mut stride = Stride::default();
    let shapes = match args.get(1) {
        Some(game) => {
            let mut game = Game::open(std::path::Path::new(game))?;
            Some((Pictures::load(&mut game, pictures::BUCK)?, Pictures::load(&mut game, pictures::DOE)?))
        }
        None => None,
    };
    // What was fired and hasn't been seen flying, and the ways it could have left.
    let (mut fired, mut seen, mut coming): (Vec<Projectile>, HashMap<usize, V>, HashMap<usize, V>) = Default::default();
    let mut weapon = None;
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(name) = parts.next() else { continue };
        let mut l = Numbers(parts);
        match name {
            "score" => {
                let mut rand = l.rand();
                let (points, antlers, size) = (l.i(), l.i(), l.n());
                let d = Deer { points, antlers, size, ..Deer::blank() };
                let firearm = l.i() != 0;
                let s = calls::score(&d, firearm, &mut rand);
                let wrong = first([differ("score", s, l.n()), differ("seed", rand.0 as f64, l.n())]);
                tally.add("score", wrong.map(|w| format!("{w} for {points} points, antlers {antlers}, size {size}, {firearm}")));
            }
            "call" => {
                let kind = l.i() as usize;
                let name = ["buck call", "doe call", "rut call", "antlers", "doe scent", "buck scent", "cover scent"][kind];
                let season = SEASONS[l.i() as usize];
                let rand = l.rand();
                let n = l.i() as usize;
                let [scent, noise, bucks, does] = l.many();
                let [last, count, total, average, _] = l.many::<5>().map(|v| v as i32);
                let hunter = l.many();
                let before = l.all_deer(n);
                let mut w = world(rand, hunter);
                w.season = season;
                {
                    let s = &mut w.sources[0];
                    (s.scent, s.noise, s.lure_bucks, s.lure_does) = (scent, noise, bucks, does);
                }
                add_deer(&mut w, &before);
                let [scent, noise, bucks, does] = l.many();
                let [now, count2, total2, average2] = l.many::<4>().map(|v| v as i32);
                let mut usage = Usage { last: (last > 0).then_some(last as i64), count, total, average };
                match kind {
                    0..=3 => w.call([Caller::Buck, Caller::Doe, Caller::Rut, Caller::Antlers][kind], &mut usage, now as i64),
                    _ => w.use_scent([Scent::Doe, Scent::Buck, Scent::Cover][kind - 4], &mut usage, now as i64),
                }
                let after = l.all_deer(n);
                let s = &w.sources[0];
                let mut wrong = vec![
                    differ("scent", s.scent, scent),
                    differ("noise", s.noise, noise),
                    differ("lure of bucks", s.lure_bucks, bucks),
                    differ("lure of does", s.lure_does, does),
                    differ("count", usage.count as f64, count2 as f64),
                    differ("total", usage.total as f64, total2 as f64),
                    differ("average", usage.average as f64, average2 as f64),
                ];
                wrong.extend(w.deer.iter().zip(&after).map(|(a, b)| differ_deer(a, b)));
                wrong.push(differ("seed", w.rand.0 as f64, l.n()));
                tally.add(&format!("{name} {season:?}"), first(wrong));
            }
            "hit" => {
                let id = l.n() as usize;
                let rand = l.rand();
                let (vital, energy) = (l.i() != 0, l.n());
                let hunter = l.many();
                let n = l.i() as usize;
                let before = l.all_deer(n);
                let mut w = world(rand, hunter);
                add_deer(&mut w, &before);
                let i = before.iter().position(|d| d.id == id).ok_or("an unknown deer")?;
                w.hit(i, vital, energy);
                let after = l.all_deer(n);
                let mut wrong: Vec<_> = w.deer.iter().zip(&after).map(|(a, b)| differ_deer(a, b).map(|t| format!("{t} (was {:?})", b.d.state))).collect();
                wrong.push(differ("seed", w.rand.0 as f64, l.n()));
                let sex = if before[i].d.male { "buck" } else { "doe" };
                tally.add(&format!("hit {sex}"), first(wrong).map(|t| format!("deer {i} from {:?}, vital {vital}: {t}", before[i].d.state)));
            }
            "tick" => {
                let rand = l.rand();
                let season = SEASONS[l.i() as usize];
                let time = [Time::Morning, Time::Midday, Time::Evening][l.i() as usize];
                let (ms, seconds, speed, track_every) = (l.i(), l.n(), l.n(), l.i());
                let wind = l.many();
                if winds.last() != Some(&wind) {
                    winds.push(wind);
                }
                let [senses, walk, run] = l.many();
                let pictures = l.many::<15>().map(|v| v as i32);
                let seed = rand.0;
                let mut ids = Vec::new();
                let mut sources = Vec::new();
                for _ in 0..l.i() {
                    ids.push(l.n() as usize);
                    let position = l.many();
                    let [visibility, scent, noise, lure, lure_bucks, lure_does] = l.many();
                    sources.push(Source { visibility, scent, noise, lure, lure_bucks, lure_does, ..Source::new(position) });
                }
                let n = l.i();
                let (before, bucks): (Vec<_>, Vec<_>) = (0..n).map(|_| whole_deer(&mut l, &ids)).unzip();
                let mut w = World::new(rand, sources, Clips::new(pictures, run), &Species { walk, run, senses, ..Default::default() });
                (w.season, w.time, w.wind, w.track_every, w.ground) = (season, time, Wind::blowing(wind, wind), track_every, ground.clone());
                add_deer(&mut w, &before);
                if let Some(h) = w.deer[0].herd {
                    w.herds[h].buck = before.iter().position(|d| d.id == bucks[0]);
                }
                w.tick_deer(0, ms, seconds, speed);
                let after: Vec<_> = (0..n).map(|_| whole_deer(&mut l, &ids).0).collect();
                let mut wrong: Vec<_> = w.deer.iter().zip(&after).map(|(a, b)| differ_deer(a, b)).collect();
                wrong.push(differ_whole(&w.deer[0], &after[0].d));
                wrong.push(differ("seed", w.rand.0 as f64, l.n()));
                let d = &before[0].d;
                let was = if d.rutting { "rutting " } else { "" };
                let what = if w.rand.0 == seed { "without" } else { "with" };
                let sex = if d.male { "buck" } else { "doe" };
                tally.add(&format!("step of a {sex} {what} luck, {:?}", d.state), first(wrong).map(|t| {
                    format!("{t} [{was}was sub {} clip {} shown {} back {} picture {} for {} timer {} ms {ms} {season:?} {time:?} events {:?}]", d.sub, d.clip, d.shown, d.backwards, d.picture, d.picture_ms, d.timer, w.events)
                }));
            }
            "stride" => {
                let (_, seconds, crouched, gait) = (l.i(), l.n(), l.i() == 1, l.i());
                let _: [f64; 4] = l.many();
                let v: V = l.many();
                let [was_x, was_y, was_z, y] = l.many();
                let (before, _): ([f64; 3], [f64; 6]) = (l.many(), l.many());
                let [x, z] = l.many();
                // Who walks against a tree stays where they are.
                let speed = if [was_x, was_y, was_z] == [x, y, z] { 0.0 } else { length(v) };
                l.i();
                let after: [f64; 3] = l.many();
                let mut me = Source { visibility: before[0], scent: before[1], noise: before[2], ..Source::hunter([0.0; 3]) };
                let step = after != before;
                let reach = stride.swung + seconds * speed * if crouched { 160.0 } else { 40.0 };
                let down = stride.walk(&mut me, seconds, speed, crouched, gait == 2);
                let wrong = first([(me.visibility, after[0]), (me.scent, after[1]), (me.noise, after[2])].map(|(a, b)| differ("noticed", a, b)));
                let how = match (crouched, gait) {
                    (_, 0) => "still",
                    (false, 1) => "walking",
                    (false, _) => "running",
                    (true, 1) => "crouched",
                    (true, _) => "running crouched",
                };
                // Where the leg ends just on the edge of a step, rounding decides.
                let edge = (reach - 180.0).abs() < 1e-3;
                if edge || step {
                    stride.swung = if step { 0.0 } else { reach };
                }
                if (down || step) && !edge {
                    tally.add(&format!("a foot put down, {how}"), wrong);
                }
            }
            "trace" => {
                let Some((bucks, does)) = &shapes else { continue };
                let (yaw, player) = (l.n(), l.many());
                let Known { d, .. } = l.deer();
                let (clip, picture, backwards) = (l.i() as usize, l.i(), l.i());
                let [x, y, z, scale, times, _] = l.many();
                let there: Vec<char> = l.0.next().unwrap().chars().collect();
                let sex = if d.male { "buck" } else { "doe" };
                if times == 0.0 || there.contains(&'?') {
                    tally.add(&format!("pictures of a {sex} left out: hidden by another"), None);
                    continue;
                }
                let side = view(d.position, d.facing, player);
                let Some((shape, mirrored)) = (if d.male { bucks } else { does }).of(clip, picture, side) else {
                    tally.add("picture found", Some(format!("clip {clip} picture {picture} side {side}")));
                    continue;
                };
                let (sin, cos) = yaw.sin_cos();
                let feet = d.position.map(|v| v * 8.0);
                let own = d.size * 0.55 + 1.75;
                tally.add(&format!("size of a {sex}"), (own - scale * times).abs().gt(&1e-6).then(|| format!("{own} not {}", scale * times)));
                let raised = ground.as_ref().map_or(0.0, |g| g.height(x, z)) - y;
                tally.add(&format!("height of a {sex}"), (raised.abs() > 0.01).then(|| format!("{raised:.3} under the ground, scale {scale} size {} feet {}", d.size, shape.feet)));
                let differ = |(shape, mirrored): (Picture, bool)| there.iter().enumerate().filter(|&(i, there)| {
                    let (row, column) = ((i / 40) as f64, (i % 40) as f64);
                    let hit = |right: f64, higher: f64| {
                        let (across, up) = ((column + 0.5 - 20.0) * 1.3 + right, (24.0 - row) * 1.9 - 6.05 + higher);
                        let end = |far: f64| [feet[0] + cos * across + sin * far, feet[1] + up, feet[2] - sin * across + cos * far];
                        let line = Line { from: end(-9.0), to: end(9.0) };
                        match shape.hit(&line, [x, y, z], scale * times, yaw, mirrored) {
                            None => '.',
                            Some(h) if h.vital => 'X',
                            Some(_) => 'o',
                        }
                    };
                    // On an edge, the original's shorter numbers can fall on the other side.
                    const EDGE: f64 = 0.01;
                    hit(0.0, 0.0) != *there && ![(EDGE, 0.0), (-EDGE, 0.0), (0.0, EDGE), (0.0, -EDGE)].iter().any(|e| hit(e.0, e.1) == *there)
                }).count();
                let wrong = Some(differ((shape, mirrored))).filter(|n| *n > 0).map(|n| {
                    let all = if d.male { bucks } else { does };
                    let fits = |&(c, p, s): &(usize, i32, usize)| all.of(c, p, s).is_some_and(|x| differ(x) == 0);
                    let other = (0..15).flat_map(|c| (0..20).flat_map(move |p| (0..8).map(move |s| (c, p, s)))).find(fits);
                    format!("{n} of {} lines, clip {clip} picture {picture} side {side} back {backwards}, shown is {other:?}", there.len())
                });
                tally.add(&format!("lines through a {sex}, all alike"), wrong);
            }
            "spawn" => {
                let Some(g) = &ground else { continue };
                let wrong = spawned(&mut l, std::path::Path::new(&args[1]), &args[2], g, clips);
                tally.add("all animals at the start", wrong);
            }
            "fire" => {
                let mut rand = l.rand();
                let class = l.n() as usize;
                let off = l.many();
                let info: [f64; 4] = l.many();
                let [recoil, projectiles] = [l.i(), l.i() & 0xffff];
                let noise = l.n();
                let (facing, from, aim) = (l.many(), l.many(), l.many());
                // The class says which weapon it is, but the first shot of each says it better.
                let one = Weapon { name: "", speed: 0.5, mass: 0.0, drag: 0.0, recoil, projectiles: 1, off: [info[0], info[1]], scatter: info[2], noise, movement: 0.0 };
                fired.extend(one.fire(from, aim, facing, off, &mut rand));
                weapon = Some((class, one, projectiles));
                tally.add("random numbers of a shot", differ("seed", rand.0 as f64, l.n()));
            }
            "fly" => {
                let id = l.n() as usize;
                let (done, seconds, wind) = (l.i(), l.n(), l.many());
                let [top_speed, mass, drag] = l.many();
                let left: V = l.many();
                let (position, velocity, fall) = (l.many(), l.many(), l.many());
                if done != 0 {
                    continue;
                }
                let new = velocity == [0.0; 3];
                if new && seen.insert(id, left) != Some(left) && !fired.is_empty() {
                    let f = fired.remove(0);
                    let wrong = first((0..3).map(|a| differ("direction", unit(f.velocity)[a], unit(left)[a])));
                    tally.add("direction of a shot", wrong);
                    let (class, w, projectiles) = weapon.unwrap();
                    let known = WEAPONS.iter().find(|k| {
                        let here = [k.speed * 2.0, k.mass, k.drag, k.off[0], k.off[1], k.scatter, k.noise as f32 as f64];
                        let there = [top_speed, mass, drag, w.off[0], w.off[1], w.scatter, w.noise];
                        here.iter().zip(there).all(|(a, b)| (a - b).abs() < 1e-6) && (k.recoil, k.projectiles as i32) == (w.recoil, projectiles)
                    });
                    let name = known.map_or("no known weapon", |k| k.name);
                    let wrong = known.is_none().then(|| format!("speed {top_speed}, mass {mass}, drag {drag}, {projectiles} at once, {w:?}"));
                    tally.add(&format!("weapon {class:#x} is {name}"), wrong);
                }
                let expected = coming.remove(&id);
                let (velocity, fall) = if new { (left, [0.0, -1.0, 0.0]) } else { (velocity, fall) };
                let before = position;
                let expected = expected.filter(|_| !new);
                let mut p = Projectile { position, velocity, fall, mass, drag, top_speed };
                p.fly(seconds, wind);
                let (_, velocity, fall): (V, V, V) = (l.many(), l.many(), l.many());
                // Where it struck something it stops there.
                if l.i() != 0 {
                    continue;
                }
                // The original moves it only after this.
                coming.insert(id, p.position);
                let all = [("place", expected.unwrap_or(before), before), ("velocity", p.velocity, velocity), ("gravity", p.fall, fall)];
                tally.add("flight", first(all.iter().flat_map(|(n, a, b)| (0..3).map(|i| differ(n, a[i], b[i])))));
            }
            "fox" | "crow" | "bigfoot" => {
                let kind = match name {
                    "fox" => Kind::Fox,
                    "crow" => Kind::Crow,
                    _ => Kind::BigFoot,
                };
                let Some(g) = &ground else { continue };
                tally.add(name, wild(&mut l, kind, g, clips));
            }
            _ => {}
        }
    }
    winds.windows(3).for_each(|w| tally.add("wind a second later", blows([w[0], w[1], w[2]])));
    for (what, (good, bad, examples)) in tally.0 {
        println!("{what}: {good} the same, {bad} not");
        examples.iter().for_each(|e| println!("    {}", &e[..e.len().min(3000)]));
    }
    Ok(())
}
