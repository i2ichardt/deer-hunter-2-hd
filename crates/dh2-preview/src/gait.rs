//! How a deer's body gets from one movement to the next, and where its feet stand.
//!
//! The clips are movements on the spot. What is between the pose that is shown and the one a clip
//! has runs out like a spring ([`Rest`]), so that nothing jumps when the clip changes. A foot
//! that a clip puts down stays where it is until the clip lifts it ([`Feet`]), and the leg bends
//! to reach it.

use crate::deer::{Joint, Rig};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

/// The joints of each leg from the shoulder or the hip on: the last one is above the hoof.
const LEGS: [[usize; 4]; 4] = [[13, 14, 15, 16], [18, 19, 20, 21], [26, 27, 28, 29], [22, 23, 24, 25]];
/// How high the last joint is over the ground in a deer that stands.
const ANKLE: f32 = 0.062;

/// A critically damped spring: goes back to 0 without swinging.
fn ease(x: Vec3, v: Vec3, quick: f32, dt: f32) -> (Vec3, Vec3) {
    let (k, e) = (v + x * quick, (-quick * dt).exp());
    ((x + k * dt) * e, (v - k * quick * dt) * e)
}

/// Follows something that moves, without a jump in its speed.
pub fn follow(at: &mut Vec2, speed: &mut Vec2, to: Vec2, quick: f32, dt: f32) {
    let (x, v) = ease((*at - to).extend(0.0), speed.extend(0.0), quick, dt);
    (*at, *speed) = (to + x.truncate(), v.truncate());
}

/// What is left of the pose before, for each joint: how far it is away, how it is turned, how
/// much larger it is, and how fast the first two change.
#[derive(Default)]
pub struct Rest {
    joints: Vec<[Vec3; 5]>,
    quick: f32,
}

fn turned(from: Quat, to: Quat) -> Vec3 {
    let q = to * from.inverse();
    (if q.w < 0.0 { -q } else { q }).to_scaled_axis()
}

impl Rest {
    /// The clip changes: from the poses that were shown last and `dt` before, to one that goes
    /// from `new` to `next` in that time.
    pub fn start(&mut self, last: &[Joint], shown: &[Joint], new: &[Joint], next: &[Joint], dt: f32, quick: f32) {
        self.quick = quick;
        let dt = dt.max(0.001);
        let limit = |v: Vec3, most: f32| v.clamp_length_max(most);
        self.joints = shown
            .iter()
            .zip(last)
            .zip(new.iter().zip(next))
            .map(|((s, l), (n, m))| {
                let v = (s.at - l.at - (m.at - n.at)) / dt;
                let w = (turned(l.turn, s.turn) - turned(n.turn, m.turn)) / dt;
                [s.at - n.at, turned(n.turn, s.turn), s.size - n.size, limit(v, 3.0), limit(w, 4.0)]
            })
            .collect();
    }

    /// A blow: the body goes down and one of its ends up.
    pub fn jolt(&mut self, down: f32, tip: f32) {
        if let Some([.., v, w]) = self.joints.first_mut() {
            v.z -= down;
            w.y += tip;
        }
    }

    /// The clip's pose with what is left of the one before.
    pub fn add(&mut self, dt: f32, pose: Vec<Joint>) -> Vec<Joint> {
        let quick = self.quick;
        for [x, r, s, v, w] in &mut self.joints {
            (*x, *v) = ease(*x, *v, quick, dt);
            (*r, *w) = ease(*r, *w, quick, dt);
            *s *= (-quick * dt).exp();
        }
        let mut all = pose;
        for (j, [x, r, s, ..]) in all.iter_mut().zip(&self.joints) {
            *j = Joint { at: j.at + *x, turn: Quat::from_scaled_axis(*r) * j.turn, size: j.size + *s };
        }
        all
    }
}

/// When each foot stands in a clip, picture by picture, and how fast the ground goes by under
/// it, in parts of the deer's size a second.
#[derive(Default)]
pub struct Steps {
    down: Vec<[bool; 4]>,
    /// How much higher a foot has to be that isn't down, so that it doesn't drag.
    lift: Vec<[f32; 4]>,
    pub pace: f32,
}

impl Steps {
    /// Of a clip that walks or runs.
    pub fn of(rig: &Rig, clip: usize) -> Steps {
        let bones = rig.parents.len();
        let count = rig.clips[clip].len() / bones;
        let feet: Vec<[Vec3; 4]> = (0..count)
            .map(|f| {
                let g = joints(rig, &rig.clips[clip][f * bones..(f + 1) * bones], Mat4::IDENTITY);
                LEGS.map(|l| g[l[3]].w_axis.truncate())
            })
            .collect();
        let speed = |f: usize, k: usize| {
            let f = f.min(count - 2);
            (feet[f + 1][k].x - feet[f][k].x) * 30.0
        };
        let low = |f: usize, k: usize| feet[f][k].z < ANKLE + 0.03;
        // The middle speed of all feet that go back near the ground.
        let mut back: Vec<f32> = (0..count - 1).flat_map(|f| (0..4).map(move |k| (f, k))).filter(|&(f, k)| low(f, k)).map(|(f, k)| -speed(f, k)).filter(|v| *v > 0.05).collect();
        back.sort_by(f32::total_cmp);
        let pace = back.get(back.len() / 2).copied().unwrap_or(1.0);
        let down: Vec<[bool; 4]> = (0..count).map(|f| std::array::from_fn(|k| low(f, k) && speed(f, k) < -0.3 * pace)).collect();
        // The faster, the more room.
        let room = ANKLE + if pace > 1.0 { 0.075 } else { 0.03 };
        let mut lift: Vec<[f32; 4]> = (0..count).map(|f| std::array::from_fn(|k| if down[f][k] { 0.0 } else { (room - feet[f][k].z).max(0.0) })).collect();
        // Not from one picture to the next, but it is down when it is down.
        for _ in 0..2 {
            let old = lift.clone();
            for f in 0..count {
                for k in 0..4 {
                    if !down[f][k] {
                        lift[f][k] = (old[(f + count - 1) % count][k] + 2.0 * old[f][k] + old[(f + 1) % count][k]) / 4.0;
                    }
                }
            }
        }
        Steps { down, lift, pace }
    }

    fn lifts(&self, seconds: f32) -> [f32; 4] {
        let last = self.lift.len().saturating_sub(1);
        let f = (seconds * 30.0).max(0.0);
        let get = |i: usize| self.lift.get(i.min(last)).copied().unwrap_or_default();
        let (a, b) = (get(f as usize), get(f as usize + 1));
        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f.fract())
    }

    fn at(&self, seconds: f32) -> [bool; 4] {
        let f = (seconds * 30.0 + 0.5) as usize;
        self.down.get(f.min(self.down.len().saturating_sub(1))).copied().unwrap_or([true; 4])
    }
}

/// How a clip uses its feet.
pub enum Use<'a> {
    /// It walks or runs, and is this far.
    Steps(&'a Steps, f32),
    /// All feet stand, but it may lift one to paw.
    Stand,
    /// It lies, or falls.
    None,
}

#[derive(Clone, Copy, Default)]
struct Foot {
    /// Where it stands in the world.
    stands: Option<Vec2>,
    /// How far from the clip's place it is shown, in the world, and how fast that changes.
    off: Vec2,
    speed: Vec2,
    /// It is on its way to a better place: from where, and how much of the way it has gone.
    way: Option<(Vec2, f32)>,
    lift: f32,
}

/// The four feet of a deer.
#[derive(Clone, Default)]
pub struct Feet {
    all: [Foot; 4],
    /// How much of all this counts: nothing for a deer that lies.
    much: f32,
}

impl Feet {
    /// `place` is where the model stands, and `size` how large it is.
    pub fn step(&mut self, rig: &Rig, pose: &[Joint], place: Mat4, size: f32, what: Use, dt: f32) {
        let g = joints(rig, pose, place);
        let lifts = match what {
            Use::Steps(s, t) => s.lifts(t),
            _ => [0.0; 4],
        };
        let (down, stand) = match what {
            Use::Steps(s, t) => (s.at(t), false),
            Use::Stand => ([true; 4], true),
            Use::None => ([false; 4], false),
        };
        let much = if matches!(what, Use::None) { 0.0 } else { 1.0 };
        self.much += (much - self.much).clamp(-dt * 6.0, dt * 4.0);
        let mut busy = self.all.iter().any(|f| f.way.is_some());
        for (k, foot) in self.all.iter_mut().enumerate() {
            let joint = g[LEGS[k][3]].w_axis.truncate();
            let high = place.inverse().transform_point3(joint).z;
            let at = joint.truncate();
            // One that paws is lifted by the clip itself.
            let down = down[k] && (!stand || high < ANKLE + 0.035);
            foot.lift = lifts[k] * size;
            if let Some((from, part)) = &mut foot.way {
                *part += dt / 0.3;
                if *part >= 1.0 || !stand {
                    foot.way = None;
                    foot.stands = (stand && down).then_some(at);
                } else {
                    let t = *part * *part * (3.0 - 2.0 * *part);
                    foot.lift = (*part * std::f32::consts::PI).sin() * 0.06 * size;
                    let to = from.lerp(at, t) - at;
                    (foot.speed, foot.off) = ((to - foot.off) / dt.max(0.001), to);
                    continue;
                }
            }
            if down {
                let spot = *foot.stands.get_or_insert(at + foot.off);
                let off = spot - at;
                let far = off.length() / size;
                if stand && far > 0.025 && !busy {
                    // It isn't where it should be: takes a step there.
                    foot.way = Some((spot, 0.0));
                    (foot.off, foot.speed, busy) = (off, Vec2::ZERO, true);
                    continue;
                }
                // A leg reaches only so far.
                if far < 0.17 {
                    (foot.speed, foot.off) = ((off - foot.off) / dt.max(0.001), off);
                    continue;
                }
                foot.stands = None;
            }
            foot.stands = None;
            foot.speed = foot.speed.clamp_length_max(3.0 * size);
            follow(&mut foot.off, &mut foot.speed, Vec2::ZERO, if stand { 10.0 } else { 14.0 }, dt);
        }
    }

    /// Bends the legs so that the feet are where they stand, on this ground: takes and gives
    /// where all joints are.
    pub fn reach(&self, g: &mut [Mat4], place: Mat4, size: f32, ground: impl Fn(Vec2) -> f32) {
        let back = place.inverse();
        for (leg, foot) in LEGS.iter().zip(&self.all) {
            let joint = g[leg[3]].w_axis.truncate();
            let high = back.transform_point3(joint).z;
            let to = joint.truncate() + foot.off;
            // Near the ground it follows it, high above it the body.
            let near = 1.0 - ((high - 0.12) / 0.15).clamp(0.0, 1.0);
            let level = place.transform_point3(back.transform_point3(joint) * Vec3::new(1.0, 1.0, 0.0)).z;
            let up = (ground(to) - 0.02 * size - level).clamp(-0.15 * size, 0.15 * size) * near + foot.lift;
            let mut to = joint + Vec3::new(foot.off.x, foot.off.y, up) * self.much;
            // No leg goes into the ground, also not when it lands or falls.
            to.z = to.z.max(ground(to.truncate()) + 0.035 * size);
            bend(g, leg, to);
        }
    }
}

/// Where each joint is, and how it is turned.
pub fn joints(rig: &Rig, pose: &[Joint], place: Mat4) -> Vec<Mat4> {
    let mut all: Vec<Mat4> = Vec::with_capacity(pose.len());
    for (j, &p) in pose.iter().zip(&rig.parents) {
        let own = Mat4::from_scale_rotation_translation(j.size, j.turn, j.at);
        all.push(if p < 0 { place * own } else { all[p as usize] * own });
    }
    all
}

/// Turns joints around a point.
fn around(g: &mut [Mat4], which: &[usize], point: Vec3, turn: Quat) {
    let m = Mat4::from_translation(point) * Mat4::from_quat(turn) * Mat4::from_translation(-point);
    which.iter().for_each(|&i| g[i] = m * g[i]);
}

/// Bends a leg in its second joint and turns it in its first, so that the last one gets to `to`.
fn bend(g: &mut [Mat4], leg: &[usize; 4], to: Vec3) {
    let at = |g: &[Mat4], i: usize| g[i].w_axis.truncate();
    let (a, b, e) = (at(g, leg[0]), at(g, leg[1]), at(g, leg[3]));
    if to.distance_squared(e) < 1e-6 {
        return;
    }
    let (upper, lower) = (a.distance(b), b.distance(e));
    let far = to.distance(a).clamp((upper - lower).abs() * 1.05, (upper + lower) * 0.997);
    let (p, q) = (a - b, e - b);
    let side = p.cross(q).normalize_or_zero();
    if side == Vec3::ZERO || upper < 1e-3 || lower < 1e-3 {
        return;
    }
    let toe = Mat3::from_mat4(g[leg[3]]);
    let want = ((upper * upper + lower * lower - far * far) / (2.0 * upper * lower)).clamp(-1.0, 1.0).acos();
    around(g, &leg[1..], b, Quat::from_axis_angle(side, want - p.angle_between(q)));
    let e = at(g, leg[3]);
    around(g, leg, a, Quat::from_rotation_arc((e - a).normalize(), (to - a).normalize()));
    // The hoof stays as flat as it was.
    let e = at(g, leg[3]);
    g[leg[3]] = Mat4::from_mat3(toe);
    g[leg[3]].w_axis = e.extend(1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leg_reaches_where_it_should() {
        let mut g = vec![Mat4::from_translation(Vec3::new(0.0, 0.0, 10.0)), Mat4::from_translation(Vec3::new(1.0, 0.0, 6.0)), Mat4::from_translation(Vec3::new(0.5, 0.0, 3.0)), Mat4::from_translation(Vec3::new(0.0, 0.0, 0.5))];
        let to = Vec3::new(1.0, 0.4, 1.0);
        bend(&mut g, &[0, 1, 2, 3], to);
        assert!((g[3].w_axis.truncate() - to).length() < 1e-3, "{}", g[3].w_axis);
        assert!((g[1].w_axis.truncate().distance(g[0].w_axis.truncate()) - 17f32.sqrt()).abs() < 1e-3);
        // Too far away: it stretches as far as it can.
        bend(&mut g, &[0, 1, 2, 3], Vec3::new(30.0, 0.0, 0.0));
        assert!(g.iter().all(|m| m.is_finite()));
    }

    #[test]
    fn what_is_left_of_a_pose_runs_out() {
        let j = |x: f32, a: f32| vec![Joint { at: Vec3::X * x, turn: Quat::from_rotation_y(a), size: Vec3::ONE }];
        let mut r = Rest::default();
        r.start(&j(0.9, 0.0), &j(1.0, 0.5), &j(0.0, 0.0), &j(0.0, 0.0), 0.01, 10.0);
        // It starts where the old one was, and goes on in the same direction for a moment.
        let first = r.add(0.001, j(0.0, 0.0));
        assert!((first[0].at.x - 1.0).abs() < 0.02);
        let last = (0..200).map(|_| r.add(0.01, j(0.0, 0.0))).last().unwrap();
        assert!(last[0].at.length() < 1e-3 && last[0].turn.angle_between(Quat::IDENTITY) < 1e-2);
    }
}
