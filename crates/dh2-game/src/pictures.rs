//! The animals' pictures: each movement from several sides, picture after picture.

use crate::gait;
use crate::trace::Picture;
use crate::vector::*;
use dh2_formats::catalog::Resource;
use dh2_formats::export::Game;
use std::f64::consts::FRAC_PI_4;

type Any<T> = Result<T, Box<dyn std::error::Error>>;

pub const BUCK: &str = "DeerPics-Buck_Model_1--19-0";
pub const DOE: &str = "doepics-Doe_Model_1--19-0";
pub const FOX: &str = "foxpics-Fox_Model_1--19-0";
pub const CROW: &str = "crowpics-Crow_Model_1--19-0";

/// What the catalog calls the movements. The numbers it leaves out have no pictures.
const NAMES: [&str; gait::COUNT] = [
    "stand", "run", "walk", "fly", "graze", "chew", "look", "alert", "die", "", "", "stand2graze", "stand2run", "stand2walk",
    "fall",
];

#[derive(Debug, Clone, PartialEq)]
struct Shown {
    size: (u32, u32),
    feet: f64,
    vital: [f64; 4],
    mask: Vec<bool>,
    rows: u32,
}

/// All pictures of one kind of animal: movement, view, picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Pictures(Vec<Vec<Vec<Shown>>>);

/// The side from which somebody at `from` sees an animal: 0 its face, 2 one flank, 4 its back,
/// 6 the other flank (0x4096e0).
pub fn view(position: V, facing: V, from: V) -> usize {
    let angle = heading(sub(from, position)) - heading(facing);
    (angle / FRAC_PI_4).round().rem_euclid(8.0) as usize
}

/// How many pictures each movement has, in either version of the game: the new one has only the
/// numbers.
pub fn counts(game: &mut Game, model: &str) -> Any<[i32; gait::COUNT]> {
    match dh2_formats::pack::clips(game.dir(), model)? {
        Some(n) => n.try_into().map_err(|n: Vec<i32>| format!("{model} has {} movements, not {}", n.len(), gait::COUNT).into()),
        None => Ok(Pictures::load(game, model)?.counts()),
    }
}

impl Pictures {
    pub fn load(game: &mut Game, model: &str) -> Any<Pictures> {
        let Some(Resource::Model(frames)) = game.catalog.find(model).map(|i| i.resource.clone()) else {
            return Err(format!("no model is called {model}").into());
        };
        let mut all = vec![vec![Vec::new(); 8]; gait::COUNT];
        for f in &frames {
            // "2drep stand2walk3". There is also a "static" one for the map editor.
            let Some(role) = f.role.strip_prefix("2drep ").filter(|r| *r != "static") else { continue };
            let (name, side) = role.split_at(role.len() - 1);
            let clip = NAMES.iter().position(|n| *n == name).ok_or_else(|| format!("{model} has an unknown {role}"))?;
            let side: usize = side.parse()?;
            let Some(Resource::Texture(t)) = game.catalog.find(&f.item).map(|i| i.resource.clone()) else {
                return Err(format!("no texture is called {}", f.item).into());
            };
            let picture = game.texture(&f.item)?;
            // 0x45c080 keeps the outline at a quarter of the size, or half for small ones.
            let level = (if picture.width < 128 { 1 } else { 2 }).min(picture.levels.len() - 1);
            let columns = (picture.width >> level) as usize;
            let mask: Vec<bool> =
                picture.levels[level].chunks_exact(columns).rev().flatten().map(|&i| i != CLEAR).collect();
            let [top, left, bottom, right] = t.outline.map(f64::from);
            all[clip].get_mut(side.wrapping_sub(1)).ok_or("a picture from no known side")?.push(Shown {
                size: (picture.width, picture.height),
                feet: t.feet[1] as f64,
                vital: [top, left, bottom, right],
                rows: (mask.len() / columns) as u32,
                mask,
            });
        }
        Ok(Pictures(all))
    }

    /// How many pictures each movement has, for [`gait::Clips::new`].
    pub fn counts(&self) -> [i32; gait::COUNT] {
        std::array::from_fn(|c| self.0[c][0].len() as i32)
    }

    /// The picture of a movement (for deer, [`crate::deer::Deer::shown`]) from a side, and
    /// whether it is shown mirrored: most movements have only the views 0 to 4.
    pub fn of(&self, clip: usize, picture: i32, view: usize) -> Option<(Picture<'_>, bool)> {
        let sides = self.0.get(clip)?;
        let mirrored = sides[view].is_empty();
        let s = sides[if mirrored { (8 - view) % 8 } else { view }].get(picture.max(0) as usize)?;
        Some((Picture { width: s.size.0, height: s.size.1, feet: s.feet, vital: s.vital, mask: &s.mask, rows: s.rows }, mirrored))
    }
}

/// The palette entry for what isn't the animal.
const CLEAR: u8 = 253;
