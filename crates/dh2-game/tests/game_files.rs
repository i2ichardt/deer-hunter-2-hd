//! Tests with the game's own files. They need `DH2_GAME`, the game's folder, and do nothing
//! without it.

use dh2_formats::{animal, catalog::Resource, export::Game, forest, map};
use dh2_game::deer::State;
use dh2_game::gait::{self, Clips};
use dh2_game::pictures::{BUCK, CROW, DOE, FOX, Pictures};
use dh2_game::range::{Range, Struck};
use dh2_game::shooting::{RIFLE_3006, WEAPONS};
use dh2_game::spawn::Licence;
use dh2_game::trace::{Forest, Ground, Trunk};
use dh2_game::vector::*;
use dh2_game::wild::Kind;
use dh2_game::world::{Source, World};
use dh2_game::{Rand, spawn};
use std::path::PathBuf;

fn load(name: &str) -> Option<(World, Range, animal::Species, f64)> {
    let dir = std::env::var_os("DH2_GAME").map(PathBuf::from)?;
    let species = animal::read(&std::fs::read(dir.join("Whitetail Deer.adf")).unwrap()).unwrap();
    let map = map::read(&std::fs::read(dir.join(name)).unwrap()).unwrap().as_played();
    let mut files = Game::open(&dir).unwrap();
    let ground = Ground::new(&map);
    let kinds = files.kinds(&map);
    let trunks: Vec<_> = forest::plant(&map, &kinds, forest::DETAIL)
        .iter()
        .filter_map(|p| {
            let name = &map.plants[p.kind];
            let outline = match &files.catalog.find(name)?.resource {
                Resource::Texture(t) => t.outline,
                _ => return None,
            };
            let picture = files.texture(name).ok()?;
            Some(Trunk::new(p, outline, (picture.width, picture.height), &ground))
        })
        .collect();
    assert!(trunks.len() > 1000);
    let range = Range {
        forest: Forest::new(trunks),
        bucks: Pictures::load(&mut files, BUCK).unwrap(),
        does: Pictures::load(&mut files, DOE).unwrap(),
        foxes: Some(Pictures::load(&mut files, FOX).unwrap()),
        crows: Some(Pictures::load(&mut files, CROW).unwrap()),
    };
    let clips = Clips::new(range.bucks.counts(), species.run);
    let player = [4096.0, 0.0, 4096.0];
    let mut world = World::new(Rand(11), vec![Source::hunter(player)], clips, &species);
    world.ground = Some(ground);
    let density = map.property("DH2-DeerDensity").unwrap().trim().parse().unwrap();
    Some((world, range, species, density))
}

#[test]
fn a_map_holds_as_many_deer_as_in_the_running_game() {
    let Some((mut world, _, species, density)) = load("MI3.gmx") else { return };
    assert_eq!(spawn::count(&species, density), 20);
    world.populate(&species, density, Licence { bucks: true, does: false });
    assert_eq!((world.deer.len(), world.track_every), (20, 600));
}

#[test]
fn both_kinds_of_deer_have_the_same_movements() {
    let Some((_, range, ..)) = load("GA1.gmx") else { return };
    let counts = range.bucks.counts();
    assert_eq!(counts, range.does.counts());
    assert_eq!(counts, [1, 7, 9, 0, 2, 1, 3, 3, 5, 0, 0, 2, 1, 1, 0]);
}

#[test]
fn foxes_and_crows_can_be_shot() {
    let Some((mut world, range, species, density)) = load("MI3.gmx") else { return };
    let dir = std::env::var_os("DH2_GAME").map(PathBuf::from).unwrap();
    let read = |name: &str| animal::read(&std::fs::read(dir.join(name)).unwrap()).unwrap();
    let map = map::read(&std::fs::read(dir.join("MI3.gmx")).unwrap()).unwrap();
    let much = |name: &str| map.property(name).unwrap().trim().parse().unwrap();
    let (fox, crow) = (read("Fox.adf"), read("Crow.adf"));
    let counts = [&range.foxes, &range.crows].map(|p| p.as_ref().unwrap().counts());
    assert_eq!([counts[0][gait::RUN], counts[0][gait::FALL]], [9, 9]);
    assert_eq!([counts[1][gait::FLY], counts[1][gait::DROP]], [8, 9]);
    world.wild_clips = [Clips::fox(counts[0]), Clips::crow(counts[1], crow.other)];
    let others = [(Kind::Fox, fox, much("DH2-FoxDensity")), (Kind::Crow, crow, much("DH2-CrowDensity"))];
    world.populate_all(&species, density, Licence { bucks: true, does: true }, &others, false);
    // As many as in the running game.
    let of = |kind| world.wild.iter().filter(|w| w.kind == kind).count();
    assert_eq!((world.deer.len(), of(Kind::Fox), of(Kind::Crow)), (20, 6, 5));
    let range = Range { forest: Forest::new([]), ..range };
    world.deer.clear();
    let ground = world.ground.clone().unwrap();
    let mut hits = [0; 2];
    for i in 0..world.wild.len() {
        let w = world.wild[i].clone();
        let mut from = add(w.position, turned([0.0, 0.0, 12.0], i as f64));
        from[1] = ground.height(from[0] * 8.0, from[2] * 8.0) / 8.0;
        world.sources[0].position = from;
        // At several places, as a picture has gaps, and a crow is drawn around its place.
        for (up, side) in (-3..5).flat_map(|up| [0.0, -0.15, 0.15].map(|side| (up as f64 * 0.1, side))) {
            let eye = add(from, [0.0, 1.875, 0.0]);
            let aside = turned([w.scale * side, 0.0, 0.0], i as f64);
            let look = sub(add(add(w.position, aside), [0.0, w.scale * up, 0.0]), eye);
            let hit = range.trace(&world, eye, add(eye, scale(look, 1.1)), heading(look));
            if hit.is_some_and(|h| h.what == Struck::Wild { index: i }) {
                hits[(w.kind == Kind::Crow) as usize] += 1;
                break;
            }
        }
    }
    assert!(hits == [6, 5], "{hits:?}");
}

/// Shots at the chest of standing deer in the open hit them, from every side and with every
/// weapon.
#[test]
fn a_good_shot_hits() {
    let Some((mut world, mut range, species, density)) = load("PA2.gmx") else { return };
    world.populate(&species, density.max(1.0), Licence { bucks: true, does: true });
    range.forest = Forest::new([]);
    let mut rand = Rand(3);
    let (mut hits, mut tried) = ([0; WEAPONS.len()], [0; WEAPONS.len()]);
    for (i, d) in world.deer.clone().into_iter().enumerate() {
        let w = i % WEAPONS.len();
        let mut from = add(d.position, turned([0.0, 0.0, 15.0], i as f64));
        from[1] = world.ground.as_ref().unwrap().height(from[0] * 8.0, from[2] * 8.0) / 8.0;
        world.sources[0].position = from;
        let eye = add(from, [0.0, 1.875, 0.0]);
        let chest = add(d.position, [0.0, d.scale * 0.85, 0.0]);
        let look = sub(chest, eye);
        let mut shots = WEAPONS[w].fire(eye, look, look, [0.0; 2], &mut rand);
        let mut struck = false;
        for _ in 0..200 {
            let impacts = range.fly(&mut world, &mut shots, 1.0 / 60.0, heading(look));
            struck |= impacts.iter().any(|h| matches!(h.what, Struck::Deer { .. }));
        }
        assert!(shots.is_empty());
        tried[w] += 1;
        hits[w] += struck as u32;
        assert_eq!(struck, world.deer.iter().any(|d| d.health < 1.0));
        for d in &mut world.deer {
            (d.health, d.state, d.bleeding) = (1.0, State::Forage, None);
        }
    }
    println!("{hits:?} of {tried:?}");
    assert!(hits.iter().zip(tried).all(|(&h, t)| t > 0 && h * 10 >= t * 8), "{hits:?} of {tried:?}");
}

#[test]
fn trunks_and_ground_stop_bullets() {
    let Some((mut world, range, ..)) = load("WA1.gmx") else { return };
    let mut rand = Rand(3);
    let (mut ground, mut trunk) = (0, 0);
    for i in 0..300 {
        let mut from = [2000.0 + i as f64 * 13.0, 0.0, 4000.0];
        from[1] = world.ground.as_ref().unwrap().height(from[0] * 8.0, from[2] * 8.0) / 8.0 + 1.875;
        let look = turned([0.0, -0.01, 1.0], i as f64);
        let mut shots = RIFLE_3006.fire(from, look, look, [0.0; 2], &mut rand);
        for _ in 0..600 {
            for hit in range.fly(&mut world, &mut shots, 1.0 / 60.0, i as f64) {
                match hit.what {
                    Struck::Ground => ground += 1,
                    Struck::Trunk => trunk += 1,
                    Struck::Deer { .. } | Struck::Wild { .. } => unreachable!(),
                }
            }
        }
        assert!(shots.is_empty());
    }
    assert!(ground > 100 && trunk > 20, "{ground} {trunk}");
}
