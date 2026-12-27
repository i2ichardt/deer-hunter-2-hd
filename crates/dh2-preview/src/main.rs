//! dh2-preview: walks through the maps of Deer Hunter II with modern graphics.

use dh2_formats::export;
use dh2_preview::{critters, holes, wild};
use dh2_preview::deer::{self, Drawn, Herd, Model, Presence};
use glam::Vec3;
use dh2_preview::render::{Camera, Quality, Renderer, Weather};
use dh2_preview::scene::Any;
use dh2_preview::{EYES, Place, before, model, open, past_trunks};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

const HELP: &str = "\
dh2-preview GAME [MAP]                            walks through a map, e.g. MI2
dh2-preview GAME MAP --quiet                      the same, but leaves the mouse and keyboard alone
dh2-preview GAME MAP --shot OUT.png [OPTIONS]     takes a picture without a window

  --at X,Y        where to stand, in feet from the truck
  --look YAW,PITCH  in degrees
  --size W,H      of the picture
  --sun ANGLE,HEIGHT  in degrees
  --up FEET       height above the ground
  --deer N,FEET   that far from deer N of the map
  --wait SECONDS  lets the deer live for so long first
  --hooves SECONDS  prints how high the deer's hooves are, twice a second
  --truck TURN,FAR  beside the truck, so many degrees from its front
  --thing NAME,TURN,FAR,HIGH  before a thing such as the Barn, so many degrees from its front and
                  so far from its middle, and looks at a point so high. Its own feet are half as long
  --in X,Y,YAW,PITCH  in the building, in the same short feet and degrees from its middle
  --prints N      a trail of so many footprints ahead, and a deer's beside it
  --scare N,SECONDS  makes a noise, and looks at deer N that much later
  --small KIND,CLIP,COUNT  moments of a movement of the fox (0), the crow (1) or a footprint (2)
  --critter KIND,COAT,CLIP,COUNT  the same of a squirrel (0), chipmunk (1), rabbit (2) or bird (3, 4)
  --critters SECONDS,WHAT  lets the small animals live for so long, and goes near one of them, as 'bird rests'
  --row CLIP,SECONDS  every kind of deer in a row instead: clip 0 stands, 1 walks, 2 feeds,
                  3 runs, 4 falls, 5 scrapes, 6 and 7 look around, 8 jumps
  --tree NUMBER,FEET  so far from one of the trees near the truck
  --kind NAME,FEET,PITCH  so far from the first big plant of that kind near the truck, looking up so many degrees
  --strike COUNT,DEGREES,SIZE  so many shots into what is ahead, so far apart: SIZE is half a
                  bullet's width in units of 3 inches, or 0 for arrows
  --film CLIP,COUNT  so many moments of a clip side by side instead
  --quality NAME  low, medium or high
  --walk COUNT,FEET,DEGREES,SECONDS  saves so many pictures more, each so far ahead, turned
                  and later: OUT-0001.png and so on
  --original      flat pictures and no light, roughly like the 1998 game

Mouse: look    W A S D: walk    Shift: run    F: fly    N, P: next and previous map
G: go to the next deer (it stays if you stand still, and may run if you walk)
O: original look    [ ]: move the sun    = -: raise and lower it
F12: save a picture    Esc: free the mouse, then close";

const MAPS: [&str; 13] = ["GA1", "GA2", "GA3", "MI1", "MI2", "MI3", "PA1", "PA2", "PA3", "WA1", "WA2", "WA3", "Range"];
fn numbers<const N: usize>(s: &str) -> Any<[f32; N]> {
    let all = s.split(',').map(str::parse).collect::<Result<Vec<f32>, _>>()?;
    all.try_into().map_err(|_| format!("{N} numbers with commas between them are needed").into())
}

fn shot(game: &Path, map: &str, out: &Path, options: &[String]) -> Any<()> {
    let model = model();
    let Place { scene, mut cam, mut herd } = open(game, map, model.as_ref(), 1)?;
    let mut quality = Quality::High;
    let (mut rows, mut film, mut small) = (None, None, None::<[f32; 3]>);
    let (mut size, mut up, mut original, mut sun) = ((1920, 1080), None, false, None);
    let mut prints = 0u32;
    let mut strike = None::<[f32; 3]>;
    let mut walk = None::<[f32; 4]>;
    let mut weather: Option<[f32; 3]> = None;
    let (mut critter, mut around) = (None::<[f32; 4]>, None::<(f32, String)>);
    let mut o = options.iter();
    while let Some(k) = o.next() {
        if k == "--original" {
            original = true;
            continue;
        }
        let v = o.next().ok_or(format!("{k} needs a value"))?;
        match k.as_str() {
            "--at" => {
                let [x, y] = numbers(v)?;
                let t = scene.truck.map_or(glam::Vec2::splat(32768.0), |t| t.0);
                (cam.eye.x, cam.eye.y) = (t.x + x * 8.0, t.y + y * 8.0);
            }
            "--look" => [cam.yaw, cam.pitch] = numbers(v)?.map(f32::to_radians),
            "--size" => size = numbers(v)?.map(|v| v as u32).into(),
            "--sun" => sun = Some(numbers(v)?),
            "--up" => up = Some(v.parse::<f32>()? * 8.0),
            "--wait" => {
                if let (Some(h), Some(m)) = (&mut herd, &model) {
                    let at = glam::Vec2::new(cam.eye.x, cam.eye.y);
                    (0..(v.parse::<f32>()? * 30.0) as u32).for_each(|_| h.step(m, 1.0 / 30.0, at, Presence::default()));
                }
            }
            "--deer" => {
                let [i, far] = numbers(v)?;
                let h = herd.as_ref().filter(|h| h.len() > i as usize).ok_or("there is no such deer")?;
                cam = before(&scene, h, i as usize, far * 8.0);
            }
            "--hooves" => {
                let seconds: f32 = v.parse()?;
                let (Some(h), Some(m)) = (&mut herd, &model) else { return Err("there are no deer".into()) };
                for _ in 0..(seconds * 2.0) as u32 {
                    (0..30).for_each(|_| h.step(m, 1.0 / 60.0, glam::Vec2::new(cam.eye.x, cam.eye.y), Presence::default()));
                    for (i, clip, _, low) in deer::hooves(m, &scene, h) {
                        println!("{i} {clip} {:.2} {:.2} {:.2} {:.2}", low[0], low[1], low[2], low[3]);
                    }
                }
            }
            "--truck" => {
                // From a side of the truck: 0 is its front.
                let ([turn, far], (at, angle)) = (numbers(v)?, scene.truck.ok_or("there is no truck")?);
                let yaw = angle + turn.to_radians();
                let p = at + glam::Vec2::from_angle(yaw) * far;
                cam.eye = glam::Vec3::new(p.x, p.y, scene.ground(p.x, p.y) + 20.0);
                let middle = scene.ground(at.x, at.y) + 11.0 - cam.eye.z;
                (cam.yaw, cam.pitch) = (yaw + std::f32::consts::PI, (middle / far).atan());
            }
            "--tree" => {
                // So many feet from the nth trunk near the truck, on the sunny side.
                let [n, far] = numbers(v)?;
                let mid = scene.truck.map_or(cam.eye.truncate(), |t| t.0);
                let at = |i: &dh2_preview::scene::Instance| glam::Vec2::new(i.pos[0], i.pos[1]);
                let mut all: Vec<_> = scene.plants.iter().filter(|p| scene.kinds[p.0].1 > 0 && p.1.size > 150.0).map(|p| at(&p.1)).collect();
                all.sort_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid)));
                let p = *all.get(n as usize).ok_or("there aren't so many trees")? + glam::Vec2::from_angle(0.8) * far * 4.0;
                (cam.eye.x, cam.eye.y, cam.yaw, cam.pitch) = (p.x, p.y, 0.8 + std::f32::consts::PI, 0.0);
            }
            "--kind" => {
                let (name, rest) = v.split_once(',').ok_or("--kind needs a name")?;
                let [far, pitch] = numbers(rest)?;
                let kind = scene.kind_names.iter().position(|n| n.contains(name)).ok_or(format!("there is no {name}"))?;
                let mid = scene.truck.map_or(cam.eye.truncate(), |t| t.0);
                let at = |i: &dh2_preview::scene::Instance| glam::Vec2::new(i.pos[0], i.pos[1]);
                let mut all: Vec<_> = scene.plants.iter().filter(|p| p.0 == kind).map(|p| (at(&p.1), p.1.size)).collect();
                let big = all.iter().map(|p| p.1).fold(0.0, f32::max) * 0.8;
                all.retain(|p| p.1 > big);
                all.sort_by(|a, b| a.0.distance(mid).total_cmp(&b.0.distance(mid)));
                let p = all.first().ok_or("none of them grows here")?.0 + glam::Vec2::from_angle(0.8) * far * 4.0;
                (cam.eye.x, cam.eye.y, cam.yaw, cam.pitch) = (p.x, p.y, 0.8 + std::f32::consts::PI, pitch.to_radians());
            }
            "--thing" => {
                let (name, rest) = v.split_once(',').ok_or("--thing needs a name")?;
                let [turn, far, high] = numbers(rest)?;
                let (_, at, angle) = scene.places.iter().find(|p| p.0.contains(name)).ok_or(format!("there is no {name}"))?;
                // It looks to -y.
                let yaw = angle - std::f32::consts::FRAC_PI_2 + turn.to_radians();
                let p = *at + glam::Vec2::from_angle(yaw) * far * 4.0;
                (cam.eye.x, cam.eye.y) = (p.x, p.y);
                let middle = scene.ground(at.x, at.y) + high * 4.0 - scene.ground(p.x, p.y) - EYES;
                (cam.yaw, cam.pitch) = (yaw + std::f32::consts::PI, (middle / far / 4.0).atan());
                let t = (p - scene.truck.map_or(glam::Vec2::splat(32768.0), |t| t.0)) / 8.0;
                eprintln!("the same as --at {:.1},{:.1} --look {:.1},{:.1}", t.x, t.y, cam.yaw.to_degrees(), cam.pitch.to_degrees());
            }
            "--in" => {
                // In the building's own feet, half as long as others.
                let all: Vec<f32> = v.split(',').map(str::parse).collect::<Result<_, _>>()?;
                let (&[x, y, yaw, pitch], Some(room)) = (&all[..], scene.rooms.first()) else { return Err("--in needs X,Y,YAW,PITCH and a building".into()) };
                let p = room.at + glam::Vec2::from_angle(room.angle).rotate(glam::Vec2::new(x, y) * 4.0);
                (cam.eye.x, cam.eye.y) = (p.x, p.y);
                (cam.yaw, cam.pitch) = (room.angle + yaw.to_radians(), pitch.to_radians());
            }
            "--prints" => prints = v.parse()?,
            "--strike" => strike = Some(numbers(v)?),
            "--scare" => {
                let [i, seconds] = numbers(v)?;
                let (Some(h), Some(m)) = (&mut herd, &model) else { return Err("there are no deer".into()) };
                let at = glam::Vec2::new(cam.eye.x, cam.eye.y);
                (0..(seconds * 60.0) as u32).for_each(|_| h.step(m, 1.0 / 60.0, at, Presence { speed: 1000.0, ..Default::default() }));
                let (p, _) = h.place((i as usize).min(h.len().saturating_sub(1)));
                cam.yaw = (p - at).to_angle();
                eprintln!("{:.0} units away", p.distance(at));
            }
            "--weather" => weather = Some(numbers(v)?),
            "--quality" => quality = Quality::find(v).ok_or("the quality is low, medium or high")?,
            "--small" => small = Some(numbers(v)?),
            "--critter" => critter = Some(numbers(v)?),
            "--critters" => {
                let (seconds, name) = v.split_once(',').unwrap_or((v, "squirrel climbs"));
                around = Some((seconds.parse()?, name.to_string()));
            }
            "--walk" => walk = Some(numbers(v)?),
            "--film" => film = Some(numbers(v)?),
            "--row" => rows = Some(numbers(v)?),
            _ => return Err(format!("unknown option {k}").into()),
        }
    }
    cam.eye.z = scene.floor(cam.eye.x, cam.eye.y) + up.unwrap_or(EYES);
    let mut deer = match (&model, &herd, rows) {
        (Some(m), _, _) if let Some(which) = critter => {
            let ahead = glam::Vec2::from_angle(cam.yaw);
            critters::film(m, &scene, which.map(|v| v as usize), glam::Vec2::new(cam.eye.x, cam.eye.y) + ahead * 30.0, cam.yaw - 1.5708)
        }
        (Some(m), _, _) if let Some([kind, clip, count]) = small => {
            let ahead = glam::Vec2::from_angle(cam.yaw);
            wild::film(m, &scene, kind as usize, clip as usize, count as usize, glam::Vec2::new(cam.eye.x, cam.eye.y) + ahead * 13.0 * count, cam.yaw - 1.5708)
        }
        (Some(m), _, _) if let Some([clip, count]) = film => {
            let ahead = glam::Vec2::from_angle(cam.yaw);
            deer::film(m, &scene, clip as usize, count as usize, glam::Vec2::new(cam.eye.x, cam.eye.y) + ahead * 25.0 * count, cam.yaw - 1.5708)
        }
        (Some(m), _, Some([clip, t])) => {
            let ahead = glam::Vec2::from_angle(cam.yaw);
            deer::row(m, &scene, clip as usize, t, glam::Vec2::new(cam.eye.x, cam.eye.y) + ahead * 150.0, cam.yaw - 1.45)
        }
        (Some(m), Some(h), _) => h.drawn(m, &scene),
        _ => Vec::new(),
    };
    let mut watched = None;
    if let (Some(m), Some((seconds, wanted))) = (&model, around) {
        // They live for so long around the hunter, who then looks at the nearest that is on a tree.
        let mut c = critters::Critters::new(&scene, m, 7);
        let at = cam.eye.truncate();
        (0..(seconds * 60.0) as u32).for_each(|_| c.step(&scene, m, 1.0 / 60.0, at, cam.yaw, 0.0, true));
        for (name, doing, p, _) in c.list() {
            eprintln!("{name} {doing} {:.0} feet away, {:.1} above the ground", p.truncate().distance(at) / 4.0, (p.z - scene.ground(p.x, p.y)) / 4.0);
        }
        let far = |(name, doing, p, _): &(&str, &str, Vec3, u32)| p.truncate().distance(at) - if format!("{name} {doing}").contains(&wanted) { 2000.0 } else { 0.0 };
        if let Some((_, _, p, number)) = c.list().into_iter().min_by(|a, b| far(a).total_cmp(&far(b))) {
            let high = p.z - scene.ground(p.x, p.y);
            let (away, far) = ((at - p.truncate()).normalize_or(glam::Vec2::X), 26.0 + high);
            // Squirrels hide behind the trunk.
            let eye = p.truncate() - away.rotate(glam::Vec2::from_angle(0.5)) * far;
            cam.eye = eye.extend(scene.ground(eye.x, eye.y) + EYES);
            (cam.yaw, cam.pitch) = ((p.truncate() - eye).to_angle(), ((p.z - cam.eye.z) / far).atan());
            deer.extend(c.drawn(m));
            watched = Some((c, number, at));
        }
    }
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let (mut r, _) = Renderer::new(&instance, None, None, scene, model.as_ref(), quality)?;
    r.original = original;
    if let Some(s) = sun {
        r.mood.sun = s;
    }
    if let Some([rain, snow, flash]) = weather {
        r.weather = Weather { gloom: 1.0, rain, snow, wet: rain.min(1.0), flash, wind: glam::Vec2::new(90.0, 50.0) };
    }
    if prints > 0 {
        use dh2_preview::tracks::{Kind, Walker};
        let (ahead, eye) = (glam::Vec2::from_angle(cam.yaw), cam.eye.truncate());
        for (kind, start, stride, apart) in [(Kind::Boot, eye - ahead.perp() * 6.0, 13.0, 2.3), (Kind::Hoof, eye + ahead.perp() * 9.0, 7.5, 1.3), (Kind::Bigfoot, eye + ahead.perp() * 26.0, 24.0, 3.5), (Kind::Fox, eye + ahead.perp() * 3.0, 4.0, 0.5)] {
            let mut w = Walker::new(start);
            for k in 1..prints * 26 {
                let at = start + ahead * k as f32 * 0.5 + ahead.perp() * (k as f32 * 0.02).sin() * 5.0;
                if let Some(p) = w.step(at, kind, stride, apart) {
                    r.press(p);
                }
            }
        }
    }
    if let Some([count, apart, size]) = strike {
        let shot = if size > 0.0 { holes::Shot::Bullet(size) } else { holes::Shot::Arrow };
        let mut all = Vec::new();
        for k in 0..(count * count) as u32 {
            let [x, y] = [k as f32 % count, (k as f32 / count).floor()].map(|v| (v - (count - 1.0) / 2.0) * apart.to_radians());
            let way = Camera { yaw: cam.yaw + x, pitch: cam.pitch + y, ..cam }.forward();
            if let Some(at) = holes::ahead(r.scene(), cam.eye, way, 800.0) {
                let made = holes::Hole::new(r.scene(), at, way, shot, (k as f32 * 0.618).fract());
                eprintln!("{:?} {:.1} away, {} corners", made.first().map(|h| h.stuff), at.distance(cam.eye), made.iter().map(|h| h.corners.len()).sum::<usize>());
                all.extend(made);
            }
        }
        all.into_iter().for_each(|h| r.holes.add(h));
    }
    let p = r.picture(size, &cam, &deer, 3.0)?;
    let ms = r.speed(size, &cam, &deer, 40)?;
    eprintln!("{}: {ms:.1} ms a picture", r.scene().title);
    if r.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
        let t = r.parts(size, &cam, &deer, 40)?;
        eprintln!("on the card alone {:.2}: hands {:.2}, shadows {:.2} {:.2} {:.2}, scene {:.2}, last {:.2}", t.iter().sum::<f32>(), t[0], t[1], t[2], t[3], t[4], t[5]);
    }
    export::png(out, size.0, size.1, &p)?;
    let [count, feet, degrees, seconds] = walk.unwrap_or_default();
    let (height, name) = (up.unwrap_or(EYES), out.with_extension(""));
    for i in 1..=count as u32 {
        let ahead = glam::Vec2::from_angle(cam.yaw) * feet * 8.0;
        (cam.eye.x, cam.eye.y, cam.yaw) = (cam.eye.x + ahead.x, cam.eye.y + ahead.y, cam.yaw + degrees.to_radians());
        cam.eye.z = r.scene().ground(cam.eye.x, cam.eye.y) + height;
        if let (Some((c, number, at)), Some(m)) = (&mut watched, &model) {
            // The camera turns after the small animal.
            (0..4).for_each(|_| c.step(r.scene(), m, seconds / 4.0, *at, 0.0, 0.0, true));
            deer = c.drawn(m);
            if let Some((_, _, p, _)) = c.list().iter().find(|o| o.3 == *number) {
                let d = *p - cam.eye;
                let turn = d.y.atan2(d.x) - cam.yaw;
                cam.yaw += turn.sin().atan2(turn.cos()) * 0.12;
                cam.pitch += ((d.z / d.truncate().length()).atan() - cam.pitch) * 0.12;
            }
        }
        let p = r.picture(size, &cam, &deer, 3.0 + i as f32 * seconds)?;
        export::png(Path::new(&format!("{}-{i:04}.png", name.display())), size.0, size.1, &p)?;
    }
    Ok(())
}

/// Another number every time, so that the deer are elsewhere.
fn seed() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32)
}

struct Shown {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
}

struct App {
    game: PathBuf,
    model: Option<Model>,
    herd: Option<Herd>,
    /// The deer the camera last went to.
    visited: usize,
    map: usize,
    shown: Option<Shown>,
    cam: Camera,
    keys: HashSet<KeyCode>,
    captured: bool,
    flying: bool,
    began: Instant,
    last: Instant,
    frames: (u32, Instant),
    failed: Option<String>,
    quiet: bool,
    saved: u32,
}

impl App {
    fn open(&mut self, events: &ActiveEventLoop) -> Any<()> {
        let window = Arc::new(events.create_window(Window::default_attributes().with_title("Deer Hunter II preview").with_inner_size(winit::dpi::LogicalSize::new(1600, 900)).with_active(!self.quiet))?);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let surface = instance.create_surface(window.clone())?;
        let place = open(&self.game, MAPS[self.map], self.model.as_ref(), seed())?;
        (self.cam, self.herd, self.visited) = (place.cam, place.herd, usize::MAX);
        let (renderer, adapter) = Renderer::new(&instance, Some(&surface), None, place.scene, self.model.as_ref(), Quality::High)?;
        let size = window.inner_size();
        let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("the window can't be drawn to")?;
        if let Some(f) = surface.get_capabilities(&adapter).formats.into_iter().find(|f| f.is_srgb()) {
            config.format = f;
        }
        surface.configure(&renderer.device, &config);
        self.shown = Some(Shown { window, surface, config, renderer });
        self.capture(!self.quiet);
        Ok(())
    }

    fn capture(&mut self, on: bool) {
        let Some(s) = &self.shown else { return };
        self.captured = on;
        let mode = if on { CursorGrabMode::Confined } else { CursorGrabMode::None };
        let _ = s.window.set_cursor_grab(mode);
        s.window.set_cursor_visible(!on);
    }

    fn switch(&mut self, by: usize) {
        self.map = (self.map + by) % MAPS.len();
        let Some(s) = &mut self.shown else { return };
        match open(&self.game, MAPS[self.map], self.model.as_ref(), seed()) {
            Ok(place) => {
                (self.cam, self.herd, self.visited) = (place.cam, place.herd, usize::MAX);
                s.renderer.show(place.scene);
            }
            Err(e) => eprintln!("{}: {e}", MAPS[self.map]),
        }
    }

    fn deer(&self) -> Vec<Drawn> {
        match (&self.herd, &self.model, &self.shown) {
            (Some(h), Some(m), Some(s)) => h.drawn(m, s.renderer.scene()),
            _ => Vec::new(),
        }
    }

    fn visit(&mut self) {
        let (Some(s), Some(h)) = (&self.shown, &self.herd) else { return };
        if h.len() > 0 {
            self.visited = self.visited.wrapping_add(1) % h.len();
            self.cam = before(s.renderer.scene(), h, self.visited, 260.0);
            self.flying = false;
        }
    }

    fn save(&mut self) {
        let deer = self.deer();
        let Some(s) = &mut self.shown else { return };
        let size = (s.config.width, s.config.height);
        let name = (self.saved + 1..).map(|i| (i, format!("preview {i}.png"))).find(|n| !Path::new(&n.1).exists());
        let Some((i, name)) = name else { return };
        self.saved = i;
        match s.renderer.picture(size, &self.cam, &deer, self.began.elapsed().as_secs_f32()).and_then(|p| export::png(Path::new(&name), size.0, size.1, &p)) {
            Ok(()) => println!("saved {name}"),
            Err(e) => eprintln!("{name}: {e}"),
        }
    }

    fn step(&mut self) {
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        let Some(s) = &mut self.shown else { return };
        let held = |k| self.keys.contains(&k) as i32 as f32;
        let ahead = held(KeyCode::KeyW) - held(KeyCode::KeyS);
        let side = held(KeyCode::KeyD) - held(KeyCode::KeyA);
        let run = 1.0 + held(KeyCode::ShiftLeft) * 4.0;
        let speed = if self.flying { 400.0 } else { 45.0 } * run * dt;
        let mut f = self.cam.forward();
        if !self.flying {
            f = Vec3::new(self.cam.yaw.cos(), self.cam.yaw.sin(), 0.0);
        }
        let right = Vec3::new(self.cam.yaw.sin(), -self.cam.yaw.cos(), 0.0);
        let moved = if ahead != 0.0 || side != 0.0 { speed / dt.max(0.001) } else { 0.0 };
        self.cam.eye += (f * ahead + right * side).normalize_or_zero() * speed;
        self.cam.eye.x = self.cam.eye.x.clamp(600.0, 64600.0);
        self.cam.eye.y = self.cam.eye.y.clamp(600.0, 64600.0);
        if !self.flying {
            let at = past_trunks(s.renderer.scene(), glam::Vec2::new(self.cam.eye.x, self.cam.eye.y));
            (self.cam.eye.x, self.cam.eye.y) = (at.x, at.y);
        }
        let ground = s.renderer.scene().floor(self.cam.eye.x, self.cam.eye.y) + EYES;
        self.cam.eye.z = if self.flying { self.cam.eye.z.max(ground) } else { ground };
        if let (Some(h), Some(m)) = (&mut self.herd, &self.model) {
            h.step(m, dt, glam::Vec2::new(self.cam.eye.x, self.cam.eye.y), Presence { speed: if self.flying { 0.0 } else { moved }, ..Default::default() });
        }
        let deer = self.deer();
        let Some(s) = &mut self.shown else { return };
        let sun = &mut s.renderer.mood.sun;
        sun[0] += (held(KeyCode::BracketRight) - held(KeyCode::BracketLeft)) * 40.0 * dt;
        sun[1] = (sun[1] + (held(KeyCode::Equal) - held(KeyCode::Minus)) * 15.0 * dt).clamp(3.0, 80.0);

        use wgpu::CurrentSurfaceTexture as T;
        let frame = match s.surface.get_current_texture() {
            T::Success(t) => t,
            T::Suboptimal(_) | T::Outdated | T::Lost => {
                s.surface.configure(&s.renderer.device, &s.config);
                return;
            }
            _ => return,
        };
        let view = frame.texture.create_view(&Default::default());
        s.renderer.draw(&view, (s.config.width, s.config.height), &self.cam, &deer, self.began.elapsed().as_secs_f32());
        s.renderer.queue.present(frame);
        self.frames.0 += 1;
        let t = self.frames.1.elapsed().as_secs_f32();
        if t > 1.0 {
            s.window.set_title(&format!("Deer Hunter II preview: {}, {:.0} frames a second (G: next deer, N: next map, O: 1998 look, F: fly, Esc: free the mouse)", s.renderer.scene().title, self.frames.0 as f32 / t));
            self.frames = (0, Instant::now());
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.shown.is_none() {
            if let Err(e) = self.open(events) {
                self.failed = Some(e.to_string());
                events.exit();
            }
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Focused(false) => {
                self.keys.clear();
                self.capture(false);
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => self.capture(true),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                if let Some(s) = &mut self.shown {
                    (s.config.width, s.config.height) = (size.width, size.height);
                    s.surface.configure(&s.renderer.device, &s.config);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(k) = event.physical_key else { return };
                if event.state == ElementState::Released {
                    self.keys.remove(&k);
                    return;
                }
                self.keys.insert(k);
                if event.repeat {
                    return;
                }
                match k {
                    KeyCode::Escape if self.captured => self.capture(false),
                    KeyCode::Escape => events.exit(),
                    KeyCode::KeyF => self.flying = !self.flying,
                    KeyCode::KeyG => self.visit(),
                    KeyCode::KeyN => self.switch(1),
                    KeyCode::KeyP => self.switch(MAPS.len() - 1),
                    KeyCode::F12 => self.save(),
                    KeyCode::KeyO => {
                        if let Some(s) = &mut self.shown {
                            s.renderer.original = !s.renderer.original;
                        }
                    }
                    _ => (),
                }
            }
            WindowEvent::RedrawRequested => {
                self.step();
                if let Some(s) = &self.shown {
                    s.window.request_redraw();
                }
            }
            _ => (),
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: winit::event::DeviceId, event: DeviceEvent) {
        if let (DeviceEvent::MouseMotion { delta: (x, y) }, true) = (event, self.captured) {
            self.cam.yaw -= x as f32 * 0.002;
            self.cam.pitch = (self.cam.pitch - y as f32 * 0.002).clamp(-1.4, 1.4);
        }
    }
}

fn run(args: &[String]) -> Any<()> {
    let Some(game) = args.first().map(PathBuf::from) else {
        println!("{HELP}");
        return Ok(());
    };
    let name = args.get(1).map_or("MI2", String::as_str);
    let quiet = args.get(2).is_some_and(|k| k == "--quiet");
    if let [_, _, k, out, options @ ..] = args {
        if k == "--shot" {
            return shot(&game, name, Path::new(out), options);
        }
    }
    let map = MAPS.iter().position(|m| m.eq_ignore_ascii_case(name)).ok_or(format!("there is no map {name}"))?;
    let now = Instant::now();
    let cam = Camera::new(Vec3::ZERO, 0.0, 0.0);
    let mut app = App { game, model: model(), herd: None, visited: usize::MAX, map, shown: None, cam, keys: HashSet::new(), captured: false, flying: false, began: now, last: now, frames: (0, now), failed: None, quiet, saved: 0 };
    EventLoop::new()?.run_app(&mut app)?;
    app.failed.map_or(Ok(()), |e| Err(e.into()))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
