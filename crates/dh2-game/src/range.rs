//! What shots fly through: the ground, trunks and animals.

use crate::pictures::{Pictures, view};
use crate::shooting::Projectile;
use crate::trace::{Forest, Line};
use crate::vector::V;
use crate::wild::Kind;
use crate::world::World;

pub struct Range {
    pub forest: Forest,
    pub bucks: Pictures,
    pub does: Pictures,
    pub foxes: Option<Pictures>,
    pub crows: Option<Pictures>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Struck {
    Ground,
    Trunk,
    Deer { index: usize, vital: bool },
    /// One of [`World::wild`].
    Wild { index: usize },
}

/// Where a projectile ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Impact {
    pub at: V,
    pub what: Struck,
}

impl Range {
    /// The first thing on the way from one place to another, both in animals' units. Deer are
    /// flat pictures that face the player, who looks in the direction `looking` (a heading).
    pub fn trace(&self, world: &World, from: V, to: V, looking: f64) -> Option<Impact> {
        let line = Line { from: from.map(|v| v * 8.0), to: to.map(|v| v * 8.0) };
        let mut first: Option<(f64, Struck)> = None;
        let mut meet = |t: f64, what| {
            if first.is_none_or(|f| t < f.0) {
                first = Some((t, what));
            }
        };
        if let Some(t) = world.ground.as_ref().and_then(|g| g.hit(&line)) {
            meet(t, Struck::Ground);
        }
        if let Some((t, _)) = self.forest.hit(&line) {
            meet(t, Struck::Trunk);
        }
        let player = world.sources[0].position;
        for (index, d) in world.deer.iter().enumerate() {
            let pictures = if d.male { &self.bucks } else { &self.does };
            let Some((picture, mirrored)) = pictures.of(d.shown, d.picture, view(d.position, d.facing, player)) else { continue };
            if let Some(hit) = picture.hit(&line, d.position.map(|v| v * 8.0), d.scale, looking, mirrored) {
                meet(hit.at, Struck::Deer { index, vital: hit.vital });
            }
        }
        for (index, w) in world.wild.iter().enumerate() {
            let Some(pictures) = (match w.kind {
                Kind::Fox => self.foxes.as_ref(),
                Kind::Crow => self.crows.as_ref(),
                Kind::BigFoot => None,
            }) else {
                continue;
            };
            let Some((picture, mirrored)) = pictures.of(w.clip, w.picture, view(w.position, w.facing, player)) else {
                continue;
            };
            if let Some(hit) = picture.hit(&line, w.position.map(|v| v * 8.0), w.scale, looking, mirrored) {
                meet(hit.at, Struck::Wild { index });
            }
        }
        first.map(|(t, what)| Impact { at: line.at(t).map(|v| v / 8.0), what })
    }

    /// Everything in the air flies on for a tick. What strikes something is gone, and a deer
    /// struck is hurt (0x444e40, 0x445400).
    pub fn fly(&self, world: &mut World, shots: &mut Vec<Projectile>, seconds: f64, looking: f64) -> Vec<Impact> {
        let mut impacts = Vec::new();
        shots.retain_mut(|p| {
            let from = p.fly(seconds, world.wind.now);
            if let Some(hit) = self.trace(world, from, p.position, looking) {
                match hit.what {
                    Struck::Deer { index, vital } => world.hit(index, vital, p.energy()),
                    Struck::Wild { index } => world.wild[index].hit(),
                    Struck::Ground | Struck::Trunk => {}
                }
                impacts.push(hit);
                return false;
            }
            // Nothing flies on outside of the map.
            [p.position[0], p.position[2]].iter().all(|v| (0.0..crate::spawn::MAP).contains(v))
        });
        impacts
    }
}
