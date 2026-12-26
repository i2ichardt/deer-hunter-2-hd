//! Writes maps and models as OBJ files with PNG pictures, which any 3D program opens.

use crate::catalog::{Catalog, Resource};
use crate::forest::{self, Kind};
use crate::map::{Map, CELL_SIZE, SIZE};
use crate::{model, pack, texture};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

type Any<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// The game's folder and what has been loaded from it.
pub struct Game {
    dir: PathBuf,
    pub catalog: Catalog,
    /// Pictures of each texture file, by where they start.
    textures: BTreeMap<String, BTreeMap<u32, texture::Texture>>,
}

impl Game {
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn open(dir: &Path) -> Any<Game> {
        let catalog = pack::catalog(dir)?;
        Ok(Game { dir: dir.into(), catalog, textures: BTreeMap::new() })
    }

    pub fn texture(&mut self, name: &str) -> Any<&texture::Texture> {
        let Some(Resource::Texture(t)) = self.catalog.find(name).map(|i| &i.resource) else {
            return Err(format!("no texture is called {name}").into());
        };
        let (file, offset) = (t.file.clone(), t.offset);
        if !self.textures.contains_key(&file) {
            let all = if pack::is_new(&self.dir) {
                BTreeMap::from([(0, pack::texture(&self.dir.join(&file))?)])
            } else {
                let all = pack::file(&self.dir.join("Resources").join(&file), texture::read_with_offsets)?;
                all.into_iter().map(|(o, t)| (o as u32, t)).collect()
            };
            self.textures.insert(file.clone(), all);
        }
        self.textures[&file].get(&offset).ok_or_else(|| format!("{name} isn't in {file}").into())
    }

    /// Reads the pictures of the new version that will be needed, several at once. Whatever can't
    /// be read is left for [`Game::texture`] to complain about.
    pub fn read_ahead(&mut self, names: &[String]) {
        if !pack::is_new(&self.dir) {
            return;
        }
        let file = |n: &String| match &self.catalog.find(n)?.resource {
            Resource::Texture(t) => Some(t.file.clone()),
            _ => None,
        };
        let mut files: Vec<String> = names.iter().filter_map(file).filter(|f| !self.textures.contains_key(f)).collect();
        files.sort();
        files.dedup();
        let dir = &self.dir;
        let read: Vec<_> = std::thread::scope(|t| {
            let all: Vec<_> = files.iter().map(|f| t.spawn(move || pack::texture(&dir.join(f)).ok())).collect();
            all.into_iter().map(|h| h.join().ok().flatten()).collect()
        });
        for (f, t) in files.into_iter().zip(read) {
            if let Some(t) = t {
                self.textures.insert(f, BTreeMap::from([(0, t)]));
            }
        }
    }

    /// A model's mesh and the names of its texture.
    pub fn model(&self, name: &str) -> Any<(model::Model, f32, String)> {
        let Some(Resource::Model(frames)) = self.catalog.find(name).map(|i| &i.resource) else {
            return Err(format!("no model is called {name}").into());
        };
        let role = |r: &str| frames.iter().find(|f| f.role == r).ok_or(format!("{name} has no {r}"));
        let mesh = role("3drep static")?;
        let Some(Resource::Mesh { file }) = self.catalog.find(&mesh.item).map(|i| &i.resource) else {
            return Err(format!("no mesh is called {}", mesh.item).into());
        };
        let folder = if pack::is_new(&self.dir) { self.dir.clone() } else { self.dir.join("Resources") };
        let m = pack::file(&folder.join(file), model::read)?;
        Ok((m, mesh.scale, role("skin")?.item.clone()))
    }

    /// The sizes of a map's plants.
    pub fn kinds(&self, map: &Map) -> Vec<Option<Kind>> {
        let grown = crate::pack::plants(&self.dir).unwrap_or_default();
        let kind = |n: &String| match &self.catalog.find(n)?.resource {
            Resource::Texture(t) => Some(Kind { scale: t.scale, min: t.min, max: t.max, wet: grown.get(n).and_then(|g| g.wet) }),
            _ => None,
        };
        map.plants.iter().map(kind).collect()
    }
}

pub fn png(path: &Path, w: u32, h: u32, rgba: &[u8]) -> Any<()> {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), w, h);
    e.set_color(png::ColorType::Rgba);
    e.write_header()?.write_image_data(rgba)?;
    Ok(())
}

/// Collects faces by material. Coordinates are x, y on the ground and z up.
#[derive(Default)]
struct Obj {
    corners: String,
    count: usize,
    faces: BTreeMap<String, String>,
}

impl Obj {
    fn face(&mut self, material: &str, corners: &[([f32; 3], [f32; 2])]) {
        let f = self.faces.entry(material.into()).or_default();
        f.push('f');
        for (p, uv) in corners {
            self.count += 1;
            let _ = writeln!(self.corners, "v {} {} {}\nvt {} {}", p[0], p[1], p[2], uv[0], 1.0 - uv[1]);
            let _ = write!(f, " {0}/{0}", self.count);
        }
        f.push('\n');
    }

    fn write(self, game: &mut Game, path: &Path) -> Any<()> {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let mut obj = format!("mtllib {stem}.mtl\n{}", self.corners);
        let mut mtl = String::new();
        for (name, faces) in self.faces {
            let t = game.texture(&name)?;
            // Many programs stumble over spaces and dashes in these names.
            let name = name.split("--").next().unwrap_or(&name).replace([' ', '-'], "_");
            let file = format!("{name}.png");
            png(&path.with_file_name(&file), t.width, t.height, &t.rgba())?;
            let _ = write!(obj, "usemtl {name}\n{faces}");
            let _ = write!(mtl, "newmtl {name}\nKd 1 1 1\nmap_Kd {file}\nmap_d {file}\n");
        }
        std::fs::write(path.with_extension("mtl"), mtl)?;
        Ok(std::fs::write(path, obj)?)
    }
}

/// Height of the ground at a point, on the two triangles of its cell.
pub fn ground(map: &Map, x: f32, y: f32) -> f32 {
    let (cx, cy) = ((x / CELL_SIZE) as usize, (y / CELL_SIZE) as usize);
    let (cx, cy) = (cx.min(SIZE - 2), cy.min(SIZE - 2));
    let (fx, fy) = (x / CELL_SIZE - cx as f32, y / CELL_SIZE - cy as f32);
    let h = |x: usize, y: usize| map.heights[y * SIZE + x];
    let (a, b, c, d) = (h(cx, cy), h(cx + 1, cy), h(cx, cy + 1), h(cx + 1, cy + 1));
    if fx + fy < 1.0 {
        a + (b - a) * fx + (c - a) * fy
    } else {
        d + (c - d) * (1.0 - fx) + (b - d) * (1.0 - fy)
    }
}

/// Writes a whole map, or the part of it within `radius` cells of a point.
pub fn map(game: &mut Game, map: &Map, around: Option<([f32; 2], f32)>, path: &Path) -> Any<usize> {
    let near = |x: f32, y: f32| around.is_none_or(|(p, r)| (x - p[0]).abs().max((y - p[1]).abs()) < r * CELL_SIZE);
    let mut obj = Obj::default();
    for y in 0..SIZE - 1 {
        for x in 0..SIZE - 1 {
            let (px, py) = (x as f32 * CELL_SIZE, y as f32 * CELL_SIZE);
            if !near(px, py) {
                continue;
            }
            let c = &map.cells[y * SIZE + x];
            let corner = |i: usize| {
                let (dx, dy) = [(0, 0), (1, 0), (1, 1), (0, 1)][i];
                let h = map.heights[(y + dy) * SIZE + x + dx];
                let uv = c.uv[i].map(f32::from);
                ([px + dx as f32 * CELL_SIZE, py + dy as f32 * CELL_SIZE, h], uv)
            };
            let name = &map.textures[usize::try_from(c.texture)?];
            obj.face(name, &[corner(0), corner(1), corner(3)]);
            obj.face(name, &[corner(1), corner(2), corner(3)]);
        }
    }
    let plants = forest::plant(map, &game.kinds(map), forest::DETAIL);
    let mut pictures = Vec::new();
    for name in &map.plants {
        pictures.push(game.texture(name).map_or((0, 0), |t| (t.width, t.height)));
    }
    let mut planted = 0;
    for p in &plants {
        let [x, y] = p.position();
        if !near(x, y) {
            continue;
        }
        planted += 1;
        let z = ground(map, x, y);
        let (l, r) = if p.mirrored { (1.0, 0.0) } else { (0.0, 1.0) };
        let [width, height] = p.width_and_height(pictures[p.kind]);
        let half = width / 2.0;
        // The game turns its flat plants to the viewer: two crossed ones do here.
        for (dx, dy) in [(half, 0.0), (0.0, half)] {
            let at = |s: f32, up: f32| [x + dx * s, y + dy * s, z + up];
            obj.face(
                &map.plants[p.kind],
                &[(at(-1.0, 0.0), [l, 1.0]), (at(1.0, 0.0), [r, 1.0]), (at(1.0, height), [r, 0.0]), (at(-1.0, height), [l, 0.0])],
            );
        }
    }
    for o in map.objects.iter().filter(|o| near(o.position[0], o.position[1])) {
        let Ok((m, scale, skin)) = game.model(&o.name) else { continue };
        let z = ground(map, o.position[0], o.position[1]) + o.height;
        place(&mut obj, &m, &skin, scale * o.scale, o.angle, [o.position[0], o.position[1], z]);
    }
    obj.write(game, path)?;
    Ok(planted)
}

fn place(obj: &mut Obj, m: &model::Model, skin: &str, scale: f32, angle: f32, at: [f32; 3]) {
    let (sin, cos) = angle.sin_cos();
    for t in &m.triangles {
        let c = [0, 1, 2].map(|i| {
            let v = m.vertices[t.vertices[i] as usize].map(|c| c * scale);
            ([at[0] + cos * v[0] - sin * v[1], at[1] + cos * v[1] + sin * v[0], at[2] + v[2]], t.uv[i])
        });
        obj.face(skin, &c);
    }
}

pub fn model(game: &mut Game, name: &str, path: &Path) -> Any<()> {
    let (m, scale, skin) = game.model(name)?;
    let mut obj = Obj::default();
    place(&mut obj, &m, &skin, scale, 0.0, [0.0; 3]);
    obj.write(game, path)
}
