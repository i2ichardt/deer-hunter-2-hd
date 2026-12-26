//! What happens when files are damaged or missing: the game may refuse them, but only in words.
//!
//! `dh2-hunt OUT/game --damage OUT` damages the copies in OUT one at a time, loads and plays a
//! little, and puts each one back. OUT must hold a file `May be damaged.txt`, so that nobody's
//! real game is harmed. `LEVEL=read` only reads the files, `LEVEL=walk` loads maps and animals without
//! drawing, `LEVEL=save` damages `Hunter first.cfg` in OUT, and otherwise everything is played. `EACH` files of a kind in a folder are damaged in
//! `WAYS` ways, `ONLY` those with this in their path. `DH2_DEER` can name a folder in OUT, whose files are damaged as well.

use crate::ears::{self, Ears};
use crate::game::Game;
use crate::{Card, card};
use dh2_menu::Screen;
use dh2_preview::scene::Any;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MARK: &str = "May be damaged.txt";
const SIZE: (u32, u32) = (640, 360);
static PANIC: Mutex<String> = Mutex::new(String::new());

fn number(name: &str, usual: usize) -> usize {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(usual)
}

fn files(dir: &Path, all: &mut Vec<PathBuf>) -> Any<()> {
    for e in std::fs::read_dir(dir)?.flatten() {
        if e.path().is_dir() { files(&e.path(), all)? } else { all.push(e.path()) }
    }
    Ok(())
}

/// The ways to damage a file. None is a missing one.
fn damaged(whole: &[u8], way: usize) -> (String, Option<Vec<u8>>) {
    let n = whole.len();
    let mut dice = dh2_game::Rand(way as u32 * 7919 + n as u32);
    let mut roll = |most: usize| ((dice.roll() as usize) << 15 | dice.roll() as usize) % most.max(1);
    match way {
        0 => ("missing".into(), None),
        1 => ("empty".into(), Some(vec![])),
        2 => ("half".into(), Some(whole[..n / 2].into())),
        3 => ("zeros".into(), Some(vec![0; n])),
        _ => {
            let mut d = whole.to_vec();
            // Often near the start, where the counts and sizes are.
            for i in 0..1 + way % 4 {
                let at = if i % 2 == 0 { roll(n.min(256)) } else { roll(n) };
                if let Some(b) = d.get_mut(at) {
                    *b = [0xff, 0x7f, 0x80, 0, roll(256) as u8][roll(5)];
                }
            }
            (format!("changed {way}"), Some(d))
        }
    }
}

/// Only reads one file, as the game would, and uses what came out of it.
fn read(p: &Path, d: &[u8]) -> Any<()> {
    use dh2_formats::{animal, catalog, forest, map, model, saves, texture};
    let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    match name.rsplit('.').next().unwrap_or_default() {
        "gmx" => {
            let m = map::read(d)?.as_played();
            let ground = dh2_game::trace::Ground::new(&m);
            let kinds = vec![Some(forest::Kind { scale: 1.0, min: 1.0, max: 2.0, wet: None }); m.plants.len()];
            std::hint::black_box((forest::plant(&m, &kinds, forest::DETAIL), ground));
        }
        "mip" => texture::read(d)?.iter().for_each(|t| _ = std::hint::black_box(t.rgba())),
        "d2m" => _ = model::read(d)?,
        "adf" => _ = animal::read(d)?,
        "cat" => _ = catalog::read(d)?,
        "wav" => {
            let mut v = dh2_sound::mixer::Voice::new(std::sync::Arc::new(dh2_sound::wav::read(d)?));
            (v.playing, v.looped) = (true, true);
            v.mix(&mut [[0.0; 2]; 4000], 22050);
        }
        "bmp" => _ = crate::art::cut_out(d.to_vec())?,
        "exe" if name.contains("hunter 2") => _ = dh2_menu::strings::read(d)?,
        "cfg" if name.contains("hunter") => _ = saves::Hunters::read(d)?.write(),
        "cfg" => _ = saves::Settings::read(d)?.write(),
        _ => (),
    }
    Ok(())
}

/// Loads a map with its deer and lets some time pass, without the graphics card.
fn walk(dir: &Path, map: &str) -> Any<()> {
    let model = dh2_preview::model_or_why().0;
    let mut place = dh2_preview::open_at(dir, map, model.as_ref(), 7, dh2_game::deer::Season::Early, dh2_game::deer::Time::Morning)?;
    let at = glam::Vec2::new(place.cam.eye.x, place.cam.eye.y);
    std::hint::black_box(crate::art::land(&place.scene, false));
    if let (Some(h), Some(m)) = (&mut place.herd, &model) {
        (0..200).for_each(|_| h.step(m, 0.1, at, Default::default()));
        std::hint::black_box(h.drawn(m, &place.scene));
    }
    Ok(())
}

/// Goes through the menus, a hunt and the range. Says what the player was told.
fn play(dir: &Path, save: &Path, map: &str, card: &Card, view: &wgpu::TextureView) -> Any<Vec<String>> {
    let mut told = Vec::new();
    let ears = match ears::sounds(dir) {
        Ok(s) => Ears::Memory(Box::new(s)),
        Err(e) => {
            told.push(format!("No sound: {e}"));
            Ears::Nothing
        }
    };
    let mut g = Game::new(dir, save, &card.device, &card.queue, wgpu::TextureFormat::Rgba8UnormSrgb, ears, 7)?;
    g.set_quality(Some(dh2_preview::render::Quality::Low));
    let mut step = |g: &mut Game, n: usize| -> Any<()> {
        for _ in 0..n {
            g.step(0.05, view, SIZE)?;
            card.device.poll(wgpu::PollType::wait_indefinitely())?;
            told.extend(g.failed.take());
        }
        Ok(())
    };
    // With what a damaged file says about them.
    if g.menu.hunters.list.is_empty() {
        g.menu.hunters.list.push(dh2_formats::saves::Hunter::new("Tester"));
    }
    if let Some(h) = g.menu.hunters.list.last_mut() {
        (h.map_file, h.map_name) = (map.into(), map.into());
    }
    for s in [Screen::Main, Screen::Help, Screen::Credits, Screen::Hunters, Screen::Trophies, Screen::Lodge, Screen::Location, Screen::Weapon, Screen::Equipment, Screen::Settings, Screen::Controls] {
        if matches!(s, Screen::Settings | Screen::Controls) && !g.menu.has_settings() {
            continue;
        }
        // Each hunter that was saved has trophies of their own.
        for k in 0..g.menu.hunters.list.len().min(4) {
            g.menu.current = k;
            g.menu.go(s);
            step(&mut g, 2)?;
        }
    }
    g.menu.current = g.menu.hunters.list.len() - 1;
    for button in [4005, 4000] {
        g.menu.go(Screen::Lodge);
        step(&mut g, 1)?;
        let Some([x, y]) = g.menu.place(button) else { continue };
        g.menu.mouse_move(x, y);
        g.menu.mouse_down();
        g.menu.mouse_up();
        step(&mut g, 6)?;
        if g.hunting() {
            g.end();
        }
    }
    Ok(told)
}

pub fn run(dir: &Path, out: &Path) -> Any<()> {
    if !out.join(MARK).is_file() || !dir.canonicalize()?.starts_with(out.canonicalize()?) {
        return Err(format!("Only copies are damaged: the game has to be in {}, beside a file \"{MARK}\"", out.display()).into());
    }
    std::panic::set_hook(Box::new(|p| {
        // The first one is the cause.
        let mut s = PANIC.lock().unwrap_or_else(|e| e.into_inner());
        if s.is_empty() {
            let trace = std::backtrace::Backtrace::force_capture().to_string();
            let ours: Vec<&str> = trace.lines().filter(|l| l.contains(r"\crates\dh2-") && !l.contains("damage.rs")).take(3).map(str::trim).collect();
            *s = format!("{p} | {}", ours.join(" | ")).replace('\n', " ");
        }
    }));
    let (card, _) = card(None)?;
    let view = card
        .device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default());

    let mut all = Vec::new();
    files(&dir.canonicalize()?, &mut all)?;
    if let Some(d) = std::env::var_os("DH2_DEER").and_then(|d| Path::new(&d).canonicalize().ok()).filter(|d| out.canonicalize().is_ok_and(|o| d.starts_with(o))) {
        files(&d, &mut all)?;
    }
    all.sort();
    let level = std::env::var("LEVEL").unwrap_or_default();
    if level == "save" {
        all = vec![out.canonicalize()?.join("Hunter first.cfg")];
    }
    // Some of each kind of file in each folder, or those that are asked for.
    let (each, ways, only) = (number("EACH", 3), number("WAYS", 8), std::env::var("ONLY").unwrap_or_default());
    let mut seen: BTreeMap<_, usize> = BTreeMap::new();
    all.retain(|p| {
        let n = seen.entry((p.parent().map(Path::to_path_buf), p.extension().map(|e| e.to_ascii_lowercase()))).or_default();
        if !p.to_string_lossy().contains(&only) {
            return false;
        }
        *n += 1;
        *n <= each
    });
    let save = out.join("Hunter.cfg");
    let map = std::env::var("MAP").unwrap_or(if dh2_formats::pack::is_new(dir) { "GA-Briar-Creek.gmx" } else { "GA1.gmx" }.into());
    let go = |what: &str, data: Option<(&Path, &[u8])>| {
        // A hunter with trophies, if there is one.
        for f in ["Hunter.cfg", "Hunter.cfg.old", "Hunter.cfg.damaged"] {
            let _ = std::fs::remove_file(out.join(f));
        }
        if out.join("Hunter first.cfg").exists() {
            let _ = std::fs::copy(out.join("Hunter first.cfg"), &save);
        }
        if level != "read" {
            println!(">    {what}");
        }
        PANIC.lock().unwrap_or_else(|e| e.into_inner()).clear();
        let r = catch_unwind(AssertUnwindSafe(|| match (level.as_str(), data) {
            ("read", Some((p, d))) => read(p, d).map(|()| vec![]),
            ("read", None) => Ok(vec![]),
            ("walk", _) => walk(dir, &map).map(|()| vec![]),
            _ => play(dir, &save, &map, &card, &view),
        }));
        let more: Vec<String> = dh2_formats::pack::problems();
        let more = if more.is_empty() { String::new() } else { format!("  [{}]", more.join(" / ")) };
        match r {
            Err(_) => println!("CRASH {what}: {}", PANIC.lock().unwrap_or_else(|e| e.into_inner())),
            Ok(_) if level == "read" => (),
            Ok(Err(e)) => println!("STOP {what}: {e}{more}"),
            Ok(Ok(t)) if t.is_empty() => println!("ok   {what}{more}"),
            Ok(Ok(t)) => println!("ok   {what}: {}{more}", t.join(" / ")),
        }
    };
    go("nothing damaged", None);
    for p in &all {
        let whole = std::fs::read(p)?;
        for way in number("FROM", 0)..ways {
            let (how, d) = damaged(&whole, way);
            if level == "read" {
                go(&format!("{} {how}", p.display()), d.as_ref().map(|d| (p.as_path(), d.as_slice())));
                continue;
            }
            match d {
                Some(d) => std::fs::write(p, d)?,
                None => std::fs::remove_file(p)?,
            }
            go(&format!("{} {how}", p.strip_prefix(out.canonicalize()?)?.display()), None);
            std::fs::write(p, &whole)?;
        }
    }
    Ok(())
}
