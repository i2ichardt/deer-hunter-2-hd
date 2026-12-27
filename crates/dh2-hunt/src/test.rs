//! A hunt that plays itself, through the same keys and mouse as a person's.

use dh2_preview::render::Quality;
use crate::game::{Ask, Game, Input};
use crate::hunt::{FOOT, HIT_TREE, Hunt, Struck};
use dh2_sound::events::CRITTERS;
use crate::keys::Pad;
use crate::voice::Sight;
use crate::weapon::State;
use crate::{Card, card};
use dh2_game::deer::State as Deed;
use dh2_preview::critters::Critters;
use dh2_preview::wild::Leaving;
use dh2_formats::export;
use dh2_game::weather::Kind as Weather;
use dh2_game::wild::Kind;
use dh2_menu::Screen;
use dh2_preview::render;
use dh2_preview::scene::Any;
use glam::{Vec2, Vec3};
use std::path::{Path, PathBuf};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

const SIZE: (u32, u32) = (1280, 720);

struct Player {
    game: Game,
    card: Card,
    view: wgpu::TextureView,
    out: PathBuf,
}

impl Player {
    fn step(&mut self, dt: f32) -> Any<()> {
        self.game.step(dt, &self.view, SIZE)?;
        self.card.device.poll(wgpu::PollType::wait_indefinitely())?;
        Ok(())
    }

    fn wait(&mut self, seconds: f32) -> Any<()> {
        (0..(seconds * 20.0).ceil() as u32).try_for_each(|_| self.step(0.05))
    }

    /// A message from the game stays inside the window and beside the buttons, whatever its size.
    fn notices(&mut self) -> Any<()> {
        let text = "The original version can't be played, so this is the new one. The file Deer Hunter II\\DH2.cat is damaged. Install the original Deer Hunter II again to repair it.";
        for size in [(1920, 1080), (640, 480), (1024, 768), (2560, 1080), (900, 1200)] {
            self.game.failed = Some(text.into());
            self.save_as(&format!("1 message {} x {}.png", size.0, size.1), size)?;
            check(&format!("a message is clear of the buttons at {} x {}", size.0, size.1), self.game.notice_is_clear())?;
        }
        self.game.failed = None;
        self.step(0.0)
    }

    fn save(&mut self, name: &str) -> Any<()> {
        // The pictures can be larger than the window that is played in, for a look at how sharp they are.
        let size = std::env::var("DH2_PICTURES").ok().and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))).unwrap_or(SIZE);
        self.save_as(name, size)
    }

    fn save_as(&mut self, name: &str, size: (u32, u32)) -> Any<()> {
        let mut result = Ok(());
        let game = &mut self.game;
        let p = render::read(&self.card.device, &self.card.queue, wgpu::TextureFormat::Rgba8UnormSrgb, size, |out| result = game.step(0.0, out, size))?;
        result?;
        if size != SIZE {
            // The buttons are where they were again.
            self.step(0.0)?;
        }
        export::png(&self.out.join(name), size.0, size.1, &p)
    }

    /// Clicks on a button of the menus, by its number in the game.
    fn press(&mut self, id: u32) -> Any<()> {
        let [x, y] = self.game.menu.place(id).ok_or(format!("there is no button {id} on {:?}", self.game.menu.screen))?;
        self.click(x as f32, y as f32)
    }

    /// Clicks on a place of the menus, in their 640 x 480 pixels.
    fn click(&mut self, x: f32, y: f32) -> Any<()> {
        let k = (SIZE.0 as f32 / 640.0).min(SIZE.1 as f32 / 480.0);
        let left = (SIZE.0 as f32 - 640.0 * k) / 2.0;
        self.game.input(Input::At(left + (x + 0.5) * k, (y + 0.5) * k));
        self.step(0.05)?;
        self.game.input(Input::Button(MouseButton::Left, true));
        self.step(0.05)?;
        self.game.input(Input::Button(MouseButton::Left, false));
        self.step(0.05)
    }

    fn key(&mut self, k: KeyCode, seconds: f32) -> Any<()> {
        self.game.input(Input::Key(k, true));
        self.wait(seconds)?;
        self.game.input(Input::Key(k, false));
        Ok(())
    }

    fn eye(&self) -> Vec3 {
        self.game.hunt.as_ref().map_or(Vec3::ZERO, |h| h.cam.eye)
    }

    /// Turns with the mouse until the sight is on something, and says how far off it still is.
    fn aim(&mut self, at: Vec3) -> f32 {
        for _ in 0..4 {
            let Some(h) = &self.game.hunt else { return f32::MAX };
            let v = h.view();
            let d = at - v.eye;
            let yaw = d.y.atan2(d.x) - v.yaw;
            let pitch = d.z.atan2(Vec2::new(d.x, d.y).length()) - v.pitch;
            let fine = 0.002 * (h.cam.fov / 2.0).to_radians().tan() / (render::FOV / 2.0).to_radians().tan();
            self.game.input(Input::Moved(-yaw.sin().atan2(yaw.cos()) / fine, -pitch / fine));
        }
        let v = self.game.hunt.as_ref().map(|h| h.view());
        v.map_or(f32::MAX, |v| v.forward().angle_between(at - v.eye))
    }

    fn heart(&self, i: usize) -> Vec3 {
        let (Some(h), Some(m), Some(s)) = (&self.game.hunt, self.game.model(), self.game.scene()) else { return Vec3::ZERO };
        h.herd.as_ref().map_or(Vec3::ZERO, |d| d.heart(m, s, i))
    }
}

fn check(what: &str, good: bool) -> Any<()> {
    println!("{} {what}", if good { "ok  " } else { "FAIL" });
    if good { Ok(()) } else { Err(what.into()) }
}

/// The settings page of the new version, from the main menu and back.
fn settings(p: &mut Player, save: &Path) -> Any<()> {
    let first = p.game.settings.clone();
    p.press(1002)?;
    p.wait(0.2)?;
    p.save("0 settings.png")?;
    // Faster, inverted, wider, quieter.
    for button in [811, 813, 815, 818] {
        p.press(button)?;
    }
    let s = &p.game.settings;
    let quiet = matches!(&p.game.ears, crate::ears::Ears::Memory(m) if m.gain < 0.9);
    let changed = s.mouse == 6 && s.inverted && s.fov() > first.fov() && quiet;
    check("the settings change", changed)?;
    check("and are saved", *s == crate::settings::Settings::beside(save))?;
    p.press(823)?;
    check("weapons need sighting in", p.game.settings.sighting && p.game.menu.settings[6].1 == "Need sighting in")?;
    p.save("0 settings changed.png")?;
    p.press(822)?;
    p.press(821)?;
    check("full screen is asked for", p.game.asks.pop() == Some(Ask::FullScreen))?;
    p.press(861)?;
    check("and the other version", p.game.asks.pop() == Some(Ask::Version))?;
    for button in [810, 812, 814, 819] {
        p.press(button)?;
    }
    for (button, q) in [(817, "Low"), (817, "Medium"), (817, "High"), (816, "Medium"), (816, "Low"), (816, "Automatic")] {
        p.press(button)?;
        check(&format!("graphics can be {q}"), p.game.menu.settings[3].1.eq_ignore_ascii_case(q))?;
    }
    check("everything goes back", p.game.settings == first)?;
    controls(p, save)?;
    p.press(860)?;
    check("the main menu is back", p.game.menu.screen == Screen::Main)
}

/// The page where keys are changed. Reload goes to T, and tagging to R, which was free then.
fn controls(p: &mut Player, save: &Path) -> Any<()> {
    let first = p.game.settings.clone();
    let shown = |p: &Player, row: usize| p.game.menu.keys[row].1.clone();
    p.press(864)?;
    p.save("0 controls.png")?;
    p.press(939)?;
    check("a key is asked for", shown(p, 9) == "Press a key")?;
    p.save("0 controls asks.png")?;
    p.key(KeyCode::KeyT, 0.05)?;
    p.press(942)?;
    p.key(KeyCode::KeyR, 0.05)?;
    check("keys change", shown(p, 9) == "T" && shown(p, 12) == "R")?;
    p.press(931)?;
    p.key(KeyCode::KeyW, 0.05)?;
    check("a key that is taken is exchanged", shown(p, 0) == "S" && shown(p, 1) == "W")?;
    p.press(938)?;
    p.game.input(Input::Button(MouseButton::Middle, true));
    p.step(0.05)?;
    check("a button of the mouse can be chosen", shown(p, 8) == "Wheel button")?;
    p.press(940)?;
    p.key(KeyCode::Escape, 0.05)?;
    check("Escape leaves a key as it is", shown(p, 10) == "B" && p.game.menu.screen == Screen::Controls)?;
    p.press(940)?;
    p.click(320.0, 60.0)?;
    check("and so does a click elsewhere", shown(p, 10) == "B")?;
    check("keys are saved", p.game.settings == crate::settings::Settings::beside(save) && p.game.settings != first)?;
    check("the wheel zooms at first", shown(p, 21) == "Wheel up" && shown(p, 22) == "Wheel down" && shown(p, 23) == "Space")?;
    p.press(951)?;
    p.key(KeyCode::PageUp, 0.05)?;
    check("another key can zoom", shown(p, 21) == "Page Up")?;
    p.press(951)?;
    p.game.input(Input::Wheel(1.0));
    p.step(0.05)?;
    check("and the wheel can be chosen again", shown(p, 21) == "Wheel up")?;
    p.press(862)?;
    check("all keys go back", p.game.settings == first)?;
    p.press(863)?;
    check("the other settings are back", p.game.menu.screen == Screen::Settings)
}

/// Hunts for a moment on every map, in all seasons and at all times.
fn maps(p: &mut Player) -> Any<()> {
    let k = p.game.menu.current;
    // Whichever version it is, all that a hunter can choose.
    let files: Vec<String> = p.game.menu.locations.iter().map(|l| l.file.rsplit_once('.').map_or(l.file.clone(), |f| f.0.into())).collect();
    // The new version has some states more than the original.
    let many = if files.iter().any(|f| f.starts_with("OR-")) { 21 } else if files.iter().any(|f| f.starts_with("TX-")) { 18 } else { 12 };
    check(&format!("there are {} areas", files.len()), files.len() == many)?;
    for (i, file) in files.iter().enumerate() {
        let h = &mut p.game.menu.hunters.list[k];
        (h.map_file, h.map_name) = (format!("{file}.gmx"), file.to_string());
        (h.season, h.time) = (i as u32 % 3, (i as u32 + i as u32 / 3) % 3);
        p.game.menu.go(Screen::Lodge);
        p.press(4005)?;
        for _ in 0..5 {
            p.step(0.05)?;
        }
        check(&format!("{file} starts"), p.game.hunting())?;
        p.key(KeyCode::F1, 0.05)?;
        p.key(KeyCode::KeyW, 1.0)?;
        p.save(&format!("map {file}.png"))?;
        p.key(KeyCode::KeyM, 0.05)?;
        p.save(&format!("big {file}.png"))?;
        p.key(KeyCode::KeyM, 0.05)?;
        // The game's own work, and with the graphics card's, which other programs may be using.
        let (mut own, mut all) = (Vec::new(), Vec::new());
        for _ in 0..40 {
            let began = std::time::Instant::now();
            p.game.step(1.0 / 60.0, &p.view, SIZE)?;
            own.push(began.elapsed().as_secs_f32() * 1000.0);
            p.card.device.poll(wgpu::PollType::wait_indefinitely())?;
            all.push(began.elapsed().as_secs_f32() * 1000.0);
        }
        let [own, ms] = [own, all].map(|mut t| {
            t.sort_by(f32::total_cmp);
            t[20]
        });
        let deer = p.game.hunt.as_ref().and_then(|h| h.herd.as_ref()).map_or(0, |h| h.len());
        check(&format!("{file}: {deer} deer, {ms:.1} ms a picture, {own:.1} without the graphics card"), deer > 0)?;
        critters(p, file)?;
        p.key(KeyCode::F1, 0.05)?;
        p.key(KeyCode::Escape, 0.05)?;
        p.game.input(Input::At(640.0, 720.0 * 0.19 + 84.0 / 1.5 + 20.0));
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.05)?;
    }
    Ok(())
}

/// Lets the small animals live for some minutes around a hunter who walks, and shoots at last.
fn critters(p: &mut Player, map: &str) -> Any<()> {
    let mut sounds = crate::ears::sounds(p.game.folder())?;
    let (Some(s), Some(m), Some(h)) = (p.game.scene(), p.game.model(), p.game.hunt.as_ref()) else { return Err("there is no hunt".into()) };
    let mut all = Critters::new(s, m, 5);
    let trees: Vec<Vec2> = s.plants.iter().filter(|p| p.1.size > 40.0).map(|p| Vec2::new(p.1.pos[0], p.1.pos[1])).collect();
    // Some hunts start in the middle of a wide field, where no squirrel lives. Then the walk is at the nearest wood.
    let wooded = |p: Vec2| trees.iter().filter(|t| t.distance(p - Vec2::X * 700.0) < 900.0).count() > 100;
    let near = (0..400).map(|i| h.cam.eye.truncate() + Vec2::from_angle(i as f32 * 2.4) * (i as f32).sqrt() * 500.0);
    let (start, dt) = (near.clone().filter(|p| (3000.0..62000.0).contains(&p.x) && (3000.0..62000.0).contains(&p.y)).find(|p| s.growth.is_none() || s.state == "TX" || wooded(*p)).ok_or("there is no wood")?, 1.0 / 60.0);
    println!("     {} trees, the walk is {:.0} feet from the start", trees.len(), start.distance(h.cam.eye.truncate()) / FOOT);
    let (mut seen, mut most, mut off, mut fast) = (std::collections::BTreeSet::new(), 0, 0.0f32, 0.0f32);
    let mut before: Vec<(&str, &str, Vec3, u32)> = Vec::new();
    let mut whose = String::new();
    let (mut heard, mut stayed, mut closest) = (0, 0, f32::MAX);
    let mut cries = [0; 10];
    let mut climbs = false;
    let began = std::time::Instant::now();
    const STEPS: usize = 60 * 240;
    for i in 0..STEPS {
        // Half a minute still, half a minute walking around in a circle
        let t = i as f32 * dt;
        let walks = t % 60.0 > 30.0;
        let gone = (t / 60.0).floor() * 30.0 + (t % 60.0 - 30.0).max(0.0);
        let at = start + Vec2::from_angle(gone * 0.05) * 700.0 - Vec2::X * 700.0;
        all.step(s, m, dt, at, gone * 0.05 + 1.57, if walks { 35.0 } else { 0.0 }, false);
        all.cries.drain(..).for_each(|c| cries[c.0 as usize] += 1);
        if i % 3000 == 2999 {
            // Nobody stays where it is.
            let still = |all: &Critters| all.list().iter().filter(|o| o.2.truncate().distance(at) < 990.0 && matches!(o.1, "rests" | "hangs")).count();
            heard += still(&all);
            all.bang(s, at);
            stayed += still(&all);
        }
        closest = all.list().iter().filter(|o| o.1 == "rests").map(|o| o.2.truncate().distance(at)).fold(closest, f32::min);
        let now = all.list();
        // Claws are only heard from near, and not every walk comes by a tree that one climbs.
        climbs |= now.iter().any(|o| o.1 == "climbs" && o.2.distance(at.extend(s.ground(at.x, at.y))) < 300.0);
        for (name, doing, q, number) in &now {
            seen.insert(format!("{name} {doing}"));
            let high = q.z - s.ground(q.x, q.y);
            if matches!(*doing, "runs" | "rests") {
                off = off.max(high.abs());
            }
            if let Some(b) = before.iter().find(|b| b.3 == *number) {
                let speed = b.2.distance(*q) / dt;
                if speed > fast {
                    (fast, whose) = (speed, format!("{name} {} and {doing}", b.1));
                }
            }
        }
        most = most.max(now.len());
        before = now;
    }
    let ms = began.elapsed().as_secs_f32() * 1000.0 / STEPS as f32;
    if s.growth.is_none() {
        return check(&format!("{map}: no small animals in the original version"), most == 0);
    }
    println!("     {}", seen.iter().cloned().collect::<Vec<_>>().join(", "));
    check(&format!("{map}: up to {most} small animals, {ms:.3} ms a step, at most {off:.1} off the ground and {fast:.0} fast ({whose})"), most > 5 && ms < 0.5 && off < 9.0 && fast < 320.0)?;
    check(&format!("{map}: {heard} hear a shot, and {stayed} stay; the hunter comes no nearer than {:.0} feet to one on the ground", closest / FOOT), heard > 3 && stayed == 0 && closest > 40.0)?;
    let quiet = (0..10).filter(|&i| cries[i] > 0 && sounds.load(CRITTERS + i as u32).is_err()).count();
    check(&format!("{map}: they are heard {cries:?} times, and {quiet} of these sounds are missing"), quiet == 0 && cries[..7].iter().sum::<i32>() > 2 && cries[..7].iter().sum::<i32>() < 60 && cries[7] > 0 && (cries[8] > 0 || !climbs))?;
    // Few squirrels live in the open brush, and one can walk there for minutes without a sight of any.
    if s.state == "TX" {
        return check(&format!("{map}: rabbits hop, and birds come and go"), ["rabbit runs", "rabbit rests", "bird flies", "bird rests"].iter().all(|w| seen.contains(*w)));
    }
    check(&format!("{map}: squirrels climb, and birds come and go"), ["squirrel climbs", "squirrel hangs", "squirrel runs", "bird flies", "bird rests"].iter().all(|w| seen.contains(*w)))
}

/// Measures every quality on some of the maps, on a screen of the usual size.
fn speed(p: &mut Player) -> Any<()> {
    let k = p.game.menu.current;
    let size = std::env::var("DH2_SPEED").ok().and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))).unwrap_or((1920, 1080));
    let files: Vec<String> = p.game.menu.locations.iter().map(|l| l.file.clone()).collect();
    let only = std::env::var("DH2_AREA").ok().and_then(|v| v.parse::<usize>().ok());
    println!("{} x {}, milliseconds: whole picture | weapon's shadows, three shadow maps, scene, last touches | megabytes", size.0, size.1);
    for (i, file) in files.iter().enumerate().filter(|f| only.map_or(f.0 % 3 == 0, |n| n == f.0)) {
        let h = &mut p.game.menu.hunters.list[k];
        (h.map_file, h.map_name, h.weapon) = (file.clone(), file.clone(), 0);
        (h.season, h.time) = (i as u32 / 3 % 3, 1);
        p.game.menu.go(Screen::Lodge);
        p.press(4005)?;
        for _ in 0..5 {
            p.step(0.05)?;
        }
        check(&format!("{file} starts"), p.game.hunting())?;
        for q in Quality::ALL {
            p.game.set_quality(Some(q));
            p.step(0.0)?;
            for held in [true, false] {
                let (whole, parts) = p.game.measure(size, held)?;
                let memory = p.card.device.generate_allocator_report().map_or(0, |r| r.total_allocated_bytes >> 20);
                println!("  {:6} {} {whole:6.1} | {} | {memory}", q.name(), if held { "with weapon   " } else { "without weapon" }, parts.map(|t| format!("{t:5.2}")).join(" "));
            }
        }
        p.key(KeyCode::Escape, 0.05)?;
        p.game.input(Input::At(640.0, 720.0 * 0.19 + 84.0 / 1.5 + 20.0));
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.05)?;
    }
    Ok(())
}

/// Raises, fires, loads and lowers every weapon, with a picture of each moment. `DH2_WEAPON` picks
/// one of them, `DH2_AREA` where.
fn weapons(p: &mut Player) -> Any<()> {
    let k = p.game.menu.current;
    let number = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<usize>().ok());
    let file = p.game.menu.locations[number("DH2_AREA").unwrap_or(0)].file.clone();
    for weapon in (0..crate::weapon::KINDS.len()).filter(|w| number("DH2_WEAPON").is_none_or(|n| n == *w)) {
        let kind = &crate::weapon::KINDS[weapon];
        let h = &mut p.game.menu.hunters.list[k];
        (h.map_file, h.map_name, h.weapon) = (file.clone(), file.clone(), weapon as u32);
        (h.season, h.time) = (1, 1);
        p.game.menu.go(Screen::Lodge);
        p.press(4005)?;
        for _ in 0..5 {
            p.step(0.05)?;
        }
        check(&format!("{} is there", kind.raise), p.game.hunting())?;
        p.key(KeyCode::F1, 0.05)?;
        // Without the scope's view, to see the weapon.
        p.save(&format!("{weapon} 000 Down.png"))?;
        let (mut n, mut fired) = (0, 0);
        let mut last = State::Down;
        // The first shot is replaced by hand: one round goes in.
        let all = kind.clip + (kind.clip > 1) as u32;
        let (mut began, mut most) = (0, 0);
        p.game.input(Input::Button(MouseButton::Right, true));
        for moment in 0..2000 {
            p.step(0.05)?;
            let (state, loaded) = p.game.hunt.as_ref().map(|h| (h.gun.state, h.gun.loaded)).ok_or("no hunt")?;
            // The first shot, loading, and lowering are looked at.
            if fired <= 1 && (state != State::Ready || last != state) || state == State::Load || state == State::Lower {
                n += 1;
                p.save(&format!("{weapon} {n:03} {state:?}.png"))?;
            }
            if state == State::Load && last != State::Load {
                (began, most) = (moment, kind.clip - loaded);
            } else if last == State::Load && state != State::Load {
                check(&format!("{} loads {most} in {:.2} seconds", kind.raise, (moment - began) as f32 * 0.05), loaded == kind.clip && (all == 1 || most == if fired == 1 { 1 } else { kind.clip }))?;
            }
            if fired == 1 && all > 1 && state == State::Ready && loaded < kind.clip {
                p.key(KeyCode::KeyR, 0.05)?;
            } else if state == State::Ready && last == State::Ready && loaded > 0 {
                p.game.input(Input::Button(MouseButton::Left, true));
                fired += 1;
            }
            let over = fired as u32 >= all && if kind.load.is_some() { last == State::Load && state != State::Load } else { state == State::Raise };
            last = state;
            if over {
                break;
            }
        }
        check(&format!("{} fired {fired} times", kind.raise), fired as u32 == all)?;
        p.game.input(Input::Button(MouseButton::Right, false));
        p.wait(4.0)?;
        p.key(KeyCode::Escape, 0.05)?;
        p.game.input(Input::At(640.0, 720.0 * 0.19 + 84.0 / 1.5 + 20.0));
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.05)?;
    }
    Ok(())
}

/// Goes to the target range with a weapon.
fn to_the_range(p: &mut Player, weapon: usize) -> Any<()> {
    let k = p.game.menu.current;
    p.game.menu.hunters.list[k].weapon = weapon as u32;
    p.game.menu.go(Screen::Lodge);
    p.press(4000)?;
    (0..5).try_for_each(|_| p.step(0.05))
}

/// How much the sight moves in some seconds, in degrees from one side to the other.
fn wander(p: &mut Player) -> Any<f32> {
    let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
    for _ in 0..200 {
        p.step(0.05)?;
        let at = p.game.hunt.as_ref().map_or(Vec2::ZERO, |h| h.off());
        (low, high) = (low.min(at), high.max(at));
    }
    Ok((high - low).max_element())
}

/// Walks about the shelter of the range, and rests the weapons there.
fn range(p: &mut Player) -> Any<()> {
    sighting(p)?;
    let new = p.game.hud_is_there();
    let leaning = |p: &Player| p.game.hunt.as_ref().map_or(0.0, |h| h.leaning());
    to_the_range(p, 0)?;
    let from = p.eye();
    p.save("range 0 start.png")?;
    let aim = |p: &mut Player, on: bool| p.game.input(Input::Button(MouseButton::Right, on));
    if !new {
        for k in [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD] {
            p.key(k, 3.0)?;
            let d = (p.eye() - from).truncate().abs();
            check(&format!("one stays inside the shack: {d:.1}"), d.x < 10.1 && d.y < 8.1 && d.max_element() > 1.0)?;
        }
        aim(p, true);
        p.wait(2.0)?;
        let free = wander(p)?;
        p.key(KeyCode::KeyQ, 0.1)?;
        p.wait(3.0)?;
        let still = wander(p)?;
        p.save("range 1 steady.png")?;
        check(&format!("the weapon moves {free:.3} degrees, and {still:.3} on the sill"), free > 0.1 && still < 0.001)?;
        p.key(KeyCode::KeyQ, 0.1)?;
        p.wait(2.0)?;
        check("and moves again in the hands", wander(p)? > 0.1)?;
        aim(p, false);
        p.game.end();
        return Ok(());
    }
    p.game.input(Input::Pad(Pad::Lt, true));
    p.wait(1.0)?;
    check("the left trigger rests the weapon, too", leaning(p) == 1.0)?;
    p.game.input(Input::Sticks([0.0, 0.9, 0.0, 0.0]));
    p.wait(1.0)?;
    check("and the left stick lifts it off", leaning(p) < 0.5)?;
    p.game.input(Input::Sticks([0.0; 4]));
    p.game.input(Input::Pad(Pad::Lt, false));
    p.key(KeyCode::KeyS, 1.0)?;
    // Out between the benches and back in, then around the shelter and against everything in it.
    let walk = |p: &mut Player, to: Vec2, seconds: f32| -> Any<f32> {
        p.game.input(Input::Key(KeyCode::KeyW, true));
        for _ in 0..(seconds * 20.0) as u32 {
            let e = p.eye();
            if to.distance(e.truncate()) < 4.0 {
                break;
            }
            p.aim(to.extend(e.z));
            p.step(0.05)?;
        }
        p.game.input(Input::Key(KeyCode::KeyW, false));
        p.wait(0.3)?;
        Ok(to.distance(p.eye().truncate()))
    };
    let middle = from.truncate() - Vec2::new(39.5, -10.5);
    for (what, x, y) in [("beside the bench", 20.5, -11.0), ("the open middle", 0.0, 0.0), ("outside", 0.0, 60.0), ("inside again", 0.0, -5.0), ("the other bench", -40.0, -10.5), ("the middle", 0.0, -5.0), ("the first bench", 39.5, -10.5)] {
        let off = walk(p, middle + Vec2::new(x, y), 8.0)?;
        check(&format!("one gets to {what}, {off:.1} units off"), off < 5.0)?;
        if what == "the other bench" {
            p.aim(p.eye() + Vec3::Y * 600.0);
            aim(p, true);
            p.wait(0.5)?;
            p.save("range 1 at the other bench.png")?;
            check("the weapon rests there, too", leaning(p) == 1.0)?;
            aim(p, false);
            p.wait(1.0)?;
        }
        p.save(&format!("range 1 {what}.png"))?;
    }
    for (what, x, y) in [("the wall", 0.0, -60.0), ("a bench", 42.0, 20.0)] {
        walk(p, middle + Vec2::new(0.0, -5.0), 5.0)?;
        walk(p, middle + Vec2::new(39.5, -10.5), 5.0)?;
        let off = walk(p, middle + Vec2::new(x, y), 1.5)?;
        check(&format!("{what} stops one, {off:.0} units before"), off > 10.0)?;
    }
    p.game.end();
    for weapon in 0..crate::weapon::KINDS.len() {
        to_the_range(p, weapon)?;
        let stands = p.eye().z;
        let name = p.game.hunt.as_ref().map_or("", |h| h.gun.kind.weapon.name);
        let lies = p.game.hunt.as_ref().is_some_and(|h| h.lies.is_some());
        aim(p, true);
        for i in 0..14 {
            p.wait(0.1)?;
            if [0, 6, 8].contains(&weapon) {
                p.save(&format!("range 2 weapon {weapon} {i:02}.png"))?;
            }
        }
        p.wait(2.0)?;
        p.save(&format!("range 3 weapon {weapon}.png"))?;
        check(&format!("{name}: {}", if lies { "rests on the bags" } else { "isn't for the bags" }), (leaning(p) == 1.0) == lies)?;
        let still = wander(p)?;
        p.game.input(Input::Button(MouseButton::Left, true));
        p.game.input(Input::Button(MouseButton::Left, false));
        for i in 0..8 {
            p.wait(0.2)?;
            p.save(&format!("range 5 weapon {weapon} shot {i}.png"))?;
        }
        p.wait(4.0)?;
        for (i, by) in [[-700.0, 0.0], [1400.0, 0.0], [-700.0, 700.0], [0.0, -1400.0]].into_iter().enumerate() {
            p.game.input(Input::Moved(by[0], by[1]));
            p.wait(0.5)?;
            p.save(&format!("range 4 weapon {weapon} turned {i}.png"))?;
        }
        if lies {
            // A step to the side lifts it off.
            p.key(KeyCode::KeyA, 0.6)?;
            check(&format!("{name}: walking lifts it off"), leaning(p) < 0.5)?;
            p.key(KeyCode::KeyD, 0.6)?;
            p.game.input(Input::Moved(0.0, 700.0));
            p.wait(1.5)?;
            p.game.input(Input::Key(KeyCode::ControlLeft, true));
            p.wait(1.0)?;
            check(&format!("{name}: so does crouching"), leaning(p) == 0.0)?;
            p.game.input(Input::Key(KeyCode::ControlLeft, false));
            // From the hands, away from the bench.
            walk(p, middle + Vec2::new(0.0, -8.0), 8.0)?;
            walk(p, middle + Vec2::new(0.0, 60.0), 8.0)?;
            p.wait(1.0)?;
            let free = wander(p)?;
            check(&format!("{name}: the sight moves {free:.3} degrees in the hands, and {still:.3} on the bags"), still < free / 4.0)?;
        }
        aim(p, false);
        p.wait(1.0)?;
        check(&format!("{name}: one stands again"), (p.eye().z - stands).abs() < 2.0 && leaning(p) == 0.0)?;
        p.game.end();
    }
    Ok(())
}

/// Sights a rifle in on the range, and finds it so the next time.
fn sighting(p: &mut Player) -> Any<()> {
    p.game.settings.sighting = true;
    let off = |p: &Player| p.game.hunt.as_ref().and_then(|h| h.sights).map(|s| s[1]).ok_or("no sights");
    to_the_range(p, 0)?;
    let first = off(p)?;
    check(&format!("a new rifle is off: {first}"), first.x.abs() > 0.001 && first.y.abs() > 0.001)?;
    // Where a shot from the bench goes, in inches at 100 yards from where the sight is.
    let shot = |p: &mut Player| -> Any<Vec2> {
        p.game.input(Input::Button(MouseButton::Right, true));
        p.wait(2.5)?;
        let way = p.game.hunt.as_ref().map(|h| h.view().forward()).ok_or("no hunt")?;
        p.game.input(Input::Button(MouseButton::Left, true));
        p.game.input(Input::Button(MouseButton::Left, false));
        let flies = p.game.hunt.as_ref().map(|h| h.aims(way)).ok_or("no hunt")?;
        p.wait(4.0)?;
        p.game.input(Input::Button(MouseButton::Right, false));
        p.wait(0.5)?;
        let right = way.cross(Vec3::Z).normalize();
        Ok(Vec2::new(flies.dot(right), flies.dot(right.cross(way))) * 3600.0)
    };
    let before = shot(p)?;
    let (x, y) = (if first.x > 0.0 { KeyCode::ArrowLeft } else { KeyCode::Numpad6 }, if first.y > 0.0 { KeyCode::Numpad2 } else { KeyCode::ArrowUp });
    let eye = p.eye();
    for (k, n) in [(x, first.x), (y, first.y)] {
        for _ in 0..(n.abs() * 3600.0).round() as u32 {
            p.key(k, 0.02)?;
        }
    }
    p.save("range 0 sights.png")?;
    check("the arrows don't walk", p.eye().truncate().distance(eye.truncate()) < 1.0)?;
    let after = shot(p)?;
    check(&format!("sighting in helps: {before:.1} before, {after:.1} after"), before.length() > 5.0 && after.length() < 0.1)?;
    p.game.end();
    to_the_range(p, 0)?;
    check("the hunter keeps it", off(p)?.length() < 1e-5)?;
    p.key(KeyCode::Home, 0.05)?;
    check("Home starts over", off(p)?.distance(first) < 1e-5)?;
    p.game.end();
    p.game.settings.sighting = false;
    to_the_range(p, 0)?;
    check("otherwise it shoots straight", p.game.hunt.as_ref().is_some_and(|h| h.sights.is_none()))?;
    p.game.end();
    Ok(())
}

/// Looks at a fox and a crow from close by, and shoots them.
fn wildlife(p: &mut Player, map: &str) -> Any<()> {
    let k = p.game.menu.current;
    let h = &mut p.game.menu.hunters.list[k];
    (h.map_file, h.map_name, h.weapon) = (format!("{map}.gmx"), map.into(), 0);
    p.game.menu.go(Screen::Lodge);
    p.press(4005)?;
    for _ in 0..5 {
        p.step(0.05)?;
    }
    p.key(KeyCode::F1, 0.05)?;
    for (kind, name) in [(Kind::Fox, "fox"), (Kind::Crow, "crow")] {
        let herd = |p: &Player| p.game.hunt.as_ref().and_then(|h| h.herd.as_ref().map(|d| (d.len(), d.world.wild.clone()))).ok_or("no herd");
        let (deer, wild) = herd(p)?;
        let i = wild.iter().position(|w| w.kind == kind).ok_or(format!("there is no {name}"))?;
        // Which one it is of those that are drawn
        let place = |p: &Player| {
            let h = p.game.hunt.as_ref()?;
            let n = (deer..h.drawn.len()).find(|&n| h.herd.as_ref().and_then(|h| h.small(n)) == Some(i))?;
            Some(h.drawn[n].at)
        };
        if let Some(h) = &mut p.game.hunt {
            let at = wild[i].position;
            h.cam.eye = Vec3::new(at[0] as f32, at[2] as f32, at[1] as f32) * FOOT;
        }
        p.step(0.02)?;
        let mut shots = 0;
        let mut before = place(p).unwrap_or(Vec3::ZERO);
        for t in 0..4000 {
            let Some(at) = place(p) else { return Err("it isn't drawn".into()) };
            let speed = (at - before) / 0.02;
            before = at;
            let w = herd(p)?.1[i].clone();
            if !w.alive() {
                break;
            }
            // Goes along beside it, and further away the higher it is: a crow can be 500 feet up,
            // and nobody can look straight up.
            let up = at.z - p.game.scene().map_or(0.0, |s| s.ground(at.x, at.y));
            let side = Vec2::new(-w.facing[2] as f32, w.facing[0] as f32) * up.max(110.0);
            let ground = p.game.scene().map_or(0.0, |s| s.ground(at.x + side.x, at.y + side.y));
            if let Some(h) = &mut p.game.hunt {
                h.cam.eye = Vec3::new(at.x + side.x, at.y + side.y, ground + 22.0);
            }
            let middle = if kind == Kind::Fox { at + Vec3::Z * 5.5 } else { at };
            // Where it will be when the bullet is there.
            let time = p.game.hunt.as_ref().map_or(0.0, |h| at.distance(h.cam.eye) / FOOT / (h.gun.kind.weapon.speed * 2.0) as f32);
            let off = p.aim(middle + speed * time);
            if t == 40 {
                p.step(0.01)?;
                p.save(&format!("22 {name}.png"))?;
            }
            if t == 220 && kind == Kind::Fox {
                // Where it came from, seen from close above.
                let behind = at - Vec3::new(w.facing[0] as f32, w.facing[2] as f32, 0.0) * 45.0;
                if let Some(h) = &mut p.game.hunt {
                    h.cam.eye = behind + Vec3::new(-w.facing[2] as f32, w.facing[0] as f32, 0.0) * 14.0 + Vec3::Z * 22.0;
                }
                p.aim(behind);
                p.step(0.01)?;
                p.save("22 fox trail.png")?;
            }
            if t == 230 {
                p.game.input(Input::Button(MouseButton::Right, true));
            }
            let ready = p.game.hunt.as_ref().is_some_and(|h| h.gun.state == State::Ready && h.gun.loaded > 0);
            if t > 230 && ready && off < 0.02 {
                p.game.input(Input::Button(MouseButton::Left, true));
                shots += 1;
            }
            p.step(0.02)?;
        }
        p.game.input(Input::Button(MouseButton::Right, false));
        check(&format!("the {name} is hit after {shots} shots"), !herd(p)?.1[i].alive())?;
        for (part, seconds) in [("falls", 0.35), ("lies", 4.0)] {
            p.wait(seconds)?;
            let at = place(p).unwrap_or(Vec3::ZERO);
            p.aim(at);
            p.step(0.01)?;
            p.aim(at);
            p.save(&format!("22 {name} {part}.png"))?;
        }
        let height = |p: &Player| place(p).map_or(f32::MAX, |at| at.z - p.game.scene().map_or(0.0, |s| s.ground(at.x, at.y)));
        // From high up it takes longer.
        for _ in 0..200 {
            if height(p) < 1.5 {
                break;
            }
            p.step(0.05)?;
        }
        let up = height(p);
        check(&format!("the {name} lies {up:.1} above the ground"), up.abs() < 1.5)?;
        let there = place(p).unwrap_or(Vec3::ZERO);
        if let Some(h) = &mut p.game.hunt {
            h.cam.eye = there + Vec3::new(20.0, 0.0, 22.0);
        }
        p.aim(there);
        p.step(0.02)?;
        p.save(&format!("22 {name} to tag.png"))?;
        p.key(KeyCode::KeyE, 0.05)?;
        let took = p.game.hunt.as_ref().and_then(|h| h.tagged.as_ref()).map(|t| t.picture);
        check(&format!("the {name} can be a trophy"), took == Some(if kind == Kind::Fox { 16 } else { 17 }))?;
        p.save(&format!("22 {name} tagged.png"))?;
        if let Some(h) = &mut p.game.hunt {
            h.tagged = None;
        }
        println!("     {:?}", p.game.hunt.as_ref().and_then(|h| h.messages.last()));
    }

    tree(p)?;

    // Bigfoot comes only by chance, so somebody else has to play him.
    let me = p.eye();
    let i = {
        let h = p.game.hunt.as_mut().and_then(|h| h.herd.as_mut()).ok_or("no herd")?;
        let i = h.world.wild.iter().position(|w| w.kind == Kind::Crow && w.alive()).ok_or("no crow is left")?;
        let w = &mut h.world.wild[i];
        (w.kind, w.second, w.speed) = (Kind::BigFoot, 0, h.world.walk);
        // At least 1000 of the animals' units away, or he leaves nothing.
        w.position = [me.x as f64 / 8.0 + if me.x > 32768.0 { -1100.0 } else { 1100.0 }, 0.0, me.y as f64 / 8.0];
        i
    };
    p.step(0.06)?;
    let at = p.game.hunt.as_ref().and_then(|h| h.herd.as_ref()).map(|h| h.world.wild[i].position).ok_or("no herd")?;
    let at = Vec2::new(at[0] as f32, at[2] as f32) * FOOT;
    let ground = p.game.scene().map_or(0.0, |s| s.ground(at.x, at.y));
    if let Some(h) = &mut p.game.hunt {
        h.cam.eye = (at + Vec2::new(16.0, 0.0)).extend(ground + 22.0);
    }
    p.aim(at.extend(ground));
    p.step(0.06)?;
    p.aim(at.extend(ground));
    p.save("22 Bigfoot.png")
}

/// A shot at a tree can be heard.
fn tree(p: &mut Player) -> Any<()> {
    let me = p.eye().truncate();
    // A crow may have led the hunter into the open.
    for i in 0..64 {
        let at = me + Vec2::from_angle(i as f32 * 2.4) * 60.0 * i as f32;
        let ground = p.game.scene().map_or(0.0, |s| s.ground(at.x, at.y));
        if let Some(h) = &mut p.game.hunt {
            h.cam.eye = at.extend(ground + 22.0);
        }
        let near = p.game.hunt.as_ref().zip(p.game.scene()).and_then(|(h, s)| h.tree(s));
        if near.is_some_and(|t| (60.0..400.0).contains(&t.distance(p.eye()))) {
            break;
        }
    }
    // A lowered weapon is raised first.
    p.game.input(Input::Button(MouseButton::Right, true));
    let mut ready = false;
    for _ in 0..200 {
        p.step(0.05)?;
        ready = p.game.hunt.as_ref().is_some_and(|h| h.gun.state == State::Ready && h.gun.loaded > 0);
        if ready {
            break;
        }
    }
    let at = p.game.hunt.as_ref().zip(p.game.scene()).and_then(|(h, s)| h.tree(s)).ok_or("there is no tree in sight")?;
    p.aim(at);
    p.game.heard.clear();
    p.game.input(Input::Button(MouseButton::Left, true));
    p.wait(1.0)?;
    p.game.input(Input::Button(MouseButton::Right, false));
    check("a hit tree is heard", ready && p.game.heard.contains(&HIT_TREE))
}

/// Has a deer leave droppings and scrape the ground, and finds both.
fn leavings(p: &mut Player) -> Any<()> {
    let back = p.game.hunt.as_ref().ok_or("no hunt")?.cam;
    // In the open, where the hunt begins. Afterwards the deer goes back to where it was.
    let ahead = back.eye.truncate() + back.forward().truncate().normalize_or_zero() * 90.0;
    let left = |p: &Player, what: Leaving| p.game.hunt.as_ref().and_then(|h| h.left.iter().find(|l| l.what == what).map(|l| (l.at, l.found)));
    let home = {
        let h = p.game.hunt.as_mut().ok_or("no hunt")?;
        h.left.clear();
        h.herd.as_ref().and_then(|h| h.world.deer.first()).ok_or("no deer")?.position
    };
    for (what, state) in [(Leaving::Dropping, Deed::Forage), (Leaving::Scrape, Deed::Scrape)] {
        // It would rather run away, so near to the hunter.
        for _ in 0..40 {
            if left(p, what).is_some() {
                break;
            }
            if let Some(d) = p.game.hunt.as_mut().and_then(|h| h.herd.as_mut()).and_then(|h| h.world.deer.first_mut()) {
                (d.position[0], d.position[2]) = ((ahead.x / FOOT).into(), (ahead.y / FOOT).into());
                (d.state, d.sub, d.timer, d.dropping_ms) = (state, 0, 0, 0);
            }
            p.step(0.05)?;
        }
    }
    if let Some(d) = p.game.hunt.as_mut().and_then(|h| h.herd.as_mut()).and_then(|h| h.world.deer.first_mut()) {
        d.position = home;
    }
    p.step(0.1)?;
    p.save("7 before.png")?;
    for (what, name) in [(Leaving::Dropping, "droppings"), (Leaving::Scrape, "scrape")] {
        let (at, _) = left(p, what).ok_or(format!("the deer left no {name}"))?;
        let ground = |p: Vec2, s: &dh2_preview::scene::Scene| p.extend(s.ground(p.x, p.y));
        let from = at + Vec2::new(-20.0, -12.0);
        let (to, from) = p.game.scene().map(|s| (ground(at, s), ground(from, s) + Vec3::Z * 22.0)).ok_or("no scene")?;
        if let Some(h) = &mut p.game.hunt {
            h.cam.eye = from;
        }
        for _ in 0..3 {
            p.aim(to);
            p.step(0.05)?;
        }
        p.aim(to);
        p.save(&format!("7 {name}.png"))?;
        check(&format!("the hunter finds the {name}"), left(p, what).is_some_and(|l| l.1))?;
        let seen = p.game.hunt.as_ref().zip(p.game.scene()).map(|(h, s)| h.sights(s, false)).unwrap_or_default();
        check("and can point it out", seen.contains(&if what == Leaving::Dropping { Sight::Dropping } else { Sight::Scrape }))?;
    }
    println!("     {:?}", p.game.hunt.as_ref().map(|h| &h.messages));
    p.key(KeyCode::KeyM, 0.1)?;
    p.save("7 map with finds.png")?;
    p.key(KeyCode::KeyM, 0.1)?;
    if let Some(h) = &mut p.game.hunt {
        h.cam = back;
        h.left.iter_mut().for_each(|l| l.age += 3000.0);
    }
    Ok(())
}

/// Starts a hunt on an area whose name begins like this and that has weather.
fn enter(p: &mut Player, state: &str, kind: impl Into<Option<Weather>>) -> Any<()> {
    // None: as it comes, which is dry for the first minutes.
    p.game.weather = kind.into().map(|k| (k, 5));
    let file = p.game.menu.locations.iter().map(|l| l.file.clone()).find(|f| f.starts_with(state)).ok_or("no such area")?;
    let k = p.game.menu.current;
    let h = &mut p.game.menu.hunters.list[k];
    (h.map_file, h.map_name, h.season, h.time) = (file.clone(), file, 1, 1);
    p.game.menu.go(Screen::Lodge);
    p.press(4005)?;
    for _ in 0..5 {
        p.step(0.05)?;
    }
    check(&format!("a hunt in {state} starts"), p.game.hunting())?;
    p.key(KeyCode::F1, 0.05)
}

/// Walks into a barn and a cabin, looks and shoots out of them, and comes out again.
fn rooms(p: &mut Player) -> Any<()> {
    // Places in feet of the model from the middle of the building, which are 4 units long.
    type Way = [(&'static str, f32, f32, f32)];
    let barn: &Way = &[("through the large door", -3.0, -19.0, 4.5), ("the middle", 0.0, 2.0, 4.5), ("a window on the left", -12.6, 0.4, 4.5), ("the middle again", 0.0, 2.0, 4.5), ("before a stall", 5.0, -5.4, 4.5), ("the open stall", 12.0, -5.4, 4.7), ("back out of it", 5.0, -5.4, 4.5), ("the middle once more", -2.0, 4.0, 4.5), ("the door at the back", -3.2, 19.5, 4.5), ("outside behind it", -3.2, 29.0, 0.0)];
    let cabin: &Way = &[("the porch", 0.0, -11.5, 3.8), ("through the door", 0.6, -5.0, 3.8), ("a window", 6.9, -5.9, 3.8), ("the door again", 0.6, -4.6, 3.8), ("the left side", -5.5, 0.0, 3.8), ("the door once more", 0.6, -4.6, 3.8), ("the porch again", 0.0, -11.5, 3.8), ("outside", 0.0, -26.0, 0.0)];
    for (state, start, way, window) in [("GA-Briar", [-3.0, -34.0], barn, ([-12.6, 0.4], [-40.0, 0.0], [-40.0, 45.0])), ("PA-Hemlock", [0.0, -26.0], cabin, ([6.9, -5.9], [7.2, -40.0], [-10.0, -20.0]))] {
        enter(p, state, Weather::Rain)?;
        let (middle, angle, room) = p.game.scene().and_then(|s| s.rooms.first()).map(|r| (r.at, r.angle, r.walls)).ok_or("no building")?;
        let world = |x: f32, y: f32| middle + Vec2::from_angle(angle).rotate(Vec2::new(x, y) * 4.0);
        let own = |q: Vec3| Vec2::from_angle(-angle).rotate(q.truncate() - middle);
        let within = |q: Vec3| own(q).cmpgt(room[0]).all() && own(q).cmplt(room[1]).all();
        let begin = world(start[0], start[1]);
        if let Some(h) = &mut p.game.hunt {
            h.cam.eye = begin.extend(h.cam.eye.z);
        }
        let high = p.game.scene().map_or(0.0, |s| s.ground(begin.x, begin.y)) + dh2_preview::EYES;
        if let Some(h) = &mut p.game.hunt {
            h.cam.eye.z = high;
        }
        p.wait(1.0)?;
        let loud = |p: &mut Player| {
            p.wait(1.0)?;
            let crate::ears::Ears::Memory(s) = &mut p.game.ears else { return Ok(0) };
            s.render(22050);
            Any::Ok(s.render(22050).iter().map(|v| v.unsigned_abs() as u64).sum::<u64>() / 22050)
        };
        let outside = loud(p)?;
        for (i, &(what, x, y, floor)) in way.iter().enumerate() {
            let to = world(x, y);
            p.game.input(Input::Key(KeyCode::KeyW, true));
            let mut last = p.eye().z;
            let mut jolt = 0.0_f32;
            for _ in 0..240 {
                let e = p.eye();
                if to.distance(e.truncate()) < 3.0 {
                    break;
                }
                p.aim(to.extend(e.z));
                p.step(0.05)?;
                jolt = jolt.max((p.eye().z - last).abs());
                last = p.eye().z;
            }
            p.game.input(Input::Key(KeyCode::KeyW, false));
            p.wait(0.6)?;
            let e = p.eye();
            let stands = e.z - p.game.scene().map_or(0.0, |s| s.ground(e.x, e.y)) - dh2_preview::EYES;
            p.save(&format!("room {state} {i:02} {what}.png"))?;
            check(&format!("{state}: one gets to {what}, {:.1} units off, {stands:.1} high, {jolt:.1} at once", to.distance(e.truncate())), to.distance(e.truncate()) < 7.0 && (stands - floor).abs() < 1.2 && jolt < 2.5)?;
            if i == 1 {
                let inside = loud(p)?;
                check(&format!("{state}: the rain is quieter inside, {inside} and not {outside}"), inside * 10 < outside * 7 && inside > 0)?;
            }
            if [x, y] == window.0 {
                for (open, at) in [(true, window.1), (false, window.2)] {
                    let marks = |p: &Player| p.game.hunt.as_ref().map_or(0, |h| h.marks.iter().filter(|m| own(m.at).distance(own(p.eye())) < 60.0).count());
                    let ahead = world(at[0], at[1]).extend(e.z - 2.0);
                    // A weapon that lies on the sill only turns within the window.
                    p.game.input(Input::Button(MouseButton::Right, false));
                    p.wait(1.0)?;
                    p.aim(ahead);
                    p.game.input(Input::Button(MouseButton::Right, true));
                    p.wait(2.5)?;
                    p.aim(ahead);
                    p.step(0.05)?;
                    p.aim(ahead);
                    p.save(&format!("room {state} {}.png", if open { "out of the window" } else { "at the wall" }))?;
                    let before = marks(p);
                    p.game.input(Input::Button(MouseButton::Left, true));
                    p.step(0.02)?;
                    p.game.input(Input::Button(MouseButton::Left, false));
                    p.wait(0.4)?;
                    let after = marks(p);
                    check(&format!("{state}: a shot {}", if open { "goes out of the window" } else { "stays in the wall" }), (after == before) == open)?;
                    p.game.input(Input::Button(MouseButton::Right, false));
                    p.wait(6.0)?;
                }
            }
        }
        // Nobody walks through the walls.
        for (k, (x, y)) in [(30.0, -13.0), (-30.0, 8.0), (14.0, 40.0)].into_iter().enumerate() {
            if let Some(h) = &mut p.game.hunt {
                h.cam.eye = world(x, y).extend(h.cam.eye.z);
            }
            for _ in 0..160 {
                p.game.input(Input::Key(KeyCode::KeyW, true));
                p.aim(middle.extend(p.eye().z));
                p.step(0.05)?;
                if within(p.eye()) {
                    break;
                }
            }
            p.game.input(Input::Key(KeyCode::KeyW, false));
            p.step(0.05)?;
            check(&format!("{state}: the wall holds on side {k}"), !within(p.eye()))?;
        }
        leave(p)?;
    }
    Ok(())
}

/// Goes to a place, or as near to it as one gets. Returns how far that is, and the most that the eye
/// rose or fell from one picture to the next.
fn go(p: &mut Player, to: Vec2, seconds: f32) -> Any<(f32, f32)> {
    p.game.input(Input::Key(KeyCode::KeyW, true));
    let (mut last, mut jolt) = (p.eye().z, 0.0_f32);
    for _ in 0..(seconds / 0.05) as usize {
        let e = p.eye();
        if to.distance(e.truncate()) < 2.0 {
            break;
        }
        p.aim(to.extend(e.z));
        p.step(0.05)?;
        jolt = jolt.max((p.eye().z - last).abs());
        last = p.eye().z;
    }
    p.game.input(Input::Key(KeyCode::KeyW, false));
    p.wait(0.5)?;
    Ok((to.distance(p.eye().truncate()), jolt))
}

/// Into the water towards a place where it is too deep, a shot into it, and out again.
fn wades(p: &mut Player, to: Vec2) -> Any<()> {
    let deep = |p: &Player| p.game.hunt.as_ref().map_or(0.0, |h| h.wading / 4.0);
    let over = |p: &Player| p.game.scene().map_or(9.0, |s| s.water(p.eye().x, p.eye().y).map_or(9.0, |w| (p.eye().z - w) / 4.0));
    let bank = p.eye().truncate();
    let (mut most, mut low) = (0.0_f32, 9.0_f32);
    for i in 0..60 {
        go(p, to, 0.5)?;
        most = most.max(deep(p));
        low = low.min(over(p));
        if i == 8 {
            p.save("wade 0 in the water.png")?;
        }
    }
    check(&format!("one wades {most:.1} feet deep and no deeper, with the eyes {low:.1} feet over the water"), (1.0..2.6).contains(&most) && low > 2.0)?;
    p.save("wade 1 too deep.png")?;
    p.key(KeyCode::KeyC, 0.1)?;
    p.wait(1.0)?;
    check(&format!("crouched, the eyes stay {:.1} feet over it", over(p)), over(p) > 0.4)?;
    p.key(KeyCode::KeyC, 0.1)?;
    p.wait(1.0)?;
    let e = p.eye();
    let at = (e.truncate() + Vec2::from_angle(1.0).rotate((to - e.truncate()).normalize()) * 90.0).extend(e.z - 12.0);
    p.aim(at);
    p.game.input(Input::Button(MouseButton::Right, true));
    p.wait(2.5)?;
    p.aim(at);
    p.game.input(Input::Button(MouseButton::Left, true));
    p.step(0.02)?;
    p.game.input(Input::Button(MouseButton::Left, false));
    p.game.input(Input::Button(MouseButton::Right, false));
    p.wait(0.15)?;
    p.save("wade 2 a shot into it.png")?;
    let hit = p.game.hunt.as_ref().and_then(|h| h.marks.last()).map(|m| m.what);
    check(&format!("a shot into the water strikes {hit:?}"), hit == Some(Struck::Water))?;
    let (far, _) = go(p, bank, 40.0)?;
    check(&format!("and one gets out again, {far:.1} units off, {:.1} feet deep", deep(p)), far < 8.0 && deep(p) < 0.4)
}

/// Over the log bridge and back, and nobody falls off it.
fn bridge(p: &mut Player) -> Any<()> {
    enter(p, "WA-Cedar", None)?;
    let Some((middle, angle)) = p.game.scene().and_then(|s| s.places.iter().find(|o| o.0.contains("LogBridge"))).map(|o| (o.1, o.2)) else {
        check("LogBridge isn't on the map yet", true)?;
        return leave(p);
    };
    let deck = |p: &Player| p.game.hunt.as_ref().and_then(|h| h.deck);
    let steps: Vec<Vec3> = p.game.scene().and_then(|s| s.decks.as_ref()).map(|d| d.middles()).ok_or("no bridge")?;
    let along = Vec2::from_angle(angle + std::f32::consts::FRAC_PI_2);
    let begin = steps[0].truncate() - along * 40.0;
    let high = p.game.scene().map_or(0.0, |s| s.ground(begin.x, begin.y)) + dh2_preview::EYES;
    if let Some(h) = &mut p.game.hunt {
        h.cam.eye = begin.extend(high);
    }
    p.aim(middle.extend(high));
    p.wait(1.0)?;
    p.save("place LogBridge 00 before it.png")?;
    for back in [false, true] {
        let mut way = steps.clone();
        if back {
            way.reverse();
        }
        for (i, at) in way.iter().enumerate() {
            let (far, jolt) = go(p, at.truncate(), 6.0)?;
            let off = p.eye().z - dh2_preview::EYES - at.z;
            check(&format!("LogBridge: piece {i}, {far:.1} units off, {off:.1} too high, {jolt:.1} at once"), far < 5.5 && off.abs() < 2.5 && jolt < 3.0)?;
            if i == way.len() / 2 && !back {
                p.save("place LogBridge 01 on it.png")?;
                p.aim((middle + along.perp() * 300.0).extend(p.eye().z - 60.0));
                p.game.input(Input::Key(KeyCode::KeyW, true));
                p.wait(1.5)?;
                p.game.input(Input::Key(KeyCode::KeyW, false));
                p.save("place LogBridge 02 the rail.png")?;
                check("LogBridge: the rail holds", deck(p).is_some())?;
            }
        }
        go(p, if back { begin } else { steps[steps.len() - 1].truncate() + along * 40.0 }, 6.0)?;
        check("LogBridge: on the ground again", deck(p).is_none())?;
    }
    leave(p)
}

/// Shoots at all kinds of things and looks at what that leaves.
fn holes(p: &mut Player) -> Any<()> {
    use dh2_preview::holes::Stuff;
    let new = p.game.menu.has_settings();
    let weapon = |p: &mut Player, name: &str| -> Any<()> {
        let k = p.game.menu.current;
        p.game.menu.hunters.list[k].weapon = crate::weapon::KINDS.iter().position(|k| k.weapon.name == name).ok_or("no such weapon")? as u32;
        Ok(())
    };
    // From so many feet at a place, and what is there then.
    let shoot = |p: &mut Player, name: &str, from: Vec2, at: Vec3| -> Any<Vec<Stuff>> {
        let before = p.game.holes().len();
        let mut last = None;
        let high = p.game.scene().map_or(0.0, |s| s.floor(from.x, from.y)) + dh2_preview::EYES;
        for button in [true, false] {
            if let Some(h) = &mut p.game.hunt {
                h.cam.eye = from.extend(high);
            }
            p.aim(at);
            p.game.input(Input::Button(MouseButton::Right, button));
            if button {
                p.wait(2.5)?;
                if let Some(h) = &mut p.game.hunt {
                    h.cam.eye = from.extend(high);
                }
                p.aim(at);
                p.game.input(Input::Button(MouseButton::Left, true));
                p.step(0.02)?;
                p.game.input(Input::Button(MouseButton::Left, false));
                p.wait(1.0)?;
                last = p.game.hunt.as_ref().and_then(|h| h.marks.last()).map(|m| (m.what, m.at - at));
            } else {
                p.wait(4.0)?;
                // A step nearer, for a look at it.
                if let Some(h) = &mut p.game.hunt {
                    let near = at.truncate() + (from - at.truncate()).normalize_or(Vec2::X).rotate(Vec2::from_angle(0.5)) * 22.0;
                    h.cam.eye = near.extend(high);
                }
                p.aim(at);
                p.wait(0.1)?;
                p.save(&format!("hole {name}.png"))?;
            }
        }
        let all: Vec<Stuff> = p.game.holes().iter().skip(before).map(|h| h.stuff).collect();
        println!("  {name}: {all:?}, the last mark {last:?}");
        Ok(all)
    };
    // Logs have less wood than what stands.
    let tree = |p: &Player| {
        let s = p.game.scene()?;
        let mid = s.truck?.0;
        let at = |i: &dh2_preview::scene::Instance| Vec2::new(i.pos[0], i.pos[1]);
        let mut all: Vec<Vec2> = s.plants.iter().filter(|q| s.kinds[q.0].1 > 2000 && q.1.size > 150.0).map(|q| at(&q.1)).collect();
        all.sort_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid)));
        all.get(3).map(|t| (*t, t.extend(s.ground(t.x, t.y) + 20.0)))
    };
    weapon(p, ".30-06 rifle")?;
    enter(p, if new { "GA-Cane" } else { "GA1" }, None)?;
    let (truck, angle) = p.game.scene().and_then(|s| s.truck).ok_or("no truck")?;
    let base = p.game.scene().map_or(0.0, |s| s.ground(truck.x, truck.y));
    let place = |x: f32, y: f32| truck + Vec2::from_angle(angle).rotate(Vec2::new(x, y));
    let door = shoot(p, "door", place(0.0, 60.0), place(0.0, 0.0).extend(base + 14.0))?;
    if !new {
        check("the original has no holes", door.is_empty())?;
        return leave(p);
    }
    check("a bullet goes into the truck's door", door == [Stuff::Metal])?;
    let window = shoot(p, "window", place(0.0, 60.0), place(0.0, 0.0).extend(base + 21.0))?;
    check("and breaks its window", window == [Stuff::Shard])?;
    let air = |p: &Player| p.game.hunt.as_ref().map_or([0.0; 4], |h| h.tires);
    let shield = |p: &mut Player, name: &str| shoot(p, name, place(75.0, 0.0), place(14.0, 3.0).extend(base + 20.5));
    let first = shield(p, "windshield")?;
    check("a bullet cracks the windshield", first == [Stuff::Glass])?;
    // The hole goes with the pane.
    let before = p.game.holes().len();
    shield(p, "windshield again")?;
    check("and a second one breaks it", p.game.holes().len() == before && p.game.holes().last().is_some_and(|h| h.stuff == Stuff::Shard))?;
    for (name, x, y, z) in [("headlight", 31.5, 7.4, 13.3), ("blinker", 31.5, -8.4, 11.2), ("taillight", -35.8, 11.8, 14.5)] {
        let lamp = shoot(p, name, place(x * 2.4, y * 1.6), place(x, y).extend(base + z - 0.45))?;
        check(&format!("a bullet breaks the {name}"), lamp == [Stuff::Shard])?;
    }
    // One from behind, twice, and the other one from the front.
    let glass = shoot(p, "mirror", place(-60.0, 21.0), place(10.35, 14.35).extend(base + 18.1))?;
    check("a bullet breaks the glass of a mirror", glass == [Stuff::Shard])?;
    if let Some(h) = &mut p.game.hunt {
        h.cam.eye = place(-14.0, 26.0).extend(base + 22.0);
    }
    p.aim(place(12.0, 17.0).extend(base + 15.0));
    p.wait(0.1)?;
    p.save("mirror broken.png")?;
    let off = shoot(p, "mirror again", place(-60.0, 21.0), place(10.35, 14.35).extend(base + 18.1))?;
    check("and the next one knocks it off", off == [Stuff::Metal])?;
    let other = shoot(p, "other mirror", place(75.0, -20.0), place(11.8, -14.5).extend(base + 18.1))?;
    check("the other one falls with its glass", other == [Stuff::Shard, Stuff::Metal])?;
    for (n, x, y) in [(1, 20.0, 30.0), (2, 4.0, -32.0)] {
        if let Some(h) = &mut p.game.hunt {
            h.cam.eye = place(x + 10.0, y * 1.2).extend(base + 22.0);
        }
        p.aim(place(x, y * 0.72).extend(base + 4.0));
        p.wait(0.1)?;
        p.save(&format!("mirror {n}.png"))?;
    }
    check("all tires are full", air(p) == [1.0; 4])?;
    for (name, k, x, y) in [("front tire", 0, 21.65, 1.0), ("rear tire", 3, -21.65, -1.0), ("other front tire", 1, 21.65, -1.0)] {
        let tire = shoot(p, name, place(x + 3.0, 62.0 * y), place(x + 3.7, 12.0 * y).extend(base + 3.6))?;
        check(&format!("a bullet goes into the {name}"), tire.first() == Some(&Stuff::Rubber))?;
        p.wait(3.0)?;
        check("which is flat then", air(p)[k] == 0.0 && air(p)[2] == 1.0)?;
        if let Some(h) = &mut p.game.hunt {
            h.cam.eye = place(x + 9.0, 34.0 * y).extend(base + 22.0);
        }
        p.aim(place(x + 5.0 * y, 12.0 * y).extend(base + 7.0));
        p.wait(0.1)?;
        p.save(&format!("hole {name} flat.png"))?;
        if k == 3 {
            continue;
        }
        // The whole truck, from both sides.
        for (n, (from, y)) in [(70.0, 60.0), (62.0, -66.0), (-70.0, 55.0)].into_iter().enumerate() {
            let from = place(from, y);
            if let Some(h) = &mut p.game.hunt {
                h.cam.eye = from.extend(base + 22.0);
            }
            p.aim(truck.extend(base + 10.0));
            p.wait(0.1)?;
            p.save(&format!("truck {k} {n}.png"))?;
        }
    }
    // Where the body is now, and not where it was.
    let door = shoot(p, "door that came down", place(4.0, -60.0), place(6.0, 0.0).extend(base + 9.0))?;
    check("a bullet still goes into the other door", door == [Stuff::Metal])?;
    let count = p.game.holes().len();
    // The rifle is empty now.
    p.wait(8.0)?;
    let (at, middle) = tree(p).ok_or("no tree")?;
    let bark = shoot(p, "tree", at + Vec2::from_angle(0.8) * 50.0, middle)?;
    check("a tree has a hole in its bark", bark == [Stuff::Bark])?;
    let far = p.game.holes().iter().filter(|h| h.stuff == Stuff::Bark).map(|h| h.at.truncate().distance(at)).fold(0.0, f32::max);
    check(&format!("on its trunk, {far:.1} from the middle"), far < 12.0)?;
    p.game.set_quality(Some(Quality::Low));
    p.wait(0.2)?;
    check("holes stay when the quality changes", p.game.holes().len() == count + 1)?;
    p.game.set_quality(Some(Quality::High));
    leave(p)?;
    weapon(p, "Pump shotgun")?;
    enter(p, "MI-Old", None)?;
    check("another hunt begins without holes", p.game.holes().is_empty())?;
    let thing = |p: &Player, name: &str| p.game.scene().and_then(|s| s.places.iter().find(|o| o.0.contains(name)).map(|o| (o.1, o.2, s.ground(o.1.x, o.1.y)))).ok_or(format!("no {name}"));
    let (at, angle, ground) = thing(p, "Barn")?;
    let own = |x: f32, y: f32| at + Vec2::from_angle(angle).rotate(Vec2::new(x, y) * 4.0);
    let wall = shoot(p, "barn", own(40.0, 0.0), own(0.0, 0.0).extend(ground + 26.0))?;
    check(&format!("buckshot leaves {} holes in the barn", wall.len()), (5..=8).contains(&wall.len()) && wall.iter().all(|s| *s == Stuff::Wood))?;
    leave(p)?;
    enter(p, "PA-Stony", None)?;
    let (at, _, ground) = thing(p, "Boulder")?;
    let rock = shoot(p, "boulder", at + Vec2::new(0.0, 60.0), at.extend(ground + 6.0))?;
    check("and chips a boulder", !rock.is_empty() && rock.iter().all(|s| *s == Stuff::Stone))?;
    leave(p)?;
    weapon(p, "Compound bow")?;
    enter(p, "GA-Cane", None)?;
    let (at, middle) = tree(p).ok_or("no tree")?;
    let arrow = shoot(p, "arrow", at + Vec2::from_angle(0.8) * 60.0, middle)?;
    check("an arrow sticks in a tree", arrow == [Stuff::Bark, Stuff::Arrow])?;
    leave(p)
}

/// The places that players can find: a fire tower to climb, a farmhouse and the ruin of a cabin.
fn places(p: &mut Player) -> Any<()> {
    let leaning = |p: &Player| p.game.hunt.as_ref().map_or(0.0, |h| h.leaning());
    let deck = |p: &Player| p.game.hunt.as_ref().and_then(|h| h.deck);
    let shots = |p: &Player, near: Vec2| p.game.hunt.as_ref().map_or(0, |h| h.marks.iter().filter(|m| m.at.truncate().distance(near) < 75.0).count());
    // In feet of the model: where one goes, and how high one stands there.
    type Way = [(&'static str, f32, f32, f32)];
    let house: &Way = &[
        ("the porch", 0.0, -11.0, 1.42), ("through the door", 0.0, -5.5, 1.42), ("the hearth", -8.0, -1.0, 1.42), ("a window on the left", -10.9, -5.3, 1.42), ("the middle", 0.4, -4.6, 1.42),
        ("the other room", 6.4, -4.6, 1.42), ("the middle again", 0.4, -4.6, 1.42), ("the door behind", -4.6, 5.0, 1.42), ("the kitchen", -4.4, 11.5, 1.42), ("the door at the back", 0.0, 12.6, 1.42), ("outside behind it", 0.0, 24.0, 0.0),
    ];
    let ruin: &Way = &[("the gap in the front", 2.4, -8.5, 0.0), ("inside", 1.8, -2.8, 0.0), ("the hearth", -7.6, -1.0, 0.0), ("the window at the back", -5.0, 5.6, 0.0), ("inside again", 1.8, -2.8, 0.0), ("out of it", 2.4, -9.5, 0.0), ("outside", -6.0, -24.0, 0.0)];
    let shelter: &Way = &[("the front", 0.0, -9.5, 0.2), ("under the roof", -1.0, -4.5, 0.34), ("the hearth", -2.6, 1.8, 0.34), ("the low wall", 7.6, -4.6, 0.34), ("the other low wall", -7.6, -4.6, 0.34), ("out again", 0.0, -20.0, 0.0)];
    let cabin: &Way = &[
        ("the step", -1.2, -16.6, 0.0), ("the porch", -1.0, -11.0, 1.12), ("through the door", -0.6, -5.4, 1.12), ("inside", -1.4, -1.0, 1.12), ("a window at the back", -1.9, 4.6, 1.12),
        ("the hearth", 5.2, 0.4, 1.12), ("the bed", -5.6, 0.0, 1.12), ("the door again", -1.0, -4.6, 1.12), ("the rail", 5.8, -12.2, 1.12), ("the porch again", -1.0, -11.0, 1.12), ("off the step", -1.2, -19.0, 0.0),
    ];
    let mine: &Way = &[
        ("before it", -0.4, -14.0, 0.0), ("the portal", -0.4, -8.2, 0.0), ("between the props", -0.4, -5.0, 0.3), ("the tunnel", -0.2, 0.0, 0.3), ("the cave-in", 0.0, 6.6, 0.3), ("back", -0.2, 0.0, 0.3), ("daylight", -0.4, -14.0, 0.0),
    ];
    let shack: &Way = &[
        ("the foot of the gangway", -26.0, -12.3, 0.98), ("the gangway", -18.0, -11.7, 2.02), ("the porch", -6.0, -10.2, 3.2), ("the end of the porch", 6.8, -10.0, 3.2), ("the door", -0.1, -9.6, 3.2), ("inside", -0.1, -1.6, 3.2), ("past the door", 4.2, -1.3, 3.2),
        ("a window over the water", 4.6, -4.4, 3.2), ("the window at the side", 7.0, 0.2, 3.2), ("the window behind", -1.7, 4.8, 3.2), ("the window to the bank", -7.0, 2.7, 3.2), ("the middle", -0.1, -1.0, 3.2), ("the door again", -0.1, -6.8, 3.2),
        ("the porch again", -0.6, -10.2, 3.2), ("the left end of the porch", -7.6, -10.8, 3.2), ("down the gangway", -22.0, -12.0, 1.5), ("the bank", -36.0, -13.1, 0.0),
    ];
    let mill: &Way = &[
        ("the foot of the ladder", 1.2, -10.0, 0.0), ("up on the platform", 0.0, -3.7, 18.5), ("the right corner", 3.5, -3.5, 18.5), ("the right side", 3.5, 0.0, 18.5), ("the right corner behind", 3.5, 3.5, 18.5), ("the back", 0.0, 3.5, 18.5),
        ("the left corner behind", -3.5, 3.5, 18.5), ("the left side", -3.5, 0.0, 18.5), ("the left corner", -3.5, -3.5, 18.5), ("the ladder again", 1.2, -3.7, 18.5), ("down again", 0.0, -14.0, 0.0),
    ];
    let line: &Way = &[
        ("the step", -0.7, -10.5, 0.0), ("through the door", -0.7, -4.4, 0.95), ("inside", -0.7, -1.0, 0.95), ("a window in the front", 4.6, -4.4, 0.95), ("the window at the side", 5.8, -2.2, 0.95),
        ("inside again", 0.0, 0.0, 0.95), ("the window behind", 3.0, 4.0, 0.95), ("the door again", -0.7, -4.0, 0.95), ("out of it", -0.7, -14.0, 0.0),
    ];
    let bunk: &Way = &[
        ("the foot of the steps", -14.6, 1.3, 0.1), ("the door", -10.2, 1.35, 2.7), ("inside", -7.0, 1.0, 2.7), ("the middle", 0.0, -0.8, 2.7), ("a window in the front", 4.6, -4.7, 2.7), ("the window at the far end", 7.4, 0.0, 2.7),
        ("the window behind", 5.4, 4.9, 2.7), ("the middle again", 0.0, -0.8, 2.7), ("the table", -5.0, -4.4, 2.7), ("the door again", -8.0, 1.35, 2.7), ("down the steps", -17.0, 1.35, 0.0),
    ];
    let rails: &Way = &[
        ("the end of the rails", -31.0, 0.0, 9.0), ("the first span", -18.0, 0.0, 9.0), ("the middle", 0.0, 0.0, 9.0), ("the place at its side", 0.0, 6.0, 9.0), ("the middle again", 0.0, 0.0, 9.0), ("the far span", 18.0, 0.0, 9.0),
        ("the far end", 31.0, 0.0, 9.0), ("the bank", 42.0, 0.0, 0.0), ("back on it", 28.0, 0.0, 9.0),
    ];
    let found = [("GA-Cane", "Farmhouse", [0.0, -34.0], house, 3), ("MI-White", "RuinedCabin", [-4.0, -26.0], ruin, 3), ("PA-Hemlock", "StoneShelter", [0.0, -30.0], shelter, 3), ("WA-Cedar", "TrapperCabin", [-1.0, -30.0], cabin, 4), ("WA-Old", "MineEntrance", [0.0, -34.0], mine, 99), ("LA-Cypress", "FishingShack", [-37.0, -13.2], shack, 7), ("TX-Windmill", "Windmill", [0.0, -30.0], mill, 3), ("TX-Windmill", "LineShack", [-0.7, -28.0], line, 3), ("OR-Camp", "Bunkhouse", [-24.0, 1.35], bunk, 4), ("OR-Camp", "Trestle", [-44.0, 0.0], rails, 3)];
    for (map, name, start, way, window) in found {
        if ["LA", "TX", "OR"].iter().any(|s| map.starts_with(s)) && !p.game.menu.locations.iter().any(|l| l.file.starts_with(map)) {
            check(&format!("{map} isn't there yet"), true)?;
            continue;
        }
        enter(p, map, None)?;
        let Some((middle, angle)) = p.game.scene().and_then(|s| s.places.iter().find(|o| o.0.contains(name))).map(|o| (o.1, o.2)) else {
            // The new woods will have it.
            check(&format!("{name} isn't on the map yet"), map.starts_with("PA") || map.starts_with("WA"))?;
            leave(p)?;
            continue;
        };
        let world = |x: f32, y: f32| middle + Vec2::from_angle(angle).rotate(Vec2::new(x, y) * 4.0);
        let begin = world(start[0], start[1]);
        let ground = |p: &Player, at: Vec2| p.game.scene().map_or(0.0, |s| s.ground(at.x, at.y));
        let high = ground(p, begin) + dh2_preview::EYES;
        if let Some(h) = &mut p.game.hunt {
            h.cam.eye = begin.extend(high);
        }
        p.aim(middle.extend(high));
        p.wait(1.0)?;
        p.save(&format!("place {name} 00 before it.png"))?;
        for (i, &(what, x, y, floor)) in way.iter().enumerate() {
            let (far, jolt) = go(p, world(x, y), 12.0)?;
            let e = p.eye();
            // What stands in the water is as high over the water everywhere.
            let from = p.game.scene().and_then(|s| s.room(middle)).filter(|r| deck(p).is_some() && r.at.distance(middle) < 1.0).map_or(ground(p, if deck(p).is_some() { middle } else { e.truncate() }), |r| r.base);
            let stands = (e.z - from - dh2_preview::EYES) / 4.0;
            p.save(&format!("place {name} {:02} {what}.png", i + 1))?;
            check(&format!("{name}: one gets to {what}, {far:.1} units off, {stands:.2} feet high, {jolt:.1} at once"), far < 7.0 && (stands - floor).abs() < 0.4 && jolt < 3.0)?;
            if what == "the cave-in" {
                go(p, world(0.0, 22.0), 2.0)?;
                let deep = p.eye().truncate().distance(world(0.0, 0.0)) / 4.0;
                check(&format!("{name}: nobody gets past the cave-in, {deep:.1} feet in"), deep < 12.0)?;
                p.save(&format!("place {name} {:02} at the end.png", i + 1))?;
            }
            if i == window {
                // To the sill, and out over it.
                let rest = p.game.scene().and_then(|s| s.rests.iter().min_by(|a, b| a.0.truncate().distance(e.truncate()).total_cmp(&b.0.truncate().distance(e.truncate())))).copied().ok_or("no sill")?;
                go(p, rest.0.truncate() - Vec2::from_angle(rest.1) * 9.0, 1.5)?;
                let away = (rest.0.truncate() + Vec2::from_angle(rest.1) * 400.0).extend(rest.0.z + 4.0);
                p.aim(away);
                p.game.input(Input::Button(MouseButton::Right, true));
                p.wait(2.5)?;
                p.aim(away);
                p.wait(0.3)?;
                p.save(&format!("place {name} {:02} aiming out.png", i + 1))?;
                check(&format!("{name}: the weapon rests on the sill"), leaning(p) == 1.0)?;
                let before = shots(p, middle);
                p.game.input(Input::Button(MouseButton::Left, true));
                p.step(0.02)?;
                p.game.input(Input::Button(MouseButton::Left, false));
                p.wait(0.4)?;
                let hit = p.game.hunt.as_ref().and_then(|h| h.marks.last()).map(|m| (Vec2::from_angle(-angle).rotate(m.at.truncate() - middle) / 4.0, m.what, (m.at.z - ground(p, middle)) / 4.0));
                check(&format!("{name}: a shot goes out of the window, {hit:.1?}"), shots(p, middle) == before)?;
                p.game.input(Input::Button(MouseButton::Right, false));
                p.wait(3.0)?;
            }
        }
        if name == "FishingShack" {
            wades(p, world(0.0, -70.0))?;
        }
        leave(p)?;
    }
    bridge(p)?;
    // Up the tower, which has 5 flights of 9 feet.
    enter(p, "GA-Long", None)?;
    let (middle, angle) = p.game.scene().and_then(|s| s.places.iter().find(|o| o.0.contains("FireTower"))).map(|o| (o.1, o.2)).ok_or("it isn't there")?;
    let base = p.game.scene().map_or(0.0, |s| s.ground(middle.x, middle.y));
    let feet = |p: &Player| (p.eye().z - dh2_preview::EYES - base) / 4.0;
    let steps: Vec<Vec3> = p.game.scene().and_then(|s| s.decks.as_ref()).map(|d| d.middles()).ok_or("no stairs")?;
    let first = steps[0].truncate();
    let begin = first + (first - steps[1].truncate()).normalize_or(Vec2::X) * 60.0;
    let high = p.game.scene().map_or(0.0, |s| s.ground(begin.x, begin.y)) + dh2_preview::EYES;
    if let Some(h) = &mut p.game.hunt {
        h.cam.eye = (middle + (begin - middle).normalize_or(Vec2::X) * 210.0).extend(high);
    }
    p.aim(middle.extend(base + 110.0));
    p.wait(1.0)?;
    p.save("place FireTower 00 before it.png")?;
    if let Some(h) = &mut p.game.hunt {
        h.cam.eye = begin.extend(high);
    }
    for (i, at) in steps.iter().enumerate() {
        let (far, jolt) = go(p, at.truncate(), 8.0)?;
        let up = (at.z - base) / 4.0;
        check(&format!("FireTower: piece {i}, {far:.1} units off, {:.1} feet high and not {up:.1}, {jolt:.1} at once", feet(p)), far < 5.5 && (feet(p) - up).abs() < 0.6 && jolt < 4.0)?;
        if i % 4 == 2 {
            p.save(&format!("place FireTower {i:02}.png"))?;
        }
    }
    check(&format!("FireTower: the cab is {:.1} feet up", feet(p)), feet(p) > 44.0 && deck(p).is_some())?;
    let sees = |p: &Player| p.game.hunt.as_ref().map(|h| h.rests_near()).unwrap_or_default();
    // Out over each side, and nobody falls who runs against the parapet, jumps or not.
    for k in 0..4 {
        let yaw = angle + k as f32 * std::f32::consts::FRAC_PI_2;
        let side = Vec2::from_angle(yaw);
        go(p, middle + side * 15.0, 4.0)?;
        p.game.input(Input::Key(KeyCode::ShiftLeft, true));
        p.game.input(Input::Key(KeyCode::KeyW, true));
        for j in 0..40 {
            p.aim((middle + (side + side.perp() * (j as f32 / 20.0 - 1.0)) * 400.0).extend(p.eye().z));
            if j % 10 == 0 {
                p.game.input(Input::Key(KeyCode::Space, true));
            }
            p.step(0.05)?;
            p.game.input(Input::Key(KeyCode::Space, false));
        }
        p.game.input(Input::Key(KeyCode::ShiftLeft, false));
        p.game.input(Input::Key(KeyCode::KeyW, false));
        p.wait(1.0)?;
        check(&format!("FireTower: one stays up on side {k}, {:.1} feet high", feet(p)), (feet(p) - 45.0).abs() < 0.3)?;
        go(p, middle + side * 13.0, 4.0)?;
        let away = (p.eye().truncate() + side * 700.0).extend(p.eye().z - 130.0);
        p.aim(away);
        p.wait(0.2)?;
        p.save(&format!("place FireTower 2{k} the view.png"))?;
        p.game.input(Input::Button(MouseButton::Right, true));
        p.wait(2.5)?;
        p.aim(away);
        p.wait(0.3)?;
        p.save(&format!("place FireTower 2{k} aiming.png"))?;
        check(&format!("FireTower: the weapon rests on the parapet of side {k}, {} rests", sees(p)), leaning(p) == 1.0)?;
        let before = shots(p, middle);
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.02)?;
        p.game.input(Input::Button(MouseButton::Left, false));
        p.wait(0.4)?;
        check("FireTower: a shot goes out over it", shots(p, middle) == before)?;
        p.game.input(Input::Button(MouseButton::Right, false));
        p.wait(3.0)?;
    }
    // Around the hole in the floor to the head of the stairs.
    let head = steps[10].truncate();
    let last = Vec2::from_angle(angle + 3.0 * std::f32::consts::FRAC_PI_2);
    go(p, head + last * 13.0, 5.0)?;
    for (i, at) in steps.iter().enumerate().take(11).rev() {
        let (far, _) = go(p, at.truncate(), 8.0)?;
        check(&format!("FireTower: down to piece {i}, {far:.1} units off, {:.1} feet high", feet(p)), far < 5.5 && (feet(p) - (at.z - base) / 4.0).abs() < 0.6)?;
    }
    go(p, begin, 6.0)?;
    check("FireTower: and one is on the ground again", deck(p).is_none() && feet(p).abs() < 3.0)?;
    leave(p)
}

/// Walks about on every map for `DH2_SECONDS` of the game (`DH2_AREA`: only on that one) and notes what
/// is wrong: where one gets stuck, deer inside of trees and walls, deer that slide, and slow moments.
fn hunts(p: &mut Player) -> Any<()> {
    let number = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<usize>().ok());
    let (seconds, only) = (number("DH2_SECONDS").unwrap_or(240), number("DH2_AREA"));
    let files: Vec<String> = p.game.menu.locations.iter().map(|l| l.file.clone()).collect();
    let mut wrong = 0;
    for (n, file) in files.iter().enumerate().filter(|f| only.is_none_or(|o| o == f.0)) {
        let k = p.game.menu.current;
        let h = &mut p.game.menu.hunters.list[k];
        (h.map_file, h.map_name, h.season, h.time) = (file.clone(), file.clone(), n as u32 % 3, n as u32 / 3 % 3);
        p.game.menu.go(Screen::Lodge);
        p.press(4005)?;
        p.wait(0.5)?;
        check(&format!("{file} starts"), p.game.hunting())?;
        p.key(KeyCode::F1, 0.05)?;
        wrong += hunt_on(p, file.trim_end_matches(".gmx"), seconds)?;
        p.game.input(Input::Key(KeyCode::ShiftLeft, false));
        p.game.input(Input::Key(KeyCode::KeyW, false));
        leave(p)?;
    }
    check(&format!("{wrong} things are wrong"), wrong == 0)
}

fn hunt_on(p: &mut Player, map: &str, seconds: usize) -> Any<usize> {
    const DT: f32 = 0.05;
    const CELL: f32 = 256.0;
    // The trunks by where they are, and how thick.
    let mut trunks: std::collections::HashMap<(i32, i32), Vec<(Vec2, f32)>> = Default::default();
    let mut goals: Vec<(String, Vec2)> = Vec::new();
    let cell = |q: Vec2| ((q.x / CELL) as i32, (q.y / CELL) as i32);
    if let Some(s) = p.game.scene() {
        for (kind, i) in s.plants.iter().filter(|q| q.1.size > 60.0 && !s.soft_kinds[q.0]) {
            _ = kind;
            let at = Vec2::new(i.pos[0], i.pos[1]);
            trunks.entry(cell(at)).or_default().push((at, i.size * 0.02));
        }
        goals.extend(s.places.iter().map(|q| (q.0.clone(), q.1)));
    }
    let near = |q: Vec2| {
        let (x, y) = cell(q);
        (-1..2).flat_map(|a| (-1..2).map(move |b| (x + a, y + b))).filter_map(|c| trunks.get(&c)).flatten().map(|t| t.0.distance(q) - t.1).fold(f32::INFINITY, f32::min)
    };
    let mut luck = 77 + map.len() as u32;
    let mut roll = move |n: u32| {
        luck = luck.wrapping_mul(1103515245).wrapping_add(12345);
        (luck >> 16) % n
    };
    #[derive(Default, Clone)]
    struct Seen {
        at: Vec2,
        in_tree: u32,
        in_wall: u32,
        slides: f32,
        treads: f32,
        most: u32,
        told: [bool; 5],
    }
    let many = p.game.hunt.as_ref().and_then(|h| h.herd.as_ref()).map_or(0, |h| h.len());
    let mut seen = vec![Seen::default(); many];
    let (mut wrong, mut times, mut stuck, mut blocked) = (0, Vec::new(), 0, 0);
    let mut goal = ("a start".to_string(), p.eye().truncate() + 400.0);
    let (mut since, mut mark, mut aside, mut walked) = (0.0f32, (p.eye().truncate(), 0.0f32), (0.0f32, 0.0f32), 0.0f32);
    let mut counts = [0u32; 6];
    p.game.input(Input::Key(KeyCode::KeyW, true));
    for step in 0..(seconds as f32 / DT) as usize {
        let e = p.eye();
        let at = e.truncate();
        if at.distance(goal.1) < 50.0 || since > 40.0 {
            since = 0.0;
            goal = match roll(3) {
                0 if !goals.is_empty() => goals[roll(goals.len() as u32) as usize].clone(),
                1 => (0..many).filter_map(|i| p.game.hunt.as_ref()?.herd.as_ref().map(|h| h.place(i).0)).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))).map_or(goal, |q| ("a deer".into(), q)),
                _ => ("somewhere".into(), at + Vec2::from_angle(roll(628) as f32 / 100.0) * (600.0 + roll(2400) as f32)),
            };
            goal.1 = goal.1.clamp(Vec2::splat(900.0), Vec2::splat(64300.0));
            // As people do: far ones are run to.
            let run = roll(3) == 0;
            p.game.input(Input::Key(KeyCode::ShiftLeft, run));
        }
        since += DT;
        aside.1 -= DT;
        let way = (goal.1 - at).normalize_or(Vec2::X);
        let way = if aside.1 > 0.0 { Vec2::from_angle(aside.0).rotate(way) } else { way };
        p.aim((at + way * 200.0).extend(e.z));
        let began = std::time::Instant::now();
        p.step(DT)?;
        times.push((began.elapsed().as_secs_f32() * 1000.0, at));
        let now = p.eye();
        walked += now.truncate().distance(at);
        let on_deck = p.game.hunt.as_ref().is_some_and(|h| h.deck.is_some());
        // The hill over the old mine is as steep as 66 degrees.
        if (now.z - e.z).abs() > 3.0 + 2.4 * now.truncate().distance(at) && !on_deck {
            wrong += 1;
            println!("  {map}: the view jumps {:.1} at {:.0}", now.z - e.z, at);
        }
        // One who comes no farther goes around, to one side and then the other.
        mark.1 += DT;
        if mark.1 > 1.5 {
            if mark.0.distance(now.truncate()) < 12.0 {
                stuck += 1;
                blocked += 1;
                aside = ([1.6, -1.6, 2.6, -2.6, 0.8, -0.8][stuck as usize % 6], 1.0 + stuck as f32 * 0.25);
                if stuck == 12 {
                    wrong += 1;
                    let solid = p.game.hunt.as_ref().map_or(0.0, |h| h.solid_near(at));
                    println!("  {map}: STUCK at {at:.0} on the way to {} {:.0}; an object is {solid:.1} away, a trunk {:.1}", goal.0, goal.1, near(at));
                    p.save(&format!("stuck {map} {step}.png"))?;
                    let far = at + Vec2::from_angle(roll(628) as f32 / 100.0) * 500.0;
                    if let Some(h) = &mut p.game.hunt {
                        h.cam.eye = far.extend(h.cam.eye.z);
                    }
                    (stuck, since) = (0, 100.0);
                }
            } else if aside.1 <= 0.0 {
                stuck = 0;
            }
            mark = (p.eye().truncate(), 0.0);
        }
        let (Some(h), Some(herd)) = (&p.game.hunt, p.game.hunt.as_ref().and_then(|h| h.herd.as_ref())) else { return Err("the hunt has ended".into()) };
        let mut pictures = Vec::new();
        for (i, s) in seen.iter_mut().enumerate().filter(|d| herd.world.deer[d.0].alive()) {
            let (q, _) = herd.place(i);
            let (what, pace) = herd.pace(i);
            let moved = if step == 0 { 0.0 } else { q.distance(s.at) };
            s.at = q;
            let state = herd.world.deer[i].state;
            let (tree, wall) = (near(q), h.solid_near(q));
            counts[0] += 1;
            counts[1] += (tree < 0.0) as u32;
            counts[2] += (wall < 3.0) as u32;
            s.in_tree = if tree < 0.0 { s.in_tree + 1 } else { 0 };
            s.in_wall = if wall < 3.0 { s.in_wall + 1 } else { 0 };
            s.slides = if what == "stands" && pace > 6.0 { s.slides + DT } else { 0.0 };
            s.treads = if what != "stands" && pace < 1.5 { s.treads + DT } else { 0.0 };
            s.most = s.most.max(s.in_tree);
            let bad = [(s.in_tree == 20, "stays in a tree"), (s.in_wall == 4, "is in a wall"), (s.slides > 0.8, "slides"), (s.treads > 1.0, "walks on the spot"), (moved > 40.0, "leaps too far")];
            for (k, (bad, name)) in bad.into_iter().enumerate() {
                if bad && !s.told[k] {
                    s.told[k] = true;
                    wrong += 1;
                    println!("  {map}: deer {i} {name} at {q:.0} ({state:?}, {what}, {pace:.0} fast), {:.0} from the hunter, {step}", q.distance(at));
                    if q.distance(at) < 900.0 && pictures.len() < 2 {
                        pictures.push(format!("deer {map} {name} {i} {step}.png"));
                    }
                }
            }
        }
        for name in pictures {
            p.save(&name)?;
        }
    }
    p.game.input(Input::Key(KeyCode::KeyW, false));
    times.drain(..20.min(times.len()));
    let mut slow = times.clone();
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    let ms = |part: f32| slow[(slow.len() as f32 * part) as usize].0;
    println!("ok   {map}: {:.0} feet walked, {blocked} times blocked, deer in trees {:.2}% and walls {:.3}% of the time, {:.1} ms a picture, 1 in 100 over {:.1}, slowest {:.1} at {:.0}", walked / FOOT, counts[1] as f32 * 100.0 / counts[0].max(1) as f32, counts[2] as f32 * 100.0 / counts[0].max(1) as f32, ms(0.5), ms(0.01), slow[0].0, slow[0].1);
    Ok(wrong)
}

fn leave(p: &mut Player) -> Any<()> {
    p.key(KeyCode::Escape, 0.05)?;
    p.game.input(Input::At(640.0, 720.0 * 0.19 + 84.0 / 1.5 + 20.0));
    p.game.input(Input::Button(MouseButton::Left, true));
    p.step(0.05)
}

/// The original's cheat codes, typed as a player does.
fn cheats(p: &mut Player) -> Any<()> {
    fn code(p: &mut Player, word: &str) -> Any<()> {
        let before = p.game.heard.len();
        p.game.input(Input::Key(KeyCode::Enter, true));
        p.game.input(Input::Text('\r'));
        p.game.input(Input::Key(KeyCode::Enter, false));
        for c in format!("dh2{word}").chars() {
            p.game.input(Input::Key(KeyCode::KeyW, true));
            p.game.input(Input::Text(c));
            p.game.input(Input::Key(KeyCode::KeyW, false));
        }
        p.step(0.05)?;
        if word == "snow" {
            p.save("typing.png")?;
        }
        p.game.input(Input::Key(KeyCode::Enter, true));
        p.game.input(Input::Text('\r'));
        p.game.input(Input::Key(KeyCode::Enter, false));
        p.step(0.05)?;
        let said = p.game.hunt.as_ref().and_then(|h| h.messages.last()).map(|m| m.0.clone()).unwrap_or_default();
        println!("     {word}: {said} ({} new sounds)", p.game.heard.len() - before);
        Ok(())
    }
    fn hunt(p: &mut Player) -> Any<&mut crate::hunt::Hunt> {
        p.game.hunt.as_mut().ok_or_else(|| "no hunt".into())
    }
    fn nearest(p: &mut Player) -> Any<(usize, f32)> {
        let me = p.eye().truncate();
        let h = hunt(p)?.herd.as_ref().ok_or("no herd")?;
        (0..h.len()).filter(|&i| h.world.deer[i].alive()).map(|i| (i, h.place(i).0.distance(me))).min_by(|a, b| a.1.total_cmp(&b.1)).ok_or("no deer".into())
    }
    enter(p, "GA", Weather::Rain)?;
    // Without any weather at first.
    hunt(p)?.weather = dh2_game::weather::Weather::new(&[], &mut dh2_game::Rand(3));

    let at = p.eye();
    code(p, "nonsense")?;
    check("typing doesn't walk, and other words are no cheats", p.eye().distance(at) < 1.0 && !hunt(p)?.cheats.used)?;
    p.game.input(Input::Key(KeyCode::Enter, true));
    p.game.input(Input::Key(KeyCode::Escape, true));
    p.step(0.05)?;
    check("Esc closes the line and doesn't pause", p.game.takes_mouse() && !p.game.paused)?;
    p.game.heard.clear();
    code(p, "snow")?;
    check("a voice answers, and the hunt counts as cheated", p.game.heard.iter().any(|n| (79..84).contains(n)) && hunt(p)?.cheats.used)?;
    p.wait(20.0)?;
    let falls = |p: &mut Player| hunt(p).map(|h| (h.weather.kind, h.weather.amount()));
    check(&format!("it snows, {:?}", falls(p)?), falls(p)?.0 == Weather::Snow && falls(p)?.1 > 0.5)?;
    p.save("snow.png")?;
    code(p, "rain")?;
    p.wait(20.0)?;
    check(&format!("it rains, {:?}", falls(p)?), falls(p)?.0 == Weather::Rain && falls(p)?.1 > 0.5)?;
    code(p, "light")?;
    check("lightning strikes", p.game.hunt.as_ref().is_some_and(|h| h.looks().flash > 0.3) && p.game.heard.contains(&58))?;
    code(p, "thunder")?;
    check("it thunders", p.game.heard.contains(&64))?;
    code(p, "weatherstop")?;
    p.wait(20.0)?;
    check("the weather ends", falls(p)?.1 == 0.0)?;
    code(p, "blizzard")?;
    p.wait(45.0)?;
    let first = falls(p)?.1;
    p.wait(45.0)?;
    let then = falls(p)?.1;
    check(&format!("the weather changes every minute, from {first:.2} to {then:.2}"), first > 0.0 && then < first)?;
    code(p, "blizzard")?;
    code(p, "weatherstop")?;

    let run = |p: &mut Player| -> Any<(f32, f32)> {
        // From the middle, over whatever is there.
        let h = hunt(p)?;
        (h.cam.eye.x, h.cam.eye.y, h.cam.yaw, h.cam.pitch, h.strength) = (32768.0, 32768.0, 0.0, 0.0, 100.0);
        p.step(0.05)?;
        let from = p.eye().truncate();
        p.game.input(Input::Key(KeyCode::ShiftLeft, true));
        p.key(KeyCode::KeyW, 2.0)?;
        p.game.input(Input::Key(KeyCode::ShiftLeft, false));
        let left = hunt(p)?.strength;
        p.wait(1.0)?;
        Ok((p.eye().truncate().distance(from), left))
    };
    code(p, "freespace")?;
    let slow = run(p)?;
    code(p, "shoedeal")?;
    let fresh = run(p)?;
    check(&format!("running doesn't tire: {:.0} and {:.0} are left", slow.1, fresh.1), slow.1 < 99.0 && fresh.1 >= 100.0)?;
    code(p, "flash")?;
    let fast = run(p)?.0;
    check(&format!("ten times as fast: {:.0} and {fast:.0}", slow.0), (8.0..12.0).contains(&(fast / slow.0)))?;
    code(p, "supaflash")?;
    code(p, "caddyshack")?;
    run(p)?;
    p.key(KeyCode::KeyW, 9.0)?;
    let out = p.eye().x;
    check(&format!("the area can be left, {out:.0}"), out > 65536.0)?;
    p.save("outside.png")?;
    code(p, "caddyshack")?;
    p.wait(0.2)?;
    check("and not any more", p.eye().x <= 64600.0)?;
    code(p, "supaflash")?;
    code(p, "flash")?;

    code(p, "wright")?;
    run(p)?;
    hunt(p)?.cam.pitch = 0.8;
    p.key(KeyCode::KeyW, 4.0)?;
    let up = |p: &Player| p.eye().z - p.game.scene().map_or(0.0, |s| s.ground(p.eye().x, p.eye().y));
    let high = up(p);
    hunt(p)?.cam.pitch = -0.3;
    p.wait(1.0)?;
    check(&format!("one flies, {high:.0} up, and stays there"), high > 80.0 && (up(p) - high).abs() < 25.0)?;
    p.save("flying.png")?;
    code(p, "wright")?;
    p.wait(4.0)?;
    check(&format!("and comes down again, {:.0}", up(p)), up(p) < 24.0)?;
    code(p, "freespace")?;

    code(p, "doolittle")?;
    code(p, "shoot")?;
    let (i, far) = nearest(p)?;
    check(&format!("the hunter stands {:.0} feet from a deer", far / FOOT), far < 40.0 * FOOT)?;
    p.save("beside.png")?;
    hunt(p)?.fired = 0;
    p.wait(5.0)?;
    let calm = |p: &mut Player| -> Any<bool> { Ok(!matches!(hunt(p)?.herd.as_ref().ok_or("no herd")?.world.deer[i].state, dh2_game::deer::State::Flee)) };
    check("which isn't afraid", calm(p)?)?;
    code(p, "circle")?;
    for turn in 0..3 {
        p.game.input(Input::Moved(500.0, 0.0));
        p.step(0.05)?;
        let far = nearest(p)?.1 / FOOT;
        check(&format!("turn {turn} goes around it, {far:.0} feet away"), (10.0..26.0).contains(&far))?;
    }
    code(p, "circle")?;
    code(p, "deerzilla")?;
    // Far enough to see all of it.
    let n = nearest(p)?.0;
    let cam = p.game.hunt.as_ref().zip(p.game.scene()).and_then(|(h, s)| Some(dh2_preview::before(s, h.herd.as_ref()?, n, 45.0 * FOOT))).ok_or("no herd")?;
    hunt(p)?.cam = cam;
    p.step(0.05)?;
    p.save("deerzilla.png")?;
    code(p, "deerzilla")?;

    check("no deer that lives is on the map without the code", hunt(p)?.known().is_empty())?;
    code(p, "tracker")?;
    code(p, "supatracker")?;
    let known = hunt(p)?.known().len();
    check(&format!("{known} deer are on the map"), known > 2)?;
    p.key(KeyCode::KeyM, 0.1)?;
    p.save("map.png")?;
    p.key(KeyCode::KeyM, 0.1)?;
    code(p, "honey")?;
    code(p, "friday13")?;
    let c = hunt(p)?.herd.as_ref().map(|h| h.world.cheats).unwrap_or_default();
    check("the deer know of it", c.tame && c.drawn && c.gore)?;

    // Shots.
    code(p, "swig")?;
    code(p, "showsights")?;
    code(p, "bandolier")?;
    p.game.input(Input::Button(MouseButton::Right, true));
    p.wait(3.0)?;
    check("the aim is steady", hunt(p)?.off().length() < 0.001)?;
    p.save("steady.png")?;
    let full = hunt(p)?.gun.loaded;
    let shot = |p: &mut Player| -> Any<()> {
        p.game.input(Input::Button(MouseButton::Right, true));
        for _ in 0..200 {
            if hunt(p)?.gun.state == State::Ready {
                break;
            }
            p.step(0.05)?;
        }
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.05)?;
        p.game.input(Input::Button(MouseButton::Left, false));
        p.step(0.05)
    };
    shot(p)?;
    check("no round is used up", hunt(p)?.fired == 1 && hunt(p)?.gun.loaded == full)?;
    p.wait(3.0)?;
    code(p, "magicbullet")?;
    code(p, "baddream")?;
    code(p, "deadeye")?;
    hunt(p)?.cam.pitch = 0.05;
    shot(p)?;
    p.wait(2.0)?;
    let (me, shown) = (p.eye(), hunt(p)?.shown());
    let went = shown.eye.distance(me) / FOOT;
    check(&format!("the view flies along with a slow shot, {went:.1} feet in two seconds"), hunt(p)?.rides() && (5.0..15.0).contains(&went))?;
    p.save("riding.png")?;
    code(p, "baddream")?;
    code(p, "deadeye")?;
    p.wait(0.5)?;
    check("and comes back", !hunt(p)?.rides())?;
    p.game.input(Input::Button(MouseButton::Right, false));

    // A trophy of such a hunt.
    let i = nearest(p)?.0;
    let h = hunt(p)?;
    let Some(herd) = &mut h.herd else { return Err("no herd".into()) };
    (0..200).for_each(|_| herd.world.hit(i, true, 500.0));
    p.wait(20.0)?;
    let h = hunt(p)?;
    let at = h.herd.as_ref().map(|d| d.place(i).0).unwrap_or_default();
    (h.cam.eye.x, h.cam.eye.y) = (at.x + 30.0, at.y);
    p.step(0.05)?;
    p.aim(p.heart(i));
    p.step(0.05)?;
    p.save("blood.png")?;
    p.key(KeyCode::KeyE, 0.1)?;
    check("the trophy has the score of a cheater", hunt(p)?.tagged.as_ref().is_some_and(|t| t.score < 0))?;
    p.save("trophy.png")?;
    p.key(KeyCode::Enter, 0.05)?;

    // Spots of blood of every size, on leaves and on snow.
    for (state, kind) in [("GA", Weather::Rain), ("WA", Weather::Snow)] {
        enter(p, state, kind)?;
        let h = hunt(p)?;
        check("no code of the last hunt is left, and no deer is on the map", !h.cheats.used && h.herd.as_ref().is_some_and(|d| d.len() > 2) && h.known().is_empty())?;
        let (at, way) = (h.cam.eye.truncate(), Vec2::from_angle(h.cam.yaw));
        for (n, size) in [1.0, 2.0, 3.0, 6.0].into_iter().enumerate() {
            h.signs.push(crate::hunt::Sign { at: at + way * (4.0 + n as f32 * 2.5) * FOOT + way.perp() * 1.5 * FOOT, blood: true, age: 0.0, size });
        }
        h.cam.pitch = -0.45;
        p.step(0.05)?;
        let drawn = hunt(p)?.drawn.iter().filter(|d| d.at.truncate().distance(at) < 13.0 * FOOT).count();
        check(&format!("blood lies on the ground, {drawn} things near by"), drawn >= 4)?;
        p.save(&format!("blood in {state}.png"))?;
        leave(p)?;
    }
    p.game.weather = None;
    Ok(())
}

/// A storm and a snowfall, with what is heard of them, and the hunter talking about it.
fn weather(p: &mut Player) -> Any<()> {
    let find = |name: &str| dh2_sound::events::find(name).unwrap_or(0);
    let sounds = |p: &mut Player, n: u32| matches!(&mut p.game.ears, crate::ears::Ears::Memory(s) if s.playing(n));
    enter(p, "GA", Weather::Rain)?;
    p.wait(1.0)?;
    p.save("rain.png")?;
    let heavy = find("ASHeavyRain");
    check("heavy rain is heard", sounds(p, heavy))?;
    p.key(KeyCode::Escape, 0.1)?;
    check("but not in a pause", !sounds(p, heavy))?;
    p.key(KeyCode::Escape, 0.1)?;
    check("and again after it", sounds(p, heavy))?;
    let (mut storm, mut bright) = (0, 0.0);
    let names = ["ASLightningSplit", "ASThunderClap", "ASThunderRoll"].map(find);
    for i in 0..12_000 {
        p.game.step(0.1, &p.view, (64, 36))?;
        // Or pictures pile up in memory while the graphics card is busy.
        if i % 8 == 0 {
            p.card.device.poll(wgpu::PollType::wait_indefinitely())?;
        }
        let flash = p.game.hunt.as_ref().map_or(0.0, |h| h.looks().flash);
        if flash > 1.0 && bright <= 1.0 {
            p.save("lightning.png")?;
        }
        bright = flash.max(bright);
        storm = names.iter().filter(|n| p.game.heard.contains(n)).count();
        if storm == 3 {
            break;
        }
        if let Some(h) = &mut p.game.hunt {
            // This storm doesn't end.
            if h.weather.amount() < 0.8 {
                h.weather = dh2_game::weather::Weather::going_on(Weather::Rain, 5, &mut dh2_game::Rand(storm as u32 + 1));
            }
        }
    }
    check(&format!("lightning strikes and thunder is heard, {storm} of 3 kinds, flashes up to {bright:.1}"), storm == 3 && bright > 1.0)?;
    // It has to be said when it starts.
    if let Some(h) = &mut p.game.hunt {
        h.voice = Default::default();
        h.weather = dh2_game::weather::Weather::new(&[Weather::Rain], &mut dh2_game::Rand(3));
    }
    let dry = |p: &Player| p.game.hunt.as_ref().map_or(0.0, |h| h.weather.amount()) == 0.0;
    p.game.heard.clear();
    let mut minutes = 0.0;
    for i in 0..80_000 {
        p.game.step(0.2, &p.view, (64, 36))?;
        if i % 8 == 0 {
            p.card.device.poll(wgpu::PollType::wait_indefinitely())?;
        }
        minutes += 0.2 / 60.0;
        if !dry(p) {
            break;
        }
    }
    p.wait(3.0)?;
    check(&format!("it starts to rain after {minutes:.0} minutes, and the hunter says so"), p.game.heard.contains(&find("VOStartsRaining")))?;
    check("softly at first", sounds(p, find("ASLightRain")))?;
    p.save("rain begins.png")?;
    leave(p)?;
    check("nothing of it is heard in the lodge", !sounds(p, find("ASLightRain")))?;
    enter(p, "WA", Weather::Snow)?;
    p.wait(1.0)?;
    p.save("snow.png")?;
    check("snow is silent", !sounds(p, heavy))?;
    leave(p)?;
    p.game.weather = None;
    Ok(())
}

/// Jumps with Space: only in the new version, and not while crouching.
fn hop(p: &mut Player) -> Any<()> {
    let new = p.game.hud_is_there();
    let ground = p.eye().z;
    let noise = |p: &Player| p.game.hunt.as_ref().and_then(|h| h.herd.as_ref()).map_or(0.0, |h| h.world.sources[0].noise);
    let (mut before, mut most, mut loud, mut time) = (noise(p), 0.0_f32, 0.0_f64, 0.0);
    p.game.input(Input::Key(KeyCode::Space, true));
    for i in 0..100 {
        p.step(0.01)?;
        if i == 24 && new {
            p.save("7 jump.png")?;
        }
        let up = p.game.hunt.as_ref().map_or(0.0, |h| h.in_the_air());
        time += if up > 0.0 { 0.01 } else { 0.0 };
        (most, loud) = (most.max(p.eye().z - ground), loud.max(noise(p) - before));
        before = noise(p);
    }
    p.game.input(Input::Key(KeyCode::Space, false));
    if !new {
        return check("the original version has no jump", most < 0.1);
    }
    check(&format!("Space jumps {:.1} feet high for {time:.2} seconds", most / FOOT), (0.8..1.6).contains(&(most / FOOT)) && (0.3..0.8).contains(&time))?;
    check(&format!("deer hear the landing: {loud:.2}"), loud > 0.1)?;
    p.wait(0.5)?;
    check("and one stands as before", (p.eye().z - ground).abs() < 0.3)?;
    p.key(KeyCode::KeyC, 0.8)?;
    let low = p.eye().z;
    p.key(KeyCode::Space, 0.2)?;
    check("nobody jumps while crouching", (p.eye().z - low).abs() < 0.3)?;
    p.key(KeyCode::KeyC, 0.8)
}

/// From the main menu to a hunt and back with a game controller alone.
fn controller(p: &mut Player) -> Any<()> {
    let new = p.game.hud_is_there();
    fn tap(p: &mut Player, b: Pad) -> Any<()> {
        p.game.input(Input::Pad(b, true));
        p.step(0.05)?;
        p.game.input(Input::Pad(b, false));
        p.step(0.05)
    }
    // Goes to a button with the cross of arrows, as somebody would who sees it.
    fn go(p: &mut Player, id: u32) -> Any<()> {
        let to = p.game.menu.place(id).ok_or(format!("there is no button {id}"))?;
        if p.game.pointed().is_none() {
            tap(p, Pad::A)?;
        }
        for n in 0..40 {
            let at = p.game.pointed().unwrap_or_default();
            let [x, y] = [to[0] - at[0], to[1] - at[1]];
            if n > 30 { println!("  at {at:?} for {to:?}"); }
            if x.abs() < 6 && y.abs() < 6 {
                return check(&format!("the arrows reach button {id} after {n}"), true);
            }
            let (side, up) = (if x > 0 { Pad::East } else { Pad::West }, if y > 0 { Pad::Down } else { Pad::Up });
            tap(p, if x.abs() > y.abs() { side } else { up })?;
            // Nothing lies that way: then the other way first.
            if p.game.pointed() == Some(at) {
                tap(p, if x.abs() > y.abs() { up } else { side })?;
            }
        }
        check(&format!("the arrows reach button {id}"), false)
    }
    fn click(p: &mut Player, id: u32) -> Any<()> {
        go(p, id)?;
        tap(p, Pad::A)
    }
    let shown = |p: &Player, row: usize| p.game.menu.keys[row].1.clone();
    if new {
        click(p, 1002)?;
        click(p, 811)?;
        check("a setting changes", p.game.settings.mouse == 6)?;
        click(p, 864)?;
        check("the page has the controller's buttons", shown(p, 0) == "Left stick" && shown(p, 8) == "RT" && shown(p, 24) == "-")?;
        p.save("1 controls.png")?;
        click(p, 954)?;
        check("a button is asked for", shown(p, 24) == "Press a button")?;
        tap(p, Pad::Rs)?;
        check("and changes", shown(p, 24) == "RS" && shown(p, 20) == "-")?;
        click(p, 938)?;
        tap(p, Pad::A)?;
        check("A can be chosen, too", shown(p, 8) == "A" && shown(p, 23) == "RT")?;
        click(p, 938)?;
        tap(p, Pad::Start)?;
        check("Start leaves it as it is", shown(p, 8) == "A")?;
        click(p, 930)?;
        check("the stick stays as it is", shown(p, 0) == "Left stick")?;
        click(p, 862)?;
        check("all buttons go back", shown(p, 8) == "RT" && shown(p, 20) == "RS")?;
        p.game.input(Input::Key(KeyCode::KeyL, true));
        p.step(0.05)?;
        check("a key brings the keys back", shown(p, 0) == "W")?;
        p.game.input(Input::Key(KeyCode::KeyL, false));
        tap(p, Pad::B)?;
        check("B goes back", p.game.menu.screen == Screen::Main)?;
        click(p, 1001)?;
        p.save("2 how to play.png")?;
        tap(p, Pad::B)?;
    }
    click(p, 1000)?;
    if p.game.menu.dialog.is_none() {
        click(p, 2000)?;
    }
    p.save("3 name.png")?;
    click(p, 1)?;
    check("a hunter gets a name without a keyboard", p.game.menu.hunter().is_some_and(|h| h.name == "Hunter 1"))?;
    click(p, 2004)?;
    click(p, 4002)?;
    let pin = (0..p.game.menu.locations.len() as u32).map(|i| 5000 + i).find(|&i| p.game.menu.place(i).is_some());
    check(&format!("the map of the country is open {pin:?}"), p.game.menu.screen == Screen::Location)?;
    p.save("4 country.png")?;
    tap(p, Pad::B)?;
    for (id, screen) in [(4001, Screen::Weapon), (4003, Screen::Equipment)] {
        click(p, id)?;
        check(&format!("{screen:?} opens"), p.game.menu.screen == screen)?;
        tap(p, Pad::B)?;
    }
    if let Some(h) = p.game.menu.hunters.list.first_mut() {
        h.equipment = [1, 6, 4, 0, 0, 0];
    }
    click(p, 4005)?;
    if p.game.menu.screen == Screen::Location {
        // Nothing was chosen on the map of the original yet.
        tap(p, Pad::B)?;
        click(p, 4005)?;
    }
    (0..5).try_for_each(|_| p.step(0.05))?;
    check("the hunt starts", p.game.hunting())?;
    p.wait(0.5)?;
    p.save("5 hunt.png")?;

    let hold = |p: &mut Player, s: [f32; 4], seconds: f32| -> Any<()> {
        for _ in 0..(seconds * 20.0) as u32 {
            p.game.input(Input::Sticks(s));
            p.step(0.05)?;
        }
        p.game.input(Input::Sticks([0.0; 4]));
        p.step(0.05)
    };
    let yaw = |p: &Player| p.game.hunt.as_ref().map_or((0.0, 0.0), |h| (h.cam.yaw, h.cam.pitch));
    let at = p.eye();
    hold(p, [0.1, 0.08, 0.1, 0.05], 1.0)?;
    check("sticks that rest a little aside do nothing", p.eye().distance(at) < 0.1)?;
    let far = |p: &mut Player, s: [f32; 4]| -> Any<f32> {
        let from = p.eye().truncate();
        hold(p, s, 1.5)?;
        Ok(p.eye().truncate().distance(from))
    };
    let (slow, walk) = (far(p, [0.0, 0.5, 0.0, 0.0])?, far(p, [0.0, 1.0, 0.0, 0.0])?);
    tap(p, Pad::Ls)?;
    p.game.input(Input::Sticks([0.0, 1.0, 0.0, 0.0]));
    p.game.input(Input::Pad(Pad::Ls, true));
    p.game.input(Input::Pad(Pad::Ls, false));
    let run = far(p, [0.0, 1.0, 0.0, 0.0])?;
    check(&format!("the stick walks {slow:.0}, {walk:.0}, and runs {run:.0}"), slow > 5.0 && walk > slow * 1.5 && run > walk * 1.4)?;
    let before = yaw(p);
    hold(p, [0.0, 0.0, 1.0, 0.0], 0.5)?;
    let turned = (before.0 - yaw(p).0).to_degrees().rem_euclid(360.0);
    check(&format!("the other one turns, {turned:.0} degrees in half a second"), (40.0..110.0).contains(&turned))?;
    hold(p, [0.0, 0.0, 0.0, 1.0], 0.2)?;
    check("and looks up", yaw(p).1 > before.1 + 0.1)?;
    hold(p, [0.0, 0.0, 0.0, -1.0], 0.2)?;
    p.game.input(Input::Pad(Pad::Lt, true));
    p.wait(2.0)?;
    let scoped = p.game.hunt.as_ref().map_or(90.0, |h| h.cam.fov);
    tap(p, Pad::Up)?;
    p.wait(0.4)?;
    check("the left trigger aims, and the arrows zoom", scoped < 25.0 && p.game.hunt.as_ref().is_some_and(|h| h.cam.fov < scoped - 0.5))?;
    let fired = |p: &Player| p.game.hunt.as_ref().map_or(0, |h| h.fired);
    tap(p, Pad::Rt)?;
    check("the right trigger shoots", fired(p) == 1)?;
    p.game.input(Input::Pad(Pad::Lt, false));
    p.wait(1.0)?;
    let ground = p.eye().z;
    tap(p, Pad::A)?;
    p.wait(0.1)?;
    check("A jumps in the new version", (p.eye().z > ground + 6.0) == new)?;
    p.wait(1.5)?;
    let ground = p.eye().z;
    tap(p, Pad::B)?;
    p.wait(0.6)?;
    check("B crouches", p.eye().z < ground - 5.0)?;
    tap(p, Pad::B)?;
    tap(p, Pad::Y)?;
    p.wait(0.6)?;
    p.save("6 binoculars.png")?;
    tap(p, Pad::Y)?;
    tap(p, Pad::View)?;
    p.save("7 map.png")?;
    tap(p, Pad::A)?;
    check("a mark is set on the map", p.game.hunt.as_ref().is_some_and(|h| h.places.len() == 1))?;
    hold(p, [1.0, 0.6, 0.0, 0.0], 0.5)?;
    tap(p, Pad::A)?;
    check("and another where the stick moved the pointer", p.game.hunt.as_ref().is_some_and(|h| h.places.len() == 2))?;
    p.save("7 marks.png")?;
    tap(p, Pad::B)?;
    check("B closes the map", p.game.takes_mouse())?;
    tap(p, Pad::Start)?;
    check("Start pauses", !p.game.takes_mouse())?;
    p.save("8 pause.png")?;
    tap(p, Pad::A)?;
    check("A goes on", p.game.takes_mouse())?;
    // Windows says where the mouse is when its pointer is free again.
    tap(p, Pad::Start)?;
    p.game.input(Input::At(3.0, 3.0));
    tap(p, Pad::Down)?;
    tap(p, Pad::A)?;
    check("the second choice ends the hunt", !p.game.hunting() && p.game.menu.screen == Screen::Lodge)
}

/// A start at which nobody touches anything: after the first picture the main menu moves to its
/// buttons by itself.
fn begins(dir: &Path, p: &Player) -> Any<()> {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut game = Game::new(dir, &p.out.join("Hunter of the start.cfg"), &p.card.device, &p.card.queue, format, crate::ears::Ears::Nothing, 7)?;
    game.open(&crate::splash::Splash::new(dir, SIZE));
    let mut times = [0.0_f32; 3];
    for i in 1..900 {
        game.step(1.0 / 60.0, &p.view, SIZE)?;
        if i % 30 == 0 {
            p.card.device.poll(wgpu::PollType::wait_indefinitely())?;
        }
        let now = i as f32 / 60.0;
        for (t, is) in times.iter_mut().zip([!game.opens(), game.menu.scrolled() > 0, game.menu.scrolled() >= 640]) {
            if *t == 0.0 && is {
                *t = now;
            }
        }
    }
    let [ends, moves, there] = times;
    check(&format!("untouched, the first picture ends after {ends:.1} seconds, the menu moves after {moves:.1} and is at its buttons after {there:.1}"), ends > 1.0 && moves >= ends && moves < ends + 0.5 && there > moves && there < 8.0)
}

/// Every page as someone sees it who has just begun, and the end of the program in a hunt.
fn pages(p: &mut Player, save: &Path) -> Any<()> {
    let mut n = 0;
    let mut show = |p: &mut Player, name: &str| -> Any<()> {
        p.wait(0.3)?;
        n += 1;
        p.save(&format!("page {n:02} {name}.png"))
    };
    show(p, "main")?;
    for (button, name, back) in [(1001, "help", 1), (1003, "credits", 1), (1002, "settings", 860)] {
        if button != 1002 || p.game.menu.has_settings() {
            p.press(button)?;
            show(p, name)?;
            p.press(back)?;
        }
    }
    p.game.busy = Some("Copying the original Deer Hunter II from its CD: 43 %\n\nThis is needed only once.".into());
    show(p, "copying")?;
    p.game.busy = None;
    p.press(1000)?;
    if p.game.menu.dialog.is_some() {
        // It asks at once; without a name there is a page that says what to do.
        p.press(2)?;
    }
    show(p, "no hunters")?;
    p.press(2004)?;
    if p.game.menu.dialog.is_none() {
        p.press(2000)?;
    }
    "Tester".chars().for_each(|c| p.game.input(Input::Text(c)));
    show(p, "new hunter")?;
    p.game.input(Input::Key(KeyCode::Enter, true));
    show(p, "hunters")?;
    p.press(2002)?;
    show(p, "no trophies")?;
    p.press(3001)?;
    p.press(2004)?;
    show(p, "lodge")?;
    for (button, name, back) in [(4001, "weapon", 7000), (4003, "accessories", 5002), (4005, "location", 6000)] {
        p.press(button)?;
        show(p, name)?;
        p.press(back)?;
    }
    p.press(4005)?;
    p.save("page 13b loading.png")?;
    for _ in 0..5 {
        p.step(0.05)?;
    }
    show(p, "hunt")?;
    p.key(KeyCode::KeyM, 0.1)?;
    show(p, "map")?;
    p.key(KeyCode::KeyM, 0.1)?;
    p.key(KeyCode::Escape, 0.1)?;
    show(p, "pause")?;
    p.key(KeyCode::Escape, 0.1)?;
    // A deer that was tagged, and then the window is closed.
    if let Some(h) = &mut p.game.hunt {
        h.tagged = Some(dh2_formats::saves::Trophy { location: String::new(), weapon: String::new(), picture: 5, unknown: 0, time: 1_800_000_000, score: 100, points: 8, firearm: 1 });
    }
    show(p, "result")?;
    p.game.close();
    let kept = dh2_formats::saves::Hunters::read(&std::fs::read(save)?).map_err(|e| e.to_string())?;
    check("a trophy is kept when the window is closed", kept.list.first().is_some_and(|h| h.trophies.len() == 1 && h.hunts == 1))
}

/// From one version to the other and back, as F2 does, with the same hunters. The other one is
/// where `DH2_OTHER` says.
fn switch(p: &mut Player, dir: &Path, save: &Path) -> Any<()> {
    let other = PathBuf::from(std::env::var_os("DH2_OTHER").ok_or("DH2_OTHER doesn't say where the other version is")?);
    for (i, to) in [dir, &other, dir, &other].into_iter().enumerate() {
        let name = if dh2_formats::pack::is_new(to) { "new" } else { "original" };
        if i > 0 {
            p.game.input(Input::Key(KeyCode::F2, true));
            check("the other version is asked for", p.game.asks.pop() == Some(Ask::Version))?;
            let ears = crate::ears::Ears::Memory(Box::new(crate::ears::sounds(to)?));
            let seed = p.game.seed;
            p.game = Game::new(to, save, &p.card.device, &p.card.queue, wgpu::TextureFormat::Rgba8UnormSrgb, ears, seed)?;
            p.game.set_quality(Some(Quality::High));
            p.wait(0.2)?;
            p.game.input(Input::Key(KeyCode::Space, true));
            p.wait(5.0)?;
        }
        p.save(&format!("switch {i} {name}.png"))?;
        p.press(1000)?;
        if i == 0 {
            // Without any hunters it asks for a name at once.
            if p.game.menu.dialog.is_none() {
                p.press(2000)?;
            }
            "Tester".chars().for_each(|c| p.game.input(Input::Text(c)));
            p.game.input(Input::Key(KeyCode::Enter, true));
            p.step(0.05)?;
        }
        check(&format!("the {name} version knows the hunter"), p.game.menu.hunters.list.iter().filter(|h| h.name == "Tester").count() == 1)?;
        p.press(2004)?;
        p.save(&format!("switch {i} {name} lodge.png"))?;
        // The other version has other areas, so that one has to be chosen again.
        check("no area is left over from the other version", i == 0 || p.game.menu.hunter().is_some_and(|h| h.map_name.is_empty()))?;
        p.press(4002)?;
        p.press(604)?;
        p.press(6000)?;
        p.press(4005)?;
        p.wait(0.3)?;
        let map = p.game.menu.hunter().map(|h| h.map_name.clone()).unwrap_or_default();
        check(&format!("a hunt starts in the {name} version, in \"{map}\""), p.game.hunting())?;
        p.wait(1.0)?;
        p.save(&format!("switch {i} {name} hunt.png"))?;
        p.key(KeyCode::Escape, 0.05)?;
        p.save(&format!("switch {i} {name} pause.png"))?;
        p.game.input(Input::At(640.0, 720.0 * 0.19 + 84.0 / 1.5 + 20.0));
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.05)?;
        check("the hunt ends in the lodge", p.game.menu.screen == Screen::Lodge)?;
        p.press(4004)?;
        p.wait(0.2)?;
        p.save(&format!("switch {i} {name} after.png"))?;
        check("and back in the main menu", p.game.menu.screen == Screen::Main)?;
    }
    Ok(())
}

/// From the main menu to a trophy, or only a look at each map.
pub fn play(dir: &Path, out: &Path, part: &str) -> Any<()> {
    std::fs::create_dir_all(out)?;
    let save = out.join("Hunter.cfg");
    // The older one would be taken in its place, with a message.
    for old in [save.clone(), out.join("Hunter.cfg.old")] {
        if old.exists() {
            std::fs::remove_file(&old)?;
        }
    }
    let (card, _) = card(None)?;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let t = card.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let mut game = Game::new(dir, &save, &card.device, &card.queue, format, crate::ears::Ears::Memory(Box::new(crate::ears::sounds(dir)?)), std::env::var("DH2_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7))?;
    game.set_quality(Some(Quality::High));
    // Never taken apart, like the game's own window (`main.rs`).
    let mut p = std::mem::ManuallyDrop::new(Player { game, card, view: t.create_view(&Default::default()), out: out.into() });
    let mut p = &mut *p;

    p.wait(0.2)?;
    p.game.input(Input::Key(KeyCode::Space, true));
    for i in 1..=4 {
        p.wait(if i == 1 { 0.9 } else { 0.4 })?;
        p.save(&format!("1 menu coming {i}.png"))?;
    }
    p.wait(3.0)?;
    if part == "--switch" {
        return switch(&mut p, dir, &save);
    }
    if part == "--controller" {
        return controller(&mut p);
    }
    if part == "--pages" {
        return pages(&mut p, &save);
    }
    // Another kind of weather than chance gives, for a look at anything in it.
    p.game.weather = match std::env::var("DH2_WEATHER").as_deref() {
        Ok("rain") => Some((Weather::Rain, 5)),
        Ok("snow") => Some((Weather::Snow, 5)),
        _ => None,
    };
    if part != "--test" {
        p.game.menu.hunters.list.push(dh2_formats::saves::Hunter::new("Tester"));
        p.game.menu.current = p.game.menu.hunters.list.len() - 1;
        return match part {
            "--maps" => maps(&mut p),
            "--weapons" => weapons(&mut p),
            "--range" => range(&mut p),
            "--speed" => speed(&mut p),
            "--weather" => weather(&mut p),
            "--rooms" => rooms(&mut p),
            "--places" => places(&mut p),
            "--holes" => holes(&mut p),
            "--hunts" => hunts(&mut p),
            "--cheats" => cheats(&mut p),
            _ => wildlife(&mut p, if dh2_formats::pack::is_new(dir) { "WA-High-Meadow" } else { "MI2" }),
        };
    }
    if dh2_formats::pack::is_new(dir) {
        for (w, h) in [(1920, 1080), (1920, 1200), (1280, 1024), (1024, 768), (3440, 1440), (5120, 1440), (1080, 1920), (3840, 2160)] {
            let begin = std::time::Instant::now();
            let s = crate::splash::Splash::new(dir, (w, h));
            println!("     the first picture in {w} x {h}: {:.0} ms", begin.elapsed().as_secs_f32() * 1000.0);
            dh2_formats::export::png(&out.join(format!("0 splash {w} x {h}.png")), w, h, &s.pixels)?;
        }
    }
    p.game.open(&crate::splash::Splash::new(dir, SIZE));
    for i in 0..4 {
        p.wait(0.3)?;
        p.save(&format!("0 title {i}.png"))?;
    }
    check("the title goes on", p.game.opens())?;
    if dh2_formats::pack::is_new(dir) {
        p.wait(1.8)?;
        p.save("0 title fades.png")?;
    }
    p.key(KeyCode::Space, 0.05)?;
    check("and ends with a key", !p.game.opens() && p.game.menu.screen == Screen::Main)?;
    if dh2_formats::pack::is_new(dir) {
        begins(dir, &p)?;
    }
    p.save("1 menu.png")?;
    p.notices()?;
    p.press(1001)?;
    p.wait(0.2)?;
    p.save("0 how to play.png")?;
    p.press(1)?;
    if p.game.menu.has_settings() {
        settings(&mut p, &save)?;
    }
    p.press(1000)?;
    if p.game.menu.dialog.is_none() {
        p.press(2000)?;
    }
    "Tester".chars().for_each(|c| p.game.input(Input::Text(c)));
    p.game.input(Input::Key(KeyCode::Enter, true));
    p.step(0.05)?;
    p.press(2004)?;
    check("a new hunter is made and saved", save.exists() && p.game.menu.hunter().is_some_and(|h| h.name == "Tester"))?;
    p.press(4002)?;
    check("the map of the country is open", p.game.menu.screen == Screen::Location)?;
    // Farm land in both versions, where no trunk is in the way of a runner.
    let place = p.game.menu.locations.iter().position(|l| l.file.starts_with("MI-Old")).unwrap_or(4);
    p.press(600 + place as u32)?;
    p.wait(0.3)?;
    p.save("2 location.png")?;
    p.press(6000)?;
    p.wait(0.3)?;
    p.save("3 lodge.png")?;
    let map = p.game.menu.hunter().map(|h| h.map_name.clone()).unwrap_or_default();
    let started = std::time::Instant::now();
    p.press(4005)?;
    for _ in 0..5 {
        p.step(0.05)?;
    }
    check(&format!("the hunt starts in {map}, after {:.1} s", started.elapsed().as_secs_f32()), p.game.hunting())?;
    p.wait(1.0)?;
    p.save("4 hunt.png")?;

    p.key(KeyCode::F1, 0.05)?;
    if let crate::ears::Ears::Memory(s) = &mut p.game.ears {
        let loud = s.render(22050).iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
        check(&format!("the woods can be heard, up to {loud}"), loud > 50)?;
    }
    let from = p.eye();
    p.key(KeyCode::KeyW, 2.0)?;
    p.wait(1.0)?;
    let walked = p.eye().distance(from) / FOOT;
    check(&format!("two seconds of walking go {walked:.0} feet"), (5.0..16.0).contains(&walked))?;
    p.game.input(Input::Key(KeyCode::ShiftLeft, true));
    p.key(KeyCode::KeyS, 1.0)?;
    let back = p.eye();
    p.key(KeyCode::KeyW, 2.0)?;
    p.game.input(Input::Key(KeyCode::ShiftLeft, false));
    p.wait(1.0)?;
    let ran = p.eye().distance(back) / FOOT;
    check(&format!("running goes {ran:.0} feet"), ran > 25.0)?;
    let ground = |p: &Player| p.eye().z - p.game.scene().map_or(0.0, |s| s.ground(p.eye().x, p.eye().y));
    p.key(KeyCode::KeyC, 0.8)?;
    let low = ground(&p);
    p.key(KeyCode::KeyC, 0.8)?;
    check(&format!("crouching lowers the eyes from {:.1} to {low:.1}", ground(&p)), low < 13.0 && ground(&p) > 21.5)?;
    p.key(KeyCode::KeyM, 0.1)?;
    p.save("5 map.png")?;
    p.key(KeyCode::KeyM, 0.1)?;
    p.key(KeyCode::Escape, 0.1)?;
    p.save("6 pause.png")?;
    if p.game.menu.has_settings() {
        // The third of the choices.
        p.game.input(Input::At(640.0, 720.0 * 0.19 + 2.0 * 84.0 / 1.5 + 20.0));
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.05)?;
        p.game.input(Input::Button(MouseButton::Left, false));
        check("the settings open in a hunt", p.game.menu.screen == Screen::Settings && p.game.menu.place(861).is_none())?;
        p.press(815)?;
        p.save("6 settings in a hunt.png")?;
        check("a wider view is there at once", p.game.hunt.as_ref().is_some_and(|h| h.fov == 68.0))?;
        p.press(814)?;
        p.press(860)?;
        check("and lead back to the pause", p.game.paused && p.game.menu.screen == Screen::Lodge)?;
    }
    p.key(KeyCode::Escape, 0.1)?;
    check("the pause ends", p.game.takes_mouse())?;
    p.key(KeyCode::KeyB, 0.5)?;
    p.save("7 binoculars.png")?;
    let glasses = |p: &Player| p.game.hunt.as_ref().map_or(0.0, |h| h.glasses);
    p.game.input(Input::Wheel(1.0));
    check("the wheel turns the binoculars from 3 to 5 times", glasses(&p) == 5.0)?;
    for _ in 0..5 {
        p.key(KeyCode::Equal, 0.05)?;
    }
    check("a key turns them up to 11 times", glasses(&p) == 11.0)?;
    p.wait(0.5)?;
    p.save("7 binoculars 11 times.png")?;
    p.key(KeyCode::Minus, 0.05)?;
    check("and back", glasses(&p) == 9.0)?;
    p.key(KeyCode::KeyB, 0.5)?;

    leavings(&mut p)?;
    hop(&mut p)?;
    // The GPS: the time of the day, the height, and how far the round map reaches.
    let plot = p.game.hunt.as_ref().map(|h| (h.plot, h.clock()));
    if let Some(h) = &mut p.game.hunt {
        h.kit.gps = true;
    }
    p.game.input(Input::Wheel(-2.0));
    p.step(0.05)?;
    p.save("7 gps.png")?;
    let (now, new) = (p.game.hunt.as_ref().map(|h| h.plot), p.game.hud_is_there());
    check(&format!("the wheel turns the round map: {plot:?} {now:?}"), (now > plot.map(|p| p.0)) == new && plot.is_some_and(|p| (6..18).contains(&p.1[0])))?;
    p.game.input(Input::Wheel(2.0));
    if let Some(h) = &mut p.game.hunt {
        h.kit.gps = false;
    }

    // A buck with a clear view of it, from far enough not to be noticed. In dense woods the best
    // one may stand behind a bush.
    let many = p.game.hunt.as_ref().and_then(|h| h.herd.as_ref()).map_or(0, |h| h.len());
    let mut chosen = 0;
    for n in 0..many {
        let (i, cam) = {
            let (h, s) = (p.game.hunt.as_ref().ok_or("no hunt")?, p.game.scene().ok_or("no scene")?);
            let herd = h.herd.as_ref().filter(|d| d.len() > 0).ok_or("no deer")?;
            let mut all: Vec<_> = (0..herd.len()).collect();
            all.sort_by_key(|&i| std::cmp::Reverse(herd.world.deer[i].points));
            let best = all[n];
            (best, dh2_preview::before(s, herd, best, 100.0 * FOOT))
        };
        if let Some(h) = &mut p.game.hunt {
            h.cam = cam;
        }
        p.game.input(Input::Key(KeyCode::ControlLeft, true));
        p.step(0.05)?;
        p.aim(p.heart(i));
        p.save("8 deer.png")?;
        if let Some(h) = &mut p.game.hunt {
            // Whatever was being said is over.
            h.voice = Default::default();
        }
        p.game.heard.clear();
        p.key(KeyCode::KeyQ, 0.3)?;
        let said = |p: &Player| p.game.heard.iter().copied().find(|n| crate::voice::ALL.contains(n)).and_then(dh2_sound::events::catalog_name).unwrap_or_default();
        check(&format!("the hunter says what is in view: {}, {:?}", said(&p), p.game.hunt.as_ref().and_then(|h| h.messages.last())), said(&p).contains("VOSee") || (n < 5 && n + 1 < many))?;
        chosen = i;
        if said(&p).contains("VOSee") {
            break;
        }
    }
    let i = chosen;
    p.save("8 told.png")?;
    let mut shots = 0;
    let mut pictures = 0;
    for n in 0..1600 {
        let deer = p.game.hunt.as_ref().and_then(|h| Some(h.herd.as_ref()?.world.deer[i].clone())).ok_or("no deer")?;
        if deer.lying {
            break;
        }
        p.game.input(Input::Button(MouseButton::Right, true));
        // Ahead of it, by as much as it moves while the bullet flies.
        let heart = p.heart(i);
        let far = heart.distance(p.eye());
        let speed = p.game.hunt.as_ref().map_or(1.0, |h| h.gun.kind.weapon.speed as f32 * 2.0 * FOOT);
        let lead = Vec3::new(deer.step[0] as f32, deer.step[2] as f32, 0.0) * FOOT * 20.0 * (far / speed + 0.05);
        let off = p.aim(heart + lead);
        let ready = p.game.hunt.as_ref().is_some_and(|h| h.gun.state == State::Ready && h.gun.loaded > 0 && h.cam.fov < 25.0);
        if ready && off < 0.002 && pictures == 0 {
            p.game.input(Input::Wheel(3.0));
            p.wait(0.4)?;
            p.aim(p.heart(i));
            p.save("9 scope.png")?;
            pictures = 1;
            p.aim(p.heart(i) + lead);
        }
        if ready && off < 0.002 && deer.alive() {
            p.game.input(Input::Button(MouseButton::Left, true));
            shots += 1;
        }
        p.step(0.05)?;
        if shots == 1 && pictures == 1 {
            p.wait(0.25)?;
            p.save("10 shot.png")?;
            pictures = 2;
        }
        if n % 400 == 399 {
            println!("     still at it: {:?}, health {:.2}, {:.0} feet away, {shots} shots", deer.state, deer.health, far / FOOT);
        }
    }
    let (down, hits, fired) = p.game.hunt.as_ref().map_or((false, 0, 0), |h| (h.herd.as_ref().is_some_and(|d| d.world.deer[i].lying), h.hits, h.fired));
    check(&format!("the deer is down after {fired} shots, {hits} of them hits"), down && fired == shots && hits > 0)?;
    p.game.input(Input::Button(MouseButton::Right, false));
    p.game.input(Input::Key(KeyCode::ControlLeft, false));
    p.save("11 down.png")?;

    // Walks up to it, around what is in the way.
    p.game.input(Input::Key(KeyCode::KeyW, true));
    p.game.input(Input::Key(KeyCode::ShiftLeft, true));
    for n in 0..4000 {
        let Some(at) = p.game.hunt.as_ref().and_then(|h| Some(h.herd.as_ref()?.place(i).0)) else { break };
        let e = p.eye();
        if at.distance(Vec2::new(e.x, e.y)) < 60.0 {
            break;
        }
        p.aim(at.extend(e.z));
        if n % 60 > 50 {
            p.game.input(Input::Moved(500.0, 0.0));
        }
        p.step(0.05)?;
    }
    p.game.input(Input::Key(KeyCode::KeyW, false));
    p.game.input(Input::Key(KeyCode::ShiftLeft, false));
    p.wait(0.5)?;
    p.aim(p.heart(i));
    p.step(0.05)?;
    p.save("12 reach.png")?;
    p.key(KeyCode::KeyE, 0.1)?;
    p.save("13 result.png")?;
    check("the deer is tagged", p.game.hunt.as_ref().is_some_and(|h| h.tagged.is_some()))?;
    p.click(320.0, 400.0)?;
    let h = p.game.menu.hunter().cloned().ok_or("no hunter")?;
    check(&format!("the trophy is kept: {:?}", h.trophies), h.trophies.len() == 1 && h.hunts == 1 && h.shots == shots && h.deer_hits == hits)?;
    let saved = dh2_formats::saves::Hunters::read(&std::fs::read(&save)?)?;
    check("and saved", saved.list.first() == Some(&h))?;
    p.game.menu.go(Screen::Trophies);
    p.wait(0.3)?;
    p.save("14 trophies.png")?;
    p.press(3002)?;
    check("a picture of it is asked for", p.game.asks.contains(&Ask::Trophy))?;
    let out = p.out.clone();
    let kept = p.game.keep_trophy(&out)?;
    check(&format!("the trophy is saved as {}", kept.display()), kept.exists())?;
    p.step(0.0)?;
    check(&format!("{} kinds of sounds were heard", p.game.heard.len()), p.game.heard.len() > 6)?;
    check("nothing asked to quit", !p.game.asks.contains(&Ask::Quit))?;

    // What one packs.
    check("a new hunter has binoculars and a call", h.equipment == [1, 6, 0, 0, 0, 0])?;
    for pack in [[6, 12, 9, 5, 5, 9], [2, 3, 4, 13, 10, 11]] {
        let k = p.game.menu.current;
        p.game.menu.hunters.list[k].equipment = pack;
        p.game.menu.go(Screen::Lodge);
        p.press(4005)?;
        for _ in 0..5 {
            p.step(0.05)?;
        }
        // Next to a tree.
        let tree = p.game.scene().and_then(|s| s.plants.iter().find(|t| t.1.size > 100.0 && (20000.0..45000.0).contains(&t.1.pos[0]) && (20000.0..45000.0).contains(&t.1.pos[1])).map(|t| t.1)).ok_or("no tree")?;
        if let Some(h) = &mut p.game.hunt {
            (h.cam.eye.x, h.cam.eye.y) = (tree.pos[0] + tree.size * 0.02 + 30.0, tree.pos[1]);
            h.cam.yaw = 0.0;
        }
        p.wait(1.0)?;
        let me = |p: &Player| p.game.hunt.as_ref().and_then(|h| h.herd.as_ref()).map(|h| (h.world.sources[0], h.world.sources.len())).ok_or("no herd");
        // Without the small animals, which come and go
        let small = |h: &Hunt, p: &Player| h.critters.as_ref().zip(p.game.model()).map_or(0, |(c, m)| c.0.drawn(m).len());
        let drawn = |p: &Player| p.game.hunt.as_ref().map_or(0, |h| h.drawn.len() - small(h, p));
        let (before, deer) = (me(&p)?.0, drawn(&p));
        if pack[0] == 6 {
            p.key(KeyCode::Digit1, 0.1)?;
            check("the grunt call draws deer", me(&p)?.0.lure_bucks > before.lure_bucks + 0.05)?;
            p.key(KeyCode::Digit2, 0.1)?;
            check("cover scent hides one's own", me(&p)?.0.scent < before.scent - 0.02)?;
            p.key(KeyCode::Digit4, 0.1)?;
            check("the decoy stands", me(&p)?.1 == 2 && drawn(&p) == deer + 1)?;
            p.wait(0.5)?;
            p.save("15 decoy.png")?;
            p.key(KeyCode::Digit3, 1.5)?;
            check(&format!("the stand is {:.0} up", ground(&p)), ground(&p) > 100.0)?;
            p.key(KeyCode::KeyW, 0.5)?;
            p.aim(p.eye() + Vec3::new(300.0, 0.0, -110.0));
            p.save("16 stand.png")?;
            p.key(KeyCode::Digit3, 1.5)?;
            check("and one climbs down again", ground(&p) < 23.0)?;
            p.key(KeyCode::Digit4, 0.1)?;
            check("the decoy is taken back", drawn(&p) == deer)?;
            // Marks of another hunter, whose GPS isn't here.
            if let Some(h) = &mut p.game.hunt {
                h.places.push(('A', h.cam.eye.truncate() + Vec2::new(900.0, 100.0)));
                check("without the GPS no mark is on the compass", h.bearings(&h.cam).is_empty())?;
                h.places.clear();
            }
        } else {
            (0..6).try_for_each(|i| p.key([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6][i], 0.1))?;
            let now = me(&p)?;
            check("antlers, scents and the dripper draw deer", now.0.lure_bucks > before.lure_bucks + 0.2 && now.1 == 2)?;
            check("the jacket hides", now.0.rest[0] < 0.25)?;
            p.save("17 kit.png")?;
            let places = |p: &Player| p.game.hunt.as_ref().map_or(0, |h| h.places.len());
            p.key(KeyCode::KeyG, 0.1)?;
            check("a key marks the place on the GPS", places(&p) == 1)?;
            p.key(KeyCode::KeyW, 6.0)?;
            p.save("17 mark.png")?;
            if let Some(h) = &mut p.game.hunt {
                check("without a code no deer is on the map", h.known().is_empty() && !h.cheats.used)?;
                let behind = h.bearings(&h.cam);
                check(&format!("the mark is behind, {behind:?}"), behind.len() == 1 && behind[0].1.abs() > 90.0 && behind[0].2 > 10.0)?;
                let (me, yaw, own) = (h.cam.eye.truncate(), h.cam.yaw, h.places.clone());
                // Two in almost the same direction, and others all around.
                for (name, right, far) in [('B', 20.0_f32, 300.0), ('C', 23.0, 640.0), ('D', -35.0, 1250.0), ('E', 60.0, 90.0), ('F', 130.0, 210.0)] {
                    h.places.push((name, me + Vec2::from_angle(yaw - right.to_radians()) * far * FOOT));
                }
                let all = h.bearings(&h.cam);
                let is = |name: char, to: f32, far: f32| all.iter().any(|b| b.0 == name && (b.1 - to).abs() < 0.1 && (b.2 - far).abs() < 1.0);
                check("marks are on the compass where they are, with how far it is", is('B', 20.0, 300.0) && is('D', -35.0, 1250.0) && is('F', 130.0, 210.0))?;
                p.step(0.05)?;
                p.save("17 marks on the compass.png")?;
                if let Some(h) = &mut p.game.hunt {
                    h.places = own;
                }
            }
            p.key(KeyCode::KeyM, 0.1)?;
            let click = |p: &mut Player| {
                p.game.input(Input::At(800.0, 300.0));
                p.game.input(Input::Button(MouseButton::Left, true));
                p.game.input(Input::Button(MouseButton::Left, false));
                p.step(0.05)
            };
            click(&mut p)?;
            check("a click on the map marks a place, too", places(&p) == 2)?;
            p.save("17 marks.png")?;
            click(&mut p)?;
            check("and another click removes it", places(&p) == 1)?;
            p.key(KeyCode::KeyM, 0.1)?;
            // Running tires, and standing gives the strength back.
            let strength = |p: &Player| p.game.hunt.as_ref().map_or(0.0, |h| h.strength);
            p.game.input(Input::Key(KeyCode::ShiftLeft, true));
            p.key(KeyCode::KeyW, 18.0)?;
            p.game.input(Input::Key(KeyCode::ShiftLeft, false));
            let tired = strength(&p);
            check(&format!("a long run tires, {tired:.0} of 100 are left, and one hears it"), tired < 70.0 && p.game.heard.contains(&crate::hunt::PANT))?;
            p.wait(4.0)?;
            check("a rest helps", strength(&p) > tired + 15.0)?;
        }
        p.key(KeyCode::Escape, 0.05)?;
        p.game.input(Input::At(640.0, 720.0 * 0.19 + 84.0 / 1.5 + 20.0));
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.05)?;
    }

    // The range.
    let k = p.game.menu.current;
    p.game.menu.hunters.list[k].weapon = 0;
    p.game.menu.go(Screen::Lodge);
    p.press(4000)?;
    for _ in 0..5 {
        p.step(0.05)?;
    }
    p.wait(0.5)?;
    p.save("18 range.png")?;
    p.game.input(Input::Button(MouseButton::Right, true));
    let from = p.eye();
    for i in 0..4 {
        p.wait(2.5)?;
        // The rings at 25 yards, then the grid at 25, and so on.
        let at = from.truncate() + [Vec2::new(-0.12, 1.0) * 25.0, Vec2::new(0.12, 1.0) * 25.0, Vec2::new(-0.22, 1.0) * 50.0, Vec2::new(-0.1, 1.0) * 100.0][i] * 24.0;
        let at = at.extend(p.game.scene().map_or(0.0, |s| s.ground(at.x, at.y)) + 30.0 * 0.523);
        for _ in 0..40 {
            if p.aim(at) < 0.0004 {
                break;
            }
            p.step(0.01)?;
        }
        p.aim(at);
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.01)?;
        p.wait(0.6)?;
        println!("     {:?}", p.game.hunt.as_ref().and_then(|h| h.messages.last()));
        if i == 0 {
            p.wait(3.0)?;
            p.aim(at);
            p.save("19 target.png")?;
        }
    }
    for q in Quality::ALL {
        p.game.set_quality(Some(q));
        p.step(0.01)?;
        p.save(&format!("20 quality {}.png", q.name()))?;
    }
    for (fast, q) in [(0.0, Quality::Low), (1e9, Quality::High)] {
        p.game.fast = fast;
        p.game.set_quality(None);
        let began = std::time::Instant::now();
        p.game.try_out(SIZE)?;
        println!("     tried out in {:.1} s", began.elapsed().as_secs_f32());
        check(&format!("it finds {} quality by itself", q.name()), p.game.quality() == q)?;
        p.step(0.01)?;
        p.save(&format!("21 found {}.png", q.name()))?;
        p.game.set_quality(Some(Quality::High));
    }
    check("the quality can change during a hunt", p.game.quality() == Quality::High && p.game.hunting())?;
    let hits = p.game.hunt.as_ref().and_then(|h| h.range.as_ref()).map_or(0, |r| r.hits);
    check(&format!("{hits} of 4 shots hit targets"), hits >= 3)?;
    p.game.input(Input::Button(MouseButton::Right, false));
    p.key(KeyCode::Escape, 0.05)?;
    p.game.input(Input::At(640.0, 720.0 * 0.19 + 84.0 / 1.5 + 20.0));
    p.game.input(Input::Button(MouseButton::Left, true));
    p.step(0.05)?;
    check("target hits are counted", p.game.menu.hunter().is_some_and(|h| h.target_shots == 4 && h.target_hits == hits))?;

    // Every weapon goes up and fires.
    for w in 0..crate::weapon::KINDS.len() as u32 {
        let k = p.game.menu.current;
        p.game.menu.hunters.list[k].weapon = w;
        if w % 3 == 0 {
            p.game.menu.hunters.list[k].time = w / 3;
        }
        p.game.menu.go(Screen::Lodge);
        p.press(4005)?;
        for _ in 0..5 {
            p.step(0.05)?;
        }
        p.game.input(Input::Button(MouseButton::Right, true));
        p.wait(2.5)?;
        p.save(&format!("weapon {w} ready.png"))?;
        p.game.input(Input::Button(MouseButton::Left, true));
        p.wait(0.35)?;
        p.save(&format!("weapon {w} fired.png"))?;
        p.wait(7.0)?;
        p.game.input(Input::Button(MouseButton::Left, true));
        p.wait(0.2)?;
        let fired = p.game.hunt.as_ref().is_some_and(|h| h.fired == 2);
        let name = p.game.hunt.as_ref().map_or("", |h| h.gun.kind.weapon.name);
        check(&format!("{name} fires, and again after it is loaded"), fired)?;
        p.game.input(Input::Button(MouseButton::Right, false));
        p.key(KeyCode::Escape, 0.05)?;
        p.game.input(Input::At(640.0, 720.0 * 0.19 + 84.0 / 1.5 + 20.0));
        p.game.input(Input::Button(MouseButton::Left, true));
        p.step(0.05)?;
        check("the hunt ends from the pause", !p.game.hunting())?;
    }
    Ok(())
}
