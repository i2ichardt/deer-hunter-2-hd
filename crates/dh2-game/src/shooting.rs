//! Weapons, and the flight of what they fire.

use crate::vector::*;
use crate::world::Source;
use crate::{Rand, fraction};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weapon {
    pub name: &'static str,
    /// Twice this many units a second at the start.
    pub speed: f64,
    pub mass: f64,
    /// Speed lost each second. The wind moves a projectile more, the higher this is.
    pub drag: f64,
    pub recoil: i32,
    pub projectiles: u32,
    /// How far the sight is off at the most, to the side and up or down: drawn anew for a shot.
    pub off: [f64; 2],
    /// How far each projectile strays from that, besides [`STRAY`].
    pub scatter: f64,
    /// How much a shot alarms the deer.
    pub noise: f64,
    pub movement: f64,
}

/// Every projectile strays this much (0x44d620).
pub const STRAY: f64 = 0.001875;

const GUN: Weapon = Weapon {
    name: "",
    speed: 0.0,
    mass: 0.0,
    drag: 0.0,
    recoil: 7,
    projectiles: 1,
    off: [0.0, 0.015],
    scatter: 0.0,
    noise: 1.0,
    movement: 0.1,
};

pub const COMPOUND_BOW: Weapon =
    Weapon { name: "Compound bow", speed: 60.0, mass: 145.0, drag: 8.0, recoil: 2, noise: 0.15, movement: 0.07, ..GUN };
pub const RECURVE_BOW: Weapon = Weapon { name: "Recurve bow", speed: 50.0, off: [0.0, 0.0], noise: 0.1, ..COMPOUND_BOW };
pub const CROSSBOW: Weapon =
    Weapon { name: "Crossbow", speed: 75.0, drag: 7.0, off: [0.015, 0.015], noise: 0.175, movement: 0.06, ..COMPOUND_BOW };
pub const MAGNUM_44: Weapon =
    Weapon { name: ".44 Magnum", speed: 375.0, mass: 87.0, drag: 8.0, off: [0.015, 0.015], ..GUN };
pub const RIFLE_243: Weapon = Weapon { name: ".243 rifle", speed: 888.0, mass: 58.0, drag: 2.92, movement: 0.2, ..GUN };
pub const RIFLE_3006: Weapon = Weapon {
    name: ".30-06 rifle",
    speed: 873.0,
    mass: 64.0,
    drag: 3.25,
    recoil: 8,
    off: [0.015, 0.015],
    movement: 0.05,
    ..GUN
};
pub const AUTO_SHOTGUN: Weapon = Weapon { name: "Automatic shotgun", speed: 360.0, mass: 10.0, drag: 3.0, ..GUN };
pub const PUMP_SHOTGUN: Weapon =
    Weapon { name: "Pump shotgun", recoil: 6, projectiles: 8, scatter: 0.01, ..AUTO_SHOTGUN };

/// 0x421bb0
pub const FLINTLOCK: Weapon =
    Weapon { name: "Flintlock", speed: 333.0, mass: 58.0, drag: 4.0, recoil: 8, movement: 0.2, ..GUN };

pub const WEAPONS: [Weapon; 9] = [
    COMPOUND_BOW,
    RECURVE_BOW,
    CROSSBOW,
    MAGNUM_44,
    RIFLE_243,
    RIFLE_3006,
    AUTO_SHOTGUN,
    PUMP_SHOTGUN,
    FLINTLOCK,
];

/// Any number from `-most` to `most` (0x418650).
fn either_way(most: f64, rand: &mut Rand) -> f64 {
    if most > 0.0 { -most + 2.0 * most * fraction(rand) } else { 0.0 }
}

impl Weapon {
    /// How far off the next shot is going to be (0x44d520).
    pub fn draw(&self, rand: &mut Rand) -> [f64; 2] {
        let up = either_way(self.off[1], rand);
        [either_way(self.off[0], rand), up]
    }

    /// What leaves the weapon at a shot (0x44d620). `direction` is where the sight points,
    /// `facing` where the hunter looks, and `off` is from [`Weapon::draw`].
    pub fn fire(&self, from: V, direction: V, facing: V, off: [f64; 2], rand: &mut Rand) -> Vec<Projectile> {
        let aim = unit(add(direction, seen_from([off[0], 0.0, 0.0], facing)));
        let aim = unit(add(aim, seen_from([0.0, off[1], 0.0], facing)));
        (0..self.projectiles)
            .map(|_| {
                let side = either_way(self.scatter + STRAY, rand);
                let up = either_way(self.scatter + STRAY, rand);
                // The scatter also has a part along the way it looks, which never varies.
                let stray = seen_from([side, up, self.scatter], facing);
                // The original leaves out the third part, so shots scatter less to the side
                // when looking east or west.
                let aim = unit(add(aim, [stray[0], 0.0, 0.0]));
                let aim = unit(add(aim, [0.0, stray[1], 0.0]));
                Projectile {
                    position: from,
                    velocity: scale(aim, self.speed * 2.0),
                    fall: [0.0, -1.0, 0.0],
                    mass: self.mass,
                    drag: self.drag,
                    top_speed: self.speed * 2.0,
                }
            })
            .collect()
    }

    /// What the deer can hear of a shot (0x44db30).
    pub fn sound(&self, hunter: &mut Source) {
        hunter.noise += self.noise;
    }

    /// What they can see of the weapon being raised.
    pub fn raise(&self, hunter: &mut Source) {
        hunter.visibility += self.movement;
    }

    /// Another movement of it shows half as much (0x44e2a0), probably lowering it.
    pub fn lower(&self, hunter: &mut Source) {
        hunter.visibility += self.movement * 0.5;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projectile {
    pub position: V,
    pub velocity: V,
    /// How gravity has built up. Its size is what the original calls gravity's.
    pub fall: V,
    pub mass: f64,
    pub drag: f64,
    pub top_speed: f64,
}

impl Projectile {
    /// Flies on for a tick and returns where it came from (0x444e40 and 0x4451a0).
    pub fn fly(&mut self, seconds: f64, wind: V) -> V {
        // The wind only helps for this tick and by next to nothing.
        let mut moving = add(self.velocity, scale(wind, 0.001 / (10.0 - self.drag) * seconds));
        if length(moving) > self.top_speed {
            moving = scale(unit(moving), self.top_speed);
        }
        // Gravity starts out upwards by 1, grows to 30 in a tenth of a second and is then
        // taken away from the speed.
        self.fall[1] += seconds * 300.0;
        if length(self.fall) > 30.0 {
            self.fall = scale(unit(self.fall), 30.0);
        }
        self.velocity = sub(self.velocity, scale(self.fall, seconds));
        let speed = length(self.velocity) - self.drag * seconds;
        self.velocity = scale(unit(self.velocity), speed);
        let from = self.position;
        self.position = add(from, scale(moving, seconds));
        from
    }

    /// What it does to an animal: see [`crate::world::World::hit`] (0x445160).
    pub fn energy(&self) -> f64 {
        length(self.velocity) * self.mass * self.drag * 0.0005
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Height lost over a distance, at 30 ticks a second.
    fn drop_at(w: &Weapon, far: f64) -> f64 {
        let mut p = Weapon { off: [0.0; 2], ..*w }.fire([0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0; 2], &mut Rand(1))[0];
        p.velocity = [0.0, 0.0, w.speed * 2.0];
        while p.position[2] < far {
            p.fly(1.0 / 30.0, [0.0; 3]);
        }
        -p.position[1]
    }

    #[test]
    fn arrows_drop_far_more_than_bullets() {
        let (arrow, bullet) = (drop_at(&COMPOUND_BOW, 100.0), drop_at(&RIFLE_3006, 100.0));
        assert!(arrow > 5.0 && arrow < 15.0, "{arrow}");
        assert!(bullet < 0.2, "{bullet}");
        assert!(drop_at(&RECURVE_BOW, 100.0) > arrow);
    }

    #[test]
    fn projectiles_slow_down_and_drift() {
        let mut p = COMPOUND_BOW.fire([0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0; 2], &mut Rand(5))[0];
        p.velocity = [0.0, 0.0, 120.0];
        let energy = p.energy();
        assert!((energy - 120.0 * 145.0 * 8.0 * 0.0005).abs() < 1e-9);
        for _ in 0..30 {
            p.fly(1.0 / 30.0, [10.0, 0.0, 0.0]);
        }
        assert!((p.position[0] - 10.0 / 2.0 * 0.001 / 30.0).abs() < 1e-9);
        assert!(p.energy() < energy);
    }

    #[test]
    fn shots_stay_within_their_error() {
        let mut rand = Rand(9);
        for w in WEAPONS {
            for _ in 0..500 {
                let off = w.draw(&mut rand);
                assert!(off[0].abs() <= w.off[0] && off[1].abs() <= w.off[1]);
                let all = w.fire([0.0; 3], [0.3, 0.0, 1.0], [0.3, 0.0, 1.0], off, &mut rand);
                assert_eq!(all.len(), w.projectiles as usize);
                for p in all {
                    assert!((length(p.velocity) - w.speed * 2.0).abs() < 1e-9);
                    let cos = unit(p.velocity)[0] * unit([0.3, 0.0, 1.0])[0] + unit(p.velocity)[2] * unit([0.3, 0.0, 1.0])[2];
                    let most = (w.off[0] + w.scatter + STRAY).hypot(w.off[1] + w.scatter + STRAY);
                    assert!(cos.acos() <= most * 1.01, "{}", w.name);
                }
            }
        }
    }
}
