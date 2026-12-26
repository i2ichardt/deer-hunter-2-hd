//! The weapon in the hunter's hands as a model: its parts, the hands, and how they move.
//! `tools/new-assets/weapons.py` makes the files.
//!
//! Here x points to the right, y ahead and z up, in metres, seen from the eye.

use crate::scene::Any;
use dh2_formats::pack;
use glam::{EulerRot, Mat4, Quat, Vec3};
use serde::Deserialize;
use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;

/// Bytes of one corner: place, direction and shade, place on the picture, place at rest and stuff.
pub const CORNER: usize = 28;
/// World units in a metre.
pub const METRE: f32 = 8.0 / 0.3048;
/// The most parts drawn at once: a weapon's and both hands.
pub const PARTS: usize = 40;
/// Width and height of the picture of the cloth.
pub const CLOTH: usize = 1024;

/// Moved by so much, in metres, and turned by so much, in degrees: up, clockwise, to the left.
pub type Place = [f32; 6];

/// `weapons/moves.json`: the weapons by the names of their models.
#[derive(Deserialize, Default)]
pub struct Moves(HashMap<String, Weapon>);

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    /// How much of the view it is drawn with, upright, in degrees.
    pub fov: f32,
    /// Where it is in the hands of someone who walks, and with how much of the view that is drawn.
    /// Sequences that raise it start there.
    rest: Place,
    rest_fov: f32,
    /// Where it is while it is loaded and cocked, and while one aims.
    carry: Place,
    aim: Place,
    /// The middle of the scope's eyepiece, ahead and up, and how wide its glass is from there.
    #[serde(default)]
    pub scope: Option<[f32; 3]>,
    /// How far ahead and up its lower side is where it lies on sandbags. Bows don't.
    #[serde(default)]
    fore: Option<[f32; 2]>,
    /// Where its mouth is.
    pub mouth: [f32; 3],
    /// Around what each part turns.
    pivots: HashMap<String, [f32; 3]>,
    /// By the names of the original's sequences.
    moves: HashMap<String, Move>,
}

/// How loading goes on for as many rounds as are missing.
#[derive(Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Rounds {
    /// The first picture of a round, how many it takes, and in which of them it is in the weapon.
    pub from: usize,
    pub each: usize,
    pub full: usize,
    /// How many rounds the movement has: one that is repeated, or all, where the first ones are left
    /// out if they are in the weapon still. Those are the parts `stay`.
    pub made: usize,
    #[serde(default)]
    pub stay: Vec<String>,
    /// Numbers of sounds, and the pictures they come with.
    pub sounds: Vec<(u32, usize)>,
}

/// Times are in pictures of the original's sequence, which has `count` of them.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Move {
    count: usize,
    /// Loading puts in one round after the other.
    #[serde(default)]
    rounds: Option<Rounds>,
    /// It comes from `rest`.
    #[serde(default)]
    rises: bool,
    /// 0 carries it, 1 aims.
    hold: Vec<[f32; 2]>,
    /// More movement of the whole weapon.
    #[serde(default)]
    gun: Vec<[f32; 7]>,
    /// Time, place, and how much longer it is made along y.
    #[serde(default)]
    parts: HashMap<String, Vec<[f32; 8]>>,
    /// Loose parts show only between two times.
    #[serde(default)]
    show: HashMap<String, Vec<[f32; 2]>>,
    right: Vec<Key>,
    left: Vec<Key>,
}

/// The time, the pose, and how far from where the pose was made for, turned around a point.
#[derive(Deserialize, Clone)]
struct Key(f32, String, Place, [f32; 3]);

pub struct Part {
    pub name: String,
    pub corners: Range<u32>,
    pub indices: Range<u32>,
}

pub struct Model {
    pub weapon: Weapon,
    pub corners: Vec<u8>,
    pub indices: Vec<u32>,
    pub parts: Vec<Part>,
    pub hands: Hands,
    /// Red, green, blue, alpha.
    pub cloth: Vec<u8>,
}

pub struct Hands {
    /// All poses after each other, each with this many corners, with the same triangles.
    pub corners: Vec<u8>,
    pub each: u32,
    pub indices: Vec<u32>,
    poses: Vec<(String, Mat4)>,
}

/// How everything stands at a moment.
#[derive(Default, Clone)]
pub struct Shown {
    /// The whole weapon, before the eye.
    pub gun: Place,
    /// Parts by number, and where they are on the weapon.
    pub parts: Vec<(usize, Mat4)>,
    /// Two poses, how much there is of the second, and where the hand is on the weapon.
    pub hands: [(usize, usize, f32, Mat4); 2],
    pub fov: f32,
    /// How much larger the scope shows things than the view does.
    pub enlarged: f32,
    /// How bright the burst of a shot is.
    pub burst: f32,
}

struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Any<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).ok_or("the file is cut off")?;
        self.0 = b;
        Ok(a)
    }
    fn word(&mut self) -> Any<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    fn text(&mut self) -> Any<String> {
        let n = self.word()? as usize;
        Ok(String::from_utf8(self.take(n)?.to_vec())?)
    }
    /// Numbers of corners, all less than `most`.
    fn indices(&mut self, n: usize, most: u32) -> Any<Vec<u32>> {
        let all: Vec<u32> = self.take(n * 4)?.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        if all.iter().any(|i| *i >= most) {
            return Err("a triangle has a corner that isn't there".into());
        }
        Ok(all)
    }
}

fn read<T>(path: &Path, make: impl FnOnce(&mut Bytes) -> Any<T>) -> Any<T> {
    pack::file(path, |d| make(&mut Bytes(d)))
}

fn turned(p: &[f32]) -> Quat {
    Quat::from_euler(EulerRot::ZYX, p[2].to_radians(), p[1].to_radians(), p[0].to_radians())
}

/// Turned around a point, then moved.
fn around(p: &[f32], pivot: Vec3) -> Mat4 {
    Mat4::from_translation(pivot + Vec3::new(p[0], p[1], p[2])) * Mat4::from_quat(turned(&p[3..6])) * Mat4::from_translation(-pivot)
}

pub fn placed(p: &Place) -> Mat4 {
    around(p, Vec3::ZERO)
}

/// The keys before and after a time, and how far it is between them, softly.
fn between<T>(keys: &[T], time: impl Fn(&T) -> f32, t: f32) -> Option<(&T, &T, f32)> {
    let after = keys.iter().position(|k| time(k) > t).unwrap_or(keys.len());
    let a = keys.get(after.saturating_sub(1))?;
    let Some(b) = keys.get(after).filter(|_| after > 0) else { return Some((a, a, 0.0)) };
    let f = ((t - time(a)) / (time(b) - time(a))).clamp(0.0, 1.0);
    Some((a, b, f * f * (3.0 - 2.0 * f)))
}

fn mixed<const N: usize>(keys: &[[f32; N]], t: f32) -> Option<[f32; N]> {
    between(keys, |k| k[0], t).map(|(a, b, f)| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f))
}

impl Moves {
    /// None if the folder has no models of weapons.
    pub fn load(assets: &Path) -> Any<Option<Moves>> {
        let path = assets.join("weapons").join("moves.json");
        if !path.is_file() {
            return Ok(None);
        }
        pack::file(&path, |d| serde_json::from_slice(d)).map(Some)
    }

    /// The weapon that has this sequence.
    pub fn find(&self, sequence: &str) -> Option<&str> {
        self.0.iter().find(|w| w.1.moves.contains_key(sequence)).map(|w| w.0.as_str())
    }

    /// How the sequence loads one round after the other.
    pub fn rounds(&self, sequence: &str) -> Option<Rounds> {
        self.0.values().find_map(|w| w.moves.get(sequence)).and_then(|m| m.rounds.clone())
    }

    /// How many pictures a sequence of the original has.
    pub fn count(&self, sequence: &str) -> Option<usize> {
        self.0.values().find_map(|w| w.moves.get(sequence)).map(|m| m.count)
    }
}

impl Model {
    pub fn load(assets: &Path, moves: &Moves, name: &str) -> Any<Model> {
        let dir = assets.join("weapons");
        let weapon = moves.0.get(name).ok_or_else(|| format!("moves.json has no {name}"))?.clone();
        let hands = read(&dir.join("hands.bin"), |r| {
            if r.take(4)? != b"HAND" || r.word()? != 1 {
                return Err("these aren't hands".into());
            }
            let (poses, each, n) = (r.word()? as usize, r.word()?, r.word()? as usize);
            let mut h = Hands { corners: vec![], each, indices: r.indices(n, each)?, poses: vec![] };
            for _ in 0..poses {
                let name = r.text()?;
                let m: Vec<f32> = r.take(64)?.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
                h.poses.push((name, Mat4::from_cols_slice(&m)));
                h.corners.extend(r.take(each as usize * CORNER)?);
            }
            Ok(h)
        })?;
        let (width, height, cloth) = pack::png(&dir.join("cloth.png"))?;
        if (width as usize, height as usize) != (CLOTH, CLOTH) {
            return Err(format!("cloth.png isn't {CLOTH} x {CLOTH}").into());
        }
        let mut m = Model { weapon, corners: vec![], indices: vec![], parts: vec![], hands, cloth };
        read(&dir.join(format!("{name}.bin")), |r| {
            if r.take(4)? != b"HELD" || r.word()? != 1 {
                return Err("this isn't a weapon".into());
            }
            let parts = r.word()? as usize;
            if parts + 2 > PARTS {
                return Err("it has too many parts".into());
            }
            for _ in 0..parts {
                let name = r.text()?;
                let (n, i) = (r.word()?, r.word()? as usize);
                let (c, t) = ((m.corners.len() / CORNER) as u32, m.indices.len() as u32);
                m.corners.extend(r.take(n as usize * CORNER)?);
                m.indices.extend(r.indices(i, n)?);
                m.parts.push(Part { name, corners: c..c + n, indices: t..t + i as u32 });
            }
            Ok(())
        })?;
        m.check()?;
        Ok(m)
    }

    /// Everything that the movements speak of has to be there.
    fn check(&self) -> Any<()> {
        for (name, m) in &self.weapon.moves {
            let e = |what: &str| -> Any<()> { Err(format!("moves.json, {name}: there is no {what}").into()) };
            if m.rounds.as_ref().is_some_and(|r| r.each == 0 || r.made == 0 || r.full >= r.each || r.from == 0 || r.from + r.each * r.made > m.count) {
                return e("room for the rounds");
            }
            if m.count == 0 || m.hold.is_empty() || m.right.is_empty() || m.left.is_empty() {
                return e("count, hold, right or left");
            }
            if let Some(k) = m.right.iter().chain(&m.left).find(|k| self.pose(&k.1).is_none()) {
                return e(&k.1);
            }
            if let Some(p) = m.parts.keys().chain(m.show.keys()).find(|p| !self.parts.iter().any(|q| q.name == **p)) {
                return e(p);
            }
        }
        Ok(())
    }

    /// Where it touches the sandbags that it lies on, while one aims.
    pub fn fore(&self) -> Option<Vec3> {
        let [y, z] = self.weapon.fore?;
        Some(placed(&self.weapon.aim).transform_point3(Vec3::new(0.0, y, z)))
    }

    fn pose(&self, name: &str) -> Option<usize> {
        self.hands.poses.iter().position(|p| p.0 == name)
    }

    fn hand(&self, keys: &[Key], t: f32, left: bool) -> (usize, usize, f32, Mat4) {
        let Some((a, b, f)) = between(keys, |k| k.0, t) else { return (0, 0, 0.0, Mat4::IDENTITY) };
        let one = |k: &Key| {
            let n = self.pose(&k.1).unwrap_or(0);
            let mut m = self.hands.poses[n].1;
            // All poses are a right hand's; three were made for the left one.
            if left != (m.determinant() < 0.0) {
                m = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * m;
            }
            (n, around(&k.2, Vec3::from(k.3)) * m)
        };
        let ((i, m), (j, n)) = (one(a), one(b));
        // A mirrored hand is mixed as a right one, and mirrored after that.
        let flip = Mat4::from_scale(Vec3::new(if left { -1.0 } else { 1.0 }, 1.0, 1.0));
        let (_, qa, pa) = (flip * m).to_scale_rotation_translation();
        let (_, qb, pb) = (flip * n).to_scale_rotation_translation();
        (i, j, f, flip * Mat4::from_rotation_translation(qa.slerp(qb, f), pa.lerp(pb, f)))
    }

    /// How it stands `t` pictures into a sequence. `most`: how far it comes up, from 0 to 1.
    /// `kept`: how many rounds were in the weapon when loading began.
    pub fn shown(&self, sequence: &str, t: f32, most: f32, kept: u32) -> Option<Shown> {
        let m = self.weapon.moves.get(sequence)?;
        let hold = mixed(&m.hold, t)?[1];
        let rest = if m.rises { 1.0 - hold } else { 0.0 };
        let hold = hold * most;
        let more = mixed(&m.gun, t).unwrap_or_default();
        let gun = std::array::from_fn(|i| {
            let low = self.weapon.carry[i] + (self.weapon.rest[i] - self.weapon.carry[i]) * rest;
            low + (self.weapon.aim[i] - low) * hold + more[i + 1]
        });
        let fov = self.weapon.fov + (self.weapon.rest_fov - self.weapon.fov) * rest;
        let mut parts = Vec::new();
        for (i, p) in self.parts.iter().enumerate() {
            let stays = m.rounds.as_ref().is_some_and(|r| r.stay.iter().take(kept as usize).any(|s| *s == p.name));
            if !stays && m.show.get(&p.name).is_some_and(|s| !s.iter().any(|s| s[0] <= t && t < s[1])) {
                continue;
            }
            let pivot = self.weapon.pivots.get(&p.name).map_or(Vec3::ZERO, |v| Vec3::from(*v));
            let place = m.parts.get(&p.name).and_then(|k| mixed(k, t)).map_or(Mat4::IDENTITY, |k| {
                around(&k[1..7], pivot) * Mat4::from_translation(pivot) * Mat4::from_scale(Vec3::new(1.0, k[7], 1.0)) * Mat4::from_translation(-pivot)
            });
            parts.push((i, place));
        }
        let burst = m.show.get("flash").map_or(0.0, |s| s.iter().map(|s| (1.0 - (t - s[0]) / (s[1] - s[0]).max(0.01)).clamp(0.0, 1.0) * ((t >= s[0]) as u8 as f32)).fold(0.0, f32::max));
        Some(Shown { gun, parts, hands: [self.hand(&m.right, t, false), self.hand(&m.left, t, true)], fov, enlarged: 1.0, burst })
    }
}
