//! Deer: they live by the rules of `dh2-game`, and look like the model that tools/deer-model makes.

use crate::rooms::House;
use crate::scene::{Any, Scene};
use dh2_formats::pack;
use dh2_formats::export::Game;
use dh2_formats::map::Map;
use dh2_game::deer::{Deer, Season, State, Time};
use crate::gait::{Feet, Rest, Steps, Use, follow, joints};
use dh2_game::gait::{self, Clips};
use dh2_game::pictures;
use dh2_game::spawn::Licence;
use dh2_game::trace::Ground;
use crate::tracks::{Kind as Foot, Print};
use crate::wild;
use dh2_game::vector::V;
use dh2_game::wild::{Kind, Sign};
use dh2_game::wind::Wind;
use dh2_game::world::{Event, Source, Stride, World};
use dh2_game::Rand;
use glam::{Mat4, Quat, Vec2, Vec3};
use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;

/// Width and height of the coats.
pub const COAT: usize = 1024;
pub const BONES: usize = 34;
/// Bytes of one corner of the model.
pub const CORNER: usize = 40;
/// World units in one of the game logic's.
const UNIT: f32 = 8.0;
/// How long the game logic's steps are here.
const STEP_MS: i32 = 50;

/// How often each coat turns up, as in the Deer Hunter 1 pack, and which have a doe's version.
const COATS: [(&str, u32); 8] = [("brown", 40), ("gray", 22), ("red", 22), ("piebald", 6), ("piebald_heavy", 3), ("leucistic", 3), ("melanistic", 2), ("albino", 2)];
/// The kinds in deer.bin, and the size of each: a doe, bucks with 4, 6, 8 and so on to 18
/// points, and the rare one with 18 (tools/deer-model/racks.py).
pub(crate) const KINDS: [f32; 10] = [0.87, 0.90, 0.92, 0.95, 0.97, 0.99, 1.0, 1.02, 1.03, 1.04];
/// Which of the five kinds of an older deer.bin come nearest.
const OLDER: [usize; 10] = [0, 1, 1, 2, 2, 3, 3, 4, 4, 4];
/// Does and the youngest bucks: where the model's antlers grow they have hair.
const BARE: usize = 2;

/// How a deer looks: its antlers have the points that it is counted and scored for.
fn kind(d: &Deer) -> usize {
    match d.points {
        _ if !d.male => 0,
        // As the game marks the one in four that scores higher (`calls::score`).
        18.. if d.antlers == 15 => 9,
        p => (p / 2 - 1).clamp(1, 8) as usize,
    }
}

/// The clips in deer.bin.
const IDLE: usize = 0;
const WALK: usize = 1;
const FEED: usize = 2;
const RUN: usize = 3;
const FALL: usize = 4;
const SCRAPE: usize = 5;
const SHIFT: usize = 6;
const LOOK: usize = 7;
const JUMP: usize = 8;
/// The feeding clip lowers the head, eats, and lifts it again: this part repeats, in seconds.
const EATING: [f32; 2] = [1.0, 3.0];
/// The falling clip was made for a wolf, which bows and rears up first. A deer that is shot
/// gives way at once: from here on, in seconds.
const GIVES_WAY: f32 = 0.57;
/// The clip leaves the wolf this far above the ground, in parts of its size.
const SETTLES: f32 = 0.1;
/// How long the game has to show another movement before it counts. Between walking and running
/// it stands for a tenth of a second.
const LASTS: f32 = 0.13;
/// When in the run a leap can start, in seconds.
const LEAPS: f32 = 0.33;

/// The bone that carries the ribs, and the middle of the heart and lungs in the model.
const CHEST: usize = 4;
const HEART: Vec3 = Vec3::new(0.0, 0.045, 0.41);

#[derive(Clone, Copy)]
pub struct Joint {
    pub(crate) at: Vec3,
    pub(crate) turn: Quat,
    pub(crate) size: Vec3,
}

impl Joint {
    pub(crate) fn mix(self, to: Joint, part: f32) -> Joint {
        Joint { at: self.at.lerp(to.at, part), turn: self.turn.slerp(to.turn, part), size: self.size.lerp(to.size, part) }
    }
}

/// The bones of an animal and their movements.
#[derive(Default)]
pub struct Rig {
    pub(crate) parents: Vec<i32>,
    unbend: Vec<Mat4>,
    /// 30 frames a second, each with all bones.
    pub(crate) clips: Vec<Vec<Joint>>,
}

pub struct Model {
    rig: Rig,
    /// When the feet of the walk, the run and the leap stand.
    steps: [Steps; 3],
    /// The other animals, after the deer in `kinds` and `coats`: see [`crate::wild`].
    pub small: Vec<Rig>,
    /// The first of their coats.
    pub small_coats: usize,
    /// See [`crate::critters`].
    pub critters: Vec<crate::critters::Shape>,
    /// The fox's paws: the bone, whether it is a left one, and when in its gallop it comes down.
    pub paws: Vec<(usize, bool, f32)>,
    /// All kinds after each other, as the graphics card gets them.
    pub corners: Vec<u8>,
    pub kinds: Vec<Range<u32>>,
    /// Bucks' coats, then does'.
    pub coats: Vec<Vec<u8>>,
    /// With and without the roots of the antlers.
    pub bumps: Vec<Vec<u8>>,
}

struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Any<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).ok_or("it is cut off")?;
        self.0 = b;
        Ok(a)
    }
    fn word(&mut self) -> Any<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn floats<const N: usize>(&mut self) -> Any<[f32; N]> {
        let b = self.take(4 * N)?;
        Ok(std::array::from_fn(|i| f32::from_le_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]])))
    }
}

pub(crate) fn picture(path: &Path) -> Any<Vec<u8>> {
    pack::file(path, |data| -> Any<Vec<u8>> {
        let mut r = png::Decoder::new(std::io::Cursor::new(data)).read_info()?;
        // Before room is made for it.
        let i = r.info();
        if (i.width as usize, i.height as usize, i.color_type, i.bit_depth) != (COAT, COAT, png::ColorType::Rgb, png::BitDepth::Eight) {
            return Err("it isn't a 1024 x 1024 picture without transparency".into());
        }
        let mut data = vec![0; r.output_buffer_size()];
        r.next_frame(&mut data)?;
        Ok(data.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect())
    })
}

impl Model {
    pub fn load(dir: &Path) -> Any<Model> {
        let mut m = Model { rig: Rig::default(), steps: Default::default(), small: vec![], small_coats: 0, critters: vec![], paws: vec![], corners: vec![], kinds: vec![], coats: vec![], bumps: vec![] };
        m.rig = pack::file(&dir.join("deer.bin"), |d| m.read(d))?;
        if m.kinds.len() == 5 {
            m.kinds = OLDER.map(|k| m.kinds[k].clone()).to_vec();
        }
        if (m.rig.parents.len(), m.kinds.len(), m.rig.clips.len()) != (BONES, KINDS.len(), JUMP + 1) {
            return Err("The files in the folder \"deer\" are from another version of the game".into());
        }
        m.steps = [WALK, RUN, JUMP].map(|c| Steps::of(&m.rig, c));
        for doe in ["", "_doe"] {
            for (coat, _) in COATS {
                m.coats.push(picture(&dir.join(format!("{coat}{doe}.png")))?);
            }
            m.bumps.push(picture(&dir.join(format!("normal{doe}.png")))?);
        }
        Ok(m)
    }

    /// Adds the shapes of an animal, and returns its bones.
    pub(crate) fn read(&mut self, data: &[u8]) -> Any<Rig> {
        let mut r = Bytes(data);
        if r.take(4)? != b"DEER" || r.word()? != 1 {
            return Err("it isn't an animal".into());
        }
        let (bones, kinds, clips) = (r.word()? as usize, r.word()? as usize, r.word()? as usize);
        if bones > BONES {
            return Err("an animal has too many bones".into());
        }
        let mut rig = Rig::default();
        for i in 0..bones {
            let p = r.word()? as i32;
            if p >= i as i32 {
                return Err("it has a bone before its parent".into());
            }
            rig.parents.push(p);
            rig.unbend.push(Mat4::from_cols_array(&r.floats()?));
        }
        for _ in 0..kinds {
            let (n, start) = (r.word()?, (self.corners.len() / CORNER) as u32);
            self.corners.extend(r.take(n as usize * CORNER)?);
            self.kinds.push(start..start + n);
        }
        for _ in 0..clips {
            let n = r.word()? as usize;
            if n < 2 {
                return Err("it has an empty clip".into());
            }
            let mut c = Vec::new();
            for _ in 0..n * bones {
                let [x, y, z, a, b, d, w, i, j, k] = r.floats()?;
                c.push(Joint { at: Vec3::new(x, y, z), turn: Quat::from_xyzw(a, b, d, w).normalize(), size: Vec3::new(i, j, k) });
            }
            rig.clips.push(c);
        }
        Ok(rig)
    }

    /// How long a clip is, in seconds.
    pub fn length(&self, clip: usize) -> f32 {
        self.rig.length(clip)
    }

    /// The middle of the heart and lungs, and how far they reach from it.
    fn heart(&self, bones: &[Mat4]) -> (Vec3, f32) {
        let chest = &bones[CHEST];
        (chest.transform_point3(HEART), chest.x_axis.truncate().length() * 0.085)
    }
}

impl Rig {
    pub(crate) fn length(&self, clip: usize) -> f32 {
        (self.clips[clip].len() / self.parents.len() - 1) as f32 / 30.0
    }

    pub(crate) fn pose(&self, clip: usize, seconds: f32) -> Vec<Joint> {
        let c = &self.clips[clip];
        let bones = self.parents.len();
        let last = c.len() / bones - 1;
        let f = (seconds * 30.0).clamp(0.0, last as f32);
        let i = (f as usize).min(last - 1);
        (0..bones).map(|b| c[i * bones + b].mix(c[(i + 1) * bones + b], f - i as f32)).collect()
    }

    /// Where a joint is, of a pose that was bent.
    pub(crate) fn joint(&self, bones: &[Mat4], b: usize) -> Vec3 {
        bones[b].transform_point3(self.unbend[b].inverse().w_axis.truncate())
    }

    /// Where each bone takes the corners that hang on it.
    pub(crate) fn bend(&self, pose: &[Joint], place: Mat4) -> Vec<Mat4> {
        self.unbent(&joints(self, pose, place))
    }

    fn unbent(&self, joints: &[Mat4]) -> Vec<Mat4> {
        joints.iter().zip(&self.unbend).map(|(a, b)| *a * *b).collect()
    }
}

/// One deer to draw.
#[derive(Clone)]
pub struct Drawn {
    pub kind: usize,
    pub coat: usize,
    pub bump: usize,
    pub at: Vec3,
    pub bones: Vec<Mat4>,
}

struct Body {
    kind: usize,
    coat: usize,
    clip: usize,
    seconds: f32,
    /// What is left of the movement before.
    rest: Rest,
    now: Vec<Joint>,
    last: Vec<Joint>,
    last_dt: f32,
    feet: Feet,
    before: Vec2,
    /// Where it is shown, how fast it goes there, and which way it looks.
    at: Vec2,
    speed: Vec2,
    yaw: f32,
    /// How long the game has shown something else than `clip`.
    waits: f32,
    /// How badly it was hit lately.
    hurt: f64,
    /// Bounds until it jumps, and a number that changes with every clip.
    bounds: u32,
    luck: u32,
}

/// What the deer can notice of the hunter.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Presence {
    /// How fast they move, in world units a second.
    pub speed: f32,
    pub crouched: bool,
    /// How much less than usual is seen and heard, from 0 to 1.
    pub hidden: f64,
    pub quiet: f64,
}

pub struct Herd {
    pub world: World,
    /// What happened in the last [`Herd::step`].
    pub events: Vec<Event>,
    bodies: Vec<Body>,
    wild: Vec<wild::Body>,
    /// New footprints of foxes and Bigfoot, for whoever draws the ground.
    pub prints: Vec<Print>,
    bigfoot: Vec<Print>,
    player: Vec2,
    stride: Stride,
    left_ms: f32,
    houses: Vec<House>,
    trunks: Trunks,
    /// For how many milliseconds each deer has wanted to go on and could not. Below 0 it may walk
    /// through trunks for so long: one can be wedged between them.
    wedged: Vec<i32>,
}

/// The trunks by the part of the map they are in: where they stand, and how thick they are.
#[derive(Default)]
pub struct Trunks(HashMap<(i32, i32), Vec<(Vec2, f32)>>);

/// How wide the parts are. No deer looks farther ahead, to the side or on.
const PART: f32 = 128.0;
/// How far a deer keeps from a trunk with its middle, and how far it means to.
const WIDE: f32 = 6.0;
const ROOMY: f32 = 8.0;

impl Trunks {
    pub fn new(all: impl Iterator<Item = (Vec2, f32)>) -> Trunks {
        let mut parts: HashMap<_, Vec<_>> = HashMap::new();
        all.for_each(|t| parts.entry(Trunks::part(t.0)).or_default().push(t));
        Trunks(parts)
    }

    fn part(p: Vec2) -> (i32, i32) {
        ((p.x / PART).floor() as i32, (p.y / PART).floor() as i32)
    }

    fn near(&self, p: Vec2) -> impl Iterator<Item = &(Vec2, f32)> {
        let (x, y) = Trunks::part(p);
        (-1..2).flat_map(move |a| (-1..2).map(move |b| (x + a, y + b))).filter_map(|k| self.0.get(&k)).flatten()
    }

    /// Where to go instead when a trunk is in the way: as little off the way as there is room for,
    /// and rather on as it goes than back and forth.
    fn around(&self, from: Vec2, to: Vec2, facing: Vec2) -> Option<Vec2> {
        let far = from.distance(to).min(PART * 0.75);
        let near: Vec<_> = self.near(from).filter(|t| t.0.distance(from) < far + t.1 + ROOMY).collect();
        // How far one gets that way.
        let free = |way: Vec2, far: f32| {
            let met = near.iter().filter_map(|t| {
                let (d, room) = (t.0 - from, t.1 + ROOMY);
                let (along, aside) = (d.dot(way), way.perp_dot(d).abs());
                // Who is too close to one already may still go off to its side.
                let blocks = along > 0.0 && aside < room && (d.length() > room || along > d.length() * 0.35);
                blocks.then(|| (along - (room * room - aside * aside).sqrt()).max(0.0))
            });
            met.fold(far, f32::min)
        };
        let way = (to - from).normalize_or(Vec2::X);
        if free(way, far) >= far {
            return None;
        }
        let ways = (-12..=12).map(|i| Vec2::from_angle(i as f32 * 0.2).rotate(way));
        let cost = |w: &Vec2| w.angle_to(way).abs() + 0.5 * w.angle_to(facing).abs() + 4.0 * (1.0 - free(*w, 48.0) / 48.0);
        let best = ways.map(|w| (cost(&w), w)).min_by(|a, b| a.0.total_cmp(&b.0))?.1;
        Some(from + best * 48.0)
    }

    fn out(&self, p: Vec2) -> Vec2 {
        self.beside(p, WIDE)
    }

    /// Moves somebody who walked into a trunk to its edge. `wide` is half as wide as they are.
    pub fn beside(&self, p: Vec2, wide: f32) -> Vec2 {
        self.near(p).fold(p, |p, t| {
            let (d, room) = (p - t.0, t.1 + wide);
            if d.length_squared() < room * room { t.0 + d.normalize_or(Vec2::X) * room } else { p }
        })
    }
}

pub(crate) fn flat(p: [f64; 3]) -> Vec2 {
    Vec2::new(p[0] as f32, p[2] as f32) * UNIT
}

impl Body {
    /// Goes on by `seconds`; `left` is how far the game is between its last step and the next.
    fn step(&mut self, model: &Model, d: &Deer, left: f32, seconds: f32, ground: impl Fn(f32, f32) -> f32) {
        let b = self;
        let to = b.before.lerp(flat(d.position), left);
        if b.at.distance(to) > 80.0 {
            // Somebody put it elsewhere.
            (b.at, b.speed, b.feet) = (to, Vec2::ZERO, Feet::default());
        }
        follow(&mut b.at, &mut b.speed, to, 12.0, seconds);
        let pace = flat(d.step).length() * 1000.0 / STEP_MS as f32;
        let clip = match d.clip {
            // The game first lets it end its step.
            _ if !d.alive() => FALL,
            gait::FALL => FALL,
            // A buck before another one paws the ground.
            gait::STAND if d.state == State::ChallengeBuck && d.sub == 3 => SCRAPE,
            gait::RUN => RUN,
            gait::TROT if pace > 30.0 => RUN,
            gait::WALK | gait::STEP | gait::TROT => WALK,
            gait::FEED | 5 | gait::HEAD_DOWN if d.state == State::Scrape => SCRAPE,
            gait::FEED | 5 | gait::HEAD_DOWN => FEED,
            _ if d.state == State::Scrape && d.sub != 2 => SCRAPE,
            gait::STAND => IDLE,
            _ => SHIFT,
        };
        // What it is doing already may be another clip for the same.
        let same = clip == b.clip || matches!((clip, b.clip), (RUN, JUMP) | (IDLE, SHIFT | LOOK));
        b.waits = if same { 0.0 } else { b.waits + seconds };
        let size = size(d.scale, b.kind);
        let pace = b.speed.length() / size;
        if !same && (b.waits > LASTS || clip == FALL || clip == RUN) {
            b.waits = 0.0;
            let from = match clip {
                FEED => EATING[0] * 0.6,
                FALL => GIVES_WAY,
                _ => 0.0,
            };
            let quick = match clip {
                RUN => 11.0,
                FALL => 8.0,
                _ if b.clip == RUN || b.clip == JUMP => 9.0,
                _ => 7.0,
            };
            b.change(model, clip, from, quick);
        }
        let length = model.rig.length(b.clip);
        b.seconds += seconds * match b.clip {
            // Feet stay where they are put.
            WALK => (pace / model.steps[0].pace).clamp(0.3, 2.5),
            RUN => (pace / model.steps[1].pace).clamp(0.75, 1.6),
            FALL => 0.6,
            _ => 1.0,
        };
        match b.clip {
            // It leaps when its hind legs are under it, as in the leap's first picture.
            RUN if b.bounds == 0 && (LEAPS..LEAPS + 0.1).contains(&b.seconds) => b.change(model, JUMP, 0.0, 14.0),
            FALL => b.seconds = b.seconds.min(length),
            RUN | JUMP | IDLE | SHIFT | LOOK if b.seconds >= length => {
                b.luck = b.luck.wrapping_mul(1103515245).wrapping_add(12345) & 0x7fff_ffff;
                let luck = b.luck >> 16;
                b.bounds = b.bounds.saturating_sub(1);
                let over = b.seconds - length;
                match b.clip {
                    RUN => b.seconds = over,
                    JUMP => {
                        // It lands with its legs gathered, and goes on from there.
                        b.change(model, RUN, 0.22, 11.0);
                        b.bounds = 4 + luck % 6;
                    }
                    clip => {
                        let next = [IDLE, IDLE, SHIFT, LOOK][luck as usize % 4];
                        if next == clip { b.seconds = over } else { b.change(model, next, over, 6.0) }
                    }
                }
            }
            FEED if b.seconds > EATING[1] => b.seconds = EATING[0],
            _ => b.seconds %= length,
        }
        let hurt = d.cry.map_or(0.0, |c| c.1);
        if hurt > b.hurt && d.alive() {
            // It cringes.
            b.change(model, b.clip, b.seconds, 9.0);
            b.rest.jolt(1.1, 2.5);
        }
        b.hurt = hurt;
        let mut pose = model.rig.pose(b.clip, b.seconds);
        if b.clip == FALL {
            pose[0].at.z -= SETTLES * ((b.seconds - GIVES_WAY) / 0.25).clamp(0.0, 1.0);
        }
        let mut new = b.rest.add(seconds, pose);
        if b.clip == FALL {
            // Its chest and head don't go into the ground.
            let g = joints(&model.rig, &new, Mat4::IDENTITY);
            let deep = [(4, 0.15), (8, 0.1)].map(|(i, least)| least - g[i].w_axis.z);
            new[0].at.z += deep[0].max(deep[1]).max(0.0);
        }
        if seconds > 0.0 {
            b.last = std::mem::replace(&mut b.now, new);
            b.last_dt = seconds;
        }
        let turn = (d.facing[2] as f32).atan2(d.facing[0] as f32) - b.yaw;
        let turn = turn.sin().atan2(turn.cos());
        b.yaw += turn * (1.0 - (-seconds * 5.0).exp());
        let what = match b.clip {
            WALK => Use::Steps(&model.steps[0], b.seconds),
            RUN => Use::Steps(&model.steps[1], b.seconds),
            JUMP => Use::Steps(&model.steps[2], b.seconds),
            FALL => Use::None,
            _ => Use::Stand,
        };
        b.feet.step(&model.rig, &b.now, place_on(ground, b.at, b.yaw, size, 0.4), size, what, seconds);
    }

    /// Another clip, from this moment of it.
    fn change(&mut self, model: &Model, clip: usize, from: f32, quick: f32) {
        // How fast the new one moves counts too, but a fall starts from rest.
        let pose = |t: f32| model.rig.pose(clip, t);
        let next = if clip == FALL { from } else { from + self.last_dt };
        self.rest.start(&self.last, &self.now, &pose(from), &pose(next), self.last_dt, quick);
        (self.clip, self.seconds) = (clip, from);
    }
}

/// The living that go on the ground: a number for each, which way they look, where they are and where they want to go.
fn walkers(w: &mut World) -> impl Iterator<Item = (usize, Vec2, &mut V, &mut V)> {
    let many = w.deer.len();
    let deer = w.deer.iter_mut().enumerate().filter(|d| d.1.alive()).map(|(i, d)| (i, flat(d.facing), &mut d.position, &mut d.target));
    deer.chain(w.wild.iter_mut().enumerate().filter(|a| a.1.kind != Kind::Crow).map(move |(i, a)| (many + i, flat(a.facing), &mut a.position, &mut a.target)))
}

impl Herd {
    /// The deer of a map, as many and where the game would put them.
    #[allow(clippy::too_many_arguments)]
    pub fn new(model: &Model, game: &mut Game, dir: &Path, map: &Map, player: Vec2, seed: u32, season: Season, time: Time) -> Any<Herd> {
        let species = pack::species(dir, "Whitetail Deer")?;
        let counts = pictures::counts(game, pictures::BUCK)?;
        let at = [(player.x / UNIT) as f64, 0.0, (player.y / UNIT) as f64];
        let mut world = World::new(Rand(seed), vec![Source::hunter(at)], Clips::new(counts, species.run), &species);
        (world.season, world.time) = (season, time);
        world.ground = Some(Ground::new(map));
        let much = |name: &str| map.property(name).and_then(|d| d.trim().parse().ok()).unwrap_or(1.0);
        let (others, clips) = if model.small.is_empty() { (vec![], None) } else { wild::others(game, dir, much)? };
        world.wild_clips = clips.unwrap_or(world.wild_clips);
        let bigfoot = !model.small.is_empty() && map.property("DH2-StateName").is_some_and(|s| s.starts_with('W'));
        world.populate_all(&species, much("DH2-DeerDensity"), Licence { bucks: true, does: true }, &others, bigfoot);
        world.wind = Wind::new(&mut world.rand);
        let sum: u32 = COATS.iter().map(|c| c.1).sum();
        let bodies = world.deer.iter().enumerate().map(|(i, d)| {
            let kind = kind(d);
            let mut luck = (i as u32 + 1).wrapping_mul(2654435761).wrapping_add(seed.wrapping_mul(40503)) >> 8;
            luck %= sum;
            let coat = COATS.iter().position(|c| luck.checked_sub(c.1).map(|l| luck = l).is_none()).unwrap_or(0);
            let coat = coat + if kind < BARE { COATS.len() } else { 0 };
            let now = model.rig.pose(IDLE, 0.0);
            let yaw = (d.facing[2] as f32).atan2(d.facing[0] as f32);
            let at = flat(d.position);
            Body { kind, coat, clip: IDLE, seconds: i as f32 * 0.7 % 2.6, rest: Rest::default(), last: now.clone(), now, last_dt: 0.02, feet: Feet::default(), before: at, at, speed: Vec2::ZERO, yaw, waits: 0.0, hurt: 0.0, bounds: 1 + luck % 4, luck }
        });
        let bodies: Vec<_> = bodies.collect();
        let wild = world.wild.iter().map(wild::Body::new).collect();
        Ok(Herd { wedged: vec![0; bodies.len()], bodies, wild, prints: Vec::new(), bigfoot: Vec::new(), player, world, events: Vec::new(), stride: Stride::default(), left_ms: 0.0, houses: Vec::new(), trunks: Trunks::default() })
    }

    /// From now on nobody walks through these buildings and trunks, or stands in them.
    pub fn set_obstacles(&mut self, houses: Vec<House>, trunks: impl Iterator<Item = (Vec2, f32)>) {
        (self.houses, self.trunks) = (houses, Trunks::new(trunks));
        self.keep_out(&[]);
        self.bodies.iter_mut().zip(&self.world.deer).for_each(|(b, d)| (b.at, b.before) = (flat(d.position), flat(d.position)));
    }

    /// Who has a building in the way heads for its corner first, and goes past trunks. Returns where they wanted to go,
    /// and where they go instead.
    fn go_around(&mut self) -> Vec<(usize, [V; 2])> {
        let mut all = Vec::new();
        for (i, facing, position, target) in walkers(&mut self.world) {
            let (from, to) = (flat(*position), flat(*target));
            let none = Trunks::default();
            let trunks = if self.wedged.get(i).is_some_and(|&w| w < 0) { &none } else { &self.trunks };
            if from.distance(to) > 1.0 && let Some(corner) = Herd::past(&self.houses, trunks, from, to, facing) {
                // Far behind it, so that nobody thinks they have arrived.
                let way = (corner - from).normalize_or(Vec2::X) * from.distance(to).max(1000.0);
                let old = std::mem::replace(target, [((from.x + way.x) / UNIT) as f64, target[1], ((from.y + way.y) / UNIT) as f64]);
                all.push((i, [old, *target]));
            }
        }
        all
    }

    fn past(houses: &[House], trunks: &Trunks, from: Vec2, to: Vec2, facing: Vec2) -> Option<Vec2> {
        let corner = houses.iter().find_map(|h| h.around(from, to));
        trunks.around(from, corner.unwrap_or(to), facing).or(corner)
    }

    fn keep_out(&mut self, goals: &[(usize, [V; 2])]) {
        for (i, _, position, target) in walkers(&mut self.world) {
            // Unless they have thought of something else.
            if let Some((_, [old, new])) = goals.iter().find(|g| g.0 == i) && *target == *new {
                *target = *old;
            }
            let (p, out) = (flat(*position), self.houses.iter().fold(if self.wedged.get(i).is_some_and(|&w| w < 0) { flat(*position) } else { self.trunks.out(flat(*position)) }, |p, h| h.out(p)));
            if p != out {
                (position[0], position[2]) = ((out.x / UNIT) as f64, (out.y / UNIT) as f64);
                // Who only wanted to stop here has arrived, and doesn't push against the trunk.
                if flat(*target).distance(p) < 0.5 * UNIT {
                    (target[0], target[2]) = (position[0], position[2]);
                }
            }
        }
    }

    /// Lets time pass.
    pub fn step(&mut self, model: &Model, seconds: f32, player: Vec2, hunter: Presence) {
        self.events.clear();
        let still = self.player == player;
        self.player = player;
        let me = &mut self.world.sources[0];
        me.position = [(player.x / UNIT) as f64, 0.0, (player.y / UNIT) as f64];
        // What they always notice, less when crouched or covered. Each step adds to it, and what
        // they noticed of a step or a shot wears off bit by bit.
        let low = if hunter.crouched { 0.1 } else { 0.0 };
        me.rest = [(0.3 - low - hunter.hidden).max(0.01), me.rest[1], (0.3 - low - hunter.quiet).max(0.01), 0.0];
        if !still {
            let speed = (hunter.speed / UNIT) as f64;
            self.stride.walk(me, seconds as f64, speed, hunter.crouched, speed > 8.0);
        }
        self.left_ms += seconds * 1000.0;
        while self.left_ms >= STEP_MS as f32 {
            self.left_ms -= STEP_MS as f32;
            for (b, d) in self.bodies.iter_mut().zip(&self.world.deer) {
                b.before = flat(d.position);
            }
            for (b, w) in self.wild.iter_mut().zip(&self.world.wild) {
                b.before = w.position;
            }
            let goals = self.go_around();
            self.world.tick(STEP_MS, 1.0);
            self.keep_out(&goals);
            for ((w, b), d) in self.wedged.iter_mut().zip(&self.bodies).zip(&self.world.deer) {
                // Between two trunks it may still tremble, but far less than it wants to go. Who runs waits less.
                let held = matches!(b.clip, WALK | RUN) && b.before.distance(flat(d.position)) < (flat(d.step).length() * 0.15).max(0.06);
                let long = if b.clip == RUN { 250 } else { 500 };
                *w = match *w {
                    w if w < 0 => w + STEP_MS,
                    w if w > long => -1500,
                    w if held => w + STEP_MS,
                    _ => 0,
                };
            }
            self.events.append(&mut self.world.events);
        }
        let left = self.left_ms / STEP_MS as f32;
        for (b, w) in self.wild.iter_mut().zip(&self.world.wild) {
            self.prints.extend(b.step(model, w, left, seconds, player));
            if let Some(g) = &self.world.ground {
                b.land(g);
            }
        }
        for e in &self.events {
            if let Event::Wild(i, Sign::Footprint) = e {
                let w = &self.world.wild[*i];
                let yaw = (w.facing[2] as f32).atan2(w.facing[0] as f32);
                let left = self.bigfoot.len().is_multiple_of(2);
                let p = Print { at: flat(w.position), yaw, kind: Foot::Bigfoot, left };
                self.prints.push(p);
                self.bigfoot.push(p);
            }
        }
        let ground = self.world.ground.as_ref();
        for (b, d) in self.bodies.iter_mut().zip(&self.world.deer) {
            b.step(model, d, left, seconds, |x, y| ground.map_or(0.0, |g| g.height(x as f64, y as f64) as f32));
        }
    }

    /// Where the fox or crow of this number lies, if it was shot.
    pub fn small_lies(&self, w: usize) -> Option<Vec2> {
        self.wild[w].lies(&self.world.wild[w]).map(Vec3::truncate)
    }

    /// Which of the other animals number `i` of [`Herd::drawn`] is, if it is one.
    pub fn small(&self, i: usize) -> Option<usize> {
        i.checked_sub(self.bodies.len()).and_then(|i| self.shown().nth(i))
    }

    /// The other animals that are near enough to be seen.
    fn shown(&self) -> impl Iterator<Item = usize> {
        (0..self.wild.len()).filter(|&w| self.world.wild[w].kind != Kind::BigFoot && self.wild[w].near(self.player))
    }

    /// How many deer there are, which come first in [`Herd::drawn`].
    pub fn len(&self) -> usize {
        self.bodies.len()
    }

    /// Which movement a deer shows, by name, and how fast it goes.
    pub fn pace(&self, i: usize) -> (&'static str, f32) {
        let b = &self.bodies[i];
        let name = match b.clip {
            WALK => "walks",
            RUN | JUMP => "runs",
            FALL => "falls",
            _ => "stands",
        };
        (name, b.speed.length())
    }

    pub fn place(&self, i: usize) -> (Vec2, f32) {
        let b = &self.bodies[i];
        (b.at, b.yaw)
    }

    /// What a line through the world strikes first, of deer as [`Herd::drawn`] gave them: how far
    /// along it, which one, and whether it goes through the heart or the lungs.
    pub fn struck(model: &Model, drawn: &[Drawn], from: Vec3, to: Vec3) -> Option<(f32, usize, bool)> {
        let way = to - from;
        let mut first: Option<(f32, usize, bool)> = None;
        for (i, d) in drawn.iter().enumerate() {
            if d.kind >= KINDS.len() + wild::FOOTPRINT {
                continue;
            }
            let middle = d.at + Vec3::Z * 14.0;
            let t = ((middle - from).dot(way) / way.length_squared()).clamp(0.0, 1.0);
            if (from + way * t).distance(middle) > 45.0 {
                continue;
            }
            let r = &model.kinds[d.kind];
            let corners = &model.corners[r.start as usize * CORNER..r.end as usize * CORNER];
            let places: Vec<Vec3> = corners.chunks_exact(CORNER).map(|c| bent(c, &d.bones)).collect();
            let near = places.chunks_exact(3).filter_map(|c| crossing(from, way, [c[0], c[1], c[2]])).min_by(f32::total_cmp);
            if let Some(t) = near.filter(|t| first.is_none_or(|f| *t < f.0)) {
                let vital = d.kind < KINDS.len() && {
                    let (heart, reach) = model.heart(&d.bones);
                    let along = ((heart - from).dot(way) / way.length_squared()).max(t);
                    (from + way * along).distance(heart) < reach
                };
                first = Some((t, i, vital));
            }
        }
        first
    }

    /// Where the hunter should aim at deer `i`.
    pub fn heart(&self, model: &Model, scene: &Scene, i: usize) -> Vec3 {
        model.heart(&self.drawn(model, scene)[i].bones).0
    }

    /// A doe that stands still.
    pub fn decoy(model: &Model, scene: &Scene, at: Vec2, yaw: f32) -> Drawn {
        stand(model, scene, 0, COATS.len(), at, yaw, size(1.0, 0), &model.rig.pose(IDLE, 0.0))
    }

    pub fn drawn(&self, model: &Model, scene: &Scene) -> Vec<Drawn> {
        let one = |(i, b): (usize, &Body)| {
            let (p, yaw) = self.place(i);
            let size = size(self.world.deer[i].scale, b.kind);
            let place = ground_place(scene, p, yaw, size, 0.4);
            let mut all = joints(&model.rig, &b.now, place);
            b.feet.reach(&mut all, place, size, |p| scene.ground(p.x, p.y));
            Drawn { kind: b.kind, coat: b.coat, bump: (b.kind < BARE) as usize, at: place.w_axis.truncate(), bones: model.rig.unbent(&all) }
        };
        let mut all: Vec<Drawn> = self.bodies.iter().enumerate().map(one).collect();
        all.extend(self.shown().map(|i| self.wild[i].drawn(model, scene, &self.world.wild[i])));
        all
    }

    /// All of Bigfoot's footprints.
    pub fn bigfoot(&self) -> &[Print] {
        &self.bigfoot
    }

    /// Bigfoot's footprints near the hunter, as shapes for the original version. In the new one
    /// they are pressed into the ground instead.
    pub fn footprints(&self, model: &Model, scene: &Scene) -> Vec<Drawn> {
        let near = self.bigfoot.iter().rev().filter(|p| scene.growth.is_none() && p.at.distance(self.player) < 2000.0);
        near.take(8).filter_map(|p| wild::footprint(model, scene, p.at, p.yaw)).collect()
    }
}

/// The model's height in world units: the game's picture of a deer, at `scale`, has its back at
/// 7.6 units, and the model's back is at 0.53 of it.
fn size(scale: f64, kind: usize) -> f32 {
    scale as f32 * 7.6 / 0.53 * KINDS[kind]
}

#[allow(clippy::too_many_arguments)]
fn stand(model: &Model, scene: &Scene, kind: usize, coat: usize, p: Vec2, yaw: f32, size: f32, pose: &[Joint]) -> Drawn {
    let place = ground_place(scene, p, yaw, size, 0.4);
    Drawn { kind, coat, bump: (kind < BARE) as usize, at: place.w_axis.truncate(), bones: model.rig.bend(pose, place) }
}

/// Puts something on the ground, or `deep` in it.
pub(crate) fn ground_place(scene: &Scene, p: Vec2, yaw: f32, size: f32, deep: f32) -> Mat4 {
    place_on(|x, y| scene.ground(x, y), p, yaw, size, deep)
}

fn place_on(ground: impl Fn(f32, f32) -> f32, p: Vec2, yaw: f32, size: f32, deep: f32) -> Mat4 {
    // Leans with the slope, though not all the way.
    let g = |x: f32, y: f32| ground(p.x + x, p.y + y);
    let n = Vec3::new(g(-10.0, 0.0) - g(10.0, 0.0), g(0.0, -10.0) - g(0.0, 10.0), 20.0).normalize();
    let lean = Quat::from_rotation_arc(Vec3::Z, Vec3::Z.lerp(n, 0.92).normalize());
    let at = Vec3::new(p.x, p.y, g(0.0, 0.0) - deep);
    Mat4::from_scale_rotation_translation(Vec3::splat(size), lean * Quat::from_rotation_z(yaw), at)
}

/// Where a corner of the model is, taken along by its bones.
fn bent(c: &[u8], bones: &[Mat4]) -> Vec3 {
    let f = |k: usize| f32::from_le_bytes([c[k * 4], c[k * 4 + 1], c[k * 4 + 2], c[k * 4 + 3]]);
    let p = Vec3::new(f(0), f(1), f(2));
    (0..4).map(|k| bones[c[32 + k] as usize].transform_point3(p) * (c[36 + k] as f32 / 255.0)).sum()
}

/// How far along a line it goes through a triangle.
fn crossing(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = way.cross(ac);
    let det = ab.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = from - a;
    let u = s.dot(p) / det;
    let q = s.cross(ab);
    let v = way.dot(q) / det;
    let t = ac.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t)).then_some(t)
}

/// Where the lowest point of each hoof is, and how far that is above the ground, in world units.
pub fn hooves(model: &Model, scene: &Scene, herd: &Herd) -> Vec<(usize, &'static str, [Vec3; 4], [f32; 4])> {
    const TOES: [u8; 4] = [16, 21, 25, 29];
    let mut all = vec![];
    for (i, (d, b)) in herd.drawn(model, scene).iter().zip(&herd.bodies).enumerate() {
        let (mut low, mut at) = ([f32::MAX; 4], [Vec3::ZERO; 4]);
        let r = &model.kinds[d.kind];
        for c in model.corners[r.start as usize * CORNER..r.end as usize * CORNER].chunks_exact(CORNER) {
            let Some(t) = TOES.iter().position(|t| *t == c[32]) else { continue };
            let p = bent(c, &d.bones);
            let high = p.z - scene.ground(p.x, p.y);
            if high < low[t] {
                (low[t], at[t]) = (high, p);
            }
        }
        all.push((i, ["idle", "walk", "feed", "run", "fall", "scrape", "shift", "look", "jump"][b.clip], at, low));
    }
    all
}

/// Every corner of the hooves of deer `i`, and how high it is.
pub fn soles(model: &Model, scene: &Scene, herd: &Herd, i: usize) -> [Vec<(Vec3, f32)>; 4] {
    let d = &herd.drawn(model, scene)[i];
    let r = &model.kinds[d.kind];
    let mut all: [Vec<(Vec3, f32)>; 4] = Default::default();
    for c in model.corners[r.start as usize * CORNER..r.end as usize * CORNER].chunks_exact(CORNER) {
        if let Some(t) = [16, 21, 25, 29].iter().position(|t| *t == c[32]) {
            let p = bent(c, &d.bones);
            all[t].push((p, p.z - scene.ground(p.x, p.y)));
        }
    }
    all
}

/// Moments of a clip, one after another.
pub fn film(model: &Model, scene: &Scene, clip: usize, count: usize, middle: Vec2, yaw: f32) -> Vec<Drawn> {
    let clip = clip.min(JUMP);
    let one = |i: usize| {
        let p = middle + Vec2::from_angle(yaw) * (i as f32 - (count - 1) as f32 / 2.0) * 38.0;
        stand(model, scene, 6, 0, p, yaw, size(2.2, 6), &model.rig.pose(clip, model.rig.length(clip) * i as f32 / count as f32))
    };
    (0..count).map(one).collect()
}

/// One moment of a clip, of a buck at `at`.
pub fn moment(model: &Model, scene: &Scene, clip: usize, seconds: f32, at: Vec2, yaw: f32) -> Vec<Drawn> {
    vec![stand(model, scene, 4, 0, at, yaw, size(2.2, 4), &model.rig.pose(clip, seconds))]
}

/// Every kind of deer in a row, to look at one moment of a clip.
pub fn row(model: &Model, scene: &Scene, clip: usize, seconds: f32, middle: Vec2, yaw: f32) -> Vec<Drawn> {
    let pose = model.rig.pose(clip.min(JUMP), seconds);
    let one = |i: usize| {
        let p = middle + Vec2::from_angle(yaw) * (i as f32 - (KINDS.len() - 1) as f32 / 2.0) * -34.0;
        let coat = if i < BARE { COATS.len() } else { 0 };
        stand(model, scene, i, coat, p, yaw, size(2.2, i), &pose)
    };
    (0..KINDS.len()).map(one).collect()
}
