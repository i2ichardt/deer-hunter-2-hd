//! Pictures of one deer that moves, from its side, and how well it does so:
//! deer_movie GAME MAP OUT WHAT FEET [SECONDS]. WHAT is walk, feed, flee, stop, shot, down or hurt. OUT gets
//! a picture for each thirtieth of a second. Without pictures (OUT is -) it only measures.
//! WHAT can also be clipN: every picture of that clip, seen from the side.

use dh2_formats::export;
use dh2_game::deer::State;
use dh2_game::gait;
use dh2_preview::deer::{Presence, hooves, moment, soles};
use dh2_preview::render::{Camera, Quality, Renderer};
use dh2_preview::scene::Any;
use dh2_preview::{Place, model, open};
use glam::{Vec2, Vec3};
use std::path::Path;

fn main() -> Any<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [game, map, out, what, feet, rest @ ..] = &a[..] else { return Err("GAME MAP OUT WHAT FEET [SECONDS]".into()) };
    let (feet, seconds) = (feet.parse::<f32>()?, rest.first().map_or(Ok(6.0), |s| s.parse::<f32>())?);
    let m = model().ok_or("there are no deer")?;
    let seed = std::env::var("DH2_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    let Place { mut scene, cam, herd } = open(Path::new(game), map, Some(&m), seed)?;
    if let Some(clip) = what.strip_prefix("clip") {
        let clip = clip.parse()?;
        scene.plants.clear();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let (mut r, _) = Renderer::new(&instance, None, None, scene, Some(&m), Quality::High)?;
        std::fs::create_dir_all(out)?;
        let count = (m.length(clip) * 30.0).round() as usize;
        // Low, to see its belly.
        let angle = std::env::var("DH2_ANGLE").ok().and_then(|s| s.parse().ok()).unwrap_or(0.0_f32);
        let at = Vec2::new(cam.eye.x, cam.eye.y);
        for f in 0..=count {
            let mut all = moment(&m, r.scene(), clip, f as f32 / 30.0, at, angle);
            // Above the grass.
            all.iter_mut().flat_map(|d| &mut d.bones).for_each(|b| b.w_axis.z += 12.0);
            let v = Vec3::new(at.x, at.y, r.scene().ground(at.x, at.y) + 25.0);
            let eye = v + Vec3::new(0.0, -feet * 8.0, -4.0);
            let p = r.picture((960, 540), &Camera::new(eye, 90_f32.to_radians(), (4.0 / (feet * 8.0)).atan()), &all, 0.0)?;
            export::png(&Path::new(out).join(format!("{f:04}.png")), 960, 540, &p)?;
        }
        return Ok(());
    }
    let mut h = herd.ok_or("there are no deer")?;
    // Far from everybody.
    let me = Vec2::new(cam.eye.x, cam.eye.y);
    let dt = 1.0 / 60.0;
    let mut one = None;
    // Until one of them is about to do it.
    for _ in 0..60 * 900 {
        h.step(&m, dt, me, Presence::default());
        one = (0..h.len()).find(|&i| {
            let d = &h.world.deer[i];
            match what.as_str() {
                "walk" | "hurt" => d.clip == gait::STEP && d.state == State::Forage,
                "feed" => d.clip == gait::HEAD_DOWN,
                "stop" => d.clip == gait::WALK,
                "down" | "flee" | "shot" => d.clip == gait::STAND && d.state == State::Forage && d.male,
                _ => false,
            }
        });
        if one.is_some() {
            break;
        }
    }
    let i = one.ok_or("no deer does that")?;
    let (_, yaw) = h.place(i);
    // Nothing stands between.
    scene.plants.clear();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let mut r = if out == "-" { None } else { Some(Renderer::new(&instance, None, None, scene, Some(&m), Quality::High)?.0) };
    let ground = r.is_none().then(|| open(Path::new(game), map, None, seed)).transpose()?.map(|p| p.scene);
    if out != "-" {
        std::fs::create_dir_all(out)?;
    }
    let mut side = yaw;
    let mut before: Option<[Vec<(Vec3, f32)>; 4]> = None;
    let (mut slid, mut stood, mut sunk) = (0.0_f32, 0.0_f32, 0.0_f32);
    for f in 0..(seconds * 60.0) as usize {
        let t = f as f32 * dt;
        if (t - 1.0).abs() < dt / 2.0 {
            match what.as_str() {
                "flee" => h.world.spook(i, false),
                // Dead at once.
                "shot" => (0..40).for_each(|_| h.world.hit(i, true, 3000.0)),
                "hurt" => h.world.hit(i, false, 20.0),
                "down" => h.world.spook(i, false),
                _ => (),
            }
        }
        if what == "down" && (t - 4.0).abs() < dt / 2.0 {
            (0..40).for_each(|_| h.world.hit(i, true, 3000.0));
        }
        h.step(&m, dt, me, Presence::default());
        let s = r.as_ref().map(|r| r.scene()).or(ground.as_ref()).unwrap();
        let (_, clip, _, low) = hooves(&m, s, &h)[i];
        let now = soles(&m, s, &h, i);
        let d = &h.world.deer[i];
        let pace = Vec2::new(d.step[0] as f32, d.step[2] as f32).length() * 160.0;
        let mut slide = [0.0; 4];
        if let Some(old) = &before {
            for k in 0..4 {
                // The part of the sole on the ground that moves least: a hoof may roll.
                let old: &Vec<(Vec3, f32)> = &old[k];
                let least = now[k].iter().zip(old).filter(|(a, b)| a.1 < 0.35 && b.1 < 0.35).map(|(a, b)| (a.0 - b.0).truncate().length()).min_by(f32::total_cmp);
                if let Some(least) = least {
                    slide[k] = least * 60.0;
                    slid += slide[k] * dt;
                    stood += dt;
                }
                sunk = sunk.max(-low[k]);
            }
        }
        before = Some(now);
        println!("{t:.2} {clip:6} game {:2} {:?}.{} pace {pace:5.1} low {:5.1} {:5.1} {:5.1} {:5.1} slides {:3.0} {:3.0} {:3.0} {:3.0}", d.clip, d.state, d.sub, low[0], low[1], low[2], low[3], slide[0], slide[1], slide[2], slide[3]);
        if let Some(r) = &mut r {
            // Beside it, and turning with it slowly.
            let (eye, yaw) = h.place(i);
            let turn = yaw - side;
            side += turn.sin().atan2(turn.cos()) * 0.02;
            if f % 2 == 0 {
                let far = feet * 8.0;
                let d = Vec2::from_angle(side + 1.3);
                let q = eye + d * far;
                let g = r.scene().ground(q.x, q.y).max(r.scene().ground(eye.x, eye.y) - 4.0) + 17.0;
                let v = Vec3::new(eye.x, eye.y, r.scene().ground(eye.x, eye.y) + 13.0) - Vec3::new(q.x, q.y, g);
                let cam = Camera::new(Vec3::new(q.x, q.y, g), (-d).to_angle(), v.z.atan2(far));
                let all = h.drawn(&m, r.scene());
                let p = r.picture((960, 540), &cam, &all, t)?;
                export::png(&Path::new(out).join(format!("{:04}.png", f / 2)), 960, 540, &p)?;
            }
        }
    }
    println!("{what}: hooves on the ground slide {:.1} units a second on average, and sink {sunk:.1} at most", slid / stood.max(dt));
    Ok(())
}
