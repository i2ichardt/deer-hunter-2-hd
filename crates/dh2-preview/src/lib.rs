//! The maps of Deer Hunter II with modern graphics: what to draw, and how.

pub mod critters;
pub mod deer;
pub mod decks;
pub mod gait;
pub mod held;
pub mod holes;
pub mod grown;
pub mod render;
pub mod rooms;
pub mod scene;
pub mod tracks;
pub mod trees;
pub mod truck;
pub mod wild;

use deer::{Herd, Model};
use dh2_game::deer::{Season, Time};
use glam::Vec3;
use render::Camera;
use scene::{Any, Scene};
use std::path::{Path, PathBuf};

/// Height of the hunter's eyes. The game has 15, but draws its deer and trucks half as large again
/// as people: a truck is 26 high.
pub const EYES: f32 = 22.0;

/// Beside the truck, looking at it from the most open side, where no rise of the ground hides it.
pub fn start(s: &Scene) -> Camera {
    use glam::Vec2;
    let at = s.truck.map_or(Vec2::splat(32768.0), |t| t.0);
    let near: Vec<(Vec2, f32)> = s
        .plants
        .iter()
        .map(|p| (Vec2::new(p.1.pos[0], p.1.pos[1]), p.1.size))
        .filter(|p| p.1 > 12.0 && p.0.distance(at) < 900.0)
        .collect();
    // The middle of the truck, and how high the line from the eyes to its lower half runs over the ground.
    let middle = s.ground(at.x, at.y) + 13.0;
    let eyes = |p: Vec2| s.ground(p.x, p.y) + EYES;
    let hidden = |yaw: f32| {
        let p = at - Vec2::from_angle(yaw) * 260.0;
        let over = |i: i32| {
            let (t, q) = (i as f32 / 16.0, p.lerp(at, i as f32 / 16.0));
            eyes(p) + (middle - 5.0 - eyes(p)) * t - s.ground(q.x, q.y)
        };
        let least = (1..14).map(over).fold(f32::MAX, f32::min);
        // Nor does one stand far above or below it.
        (7.0 - least).max(0.0) * 25.0 + ((eyes(p) - middle).abs() - 40.0).max(0.0) * 4.0
    };
    let room = |yaw: &f32| {
        let (p, d) = (at - Vec2::from_angle(*yaw) * 260.0, Vec2::from_angle(*yaw));
        let clear = |(q, size): &(Vec2, f32)| {
            let along = (*q - p).dot(d).clamp(0.0, 260.0);
            (p + d * along).distance(*q) - size * 0.2
        };
        near.iter().map(clear).fold(400.0, f32::min) - hidden(*yaw)
    };
    let yaws = (0..48).map(|i| i as f32 * std::f32::consts::TAU / 48.0);
    let yaw = yaws.max_by(|a, b| room(a).total_cmp(&room(b))).unwrap_or(0.0);
    let p = at - Vec2::from_angle(yaw) * 260.0;
    // Level ground is seen as ever; on a slope one looks up or down to the truck.
    let up = ((middle - s.ground(p.x, p.y) - 13.0) / 260.0).atan().clamp(-0.5, 0.5);
    Camera::new(Vec3::new(p.x, p.y, eyes(p)), yaw, 0.03 + up)
}

/// The deer's model, from the folder beside the program. Without it there are no deer.
pub fn model() -> Option<Model> {
    let (model, why) = model_or_why();
    why.iter().for_each(|w| eprintln!("{w}"));
    model
}

/// The same, and what the player should know about what is missing.
pub fn model_or_why() -> (Option<Model>, Option<String>) {
    let beside = |name: &str| std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join(name))).unwrap_or_else(|| name.into());
    let dir = std::env::var_os("DH2_DEER").map_or_else(|| beside("deer"), PathBuf::from);
    let mut m = match Model::load(&dir) {
        Ok(m) => m,
        Err(e) => return (None, Some(format!("{e}, so there are no deer"))),
    };
    // The other animals are among the new assets, but the original version shows them too.
    let new = std::env::var_os("DH2_ASSETS").map_or_else(|| beside("assets"), PathBuf::from);
    let why = wild::load(&mut m, &new.join("animals")).err().map(|e| format!("{e}, so there are no foxes and crows"));
    let why = why.or_else(|| critters::load(&mut m, &new.join("animals")).err().map(|e| format!("{e}, so there are no squirrels and birds")));
    (Some(m), why)
}

pub struct Place {
    pub scene: Scene,
    pub cam: Camera,
    pub herd: Option<Herd>,
}

pub fn open(game: &Path, name: &str, model: Option<&Model>, seed: u32) -> Any<Place> {
    open_at(game, name, model, seed, Season::Early, Time::Morning)
}

/// The same at some time of the year and the day.
pub fn open_at(game: &Path, name: &str, model: Option<&Model>, seed: u32, season: Season, time: Time) -> Any<Place> {
    let (mut files, map) = scene::open(game, name)?;
    let scene = Scene::load(&mut files, &map, name)?;
    let cam = start(&scene);
    let at = glam::Vec2::new(cam.eye.x, cam.eye.y);
    let mut herd = model.map(|m| Herd::new(m, &mut files, game, &map, at, seed, season, time)).transpose()?;
    if let Some(h) = &mut herd {
        h.set_obstacles(scene.walls.clone(), trunks(&scene).chain(things(&scene)));
    }
    Ok(Place { scene, cam, herd })
}

/// Looks at deer `i` from `far` away, from the side with the clearest view.
pub fn before(s: &Scene, herd: &Herd, i: usize, far: f32) -> Camera {
    use glam::Vec2;
    let (at, facing) = herd.place(i);
    let near: Vec<(Vec2, f32)> = s.plants.iter().map(|p| (Vec2::new(p.1.pos[0], p.1.pos[1]), p.1.size)).filter(|p| p.0.distance(at) < far + 200.0).collect();
    let mut best = (f32::MIN, Camera::new(Vec3::ZERO, 0.0, 0.0));
    for k in 0..48 {
        let yaw = k as f32 * std::f32::consts::TAU / 48.0;
        let d = Vec2::from_angle(yaw);
        let p = at - d * far;
        let eye = Vec3::new(p.x, p.y, s.ground(p.x, p.y) + EYES);
        let target = Vec3::new(at.x, at.y, s.ground(at.x, at.y) + 14.0);
        let mut room = 60.0_f32;
        for (q, size) in &near {
            let along = (*q - p).dot(d).clamp(0.0, far);
            room = room.min((p + d * along).distance(*q) - size * if *size > 60.0 { 0.2 } else { 0.5 });
        }
        for t in 1..16 {
            let q = eye.lerp(target, t as f32 / 16.0);
            room = room.min((q.z - s.ground(q.x, q.y)) * 6.0);
        }
        // Rather from its side.
        room += (yaw - facing).sin().abs() * 15.0;
        if room > best.0 {
            let v = target - eye;
            best = (room, Camera::new(eye, yaw, v.z.atan2(far)));
        }
    }
    best.1
}

/// Where the trunks of a scene stand, and how thick they are.
pub fn trunks(s: &Scene) -> impl Iterator<Item = (glam::Vec2, f32)> + '_ {
    let hard = |p: &&(usize, scene::Instance)| p.1.size > 60.0 && !s.soft_kinds[p.0];
    s.plants.iter().filter(hard).map(|(_, p)| (glam::Vec2::new(p.pos[0], p.pos[1]), p.size * 0.02))
}

/// Boulders, fences, logs and the like, each as a row of trunks along its longer side. Not what
/// animals step over, nor the buildings, which they go around as a whole.
fn things(s: &Scene) -> Vec<(glam::Vec2, f32)> {
    use glam::Vec2;
    const OVER: f32 = 6.0;
    let mut all = Vec::new();
    for (n, (range, o)) in s.objects.iter().enumerate() {
        let at = Vec2::new(o.pos[0], o.pos[1]);
        if o.turns() || s.insides.contains(&n) || s.flats.iter().any(|f| f.1 == n) || s.walls.iter().any(|w| w.out(at) != at) {
            continue;
        }
        let lift = o.pos[2] - s.ground(at.x, at.y);
        let high = s.vertices[range.start as usize..range.end as usize].iter().filter(|v| v.pos[2] * o.size + lift > OVER);
        let (low, high) = high.map(|v| Vec2::new(v.pos[0], v.pos[1]) * o.size).fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p), b.max(p)));
        if low.x > high.x {
            continue;
        }
        let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
        let (long, thick) = (half.max_element(), half.min_element().max(1.0));
        let along = if half.x > half.y { Vec2::X } else { Vec2::Y } * (long - thick);
        let count = ((long - thick) * 2.0 / (thick + 4.0)).ceil().max(0.0) as usize;
        let place = |k: usize| middle + along * if count == 0 { 0.0 } else { k as f32 * 2.0 / count as f32 - 1.0 };
        all.extend((0..=count).map(|k| (at + Vec2::from_angle(o.angle).rotate(place(k)), thick)));
    }
    all
}

/// Moves somebody who walked into a trunk to its edge.
pub fn past_trunks(s: &Scene, mut at: glam::Vec2) -> glam::Vec2 {
    for (_, p) in s.plants.iter().filter(|p| p.1.size > 60.0 && !s.soft_kinds[p.0]) {
        let (d, room) = (at - glam::Vec2::new(p.pos[0], p.pos[1]), p.size * 0.02 + 7.0);
        if d.length_squared() < room * room {
            at += d.normalize_or(glam::Vec2::X) * (room - d.length());
        }
    }
    at
}
