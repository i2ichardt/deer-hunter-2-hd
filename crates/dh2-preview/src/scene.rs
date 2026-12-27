//! Turns a map into things to draw: smooth ground, trees with depth, and the objects.

use crate::decks::Decks;
use crate::rooms::{House, Room};
use dh2_formats::catalog::Resource;
use dh2_formats::export::Game;
use dh2_formats::forest;
use dh2_formats::map::{self, CELL_SIZE, Map, SIZE};
use dh2_formats::texture::Texture;
use dh2_formats::trails::Paths;
use glam::{Vec2, Vec3};
use crate::grown;
use crate::tracks::{self, Kind};
use crate::trees::{self, Foliage, FOLIAGE};
use dh2_formats::pack;
use std::path::Path;

pub type Any<T> = Result<T, Box<dyn std::error::Error>>;

/// Points of the smoothed ground for each cell of the map, along each side.
pub const FINE: usize = 4;
pub const POINTS: usize = SIZE * FINE;
/// Every picture is brought to this size, so that they fit in one texture array.
pub const PICTURE: usize = 512;
/// The seed of what one can see through, which the shader knows.
const GLASS: f32 = 0.22;

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// Relative to the size of the plant; w is how much light reaches it.
    pub pos: [f32; 4],
    /// w is the material.
    pub normal: [f32; 4],
    /// Picture position, and position on the spray of leaves from -1 to 1.
    pub uv: [f32; 4],
}

/// The material of objects: see [`crate::trees`] for the others.
pub const OBJECT: f32 = 3.0;
/// The same with a fine picture of what it is made of on it: this and the picture's layer.
const CLOSE_UP: f32 = 1000.0;
/// Those pictures, in the order of the numbers in the models.
const FINES: [&str; 8] = ["Fine-Grain--5-0", "Fine-Siding--5-0", "Fine-Shingle--5-0", "Fine-Stone--5-0", "Fine-Metal--5-0", "Fine-Rings--5-0", "Fine-Bark--5-0", "Fine-Burlap--5-0"];

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Instance {
    pub pos: [f32; 3],
    pub size: f32,
    pub angle: f32,
    pub seed: f32,
    pub layer: f32,
    /// 1 for a plant that is mirrored, 2 for a vane and 3 for the wheel of a windmill. -1 for the
    /// hunter's truck, and -2 to -5 for its wheels.
    pub mirror: f32,
}

impl Instance {
    /// Whether the wind turns it. Such a thing is never where its corners say.
    pub fn turns(&self) -> bool {
        self.mirror > 1.5
    }
}

pub struct Scene {
    pub title: String,
    pub state: String,
    pub heights: Vec<f32>,
    /// Texture layer of each cell's ground.
    pub cells: Vec<u8>,
    /// Red, green, blue, alpha of each layer.
    pub layers: Vec<Vec<u8>>,
    pub vertices: Vec<Vertex>,
    /// The names of `objects`, and the layers of the fine pictures.
    pub names: Vec<String>,
    pub fines: [Option<usize>; FINES.len()],
    /// Range of `vertices` for each kind of plant, and how many of them are wood.
    pub kinds: Vec<(std::ops::Range<u32>, u32)>,
    /// How much of that wood shows from far, and from not so far.
    pub stout: Vec<[u32; 2]>,
    /// What takes the place of a kind's boughs close by. None for those that look the same.
    /// By the side of the tree, see [`grown::side_of`].
    pub close: Vec<Option<[std::ops::Range<u32>; grown::SIDES]>>,
    /// Layers that are sprays of leaves, not pictures of the game.
    pub sprays: std::ops::Range<usize>,
    /// The new version has more weather, and cards for the growth near the ground: the layers of
    /// its tall and short grass, green or dry, and of its shrubs.
    pub growth: Option<[usize; 2]>,
    /// The woods of this state have thick growth near the ground, litter of real leaves and trails:
    /// the layer that the trails show, if the map has any, and the first card of leaves that lie there.
    pub wild: Option<[f32; 2]>,
    /// The same for thick woods in winter: the layer that the trails show, and that of the leaves
    /// below the snow.
    pub winter: Option<[f32; 2]>,
    /// See [`dh2_formats::trails::Paths::field`], with [`POINTS`] along each side.
    pub trails: Vec<u8>,
    /// How high still water stands, and the first layer of what floats on it.
    water: Option<[f32; 2]>,
    /// Kinds of plants that one walks through.
    pub soft_kinds: Vec<bool>,
    /// How soft each picture of the ground is, from 0 to 1, for footprints.
    softness: Vec<f32>,
    /// How deep each kind of footprint is, pixel by pixel.
    pub prints: Vec<Vec<u8>>,
    pub plants: Vec<(usize, Instance)>,
    /// What the kinds of plants are called.
    pub kind_names: Vec<String>,
    /// Range of `vertices` and the instance of each object, in world units.
    pub objects: Vec<(std::ops::Range<u32>, Instance)>,
    pub truck: Option<(Vec2, f32)>,
    /// The largest building, and those that players can find: the middle, how it is turned, and the
    /// lowest and highest x and y of it before that. No grass grows through its floor.
    pub houses: Vec<(Vec2, f32, [Vec2; 2])>,
    /// The buildings that one can go into.
    pub rooms: Vec<Room>,
    /// What animals go around.
    pub walls: Vec<House>,
    /// The stairs and platforms that one can climb.
    pub decks: Option<Decks>,
    /// Rails and sills to lay a weapon on: the middle, which way one looks over it, and half of how
    /// far one can move along it.
    pub rests: Vec<(Vec3, f32, f32)>,
    /// The objects that are the inside of it, by place in `objects`.
    pub insides: Vec<usize>,
    /// Every object of the map by name: where it stands, and how it is turned.
    pub places: Vec<(String, Vec2, f32)>,
    /// The objects that are upright pictures, by name and place in `objects`. They are as wide as
    /// high, stand on the middle of their lower edge and look to -y before they are turned.
    pub flats: Vec<(String, usize)>,
    /// A tunnel in a hill: its middle, its turn, its corners and how high its floor is.
    pub hollow: Option<(Vec2, f32, [Vec2; 2], f32)>,
}

/// The game's files and a map, as [`crate::deer::Herd::new`] needs them too.
pub fn open(dir: &Path, name: &str) -> Any<(Game, Map)> {
    let map = pack::file(&dir.join(name).with_extension("gmx"), map::read)?.as_played();
    Ok((Game::open(dir)?, map))
}

/// Enlarges smoothly, and spreads the colours at the edges of cut-outs into the empty part so
/// that no magenta shows.
/// Several of them at once.
fn pictures(game: &mut Game, names: &[String]) -> Any<Vec<Vec<u8>>> {
    let all: Vec<Texture> = names.iter().map(|n| game.texture(n).cloned()).collect::<Any<_>>()?;
    Ok(std::thread::scope(|t| {
        let all: Vec<_> = all.iter().map(|p| t.spawn(move || picture(p))).collect();
        all.into_iter().map(|h| h.join().expect("a picture can't be made")).collect()
    }))
}

fn picture(t: &Texture) -> Vec<u8> {
    let (w, h) = (t.width as usize, t.height as usize);
    let mut p: Vec<[f32; 4]> = t.rgba().chunks(4).map(|c| [c[0], c[1], c[2], c[3]].map(f32::from)).collect();
    let solid = p.iter().all(|c| c[3] > 0.0);
    if !solid {
        let mut known: Vec<bool> = p.iter().map(|c| c[3] > 0.0).collect();
        for _ in 0..12 {
            let (old, before) = (p.clone(), known.clone());
            for y in 0..h {
                for x in 0..w {
                    if before[y * w + x] {
                        continue;
                    }
                    let (mut sum, mut n) = ([0.0; 3], 0.0);
                    for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                        let (a, b) = (x as i32 + dx, y as i32 + dy);
                        if a < 0 || b < 0 || a >= w as i32 || b >= h as i32 {
                            continue;
                        }
                        let i = b as usize * w + a as usize;
                        if before[i] {
                            (0..3).for_each(|k| sum[k] += old[i][k]);
                            n += 1.0;
                        }
                    }
                    if n > 0.0 {
                        p[y * w + x] = [sum[0] / n, sum[1] / n, sum[2] / n, 0.0];
                        known[y * w + x] = true;
                    }
                }
            }
        }
        for (c, k) in p.iter_mut().zip(known) {
            if !k {
                *c = [60.0, 60.0, 50.0, 0.0];
            }
        }
    }
    let weights = |f: f32| {
        let (f2, f3) = (f * f, f * f * f);
        [-0.5 * f3 + f2 - 0.5 * f, 1.5 * f3 - 2.5 * f2 + 1.0, -1.5 * f3 + 2.0 * f2 + 0.5 * f, 0.5 * f3 - 0.5 * f2]
    };
    // Ground wraps around; cut-outs and skins don't.
    let at = |v: i32, n: usize| if solid && w == h { v.rem_euclid(n as i32) as usize } else { v.clamp(0, n as i32 - 1) as usize };
    let mut out = Vec::with_capacity(PICTURE * PICTURE * 4);
    for y in 0..PICTURE {
        let sy = (y as f32 + 0.5) * h as f32 / PICTURE as f32 - 0.5;
        let wy = weights(sy - sy.floor());
        for x in 0..PICTURE {
            let sx = (x as f32 + 0.5) * w as f32 / PICTURE as f32 - 0.5;
            let wx = weights(sx - sx.floor());
            let mut c = [0.0; 4];
            for (j, wy) in wy.iter().enumerate() {
                for (i, wx) in wx.iter().enumerate() {
                    let q = p[at(sy.floor() as i32 + j as i32 - 1, h) * w + at(sx.floor() as i32 + i as i32 - 1, w)];
                    (0..4).for_each(|k| c[k] += q[k] * wx * wy);
                }
            }
            out.extend(c.map(|v| v.clamp(0.0, 255.0) as u8));
        }
    }
    out
}

/// Corners with normals that are smooth across gentle edges and sharp across hard ones.
/// How large the upright pictures are: the targets of the range, next to a hunter whose eyes are
/// 22 high.
const FLAT: f32 = 30.0;

fn upright() -> Vec<Vertex> {
    let corner = |(x, z): (f32, f32)| Vertex { pos: [x - 0.5, 0.0, z, 1.0], normal: [0.0, -1.0, 0.0, OBJECT], uv: [x, 1.0 - z, 0.0, 0.0] };
    [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(corner).to_vec()
}

/// `fines`: the layer of each fine picture that there is.
fn object(m: &dh2_formats::model::Model, scale: f32, fines: &[Option<usize>]) -> Vec<Vertex> {
    let p = |i: u16| Vec3::from(m.vertices[i as usize]) * scale;
    let faces: Vec<Vec3> = m
        .triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.vertices.map(p);
            (b - a).cross(c - a)
        })
        .collect();
    let mut around = vec![Vec::new(); m.vertices.len()];
    for (i, t) in m.triangles.iter().enumerate() {
        t.vertices.iter().for_each(|&v| around[v as usize].push(i));
    }
    let mut all = Vec::new();
    for (i, t) in m.triangles.iter().enumerate() {
        let own = faces[i].normalize_or(Vec3::Z);
        for k in 0..3 {
            let near = around[t.vertices[k] as usize].iter().map(|&j| faces[j]);
            let n: Vec3 = near.filter(|f| f.normalize_or(Vec3::Z).dot(own) > 0.7).sum();
            let (n, v) = (n.normalize_or(own), p(t.vertices[k]));
            let close = m.fine.get(i).zip((t.unknown as usize).checked_sub(1).and_then(|f| *fines.get(f)?));
            let (material, [u, v_]) = close.map_or((OBJECT, [0.0; 2]), |(at, layer)| (CLOSE_UP + layer as f32, at[k]));
            all.push(Vertex { pos: [v.x, v.y, v.z, 1.0], normal: [n.x, n.y, n.z, material], uv: [t.uv[k][0], t.uv[k][1], u, v_] });
        }
    }
    all
}

/// Rounds off the ground, which the game draws with flat triangles 32 feet wide.
fn smooth(h: &[f32]) -> Vec<f32> {
    let at = |x: i32, y: i32| h[y.clamp(0, SIZE as i32 - 1) as usize * SIZE + x.clamp(0, SIZE as i32 - 1) as usize];
    let w = dh2_formats::map::spline;
    let mut out = Vec::with_capacity(POINTS * POINTS);
    for y in 0..POINTS {
        let wy = w((y % FINE) as f32 / FINE as f32);
        for x in 0..POINTS {
            let wx = w((x % FINE) as f32 / FINE as f32);
            let mut v = 0.0;
            for (j, wy) in wy.iter().enumerate() {
                for (i, wx) in wx.iter().enumerate() {
                    v += at((x / FINE) as i32 + i as i32 - 1, (y / FINE) as i32 + j as i32 - 1) * wx * wy;
                }
            }
            out.push(v);
        }
    }
    out
}

/// Levels the ground around a building whose steps begin on it: `reach` feet from its middle, and less farther out.
fn level(heights: &mut [f32], at: Vec2, reach: f32) {
    let step = CELL_SIZE / FINE as f32;
    let near = |v: f32| ((v / step).round().max(0.0) as usize).min(POINTS - 1);
    let base = heights[near(at.y) * POINTS + near(at.x)];
    let far = reach * 2.2 * 4.0;
    for j in near(at.y - far)..=near(at.y + far) {
        for i in near(at.x - far)..=near(at.x + far) {
            let t = ((Vec2::new(i as f32, j as f32) * step).distance(at) / 4.0 / reach - 1.0).clamp(0.0, 1.0);
            let h = &mut heights[j * POINTS + i];
            *h += (base - *h) * (1.0 - t * t * (3.0 - 2.0 * t));
        }
    }
}

/// Shapes the banks of a stream where a trestle crosses it. They are steeper than the squares of a map
/// can be: from the bed up to the rails, `BANK` feet high, within twenty feet.
fn banks(heights: &mut [f32], at: Vec2, angle: f32) {
    const BANK: f32 = 8.5;
    let part = |a: f32, b: f32, v: f32| {
        let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let step = CELL_SIZE / FINE as f32;
    let near = |v: f32| ((v / step).round().max(0.0) as usize).min(POINTS - 1);
    let bed = heights[near(at.y) * POINTS + near(at.x)];
    let reach = 130.0 * 4.0;
    for j in near(at.y - reach)..=near(at.y + reach) {
        for i in near(at.x - reach)..=near(at.x + reach) {
            // In feet, along the rails and along the stream.
            let q = Vec2::from_angle(-angle).rotate(Vec2::new(i as f32, j as f32) * step - at) / 4.0;
            let (x, y) = (q.x.abs(), q.y.abs());
            let share = (1.0 - part(24.0, 85.0, y)) * (1.0 - part(56.0, 120.0, x));
            let h = &mut heights[j * POINTS + i];
            *h += (bed + 4.0 * BANK * ((x - 12.0) / 20.0).clamp(0.0, 1.0) - *h) * share;
        }
    }
}

/// The sheet with the side twigs of the boughs on another.
fn near_sheet(name: &str) -> String {
    format!("{name}_near")
}

/// The sheets for the grass and the shrubs near the ground.
/// Its first card is wood that is cut across.
const ENDS: &str = "wood";
/// Leaves that lie on the ground.
/// By [`region`], from 1.
const LEAVES: [&str; 5] = ["leaves_mi", "leaves_ga", "leaves_la", "leaves_tx", "leaves_or"];
/// What floats on still water: duckweed, needles, less duckweed and more needles. In Oregon it is only
/// leaves of maples, few and more.
fn afloat(state: &str) -> &'static str {
    if state == "OR" { "water_or" } else { "water_la" }
}

/// The states with thick woods and no snow, by the number that the shader knows them by.
pub fn region(state: &str) -> usize {
    match state {
        "GA" => 2,
        "LA" => 3,
        "TX" => 4,
        "OR" => 5,
        _ => 1,
    }
}

fn growth_sheets(state: &str, winter: bool, thick: bool) -> [&'static str; 2] {
    if thick && winter {
        return if state == "PA" { ["low_pa", "low_pa_more"] } else { ["low_wa", "twigs_frost"] };
    }
    if thick {
        return [["low_mi", "low_mi_more"], ["low_ga", "low_ga_more"], ["low_la", "low_la_more"], ["low_tx", "low_tx_more"], ["low_or", "low_or_more"]][region(state) - 1];
    }
    [if state == "GA" { "grass_green" } else { "grass_dry" }, if winter { "twigs_frost" } else { "twigs" }]
}

impl Scene {
    pub fn load(game: &mut Game, map: &Map, name: &str) -> Any<Scene> {
        let mut heights = smooth(&map.heights);
        for o in map.objects.iter().filter(|o| o.name.starts_with("Object-Trestle-")) {
            banks(&mut heights, Vec2::from(o.position), o.angle);
        }
        for o in map.objects.iter().filter(|o| o.name.starts_with("Object-Bunkhouse-")) {
            level(&mut heights, Vec2::from(o.position), 28.0);
        }
        let mut s = Scene {
            title: map.property("DH2-MapName").unwrap_or(name).into(),
            state: map.property("DH2-StateName").unwrap_or("").to_uppercase(),
            heights,
            cells: Vec::new(),
            layers: Vec::new(),
            vertices: Vec::new(),
            names: Vec::new(),
            fines: [None; FINES.len()],
            kinds: Vec::new(),
            stout: Vec::new(),
            close: Vec::new(),
            sprays: 0..0,
            growth: None,
            wild: None,
            winter: None,
            trails: Vec::new(),
            water: None,
            soft_kinds: Vec::new(),
            softness: Vec::new(),
            prints: Vec::new(),
            plants: Vec::new(),
            kind_names: map.plants.clone(),
            objects: Vec::new(),
            places: map.objects.iter().map(|o| (o.name.clone(), Vec2::from(o.position), o.angle)).collect(),
            houses: Vec::new(),
            rooms: Vec::new(),
            walls: Vec::new(),
            decks: None,
            rests: Vec::new(),
            insides: Vec::new(),
            truck: None,
            flats: Vec::new(),
            hollow: None,
        };
        let parts = pack::parts(game.dir())?;
        let roofs = pack::roofs(game.dir())?;
        let tunnels = pack::tunnels(game.dir())?;
        let mut lights = pack::lights(game.dir())?;
        let decks = pack::decks(game.dir())?;
        let rests = pack::rests(game.dir())?;
        let whole = |n: &String| std::iter::once(n.clone()).chain(parts.get(n).into_iter().flatten().map(|p| p.model.clone())).collect::<Vec<_>>();
        let models: std::collections::BTreeSet<String> = map.objects.iter().flat_map(|o| whole(&o.name)).collect();
        let skins_of = |g: &Game| models.iter().filter_map(|n| Some(g.model(n).ok()?.2)).collect::<Vec<_>>();
        let ahead: Vec<String> = map.textures.iter().chain(&map.plants).cloned().chain(skins_of(game)).collect();
        game.read_ahead(&ahead);
        s.layers = pictures(game, &map.textures)?;
        s.cells = map.cells.iter().map(|c| c.texture.clamp(0, map.textures.len() as i16 - 1) as u8).collect();
        s.sprays = s.layers.len()..s.layers.len() + FOLIAGE.len();
        s.layers.extend(std::thread::scope(|t| FOLIAGE.map(|f| t.spawn(move || trees::spray(f))).map(|h| h.join().expect("a spray can't be drawn"))));
        let first_plant = s.layers.len();
        let grown = pack::plants(game.dir())?;
        let winter = matches!(s.state.as_str(), "PA" | "WA");
        // Only the maps with thick woods have more plants than the original could.
        let thick = !map.more.is_empty();
        let wild = thick && !winter;
        // The cards come after the plants' own pictures and the skins, whose layers count on.
        let mut cards: Vec<Vec<u8>> = Vec::new();
        let mut sheets: Vec<(String, [f32; 3], usize)> = Vec::new();
        let dir = game.dir().join("cards");
        let mut names: Vec<String> = Vec::new();
        for g in map.plants.iter().filter_map(|n| grown.get(n)) {
            let own = [Some(g.cards.clone()), g.snowy.clone().filter(|_| winter)];
            let near = own.clone().map(|n| n.filter(|_| g.form == pack::Form::Spruce).map(|n| near_sheet(&n)));
            names.extend(own.into_iter().chain(near).flatten());
            if let Some((bark, _)) = &g.wood {
                names.extend([bark.clone(), ENDS.into()]);
            }
            names.extend(g.drape.iter().map(|d| d.0.clone()));
        }
        if !grown.is_empty() {
            names.extend(growth_sheets(&s.state, winter, thick).map(String::from));
            names.extend(wild.then(|| LEAVES[region(&s.state) - 1].into()));
            names.extend(map.water.map(|_| afloat(&s.state).into()));
        }
        names.sort();
        names.dedup();
        let read: Vec<_> = std::thread::scope(|t| {
            let all: Vec<_> = names.iter().map(|n| (n, dir.join(n).with_extension("png"))).map(|(n, p)| (n, t.spawn(move || pack::png(&p).map_err(|e| e.to_string())))).collect();
            all.into_iter().map(|(n, h)| Ok((n.clone(), h.join().map_err(|_| "a sheet can't be read")??))).collect::<Any<Vec<_>>>()
        })?;
        let mut sheet = |name: &str, tint: [f32; 3]| -> Any<usize> {
            if let Some(s) = sheets.iter().find(|s| s.0 == name && s.1 == tint) {
                return Ok(s.2);
            }
            let Some((w, h, p)) = read.iter().find(|r| r.0 == name).map(|r| &r.1) else { return Err(format!("the sheet {name} is missing").into()) };
            let (w, h) = (*w, *h);
            if w != h || (w as usize) < PICTURE * 2 {
                return Err(format!("the sheet {name} is too small").into());
            }
            sheets.push((name.into(), tint, cards.len()));
            cards.extend(grown::cut(w as usize, p, tint));
            Ok(cards.len() - grown::EACH)
        };
        let mut built = Vec::new();
        let mut largest: Option<(Vec2, f32, [Vec2; 2])> = None;
        // Every object, and after it whatever belongs to it.
        let things: Vec<(&dh2_formats::map::Object, Option<&pack::Part>)> = map.objects.iter().flat_map(|o| std::iter::once((o, None)).chain(parts.get(&o.name).into_iter().flatten().map(move |p| (o, Some(p))))).collect();
        let different: std::collections::BTreeSet<&String> = things.iter().map(|(o, part)| part.map_or(&o.name, |p| &p.model)).collect();
        let first_card = first_plant + map.plants.len() + different.len() + FINES.len();
        for (i, name) in map.plants.iter().enumerate() {
            let Some(g) = grown.get(name) else { continue };
            let mut both = |name: &dyn Fn(&str) -> String| -> Any<(usize, usize)> {
                let plain = sheet(&name(&g.cards), g.tint)?;
                let snowy = match &g.snowy {
                    Some(n) if winter => sheet(&name(n), g.tint)?,
                    _ => plain,
                };
                // The one with snow has to come later.
                Ok(if snowy < plain { (first_card + snowy, 0) } else { (first_card + plain, snowy - plain) })
            };
            let (layer, snow) = both(&|n| n.into())?;
            let near = if g.form == pack::Form::Spruce { Some(both(&near_sheet)?) } else { None };
            let bark = match &g.wood {
                Some((bark, which)) => Some([first_card + sheet(bark, [1.0; 3])? + which % grown::EACH, first_card + sheet(ENDS, [1.0; 3])?]),
                None => None,
            };
            let moss = match &g.drape {
                Some((n, _)) => first_card + sheet(n, [1.0; 3])?,
                None => layer,
            };
            built.push((i, g, layer, snow, near, bark, moss));
        }
        if !grown.is_empty() {
            let soft = |n: &String| match () {
                _ if n.contains("ThinSnow") => 0.55,
                _ if n.contains("Snow") => 1.0,
                _ if n.contains("Track") || n.contains("Trail") || n.contains("Clay") => 0.5,
                _ if n.contains("Bed") => 0.7,
                _ if n.contains("Field") => 0.12,
                _ => 0.2,
            };
            s.softness = map.textures.iter().map(soft).collect();
            s.prints = Kind::ALL
                .map(|k| {
                    let read = || -> Any<Vec<u8>> {
                        let (w, h, p) = pack::png(&game.dir().join("tracks").join(k.file()))?;
                        if [w, h] != [tracks::PICTURE as u32; 2] {
                            return Err("a footprint has the wrong size".into());
                        }
                        Ok(p.chunks(4).map(|c| 255 - c[0]).collect())
                    };
                    read().unwrap_or_else(|e| {
                        eprintln!("{e}");
                        vec![0; tracks::PICTURE * tracks::PICTURE]
                    })
                })
                .into();
            let [grass, shrubs] = growth_sheets(&s.state, winter, thick);
            let (grass, shrubs) = (sheet(grass, [1.0; 3])?, sheet(shrubs, [1.0; 3])?);
            s.growth = Some([first_card + grass, first_card + shrubs]);
            if wild {
                s.wild = Some([map.textures.len() as f32 - 1.0, (first_card + sheet(LEAVES[region(&s.state) - 1], [1.0; 3])?) as f32]);
            }
            if let Some(level) = map.water {
                s.water = Some([level, (first_card + sheet(afloat(&s.state), [1.0; 3])?) as f32]);
            }
            if thick && winter {
                let find = |part: &str| map.textures.iter().position(|t| t.contains(part)).unwrap_or(0) as f32;
                s.winter = Some([find("Track"), find("UnderSnow")]);
            }
            if thick {
                s.trails = Paths::new(&map.trails).field(&map.trails, POINTS);
            }
        }
        s.soft_kinds = map.plants.iter().map(|n| grown.get(n).is_some_and(|g| g.soft)).collect();
        let mut sizes = Vec::new();
        let mut portraits = Vec::new();
        let mut flat = Vec::new();
        for name in &map.plants {
            flat.push(match (game.catalog.find(name).map(|i| i.resource.clone()), game.texture(name)) {
                (Some(Resource::Texture(c)), Ok(t)) => Some((c.outline, t.clone())),
                _ => None,
            });
        }
        // All of them grow at once, which makes a hunt start sooner.
        let first_spray = s.sprays.start;
        let made: Vec<_> = std::thread::scope(|threads| {
            let grow = |(i, one): (usize, &Option<([f32; 4], Texture)>)| {
                let (outline, t) = one.as_ref()?;
                let p = picture(t);
                let foliage = Foliage::of(&map.plants[i]);
                let seed = i as u32 * 77 + 5;
                let (corners, wood, close) = match built.iter().find(|b| b.0 == i) {
                    Some(&(_, g, layer, snow, near, bark, moss)) => grown::plant(&p, *outline, g, layer, snow, near, bark, moss, seed),
                    None => {
                        let (corners, wood) = trees::plant(&p, *outline, foliage, first_spray + foliage as usize, seed);
                        (corners, wood, grown::Near::default())
                    }
                };
                Some((*outline, (t.width, t.height), p, corners, wood, close))
            };
            let all: Vec<_> = flat.iter().enumerate().map(|one| threads.spawn(move || grow(one))).collect();
            all.into_iter().map(|h| h.join().expect("a plant can't grow")).collect()
        });
        for (i, one) in made.into_iter().enumerate() {
            let start = s.vertices.len() as u32;
            let (outline, whole, p, corners, wood, close) = match one {
                Some(one) => one,
                None => {
                    s.layers.push(vec![0; PICTURE * PICTURE * 4]);
                    s.kinds.push((start..start, 0));
                    s.stout.push([0; 2]);
                    s.close.push(None);
                    sizes.push((0, 0));
                    continue;
                }
            };
            sizes.push(whole);
            if built.iter().any(|b| b.0 == i) {
                portraits.push((s.layers.len(), start as usize..start as usize + corners.len(), outline[2]));
            }
            s.vertices.extend(corners);
            let end = s.vertices.len() as u32;
            s.kinds.push((start..end, wood));
            // The trees that are built by `trees.rs` don't say.
            s.stout.push(if close.stout[1] > 0 { close.stout } else { [wood; 2] });
            let first = |k: usize| end + if k == 0 { 0 } else { close.ends[k - 1] };
            s.close.push((!close.corners.is_empty()).then(|| std::array::from_fn(|k| first(k)..first(k + 1))));
            s.vertices.extend(close.corners);
            s.layers.push(p);
        }
        for p in forest::plant(map, &game.kinds(map), forest::DETAIL) {
            let [x, y] = p.position();
            let seed = p.variation as f32 / 255.0;
            s.plants.push((
                p.kind,
                Instance {
                    pos: [x, y, s.ground(x, y)],
                    size: p.width_and_height(sizes[p.kind])[1],
                    angle: (seed * 7.0 + (p.x as f32) * 0.37) % std::f32::consts::TAU,
                    seed,
                    layer: (first_plant + p.kind) as f32,
                    mirror: p.mirrored as u8 as f32,
                },
            ));
        }
        // Fine pictures come first, since the corners name their layers.
        let mut skins: Vec<String> = FINES.iter().filter(|n| game.catalog.find(n).is_some()).map(|n| n.to_string()).collect();
        let fines = FINES.map(|n| skins.iter().position(|s| s == n).map(|i| first_plant + map.plants.len() + i));
        // Rocks and the like stand on a map in hundreds, in a few sizes: each is stored once.
        let mut stored: std::collections::HashMap<(&String, u32), (std::ops::Range<u32>, f32)> = std::collections::HashMap::new();
        s.fines = fines;
        for (o, part) in things {
            let name = part.map_or(&o.name, |p| &p.model);
            if let Some((r, layer)) = stored.get(&(name, o.scale.to_bits())) {
                let [x, y] = o.position;
                let i = Instance { pos: [x, y, s.ground(x, y) + o.height], size: 1.0, angle: o.angle, seed: 0.5, layer: *layer, mirror: 0.0 };
                s.names.push(name.clone());
                s.objects.push((r.clone(), i));
                continue;
            }
            let (mesh, skin) = match game.model(name) {
                Ok((m, scale, skin)) => (object(&m, scale * o.scale, &fines), skin),
                Err(_) => {
                    let first = match game.catalog.find(name).map(|i| &i.resource) {
                        Some(Resource::Model(all)) => all.first().map(|f| f.item.clone()),
                        _ => None,
                    };
                    let Some(skin) = first.filter(|n| game.texture(n).is_ok()) else {
                        eprintln!("{} can't be shown", o.name);
                        continue;
                    };
                    s.flats.push((o.name.clone(), s.objects.len()));
                    (upright(), skin)
                }
            };
            let layer = match skins.iter().position(|s| *s == skin) {
                Some(i) => i,
                None => {
                    skins.push(skin);
                    skins.len() - 1
                }
            };
            let start = s.vertices.len() as u32;
            let (low, high) = mesh.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), v| (a.min(Vec2::new(v.pos[0], v.pos[1])), b.max(Vec2::new(v.pos[0], v.pos[1]))));
            let area = |[a, b]: [Vec2; 2]| (b - a).element_product();
            let house = (Vec2::from(o.position), o.angle, [low, high]);
            if part.is_some() {
            } else if rests.contains_key(name) {
                s.houses.push(house);
                if !parts.contains_key(name) {
                    s.walls.push(House::of(house.0, house.1, house.2));
                }
            } else if (high - low).min_element() > 50.0 && largest.is_none_or(|h| area(h.2) < area(house.2)) {
                largest = Some(house);
            }
            let [x, y] = o.position;
            let inside = part.is_some_and(|p| p.inside);
            if let Some(roof) = roofs.get(name) {
                let mut room = Room::new(Vec2::from(o.position), o.angle, s.ground(x, y) + o.height, roof.map(|v| v * o.scale));
                if let Some(mut light) = lights.remove(name) {
                    light.holes.iter_mut().flatten().flatten().chain(light.lamps.iter_mut().flat_map(|l| &mut l[..3])).for_each(|v| *v *= o.scale);
                    room.light = light;
                }
                s.rooms.push(room);
            }
            for r in rests.get(name).into_iter().flatten() {
                let at = (Vec2::from(o.position) + Vec2::from_angle(o.angle).rotate(Vec2::new(r[0], r[1]) * o.scale)).extend(s.ground(x, y) + o.height + r[2] * o.scale);
                s.rests.push((at, o.angle + r[3], r[4] * o.scale));
            }
            if let Some(all) = decks.get(name) {
                let pieces = all.iter().map(|c| c.map(|p| Vec3::from(p) * o.scale)).collect();
                let more = Decks::new(Vec2::from(o.position), o.angle, s.ground(x, y) + o.height, pieces);
                match &mut s.decks {
                    Some(d) => d.add(more),
                    None => s.decks = Some(more),
                }
            }
            if let Some(room) = s.rooms.last_mut().filter(|_| inside || roofs.contains_key(name)) {
                room.add(&mesh, inside);
                if let Some([a, b, c, d]) = tunnels.get(name).map(|t| t.map(|v| v * o.scale)) {
                    // Animals go around the rock, not only around what is hollow in it.
                    s.walls.push(House::of(house.0, house.1, house.2));
                    room.cover = [Vec2::new(a, b), Vec2::new(c, d)];
                    room.walls = room.cover;
                    room.tunnel = true;
                    s.hollow = Some((room.at, o.angle, room.cover, room.base));
                }
            }
            if inside {
                s.insides.push(s.objects.len());
            }
            s.vertices.extend(mesh);
            if o.name.contains("Truck") && s.truck.is_none() {
                s.truck = Some((Vec2::new(x, y), o.angle));
            }
            let layer = (first_plant + map.plants.len() + layer) as f32;
            let size = if s.flats.last().is_some_and(|f| f.1 == s.objects.len()) { FLAT } else { 1.0 };
            let (at, turn) = part.map_or(([0.0; 3], 0.0), |p| (p.at.map(|v| v * o.scale), p.turn));
            // Tyres sink in, most of all in snow.
            let sunk = if s.growth.is_none() || !o.name.contains("Truck") { 0.0 } else if matches!(s.state.as_str(), "PA" | "WA") { 1.0 } else { 0.45 };
            let aside = Vec2::from_angle(o.angle).rotate(Vec2::new(at[0], at[1]));
            let i = Instance { pos: [x + aside.x, y + aside.y, s.ground(x, y) + o.height + at[2] - sunk], size, angle: o.angle + turn, seed: if inside { 0.1 } else if part.is_some_and(|p| p.glass) { GLASS } else if part.is_none_or(|p| p.snow) { 0.5 } else { 0.0 }, layer, mirror: part.map_or(0.0, |p| if p.wind > 0 { p.wind as f32 + 1.0 } else { 0.0 }) };
            let mut i = i;
            if s.growth.is_some() && s.truck == Some((Vec2::new(x, y), o.angle)) && name.contains("Truck") {
                let wheels = s.names.iter().filter(|n| n.contains("TruckWheel")).count();
                i.mirror = if name.contains("TruckWheel") { -2.0 - wheels as f32 } else { -1.0 };
            }
            let plain = part.is_none() && ![parts.contains_key(name), rests.contains_key(name), roofs.contains_key(name), decks.contains_key(name)].contains(&true) && size == 1.0;
            if plain && !o.name.contains("Truck") {
                stored.insert((name, o.scale.to_bits()), (start..s.vertices.len() as u32, layer));
            }
            s.names.push(name.clone());
            s.objects.push((start..s.vertices.len() as u32, i));
        }
        s.houses.extend(largest);
        s.walls.extend(s.rooms.iter().filter(|r| r.walls[0] != r.walls[1] && !r.tunnel).map(House::new));
        s.layers.extend(pictures(game, &skins)?);
        if s.growth.is_some() {
            s.layers.resize(first_card, vec![128; PICTURE * PICTURE * 4]);
            s.layers.append(&mut cards);
            let (vertices, layers) = (&s.vertices, &s.layers);
            let drawn: Vec<_> = std::thread::scope(|t| {
                let all: Vec<_> = portraits.into_iter().map(|(layer, r, base)| (layer, t.spawn(move || grown::portrait(&vertices[r], layers, base, winter)))).collect();
                all.into_iter().filter_map(|(layer, h)| Some((layer, h.join().ok()?))).collect()
            });
            drawn.into_iter().for_each(|(layer, p)| s.layers[layer] = p);
        }
        Ok(s)
    }

    /// How soft the ground is at a place.
    pub fn soft(&self, at: Vec2) -> f32 {
        let [x, y] = [at.x, at.y].map(|v| ((v / CELL_SIZE) as usize).min(SIZE - 1));
        self.softness.get(self.cells[y * SIZE + x] as usize).copied().unwrap_or(0.0)
    }

    /// The lowest and the highest ground in a square of twice this width.
    pub fn heights_near(&self, middle: glam::Vec2, half: f32) -> (f32, f32) {
        let point = |v: f32| (v * FINE as f32 / CELL_SIZE).clamp(0.0, (POINTS - 1) as f32);
        let side = |v: f32| point(v - half) as usize..=point(v + half).ceil() as usize;
        side(middle.y).flat_map(|j| side(middle.x).map(move |i| self.heights[j * POINTS + i])).fold((f32::MAX, f32::MIN), |(a, b), h| (a.min(h), b.max(h)))
    }

    /// The nearest building that one can go into.
    pub fn room(&self, at: Vec2) -> Option<&Room> {
        self.rooms.iter().min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)))
    }

    /// The nearest building through whose floor no grass grows.
    pub fn house(&self, at: Vec2) -> Option<(Vec2, f32, [Vec2; 2])> {
        self.houses.iter().min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at))).copied()
    }

    /// Where the feet are: on the ground, or on a floor.
    pub fn floor(&self, x: f32, y: f32) -> f32 {
        self.ground(x, y) + self.room(Vec2::new(x, y)).map_or(0.0, |r| r.floor(Vec2::new(x, y)))
    }

    /// How high the water stands at a place. None where it is dry.
    pub fn water(&self, x: f32, y: f32) -> Option<f32> {
        self.water.map(|w| w[0]).filter(|&w| w > self.ground(x, y))
    }

    /// How high it is on this map, and the first layer of what floats on it.
    pub fn level(&self) -> Option<[f32; 2]> {
        self.water
    }

    pub fn ground(&self, x: f32, y: f32) -> f32 {
        let hill = self.hill(x, y);
        // A hill doesn't fill the tunnel in it.
        match &self.hollow {
            Some((at, angle, [low, high], floor)) if hill > *floor => {
                let q = Vec2::from_angle(-angle).rotate(Vec2::new(x, y) - *at);
                if q.cmpgt(*low).all() && q.cmplt(*high).all() { *floor } else { hill }
            }
            _ => hill,
        }
    }

    fn hill(&self, x: f32, y: f32) -> f32 {
        let last = (POINTS - 2) as f32;
        let (x, y) = ((x * FINE as f32 / CELL_SIZE).clamp(0.0, last), (y * FINE as f32 / CELL_SIZE).clamp(0.0, last));
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - j as f32);
        let h = |i: usize, j: usize| self.heights[j * POINTS + i];
        (h(i, j) * (1.0 - fx) + h(i + 1, j) * fx) * (1.0 - fy) + (h(i, j + 1) * (1.0 - fx) + h(i + 1, j + 1) * fx) * fy
    }
}
