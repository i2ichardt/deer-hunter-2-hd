//! The small animals that bring life to the woods of the new version: squirrels that run along the
//! ground and up the trees, chipmunks, rabbits, and birds that come down from the crowns to feed.
//! There are only a few at a time, always around the hunter. The original game has none, so they are
//! no part of `dh2_game`: nobody hunts them, and the deer don't mind them.
//! `tools/new-assets/critters_blender.py` makes their shapes and movements.

use crate::deer::{self, Drawn, Joint, Model, Rig, ground_place};
use crate::rooms::House;
use crate::scene::{Any, Scene, Vertex};
use dh2_formats::pack;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use std::path::Path;

/// The files, their coats, and world units in a foot of each: a little large, like all animals.
const FILES: [(&str, &[&str], f32); 5] = [
    ("squirrel", &["gray", "fox", "douglas"], 5.4),
    ("chipmunk", &["red"], 3.6),
    ("rabbit", &["cottontail", "snowshoe"], 5.2),
    ("bird", &["cardinal", "jay", "steller"], 5.4),
    ("bird_flying", &["cardinal", "jay", "steller"], 5.4),
];
const SQUIRREL: usize = 0;
const CHIPMUNK: usize = 1;
const RABBIT: usize = 2;
const BIRD: usize = 3;
const FLYING: usize = 4;
/// How many movements each file has.
const CLIPS: [usize; 5] = [6, 6, 3, 3, 1];

// The movements of squirrels and chipmunks
const RUN: usize = 0;
const NIBBLE: usize = 1;
const DIG: usize = 2;
const WATCH: usize = 3;
const CLIMB: usize = 4;
const CLING: usize = 5;
// Those of rabbits after RUN
const FEED: usize = 1;
const LISTEN: usize = 2;
// Those of birds: they hop, peck and look around.
const HOP: usize = 0;
const PECK: usize = 1;
const LOOK: usize = 2;

/// The shape and the coats of one of the files among those of a [`Model`].
pub struct Shape {
    rig: Rig,
    kind: usize,
    coats: Vec<usize>,
}

/// Adds the shapes and coats to those of the other animals. All or none.
pub fn load(m: &mut Model, dir: &Path) -> Any<()> {
    let (corners, kinds, coats) = (m.corners.len(), m.kinds.len(), m.coats.len());
    let mut all = Vec::new();
    let mut one = |m: &mut Model, (name, names, _): (&str, &[&str], f32), clips: usize| -> Any<()> {
        let rig = pack::file(&dir.join(format!("{name}.bin")), |d| m.read(d))?;
        if rig.clips.len() < clips || m.kinds.len() != kinds + all.len() + 1 {
            return Err("The files in the folder \"animals\" are from another version of the game".into());
        }
        let first = m.coats.len();
        for coat in names {
            m.coats.push(deer::picture(&dir.join(format!("{name}_{coat}.png")))?);
        }
        all.push(Shape { rig, kind: m.kinds.len() - 1, coats: (first..m.coats.len()).collect() });
        Ok(())
    };
    let done = FILES.into_iter().zip(CLIPS).try_for_each(|(f, clips)| one(m, f, clips));
    if done.is_ok() {
        m.critters = all;
    } else {
        m.corners.truncate(corners);
        m.kinds.truncate(kinds);
        m.coats.truncate(coats);
    }
    done
}

/// The first trunk of a kind of tree: middles and thickness from the ground up, next to its height.
type Stem = Vec<(Vec3, f32)>;

/// Reads it out of the wood of the tree, which begins with its trunk, piece by piece.
fn stem(wood: &[Vertex]) -> Stem {
    // Cypresses and live oaks begin with seven rings of a fluted foot, which have many more sides.
    for (foot, sides) in [(0, 10), (0, 9), (30, 12), (35, 12), (40, 12)] {
        let mut all: Stem = Vec::new();
        let (low, high) = wood.split_at((foot * 6 * 7).min(wood.len()));
        for piece in low.chunks_exact((foot * 6).max(1)).chain(high.chunks_exact(sides * 6)) {
            let sides = piece.len() / 6;
            // Of each side: two corners below, then the two above them.
            let ring = |a: usize| {
                let at = |k: usize| Vec3::from_slice(&piece[k * 6 + a].pos);
                let middle = (0..sides).map(at).sum::<Vec3>() / sides as f32;
                (middle, (0..sides).map(|k| at(k).distance(middle)).sum::<f32>() / sides as f32)
            };
            let (low, high) = (ring(0), ring(2));
            if high.0.z < low.0.z + 0.01 || all.last().is_some_and(|l| l.0.distance(low.0) > 0.025 || high.1 > l.1 * 1.25 + if foot > 0 { 0.002 } else { 0.0 }) {
                break;
            }
            if all.is_empty() {
                all.push(low);
            }
            all.push(high);
        }
        if all.len() > 3 {
            return all;
        }
    }
    Vec::new()
}

struct Tree {
    at: Vec3,
    size: f32,
    angle: f32,
    kind: usize,
    /// Its lowest branches leave the trunk to be seen, so squirrels like it.
    bare: bool,
}

/// A place on the bark: which tree, how high, and on which side.
#[derive(Clone, Copy)]
struct Bark {
    tree: usize,
    high: f32,
    side: f32,
}

#[derive(Clone, Copy)]
enum Doing {
    /// Stays where it is for some seconds.
    Rest(f32),
    /// Goes there over the ground. `Some` is the tree that it goes up then.
    Go(Vec2, Option<usize>),
    /// Is on a tree, and stays there for some seconds.
    Hang(Bark, f32),
    /// Climbs from one place to another.
    Climb(Bark, Bark),
    /// Flies from one place to another: how far it is, and whether it is gone then.
    Fly(Vec3, Vec3, f32, bool),
    /// Has disappeared in a crown, or is too far away.
    Gone,
}

struct One {
    number: u32,
    what: usize,
    coat: usize,
    size: f32,
    at: Vec3,
    turn: Quat,
    doing: Doing,
    clip: usize,
    seconds: f32,
    from: Vec<Joint>,
    fade: f32,
    now: Vec<Joint>,
    /// It has noticed the hunter, and for how many seconds it keeps away.
    scared: f32,
    /// For birds: how long it has been in the air for a hop.
    hop: Option<(Vec2, Vec2)>,
}

/// Who lives where, how often, and with which coat.
fn folk(state: &str) -> &'static [(usize, usize, u32)] {
    match state {
        "GA" => &[(SQUIRREL, 1, 5), (SQUIRREL, 0, 3), (RABBIT, 0, 2), (BIRD, 0, 3), (BIRD, 1, 2)],
        "MI" => &[(SQUIRREL, 0, 5), (SQUIRREL, 1, 2), (CHIPMUNK, 0, 4), (RABBIT, 0, 2), (BIRD, 0, 2), (BIRD, 1, 3)],
        // Chipmunks sleep below the snow.
        "PA" => &[(SQUIRREL, 0, 6), (RABBIT, 0, 2), (BIRD, 0, 4), (BIRD, 1, 2)],
        "WA" => &[(SQUIRREL, 2, 6), (RABBIT, 1, 3), (BIRD, 2, 4)],
        "TX" => &[(RABBIT, 0, 6), (BIRD, 0, 5), (BIRD, 1, 1), (SQUIRREL, 1, 1)],
        "OR" => &[(SQUIRREL, 2, 6), (CHIPMUNK, 0, 3), (RABBIT, 0, 2), (BIRD, 2, 4)],
        "LA" => &[(SQUIRREL, 1, 5), (SQUIRREL, 0, 4), (RABBIT, 0, 2), (BIRD, 0, 4), (BIRD, 1, 2)],
        _ => &[],
    }
}

/// So many are around the hunter at a time.
const MANY: usize = 11;
/// How near they appear, how far, and where they are forgotten, in world units. Four are a foot.
const NEAR: f32 = 230.0;
const FAR: f32 = 760.0;
const LOST: f32 = 1150.0;
/// The farthest that somebody notices a hunter who walks upright.
const SHY: [f32; 4] = [170.0, 130.0, 210.0, 150.0];
/// What is heard of them, in the order of the sounds in dh2-sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cry {
    Scold,
    Bark,
    Chirr,
    Chips,
    Cardinal,
    Jay,
    Steller,
    Wings,
    Claws,
    Leaves,
}
/// How long each isn't heard again, in seconds, or the woods would be a zoo.
const PAUSE: [f32; 10] = [35.0, 30.0, 30.0, 25.0, 45.0, 40.0, 40.0, 0.7, 2.0, 1.6];
/// World units that one bound covers in its own time, and how fast they flee.
const PACE: [f32; 3] = [46.0, 32.0, 62.0];
const FLEE: [f32; 3] = [74.0, 58.0, 130.0];

struct Luck(u32);

impl Luck {
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    fn chance(&mut self, p: f32) -> bool {
        self.roll() < p
    }
}

/// Which places are under water, in squares of 16 units.
struct Wet(Vec<u64>);

impl Wet {
    const SIDE: usize = 4096;
    fn new(s: &Scene) -> Wet {
        let mut all = vec![0; Self::SIDE * Self::SIDE / 64];
        for i in 0..Self::SIDE * Self::SIDE {
            let at = |v: usize| (v as f32 + 0.5) * 16.0;
            if s.water(at(i % Self::SIDE), at(i / Self::SIDE)).is_some() {
                all[i / 64] |= 1 << (i % 64);
            }
        }
        Wet(all)
    }
    fn at(&self, p: Vec2) -> bool {
        let i = (p.y / 16.0) as usize * Self::SIDE + (p.x / 16.0) as usize;
        self.0.get(i / 64).is_some_and(|w| w >> (i % 64) & 1 == 1)
    }
}

pub struct Critters {
    stems: Vec<Stem>,
    trees: Vec<Tree>,
    /// Which of them are in each square of the map.
    cells: Vec<Vec<usize>>,
    walls: Vec<House>,
    /// Where still water stands, if there is any.
    wet: Option<Wet>,
    /// Boulders, logs and fences: where they are, and how thick.
    things: Vec<(Vec2, f32)>,
    folk: &'static [(usize, usize, u32)],
    all: Vec<One>,
    luck: Luck,
    came: u32,
    /// Until the next one comes.
    wait: f32,
    /// What is to be heard, and where. Whoever plays it empties this.
    pub cries: Vec<(Cry, Vec3)>,
    /// How long each of them stays quiet yet.
    quiet: [f32; 10],
    /// Dry leaves and needles lie on the ground.
    dry: bool,
}

/// The map in squares of 256 units, to find trees sooner.
const ACROSS: usize = 256;

fn cell(v: f32) -> usize {
    ((v / 256.0).max(0.0) as usize).min(ACROSS - 1)
}

fn length(rig: &Rig, clip: usize) -> f32 {
    rig.length(clip).max(0.01)
}

/// How something stands that looks along `ahead`, with `up` away from what it stands on.
fn stand(ahead: Vec3, up: Vec3) -> Quat {
    let x = (ahead - up * ahead.dot(up)).normalize_or(up.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(x, up.cross(x), up))
}

impl Critters {
    /// None live on the range, and none in the original version.
    pub fn new(s: &Scene, model: &Model, seed: u32) -> Critters {
        let stems: Vec<Stem> = s.kinds.iter().map(|(r, wood)| stem(&s.vertices[r.start as usize..(r.start + wood) as usize])).collect();
        // Where the leaves begin, but for a few
        let crowns = s.kinds.iter().map(|(r, wood)| {
            let mut all: Vec<f32> = s.vertices[(r.start + wood) as usize..r.end as usize].iter().step_by(6).map(|v| v.pos[2]).collect();
            all.sort_by(f32::total_cmp);
            all.get(all.len() / 25).copied().unwrap_or(1.0)
        });
        let crowns: Vec<f32> = crowns.collect();
        let tree = |(kind, p): &(usize, crate::scene::Instance)| {
            let good = p.size > 90.0 && !s.soft_kinds[*kind] && !stems[*kind].is_empty();
            good.then(|| Tree { at: Vec3::from(p.pos), size: p.size, angle: p.angle, kind: *kind, bare: crowns[*kind] * p.size > 32.0 && s.water(p.pos[0], p.pos[1]).is_none() })
        };
        let trees: Vec<Tree> = s.plants.iter().filter_map(tree).collect();
        let mut cells = vec![Vec::new(); ACROSS * ACROSS];
        trees.iter().enumerate().for_each(|(i, t)| cells[cell(t.at.y) * ACROSS + cell(t.at.x)].push(i));
        let live = s.growth.is_some() && (trees.len() > 400 || s.state == "TX") && !model.critters.is_empty();
        Critters { trees, cells, stems, walls: s.walls.clone(), wet: s.level().map(|_| Wet::new(s)), things: crate::things(s), folk: if live { folk(&s.state) } else { &[] }, all: Vec::new(), luck: Luck(seed.wrapping_mul(2654435761) | 1), came: 0, wait: 0.0, cries: Vec::new(), quiet: [0.0; 10], dry: matches!(s.state.as_str(), "GA" | "MI" | "LA" | "TX") }
    }

    /// Where a place on the bark is, and which way the bark looks there.
    fn on(&self, b: Bark) -> (Vec3, Vec3) {
        let t = &self.trees[b.tree];
        let stem = &self.stems[t.kind];
        let z = b.high / t.size;
        let i = stem.windows(2).position(|w| z < w[1].0.z).unwrap_or(stem.len() - 2);
        let (a, c) = (stem[i], stem[i + 1]);
        let k = ((z - a.0.z) / (c.0.z - a.0.z)).clamp(0.0, 1.0);
        // On a slope the bark goes on below the middle of the tree's foot.
        let middle = Quat::from_rotation_z(t.angle) * a.0.lerp(c.0, k).with_z(z);
        let out = Vec2::from_angle(b.side).extend(0.0);
        (t.at + (middle + out * (a.1 + (c.1 - a.1) * k)) * t.size, out)
    }

    /// How high a place is on that side of a trunk where one gets on it from the ground.
    fn foot(&self, s: &Scene, tree: usize, side: f32) -> f32 {
        let t = &self.trees[tree];
        let p = self.on(Bark { tree, high: 0.0, side }).0;
        s.ground(p.x, p.y) - t.at.z + 2.0
    }

    /// How high the trunk goes that one can climb.
    fn top(&self, tree: usize) -> f32 {
        let t = &self.trees[tree];
        self.stems[t.kind].last().map_or(0.0, |l| l.0.z * t.size) * 0.86
    }

    /// Trees around a place.
    fn around(&self, p: Vec2, near: f32, far: f32) -> Vec<usize> {
        let d = |t: &Tree| t.at.truncate().distance_squared(p);
        let rows = cell(p.y - far)..=cell(p.y + far);
        let squares = rows.flat_map(|y| (cell(p.x - far)..=cell(p.x + far)).map(move |x| y * ACROSS + x));
        squares.flat_map(|c| &self.cells[c]).copied().filter(|&i| (near * near..far * far).contains(&d(&self.trees[i]))).collect()
    }

    fn nearest(&self, p: Vec2, far: f32, hunter: Vec2) -> Option<usize> {
        // Rather away from the hunter than past them.
        let cost = |i: &usize| {
            let q = self.trees[*i].at.truncate();
            q.distance(p) + if (q - p).dot(hunter - p) > 0.0 { 60.0 } else { 0.0 }
        };
        self.around(p, 0.0, far).into_iter().filter(|&i| self.trees[i].bare && self.dry_way(p, self.trees[i].at.truncate())).min_by(|a, b| cost(a).total_cmp(&cost(b)))
    }

    fn free(&self, p: Vec2) -> bool {
        (1000.0..64500.0).contains(&p.x) && (1000.0..64500.0).contains(&p.y) && self.walls.iter().all(|h| h.out(p) == p) && self.things.iter().all(|t| t.0.distance(p) > t.1 + 3.0) && self.wet.as_ref().is_none_or(|w| !w.at(p))
    }

    fn wet(&self, p: Vec2) -> bool {
        self.wet.as_ref().is_some_and(|w| w.at(p))
    }

    /// Whether one gets there without a swim.
    fn dry_way(&self, a: Vec2, b: Vec2) -> bool {
        self.wet.is_none() || (1..=12).all(|i| !self.wet(a.lerp(b, i as f32 / 12.0)))
    }

    /// The straight way to a place, or around the trunk that is in it.
    fn past(&self, near: &[usize], from: Vec2, to: Vec2, but: Option<usize>) -> Vec2 {
        let way = (to - from).normalize_or(Vec2::X);
        let trunks = near.iter().filter(|&&i| Some(i) != but).map(|&i| {
            let t = &self.trees[i];
            (t.at.truncate(), self.stems[t.kind][0].1 * t.size)
        });
        for (at, thick) in trunks.chain(self.things.iter().copied().filter(|t| t.0.distance_squared(from) < 4900.0)) {
            let (r, d) = (thick + 3.5, at - from);
            let along = d.dot(way);
            if along > 0.0 && along < r + 14.0 && along < from.distance(to) && (d - way * along).length() < r {
                let side = if way.perp_dot(d) > 0.0 { -1.0 } else { 1.0 };
                return (way + way.perp() * side * 1.1).normalize();
            }
        }
        way
    }

    /// Lets another one come where the hunter doesn't see it: behind a trunk, behind their back, or
    /// down from the crowns.
    fn come(&mut self, s: &Scene, hunter: Vec2, yaw: f32) {
        let sum: u32 = self.folk.iter().map(|f| f.2).sum();
        let mut pick = (self.luck.roll() * sum as f32) as u32;
        let Some(&(what, coat, _)) = self.folk.iter().find(|f| if pick < f.2 { true } else { pick -= f.2; false }) else { return };
        let size = FILES[what].2 * self.luck.between(0.92, 1.08);
        let mut one = One { number: 0, what, coat, size, at: Vec3::ZERO, turn: Quat::IDENTITY, doing: Doing::Rest(0.5), clip: 1, seconds: self.luck.roll(), from: Vec::new(), fade: 0.0, now: Vec::new(), scared: 0.0, hop: None };
        match what {
            SQUIRREL => {
                let mut near = self.around(hunter, NEAR, FAR);
                near.retain(|&i| self.trees[i].bare);
                if near.is_empty() {
                    return;
                }
                let tree = near[(self.luck.roll() * near.len() as f32) as usize % near.len()];
                let away = (self.trees[tree].at.truncate() - hunter).to_angle();
                let bark = Bark { tree, high: self.luck.between(12.0, 70.0).min(self.top(tree)), side: away + self.luck.between(-0.4, 0.4) };
                let (at, up) = self.on(bark);
                (one.at, one.turn, one.clip) = (at, stand(-Vec3::Z, up), CLING);
                one.doing = Doing::Hang(bark, self.luck.between(0.5, 5.0));
            }
            BIRD => {
                let p = hunter + Vec2::from_angle(yaw + self.luck.between(-1.5, 1.5)) * self.luck.between(NEAR, FAR * 0.7);
                if !self.free(p) {
                    return;
                }
                let from = p + Vec2::from_angle(self.luck.roll() * TAU) * 420.0;
                let high = |p: Vec2, z: f32| p.extend(s.ground(p.x, p.y) + z);
                // Often two or three of them together
                for k in 0..1 + (self.luck.roll() * 2.6) as usize {
                    let off = Vec2::from_angle(k as f32 * 2.4) * (k as f32 * 9.0);
                    let (a, b) = (high(from + off * 2.0, 190.0 + k as f32 * 14.0), high(p + off, 0.0));
                    let bird = One { number: 0, what, coat, size, at: a, turn: Quat::IDENTITY, doing: Doing::Fly(a, b, 0.0, false), clip: 0, seconds: self.luck.roll(), from: Vec::new(), fade: 0.0, now: Vec::new(), scared: 0.0, hop: None };
                    self.all.push(bird);
                }
                return;
            }
            _ => {
                let p = hunter + Vec2::from_angle(yaw + PI + self.luck.between(-1.6, 1.6)) * self.luck.between(NEAR, FAR * 0.8);
                if !self.free(p) {
                    return;
                }
                one.at = p.extend(s.ground(p.x, p.y));
                one.turn = Quat::from_rotation_z(self.luck.roll() * TAU);
            }
        }
        self.all.push(one);
    }

    /// Lets time pass. `speed` is how fast the hunter moves, in world units a second, and `yaw` which
    /// way they look.
    pub fn step(&mut self, s: &Scene, model: &Model, seconds: f32, hunter: Vec2, yaw: f32, speed: f32, crouched: bool) {
        if self.folk.is_empty() {
            return;
        }
        self.all.retain(|o| !matches!(o.doing, Doing::Gone) && o.at.truncate().distance(hunter) < LOST);
        self.quiet.iter_mut().for_each(|q| *q -= seconds);
        self.wait -= seconds;
        if self.wait < 0.0 && self.all.len() < MANY {
            self.come(s, hunter, yaw);
            for o in self.all.iter_mut().filter(|o| o.number == 0) {
                self.came += 1;
                o.number = self.came;
            }
            self.wait = if self.all.len() < MANY / 2 { 0.05 } else { self.luck.between(1.0, 5.0) };
        }
        // What walks is noticed from afar, what stands still hardly.
        let heed = if crouched { 0.45 } else { 0.7 } * (0.6 + (speed / 45.0).min(1.2) * 0.7);
        let mut all = std::mem::take(&mut self.all);
        for o in &mut all {
            let near = self.around(o.at.truncate(), 0.0, 70.0);
            let far = o.at.truncate().distance(hunter);
            if far < SHY[o.what] * heed && (o.scared <= 0.0 || matches!(o.doing, Doing::Rest(_))) {
                self.flee(o, s, hunter);
            }
            o.scared = (o.scared - seconds).max(0.0);
            // Birds call now and then while they feed. A squirrel on a trunk scolds whoever scared it.
            let often = match (o.what, o.doing) {
                (BIRD, Doing::Rest(_)) => 1.0 / 50.0,
                (SQUIRREL, Doing::Hang(..)) => if o.scared > 0.0 { 0.25 } else { 1.0 / 150.0 },
                _ => 0.0,
            };
            if self.luck.chance(often * seconds) {
                self.call(o);
            }
            match o.doing {
                Doing::Climb(..) if far < 400.0 => self.cry(Cry::Claws, o.at),
                Doing::Go(..) if self.dry && far < 400.0 => self.cry(Cry::Leaves, o.at),
                Doing::Rest(_) if self.dry && far < 300.0 && o.clip == DIG && o.what < RABBIT => self.cry(Cry::Leaves, o.at),
                _ => {}
            }
            self.live(o, s, seconds, hunter, &near);
            o.play(model, seconds);
        }
        self.all = all;
    }

    /// Something loud happened there: a shot. Everybody near it makes off.
    pub fn bang(&mut self, s: &Scene, at: Vec2) {
        let mut all = std::mem::take(&mut self.all);
        for o in all.iter_mut().filter(|o| o.at.truncate().distance(at) < 1000.0) {
            self.flee(o, s, at);
        }
        self.all = all;
    }

    /// Lets one be heard, unless that sound was heard a short while ago.
    fn cry(&mut self, what: Cry, at: Vec3) {
        let quiet = &mut self.quiet[what as usize];
        if *quiet <= 0.0 {
            *quiet = PAUSE[what as usize] * self.luck.between(0.7, 1.5);
            self.cries.push((what, at));
        }
    }

    /// The voice of one of them.
    fn call(&mut self, o: &One) {
        let what = match (o.what, o.coat) {
            (SQUIRREL, 2) => Cry::Chirr,
            (SQUIRREL, _) if self.luck.chance(0.5) => Cry::Scold,
            (SQUIRREL, _) => Cry::Bark,
            (CHIPMUNK, _) => Cry::Chips,
            (BIRD, 0) => Cry::Cardinal,
            (BIRD, 1) => Cry::Jay,
            (BIRD, _) => Cry::Steller,
            _ => return,
        };
        self.cry(what, o.at);
    }

    fn flee(&mut self, o: &mut One, s: &Scene, from: Vec2) {
        // Jays warn everybody, and cardinals only leave.
        if !matches!(o.doing, Doing::Fly(..) | Doing::Gone) && (o.what == CHIPMUNK || (o.what == BIRD && o.coat > 0 && self.luck.chance(0.5))) {
            self.call(o);
        }
        if o.what == BIRD && matches!(o.doing, Doing::Rest(_)) {
            self.cry(Cry::Wings, o.at);
        }
        o.scared = self.luck.between(6.0, 14.0);
        let p = o.at.truncate();
        let away = (p - from).normalize_or(Vec2::X);
        o.doing = match (o.what, o.doing) {
            (_, Doing::Fly(..) | Doing::Gone) => o.doing,
            (BIRD, _) => {
                let way = away.rotate(Vec2::from_angle(self.luck.between(-0.8, 0.8)));
                let to = p + way * 520.0;
                Doing::Fly(o.at, to.extend(s.ground(to.x, to.y) + self.luck.between(170.0, 260.0)), 0.0, true)
            }
            // Up, and around to the other side of the trunk
            (_, Doing::Hang(b, _) | Doing::Climb(b, _)) => {
                let side = (self.trees[b.tree].at.truncate() - from).to_angle();
                let to = Bark { high: (b.high + self.luck.between(35.0, 80.0)).min(self.top(b.tree)), side: toward(b.side, side), ..b };
                Doing::Climb(b, to)
            }
            (SQUIRREL, _) => match self.nearest(p, 420.0, from) {
                Some(t) => Doing::Go(self.trees[t].at.truncate(), Some(t)),
                None => Doing::Go(p + away * 300.0, None),
            },
            _ => Doing::Go(p + away.rotate(Vec2::from_angle(self.luck.between(-0.5, 0.5))) * if o.what == RABBIT { 620.0 } else { 260.0 }, None),
        };
        o.hop = None;
    }

    fn live(&mut self, o: &mut One, s: &Scene, seconds: f32, hunter: Vec2, near: &[usize]) {
        let ease = 1.0 - (-seconds * 11.0).exp();
        let calm = o.scared <= 0.0;
        match o.doing {
            Doing::Gone => {}
            Doing::Rest(left) => {
                if let Some((from, to)) = o.hop {
                    // It moves while its feet are off the ground.
                    let k = (o.seconds / (8.0 / 30.0)).min(1.0);
                    let p = from.lerp(to, k);
                    o.at = p.extend(s.ground(p.x, p.y));
                    if k >= 1.0 {
                        o.hop = None;
                        o.change(if self.luck.chance(0.6) { PECK } else { LOOK }, self.luck.roll() * 2.0);
                    }
                }
                let up = slope(s, o.at.truncate());
                o.turn = o.turn.slerp(stand(o.turn * Vec3::X, up), ease);
                o.doing = Doing::Rest(left - seconds);
                if left > 0.0 || o.hop.is_some() {
                    return;
                }
                let p = o.at.truncate();
                if o.what == BIRD {
                    if self.luck.chance(0.06) {
                        self.flee(o, s, hunter);
                        return;
                    }
                    let to = p + Vec2::from_angle(self.luck.roll() * TAU) * self.luck.between(3.0, 7.0);
                    let to = if self.wet(to) { p } else { to };
                    o.turn = stand((to - p).extend(0.0), up);
                    (o.hop, o.doing) = (Some((p, to)), Doing::Rest(self.luck.between(0.5, 3.5)));
                    o.change(HOP, 0.0);
                    return;
                }
                // On to the next spot, or for squirrels to a tree
                let tree = if o.what == SQUIRREL && self.luck.chance(0.35) { self.nearest(p, 500.0, hunter) } else { None };
                let far = self.luck.between(14.0, if o.what == RABBIT { 60.0 } else { 110.0 });
                // Nobody goes straight at the hunter.
                let mut to = p + Vec2::from_angle(self.luck.roll() * TAU) * far;
                if to.distance(hunter) < SHY[o.what] {
                    to = p + (p - hunter).normalize_or(Vec2::X) * far;
                }
                o.doing = match tree {
                    Some(t) => Doing::Go(self.trees[t].at.truncate(), Some(t)),
                    None if self.free(to) => Doing::Go(to, None),
                    None => Doing::Rest(1.0),
                };
            }
            Doing::Go(to, tree) => {
                let p = o.at.truncate();
                let fast = if !calm { FLEE[o.what] } else if o.what == RABBIT { PACE[RABBIT] * 0.55 } else { PACE[o.what] };
                let mut way = self.past(near, p, to, tree);
                if !calm && o.what == RABBIT {
                    // It doubles back and forth.
                    way = way.rotate(Vec2::from_angle((o.seconds * 0.9 + o.size * 9.0).sin() * 0.6));
                }
                if self.wet(p + way * 9.0) && !self.wet(p) {
                    // Along the shore, or no farther.
                    let turn = [0.5f32, -0.5, 1.0, -1.0, 1.6, -1.6, 2.3, -2.3, 3.1].into_iter().map(|a| way.rotate(Vec2::from_angle(a))).find(|w| !self.wet(p + *w * 9.0) && !self.wet(p + *w * 22.0));
                    match turn {
                        Some(turn) if !calm && tree.is_none() => {
                            way = turn;
                            o.doing = Doing::Go(p + turn * 120.0, None);
                        }
                        _ => {
                            o.change(if o.what == RABBIT { LISTEN } else { WATCH }, 0.0);
                            o.doing = Doing::Rest(1.0);
                            return;
                        }
                    }
                }
                let left = p.distance(to);
                let next = p + way * (fast * seconds).min(left);
                let next = self.walls.iter().fold(next, |p, h| h.out(p));
                o.show(RUN);
                // Down from the trunk it takes a moment.
                let above = (o.at.z - s.ground(p.x, p.y)) * (-seconds * 18.0).exp();
                o.at = next.extend(s.ground(next.x, next.y) + above);
                o.turn = o.turn.slerp(stand(way.extend(0.0), slope(s, next)), ease);
                let room = tree.map_or(2.0, |t| self.stems[self.trees[t].kind][0].1 * self.trees[t].size + 1.5);
                if left > room + 0.5 && p.distance(next) > fast * seconds * 0.2 {
                    return;
                }
                match tree {
                    Some(tree) => {
                        let side = (p - to).to_angle();
                        let from = Bark { tree, high: self.foot(s, tree, side), side };
                        let turn = if calm { side + self.luck.between(-2.5, 2.5) } else { toward(side, (to - hunter).to_angle()) };
                        let up = if calm { self.luck.between(12.0, 60.0) } else { self.luck.between(45.0, 110.0) };
                        o.doing = Doing::Climb(from, Bark { tree, high: up.min(self.top(tree)), side: turn });
                    }
                    None => {
                        o.change(if o.what == RABBIT { if calm && self.luck.chance(0.7) { FEED } else { LISTEN } } else if !calm { WATCH } else { [NIBBLE, DIG, DIG, WATCH][(self.luck.roll() * 4.0) as usize % 4] }, 0.0);
                        o.doing = Doing::Rest(if o.what == RABBIT { self.luck.between(4.0, 12.0) } else { self.luck.between(1.2, 6.0) });
                    }
                }
            }
            Doing::Hang(b, left) => {
                o.show(CLING);
                let (at, up) = self.on(b);
                o.at = o.at.lerp(at, ease);
                o.turn = o.turn.slerp(stand(o.turn * Vec3::X, up), ease);
                o.doing = Doing::Hang(b, left - seconds);
                if left > 0.0 || !calm {
                    return;
                }
                let side = b.side + self.luck.between(-1.8, 1.8);
                let foot = self.foot(s, b.tree, side);
                let high = if self.luck.chance(0.45) { foot } else { foot + self.luck.between(6.0, 73.0) };
                o.doing = Doing::Climb(b, Bark { high: high.min(self.top(b.tree)), side, ..b });
            }
            Doing::Climb(b, to) => {
                let r = self.stems[self.trees[b.tree].kind][0].1 * self.trees[b.tree].size;
                let way = Vec2::new((to.side - b.side) * r, to.high - b.high);
                let left = way.length();
                let fast = if calm { 30.0 } else { 62.0 } * seconds;
                o.show(CLIMB);
                let k = (fast / left.max(0.01)).min(1.0);
                let now = Bark { high: b.high + (to.high - b.high) * k, side: b.side + (to.side - b.side) * k, ..b };
                let (at, up) = self.on(now);
                let across = Vec2::from_angle(now.side).perp().extend(0.0);
                o.at = o.at.lerp(at, 1.0 - (-seconds * 14.0).exp());
                o.turn = o.turn.slerp(stand(across * way.x + Vec3::Z * way.y, up), ease);
                if left > fast {
                    o.doing = Doing::Climb(now, to);
                } else if to.high < self.foot(s, to.tree, to.side) + 1.0 && calm {
                    // Down again, and away from the trunk
                    let p = o.at.truncate() + Vec2::from_angle(to.side) * self.luck.between(15.0, 70.0);
                    o.doing = Doing::Go(p, None);
                } else {
                    o.doing = Doing::Hang(to, self.luck.between(1.0, 7.0));
                }
            }
            Doing::Fly(from, to, gone, away) => {
                let long = from.distance(to).max(1.0);
                // It slows down where it lands.
                let fast = 120.0 * if away { (0.35 + gone / 60.0).min(1.0) } else { ((long - gone) / 70.0).clamp(0.22, 1.0) };
                let gone = gone + fast * seconds;
                let k = (gone / long).min(1.0);
                // Up steeply and then level, or the same the other way around
                let rise = if away { 1.0 - (1.0 - k).powf(1.8) } else { k.powf(0.75) };
                let dip = (gone * 0.045).sin() * 5.0 * (k * (1.0 - k) * 4.0).min(1.0);
                let p = from.truncate().lerp(to.truncate(), k);
                let at = p.extend(from.z + (to.z - from.z) * rise + dip);
                let way = at - o.at;
                if way.length() > 0.001 {
                    o.turn = o.turn.slerp(stand(way.with_z(way.z * 0.45), Vec3::Z), ease);
                }
                o.at = at;
                o.doing = Doing::Fly(from, to, gone, away);
                if k >= 1.0 {
                    o.doing = if away { Doing::Gone } else { Doing::Rest(self.luck.between(0.5, 2.0)) };
                    if !away {
                        (o.now, o.from) = (Vec::new(), Vec::new());
                        o.change(LOOK, 0.0);
                    }
                }
            }
        }
    }

    /// Those that are near enough to be seen.
    pub fn drawn(&self, model: &Model) -> Vec<Drawn> {
        self.all.iter().filter(|o| !o.now.is_empty()).map(|o| o.drawn(model)).collect()
    }

    /// What each of them does and where, and its number, for tests and pictures.
    pub fn list(&self) -> Vec<(&'static str, &'static str, Vec3, u32)> {
        let doing = |o: &One| match o.doing {
            Doing::Rest(_) => "rests",
            Doing::Go(..) => "runs",
            Doing::Hang(..) => "hangs",
            Doing::Climb(..) => "climbs",
            Doing::Fly(..) => "flies",
            Doing::Gone => "is gone",
        };
        self.all.iter().map(|o| (FILES[o.what].0, doing(o), o.at, o.number)).collect()
    }
}

/// The same direction as `to`, but at most half a turn from `from`.
fn toward(from: f32, to: f32) -> f32 {
    let d = to - from;
    from + d.sin().atan2(d.cos())
}

/// Away from the ground.
fn slope(s: &Scene, p: Vec2) -> Vec3 {
    let g = |x: f32, y: f32| s.ground(p.x + x, p.y + y);
    Vec3::new(g(-5.0, 0.0) - g(5.0, 0.0), g(0.0, -5.0) - g(0.0, 5.0), 10.0).normalize()
}

impl One {
    fn shape(&self) -> usize {
        if matches!(self.doing, Doing::Fly(..)) { FLYING } else { self.what }
    }

    fn change(&mut self, clip: usize, seconds: f32) {
        (self.from, self.fade, self.clip, self.seconds) = (self.now.clone(), 1.0, clip, seconds);
    }

    fn show(&mut self, clip: usize) {
        if self.clip != clip {
            self.change(clip, 0.0);
        }
    }

    fn play(&mut self, model: &Model, seconds: f32) {
        let shape = &model.critters[self.shape()];
        let clip = if self.shape() == FLYING { 0 } else { self.clip };
        let rate = match self.doing {
            Doing::Go(..) if self.scared > 0.0 => FLEE[self.what] / PACE[self.what] * 0.8,
            Doing::Go(..) if self.what == RABBIT => 0.62,
            Doing::Climb(..) if self.scared > 0.0 => 1.5,
            _ => 1.0,
        };
        self.seconds += seconds * rate;
        self.fade = (self.fade - seconds / 0.14).max(0.0);
        let part = 1.0 - self.fade * self.fade * (3.0 - 2.0 * self.fade);
        let pose = shape.rig.pose(clip, self.seconds % length(&shape.rig, clip));
        self.now = if self.fade > 0.0 && self.from.len() == pose.len() { self.from.iter().zip(pose).map(|(a, b)| a.mix(b, part)).collect() } else { pose };
    }

    fn drawn(&self, model: &Model) -> Drawn {
        let shape = &model.critters[self.shape()];
        // Their feet are in the needles and the snow, not on top of them.
        let on = matches!(self.doing, Doing::Rest(_) | Doing::Go(..));
        let place = Mat4::from_scale_rotation_translation(Vec3::splat(self.size), self.turn, self.at - if on { Vec3::Z * 0.06 } else { Vec3::ZERO });
        Drawn { kind: shape.kind, coat: shape.coats[self.coat], bump: model.bumps.len() - 1, at: self.at, bones: shape.rig.bend(&self.now, place) }
    }
}

/// Moments of a movement next to each other, for pictures.
pub fn film(model: &Model, s: &Scene, [which, coat, clip, count]: [usize; 4], middle: Vec2, yaw: f32) -> Vec<Drawn> {
    let Some(shape) = model.critters.get(which) else { return Vec::new() };
    let size = FILES[which].2;
    let one = |i: usize| {
        let p = middle + Vec2::from_angle(yaw) * (i as f32 - (count - 1) as f32 / 2.0) * size * 1.9;
        // Above the grass, which would hide them.
        let mut place = ground_place(s, p, yaw, size, 0.0);
        place.w_axis.z = s.ground(middle.x, middle.y) + 40.0;
        let pose = shape.rig.pose(clip, shape.rig.length(clip) * i as f32 / count as f32);
        Drawn { kind: shape.kind, coat: shape.coats[coat], bump: model.bumps.len() - 1, at: place.w_axis.truncate(), bones: shape.rig.bend(&pose, place) }
    };
    (0..count).map(one).collect()
}
