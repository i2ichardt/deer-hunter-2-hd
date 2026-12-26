//! dh2-files: checks and exports the game's data files.

use dh2_formats::{catalog, export, forest, map, model, saves, texture};
use std::path::Path;

type Any<T> = Result<T, Box<dyn std::error::Error>>;

const HELP: &str = "\
dh2-files check GAME                    reads every data file and says what is in it
dh2-files map GAME GA1 OUT.obj [N]      exports a map, or N cells around its truck
dh2-files model GAME NAME OUT.obj       exports a model, e.g. Georgia-G_Truck_Model--19-0
dh2-files textures GAME OUT             exports every texture as a PNG
dh2-files forest GAME GA1 DETAIL OUT    writes the plants as the game holds them, to compare";

fn describe(path: &Path) -> Option<Any<String>> {
    let kind = path.extension()?.to_str()?.to_lowercase();
    if !["mip", "d2m", "gmx", "cat", "cfg"].contains(&kind.as_str()) {
        return None;
    }
    let read = || -> Any<String> {
        let d = std::fs::read(path)?;
        Ok(match kind.as_str() {
            "mip" => format!("{} pictures", texture::read(&d)?.len()),
            "cat" => format!("{} items", catalog::read(&d)?.items.len()),
            "cfg" if path.file_name().is_some_and(|n| n.eq_ignore_ascii_case("hunter.cfg")) => {
                let h = saves::Hunters::read(&d)?;
                let same = if h.write() == d { "" } else { ", but writing it gives other bytes" };
                let n: usize = h.list.iter().map(|h| h.trophies.len()).sum();
                format!("{} hunters, {n} trophies{same}", h.list.len())
            }
            "cfg" => {
                let same = saves::Settings::read(&d)?.write() == d;
                format!("settings{}", if same { "" } else { ", but writing them gives other bytes" })
            }
            "d2m" => {
                let m = model::read(&d)?;
                format!("{} corners, {} triangles", m.vertices.len(), m.triangles.len())
            }
            _ => {
                let m = map::read(&d)?;
                let name = m.property("DH2-MapName").unwrap_or("no name");
                format!("{name}: {} objects, {} kinds of plant", m.objects.len(), m.plants.len())
            }
        })
    };
    Some(read())
}

fn check(dir: &Path) -> Any<()> {
    let mut bad = 0;
    for d in [dir.to_path_buf(), dir.join("Resources")] {
        let mut files: Vec<_> = std::fs::read_dir(d)?.flatten().map(|e| e.path()).collect();
        files.sort();
        for p in files {
            let Some(r) = describe(&p) else { continue };
            bad += r.is_err() as u32;
            let text = r.unwrap_or_else(|e| format!("BAD: {e}"));
            println!("{:22} {text}", p.file_name().unwrap_or_default().to_string_lossy());
        }
    }
    // Every name must lead somewhere.
    let mut game = export::Game::open(dir)?;
    let (mut textures, mut models) = (Vec::new(), Vec::new());
    for i in &game.catalog.items {
        match &i.resource {
            catalog::Resource::Texture(_) => textures.push(i.full_name()),
            catalog::Resource::Model(f) if f.iter().any(|f| f.role.starts_with("3drep")) => models.push(i.full_name()),
            _ => (),
        }
    }
    let lost: Vec<_> = textures.iter().filter(|n| game.texture(n).is_err()).collect();
    println!("{} textures in the catalog, not found: {lost:?}", textures.len());
    let lost: Vec<_> = models.iter().filter(|n| game.model(n).is_err()).collect();
    println!("{} 3D models in the catalog, not found: {lost:?}", models.len());
    if bad > 0 {
        return Err(format!("{bad} files couldn't be read").into());
    }
    Ok(())
}

fn load(dir: &Path, name: &str) -> Any<map::Map> {
    Ok(map::read(&std::fs::read(dir.join(name).with_extension("gmx"))?)?.as_played())
}

fn run(args: &[&str]) -> Any<()> {
    match *args {
        ["check", dir] => check(dir.as_ref()),
        ["map", dir, name, out, ref rest @ ..] => {
            let m = load(dir.as_ref(), name)?;
            let mut game = export::Game::open(dir.as_ref())?;
            let around = match rest.first() {
                None => None,
                Some(n) => {
                    let truck = m.objects.iter().find(|o| o.name.contains("Truck")).ok_or("the map has no truck")?;
                    Some((truck.position, n.parse()?))
                }
            };
            println!("{} plants", export::map(&mut game, &m, around, out.as_ref())?);
            Ok(())
        }
        ["model", dir, name, out] => export::model(&mut export::Game::open(dir.as_ref())?, name, out.as_ref()),
        ["textures", dir, out] => {
            let mut game = export::Game::open(dir.as_ref())?;
            std::fs::create_dir_all(out)?;
            let is_texture = |i: &&catalog::Item| matches!(i.resource, catalog::Resource::Texture(_));
            let names: Vec<_> = game.catalog.items.iter().filter(is_texture).map(|i| i.full_name()).collect();
            for n in names {
                let Ok(t) = game.texture(&n) else { continue };
                export::png(&Path::new(out).join(n + ".png"), t.width, t.height, &t.rgba())?;
            }
            Ok(())
        }
        ["forest", dir, name, detail, out] => {
            let m = load(dir.as_ref(), name)?;
            let kinds = export::Game::open(dir.as_ref())?.kinds(&m);
            let mut text = String::new();
            for p in forest::plant(&m, &kinds, detail.parse()?) {
                let size = if p.mirrored { -p.size } else { p.size };
                text += &format!("{} {} {} {} {:08x} {}\n", p.cell, p.kind, p.x, p.y, size.to_bits(), p.variation);
            }
            Ok(std::fs::write(out, text)?)
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args.iter().map(String::as_str).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
