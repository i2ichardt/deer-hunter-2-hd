//! Draws a [`Scene`] through the graphics card.

use crate::grown;
use crate::held;
use crate::holes::{self, Holes};
use crate::tracks::{self, Tracks};
use crate::deer::{self, Drawn};
use crate::truck::{self, Pane};
use crate::scene::{Any, Instance, Scene, Vertex, PICTURE, POINTS};
use dh2_formats::map::SIZE;
use glam::{Mat4, Vec2, Vec3, Vec4};
use wgpu::util::DeviceExt;

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// How far things are, and how much of a pixel is still water.
const FAR: wgpu::TextureFormat = wgpu::TextureFormat::Rg32Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Half the width of each shadow map, in world units of 1/8 foot.
/// From how far the inside of a building is drawn.
const INSIDE: f32 = 1200.0;
const REACH: [f32; 3] = [800.0, 3200.0, 12800.0];
/// Plants nearer than this have real depth; the others are flat pictures.
const SOLID: f32 = 3600.0;
/// From this part of that on, half of the leaves are gone. The shader takes them one by one.
const THINNED: f32 = 0.46;
/// How far twigs are thicker than half a pixel.
const TWIGS: f32 = 800.0;
/// How far boughs are drawn twig by twig.
const CLOSE: f32 = 650.0;
/// How far a tree reaches from its middle, at the most.
const BROAD: f32 = 160.0;

/// How much work the graphics card gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality {
    Low,
    Medium,
    High,
}

impl Quality {
    pub const ALL: [Quality; 3] = [Quality::Low, Quality::Medium, Quality::High];

    pub fn name(self) -> &'static str {
        ["Low", "Medium", "High"][self as usize]
    }

    pub fn find(name: &str) -> Option<Quality> {
        Quality::ALL.into_iter().find(|q| q.name().eq_ignore_ascii_case(name))
    }

    pub fn lower(self) -> Option<Quality> {
        (self as usize).checked_sub(1).map(|i| Quality::ALL[i])
    }

    fn level(self) -> Level {
        match self {
            Quality::Low => Level { scale: 0.7, samples: 1, shadow: 1024, taps: 4, grass: 224, gap: 2.0, bloom: 8, shafts: 12, beams: 0, tufts: 90, close: 0.0, solid: 0.45, bushes: 350.0, rounded: 700.0, mirror: 10, plain: true },
            Quality::Medium => Level { scale: 0.85, samples: 4, shadow: 1536, taps: 6, grass: 400, gap: 1.4, bloom: 16, shafts: 24, beams: 9, tufts: 140, close: 0.6, solid: 0.7, bushes: 600.0, rounded: 1400.0, mirror: 20, plain: false },
            Quality::High => Level { scale: 1.0, samples: 4, shadow: 2048, taps: 10, grass: 640, gap: 1.0, bloom: 24, shafts: 40, beams: 24, tufts: 190, close: 1.0, solid: 1.0, bushes: 900.0, rounded: 1900.0, mirror: 32, plain: false },
        }
    }
}

/// What a quality means.
#[derive(Clone, Copy)]
struct Level {
    /// How wide and high the scene is drawn, next to the window. Text stays sharp.
    scale: f32,
    /// Samples a pixel, 1 or 4.
    samples: u32,
    /// Pixels along a shadow map, and how often it is read for each pixel.
    shadow: u32,
    taps: u32,
    /// Blades of grass along each side of the lawn, and how far apart.
    grass: u32,
    gap: f32,
    bloom: u32,
    shafts: u32,
    /// Steps through the dust in a room.
    beams: u32,
    /// Tufts along each side of the square around the viewer, in the new version.
    tufts: u32,
    /// How far boughs are drawn twig by twig, next to `CLOSE`.
    close: f32,
    /// How far plants have depth, next to `SOLID`.
    solid: f32,
    /// Plants are left out this many times their size away.
    bushes: f32,
    /// Plants farther away than this cast the shadow of their picture.
    rounded: f32,
    /// Steps along a reflection in still water.
    mirror: u32,
    /// Whether the ground gets its small bumps the cheap way.
    plain: bool,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    view_proj: Mat4,
    inverse: Mat4,
    shadow: [Mat4; 3],
    eye: Vec4,
    sun: Vec4,
    sun_color: Vec4,
    sky_color: Vec4,
    horizon: Vec4,
    mode: Vec4,
    sun_at: Vec4,
    more: Vec4,
    wild: Vec4,
    lens: Vec4,
    lens_to: Vec4,
    weather: Vec4,
    wind: Vec4,
    house: Vec4,
    house_size: Vec4,
    room: Vec4,
    cover: Vec4,
    roof: Vec4,
    /// For 64 places along each wall, a byte: which of the holes is nearest, counted from 1.
    walls: [[u32; 4]; 16],
    holes: [Vec4; HOLES],
    lamps: [Vec4; LAMPS],
    /// x: how far inside the viewer is, y: lamps
    within: Vec4,
    truck: Vec4,
    mill: Vec4,
    /// x: how high still water stands, y: the first layer of what floats on it, z: 1 if there is any
    water: Vec4,
    /// How far the body of the truck has come down: its middle, for each unit ahead and to the left.
    sag: Vec4,
    /// `view_proj` for places from the eye, which are exact.
    view_near: Mat4,
    /// How much air its tires have lost.
    tires: Vec4,
}

/// Has to be the same as in the shader.
const HOLES: usize = 40;
const LAMPS: usize = 4;

/// What the camera sees from top to bottom, in degrees.
pub const FOV: f32 = 62.0;

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
}

impl Camera {
    pub fn new(eye: Vec3, yaw: f32, pitch: f32) -> Camera {
        Camera { eye, yaw, pitch, fov: FOV }
    }

    pub fn forward(&self) -> Vec3 {
        Vec3::new(self.yaw.cos() * self.pitch.cos(), self.yaw.sin() * self.pitch.cos(), self.pitch.sin())
    }
}

/// What the weather does to a place, on top of its [`Mood`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Weather {
    /// How dark the clouds are, from 0 to 1.
    pub gloom: f32,
    /// How hard it rains and snows.
    pub rain: f32,
    pub snow: f32,
    /// How wet everything is.
    pub wet: f32,
    /// How bright lightning is now.
    pub flash: f32,
    /// Where the wind blows to, in world units a second.
    pub wind: Vec2,
}

/// The light and weather of a place.
#[derive(Clone, Copy)]
pub struct Mood {
    /// Direction to the sun, in degrees.
    pub sun: [f32; 2],
    pub sun_color: Vec3,
    pub sky: Vec3,
    pub horizon: Vec3,
    pub fog: f32,
    pub clouds: f32,
    pub snow: bool,
    /// How much of it falls: a few flurries, up to about 3 in a storm.
    pub falling: f32,
    pub exposure: f32,
}

impl Mood {
    /// The new version has its own weather.
    fn on(scene: &Scene) -> Mood {
        let v = Vec3::new;
        let m = Mood::of(&scene.state);
        if scene.growth.is_none() {
            return m;
        }
        match scene.state.as_str() {
            "MI" if scene.wild.is_some() => Mood { sun: [215.0, 24.0], sun_color: v(4.8, 4.15, 3.3), sky: v(0.66, 0.76, 0.92), horizon: v(0.80, 0.69, 0.54), fog: 0.00006, clouds: 0.7, ..m },
            // A low sun through moss and haze.
            "LA" => Mood { sun: [215.0, 24.0], sun_color: v(4.6, 3.6, 2.45), sky: v(0.60, 0.66, 0.74), horizon: v(0.82, 0.76, 0.64), fog: 0.00009, clouds: 0.5, ..m },
            // Dry air under a wide, bright sky.
            "TX" => Mood { sun: [215.0, 24.0], sun_color: v(5.0, 3.80, 2.45), sky: v(0.66, 0.80, 1.02), horizon: v(1.10, 1.02, 0.92), fog: 0.000030, clouds: 0.55, ..m },
            // Soft light through low clouds, and mist between the trunks.
            "OR" => Mood { sun: [215.0, 40.0], sun_color: v(1.25, 1.18, 1.02), sky: v(0.76, 0.81, 0.82), horizon: v(0.82, 0.86, 0.84), fog: 0.00013, clouds: 1.0, exposure: 0.74, ..m },
            "GA" if scene.wild.is_some() => Mood { sun: [215.0, 36.0], sun_color: v(5.0, 4.3, 3.3), sky: v(0.66, 0.86, 1.19), horizon: v(1.08, 1.06, 1.02), fog: 0.00006, clouds: 0.30, ..m },
            // A grey day between two snowfalls.
            "PA" => Mood { sun: [215.0, 30.0], sun_color: v(1.05, 0.95, 0.84), sky: v(0.74, 0.79, 0.86), horizon: v(0.80, 0.82, 0.85), fog: 0.000045, clouds: 0.95, falling: 0.0, exposure: 0.74, ..m },
            // Mist and falling snow between trunks that seem to have no end.
            "WA" => Mood { sun: [215.0, 32.0], sun_color: v(0.80, 0.75, 0.70), sky: v(0.75, 0.79, 0.84), horizon: v(0.77, 0.80, 0.83), fog: 0.00016, clouds: 1.0, falling: FLURRIES * 1.6, exposure: 0.72, ..m },
            _ => m,
        }
    }

    pub fn of(state: &str) -> Mood {
        let v = Vec3::new;
        match state {
            "MI" => Mood { sun: [215.0, 17.0], sun_color: v(5.6, 3.55, 1.75), sky: v(0.62, 0.78, 1.05), horizon: v(1.15, 0.92, 0.68), fog: 0.000085, clouds: 0.35, snow: false, falling: 0.0, exposure: 0.62 },
            "PA" => Mood { sun: [215.0, 14.0], sun_color: v(3.6, 2.7, 1.95), sky: v(0.62, 0.78, 1.05), horizon: v(0.95, 0.88, 0.86), fog: 0.00011, clouds: 0.5, snow: true, falling: 0.0, exposure: 0.62 },
            "WA" => Mood { sun: [215.0, 26.0], sun_color: v(2.6, 2.4, 2.1), sky: v(0.7, 0.8, 0.95), horizon: v(0.8, 0.87, 0.95), fog: 0.00018, clouds: 0.85, snow: true, falling: 0.0, exposure: 0.62 },
            _ => Mood { sun: [215.0, 34.0], sun_color: v(5.0, 4.3, 3.2), sky: v(0.55, 0.78, 1.15), horizon: v(0.95, 1.0, 1.02), fog: 0.00007, clouds: 0.3, snow: false, falling: 0.0, exposure: 0.62 },
        }
    }

    /// The same place in this weather.
    fn under(self, w: &Weather) -> Mood {
        let v = Vec3::new;
        let g = w.gloom.clamp(0.0, 1.0);
        let (sun, sky, horizon, exposure) = if self.snow { (0.55, v(0.53, 0.61, 0.72), v(0.64, 0.70, 0.78), 0.58) } else { (0.40, v(0.46, 0.52, 0.60), v(0.50, 0.55, 0.60), 0.84) };
        // Lightning is seen as light from the whole sky.
        let flash = v(0.95, 1.0, 1.15) * w.flash;
        Mood {
            sun_color: self.sun_color.lerp(Vec3::splat(sun), g),
            sky: self.sky.lerp(sky, g) + flash,
            horizon: self.horizon.lerp(horizon, g) + flash,
            fog: self.fog * (1.0 + 0.4 * g + 1.1 * w.rain + 1.6 * w.snow),
            clouds: self.clouds.max(self.clouds + (1.0 - self.clouds) * (g * 1.6).min(1.0)),
            falling: self.falling + 2.8 * w.snow,
            exposure: self.exposure + (exposure - self.exposure) * g,
            ..self
        }
    }

    fn to_sun(self) -> Vec3 {
        let [a, e] = self.sun.map(f32::to_radians);
        Vec3::new(a.cos() * e.cos(), a.sin() * e.cos(), e.sin())
    }
}

/// How much snow falls in the winter of the new version without any storm.
const FLURRIES: f32 = 0.35;
/// Flakes drawn for each 1 of [`Mood::falling`], and drops and splashes in the hardest rain.
/// Blades along each side of a block of grass. Has to be the same as in the shader.
const BLOCK: u32 = 16;
const FLAKES: f32 = 9000.0;
const DROPS: u32 = 14000;
const SPLASHES: u32 = 6000;
/// What the wind carries repeats after this, which both boxes of drops and flakes go into.
const ROUND: f32 = 5460.0;
/// How much of the wind they take on between the trees.
const RAIN_WIND: f32 = 0.45;
const SNOW_WIND: f32 = 0.10;

struct Loaded {
    scene: Scene,
    tiles: Vec<Tile>,
    /// The cells and plants of the tiles, where each tile says.
    all_cells: wgpu::Buffer,
    all_plants: wgpu::Buffer,
    /// How far each object of the scene reaches from its place.
    reaches: Vec<f32>,
    vertices: wgpu::Buffer,
    data: wgpu::BindGroup,
    /// The prints and cells of [`Tracks::list`], and the pictures of the prints.
    prints: [wgpu::Buffer; 2],
    tracks: wgpu::BindGroup,
}

/// A square part of the map, so that what is out of sight costs little.
struct Tile {
    /// The middle of its ground, and how far that and its plants reach from there.
    ground: (Vec3, f32),
    /// Where its cells are in `Loaded::all_cells`.
    cells: Range,
    /// The largest first.
    plants: Vec<(usize, Instance)>,
    /// Where those are in `Loaded::all_plants`: the ones that cast shadows far away, and the others.
    large: Range,
    small: Range,
    /// The corners of the square that its plants stand in.
    square: [Vec2; 2],
    /// The tops of its plants are this much farther away.
    tall: f32,
}

type Range = std::ops::Range<u32>;
/// Only plants larger than this cast shadows far away.
const LARGE: f32 = 24.0;

impl Tile {
    /// How far the nearest of its plants can be.
    fn distance(&self, eye: Vec2) -> f32 {
        (self.square[0] - eye).max(eye - self.square[1]).max(Vec2::ZERO).length()
    }
    /// The plants at least this large.
    fn from_size(&self, size: f32) -> [Range; 2] {
        let n = self.plants.partition_point(|p| p.1.size >= size) as u32;
        let large = n.min(self.large.len() as u32);
        [self.large.start..self.large.start + large, self.small.start..self.small.start + n - large]
    }
}

/// Joins ranges that follow each other, so that fewer are drawn.
fn join(all: &mut Vec<Range>, r: Range) {
    match all.last_mut() {
        _ if r.is_empty() => {}
        Some(l) if l.end == r.start => l.end = r.end,
        _ => all.push(r),
    }
}
/// Cells along each side of a tile.
const TILE: usize = 8;

/// The tiles of a map, and all of their cells and plants, tile by tile.
fn tiles(s: &Scene) -> (Vec<Tile>, Vec<[f32; 2]>, Vec<Instance>) {
    let side = SIZE.div_ceil(TILE);
    let mut cells = vec![Vec::new(); side * side];
    let mut plants = vec![Vec::new(); side * side];
    for y in 0..SIZE - 1 {
        for x in 0..SIZE - 1 {
            cells[y / TILE * side + x / TILE].push([x as f32, y as f32]);
        }
    }
    for (kind, i) in &s.plants {
        let [x, y] = [i.pos[0], i.pos[1]].map(|v| ((v / 256.0) as usize / TILE).min(side - 1));
        plants[y * side + x].push((*kind, *i));
    }
    let (mut all_cells, mut large, mut small) = (Vec::new(), Vec::new(), Vec::new());
    let mut all = Vec::new();
    for (cells, mut plants) in cells.into_iter().zip(plants) {
        plants.sort_by(|a, b| b.1.size.total_cmp(&a.1.size));
        let middle = |c: &[f32; 2]| (Vec2::from(*c) + 0.5) * 256.0;
        let points = cells.iter().map(|c| middle(c).extend(s.ground(middle(c).x, middle(c).y))).chain(plants.iter().map(|p| Vec3::from(p.1.pos)));
        let (low, high) = points.fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        let square = plants.iter().fold([Vec2::MAX, Vec2::MIN], |[a, b], p| [a.min(Vec3::from(p.1.pos).truncate()), b.max(Vec3::from(p.1.pos).truncate())]);
        let (first, first_large, first_small) = (all_cells.len() as u32, large.len() as u32, small.len() as u32);
        all_cells.extend(cells);
        let n = plants.partition_point(|p| p.1.size > LARGE);
        large.extend(plants[..n].iter().map(|p| p.1));
        small.extend(plants[n..].iter().map(|p| p.1));
        all.push(Tile {
            ground: if low.x > high.x { (Vec3::ZERO, 0.0) } else { ((low + high) / 2.0, low.distance(high) / 2.0 + CELL_REACH) },
            cells: first..all_cells.len() as u32,
            large: first_large..large.len() as u32,
            small: first_small..small.len() as u32,
            square,
            tall: plants.iter().map(|p| p.1.size * 1.25).fold(0.0, f32::max),
            plants,
        });
    }
    for t in &mut all {
        t.small = t.small.start + large.len() as u32..t.small.end + large.len() as u32;
    }
    large.extend(small);
    (all, all_cells, large)
}
/// A cell of the ground is within this of its middle.
const CELL_REACH: f32 = 330.0;

/// The triangles of a cell, which has five corners by five.
fn patch() -> Vec<u16> {
    let square = |q: u16| {
        let v = q / 4 * 5 + q % 4;
        [v, v + 1, v + 6, v, v + 6, v + 5]
    };
    (0..16).flat_map(square).collect()
}

struct Targets {
    size: (u32, u32),
    /// Only if a pixel has several samples.
    color: Option<wgpu::TextureView>,
    resolved: wgpu::TextureView,
    depth: wgpu::TextureView,
    group: wgpu::BindGroup,
    /// For still water: a copy of the scene, how far everything is, and what reads them.
    copy: wgpu::Texture,
    scene: wgpu::Texture,
    far: wgpu::TextureView,
    find: wgpu::BindGroup,
    seen: wgpu::BindGroup,
}

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    globals: [(wgpu::Buffer, wgpu::BindGroup); 4],
    data_layout: wgpu::BindGroupLayout,
    tracks_layout: wgpu::BindGroupLayout,
    pub tracks: Tracks,
    pub holes: Holes,
    /// How much air is in the tires of the truck.
    pub air: [f32; 4],
    /// Their corners and places, and how to draw them.
    hole_buffers: [wgpu::Buffer; 2],
    hole: wgpu::RenderPipeline,
    frame_layout: wgpu::BindGroupLayout,
    shadow_group: wgpu::BindGroup,
    shadow_layers: Vec<wgpu::TextureView>,
    ground: wgpu::RenderPipeline,
    grass: wgpu::RenderPipeline,
    tuft: wgpu::RenderPipeline,
    low: wgpu::RenderPipeline,
    flake: wgpu::RenderPipeline,
    rain: wgpu::RenderPipeline,
    thing: wgpu::RenderPipeline,
    flat: wgpu::RenderPipeline,
    sky: wgpu::RenderPipeline,
    last: wgpu::RenderPipeline,
    far: wgpu::RenderPipeline,
    water: wgpu::RenderPipeline,
    wet_rain: wgpu::RenderPipeline,
    far_layout: wgpu::BindGroupLayout,
    seen_layout: wgpu::BindGroupLayout,
    thing_shadow: wgpu::RenderPipeline,
    flat_shadow: wgpu::RenderPipeline,
    deer: Option<Deer>,
    held_pipes: HeldPipes,
    held_model: Option<HeldModel>,
    /// How the weapon in the hands stands, if it shows.
    pub held: Option<held::Shown>,
    instances: wgpu::Buffer,
    patch: wgpu::Buffer,
    loaded: Loaded,
    targets: Option<Targets>,
    pub mood: Mood,
    pub weather: Weather,
    /// When the last picture was, and how far the wind has carried the drops and the flakes.
    blown: (f32, Vec2, Vec2),
    /// Where the vane of a windmill points to, and how far its wheel has turned.
    mill: (Vec2, f32),
    pub original: bool,
    /// How wide and high the scene is drawn next to what the quality says, for PCs that are slow even at the lowest.
    pub sharp: f32,
    quality: Quality,
    format: wgpu::TextureFormat,
    clock: Option<Clock>,
}

/// Measures how long the graphics card takes for each part of a picture.
struct Clock {
    set: wgpu::QuerySet,
    out: wgpu::Buffer,
}
/// The parts: the weapon's shadows, three shadow maps, the scene and the last touches.
pub const TIMED: usize = 6;

struct HeldPipes {
    main: wgpu::RenderPipeline,
    shadow: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    shadow_layout: wgpu::BindGroupLayout,
}

/// The weapon and the hands on the graphics card.
struct HeldModel {
    model: std::sync::Arc<held::Model>,
    corners: wgpu::Buffer,
    indices: wgpu::Buffer,
    hands: wgpu::Buffer,
    hand_indices: wgpu::Buffer,
    places: wgpu::Buffer,
    shadow: wgpu::TextureView,
    group: wgpu::BindGroup,
    shadow_group: wgpu::BindGroup,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct HeldPart {
    place: Mat4,
    other: Vec4,
}
/// Pixels along each side of the weapon's own shadows.
const HELD_SHADOW: u32 = 2048;

/// Where a renderer gets its area from.
enum Ground {
    New(Scene),
    Kept(Box<Loaded>, Option<Deer>),
}

/// The deer's model on the graphics card.
struct Deer {
    main: wgpu::RenderPipeline,
    shadow: wgpu::RenderPipeline,
    corners: wgpu::Buffer,
    kinds: Vec<std::ops::Range<u32>>,
    bones: wgpu::Buffer,
    group: wgpu::BindGroup,
}
/// The most deer drawn at once, and the matrices of each: its bones and one for the rest.
const DEER: usize = 128;
const EACH: usize = deer::BONES + 1;

/// Instances to draw this frame, all in one buffer.
#[derive(Default)]
struct Lists {
    all: Vec<Instance>,
}

impl Lists {
    fn add(&mut self, i: impl Iterator<Item = Instance>) -> std::ops::Range<u32> {
        let start = self.all.len() as u32;
        self.all.extend(i);
        start..self.all.len() as u32
    }
}

/// A plant with all of its wood and part of its leaves.
/// Its thin limbs may be left out.
fn sparse(p: &mut wgpu::RenderPass, (r, wood): &(std::ops::Range<u32>, u32), stout: u32, part: f32, which: std::ops::Range<u32>) {
    let leaves = ((r.end - r.start - wood) as f32 * part) as u32 / 6 * 6;
    if stout < *wood {
        p.draw(r.start..r.start + stout, which.clone());
        p.draw(r.start + wood..r.start + wood + leaves, which);
    } else {
        p.draw(r.start..r.start + wood + leaves, which);
    }
}

const THING: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
const MARKED: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 5 => Float32x4];
const PLACE: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![3 => Float32x4, 4 => Float32x4];
const FLAT: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4];
const CELL: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x2];

fn buffer(stride: usize, step: wgpu::VertexStepMode, attributes: &[wgpu::VertexAttribute]) -> Option<wgpu::VertexBufferLayout<'_>> {
    Some(wgpu::VertexBufferLayout { array_stride: stride as u64, step_mode: step, attributes })
}

const GRIP: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm16x2, 3 => Sint16x4];
const GRIP2: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![4 => Float32x3, 5 => Snorm8x4];
const CORNER: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint8x4, 4 => Unorm8x4];

/// Square pictures with all their smaller sizes.
fn pictures(device: &wgpu::Device, queue: &wgpu::Queue, all: &[Vec<u8>], side: usize, format: wgpu::TextureFormat) -> wgpu::TextureView {
    let size = wgpu::Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: all.len() as u32 };
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: side.ilog2() + 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (z, p) in all.iter().enumerate() {
        let (mut p, mut n) = (p.clone(), side);
        for mip in 0..=side.ilog2() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &t, mip_level: mip, origin: wgpu::Origin3d { x: 0, y: 0, z: z as u32 }, aspect: wgpu::TextureAspect::All },
                &p,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n as u32 * 4), rows_per_image: None },
                wgpu::Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: 1 },
            );
            n = (n / 2).max(1);
            p = halved(&p, n);
        }
    }
    t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
}

/// The average of every four pixels, for a picture that is to be `half` wide and high.
fn halved(p: &[u8], half: usize) -> Vec<u8> {
    let mut q = Vec::with_capacity(half * half * 4);
    if p.len() < 16 {
        return p.to_vec();
    }
    for y in 0..half {
        for x in 0..half {
            let at = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| ((y * 2 + b) * half * 2 + x * 2 + a) * 4);
            for k in 0..4 {
                q.push((at.iter().map(|a| p[a + k] as u32).sum::<u32>() / 4) as u8);
            }
        }
    }
    q
}

fn load(device: &wgpu::Device, queue: &wgpu::Queue, layout: &wgpu::BindGroupLayout, tracks_layout: &wgpu::BindGroupLayout, scene: Scene) -> Loaded {
    let mips = PICTURE.ilog2() + 1;
    let extent = |w: usize, h: usize, n: usize| wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: n as u32 };
    let texture = |size, format, mips| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
    };
    let write = |t: &wgpu::Texture, mip: u32, layer: u32, data: &[u8], w: usize, h: usize, pixel: usize| {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: t, mip_level: mip, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, aspect: wgpu::TextureAspect::All },
            data,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some((w * pixel) as u32), rows_per_image: None },
            extent(w, h, 1),
        );
    };
    let pictures = texture(extent(PICTURE, PICTURE, scene.layers.len().max(2)), wgpu::TextureFormat::Rgba8UnormSrgb, mips);
    let covered = |p: &[u8], scale: f32| p.chunks(4).filter(|c| c[3] as f32 * scale > 127.0).count() as f32 / (p.len() / 4) as f32;
    // The needles of longleaf pines are a haze that needs no such help: it would make leaves of them.
    let hazy = scene.wild.is_some() && scene.state == "GA";
    let low = scene.growth.map_or(0..0, |[a, b]| a.min(b)..a.max(b) + 4);
    let smaller = |(number, layer): (usize, &Vec<u8>)| {
        let mut all = Vec::new();
        let mut p = layer.clone();
        let mut n = PICTURE;
        let full = covered(&p, 1.0);
        for mip in 0..mips {
            // Smaller sizes of a cut-out keep as much of it solid, or trees thin out far away.
            let mut shown = p.clone();
            if mip > 0 && full < 0.999 {
                let (mut lo, mut hi) = (0.5, if hazy && !low.contains(&number) { 1.25 } else { 8.0 });
                for _ in 0..10 {
                    let mid = (lo + hi) / 2.0;
                    if covered(&p, mid) < full { lo = mid } else { hi = mid }
                }
                shown.chunks_mut(4).for_each(|c| c[3] = (c[3] as f32 * hi).min(255.0) as u8);
            }
            all.push((shown, n));
            if n == 1 {
                break;
            }
            (p, n) = (halved(&p, n / 2), n / 2);
        }
        all
    };
    // Several at once, which makes a hunt start sooner.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 12);
    let share = scene.layers.len().div_ceil(threads).max(1);
    std::thread::scope(|t| {
        let smaller = &smaller;
        let shares: Vec<_> = scene.layers.chunks(share).enumerate().map(|(k, c)| t.spawn(move || c.iter().enumerate().map(|(i, l)| smaller((k * share + i, l))).collect::<Vec<_>>())).collect();
        let layers = shares.into_iter().flat_map(|s| s.join().expect("only does sums"));
        for (i, all) in layers.enumerate() {
            for (mip, (p, n)) in all.iter().enumerate() {
                write(&pictures, mip as u32, i as u32, p, *n, *n, 4);
            }
        }
    });
    let heights = texture(extent(POINTS, POINTS, 1), wgpu::TextureFormat::R32Float, 1);
    write(&heights, 0, 0, bytemuck::cast_slice(&scene.heights), POINTS, POINTS, 4);
    let cells = texture(extent(SIZE, SIZE, 1), wgpu::TextureFormat::R8Uint, 1);
    write(&cells, 0, 0, &scene.cells, SIZE, SIZE, 1);
    // Far from every trail, if there are none.
    let trails = if scene.trails.is_empty() { (vec![255, 0, 255, 0], 1) } else { (scene.trails.clone(), POINTS) };
    let trail_field = texture(extent(trails.1, trails.1, 1), wgpu::TextureFormat::Rgba8Unorm, 1);
    write(&trail_field, 0, 0, &trails.0, trails.1, trails.1, 4);
    let sampler = |filter, mip, anisotropy_clamp| {
        device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: mip,
            anisotropy_clamp,
            ..Default::default()
        })
    };
    let data = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&pictures.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })),
            },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler(wgpu::FilterMode::Linear, wgpu::MipmapFilterMode::Linear, 8)) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&heights.create_view(&Default::default())) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&cells.create_view(&Default::default())) },
            wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&sampler(wgpu::FilterMode::Nearest, wgpu::MipmapFilterMode::Nearest, 1)) },
            wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(&trail_field.create_view(&Default::default())) },
        ],
    });
    let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(&scene.vertices),
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
    });
    let own = |size: usize| {
        device.create_buffer(&wgpu::BufferDescriptor { label: None, size: size as u64, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    };
    let prints = [own(tracks::MOST * size_of::<tracks::Pressed>()), own(tracks::CELLS * tracks::CELLS * tracks::DEEP * 4)];
    let side = tracks::PICTURE;
    let feet = texture(extent(side, side, tracks::Kind::ALL.len()), wgpu::TextureFormat::R8Unorm, side.ilog2() + 1);
    for (i, p) in scene.prints.iter().enumerate() {
        let (mut p, mut n) = (p.clone(), side);
        for mip in 0..=side.ilog2() {
            write(&feet, mip, i as u32, &p, n, n, 1);
            let half = (n / 2).max(1);
            p = (0..half * half).map(|k| [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(a, b)| p[((k / half * 2 + b) * n + k % half * 2 + a).min(p.len() - 1)] as u32).sum::<u32>() / 4).map(|v| v as u8).collect();
            n = half;
        }
    }
    let feet = feet.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
    let tracks = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: tracks_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: prints[0].as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: prints[1].as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&feet) },
        ],
    });
    let (tiles, cells, mut plants) = tiles(&scene);
    if plants.is_empty() {
        plants.push(bytemuck::Zeroable::zeroed());
    }
    let kept = |contents| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents, usage: wgpu::BufferUsages::VERTEX });
    let (all_cells, all_plants) = (kept(bytemuck::cast_slice(&cells)), kept(bytemuck::cast_slice(&plants)));
    let reaches = scene.objects.iter().map(|(r, i)| scene.vertices[r.start as usize..r.end as usize].iter().map(|v| Vec3::from_slice(&v.pos).length()).fold(0.0, f32::max) * i.size).collect();
    Loaded { tiles, all_cells, all_plants, reaches, scene, vertices, data, prints, tracks }
}

impl Renderer {
    pub fn new(instance: &wgpu::Instance, surface: Option<&wgpu::Surface>, format: Option<wgpu::TextureFormat>, scene: Scene, model: Option<&deer::Model>, quality: Quality) -> Any<(Renderer, wgpu::Adapter)> {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface,
            ..Default::default()
        }))?;
        eprintln!("Drawing with {} ({:?})", adapter.get_info().name, adapter.get_info().backend);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY, ..Default::default() }))?;
        let format = format.or_else(|| surface.and_then(|s| s.get_capabilities(&adapter).formats.into_iter().find(|f| f.is_srgb()))).unwrap_or(wgpu::TextureFormat::Rgba8UnormSrgb);
        Ok((Renderer::on(device, queue, format, scene, model, quality), adapter))
    }

    /// On a graphics card that is in use already.
    pub fn on(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, scene: Scene, model: Option<&deer::Model>, quality: Quality) -> Renderer {
        Renderer::made(device, queue, format, model, quality, Ground::New(scene))
    }

    /// What is on the graphics card already stays there: only the way to draw it changes with the quality.
    fn made(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, model: Option<&deer::Model>, quality: Quality, from: Ground) -> Renderer {
        let level = quality.level();
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()) });
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: both, ty, count: None };
        let texture = |binding, sample_type, view_dimension| entry(binding, wgpu::BindingType::Texture { sample_type, view_dimension, multisampled: false });
        let layout = |entries: &[_]| device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries });
        use wgpu::{TextureSampleType as S, TextureViewDimension as D};
        let filtered = S::Float { filterable: true };
        let globals_layout = layout(&[entry(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })]);
        let data_layout = layout(&[
            texture(0, filtered, D::D2Array),
            entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            texture(2, S::Float { filterable: false }, D::D2),
            texture(3, S::Uint, D::D2),
            entry(4, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            texture(5, filtered, D::D2),
        ]);
        let stored = |binding| entry(binding, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None });
        let tracks_layout = layout(&[stored(0), stored(1), texture(2, filtered, D::D2Array)]);
        let shadow_layout = layout(&[texture(0, S::Depth, D::D2Array), entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison))]);
        let frame_layout = layout(&[texture(0, filtered, D::D2), entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering))]);
        let several = level.samples > 1;
        let far_layout = layout(&[entry(if several { 4 } else { 5 }, wgpu::BindingType::Texture { sample_type: S::Depth, view_dimension: D::D2, multisampled: several })]);
        let seen_layout = layout(&[texture(6, filtered, D::D2), entry(7, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)), texture(8, S::Float { filterable: false }, D::D2)]);

        let globals = std::array::from_fn(|_| {
            let b = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size_of::<Globals>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let g = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &globals_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: b.as_entire_binding() }] });
            (b, g)
        });
        let shadow = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: level.shadow, height: level.shadow, depth_or_array_layers: 3 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let shadow_layers = (0..3)
            .map(|i| shadow.create_view(&wgpu::TextureViewDescriptor { dimension: Some(D::D2), base_array_layer: i, array_layer_count: Some(1), ..Default::default() }))
            .collect();
        let shadow_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &shadow_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&shadow.create_view(&Default::default())) },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&device.create_sampler(&wgpu::SamplerDescriptor {
                        compare: Some(wgpu::CompareFunction::LessEqual),
                        mag_filter: wgpu::FilterMode::Linear,
                        min_filter: wgpu::FilterMode::Linear,
                        ..Default::default()
                    })),
                },
            ],
        });

        let constants = [
            ("SHADOW_SIDE", level.shadow as f64),
            ("TAPS", level.taps as f64),
            ("GRASS_SIDE", level.grass as f64),
            ("GRASS_GAP", level.gap as f64),
            ("BLOOM", level.bloom as f64),
            ("TUFTS", level.tufts as f64),
            ("SHAFTS", level.shafts as f64),
            ("BEAMS", level.beams as f64),
            ("MIRROR", level.mirror as f64),
            ("PLAIN", level.plain as u8 as f64),
            ("SMOOTH", (level.samples == 1) as u8 as f64),
            ("CUT", if level.samples > 1 { 0.02 } else { 0.5 }),
        ];
        let options = || wgpu::PipelineCompilationOptions { constants: &constants, ..Default::default() };
        let pipeline = |vs: &str, fs: &str, groups: &[Option<&wgpu::BindGroupLayout>], buffers: &[Option<wgpu::VertexBufferLayout>], target: Option<wgpu::TextureFormat>, depth: Option<bool>| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: groups, immediate_size: 0 });
            let blend = matches!(fs, "fs_flake" | "fs_rain" | "fs_wet_rain" | "fs_water").then_some(wgpu::BlendState { color: wgpu::BlendState::ALPHA_BLENDING.color, alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add } });
            let targets: Vec<_> = target.iter().map(|&format| Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })).collect();
            let main = target == Some(HDR) && depth.is_some();
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some(vs), compilation_options: options(), buffers },
                primitive: Default::default(),
                depth_stencil: depth.map(|write| wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(write),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    // Holes lie on what has them.
                    bias: if vs == "vs_hole" { wgpu::DepthBiasState { constant: -16, slope_scale: -1.0, clamp: 0.0 } } else if main { Default::default() } else { wgpu::DepthBiasState { constant: 0, slope_scale: 1.5, clamp: 0.0 } },
                }),
                multisample: wgpu::MultisampleState { count: if main { level.samples } else { 1 }, mask: !0, alpha_to_coverage_enabled: false },
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some(fs), compilation_options: options(), targets: &targets }),
                multiview_mask: None,
                cache: None,
            })
        };
        use wgpu::VertexStepMode::{Instance as I, Vertex as V};
        let place = size_of::<Instance>();
        let main = [Some(&globals_layout), Some(&data_layout), Some(&shadow_layout)];
        let soft = [main[0], main[1], main[2], Some(&tracks_layout)];
        let things = [buffer(size_of::<Vertex>(), V, &THING), buffer(place, I, &PLACE)];
        let marked = [buffer(size_of::<holes::Corner>(), V, &MARKED), buffer(place, I, &PLACE)];
        let flats = [buffer(place, I, &FLAT)];
        // The graphics driver takes long for each of them, so it gets all of them at once.
        let [ground, grass, tuft, low, flake, rain, thing, flat, sky, last, thing_shadow, flat_shadow, hole, far, water, wet_rain] = std::thread::scope(|t| {
            let all = [
                t.spawn(|| pipeline("vs_ground", "fs_ground", &soft, &[buffer(8, I, &CELL)], Some(HDR), Some(true))),
                t.spawn(|| pipeline("vs_grass", "fs_grass", &soft, &[], Some(HDR), Some(true))),
                t.spawn(|| pipeline("vs_tuft", "fs_thing", &soft, &[], Some(HDR), Some(true))),
                t.spawn(|| pipeline("vs_low", "fs_thing", &soft, &[], Some(HDR), Some(true))),
                t.spawn(|| pipeline("vs_flake", "fs_flake", &main, &[], Some(HDR), Some(false))),
                t.spawn(|| pipeline("vs_rain", "fs_rain", &main, &[], Some(HDR), Some(false))),
                t.spawn(|| pipeline("vs_thing", "fs_thing", &main, &things, Some(HDR), Some(true))),
                t.spawn(|| pipeline("vs_flat", "fs_thing", &main, &flats, Some(HDR), Some(true))),
                t.spawn(|| pipeline("vs_screen", "fs_sky", &main, &[], Some(HDR), Some(false))),
                t.spawn(|| pipeline("vs_screen", "fs_final", &[Some(&globals_layout), Some(&frame_layout)], &[], Some(format), None)),
                t.spawn(|| pipeline("vs_thing", "fs_shadow", &main[..2], &things, None, Some(true))),
                t.spawn(|| pipeline("vs_flat", "fs_shadow", &main[..2], &flats, None, Some(true))),
                t.spawn(|| pipeline("vs_hole", "fs_hole", &main, &marked, Some(HDR), Some(true))),
                t.spawn(|| pipeline("vs_screen", if several { "fs_far_4" } else { "fs_far" }, &[main[0], None, None, Some(&far_layout)], &[], Some(FAR), None)),
                t.spawn(|| pipeline("vs_screen", "fs_water", &[main[0], main[1], main[2], Some(&seen_layout)], &[], Some(HDR), None)),
                t.spawn(|| pipeline("vs_rain", "fs_wet_rain", &[main[0], main[1], main[2], Some(&seen_layout)], &[], Some(HDR), None)),
            ];
            all.map(|h| h.join().expect("a pipeline can't be made"))
        });

        let held_pipes = {
            let places = entry(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None });
            let own = layout(&[places, texture(1, filtered, D::D2Array), texture(2, S::Depth, D::D2)]);
            let shadow_own = layout(&[places]);
            let corners = [buffer(held::CORNER, V, &GRIP), buffer(held::CORNER, V, &GRIP2)];
            HeldPipes {
                main: pipeline("vs_held", "fs_held", &[main[0], main[1], main[2], Some(&own)], &corners, Some(HDR), Some(true)),
                shadow: pipeline("vs_held_shadow", "fs_nothing", &[main[0], None, None, Some(&shadow_own)], &corners, None, Some(true)),
                layout: own,
                shadow_layout: shadow_own,
            }
        };
        let (scene, mut kept, old) = match from {
            Ground::New(scene) => (Some(scene), None, None),
            Ground::Kept(loaded, deer) => (None, Some(*loaded), deer),
        };
        let deer = model.map(|m| {
            let bones_type = wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None };
            let own = layout(&[entry(0, bones_type), texture(1, filtered, D::D2Array), texture(2, filtered, D::D2Array)]);
            let corners = [buffer(deer::CORNER, V, &CORNER)];
            let main_pipeline = pipeline("vs_deer", "fs_deer", &[main[0], main[1], main[2], Some(&own)], &corners, Some(HDR), Some(true));
            let shadow_pipeline = pipeline("vs_deer", "fs_nothing", &[main[0], None, None, Some(&own)], &corners, None, Some(true));
            if let Some(d) = old {
                return Deer { main: main_pipeline, shadow: shadow_pipeline, ..d };
            }
            let bones = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (size_of::<Mat4>() * EACH * DEER) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &own,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: bones.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&pictures(&device, &queue, &m.coats, deer::COAT, wgpu::TextureFormat::Rgba8UnormSrgb)) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&pictures(&device, &queue, &m.bumps, deer::COAT, wgpu::TextureFormat::Rgba8Unorm)) },
                ],
            });
            Deer {
                main: main_pipeline,
                shadow: shadow_pipeline,
                corners: device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: &m.corners, usage: wgpu::BufferUsages::VERTEX }),
                kinds: m.kinds.clone(),
                bones,
                group,
            }
        });
        let stream = |size| {
            device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
        };
        let instances = stream(place as u64 * 700_000);
        let patch = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&patch()), usage: wgpu::BufferUsages::INDEX });
        let loaded = kept.take().unwrap_or_else(|| load(&device, &queue, &data_layout, &tracks_layout, scene.expect("either is there")));
        let mood = Mood::on(&loaded.scene);
        let hole_buffers = [stream((holes::CORNERS * size_of::<holes::Corner>()) as u64), stream((holes::MOST * place) as u64)];
        Renderer {
            holes: Holes::default(), air: [1.0; 4], hole_buffers, hole,
            tracks: Tracks::new(if mood.snow { mood.falling } else { 0.0 }), tracks_layout, globals, data_layout, frame_layout, shadow_group, shadow_layers, ground, grass, tuft, low, flake, rain, thing, flat, sky, last, far, water, wet_rain, far_layout, seen_layout, thing_shadow, flat_shadow, deer, held_pipes, held_model: None, held: None, instances, patch, loaded,
            targets: None, mood, weather: Weather::default(), blown: Default::default(), mill: (Vec2::new(0.6, 0.8), 0.0), original: false, sharp: 1.0, quality, format, clock: None, device, queue,
        }
    }

    /// Adds a footprint to the ground.
    pub fn press(&mut self, p: tracks::Print) {
        self.tracks.add(p, &self.loaded.scene);
    }

    /// Adds a footprint that has been there for so many seconds.
    pub fn press_old(&mut self, p: tracks::Print, age: f32) {
        self.tracks.add_old(p, age, &self.loaded.scene);
    }

    pub fn show(&mut self, scene: Scene) {
        self.mood = Mood::on(&scene);
        self.weather = Weather::default();
        self.loaded = load(&self.device, &self.queue, &self.data_layout, &self.tracks_layout, scene);
        self.tracks.clear(if self.mood.snow { self.mood.falling } else { 0.0 });
        self.holes.clear();
        self.air = [1.0; 4];
    }

    /// Breaks a window or a lamp of the truck, with the holes that it has.
    pub fn smash(&mut self, p: &Pane) {
        p.smash(&mut self.loaded.scene);
        let ends = p.corners.iter().fold((usize::MAX, 0), |(a, b), c| (a.min(c.0), b.max(c.0)));
        if let Some(all) = self.loaded.scene.vertices.get(ends.0..=ends.1) {
            self.queue.write_buffer(&self.loaded.vertices, (ends.0 * size_of::<Vertex>()) as u64, bytemuck::cast_slice(all));
        }
        self.holes.all.retain(|h| !p.has(h));
        self.holes.changed = true;
    }

    pub fn quality(&self) -> Quality {
        self.quality
    }

    /// The same view, drawn with more or less work.
    pub fn with(self, quality: Quality, model: Option<&deer::Model>) -> Renderer {
        let Renderer { device, queue, format, loaded, deer, mood, weather, blown, mill, original, held_model, held, mut tracks, mut holes, air, .. } = self;
        tracks.renew();
        holes.changed = true;
        let r = Renderer::made(device, queue, format, model, quality, Ground::Kept(Box::new(loaded), deer));
        let mut r = Renderer { mood, weather, blown, mill, original, held, tracks, holes, air, ..r };
        r.hold(held_model.map(|h| h.model));
        r
    }

    /// Takes a weapon into the hands. It shows once `held` says how.
    pub fn hold(&mut self, model: Option<std::sync::Arc<held::Model>>) {
        let device = &self.device;
        self.held_model = model.map(|m| {
            let data = |contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents, usage });
            let places = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (3 * size_of::<Mat4>() + held::PARTS * size_of::<HeldPart>()) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let shadow = device
                .create_texture(&wgpu::TextureDescriptor {
                    label: None,
                    size: wgpu::Extent3d { width: HELD_SHADOW, height: HELD_SHADOW, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: DEPTH,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default());
            let cloth = pictures(device, &self.queue, std::slice::from_ref(&m.cloth), held::CLOTH, wgpu::TextureFormat::Rgba8UnormSrgb);
            let one = |binding, resource| wgpu::BindGroupEntry { binding, resource };
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.held_pipes.layout,
                entries: &[one(0, places.as_entire_binding()), one(1, wgpu::BindingResource::TextureView(&cloth)), one(2, wgpu::BindingResource::TextureView(&shadow))],
            });
            let shadow_group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.held_pipes.shadow_layout, entries: &[one(0, places.as_entire_binding())] });
            HeldModel {
                corners: data(&m.corners, wgpu::BufferUsages::VERTEX),
                indices: data(bytemuck::cast_slice(&m.indices), wgpu::BufferUsages::INDEX),
                hands: data(&m.hands.corners, wgpu::BufferUsages::VERTEX),
                hand_indices: data(bytemuck::cast_slice(&m.hands.indices), wgpu::BufferUsages::INDEX),
                model: m,
                places,
                shadow,
                group,
                shadow_group,
            }
        });
    }

    pub fn scene(&self) -> &Scene {
        &self.loaded.scene
    }

    fn resize(&mut self, window: (u32, u32)) {
        let level = self.quality.level();
        let size = [window.0, window.1].map(|n| ((n as f32 * level.scale * self.sharp) as u32).max(1)).into();
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let make = |format, samples, extra| {
            let t = self.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | extra,
                view_formats: &[],
            });
            (t.create_view(&Default::default()), t)
        };
        use wgpu::TextureUsages as Use;
        let none = Use::empty();
        let (resolved, scene) = make(HDR, 1, Use::TEXTURE_BINDING | Use::COPY_SRC);
        let (copied, copy) = make(HDR, 1, Use::TEXTURE_BINDING | Use::COPY_DST);
        let (far, _) = make(FAR, 1, Use::TEXTURE_BINDING);
        let (depth, _) = make(DEPTH, level.samples, Use::TEXTURE_BINDING);
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.frame_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&resolved) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });
        let one = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        let find = self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.far_layout, entries: &[one(if level.samples > 1 { 4 } else { 5 }, wgpu::BindingResource::TextureView(&depth))] });
        let seen = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.seen_layout,
            entries: &[one(6, wgpu::BindingResource::TextureView(&copied)), one(7, wgpu::BindingResource::Sampler(&sampler)), one(8, wgpu::BindingResource::TextureView(&far))],
        });
        self.targets = Some(Targets { size, color: (level.samples > 1).then(|| make(HDR, level.samples, none).0), depth, resolved, group, copy, scene, far, find, seen });
    }

    pub fn draw(&mut self, out: &wgpu::TextureView, size: (u32, u32), cam: &Camera, deer: &[Drawn], seconds: f32) {
        self.resize(size);
        let level = self.quality.level();
        let scene = &self.loaded.scene;
        let (m, w) = (self.mood.under(&self.weather), self.weather);
        let dt = (seconds - self.blown.0).clamp(0.0, 0.5);
        self.blown = (seconds, (self.blown.1 + w.wind * RAIN_WIND * dt) % ROUND, (self.blown.2 + w.wind * SNOW_WIND * dt) % ROUND);
        let blows = w.wind.length();
        if blows > 1.0 {
            self.mill.0 = self.mill.0.lerp(w.wind / blows, (dt * 0.6).min(1.0)).normalize_or(Vec2::Y);
        }
        self.mill.1 = (self.mill.1 + (blows / 38.0).min(4.0) * dt) % std::f32::consts::TAU;
        let (sun, fwd) = (m.to_sun(), cam.forward());
        let aspect = size.0 as f32 / size.1 as f32;
        let fov = cam.fov.to_radians();
        let view_proj = Mat4::perspective_rh(fov, aspect, 3.0, 90000.0) * Mat4::look_to_rh(cam.eye, fwd, Vec3::Z);
        let shadow = REACH.map(|r| {
            // Moves in whole pixels of the shadow map, so that edges don't crawl.
            let look = Mat4::look_to_rh(Vec3::ZERO, -sun, Vec3::Z);
            let mut c = look.transform_point3(cam.eye + Vec3::new(fwd.x, fwd.y, 0.0) * r * 0.6);
            let texel = 2.0 * r / level.shadow as f32;
            (c.x, c.y) = ((c.x / texel).floor() * texel, (c.y / texel).floor() * texel);
            let deep = r * 1.5 + 4000.0;
            Mat4::orthographic_rh(c.x - r, c.x + r, c.y - r, c.y + r, -c.z - deep, -c.z + deep) * look
        });
        let ahead = view_proj * sun.extend(0.0);
        let at = Vec2::new(ahead.x, ahead.y) / ahead.w.max(0.001);
        let seen = if ahead.w > 0.0 { (1.6 - at.abs().max_element()).clamp(0.0, 1.0) * (1.0 - m.clouds * 0.7) } else { 0.0 };
        let enlarged = ((FOV / 2.0).to_radians().tan() / (fov / 2.0).tan()).clamp(1.0, 2.5);
        let close = if self.original { 0.0 } else { CLOSE * level.close * enlarged };
        // A scope brings plants nearer.
        let solid = if self.original { 0.0 } else { SOLID * level.solid * enlarged };
        let mut g = Globals {
            view_proj,
            inverse: view_proj.inverse(),
            shadow,
            eye: cam.eye.extend(seconds),
            sun: sun.extend(close),
            sun_color: m.sun_color.extend(if self.original { 0.0 } else { solid }),
            sky_color: m.sky.extend(scene.ground(cam.eye.x, cam.eye.y)),
            horizon: m.horizon.extend(m.fog),
            mode: Vec4::new(self.original as u8 as f32, m.snow as u8 as f32, 0.0, m.clouds),
            sun_at: Vec4::new(at.x * 0.5 + 0.5, 0.5 - at.y * 0.5, seen, m.exposure),
            more: scene.growth.map_or(Vec4::ZERO, |[a, b]| Vec4::new(1.0, a as f32, b as f32, m.falling)),
            wild: scene.wild.map_or(scene.winter.map_or(Vec4::ZERO, |[l, litter]| Vec4::new(if scene.state == "PA" { -1.0 } else { -2.0 }, l, (!scene.trails.is_empty()) as u8 as f32, litter)), |[l, leaves]| Vec4::new(crate::scene::region(&scene.state) as f32, l, (!scene.trails.is_empty()) as u8 as f32, leaves)),
            lens: Vec4::ZERO,
            lens_to: Vec4::ZERO,
            weather: Vec4::new(w.rain, w.wet, self.blown.2.x, self.blown.2.y),
            wind: Vec4::new(self.blown.1.x, self.blown.1.y, w.wind.x * RAIN_WIND, w.wind.y * RAIN_WIND),
            house: scene.house(cam.eye.truncate()).map_or(Vec4::ZERO, |(at, turn, _)| Vec4::new(at.x, at.y, turn.cos(), turn.sin())),
            house_size: scene.house(cam.eye.truncate()).map_or(Vec4::ZERO, |(_, _, [low, high])| Vec4::new(low.x, low.y, high.x, high.y)),
            room: scene.room(cam.eye.truncate()).map_or(Vec4::ZERO, |r| r.walls[0].extend(r.walls[1].x).extend(r.walls[1].y)),
            cover: scene.room(cam.eye.truncate()).map_or(Vec4::ZERO, |r| r.cover[0].extend(r.cover[1].x).extend(r.cover[1].y)),
            roof: scene.room(cam.eye.truncate()).map_or(Vec4::ZERO, |r| Vec4::new(r.roof[0], r.roof[1], r.across(), r.base)),
            walls: [[0; 4]; 16],
            holes: [Vec4::ZERO; HOLES],
            lamps: [Vec4::ZERO; LAMPS],
            within: Vec4::ZERO,
            truck: scene.truck.map_or(Vec4::ZERO, |(at, turn)| Vec4::new(at.x, at.y, turn.cos(), turn.sin())),
            // Where the wind blows to, and how far the wheel has turned.
            mill: Vec4::new(self.mill.0.y, -self.mill.0.x, self.mill.1, 0.0),
            water: scene.level().map_or(Vec4::new(-1e9, 0.0, 0.0, 0.0), |[z, layer]| Vec4::new(z, layer, 1.0, 0.0)),
            sag: Vec3::from(truck::sag(self.air)).extend(0.0),
            view_near: Mat4::perspective_rh(fov, aspect, 3.0, 90000.0) * Mat4::look_to_rh(Vec3::ZERO, fwd, Vec3::Z),
            tires: Vec4::from(self.air.map(|a| 1.0 - a)),
        };
        if let Some(r) = scene.room(cam.eye.truncate()) {
            let mut n = 0;
            for (i, wall) in r.light.holes.iter().enumerate() {
                let first = n;
                for h in wall.iter().take(HOLES - n) {
                    g.holes[n] = Vec4::from(*h);
                    n += 1;
                }
                let k = 1 - i / 2;
                let wide = r.walls[1][k] - r.walls[0][k];
                for j in 0..64 * (!wall.is_empty()) as usize {
                    let at = r.walls[0][k] + wide * (j as f32 + 0.5) / 64.0;
                    let far = |h: &Vec4| (h.x - at).abs() - h.z;
                    let near = (first..n).min_by(|a, b| far(&g.holes[*a]).total_cmp(&far(&g.holes[*b]))).map_or(0, |h| h as u32 + 1);
                    g.walls[i * 4 + j / 16][j / 4 % 4] |= near << (j % 4 * 8);
                }
            }
            for (to, l) in g.lamps.iter_mut().zip(&r.light.lamps) {
                *to = Vec4::from(*l);
            }
            g.within = Vec4::new(r.inside(cam.eye), r.light.lamps.len().min(LAMPS) as f32, n as f32, r.tunnel as u32 as f32);
        }
        // The glass of the weapon's scope, and where it looks to.
        if let (Some(m), Some(h), false) = (&self.held_model, &self.held, self.original)
            && let Some([y, z, wide]) = m.model.weapon.scope
        {
            let gun = held::placed(&h.gun);
            let half = (h.fov / 2.0).to_radians().tan();
            let on = |p: Vec3| Vec2::new(0.5 + p.x / p.y / half / aspect * 0.5, 0.5 - p.z / p.y / half * 0.5);
            let eyepiece = gun.transform_point3(Vec3::new(0.0, y, z));
            let (middle, to) = (on(eyepiece), on(gun.transform_vector3(Vec3::Y)));
            if eyepiece.y > 0.0 {
                let wide = wide / eyepiece.y / half * 0.5;
                // Only an eye right behind it sees the enlarged picture.
                let off = ((to - middle) * Vec2::new(aspect, 1.0)).length() / wide;
                let clear = ((0.7 - off) / 0.5).clamp(0.0, 1.0);
                g.lens = middle.extend(wide).extend(eyepiece.y);
                g.lens_to = to.extend(h.enlarged).extend(clear * clear * (3.0 - 2.0 * clear));
            }
        }
        self.queue.write_buffer(&self.globals[0].0, 0, bytemuck::bytes_of(&g));
        g.mode.z = 1.0;
        for i in 0..3 {
            g.view_proj = shadow[i];
            g.view_near = shadow[i] * Mat4::from_translation(cam.eye);
            self.queue.write_buffer(&self.globals[i + 1].0, 0, bytemuck::bytes_of(&g));
        }

        if std::mem::take(&mut self.holes.changed) {
            let all: Vec<holes::Corner> = self.holes.all.iter().flat_map(|h| h.corners.iter().copied()).collect();
            let places: Vec<Instance> = self.holes.all.iter().map(|h| h.place).collect();
            self.queue.write_buffer(&self.hole_buffers[0], 0, bytemuck::cast_slice(&all));
            self.queue.write_buffer(&self.hole_buffers[1], 0, bytemuck::cast_slice(&places));
        }

        // What to draw: everything in front of the camera, and shadows from around it.
        if let Some((prints, cells)) = self.tracks.list(cam.eye.truncate(), seconds, if m.snow { m.falling } else { 0.0 }) {
            self.queue.write_buffer(&self.loaded.prints[0], 0, bytemuck::cast_slice(&prints));
            self.queue.write_buffer(&self.loaded.prints[1], 0, bytemuck::cast_slice(&cells));
        }
        let right = fwd.cross(Vec3::Z).normalize_or(Vec3::X);
        let up = right.cross(fwd);
        let (th, tv) = ((fov / 2.0).tan() * aspect, (fov / 2.0).tan());
        let (ch, cv) = ((1.0 + th * th).sqrt(), (1.0 + tv * tv).sqrt());
        let visible = |p: Vec3, r: f32| {
            let d = p - cam.eye;
            let z = d.dot(fwd);
            z > -r && d.dot(right).abs() < z * th + r * ch && d.dot(up).abs() < z * tv + r * cv
        };
        let flat_distance = |i: &Instance| Vec2::new(i.pos[0] - cam.eye.x, i.pos[1] - cam.eye.y).length();
        let far_reach = REACH[2] * 1.7 * level.solid.max(0.6);
        let mut seen_by_kind = vec![Vec::new(); scene.kinds.len()];
        let mut seen_far = vec![Vec::new(); scene.kinds.len()];
        let mut seen_close = Vec::new();
        let mut near_by_kind = vec![Vec::new(); scene.kinds.len()];
        let mut far = Vec::new();
        // What needs no choice plant by plant is on the card already.
        let (mut cells, mut all_far, mut far_shadow) = (Vec::new(), Vec::new(), Vec::new());
        let eye = cam.eye.truncate();
        let mut tiles: Vec<(f32, &Tile)> = self.loaded.tiles.iter().map(|t| (t.distance(eye), t)).collect();
        for (near, tile) in &tiles {
            if *near < far_reach {
                tile.from_size((near / level.bushes).max(LARGE)).into_iter().for_each(|r| join(&mut far_shadow, r));
            }
        }
        tiles.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (near, tile) in tiles {
            let (middle, reach) = tile.ground;
            let shown = visible(middle, reach + tile.tall);
            if shown {
                join(&mut cells, tile.cells.clone());
            }
            if near > solid {
                if shown {
                    tile.from_size(near / level.bushes).into_iter().for_each(|r| join(&mut all_far, r));
                }
                continue;
            }
            for (kind, i) in &tile.plants {
                let d = flat_distance(i);
                let shown = shown && visible(Vec3::from(i.pos) + Vec3::Z * i.size * 0.5, i.size * 0.75);
                // Bushes too small to see are left out.
                if d > i.size * level.bushes {
                    continue;
                }
                if d < solid {
                    if shown {
                        let fades = scene.close[*kind].is_some();
                        if fades && d < close + BROAD {
                            seen_close.push((*kind, *i));
                        }
                        // Close by, twigs have taken the place of all its boughs.
                        if fades && d < close * 0.75 - BROAD {
                        } else if d < solid * THINNED { seen_by_kind[*kind].push(*i) } else { seen_far[*kind].push(*i) }
                    }
                    if d < REACH[1] * 1.7 {
                        near_by_kind[*kind].push(*i);
                    }
                }
                // Between the two, both are drawn: each has some of the pixels.
                if shown && d > solid * 0.86 - i.size {
                    far.push(*i);
                }
            }
        }
        // The nearest first: they hide much of the rest, and the first shadows need no others.
        let away = |i: &Instance| flat_distance(i);
        for v in seen_by_kind.iter_mut().chain(&mut seen_far).chain(&mut near_by_kind).chain([&mut far]) {
            v.sort_unstable_by(|a, b| away(a).total_cmp(&away(b)));
        }
        let within = |v: &Vec<Instance>, d: f32| v.partition_point(|i| away(i) < d) as u32;
        let nearest: Vec<u32> = near_by_kind.iter().map(|v| within(v, level.rounded.min(REACH[0] * 1.7))).collect();
        let with_twigs: Vec<u32> = seen_by_kind.iter().map(|v| within(v, TWIGS * level.solid * enlarged)).collect();
        // Farther away, the shadow of a plant's picture looks the same as its own.
        let rounded: Vec<u32> = near_by_kind.iter().map(|v| within(v, level.rounded)).collect();
        let picture_shadow: Vec<Instance> = near_by_kind.iter().zip(&rounded).flat_map(|(v, &n)| v[n as usize..].iter().copied()).collect();
        let mut l = Lists::default();
        let seen: Vec<_> = seen_by_kind.into_iter().map(|v| l.add(v.into_iter())).collect();
        let seen_far: Vec<_> = seen_far.into_iter().map(|v| l.add(v.into_iter())).collect();
        seen_close.sort_unstable_by(|a, b| away(&a.1).total_cmp(&away(&b.1)));
        // Which side of each faces the hunter.
        let facing: Vec<(usize, usize)> = seen_close
            .iter()
            .map(|(k, i)| (*k, grown::side_of(Vec2::from_angle(-i.angle).rotate(Vec2::new(cam.eye.x - i.pos[0], cam.eye.y - i.pos[1])))))
            .collect();
        let close_by = l.add(seen_close.into_iter().map(|c| c.1));
        let near: Vec<_> = near_by_kind.into_iter().map(|v| l.add(v.into_iter())).collect();
        let far = l.add(far.into_iter());
        let picture_shadow = l.add(picture_shadow.into_iter());
        let objects = l.add(scene.objects.iter().map(|o| o.1));
        self.queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&l.all));

        // Blocks of grass that can be seen, first the fine blades and then the coarse ones farther
        // away. Has to go with `vs_grass`.
        let mut lawn = Vec::new();
        if !self.original {
            let across = level.grass / BLOCK;
            let inner = 1.5 * level.gap * level.grass as f32 * 0.5;
            for (layer, gap) in [1.5 * level.gap, 5.5 * level.gap].into_iter().enumerate() {
                let (wide, reach) = (gap * BLOCK as f32, gap * level.grass as f32 * 0.5);
                let corner = (eye / gap).floor() * gap - reach;
                for b in 0..across * across {
                    let middle = corner + (Vec2::new((b % across) as f32, (b / across) as f32) + 0.5) * wide;
                    let (d, half) = (middle.distance(eye), wide * 0.75);
                    if d - half > reach || (layer == 1 && d + half < inner * 0.6) {
                        continue;
                    }
                    let (low, high) = scene.heights_near(middle, wide * 0.5);
                    if visible(middle.extend((low + high) / 2.0), half + (high - low) / 2.0 + 12.0) {
                        let first = (layer as u32 * across * across + b) * BLOCK * BLOCK;
                        join(&mut lawn, first..first + BLOCK * BLOCK);
                    }
                }
            }
        }

        let deer = &deer[..deer.len().min(DEER)];
        if let Some(d) = &self.deer {
            let mut m = Vec::with_capacity(deer.len() * EACH);
            for one in deer {
                m.extend_from_slice(&one.bones);
                // The other animals have fewer bones than deer.
                m.resize(m.len() + deer::BONES - one.bones.len(), Mat4::IDENTITY);
                m.push(Mat4::from_cols_array(&std::array::from_fn(|i| [one.coat, one.bump].get(i).map_or(0.0, |&v| v as f32))));
            }
            self.queue.write_buffer(&d.bones, 0, bytemuck::cast_slice(&m));
        }
        // `reach`: only those this near, or all that can be seen.
        let draw_deer = |p: &mut wgpu::RenderPass, reach: Option<f32>| {
            let Some(d) = &self.deer else { return };
            p.set_pipeline(if reach.is_some() { &d.shadow } else { &d.main });
            p.set_bind_group(3, &d.group, &[]);
            p.set_vertex_buffer(0, d.corners.slice(..));
            for (i, one) in deer.iter().enumerate() {
                if reach.map_or_else(|| visible(one.at + Vec3::Z * 14.0, 30.0), |r| one.at.distance(cam.eye) < r * 1.7) {
                    p.draw(d.kinds[one.kind].clone(), i as u32..i as u32 + 1);
                }
            }
        };

        let held = self.held_model.as_ref().zip(self.held.as_ref()).filter(|_| !self.original);
        if let Some((m, h)) = held {
            // Right, ahead and up of the eye, in metres.
            let world = Mat4::from_cols((right * held::METRE).extend(0.0), (fwd * held::METRE).extend(0.0), (up * held::METRE).extend(0.0), cam.eye.extend(1.0));
            let clip = Mat4::perspective_rh(h.fov.to_radians(), aspect, 0.02, 6.0) * Mat4::look_to_rh(Vec3::ZERO, Vec3::Y, Vec3::Z);
            let to_sun = Vec3::new(sun.dot(right), sun.dot(fwd), sun.dot(up));
            let middle = Vec3::new(0.05, 0.42, -0.12);
            let own = Mat4::orthographic_rh(-0.85, 0.85, -0.85, 0.85, 0.0, 3.0) * Mat4::look_to_rh(middle + to_sun * 1.5, -to_sun, if to_sun.z.abs() > 0.95 { Vec3::Y } else { Vec3::Z });
            let gun = held::placed(&h.gun);
            let parts = h.parts.iter().map(|p| HeldPart { place: gun * p.1, other: Vec4::new(0.0, h.burst, 0.0, 0.0) });
            let hands = h.hands.iter().map(|p| HeldPart { place: gun * p.3, other: Vec4::new(p.2, h.burst, 0.0, 0.0) });
            let parts: Vec<HeldPart> = parts.chain(hands).collect();
            self.queue.write_buffer(&m.places, 0, bytemuck::cast_slice(&[clip, world, own]));
            self.queue.write_buffer(&m.places, 3 * size_of::<Mat4>() as u64, bytemuck::cast_slice(&parts));
        }
        let draw_held = |p: &mut wgpu::RenderPass, shadow: bool| {
            let Some((m, h)) = held else { return };
            p.set_pipeline(if shadow { &self.held_pipes.shadow } else { &self.held_pipes.main });
            p.set_bind_group(3, if shadow { &m.shadow_group } else { &m.group }, &[]);
            p.set_vertex_buffer(0, m.corners.slice(..));
            p.set_vertex_buffer(1, m.corners.slice(..));
            p.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint32);
            for (i, (part, _)) in h.parts.iter().enumerate() {
                let q = &m.model.parts[*part];
                p.draw_indexed(q.indices.clone(), q.corners.start as i32, i as u32..i as u32 + 1);
            }
            let each = m.model.hands.each as u64 * held::CORNER as u64;
            p.set_index_buffer(m.hand_indices.slice(..), wgpu::IndexFormat::Uint32);
            for (i, hand) in h.hands.iter().enumerate() {
                let i = (h.parts.len() + i) as u32;
                p.set_vertex_buffer(0, m.hands.slice(hand.0 as u64 * each..(hand.0 as u64 + 1) * each));
                p.set_vertex_buffer(1, m.hands.slice(hand.1 as u64 * each..(hand.1 as u64 + 1) * each));
                p.draw_indexed(0..m.model.hands.indices.len() as u32, 0, i..i + 1);
            }
        };

        let t = self.targets.as_ref().expect("made above");
        let wet = !self.original && scene.level().is_some();
        let time = |i: u32| self.clock.as_ref().map(|c| wgpu::RenderPassTimestampWrites { query_set: &c.set, beginning_of_pass_write_index: Some(i * 2), end_of_pass_write_index: Some(i * 2 + 1) });
        let mut e = self.device.create_command_encoder(&Default::default());
        let depth = |view, store| {
            Some(wgpu::RenderPassDepthStencilAttachment { view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store }), stencil_ops: None })
        };
        // `layer`: only those that cast shadows in it that can be seen, or all that can be seen themselves.
        let draw_objects = |p: &mut wgpu::RenderPass, layer: Option<usize>| {
            for (i, (o, &reach)) in scene.objects.iter().zip(&self.loaded.reaches).enumerate() {
                let (at, d) = (Vec3::from(o.1.pos), flat_distance(&o.1));
                let shown = match layer {
                    Some(k) => d < REACH[k] * 1.7 + reach && reach > 3.0 * REACH[k] / level.shadow as f32,
                    // Smaller than a pixel, it would only flicker.
                    None => visible(at, reach) && (self.original || reach > d * if reach < 60.0 { 0.004 } else { 0.0012 } / enlarged),
                };
                // The inside of a building can only be seen from near it, and throws no shadow outside.
                if !shown || (scene.insides.contains(&i) && d > if layer.is_some() { reach + 60.0 } else { INSIDE * enlarged }) {
                    continue;
                }
                let i = objects.start + i as u32;
                p.draw(o.0.clone(), i..i + 1);
            }
        };
        if let Some((m, _)) = held {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { depth_stencil_attachment: depth(&m.shadow, wgpu::StoreOp::Store), timestamp_writes: time(0), ..Default::default() });
            p.set_bind_group(0, &self.globals[0].1, &[]);
            draw_held(&mut p, true);
        }
        if !self.original {
            for i in 0..3 {
                let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { depth_stencil_attachment: depth(&self.shadow_layers[i], wgpu::StoreOp::Store), timestamp_writes: time(i as u32 + 1), ..Default::default() });
                p.set_bind_group(0, &self.globals[i + 1].1, &[]);
                p.set_bind_group(1, &self.loaded.data, &[]);
                p.set_pipeline(&self.thing_shadow);
                p.set_vertex_buffer(0, self.loaded.vertices.slice(..));
                p.set_vertex_buffer(1, self.instances.slice(..));
                draw_objects(&mut p, Some(i));
                if i < 2 {
                    for (k, r) in near.iter().enumerate() {
                        let end = r.start + if i == 0 { nearest[k] } else { rounded[k] };
                        sparse(&mut p, &scene.kinds[k], scene.stout[k][1 - i], if i == 1 && scene.winter.is_some() { 0.35 } else { 0.5 }, r.start..end);
                    }
                    if i == 1 || level.rounded < REACH[0] * 1.7 {
                        p.set_pipeline(&self.flat_shadow);
                        p.set_vertex_buffer(0, self.instances.slice(..));
                        p.draw(0..6, picture_shadow.clone());
                    }
                } else {
                    p.set_pipeline(&self.flat_shadow);
                    p.set_vertex_buffer(0, self.loaded.all_plants.slice(..));
                    far_shadow.iter().for_each(|r| p.draw(0..6, r.clone()));
                }
                draw_deer(&mut p, Some(REACH[i]));
            }
        }
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: t.color.as_ref().unwrap_or(&t.resolved),
                    depth_slice: None,
                    resolve_target: t.color.as_ref().map(|_| &t.resolved),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: if t.color.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
                })],
                depth_stencil_attachment: depth(&t.depth, if wet { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard }),
                timestamp_writes: time(4),
                ..Default::default()
            });
            p.set_bind_group(0, &self.globals[0].1, &[]);
            p.set_bind_group(1, &self.loaded.data, &[]);
            p.set_bind_group(2, &self.shadow_group, &[]);
            // First, because it hides much of the rest.
            draw_held(&mut p, false);
            p.set_pipeline(&self.thing);
            p.set_vertex_buffer(0, self.loaded.vertices.slice(..));
            p.set_vertex_buffer(1, self.instances.slice(..));
            draw_objects(&mut p, None);
            // What is nearest, and the side of it that is seen, hides most of the rest.
            for (n, &(k, front)) in facing.iter().enumerate() {
                let (Some(sides), (all, wood)) = (&scene.close[k], &scene.kinds[k]) else { continue };
                let one = close_by.start + n as u32..close_by.start + n as u32 + 1;
                for turn in [0, 1, 7, 2, 6, 3, 5, 4] {
                    p.draw(sides[(front + turn) % grown::SIDES].clone(), one.clone());
                }
                p.draw(all.start..all.start + wood, one);
            }
            for (k, r) in seen.iter().enumerate() {
                let twigs = r.start + with_twigs[k];
                p.draw(scene.kinds[k].0.clone(), r.start..twigs);
                sparse(&mut p, &scene.kinds[k], scene.stout[k][1], 1.0, twigs..r.end);
                sparse(&mut p, &scene.kinds[k], scene.stout[k][0], grown::STAY, seen_far[k].clone());
            }
            if !self.original && !self.holes.all.is_empty() {
                p.set_pipeline(&self.hole);
                p.set_vertex_buffer(0, self.hole_buffers[0].slice(..));
                p.set_vertex_buffer(1, self.hole_buffers[1].slice(..));
                let mut first = 0;
                for (i, h) in self.holes.all.iter().enumerate() {
                    let end = first + h.corners.len() as u32;
                    if visible(h.at, 12.0) {
                        p.draw(first..end, i as u32..i as u32 + 1);
                    }
                    first = end;
                }
            }
            p.set_bind_group(3, &self.loaded.tracks, &[]);
            p.set_pipeline(&self.ground);
            p.set_vertex_buffer(0, self.loaded.all_cells.slice(..));
            p.set_index_buffer(self.patch.slice(..), wgpu::IndexFormat::Uint16);
            cells.iter().for_each(|r| p.draw_indexed(0..96, 0, r.clone()));
            if !self.original {
                p.set_pipeline(&self.grass);
                lawn.iter().for_each(|r| p.draw(0..15, r.clone()));
                if scene.wild.is_some() {
                    p.set_pipeline(&self.low);
                    p.draw(0..18, 0..level.tufts * level.tufts * 3);
                } else if scene.growth.is_some() {
                    p.set_pipeline(&self.tuft);
                    p.draw(0..18, 0..level.tufts * level.tufts);
                }
            }
            p.set_pipeline(&self.flat);
            p.set_vertex_buffer(0, self.instances.slice(..));
            p.draw(0..6, far);
            p.set_vertex_buffer(0, self.loaded.all_plants.slice(..));
            all_far.iter().for_each(|r| p.draw(0..6, r.clone()));
            draw_deer(&mut p, None);
            p.set_pipeline(&self.sky);
            p.draw(0..3, 0..1);
            if !self.original && m.falling > 0.0 {
                p.set_pipeline(&self.flake);
                p.draw(0..6, 0..(FLAKES * m.falling) as u32);
            }
            if !self.original && w.rain > 0.0 && !wet {
                p.set_pipeline(&self.rain);
                p.draw(0..6, 0..(DROPS as f32 * w.rain) as u32);
                p.draw(0..6, DROPS..DROPS + (SPLASHES as f32 * w.rain) as u32);
            }
        }
        if wet {
            // Still water shows everything else upside down, so it comes after it.
            let whole = |view, load| [Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })];
            {
                let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &whole(&t.far, wgpu::LoadOp::Clear(wgpu::Color::BLACK)), ..Default::default() });
                p.set_pipeline(&self.far);
                p.set_bind_group(0, &self.globals[0].1, &[]);
                p.set_bind_group(3, &t.find, &[]);
                p.draw(0..3, 0..1);
            }
            e.copy_texture_to_texture(t.scene.as_image_copy(), t.copy.as_image_copy(), wgpu::Extent3d { width: t.size.0, height: t.size.1, depth_or_array_layers: 1 });
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &whole(&t.resolved, wgpu::LoadOp::Load), ..Default::default() });
            p.set_pipeline(&self.water);
            p.set_bind_group(0, &self.globals[0].1, &[]);
            p.set_bind_group(1, &self.loaded.data, &[]);
            p.set_bind_group(2, &self.shadow_group, &[]);
            p.set_bind_group(3, &t.seen, &[]);
            p.draw(0..3, 0..1);
            if w.rain > 0.0 {
                p.set_pipeline(&self.wet_rain);
                p.draw(0..6, 0..(DROPS as f32 * w.rain) as u32);
                p.draw(0..6, DROPS..DROPS + (SPLASHES as f32 * w.rain) as u32);
            }
        }
        {
            let mut p = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: out,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                timestamp_writes: time(5),
                ..Default::default()
            });
            p.set_pipeline(&self.last);
            p.set_bind_group(0, &self.globals[0].1, &[]);
            p.set_bind_group(1, &t.group, &[]);
            p.draw(0..3, 0..1);
        }
        if let Some(c) = &self.clock {
            e.resolve_query_set(&c.set, 0..TIMED as u32 * 2, &c.out, 0);
        }
        self.queue.submit([e.finish()]);
    }

    /// The usual time of each part of a picture on the graphics card alone, in milliseconds. The
    /// device must have been asked for `TIMESTAMP_QUERY`.
    pub fn parts(&mut self, size: (u32, u32), cam: &Camera, deer: &[Drawn], count: usize) -> Any<[f32; TIMED]> {
        let out = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: TIMED as u64 * 16, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        let set = self.device.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: TIMED as u32 * 2 });
        self.clock = Some(Clock { set, out: out.clone() });
        let tick = self.queue.get_timestamp_period() / 1e6;
        let mut all = vec![Vec::new(); TIMED];
        for _ in 0..count {
            self.speed(size, cam, deer, 1)?;
            let b = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: out.size(), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
            let mut e = self.device.create_command_encoder(&Default::default());
            e.copy_buffer_to_buffer(&out, 0, &b, 0, out.size());
            self.queue.submit([e.finish()]);
            b.map_async(wgpu::MapMode::Read, .., |_| ());
            self.device.poll(wgpu::PollType::wait_indefinitely())?;
            let data = b.get_mapped_range(..)?;
            for (t, v) in bytemuck::cast_slice::<u8, u64>(&data).chunks(2).zip(&mut all) {
                v.push(t[1].saturating_sub(t[0]) as f32 * tick);
            }
        }
        self.clock = None;
        Ok(std::array::from_fn(|i| {
            all[i].sort_by(f32::total_cmp);
            all[i][count / 2]
        }))
    }

    /// The usual time to draw a picture, in milliseconds, out of `count`.
    pub fn speed(&mut self, size: (u32, u32), cam: &Camera, deer: &[Drawn], count: usize) -> Any<f32> {
        let t = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = t.create_view(&Default::default());
        let mut times = Vec::new();
        // The first ones are slower.
        for i in 0..count + 3 {
            let began = std::time::Instant::now();
            self.draw(&view, size, cam, deer, i as f32 / 60.0);
            self.device.poll(wgpu::PollType::wait_indefinitely())?;
            times.push(began.elapsed().as_secs_f32() * 1000.0);
        }
        let times = &mut times[3..];
        times.sort_by(f32::total_cmp);
        Ok(times.get(count / 2).copied().unwrap_or(0.0))
    }

    /// Draws a picture without a window: red, green, blue, alpha.
    pub fn picture(&mut self, size: (u32, u32), cam: &Camera, deer: &[Drawn], seconds: f32) -> Any<Vec<u8>> {
        let (device, queue, format) = (self.device.clone(), self.queue.clone(), self.format);
        read(&device, &queue, format, size, |out| self.draw(out, size, cam, deer, seconds))
    }
}

/// What `draw` puts on a picture of this size: red, green, blue, alpha.
pub fn read(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, size: (u32, u32), draw: impl FnOnce(&wgpu::TextureView)) -> Any<Vec<u8>> {
    let extent = wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 };
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    draw(&t.create_view(&Default::default()));
    let row = (size.0 * 4).next_multiple_of(256);
    let b = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * size.1) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut e = device.create_command_encoder(&Default::default());
    e.copy_texture_to_buffer(
        t.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &b, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } },
        extent,
    );
    queue.submit([e.finish()]);
    b.map_async(wgpu::MapMode::Read, .., |_| ());
    device.poll(wgpu::PollType::wait_indefinitely())?;
    let data = b.get_mapped_range(..)?;
    let mut out: Vec<u8> = data.chunks(row as usize).flat_map(|r| r[..size.0 as usize * 4].to_vec()).collect();
    if format == wgpu::TextureFormat::Bgra8UnormSrgb {
        out.chunks_mut(4).for_each(|c| c.swap(0, 2));
    }
    Ok(out)
}
