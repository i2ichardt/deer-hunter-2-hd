//! The other animals: foxes that run around, crows that fly, and what Bigfoot leaves behind.
//! They live by the rules of `dh2_game::wild`, and look like what tools/new-assets/animals.py
//! makes.

use crate::deer::{self, Drawn, Joint, KINDS, Model, flat, ground_place};
use crate::scene::{Any, Scene};
use crate::tracks::{Kind as Foot, Print};
use dh2_formats::animal::Species;
use dh2_formats::export::Game;
use dh2_formats::pack;
use dh2_game::gait::{self, Clips};
use dh2_game::pictures;
use dh2_game::trace::Ground;
use dh2_game::wild::{Kind, Life, Wild};
use glam::{Mat4, Quat, Vec2, Vec3};
use std::path::Path;

/// The files, in the order in which their shapes and coats follow the deer's.
const FILES: [&str; 5] = ["fox", "crow", "footprint", "droppings", "scrape"];
const FOX: usize = 0;
const CROW: usize = 1;
pub const FOOTPRINT: usize = 2;
/// World units in a foot of each: a little large, as the game draws its animals.
const SIZES: [f32; 6] = [5.6, 6.6, 5.0, 9.0, 6.5, 1.0];
/// It has no files.
const BLOOD: usize = FILES.len();

const RUN: usize = 0;
const FALL: usize = 1;
const FLY: usize = 0;
const GLIDE: usize = 1;
const TUMBLE: usize = 2;
const LIE: usize = 3;

/// The speed that fits the pace of the fox's gallop, in world units a second.
const GALLOP: f32 = 62.0;
/// The fox's paws among its bones, and which are left ones.
const PAWS: [(usize, bool); 4] = [(12, true), (16, true), (20, false), (24, false)];
/// How near a fox leaves prints. Farther ones would only push out the hunter's.
const TRACKED: f32 = 600.0;
/// World units a second, each second.
const GRAVITY: f32 = 160.0;

/// Adds the shapes and coats to the deer's.
pub fn load(m: &mut Model, dir: &Path) -> Any<()> {
    // All or none of them.
    let coats = FILES.iter().map(|n| deer::picture(&dir.join(format!("{n}.png")))).collect::<Any<Vec<_>>>()?;
    let (corners, kinds) = (m.corners.len(), m.kinds.len());
    let read = |m: &mut Model| -> Any<Vec<_>> { FILES.iter().map(|n| pack::file(&dir.join(format!("{n}.bin")), |d| m.read(d))).collect() };
    let small = read(m).and_then(|s| {
        // The movements and bones that are used by their numbers.
        let enough = |i: usize, bones: usize, clips: usize| s[i].parents.len() >= bones && s[i].clips.len() >= clips;
        let good = m.kinds.len() == kinds + FILES.len() && enough(FOX, 25, FALL + 1) && enough(CROW, 1, LIE + 1) && (FOOTPRINT..FILES.len()).all(|i| enough(i, 1, 1));
        if good { Ok(s) } else { Err("The files in the folder \"animals\" are from another version of the game".into()) }
    });
    let small = small.and_then(|mut s| {
        s.push(m.read(&blood())?);
        Ok(s)
    });
    match small {
        Ok(s) => m.small = s,
        Err(e) => {
            m.corners.truncate(corners);
            m.kinds.truncate(kinds);
            return Err(e);
        }
    }
    // A paw comes down where it is lowest.
    let fox = &m.small[FOX];
    for (bone, left) in PAWS {
        let height = |t: f32| fox.joint(&fox.bend(&fox.pose(RUN, t), Mat4::IDENTITY), bone).z;
        let times = (0..39).map(|i| fox.length(RUN) * i as f32 / 39.0);
        let when = times.min_by(|a, b| height(*a).total_cmp(&height(*b))).unwrap_or(0.0);
        m.paws.push((bone, left, when));
    }
    m.small_coats = m.coats.len();
    m.coats.extend(coats);
    m.coats.push(red());
    // Without bumps.
    m.bumps.push([128, 128, 255, 255].repeat(deer::COAT * deer::COAT));
    Ok(())
}

/// Spots of blood, a large one and drops around it: low domes whose edges are in the ground, so
/// that it draws their outline. In the form of the files.
fn blood() -> Vec<u8> {
    const AROUND: usize = 14;
    // Where, and how large.
    let spots: [(f32, f32, f32); 11] = [
        (0.0, 0.0, 0.85), (0.85, 0.35, 0.36), (-0.75, 0.62, 0.27), (0.25, -0.98, 0.31), (-1.05, -0.38, 0.17), (1.45, 0.75, 0.15),
        (0.72, -1.35, 0.13), (-0.42, 1.38, 0.16), (1.62, -0.38, 0.11), (-1.62, 0.28, 0.10), (0.42, 1.72, 0.09),
    ];
    let mut corners: Vec<[Vec3; 2]> = Vec::new();
    for (k, &(x, y, r)) in spots.iter().enumerate() {
        let high = 0.05 + r * 0.10;
        let rim = |i: usize, part: f32, z: f32| {
            let a = (i % AROUND) as f32 / AROUND as f32 * std::f32::consts::TAU;
            // Each has a shape of its own.
            let wide = r * part * (1.0 + 0.16 * (a * 3.0 + k as f32 * 1.7).sin() + 0.10 * (a * 5.0 + k as f32).cos());
            [Vec3::new(x + a.cos() * wide, y + a.sin() * wide, z), Vec3::new(a.cos() * 0.25 * part, a.sin() * 0.25 * part, 1.0).normalize()]
        };
        for i in 0..AROUND {
            let (a, b) = (rim(i, 0.75, high * 0.8), rim(i + 1, 0.75, high * 0.8));
            let (c, d) = (rim(i, 1.0, -0.12), rim(i + 1, 1.0, -0.12));
            corners.extend([[Vec3::new(x, y, high), Vec3::Z], a, b, a, c, d, a, d, b]);
        }
    }
    let mut out = b"DEER".to_vec();
    let word = |out: &mut Vec<u8>, w: u32| out.extend(w.to_le_bytes());
    let floats = |out: &mut Vec<u8>, f: &[f32]| f.iter().for_each(|v| out.extend(v.to_le_bytes()));
    // One bone without a parent, one shape and one clip.
    for w in [1, 1, 1, 1, u32::MAX] {
        word(&mut out, w);
    }
    floats(&mut out, &Mat4::IDENTITY.to_cols_array());
    word(&mut out, corners.len() as u32);
    for [p, n] in corners {
        floats(&mut out, &[p.x, p.y, p.z, n.x, n.y, n.z, p.x * 0.24 + 0.5, p.y * 0.24 + 0.5]);
        out.extend([0, 0, 0, 0, 255, 0, 0, 0]);
    }
    word(&mut out, 2);
    for _ in 0..2 {
        floats(&mut out, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
    }
    out
}

/// The colour of blood, a little uneven.
fn red() -> Vec<u8> {
    let one = |i: usize| {
        let (x, y) = ((i % deer::COAT) as f32, (i / deer::COAT) as f32);
        let v = 1.0 + 0.16 * (x * 0.031 + (y * 0.023).sin() * 2.0).sin() * (y * 0.037).cos();
        [(104.0 * v) as u8, (9.0 * v) as u8, (7.0 * v) as u8, 255]
    };
    (0..deer::COAT * deer::COAT).flat_map(one).collect()
}

type Others = (Vec<(Kind, Species, f64)>, Option<[Clips; 2]>);

/// The foxes and crows of a map. `much` reads its properties.
pub(crate) fn others(game: &mut Game, dir: &Path, much: impl Fn(&str) -> f64) -> Any<Others> {
    let (fox, crow) = (pack::species(dir, "Fox")?, pack::species(dir, "Crow")?);
    let clips = [Clips::fox(pictures::counts(game, pictures::FOX)?), Clips::crow(pictures::counts(game, pictures::CROW)?, crow.other)];
    Ok((vec![(Kind::Fox, fox, much("DH2-FoxDensity")), (Kind::Crow, crow, much("DH2-CrowDensity"))], Some(clips)))
}

/// How one looks at the moment.
pub(crate) struct Body {
    pub before: [f64; 3],
    clip: usize,
    seconds: f32,
    from: Vec<Joint>,
    fade: f32,
    now: Vec<Joint>,
    at: Vec3,
    yaw: f32,
    climb: f32,
    /// How fast a crow that was shot falls. The original leaves it hanging in the air.
    falling: Option<Vec3>,
    luck: u32,
}

fn world(p: [f64; 3]) -> Vec3 {
    flat(p).extend(p[1] as f32 * 8.0)
}

impl Body {
    pub fn new(w: &Wild) -> Body {
        let at = world(w.position);
        Body {
            before: w.position,
            clip: 0,
            seconds: at.x % 0.4,
            from: Vec::new(),
            fade: 0.0,
            now: Vec::new(),
            at,
            yaw: (w.facing[2] as f32).atan2(w.facing[0] as f32),
            climb: 0.0,
            falling: None,
            luck: at.x as u32 | 1,
        }
    }

    /// Farther away it is only a dot, even through a scope.
    pub fn near(&self, player: Vec2) -> bool {
        self.at.truncate().distance(player) < 4500.0
    }

    fn play(&mut self, clip: usize) {
        if self.clip != clip {
            (self.from, self.fade, self.clip, self.seconds) = (self.now.clone(), 1.0, clip, 0.0);
        }
    }

    /// Lets time pass; `left` is how far it is on its way to where it is next.
    pub fn step(&mut self, model: &Model, w: &Wild, left: f32, seconds: f32, player: Vec2) -> Vec<Print> {
        let mut prints = Vec::new();
        let which = match w.kind {
            Kind::Fox => FOX,
            Kind::Crow => CROW,
            Kind::BigFoot => return prints,
        };
        let rig = &model.small[which];
        let to = world(w.position);
        let pace = to.distance(world(self.before)) * 20.0;
        let mut rate = 1.0;
        if which == FOX {
            self.at = world(self.before).lerp(to, left);
            let down = w.clip == gait::FALL;
            self.play(if down { FALL } else { RUN });
            if !down {
                rate = (pace / GALLOP).clamp(0.6, 1.5);
            }
        } else if w.alive() {
            let to = world(self.before).lerp(to, left);
            self.climb += ((to.z - self.at.z) / seconds.max(0.001) - self.climb) * (1.0 - (-seconds * 4.0).exp());
            self.at = to;
        } else {
            let v = self.falling.get_or_insert(Vec2::from_angle(self.yaw).extend(0.0) * pace * 0.7);
            v.z -= GRAVITY * seconds;
            *v *= 1.0 - (seconds * 0.5).min(1.0);
            if self.clip != LIE {
                self.at += *v * seconds;
                self.play(TUMBLE);
            }
        }
        if which == FOX && self.clip == RUN && self.at.truncate().distance(player) < TRACKED {
            prints = self.paws(model, self.seconds, self.seconds + seconds * rate);
        }
        self.seconds += seconds * rate;
        let length = rig.length(self.clip);
        if which == FOX && self.clip == FALL || which == CROW && self.clip == LIE {
            self.seconds = self.seconds.min(length);
        } else if self.seconds >= length {
            self.seconds %= length;
            if which == CROW && w.alive() {
                // A few beats, and now and then a glide, unless it has to climb.
                self.luck = self.luck.wrapping_mul(1103515245).wrapping_add(12345) & 0x7fff_ffff;
                let glide = self.clip == FLY && self.climb < 4.0 && (self.luck >> 16).is_multiple_of(4);
                self.play(if glide { GLIDE } else { FLY });
            }
        }
        self.fade = (self.fade - seconds / 0.18).max(0.0);
        let part = 1.0 - self.fade * self.fade * (3.0 - 2.0 * self.fade);
        if self.now.is_empty() || self.near(player) {
            let pose = rig.pose(self.clip, self.seconds);
            self.now = if self.fade > 0.0 && self.from.len() == pose.len() { self.from.iter().zip(pose).map(|(a, b)| a.mix(b, part)).collect() } else { pose };
        }
        if w.alive() || which == FOX {
            let turn = (w.facing[2] as f32).atan2(w.facing[0] as f32) - self.yaw;
            self.yaw += turn.sin().atan2(turn.cos()) * (1.0 - (-seconds * 6.0).exp());
        }
        prints
    }

    /// The prints of the paws that come down between two times of the gallop.
    fn paws(&self, model: &Model, from: f32, to: f32) -> Vec<Print> {
        let rig = &model.small[FOX];
        let length = rig.length(RUN);
        let place = Mat4::from_scale_rotation_translation(Vec3::splat(SIZES[FOX]), Quat::from_rotation_z(self.yaw), self.at);
        let comes = |&(_, _, when): &(usize, bool, f32)| (from..to).contains(&when) || (from..to).contains(&(when + length));
        let paws = model.paws.iter().filter(|p| comes(p));
        paws.map(|&(bone, left, when)| {
            let at = rig.joint(&rig.bend(&rig.pose(RUN, when), place), bone).truncate();
            Print { at, yaw: self.yaw, kind: Foot::Fox, left }
        })
        .collect()
    }

    /// Where it lies, if it does.
    pub fn lies(&self, w: &Wild) -> Option<Vec3> {
        let down = if w.kind == Kind::Crow { self.clip == LIE } else { w.life == Life::Dead };
        down.then_some(self.at)
    }

    /// Ends the fall of a crow that was shot.
    pub fn land(&mut self, ground: &Ground) {
        let ground = ground.height(self.at.x as f64, self.at.y as f64) as f32;
        if self.falling.is_some() && self.at.z <= ground {
            self.at.z = ground;
            self.play(LIE);
        }
    }

    pub fn drawn(&self, model: &Model, scene: &Scene, w: &Wild) -> Drawn {
        let (which, scale) = if w.kind == Kind::Crow { (CROW, w.scale as f32 / 1.5) } else { (FOX, 1.0) };
        let size = SIZES[which] * scale;
        let p = Vec2::new(self.at.x, self.at.y);
        let place = if which == FOX || self.clip == LIE {
            ground_place(scene, p, self.yaw, size, 0.1)
        } else {
            let tilt = if self.falling.is_some() { 0.0 } else { (self.climb * 0.006).clamp(-0.35, 0.35) };
            Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_z(self.yaw) * Quat::from_rotation_y(-tilt), self.at)
        };
        shown(model, which, &self.now, place)
    }
}

fn shown(model: &Model, which: usize, pose: &[Joint], place: Mat4) -> Drawn {
    Drawn {
        kind: KINDS.len() + which,
        coat: model.small_coats + which,
        bump: model.bumps.len() - 1,
        at: place.w_axis.truncate(),
        bones: model.small[which].bend(pose, place),
    }
}

pub(crate) fn footprint(model: &Model, scene: &Scene, p: Vec2, yaw: f32) -> Option<Drawn> {
    let rig = model.small.get(FOOTPRINT)?;
    Some(shown(model, FOOTPRINT, &rig.pose(0, 0.0), ground_place(scene, p, yaw, SIZES[FOOTPRINT], 0.0)))
}

/// What a deer leaves on the ground, apart from its tracks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Leaving {
    Dropping,
    Scrape,
    Blood,
}

/// One of them, `size` times as large as usual.
pub fn leaving(model: &Model, scene: &Scene, what: Leaving, p: Vec2, yaw: f32, size: f32) -> Option<Drawn> {
    let which = FOOTPRINT + 1 + what as usize;
    let rig = model.small.get(which)?;
    debug_assert!(which <= BLOOD);
    Some(shown(model, which, &rig.pose(0, 0.0), ground_place(scene, p, yaw, SIZES[which] * size, 0.0)))
}

/// Moments of a clip, one after another.
pub fn film(model: &Model, scene: &Scene, which: usize, clip: usize, count: usize, middle: Vec2, yaw: f32) -> Vec<Drawn> {
    let Some(rig) = model.small.get(which) else { return Vec::new() };
    let one = |i: usize| {
        let p = middle + Vec2::from_angle(yaw) * (i as f32 - (count - 1) as f32 / 2.0) * [23.0, 20.0, 12.0, 8.0, 36.0, 8.0][which];
        let mut place = ground_place(scene, p, yaw, SIZES[which], 0.0);
        if which == CROW && clip != LIE {
            place.w_axis.z += 16.0;
        }
        shown(model, which, &rig.pose(clip, rig.length(clip) * i as f32 / count as f32), place)
    };
    (0..count).map(one).collect()
}
