//! From the menus to a hunt and back. It is told what the mouse and the keyboard do, and draws
//! itself; it knows nothing of windows, so that a test can play it as well.

use crate::held::Held;
use dh2_preview::held::{self, Moves};
use std::sync::Arc;
use crate::art::{Art, LAND, fade_edges, land};
use crate::cheats::Cheat;
use crate::ears::Ears;
use crate::hud::{Hud, Shown};
use crate::hunt::{self, BREATH, PANT, Controls, FOOT, Hunt, Noise, Struck};
use crate::kit::{self, ITEMS};
use crate::range::Range;
use crate::rest::Lies;
use crate::overlay::{Align, Color, Image, Overlay, WHITE};
use crate::keys::{Action, Bound, Holds, Keys, Pad, WALKING};
use crate::settings::Settings;
use crate::voice;
use crate::weapon::{KINDS, State};
use dh2_formats::forest;
use dh2_formats::texture::TRANSPARENT;
use dh2_formats::{catalog::{Control, Resource}, export, pack};
use dh2_game::trace::{Forest, Ground, Trunk};
use dh2_game::Rand;
use dh2_game::weather::{self, Weather};
use dh2_menu::assets::{self, Assets};
use dh2_menu::draw::POINT;
use dh2_menu::font::Align as Side;
use dh2_menu::picture::{Picture, contains, shifted};
use dh2_menu::{Event, Key, Menu, SIDE, Screen, strings};
use dh2_sound::events;
use dh2_preview::deer::Model;
use dh2_preview::render::{self, Quality, Renderer};
use dh2_preview::scene::{self, Any, Scene};
use dh2_preview::wild::Leaving;
use glam::{Vec2, Vec3};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

pub const HELP: [(&str, &str); 18] = [
    ("{mouse}", "look around"),
    ("{forward} {left} {back} {right}", "walk"),
    ("{run}", "run; hold your breath while aiming"),
    ("{crouch}, or hold {duck}", "crouch: harder to notice, steadier aim"),
    ("{aim}, held", "raise the weapon and aim"),
    ("{shoot}", "shoot"),
    ("{zoom}", "zoom the scope or the binoculars"),
    ("{reload}", "reload"),
    ("{binoculars}", "binoculars, if you packed them"),
    ("{look}", "say what is in view"),
    ("{mark}", "mark the place on the GPS, if you packed one"),
    ("{item1} {item2} {item3} {item4} {item5} {item6}", "use what you packed in the lodge"),
    ("{map}", "map"),
    ("{tag}", "tag a deer that is down"),
    ("F1", "show or hide this list"),
    ("F11", "full screen"),
    ("{picture}", "save a picture"),
    ("{pause}", "pause, or end the hunt"),
];

/// `OSGPSBeep`.
const BEEP: u32 = 195;
/// `ASHeavyRain` and `ASLightRain`.
const HEAVY_RAIN: u32 = 54;
const LIGHT_RAIN: u32 = 59;

const GOAL: [&str; 6] = [
    "Add a hunter, then choose a place, a season and a weapon in the lodge, and press Continue.",
    "In the woods, find a deer. Tracks show on the map, and binoculars help. Deer see and",
    "hear you: walk or crouch, don't run near them. Aim just behind the shoulder, where",
    "the heart is. A deer that is hit elsewhere runs off, and leaves blood to follow. Walk up to a",
    "deer that is down and tag it for your trophy room. Bucks with many points score higher.",
    "Bows are quiet but fall short. The target range is for trying a weapon.",
];

/// Where the page with the result is.
const RESULT: [i32; 2] = [70, 51];
/// How fast the stick of a controller turns the view, like so many pixels of a mouse in a second.
const TURNING: f32 = 1150.0;
/// 60 pictures a second, with some room.
const FAST: f32 = 14.0;
/// For how long the first picture of the new version fades into the menu.
const FADES: f32 = 0.9;

const GOLD: Color = [0.98, 0.78, 0.42, 1.0];
const PALE: Color = [0.93, 0.92, 0.88, 1.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Menu,
    /// Shown once before the map is read, which takes a moment.
    Loading,
    Hunt,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Input {
    /// Where the pointer is, in pixels.
    At(f32, f32),
    /// How far the mouse went, whether or not the pointer could.
    Moved(f32, f32),
    Button(MouseButton, bool),
    /// How many notches it was turned, away from the hand.
    Wheel(f32),
    Key(KeyCode, bool),
    Text(char),
    /// A button of a game controller.
    Pad(Pad, bool),
    /// How far its left and right sticks are pushed, to the right and up, from -1 to 1. Comes
    /// with every picture.
    Sticks([f32; 4]),
    /// Another window is in front now.
    Left,
}

/// What the window has to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Quit,
    FullScreen,
    Picture,
    /// Save the trophy that hangs there as a picture.
    Trophy,
    /// Play with the new assets instead of the original's, or the other way round.
    Version,
}

pub struct Game {
    dir: PathBuf,
    /// Where the hunters are written.
    save: PathBuf,
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    pub menu: Menu,
    assets: Assets,
    names: HashMap<u32, String>,
    model: Option<Model>,
    art: Art,
    /// How the models of weapons move, if this version has them, and the one in the hands.
    moves: Option<Moves>,
    held: Option<Held>,
    overlay: Overlay,
    renderer: Option<Renderer>,
    /// The quality the player chose, or none to find one that this PC draws fast enough.
    wanted: Option<Quality>,
    /// The quality in use, and whether it was tried out.
    quality: Quality,
    tried: bool,
    /// A picture may take so many milliseconds, or the quality is lowered.
    pub fast: f32,
    pub hunt: Option<Hunt>,
    mode: Mode,
    /// The map to load, and whether it is the target range.
    next: (String, bool),
    range: bool,
    canvas: Image,
    /// The pictures beside the menus, by name.
    sides: HashMap<String, Image>,
    cursor: Image,
    land: Image,
    /// Only in the new version.
    hud: Option<Hud>,
    smoke: Vec<crate::art::Frame>,
    clock: f32,
    /// What shows when the program starts, and for how much longer.
    title: Option<(Image, f32)>,
    /// The time the menu was told last.
    ticked: u32,
    /// What is held down.
    held_keys: HashSet<Bound>,
    /// What came from the controller last, and when.
    sticks: [Vec2; 2],
    padded: f32,
    /// It has the names of the PlayStation's buttons.
    pub sony: bool,
    /// The stick was pressed to run, until it is let go.
    sprints: bool,
    /// What the hunter types: a cheat code.
    typing: Option<String>,
    /// The row of the controls page that waits for its new key.
    asking: Option<usize>,
    aiming: bool,
    pressed: Controls,
    pub crouching: bool,
    binoculars: bool,
    pub map: bool,
    pub paused: bool,
    help: bool,
    pub settings: Settings,
    /// The settings page is open over a hunt that stands still.
    adjusting: bool,
    /// The page with the result of a hunt.
    result: Control,
    pointer: Option<Vec2>,
    size: Vec2,
    pub asks: Vec<Ask>,
    pub ears: Ears,
    noises: Vec<Noise>,
    silenced: Vec<u32>,
    /// The sound of the woods, which goes on and on.
    woods: Option<u32>,
    /// The hunt went on at the last picture, and sounded.
    sounding: bool,
    /// The sound of the rain, while that goes on.
    rain: Option<u32>,
    /// For tests: every hunt has this weather, so hard.
    pub weather: Option<(weather::Kind, i32)>,
    /// All kinds of sounds heard so far.
    pub heard: HashSet<u32>,
    pub seed: u32,
    /// How many hunters there were at the last save.
    count: usize,
    /// The loading screen has been shown.
    told: bool,
    pub failed: Option<String>,
    /// Where the box with it was drawn, and whether that was clear of the buttons.
    notice: ([f32; 4], bool),
    /// Something takes a while, and this says what. Nothing else can be done until then.
    pub busy: Option<String>,
}

pub fn rgba(p: &Picture) -> Vec<u8> {
    let cover = |i: usize, c: [u8; 3]| match &p.alpha {
        Some(a) => a[i],
        None if c == TRANSPARENT => 0,
        None => 255,
    };
    let mut out: Vec<u8> = p.pixels.iter().enumerate().flat_map(|(i, &c)| if cover(i, c) == 0 { [0; 4] } else { [c[0], c[1], c[2], cover(i, c)] }).collect();
    fade_edges(&mut out);
    out
}

/// The trunks that stop shots, as in the original.
fn trunks(files: &mut dh2_formats::export::Game, map: &dh2_formats::map::Map, range: bool) -> Forest {
    let ground = Ground::new(map);
    let mut looks: HashMap<usize, Option<([f32; 4], (u32, u32))>> = HashMap::new();
    let plants = forest::plant(map, &files.kinds(map), forest::DETAIL);
    let start = crate::range::start(map.objects.iter().map(|o| (o.name.as_str(), Vec2::from(o.position)))).0;
    let there = |p: &&forest::Plant| !range || !crate::range::in_the_way(Vec2::from(p.position()), start);
    let grown = dh2_formats::pack::plants(files.dir()).unwrap_or_default();
    let soft: Vec<bool> = map.plants.iter().map(|n| grown.get(n).is_some_and(|g| g.soft)).collect();
    Forest::new(plants.iter().filter(there).filter(|p| !soft[p.kind]).filter_map(|p| {
        let look = looks.entry(p.kind).or_insert_with(|| {
            let name = &map.plants[p.kind];
            let Some(Resource::Texture(t)) = files.catalog.find(name).map(|i| i.resource.clone()) else { return None };
            let picture = files.texture(name).ok()?;
            Some((t.outline, (picture.width, picture.height)))
        });
        let (outline, picture) = (*look)?;
        Some(Trunk::new(p, outline, picture, &ground))
    }))
}

/// Where the fire is in the wide picture of the main menu, as in `menus.py`.
const FIRE: [f32; 2] = [1140.0, 560.0];

impl Game {
    /// `save` holds the hunters. Without it they are those of the original game, whose own file
    /// is never written.
    pub fn new(dir: &Path, save: &Path, device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, ears: Ears, seed: u32) -> Any<Game> {
        let (hunters, mut told) = crate::keep::read(save, &dir.join("Hunter.cfg"))?;
        let locations = assets::read_locations(dir)?;
        let mut hunters = hunters;
        for h in &mut hunters.list {
            // They may have hunted last in the other version, which has other places.
            if !locations.iter().any(|l| l.file.eq_ignore_ascii_case(&h.map_file)) {
                (h.map_file, h.map_name) = Default::default();
            }
        }
        let count = hunters.list.len();
        let mut menu = Menu::new(assets::read_screens(dir)?, locations, hunters, 0);
        if pack::is_new(dir) {
            // The original waits ten seconds for a click, which looks as if nothing goes on.
            menu.scrolls_after = 300;
        }
        let settings = Settings::beside(save);
        menu.settings = settings.rows();
        (menu.keys, menu.help) = (settings.keys.rows(), settings.keys.help());
        let names = strings::open(dir)?;
        let mut overlay = Overlay::new(device, queue, format)?;
        let assets = Assets::open(dir)?;
        let [w, h] = [640, 480].map(|n| n * assets.font.scale() as u32);
        let canvas = overlay.image(w, h, &vec![0; (w * h * 4) as usize]);
        let c = &assets.cursor;
        let cursor = overlay.image(c.size()[0] as u32, c.size()[1] as u32, &rgba(c));
        let hud = Hud::open(dir, &mut overlay)?;
        let land = overlay.image(LAND as u32, LAND as u32, &vec![0; LAND * LAND * 4]);
        let catalog = pack::catalog(dir)?;
        let result = match catalog.find("HuntResultsDialog-hr--11-0").map(|i| &i.resource) {
            Some(Resource::Control(c)) if c.children.first().is_some_and(|b| b.pictures.len() > 2) && !c.pictures.is_empty() => c.clone(),
            _ => return Err("the page with the result of a hunt is missing".into()),
        };
        let mut art = Art::new(pack::pictures(dir), catalog);
        let smoke = art.sequence(&mut overlay, "smoke01")?.to_vec();
        let (model, why) = dh2_preview::model_or_why();
        told.extend(why.map(|w| advice(&w, true)));
        Ok(Game {
            dir: dir.into(),
            save: save.into(),
            device: device.clone(),
            queue: queue.clone(),
            format,
            menu,
            assets,
            names,
            model,
            art,
            moves: Moves::load(dir)?,
            held: None,
            overlay,
            renderer: None,
            wanted: settings.quality,
            quality: settings.quality.unwrap_or(Quality::High),
            tried: false,
            fast: FAST,
            hunt: None,
            mode: Mode::Menu,
            next: (String::new(), false),
            range: false,
            canvas,
            sides: HashMap::new(),
            cursor,
            land,
            hud,
            smoke,
            clock: 0.0,
            title: None,
            ticked: 0,
            held_keys: HashSet::new(),
            sticks: [Vec2::ZERO; 2],
            padded: f32::MIN,
            sony: false,
            sprints: false,
            typing: None,
            asking: None,
            aiming: false,
            pressed: Controls::default(),
            crouching: false,
            binoculars: false,
            map: false,
            paused: false,
            // The new version has a page for it.
            help: !pack::is_new(dir),
            settings,
            adjusting: false,
            result,
            pointer: None,
            size: Vec2::new(640.0, 480.0),
            asks: Vec::new(),
            ears,
            noises: Vec::new(),
            silenced: Vec::new(),
            woods: None,
            sounding: false,
            rain: None,
            weather: None,
            heard: HashSet::new(),
            seed,
            count,
            told: false,
            notice: Default::default(),
            failed: (!told.is_empty()).then(|| told.join("\n")),
            busy: None,
        })
    }

    /// Begins as the program does: the original with its picture and its sound for two seconds
    /// (0x403b40), the new version with its own picture, which fades into the menu.
    pub fn open(&mut self, splash: &crate::splash::Splash) {
        if pack::is_new(&self.dir) {
            // What the window has shown while the game was loading goes on, and fades into the menu.
            let picture = self.overlay.image(splash.size.0, splash.size.1, &splash.pixels);
            self.title = Some((picture, splash.left() + FADES));
        } else if let Some(p) = std::fs::read(self.dir.join("splash.bmp")).ok().and_then(|d| Picture::read(&d).ok()) {
            self.title = Some((self.overlay.image(p.size()[0] as u32, p.size()[1] as u32, &rgba(&p)), 2.0));
            self.ears.once(&self.dir.join("splash.wav"));
        }
    }

    fn draw_title(&mut self, dt: f32, out: &wgpu::TextureView, size: (u32, u32)) -> Any<bool> {
        let Some((picture, left)) = &mut self.title else { return Ok(false) };
        // The first picture comes late.
        *left -= dt.min(0.1);
        let (picture, left) = (*picture, *left);
        if left <= 0.0 {
            self.title = None;
            return Ok(false);
        }
        let ([w, h], (at, k)) = (self.size.into(), self.frame());
        if pack::is_new(&self.dir) {
            self.draw_screen(false)?;
            let k = (left / FADES).min(1.0);
            self.overlay.plain(picture, [0.0, 0.0, w, h], [1.0, 1.0, 1.0, k * k * (3.0 - 2.0 * k)], 0.0);
        } else {
            self.overlay.fill([0.0, 0.0, w, h], [0.0, 0.0, 0.0, 1.0]);
            self.overlay.plain(picture, [at.x, at.y, at.x + 640.0 * k, at.y + 480.0 * k], WHITE, 0.0);
        }
        self.overlay.draw(out, size, true);
        Ok(true)
    }

    pub fn hunting(&self) -> bool {
        self.mode == Mode::Hunt
    }

    /// Whether the mouse turns the view, and so has no pointer.
    pub fn takes_mouse(&self) -> bool {
        self.mode == Mode::Hunt && !self.paused && !self.map && self.typing.is_none() && !self.tagged()
    }

    /// Whether the pointer of Windows shows: the menus draw their own.
    pub fn shows_pointer(&self) -> bool {
        self.mode == Mode::Hunt && !self.takes_mouse() && self.typing.is_none() && !self.tagged() && !self.adjusting && !self.settings.keys.has_pad()
    }

    fn tagged(&self) -> bool {
        self.hunt.as_ref().is_some_and(|h| h.tagged.is_some())
    }

    pub fn folder(&self) -> &Path {
        &self.dir
    }

    /// What shots have left on things.
    pub fn holes(&self) -> &[dh2_preview::holes::Hole] {
        self.renderer.as_ref().map_or(&[], |r| &r.holes.all)
    }

    pub fn scene(&self) -> Option<&Scene> {
        self.renderer.as_ref().map(|r| r.scene())
    }

    pub fn model(&self) -> Option<&Model> {
        self.model.as_ref()
    }

    fn write_hunters(&mut self) {
        self.count = self.menu.hunters.list.len();
        if let Err(e) = crate::keep::write(&self.save, &self.menu.hunters) {
            self.failed = Some(format!("Your hunters can't be saved: {e}"));
        }
    }

    /// The menus are 640 x 480 in the middle of the window: left, top, and how much larger.
    fn frame(&self) -> (Vec2, f32) {
        let k = (self.size.x / 640.0).min(self.size.y / 480.0);
        ((self.size - Vec2::new(640.0, 480.0) * k) / 2.0, k)
    }

    fn on_canvas(&self, p: Vec2) -> [i32; 2] {
        let (at, k) = self.frame();
        let p = ((p - at) / k).floor();
        [p.x as i32, p.y as i32]
    }

    pub fn input(&mut self, i: Input) {
        match i {
            // Windows tells where its pointer is when it shows again, which isn't the mouse moving.
            Input::At(..) if self.settings.keys.has_pad() && self.clock - self.padded < 0.4 => return,
            Input::Sticks(s) => return self.push(s),
            _ => self.hold(i),
        }
        match i {
            _ if self.busy.is_some() => return,
            Input::Key(KeyCode::F11, true) => return self.asks.push(Ask::FullScreen),
            Input::At(x, y) => self.pointer = Some(Vec2::new(x, y)),
            _ => (),
        }
        if pressed(i).is_some() && self.title.take().is_some() {
            return;
        }
        if let Some(row) = self.asking {
            return self.answer(row, i);
        }
        if pressed(i).is_some_and(|b| self.settings.keys.action(b) == Some(Action::Picture)) {
            return self.asks.push(Ask::Picture);
        }
        if let Input::Pad(p, down) = i {
            return self.pad(p, down);
        }
        match self.mode {
            Mode::Menu => self.menu_input(i),
            Mode::Hunt if self.adjusting => self.menu_input(i),
            Mode::Hunt => self.hunt_input(i),
            Mode::Loading => (),
        }
    }

    /// The names on the screen are those of what the player uses.
    fn hold(&mut self, i: Input) {
        let holds = match i {
            Input::Pad(..) => {
                self.padded = self.clock;
                if self.sony { Holds::PlayStation } else { Holds::Xbox }
            }
            Input::Moved(x, y) if x.abs() + y.abs() < 3.0 => return,
            Input::Key(_, true) | Input::Button(..) | Input::Wheel(_) | Input::Moved(..) | Input::At(..) => Holds::Keyboard,
            _ => return,
        };
        if std::mem::replace(&mut self.settings.keys.holds, holds) != holds {
            self.sprints = false;
            if self.asking.is_none() {
                self.show_keys();
            }
        }
    }

    /// The sticks of a controller.
    fn push(&mut self, s: [f32; 4]) {
        // They never rest quite in the middle.
        let free = |v: Vec2| v.normalize_or_zero() * ((v.length() - 0.16) / 0.80).clamp(0.0, 1.0);
        self.sticks = [free(Vec2::new(s[0], s[1])), free(Vec2::new(s[2], s[3]))];
        if self.sticks.iter().any(|s| *s != Vec2::ZERO) {
            // Only so that the names change.
            self.hold(Input::Pad(Pad::Start, false));
        }
    }

    /// A button of a controller. In the menus, A clicks, B goes back and the cross of arrows goes
    /// from button to button.
    fn pad(&mut self, p: Pad, down: bool) {
        let click = Input::Button(MouseButton::Left, down);
        let ways = [(Pad::Up, Vec2::NEG_Y), (Pad::Down, Vec2::Y), (Pad::West, Vec2::NEG_X), (Pad::East, Vec2::X)];
        let way = ways.iter().find(|w| w.0 == p && down).map(|w| w.1);
        if self.mode == Mode::Loading || self.failed.is_some() {
            if down {
                self.failed = None;
            }
        } else if self.mode == Mode::Menu || self.adjusting {
            match (p, way) {
                (_, Some(way)) => self.jump_to(way),
                (Pad::A, _) if self.pointer.is_some() || !down => self.menu_input(click),
                // The first press only shows where one is.
                (Pad::A | Pad::Start, _) if down => self.jump_to(Vec2::ZERO),
                (Pad::B, _) if down => self.menu.leave(),
                _ => (),
            }
        } else if self.typing.is_some() {
            if down {
                self.typing = None;
            }
        } else if self.tagged() {
            if down && matches!(p, Pad::A | Pad::B | Pad::Start) {
                self.leave();
            }
        } else if self.paused {
            match (p, way) {
                (_, Some(way)) => self.jump_to(way),
                (Pad::A, _) if down => self.hunt_input(click),
                (Pad::B | Pad::Start, _) if down => self.paused = false,
                _ => (),
            }
        } else if self.map && self.settings.keys.action(Bound::Pad(p)) != Some(Action::Map) {
            match p {
                Pad::A if down && self.on_map().is_some() => self.hunt_input(click),
                Pad::B | Pad::Start if down => self.map = false,
                _ => (),
            }
        } else if p == Pad::Start {
            if down {
                self.let_go();
                self.paused = true;
                self.pointer = None;
                self.jump_to(Vec2::ZERO);
            }
        } else {
            let k = [(Pad::Up, KeyCode::ArrowUp), (Pad::Down, KeyCode::ArrowDown), (Pad::West, KeyCode::ArrowLeft), (Pad::East, KeyCode::ArrowRight)];
            if down && k.iter().any(|k| k.0 == p && self.sights(k.1)) {
                return;
            }
            self.press(Bound::Pad(p), down);
            if down && self.map {
                self.pointer = self.me_on_map();
            }
        }
    }

    /// Moves the pointer to the next button that way, or to the first one.
    fn jump_to(&mut self, way: Vec2) {
        let (at, k) = self.frame();
        let mut all: Vec<Vec2> = if self.mode == Mode::Hunt && !self.adjusting {
            (0..self.choices().len()).map(|i| choice(self.size, i)).map(|r| Vec2::new(r[0] + r[2], r[1] + r[3]) / 2.0).collect()
        } else {
            self.menu.buttons().iter().map(|r| at + Vec2::new((r[0] + r[2]) as f32, (r[1] + r[3]) as f32) / 2.0 * k).collect()
        };
        if self.mode == Mode::Menu && !pack::is_new(&self.dir) && self.menu.screen == Screen::Main {
            let r = version(self.size);
            all.push(Vec2::new(r[0] + r[2], r[1] + r[3]) / 2.0);
        }
        let from = self.pointer.filter(|_| way != Vec2::ZERO);
        // What lies straight ahead is nearer than what lies aside, and what is more aside than
        // ahead only counts when there is nothing else.
        let far = |p: &Vec2, wide: f32| match from {
            Some(from) => {
                let (ahead, aside) = ((*p - from).dot(way), (*p - from).perp_dot(way).abs());
                (ahead > 3.0 * k && ahead > aside * wide).then(|| ahead + 2.5 * aside)
            }
            None => Some(p.y * 4.0 + p.x),
        };
        let nearest = |wide: f32| all.iter().filter_map(|p| Some((far(p, wide)?, *p))).min_by(|a, b| a.0.total_cmp(&b.0));
        let best = nearest(0.6).or_else(|| nearest(0.0));
        if let Some((_, p)) = best {
            self.point(p);
        }
    }

    /// Puts the pointer somewhere, for a controller.
    fn point(&mut self, p: Vec2) {
        let p = p.clamp(Vec2::ZERO, (self.size - 1.0).max(Vec2::ZERO));
        self.pointer = Some(p);
        if self.mode == Mode::Menu || self.adjusting {
            let [x, y] = self.on_canvas(p);
            self.menu.mouse_move(x, y);
        }
    }

    /// What the sticks do while time passes: they turn the view, or move the pointer.
    fn use_sticks(&mut self, dt: f32) {
        let [left, right] = self.sticks;
        if self.takes_mouse() {
            // Slow near the middle, for aiming.
            let by = right * right.length().powf(1.2) * TURNING * dt;
            if let Some(h) = &mut self.hunt {
                h.look(Vec2::new(by.x, -by.y));
            }
            self.sprints &= left.y > 0.4 && !self.aiming;
        } else if left != Vec2::ZERO && self.mode != Mode::Loading && !self.tagged() && (!self.paused || self.adjusting) {
            let by = left * left.length() * self.size.y * 0.9 * dt;
            self.point(self.pointer.unwrap_or(self.size / 2.0) + Vec2::new(by.x, -by.y));
        }
    }

    /// Where the hunter is on the big map.
    fn me_on_map(&self) -> Option<Vec2> {
        let eye = self.hunt.as_ref()?.cam.eye;
        Some(self.size / 2.0 + Vec2::new(eye.x / 32768.0 - 1.0, 1.0 - eye.y / 32768.0) * self.size.y * 0.43)
    }

    /// The player was asked for a new key.
    fn answer(&mut self, row: usize, i: Input) {
        match i {
            Input::At(x, y) => {
                let [x, y] = self.on_canvas(Vec2::new(x, y));
                return self.menu.mouse_move(x, y);
            }
            Input::Button(MouseButton::Left, false) | Input::Pad(_, false) => return self.menu.mouse_up(),
            // A click somewhere else only means that they changed their mind.
            Input::Button(MouseButton::Left, true) if !self.menu.on_key(row) => (),
            Input::Key(KeyCode::Escape, true) | Input::Pad(Pad::Start, true) | Input::Left => (),
            _ => match pressed(i) {
                Some(b) => self.settings.keys.set(row, b),
                None => return,
            },
        }
        self.asking = None;
        self.keep_settings();
    }

    fn menu_input(&mut self, i: Input) {
        if self.failed.is_some() {
            if matches!(i, Input::Button(_, true) | Input::Key(_, true)) {
                self.failed = None;
            }
            return;
        }
        let on_version = !pack::is_new(&self.dir) && self.menu.screen == Screen::Main && self.pointer.is_some_and(|p| inside(version(self.size), p));
        match i {
            Input::Key(KeyCode::F2, true) if self.menu.screen == Screen::Main => return self.asks.push(Ask::Version),
            Input::Button(MouseButton::Left, true) if on_version => return self.asks.push(Ask::Version),
            _ => (),
        }
        match i {
            Input::At(x, y) => {
                let [x, y] = self.on_canvas(Vec2::new(x, y));
                self.menu.mouse_move(x, y);
            }
            Input::Button(MouseButton::Left, true) => self.menu.mouse_down(),
            Input::Button(MouseButton::Left, false) => self.menu.mouse_up(),
            Input::Key(k, true) => self.menu.key(match k {
                KeyCode::Enter | KeyCode::NumpadEnter => Key::Enter,
                KeyCode::Escape => Key::Escape,
                KeyCode::Backspace => Key::Backspace,
                KeyCode::ArrowLeft => Key::Left,
                KeyCode::ArrowRight => Key::Right,
                _ => Key::Other,
            }),
            Input::Text(c) => self.menu.letter(c),
            _ => (),
        }
    }

    fn hunt_input(&mut self, i: Input) {
        if self.tagged() {
            if matches!(i, Input::Button(MouseButton::Left, true)) {
                if self.over_done() {
                    self.leave();
                }
            } else if matches!(i, Input::Key(KeyCode::Enter | KeyCode::Escape | KeyCode::Space, true)) {
                self.leave();
            }
            return;
        }
        if self.typing.is_some() && !matches!(i, Input::Left) {
            return self.type_in(i);
        }
        match i {
            // Unless the player gave it something else to do.
            Input::Key(KeyCode::Enter, true) if !self.paused && !self.map && Bound::key(KeyCode::Enter).is_none_or(|b| self.settings.keys.action(b).is_none()) => {
                self.let_go();
                self.typing = Some(String::new());
            }
            Input::Left => {
                self.typing = None;
                self.let_go();
                self.paused = true;
            }
            Input::Key(KeyCode::Escape, true) => {
                self.let_go();
                if self.map { self.map = false } else { self.paused = !self.paused }
            }
            Input::Button(MouseButton::Left, true) if self.paused => {
                let chosen = self.pointer.and_then(|p| (0..self.choices().len()).find(|&i| inside(choice(self.size, i), p)));
                match chosen.map(|i| self.choices()[i]) {
                    Some(GO_ON) => self.paused = false,
                    Some(END) => self.leave(),
                    Some(SETTINGS) => {
                        self.menu.go(Screen::Settings);
                        self.adjusting = true;
                    }
                    Some(_) => self.asks.push(Ask::Quit),
                    None => (),
                }
            }
            _ if self.paused => (),
            Input::Button(MouseButton::Left, true) if self.map && self.on_map().is_some() => {
                if let (Some(at), Some(h)) = (self.on_map(), &mut self.hunt)
                    && h.mark(at, 110.0)
                {
                    self.noises.push(Noise { sound: BEEP, at: None, volume: 0 });
                }
            }
            Input::Button(_, true) if self.map => self.map = false,
            Input::Moved(x, y) if !self.map => {
                if let Some(h) = &mut self.hunt {
                    h.look(Vec2::new(x, y));
                }
            }
            Input::Wheel(by) if by != 0.0 => {
                // Fine wheels and touch pads turn by less than a notch.
                let b = Bound::Wheel(by > 0.0);
                match self.settings.keys.action(b) {
                    Some(Action::ZoomIn) => self.zoom(by.abs()),
                    Some(Action::ZoomOut) => self.zoom(-by.abs()),
                    _ => {
                        self.press(b, true);
                        self.press(b, false);
                    }
                }
            }
            Input::Key(KeyCode::F1, true) if self.hud.is_none() => self.help = !self.help,
            Input::Key(k, true) if self.sights(k) => (),
            Input::Key(k, down) => {
                if let Some(b) = Bound::key(k) {
                    self.press(b, down);
                }
            }
            Input::Button(b, down) => {
                if let Some(b) = Bound::button(b) {
                    self.press(b, down);
                }
            }
            _ => (),
        }
    }

    /// On the range the arrows and the number pad set the sights, where that is wanted.
    fn sights(&mut self, k: KeyCode) -> bool {
        use KeyCode::*;
        let by = match k {
            Numpad4 | ArrowLeft => Some(Vec2::NEG_X),
            Numpad6 | ArrowRight => Some(Vec2::X),
            Numpad8 | ArrowUp => Some(Vec2::Y),
            Numpad2 | ArrowDown => Some(Vec2::NEG_Y),
            Numpad5 | Home => None,
            _ => return false,
        };
        match &mut self.hunt {
            Some(h) if self.range && h.sights.is_some() => h.set_sights(by),
            _ => return false,
        }
        true
    }

    /// The line for cheat codes, while the hunt waits.
    fn type_in(&mut self, i: Input) {
        let Some(text) = &mut self.typing else { return };
        match i {
            Input::Text(c) if c.is_ascii_alphanumeric() && text.len() < 24 => text.push(c.to_ascii_uppercase()),
            Input::Key(KeyCode::Backspace, true) => {
                text.pop();
            }
            Input::Key(KeyCode::Escape, true) => self.typing = None,
            Input::Key(KeyCode::Enter | KeyCode::NumpadEnter, true) => {
                let text = std::mem::take(text);
                self.typing = None;
                if let (Some(h), Some(r)) = (&mut self.hunt, &self.renderer)
                    && !text.is_empty()
                    && !h.cheat(&text, r.scene())
                {
                    h.say(format!("There is no code {text}."));
                }
            }
            _ => (),
        }
    }

    /// Does what a key or a button of the mouse is for.
    fn press(&mut self, b: Bound, down: bool) {
        let action = self.settings.keys.action(b);
        if action == Some(Action::Aim) {
            self.aiming = down;
            self.binoculars &= !down;
        }
        if !down {
            self.held_keys.remove(&b);
            return;
        }
        self.held_keys.insert(b);
        match action {
            Some(Action::Run) if matches!(b, Bound::Pad(_)) => self.sprints = true,
            Some(Action::Map) => {
                self.let_go();
                self.map = !self.map;
            }
            Some(Action::Shoot) => self.pressed.fire = true,
            Some(Action::Crouch) => self.crouching = !self.crouching,
            Some(Action::Reload) => self.pressed.reload = true,
            Some(Action::Mark) if self.map => (),
            Some(Action::Mark) => {
                if let Some(h) = &mut self.hunt
                    && h.mark(Vec2::new(h.cam.eye.x, h.cam.eye.y), 25.0)
                {
                    self.noises.push(Noise { sound: BEEP, at: None, volume: 0 });
                }
            }
            Some(Action::Look) => self.pressed.tell = true,
            Some(Action::Jump) => self.pressed.jump = pack::is_new(&self.dir),
            Some(Action::Tag) => self.pressed.tag = true,
            Some(Action::Binoculars) => self.raise_binoculars(),
            Some(Action::ZoomIn) => self.zoom(1.0),
            Some(Action::ZoomOut) => self.zoom(-1.0),
            Some(Action::Item(i)) => self.take(i),
            _ => (),
        }
    }

    /// Of the binoculars while they are up, otherwise of the scope.
    fn zoom(&mut self, by: f32) {
        match &mut self.hunt {
            Some(h) if self.binoculars => h.turn_glasses(by),
            Some(h) if h.kit.gps && !self.aiming && self.hud.is_some() => h.turn_plot(by),
            Some(h) => h.turn_scope(by),
            None => (),
        }
    }

    fn raise_binoculars(&mut self) {
        let Some(h) = &mut self.hunt else { return };
        if h.kit.has(kit::BINOCULARS) {
            self.binoculars = !self.binoculars && !self.aiming;
        } else {
            h.say("You left the binoculars at home. Pack them in the lodge, under Choose Accessories.");
        }
    }

    fn take(&mut self, slot: usize) {
        match self.hunt.as_ref().map(|h| h.kit.slots[slot]) {
            Some(kit::BINOCULARS) => self.raise_binoculars(),
            _ => self.pressed.take = Some(slot),
        }
    }

    /// Nothing is held down any more.
    fn let_go(&mut self) {
        self.held_keys.clear();
        (self.aiming, self.sprints) = (false, false);
        self.pressed = Controls::default();
    }

    fn controls(&mut self) -> Controls {
        let held = |a: Action| self.held_keys.iter().any(|&b| self.settings.keys.action(b) == Some(a));
        let way = |a: Action, b: Action| held(a) as i32 as f32 - held(b) as i32 as f32;
        let c = Controls {
            walk: Vec2::new(way(Action::Forward, Action::Back) + self.sticks[0].y, way(Action::Right, Action::Left) + self.sticks[0].x),
            run: held(Action::Run) || self.sprints,
            crouch: self.crouching || held(Action::Duck),
            aim: self.aiming,
            binoculars: self.binoculars,
            ..self.pressed
        };
        self.pressed = Controls::default();
        c
    }

    /// How well to draw, or none to let the game find out at the next hunt. Works at once, also
    /// during a hunt.
    pub fn set_quality(&mut self, wanted: Option<Quality>) {
        self.tried &= wanted.is_none() && self.wanted.is_none();
        self.wanted = wanted;
        if let Some(q) = wanted {
            self.draw_with(q);
        }
    }

    /// The quality in use.
    pub fn quality(&self) -> Quality {
        self.quality
    }

    fn draw_with(&mut self, q: Quality) {
        self.quality = q;
        if let Some(r) = &mut self.renderer {
            r.sharp = 1.0;
        }
        if self.renderer.as_ref().is_some_and(|r| r.quality() != q) {
            self.renderer = self.renderer.take().map(|r| r.with(q, self.model.as_ref()));
        }
    }

    /// Lowers the quality until this PC draws fast enough, from the best one down.
    pub fn try_out(&mut self, size: (u32, u32)) -> Any<()> {
        if self.tried || self.wanted.is_some() {
            return Ok(());
        }
        self.tried = true;
        self.draw_with(Quality::High);
        while let (Some(r), Some(h)) = (&mut self.renderer, &self.hunt) {
            let ms = r.speed(size, &h.view(), &h.drawn, 7)?;
            eprintln!("{} quality: {ms:.1} ms a picture", self.quality.name());
            match self.quality.lower() {
                Some(q) if ms > self.fast => self.draw_with(q),
                // Rather less sharp than with fewer trees, but not blurred beyond use.
                None if ms > self.fast => {
                    r.sharp = (self.fast / ms).sqrt().max(0.65);
                    break;
                }
                _ => break,
            }
        }
        Ok(())
    }

    /// How many milliseconds a picture of the hunt takes, and the parts of it on the graphics card.
    pub fn measure(&mut self, size: (u32, u32), weapon: bool) -> Any<(f32, [f32; render::TIMED])> {
        let (Some(r), Some(h)) = (&mut self.renderer, &self.hunt) else { return Err("there is no hunt".into()) };
        let held = r.held.take();
        r.held = if weapon { held.clone() } else { None };
        let cam = h.view();
        let times = (r.speed(size, &cam, &h.drawn, 9)?, if r.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) { r.parts(size, &cam, &h.drawn, 9)? } else { Default::default() });
        r.held = held;
        Ok(times)
    }

    fn enter(&mut self) -> Any<()> {
        // A dense forest takes more work than a field, so every area gets its own try.
        self.tried = false;
        let (name, range) = self.next.clone();
        let h = self.menu.hunter().ok_or("there is no hunter")?;
        let (season, time, weapon, pack, clock) = (hunt::season(h.season), hunt::time(h.time), h.weapon, h.equipment, h.time);
        let model = self.model.as_ref().filter(|_| !range);
        self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
        let mut place = dh2_preview::open_at(&self.dir, &name, model, self.seed, season, time)?;
        let (mut files, map) = scene::open(&self.dir, &name)?;
        if let Some(h) = &mut place.herd {
            // The original version keeps its faults.
            h.world.lively = pack::is_new(&self.dir);
        }
        let trees = trunks(&mut files, &map, range);
        let kind = &KINDS[(weapon as usize).min(KINDS.len() - 1)];
        for s in [State::Raise, State::Cock, State::Fire, State::Load] {
            if let Some(name) = kind.sequence(s) {
                self.art.sequence(&mut self.overlay, name)?;
            }
        }
        let targets = range.then(|| Range::new(&mut place.scene, &mut place.cam));
        let mut hunt = Hunt::new(&place.scene, place.cam, place.herd, trees, weapon, pack, |s| self.moves.as_ref().and_then(|m| m.count(s)).unwrap_or(self.art.known(s).len()).max(1), kind.load.and_then(|s| self.moves.as_ref()?.rounds(s)), self.seed);
        hunt.range = targets;
        hunt.began = [6.5, 11.5, 16.0][clock.min(2) as usize] * 3600.0;
        if self.settings.sighting && kind.sights()
            && let Some(h) = self.menu.hunter()
        {
            let of = |i: usize| h.sights[i].get(weapon as usize).map_or(Vec2::ZERO, |v| Vec2::new(v[0] as f32, v[1] as f32));
            let new = hunt::unsighted(&h.name, weapon as usize);
            // Zeros are of a hunter who never had to.
            hunt.sights = Some(if of(0) == Vec2::ZERO { [new, new] } else { [of(0), of(1)] });
        }
        if !range {
            hunt.climate(&map, pack::is_new(&self.dir));
            if let Some((kind, level)) = self.weather {
                hunt.weather = Weather::going_on(kind, level, &mut Rand(self.seed));
            }
        }
        if self.model.is_none() && !range {
            hunt.say("There are no deer: the folder \"deer\" is missing beside the program.");
        }
        match &mut self.renderer {
            Some(r) => r.show(place.scene),
            None => self.renderer = Some(Renderer::on(self.device.clone(), self.queue.clone(), self.format, place.scene, self.model.as_ref(), self.quality)),
        }
        let gun = match self.moves.as_ref().and_then(|m| Some((m, m.find(kind.raise)?))) {
            Some((m, name)) => Some(Arc::new(held::Model::load(&self.dir, m, name)?)),
            None => None,
        };
        hunt.lies = gun.as_ref().and_then(|g| Some(Lies { at: g.fore()?, fov: g.weapon.fov.min(render::FOV) }));
        self.held = gun.clone().map(Held::new);
        if let Some(r) = &mut self.renderer {
            r.hold(gun);
            hunt::light(&mut r.mood, time);
            hunt.old_trails().into_iter().for_each(|(p, age)| r.press_old(p, age));
            match &self.hud {
                Some(hud) => hud.enter(&self.overlay, r.scene()),
                None => self.overlay.write(self.land, &land(r.scene(), r.mood.snow)),
            }
        }
        let steps = if self.renderer.as_ref().is_some_and(|r| r.mood.snow) { "OSFootstepSnow" } else { "OSFootstepLeaves" };
        hunt.footstep = events::find(steps).unwrap_or(0);
        (hunt.fov, hunt.turn) = (self.settings.fov(), self.settings.turn());
        hunt.cam.fov = hunt.fov;
        if range {
            hunt.say("Targets stand 25 to 200 yards away. {tag} puts up fresh ones, {pause} ends the practice.");
            match () {
                _ if hunt.lies.is_some() && hunt.can_rest() => hunt.say("At a bench, aim with {aim}: your weapon rests on the sandbags and hardly sways."),
                _ if hunt.range.as_ref().is_some_and(|r| r.shut()) => hunt.say("{look} lays your weapon on the window sill, and lifts it again."),
                _ => (),
            }
            if hunt.sights.is_some() {
                hunt.say("Your sights may be off. Shoot, then move the next shots with the arrow keys. Home starts over.");
            }
        } else {
            hunt.say("Find a deer, get close without scaring it, and aim behind its shoulder.");
            hunt.say("Fresh tracks are on the map ({map}). Walking slowly or crouched keeps you unnoticed.");
        }
        self.woods = map.property("DH2-MapSoundLoop").and_then(events::find);
        self.ears.enter(&map, (self.clock * 1000.0) as u32);
        self.hunt = Some(hunt);
        self.range = range;
        self.let_go();
        (self.crouching, self.binoculars, self.map, self.paused) = (false, false, false, false);
        self.mode = Mode::Hunt;
        Ok(())
    }

    /// For tests.
    pub fn notice_is_clear(&self) -> bool {
        let r = self.notice.0;
        self.notice.1 && r[0] >= 0.0 && r[1] >= 0.0 && r[2] <= self.size.x && r[3] <= self.size.y
    }

    /// For tests: where the pointer is, in the menus' own pixels.
    pub fn pointed(&self) -> Option<[i32; 2]> {
        self.pointer.map(|p| self.on_canvas(p))
    }

    /// For tests: whether this is the new version.
    pub fn hud_is_there(&self) -> bool {
        self.hud.is_some()
    }

    /// For tests: whether the title still shows.
    pub fn opens(&self) -> bool {
        self.title.is_some()
    }

    /// For tests: the hunt is over.
    pub fn end(&mut self) {
        self.leave();
    }

    /// The program ends, perhaps in the middle of something: keeps the trophy of this hunt and what
    /// was chosen on a page that is still open.
    pub fn close(&mut self) {
        if self.hunt.is_some() {
            return self.leave();
        }
        self.asking = None;
        self.menu.go(Screen::Main);
        self.tick_menu();
    }

    /// Back to the lodge, or to the trophy room with a trophy.
    fn leave(&mut self) {
        let Some(hunt) = self.hunt.take() else { return };
        let weapon = self.names.get(&hunt.gun.kind.name).cloned().unwrap_or(hunt.gun.kind.weapon.name.into());
        let range = self.range;
        let current = self.menu.current;
        if let Some(h) = self.menu.hunters.list.get_mut(current) {
            let number = h.weapon as usize;
            if let Some(s) = hunt.sights {
                for (i, s) in s.into_iter().enumerate() {
                    if let Some(v) = h.sights[i].get_mut(number) {
                        *v = [s.x as f64, s.y as f64, 0.0];
                    }
                }
            }
            if range {
                h.target_shots += hunt.fired;
                h.target_hits += hunt.range.map_or(0, |r| r.hits);
            } else {
                hunt.finish(h, &weapon);
            }
        }
        self.write_hunters();
        self.ears.hush();
        self.rain = None;
        self.mode = Mode::Menu;
        self.let_go();
        self.menu.go(Screen::Lodge);
    }

    /// Lets time pass and draws the result.
    pub fn step(&mut self, dt: f32, out: &wgpu::TextureView, size: (u32, u32)) -> Any<()> {
        self.clock += dt;
        self.ears.set_gain(self.settings.gain());
        self.size = Vec2::new(size.0 as f32, size.1 as f32);
        self.use_sticks(dt);
        self.show(dt, out, size)?;
        self.listen();
        Ok(())
    }

    fn listen(&mut self) {
        let goes = self.takes_mouse();
        // A pause can begin and end between two pictures.
        let went = std::mem::replace(&mut self.sounding, goes);
        if self.mode == Mode::Hunt && went != goes {
            if goes { self.ears.resume(self.woods) } else { self.ears.hush() }
            self.rain = None;
        }
        let all = std::mem::take(&mut self.noises);
        self.heard.extend(all.iter().map(|n| n.sound));
        self.ears.hear(&all, &std::mem::take(&mut self.silenced), self.mode == Mode::Hunt);
        if let (Some(h), Some(n)) = (&mut self.hunt, all.iter().find(|n| voice::ALL.contains(&n.sound)))
            && let Some(s) = self.ears.seconds(n.sound)
        {
            h.voice.lasts(s);
        }
        if let (Some(h), true) = (&mut self.hunt, all.iter().any(|n| n.sound == PANT))
            && let Some(s) = self.ears.seconds(PANT)
        {
            h.pants = s;
        }
        if let Some(h) = self.hunt.as_ref().filter(|_| goes) {
            let now = h.weather.sound().map(|(heavy, volume)| (if heavy { HEAVY_RAIN } else { LIGHT_RAIN }, volume));
            self.heard.extend(now.map(|n| n.0));
            self.ears.rain(self.rain, now);
            self.rain = now.map(|n| n.0);
        }
        if let Some(h) = self.hunt.as_ref().filter(|_| goes) {
            let mut n = self.clock.to_bits();
            let roll = || {
                n = n.wrapping_mul(1664525).wrapping_add(1013904223);
                n >> 8
            };
            let room = self.renderer.as_ref().and_then(|r| r.scene().room(h.cam.eye.truncate()));
            self.ears.indoors(room.map_or(0.0, |r| r.inside(h.cam.eye)));
            self.ears.step(&h.cam, (self.clock * 1000.0) as u32, roll);
        }
    }

    fn show(&mut self, dt: f32, out: &wgpu::TextureView, size: (u32, u32)) -> Any<()> {
        match self.mode {
            Mode::Menu => {
                if self.draw_title(dt, out, size)? {
                    return Ok(());
                }
                self.tick_menu();
                self.draw_menu(out, size)
            }
            Mode::Loading => {
                // The first time it only says so.
                if !std::mem::replace(&mut self.told, true) {
                } else if let Err(e) = self.enter().and_then(|()| self.try_out(size)) {
                    self.failed = Some(format!("The hunt can't start. {}", advice(&e.to_string(), pack::is_new(&self.dir))));
                    self.mode = Mode::Menu;
                }
                self.draw_screen(false)?;
                self.overlay.fill([0.0, 0.0, self.size.x, self.size.y], [0.0, 0.0, 0.0, 0.84]);
                let m = self.size / 2.0;
                let px = self.size.y / 26.0;
                let title = if self.next.1 { "The target range".into() } else { self.menu.hunter().map_or(String::new(), |h| h.map_name.clone()) };
                self.overlay.text(&title, m.x, m.y - px, px * 1.3, GOLD, Align::Middle);
                self.overlay.text(if self.next.1 { "Setting up the targets..." } else { "Walking to the woods..." }, m.x, m.y + px, px * 0.8, PALE, Align::Middle);
                self.overlay.draw(out, size, true);
                Ok(())
            }
            Mode::Hunt => {
                if self.adjusting {
                    self.tick_menu();
                    self.adjusting = self.menu.in_settings();
                }
                self.tick_hunt(dt);
                self.draw_hunt(out, size)
            }
        }
    }

    fn tick_menu(&mut self) {
        let now = (self.clock * 1000.0) as u32;
        let mut t = self.ticked;
        // The picture of the main menu moves every 11 ms.
        while now > t + 11 {
            // After a hunt it goes on from now.
            t = if now - t > 500 { now } else { t + 11 };
            self.menu.tick(t);
            self.ticked = t;
        }
        if self.settings.keys.has_pad() {
            self.menu.offer_name();
        }
        for e in self.menu.events() {
            match e {
                Event::Sound(sound) => self.noises.push(Noise { sound, at: None, volume: 0 }),
                Event::Silence(all) => self.silenced.extend(all),
                Event::Save => {
                    // New hunters begin with what is most of use to a new player.
                    if self.menu.hunters.list.len() > self.count
                        && let Some(h) = self.menu.hunters.list.get_mut(self.menu.current)
                        && h.hunts == 0
                        && h.equipment == [0; 6]
                    {
                        (h.equipment[0], h.equipment[1]) = (kit::BINOCULARS, 6);
                    }
                    self.write_hunters();
                }
                Event::Quit => self.asks.push(Ask::Quit),
                Event::OtherVersion => self.asks.push(Ask::Version),
                Event::Setting(row, by) => self.set(row, by),
                // The stick walks, and nothing else can.
                Event::ChangeKey(row) if self.settings.keys.has_pad() && row < WALKING => (),
                Event::ChangeKey(row) => {
                    self.asking = Some(row);
                    if let Some(r) = self.menu.keys.get_mut(row) {
                        r.1 = if self.settings.keys.has_pad() { "Press a button" } else { "Press a key" }.into();
                    }
                }
                Event::UsualKeys => {
                    let holds = self.settings.keys.holds;
                    self.settings.keys = Keys::default();
                    self.settings.keys.holds = holds;
                    self.keep_settings();
                }
                // The original sends its screen to the printer at once.
                Event::Print => self.asks.push(Ask::Trophy),
                Event::Hunt | Event::Range => {
                    let range = e == Event::Range;
                    let file = if range { "Range.gmx".into() } else { self.menu.hunter().map_or(String::new(), |h| h.map_file.clone()) };
                    self.next = (file, range);
                    self.let_go();
                    (self.mode, self.told) = (Mode::Loading, false);
                }
            }
        }
    }

    fn set(&mut self, row: usize, by: i32) {
        let full = self.settings.full_screen;
        let quality = self.settings.quality;
        self.settings.change(row, by);
        if self.settings.quality != quality {
            self.set_quality(self.settings.quality);
        }
        if self.settings.full_screen != full {
            // The window tells what became of it.
            self.settings.full_screen = full;
            self.asks.push(Ask::FullScreen);
        }
        self.keep_settings();
    }

    /// The window is like this now, by the player's wish.
    pub fn set_full_screen(&mut self, full: bool) {
        self.settings.full_screen = full;
        self.keep_settings();
    }

    /// The same if nobody asked for it, so that it isn't kept.
    pub fn is_full_screen(&mut self, full: bool) {
        self.settings.full_screen = full;
        self.menu.settings = self.settings.rows();
    }

    fn show_keys(&mut self) {
        (self.menu.keys, self.menu.help) = (self.settings.keys.rows(), self.settings.keys.help());
    }

    fn keep_settings(&mut self) {
        self.menu.settings = self.settings.rows();
        self.show_keys();
        if let Some(h) = &mut self.hunt {
            (h.fov, h.turn) = (self.settings.fov(), self.settings.turn());
        }
        if let Err(e) = self.settings.write() {
            self.failed = Some(e);
        }
    }

    fn tick_hunt(&mut self, dt: f32) {
        if !self.takes_mouse() {
            return;
        }
        let c = self.controls();
        let (Some(h), Some(r)) = (&mut self.hunt, &mut self.renderer) else { return };
        // Long steps would carry the hunter through trunks.
        let steps = (dt / 0.034).ceil().max(1.0);
        for i in 0..steps as u32 {
            let c = if i == 0 { c } else { Controls { fire: false, reload: false, tag: false, tell: false, take: None, ..c } };
            h.step(dt / steps, &c, r.scene(), self.model.as_ref());
        }
        std::mem::take(&mut h.prints).into_iter().for_each(|p| r.press(p));
        if std::mem::take(&mut h.pulled) {
            r.holes.pull();
        }
        r.air = h.tires;
        std::mem::take(&mut h.smashed).iter().for_each(|p| r.smash(p));
        r.holes.fly(dt.min(0.1));
        std::mem::take(&mut h.holes).into_iter().for_each(|p| r.holes.add(p));
        self.noises.append(&mut h.noises);
        if h.tagged.is_some() {
            // One of the two voices for a new trophy.
            self.noises.push(Noise { sound: 77 + self.seed % 2, at: None, volume: 0 });
            self.pointer = None;
        }
    }

    /// The menu in the middle of the window, and what goes on beside it.
    fn draw_screen(&mut self, pointer: bool) -> Any<()> {
        let (at, k) = self.frame();
        if let Some((name, x)) = self.menu.beside() {
            let i = match self.sides.get(name) {
                Some(&i) => i,
                None => {
                    self.assets.load(name)?;
                    let p = self.assets.picture(name).ok_or("a picture is gone")?;
                    let i = self.overlay.image(p.size()[0] as u32, p.size()[1] as u32, &rgba(p));
                    self.sides.insert(name.into(), i);
                    i
                }
            };
            let (left, s) = (at.x - x as f32 * k, k / self.assets.font.scale() as f32);
            let (wide, bottom) = (i.width * s, at.y + i.height * s);
            // Still wider windows see its ends again, in turns the other way round and as they are.
            let (step, part) = (SIDE as f32 * k, SIDE as f32 * k / wide);
            for n in 0..8 {
                let (x, turned) = (n as f32 * step, n % 2 == 0);
                let (l, r) = (left - x, left + wide + x);
                if l > 0.0 {
                    let [from, to] = if turned { [part, 0.0] } else { [0.0, part] };
                    self.overlay.strip(i, [l - step, at.y, l, bottom], from, to);
                }
                if r < self.size.x {
                    let [from, to] = if turned { [1.0, 1.0 - part] } else { [1.0 - part, 1.0] };
                    self.overlay.strip(i, [r, at.y, r + step, bottom], from, to);
                }
            }
            self.overlay.plain(i, [left, at.y, left + wide, bottom], WHITE, 0.0);
        }
        let p = self.menu.draw(&mut self.assets, false)?;
        self.overlay.write(self.canvas, &rgba(&p));
        self.overlay.plain(self.canvas, [at.x, at.y, at.x + 640.0 * k, at.y + 480.0 * k], WHITE, 0.0);
        self.draw_fire(at, k)?;
        if pointer {
            self.draw_pointer();
        }
        Ok(())
    }

    /// The fire in the new main menu burns.
    fn draw_fire(&mut self, at: Vec2, k: f32) -> Any<()> {
        let Some((name, x)) = self.menu.beside().filter(|_| self.menu.screen == Screen::Main && self.menu.dialog.is_none()) else { return Ok(()) };
        let name = name.replace("-wide", "-fire");
        let i = match self.sides.get(&name) {
            Some(&i) => i,
            None => {
                self.assets.load(&name)?;
                let p = self.assets.picture(&name).ok_or("a picture is gone")?;
                let i = self.overlay.image(p.size()[0] as u32, p.size()[1] as u32, &rgba(p));
                self.sides.insert(name, i);
                i
            }
        };
        let s = k / self.assets.font.scale() as f32;
        let from = Vec2::new(at.x - x as f32 * k, at.y) + Vec2::from(FIRE) * s;
        self.overlay.fire(i, [from.x, from.y, from.x + i.width * s / 4.0, from.y + i.height * s], self.clock);
        Ok(())
    }

    /// The menus' own pointer, anywhere in the window.
    fn draw_pointer(&mut self) {
        let (_, k) = self.frame();
        if let Some(p) = self.pointer {
            let (c, s) = (self.cursor, k / self.assets.font.scale() as f32);
            let p = p - Vec2::new(POINT[0] as f32, POINT[1] as f32) * k;
            self.overlay.plain(c, [p.x, p.y, p.x + c.width * s, p.y + c.height * s], WHITE, 0.0);
        }
    }

    fn draw_menu(&mut self, out: &wgpu::TextureView, size: (u32, u32)) -> Any<()> {
        // The help of the new version is about these controls already.
        let help = self.menu.screen == Screen::Help && !pack::is_new(&self.dir);
        self.draw_screen(!help)?;
        let (at, k) = self.frame();
        if help {
            self.draw_help(at, k);
            self.draw_pointer();
        }
        if !pack::is_new(&self.dir) && self.menu.screen == Screen::Main {
            let r = version(self.size);
            let px = r[3] - r[1];
            let over = self.pointer.is_some_and(|p| inside(r, p));
            self.overlay.fill(r, [0.0, 0.0, 0.0, if over { 0.8 } else { 0.5 }]);
            self.overlay.text("Play the new version (F2)", (r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0, px * 0.55, if over { GOLD } else { PALE }, Align::Middle);
        }
        if let Some(text) = self.busy.clone().or(self.failed.clone()) {
            self.draw_notice(&text);
        }
        self.overlay.draw(out, size, true);
        Ok(())
    }

    /// A box with a message, beside the buttons if there is room.
    fn draw_notice(&mut self, text: &str) {
        let (at, k) = self.frame();
        let buttons: Vec<[f32; 4]> = self.menu.buttons().iter().map(|r| std::array::from_fn(|i| if i % 2 == 0 { at.x } else { at.y } + r[i] as f32 * k)).collect();
        let px = (self.size.y / 34.0).min(self.size.x / 40.0);
        let waits = self.busy.is_none();
        let (high, edge) = (px * 1.45, px * 1.4);
        let o = &mut self.overlay;
        let mut best = None;
        for wide in [0.6, 0.5, 0.4, 0.3] {
            let mut lines = wrapped(o, text, px, self.size.x * wide - 2.0 * edge);
            if waits {
                lines.extend(["".into(), if self.settings.keys.has_pad() { "Press any button to go on" } else { "Click to go on" }.into()]);
            }
            let w = lines.iter().map(|l| o.width(l, px)).fold(0.0, f32::max) + 2.0 * edge;
            let size = Vec2::new(w, high * lines.len() as f32 + 2.0 * edge);
            let place = clear_place(self.size, size, &buttons);
            let p = place.unwrap_or((self.size - size) / 2.0);
            // Near the middle, and rather wide than high.
            let far = if place.is_some() { (p + size / 2.0 - self.size / 2.0).length() + size.y * 0.5 } else { f32::MAX };
            if best.as_ref().is_none_or(|b: &(f32, _, _, _)| far < b.0) {
                best = Some((far, p, size, lines));
            }
        }
        let Some((far, p, size, lines)) = best else { return };
        self.notice.1 = far < f32::MAX;
        self.notice.0 = [p.x, p.y, p.x + size.x, p.y + size.y];
        o.shape(self.notice.0, [0.03, 0.02, 0.012, 0.93], [0.55, 0.36, 0.12, 0.9], px * 0.5, px * 0.08);
        for (i, line) in lines.iter().enumerate() {
            let color = if waits && i + 1 == lines.len() { GOLD } else { PALE };
            o.text(line, p.x + size.x / 2.0, p.y + edge + (i as f32 + 0.5) * high, px, color, Align::Middle);
        }
    }

    /// Our own page over the original's, whose controls are others.
    fn draw_help(&mut self, at: Vec2, k: f32) {
        let o = &mut self.overlay;
        let [x, y] = [at.x + 78.0 * k, at.y + 126.0 * k];
        o.fill([at.x + 40.0 * k, y - 7.0 * k, at.x + 600.0 * k, at.y + 436.0 * k], [0.80, 0.64, 0.42, 1.0]);
        // Covers the last lines of the old page.
        o.fill([at.x + 40.0 * k, at.y + 436.0 * k, at.x + 530.0 * k, at.y + 474.0 * k], [0.80, 0.64, 0.42, 1.0]);
        let dark = [0.05, 0.03, 0.01, 1.0];
        let red = [0.25, 0.05, 0.01, 1.0];
        let mut line = 0.0;
        for text in GOAL {
            o.text(text, x + 4.0 * k, y + (8.0 + line) * k, 11.5 * k, dark, Align::Left);
            line += 15.0;
        }
        line += 6.0;
        for (key, what) in HELP {
            o.text(key, x + 4.0 * k, y + (8.0 + line) * k, 11.5 * k, red, Align::Left);
            o.text(what, x + 130.0 * k, y + (8.0 + line) * k, 11.5 * k, dark, Align::Left);
            line += 12.9;
        }
    }

    fn draw_hunt(&mut self, out: &wgpu::TextureView, size: (u32, u32)) -> Any<()> {
        let (Some(h), Some(r)) = (&self.hunt, &mut self.renderer) else { return Ok(()) };
        let view = h.shown();
        let c = Controls { aim: self.aiming, binoculars: self.binoculars, ..Default::default() };
        r.held = self.held.as_mut().and_then(|g| g.step(h, &view, &c, self.clock)).filter(|_| !self.binoculars && !h.rides());
        // Without a model of the weapon the view changes at once.
        let scoped = !h.rides() && h.scoped(&c) && self.held.as_ref().is_none_or(|g| g.through());
        if scoped {
            r.held = None;
        }
        r.weather = h.looks();
        r.draw(out, size, &view, &h.drawn, self.clock);
        let o = &mut self.overlay;
        let s = self.size;
        let middle = s / 2.0;
        let unit = s.y / 1080.0;

        // Holes stay in the targets.
        for p in h.range.iter().flat_map(|r| &r.holes) {
            if let Some((at, far)) = seen(&view, s, *p) {
                let r = (0.35 * s.y / far).max(1.2 * unit);
                o.fill([at.x - r, at.y - r, at.x + r, at.y + r], [0.02, 0.02, 0.02, 1.0]);
            }
        }
        // Where shots struck.
        for m in &h.marks {
            let Some((at, far)) = seen(&view, s, m.at) else { continue };
            let part = m.age / 2.5;
            let (color, wide) = match m.what {
                Struck::Ground => ([0.50, 0.42, 0.32], 5.0),
                Struck::Water => ([0.58, 0.61, 0.60], 6.0),
                Struck::Tree => ([0.62, 0.52, 0.38], 4.0),
                Struck::Thing => ([0.55, 0.55, 0.55], 4.0),
                Struck::Decoy | Struck::Target => ([0.55, 0.45, 0.35], 2.0),
                Struck::Deer => ([0.42, 0.05, 0.04], 2.0),
            };
            let size = (wide * (0.4 + part * 1.6) * s.y / far).max(3.0 * unit);
            let f = self.smoke[((part * 6.0) as usize).min(self.smoke.len() - 1)];
            let a = (1.0 - part).powi(2) * 0.8;
            o.enlarged(f.image, [at.x - size, at.y - size * 1.5, at.x + size, at.y + size * 0.5], [color[0] * 1.6, color[1] * 1.6, color[2] * 1.6, a]);
        }

        // The weapon, or what it is seen through.
        if scoped {
            o.scope([s.x, s.y], 1.0);
        } else if self.binoculars {
            o.binoculars([s.x, s.y], 1.0);
            let text = format!("{:.0}x    Zoom: {{zoom}}", h.glasses);
            o.text(&self.settings.keys.fill(&text), middle.x, s.y * 0.965, 24.0 * unit, PALE, Align::Middle);
        } else if let Some((name, i)) = h.gun.shown().filter(|_| self.held.is_none()) {
            let all = self.art.known(name);
            let ready = h.gun.kind.sequence(if h.gun.kind.cock.is_some() { State::Cock } else { State::Raise }).map_or(&[][..], |n| self.art.known(n));
            if let (Some(f), Some(last)) = (all.get(i), ready.last()) {
                // As large as it takes for the hands to reach the lower edge.
                let mut k = middle.y / (last.image.height - last.aim[1]).max(60.0);
                if last.image.width > 500.0 {
                    // The crossbow's ends are cut off, which has to be outside of the screen.
                    k = k.max(middle.x / last.aim[0].min(last.image.width - last.aim[0]));
                }
                let (bob, pace) = h.stride();
                let by = Vec2::new((bob).sin() * 9.0, (bob * 2.0).cos().abs() * 7.0 + 2.0) * pace * unit;
                let at = middle - Vec2::from(f.aim) * k + by;
                o.enlarged(f.image, [at.x, at.y, at.x + f.image.width * k, at.y + f.image.height * k + 4.0], WHITE);
            }
        }
        if let Some(t) = h.smoke.filter(|_| !scoped) {
            let part = t / 2.0;
            let f = self.smoke[((part * 6.0) as usize).min(self.smoke.len() - 1)];
            // The weapon in the hand is drawn before this, so that the smoke has to stay small to be at its muzzle.
            let held = self.held.is_some();
            let (r, up, a) = if held { (40.0 + part * 260.0, 150.0, 0.32) } else { (150.0 + part * 340.0, 60.0, 0.45) };
            let (r, y) = (r * unit, middle.y - part * up * unit);
            o.enlarged(f.image, [middle.x - r, y - r, middle.x + r, y + r], [1.0, 1.0, 1.0, (1.0 - part).powi(2) * a]);
        }
        let hidden = self.paused || self.map || h.tagged.is_some();
        if !hidden && h.gun.state == State::Down && !self.binoculars {
            // A small dot to look by.
            let d = 1.5 * unit.max(0.7);
            o.fill([middle.x - d * 2.0, middle.y - d * 2.0, middle.x + d * 2.0, middle.y + d * 2.0], [0.0, 0.0, 0.0, 0.25]);
            o.fill([middle.x - d, middle.y - d, middle.x + d, middle.y + d], [1.0, 1.0, 1.0, 0.6]);
        }

        if !hidden {
            let px = 26.0 * unit;
            let truck = r.scene().truck.map(|t| t.0);
            let (x, y) = (s.x - 40.0 * unit, s.y - 46.0 * unit);
            let weapon = self.names.get(&h.gun.kind.name).map_or(h.gun.kind.weapon.name, String::as_str);
            if let Some(hud) = &self.hud {
                hud.draw(o, h, &view, s, &Shown { weapon, binoculars: self.binoculars, truck, keys: &self.settings.keys });
            } else {
                compass(o, h, &view, s, unit);
                let shots = match h.gun.state {
                    State::Load => "loading".into(),
                    _ if h.gun.kind.load.is_none() => String::new(),
                    _ => format!("{} of {}", h.gun.loaded, h.gun.kind.clip),
                };
                o.text(weapon, x, y - px * 1.2, px * 0.85, PALE, Align::Right);
                o.text(&shots, x, y, px, WHITE, Align::Right);
                if h.crouched {
                    o.text("Crouched", 40.0 * unit, y, px * 0.85, PALE, Align::Left);
                }
                if h.range.is_none() {
                    packed(o, h, &self.settings.keys, 40.0 * unit, y - 40.0 * unit, unit);
                }
            }
            if h.kit.gps {
                gps(o, h, truck, s, unit);
            }
            if h.breath < BREATH - 0.05 && h.gun.state == State::Ready {
                let w = 130.0 * unit;
                let y = s.y - 60.0 * unit;
                o.fill([middle.x - w, y, middle.x + w, y + 6.0 * unit], [0.0, 0.0, 0.0, 0.5]);
                o.fill([middle.x - w, y, middle.x - w + 2.0 * w * h.breath / BREATH, y + 6.0 * unit], [0.85, 0.93, 1.0, 0.85]);
            }
            // Below the list of keys while that shows.
            // In a narrow window also below the round map.
            let mut y = s.y * if self.help { 0.62 } else if self.hud.is_some() && s.x < s.y * 1.5 { 0.30 } else { 0.17 };
            for (text, age) in h.messages.iter().rev().take(3) {
                let a = ((6.0 - age) / 1.2).clamp(0.0, 1.0);
                message(o, &self.settings.keys.fill(text), middle.x, y, px * 1.05, [PALE[0], PALE[1], PALE[2], a]);
                y += px * 1.6;
            }
            if h.cheats.has(Cheat::ShowSights) {
                let by = h.off();
                o.text(&format!("Sight offset: {:.3}, {:.3} degrees", by.x, by.y), middle.x, s.y * 0.80, px * 0.85, PALE, Align::Middle);
            }
            if let Some(text) = &self.typing {
                let r = [middle.x - 330.0 * unit, s.y * 0.56, middle.x + 330.0 * unit, s.y * 0.56 + 104.0 * unit];
                o.shape(r, [0.022, 0.026, 0.031, 0.88], GOLD, 9.0 * unit, 1.5 * unit);
                o.text(&format!("{text}_"), middle.x, r[1] + 38.0 * unit, 36.0 * unit, WHITE, Align::Middle);
                o.text("Cheat code, then Enter. Esc closes. Trophies of this hunt won't count.", middle.x, r[1] + 80.0 * unit, 19.0 * unit, PALE, Align::Middle);
            }
            if let Some((mut name, weight)) = h.takes() {
                let what = if matches!(name.as_str(), "fox" | "crow") { name.clone() } else { "deer".into() };
                name[..1].make_ascii_uppercase();
                message(o, &format!("{name}, {:.0} pounds", weight), middle.x, s.y * 0.72 - px * 1.7, px * 1.05, PALE);
                message(o, &self.settings.keys.fill(&format!("Press {{tag}} to tag this {what}")), middle.x, s.y * 0.72, px * 1.2, GOLD);
            }
            if self.help {
                controls(o, &self.settings.keys, 40.0 * unit, 110.0 * unit, unit);
            }
        }
        if self.map {
            self.draw_map();
            self.draw_places();
            self.draw_me();
            if self.settings.keys.has_pad() && self.on_map().is_some() {
                self.draw_pointer();
            }
        } else if self.paused {
            if self.adjusting {
                self.draw_screen(true)?;
            } else {
                self.draw_pause();
            }
        } else if self.tagged() {
            self.draw_result()?;
        }
        self.overlay.draw(out, size, false);
        Ok(())
    }

    /// The place on the big map that the mouse is at, if there is a GPS to mark it with.
    fn on_map(&self) -> Option<Vec2> {
        self.hunt.as_ref().filter(|h| h.kit.has(kit::GPS))?;
        let (half, m) = (self.size.y * 0.43, self.size / 2.0);
        let p = (self.pointer? - m) / half;
        (p.abs().max_element() < 1.0).then(|| Vec2::new(p.x + 1.0, 1.0 - p.y) * 32768.0)
    }

    /// The hunter on the big map of the new version, on top of all the marks.
    fn draw_me(&mut self) {
        let (Some(h), Some(_)) = (&self.hunt, &self.hud) else { return };
        let (view, unit) = (h.view(), self.size.y / 1080.0);
        let Some(p) = self.me_on_map() else { return };
        crate::hud::looks(&mut self.overlay, p, 80.0 * unit, &view);
        crate::hud::hunter(&mut self.overlay, p, 24.0 * unit, &view);
    }

    /// What the GPS adds to the big map: where the hunter went, and the marks.
    fn draw_places(&mut self) {
        let Some(h) = self.hunt.as_ref().filter(|h| h.kit.has(kit::GPS)) else { return };
        let (o, s) = (&mut self.overlay, self.size);
        let unit = s.y / 1080.0;
        let half = s.y * 0.43;
        let on = |p: Vec2| s / 2.0 + Vec2::new(p.x / 32768.0 - 1.0, 1.0 - p.y / 32768.0) * half;
        let blue = self.hud.is_some();
        for p in h.trail.iter().map(|&p| on(p)) {
            o.fill([p.x - unit, p.y - unit, p.x + unit, p.y + unit], if blue { [0.03, 0.25, 0.9, 0.75] } else { [0.9, 0.05, 0.05, 0.6] });
        }
        for (name, p) in &h.places {
            let (p, r) = (on(*p), 11.0 * unit);
            o.shape([p.x - r, p.y - r, p.x + r, p.y + r], [0.05, 0.08, 0.04, 0.95], GREEN, 4.0 * unit, 1.5 * unit);
            o.text(&name.to_string(), p.x, p.y, 17.0 * unit, GREEN, Align::Middle);
        }
        o.text(&if self.settings.keys.has_pad() { format!("Press {} on the map to set a GPS mark, or on a mark to remove it.", Pad::A.name(self.settings.keys.holds)) } else { "Click the map to set a GPS mark, or a mark to remove it.".into() }, s.x / 2.0, s.y / 2.0 + half + 56.0 * unit, 20.0 * unit, PALE, Align::Middle);
    }

    /// Saves the page with the trophy that is shown.
    pub fn keep_trophy(&mut self, folder: &Path) -> Any<PathBuf> {
        let file = (1..10_000).map(|i| folder.join(format!("Deer Hunter II trophy {i}.png"))).find(|n| !n.exists()).ok_or("there are too many pictures already")?;
        let (device, queue, format, size) = (self.device.clone(), self.queue.clone(), self.format, if pack::is_new(&self.dir) { (1920, 1080) } else { (1440, 1080) });
        let (pointer, mut result) = (self.pointer.take(), Ok(()));
        // The original's page has frames for its buttons.
        self.menu.bare = pack::is_new(&self.dir);
        let p = render::read(&device, &queue, format, size, |out| result = self.step(0.0, out, size));
        self.menu.bare = false;
        self.pointer = pointer;
        result?;
        export::png(&file, size.0, size.1, &p?)?;
        Ok(file)
    }

    fn draw_map(&mut self) {
        let Some(h) = &self.hunt else { return };
        let (o, s) = (&mut self.overlay, self.size);
        let unit = s.y / 1080.0;
        let half = s.y * 0.43;
        let m = Vec2::new(s.x / 2.0, s.y * 0.5);
        o.fill([0.0, 0.0, s.x, s.y], [0.0, 0.0, 0.0, 0.55]);
        o.fill([m.x - half - 6.0 * unit, m.y - half - 6.0 * unit, m.x + half + 6.0 * unit, m.y + half + 6.0 * unit], [0.16, 0.10, 0.05, 1.0]);
        o.plain(self.hud.as_ref().map_or(self.land, |h| h.topo), [m.x - half, m.y - half, m.x + half, m.y + half], WHITE, 0.0);
        let on = |p: Vec2| Vec2::new(m.x - half + p.x / 65536.0 * half * 2.0, m.y + half - p.y / 65536.0 * half * 2.0);
        let dot = |o: &mut Overlay, p: Vec2, r: f32, color: Color| {
            let r = r * unit;
            o.fill([p.x - r - 1.0, p.y - r - 1.0, p.x + r + 1.0, p.y + r + 1.0], [0.0, 0.0, 0.0, 0.6 * color[3]]);
            o.fill([p.x - r, p.y - r, p.x + r, p.y + r], color);
        };
        let me = Vec2::new(h.cam.eye.x, h.cam.eye.y);
        // Names keep clear of the arrowhead.
        let (mine, new) = (on(me), self.hud.is_some());
        let beside = |p: Vec2| if new && p.distance(mine) < 34.0 * unit { mine.x.max(p.x) + 26.0 * unit } else { p.x + 12.0 * unit };
        let all = h.cheats.has(Cheat::SupaTracker);
        for t in &h.signs {
            // Tracks are only found near by; the hunter's own blood trails are followed.
            if t.blood || all || t.at.distance(me) < 1200.0 * FOOT {
                dot(o, on(t.at), if t.blood && h.cheats.has(Cheat::Friday13) { 5.0 } else if t.blood { 2.6 } else { 1.8 }, if t.blood { [0.75, 0.03, 0.02, 1.0] } else { [0.18, 0.09, 0.03, 0.8] });
            }
        }
        for l in h.left.iter().filter(|l| l.found || all) {
            let color = if l.what == Leaving::Scrape { [0.95, 0.45, 0.10, 1.0] } else { [0.95, 0.85, 0.35, 1.0] };
            dot(o, on(l.at), 3.4, color);
        }
        for (p, name) in h.known() {
            let (p, buck) = (on(p), !name.is_empty());
            dot(o, p, if buck { 4.0 } else { 3.0 }, if buck { GOLD } else { PALE });
            o.text(&name, beside(p), p.y, 16.0 * unit, GOLD, Align::Left);
        }
        if let Some((truck, _)) = self.renderer.as_ref().and_then(|r| r.scene().truck) {
            let p = on(truck);
            dot(o, p, 5.0, [0.12, 0.3, 0.75, 1.0]);
            o.text("Truck", beside(p), p.y, 20.0 * unit, WHITE, Align::Left);
        }
        if let Some(herd) = &h.herd {
            for (p, name) in [(h.kit.decoy.map(|d| d.0), "Decoy"), (h.kit.dripper, "Dripper")] {
                if let Some(p) = p.map(on) {
                    dot(o, p, 4.0, [0.35, 0.85, 0.35, 1.0]);
                    o.text(name, beside(p), p.y, 20.0 * unit, WHITE, Align::Left);
                }
            }
            for i in h.hit.iter().filter(|&&i| herd.world.deer[i].lying) {
                let p = on(herd.place(*i).0);
                dot(o, p, 5.0, [0.98, 0.7, 0.2, 1.0]);
                o.text("Deer down", beside(p), p.y, 20.0 * unit, GOLD, Align::Left);
            }
        }
        if self.hud.is_none() {
            let p = on(me);
            let way = Vec2::new(h.cam.yaw.cos(), -h.cam.yaw.sin());
            for i in 1..8 {
                dot(o, p + way * i as f32 * 4.5 * unit, 1.4, [0.9, 0.05, 0.05, 1.0]);
            }
            dot(o, p, 6.0, [0.9, 0.05, 0.05, 1.0]);
        }
        o.text("N", m.x, m.y - half + 20.0 * unit, 30.0 * unit, WHITE, Align::Middle);
        let title = self.renderer.as_ref().map_or(String::new(), |r| r.scene().title.clone());
        o.text(&title, m.x, m.y - half - 26.0 * unit, 30.0 * unit, GOLD, Align::Middle);
        o.text(&self.settings.keys.fill(&format!("{}: you    Brown: fresh deer tracks within 1200 feet    Yellow: droppings you found    Orange: scrapes you found    {{map}}: close", if self.hud.is_some() { "Arrow" } else { "Red" })), m.x, m.y + half + 28.0 * unit, 22.0 * unit, PALE, Align::Middle);
    }

    fn draw_pause(&mut self) {
        let choices = self.choices();
        let (o, s) = (&mut self.overlay, self.size);
        let unit = s.y / 1080.0;
        o.fill([0.0, 0.0, s.x, s.y], [0.0, 0.0, 0.0, 0.6]);
        o.text("Paused", s.x / 2.0, s.y * 0.13, 54.0 * unit, GOLD, Align::Middle);
        for (i, text) in choices.iter().enumerate() {
            let r = choice(s, i);
            let over = self.pointer.is_some_and(|p| inside(r, p));
            o.shape(r, if over { [0.16, 0.075, 0.02, 0.95] } else { [0.022, 0.026, 0.031, 0.88] }, if over { GOLD } else { [0.75, 0.80, 0.85, 0.30] }, 9.0 * unit, 1.5 * unit);
            o.text(text, s.x / 2.0, (r[1] + r[3]) / 2.0, 30.0 * unit, WHITE, Align::Middle);
        }
        // The new version has a page for them.
        if self.hud.is_none() {
            controls(o, &self.settings.keys, s.x / 2.0 - 330.0 * unit, s.y * 0.53, unit);
        }
    }

    /// Whether the pointer is on the button of the page with the result.
    fn over_done(&self) -> bool {
        let r = shifted(self.result.children[0].rect, RESULT[0], RESULT[1]);
        self.pointer.map(|p| self.on_canvas(p)).is_some_and(|[x, y]| contains(r, x, y))
    }

    /// What one can do in a pause.
    fn choices(&self) -> Vec<&'static str> {
        [GO_ON, END, SETTINGS, QUIT].into_iter().filter(|&c| c != SETTINGS || self.menu.has_settings()).collect()
    }

    /// The original's page with the result of a hunt.
    fn draw_result(&mut self) -> Any<()> {
        let Some((hunt, t)) = self.hunt.as_ref().and_then(|h| Some((h, h.tagged.as_ref()?))) else { return Ok(()) };
        let (main, done) = (&self.result.pictures[0], &self.result.children[0]);
        let button = &done.pictures[if self.over_done() { 2 } else { 0 }];
        for n in [main, button] {
            self.assets.load(n)?;
        }
        let mut p = Picture::scaled(640, 480, self.assets.font.scale());
        p.fill(p.whole(), TRANSPARENT);
        if let Some(d) = self.assets.picture(main) {
            p.draw(d, d.whole(), shifted(d.whole(), RESULT[0], RESULT[1]));
        }
        if let Some(d) = self.assets.picture(button) {
            p.draw(d, d.whole(), shifted(done.rect, RESULT[0], RESULT[1]));
        }
        let hunter = self.menu.hunter();
        let animal = match t.picture {
            1 => "a doe".into(),
            hunt::FOX => "a fox".into(),
            hunt::CROW => "a crow".into(),
            _ => hunt::one(t.points),
        };
        let font = &self.assets.font;
        let weapon = self.names.get(&hunt.gun.kind.name).cloned().unwrap_or_default();
        font.text(&mut p, &format!("{} took {animal}", hunter.map_or("You", |h| h.name.as_str())), [100, 130, 540, 150], Side::Middle);
        font.text(&mut p, &if t.score < 0 { "Cheated!".into() } else { format!("{} Score: {}", if t.firearm == 0 { "Archery" } else { "Firearm" }, t.score) }, [100, 178, 540, 198], Side::Middle);
        let weight = hunt.takes().map_or(0.0, |t| t.1);
        let lines = [
            format!("Location: {}", hunter.map_or("", |h| h.map_name.as_str())),
            format!("Weapon: {weapon}"),
            format!("Weight: {weight:.0} pounds"),
            format!("Shots fired: {}, hits: {}", hunt.fired, hunt.hits),
        ];
        for (i, l) in lines.iter().enumerate() {
            let y = 236 + i as i32 * 26;
            font.text(&mut p, l, [120, y, 520, y + 20], Side::Left);
        }
        self.overlay.write(self.canvas, &rgba(&p));
        let (at, k) = self.frame();
        self.overlay.fill([0.0, 0.0, self.size.x, self.size.y], [0.0, 0.0, 0.0, 0.35]);
        self.overlay.plain(self.canvas, [at.x, at.y, at.x + 640.0 * k, at.y + 480.0 * k], WHITE, 0.0);
        self.draw_pointer();
        Ok(())
    }
}

const GO_ON: &str = "Go on hunting";
const END: &str = "End the hunt";
const SETTINGS: &str = "Settings";
const QUIT: &str = "Quit the game";

fn choice(s: Vec2, i: usize) -> [f32; 4] {
    let unit = s.y / 1080.0;
    let (w, h) = (210.0 * unit, 62.0 * unit);
    let y = s.y * 0.19 + i as f32 * 84.0 * unit;
    [s.x / 2.0 - w, y, s.x / 2.0 + w, y + h]
}

/// The button of the main menu that changes the version, in the lower left corner of the window.
fn version(s: Vec2) -> [f32; 4] {
    let unit = s.y / 1080.0;
    [16.0 * unit, s.y - 52.0 * unit, 336.0 * unit, s.y - 16.0 * unit]
}

/// What helps against a file that is damaged or missing, after what is wrong. `new`: it is one of
/// our own.
pub fn advice(e: &str, new: bool) -> String {
    // Some already say what to do.
    let file = !e.ends_with('.') && ["The file ", "The files ", "The game's "].iter().any(|s| e.starts_with(s));
    match (file, new) {
        (true, true) => format!("{e}. Unzip the game again to repair it."),
        (true, false) => format!("{e}. Install the original Deer Hunter II again to repair it."),
        _ => e.into(),
    }
}

/// Where a box of this size covers none of the others, as near to the middle as it can be.
fn clear_place(window: Vec2, size: Vec2, others: &[[f32; 4]]) -> Option<Vec2> {
    const STEPS: i32 = 24;
    let gap = window.y * 0.015;
    let room = window - size - Vec2::splat(gap * 2.0);
    if room.x < 0.0 || room.y < 0.0 {
        return None;
    }
    let all = (0..=STEPS).flat_map(|y| (0..=STEPS).map(move |x| Vec2::new(x as f32, y as f32) / STEPS as f32));
    let places = all.map(|f| Vec2::splat(gap) + room * f);
    let free = |p: &Vec2| others.iter().all(|r| p.x + size.x + gap < r[0] || r[2] + gap < p.x || p.y + size.y + gap < r[1] || r[3] + gap < p.y);
    let far = |p: &Vec2| (*p + size / 2.0 - window / 2.0).length();
    places.filter(free).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// Breaks a text into lines of at most this width.
fn wrapped(o: &mut Overlay, text: &str, px: f32, wide: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for part in text.split('\n') {
        let mut line = String::new();
        for word in part.split(' ') {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && o.width(&longer, px) > wide {
                lines.push(std::mem::replace(&mut line, word.into()));
            } else {
                line = longer;
            }
        }
        lines.push(line);
    }
    lines
}

/// A message during the hunt, on a dark strip, so that it can be read over bright leaves.
fn message(o: &mut Overlay, text: &str, x: f32, y: f32, px: f32, color: [f32; 4]) {
    let (w, h) = (o.width(text, px) / 2.0 + px * 0.7, px * 0.72);
    o.shape([x - w, y - h, x + w, y + h], [0.04, 0.05, 0.06, 0.55 * color[3]], [0.0; 4], px * 0.3, 0.0);
    o.text(text, x, y, px, color, Align::Middle);
}

/// The key or button that went down.
fn pressed(i: Input) -> Option<Bound> {
    match i {
        Input::Key(k, true) => Bound::key(k),
        Input::Button(b, true) => Bound::button(b),
        Input::Wheel(by) if by != 0.0 => Some(Bound::Wheel(by > 0.0)),
        Input::Pad(p, true) => Some(Bound::Pad(p)),
        _ => None,
    }
}

fn inside(r: [f32; 4], p: Vec2) -> bool {
    p.x >= r[0] && p.x < r[2] && p.y >= r[1] && p.y < r[3]
}

/// Where a place is on the screen, and how far away.
fn seen(cam: &dh2_preview::render::Camera, s: Vec2, p: Vec3) -> Option<(Vec2, f32)> {
    let f = cam.forward();
    let right = f.cross(Vec3::Z).normalize_or(Vec3::X);
    let d = p - cam.eye;
    let z = d.dot(f);
    let k = s.y / 2.0 / (cam.fov / 2.0).to_radians().tan();
    let at = Vec2::new(d.dot(right), -d.dot(right.cross(f))) / z * k + s / 2.0;
    (z > 1.0).then_some((at, z * (cam.fov / 2.0).to_radians().tan() * 2.0))
}

/// A list of what the keys do.
fn controls(o: &mut Overlay, keys: &Keys, x: f32, y: f32, unit: f32) {
    let px = 22.0 * unit;
    let line = 31.0 * unit;
    o.fill([x - 18.0 * unit, y - 24.0 * unit, x + 690.0 * unit, y + line * HELP.len() as f32], [0.0, 0.0, 0.0, 0.45]);
    for (i, (key, what)) in HELP.iter().enumerate() {
        let y = y + i as f32 * line;
        o.text(&keys.fill(key), x, y, px, GOLD, Align::Left);
        o.text(what, x + 230.0 * unit, y, px, PALE, Align::Left);
    }
}

/// What the hunter carries, with the keys that use it.
fn packed(o: &mut Overlay, h: &Hunt, keys: &Keys, x: f32, below: f32, unit: f32) {
    let k = &h.kit;
    // The decoy and the stand fill two slots.
    let all: Vec<usize> = (0..6).filter(|&i| k.slots[i] != 0 && !k.slots[..i].contains(&k.slots[i])).collect();
    let line = 27.0 * unit;
    for (n, &i) in all.iter().enumerate() {
        let y = below - (all.len() - 1 - n) as f32 * line;
        let Some((name, what)) = ITEMS.get(k.slots[i] as usize - 1) else { continue };
        o.text(&keys.name(Action::Item(i)), x, y, 20.0 * unit, GOLD, Align::Left);
        o.text(name, x + 24.0 * unit, y, 20.0 * unit, WHITE, Align::Left);
        let far = o.width(name, 20.0 * unit);
        o.text(what, x + 36.0 * unit + far, y, 17.0 * unit, [PALE[0], PALE[1], PALE[2], 0.75], Align::Left);
    }
}

const GREEN: Color = [0.62, 0.95, 0.45, 1.0];

/// Where one is, the way back, and the way to the nearest mark.
fn gps(o: &mut Overlay, h: &Hunt, truck: Option<Vec2>, s: Vec2, unit: f32) {
    let me = Vec2::new(h.cam.eye.x, h.cam.eye.y);
    let (x, y, px) = (s.x - 330.0 * unit, 136.0 * unit, 22.0 * unit);
    let mark = h.places.iter().min_by(|a, b| a.1.distance(me).total_cmp(&b.1.distance(me)));
    let below = if mark.is_some() { 144.0 } else { 114.0 };
    o.shape([x - 16.0 * unit, y - 22.0 * unit, s.x - 50.0 * unit, y + below * unit], [0.05, 0.08, 0.04, 0.85], [0.62, 0.95, 0.45, 0.25], 8.0 * unit, 1.5 * unit);
    let green = GREEN;
    o.text(&format!("E {:.0}   N {:.0} feet", me.x / FOOT, me.y / FOOT), x, y, px, green, Align::Left);
    let heading = (90.0 - h.cam.yaw.to_degrees()).rem_euclid(360.0);
    o.text(&format!("Heading {heading:.0}\u{b0}"), x, y + 30.0 * unit, px, green, Align::Left);
    let [hour, minute] = h.clock();
    let noon = if hour < 12 { "am" } else { "pm" };
    o.text(&format!("{}:{minute:02} {noon}   {:.0} feet high", (hour + 11) % 12 + 1, (h.cam.eye.z / FOOT - 5.0).max(0.0)), x, y + 60.0 * unit, px, green, Align::Left);
    let all = [truck.map(|t| ("Truck".into(), t)), mark.map(|m| (format!("Mark {}", m.0), m.1))];
    for (i, (name, at)) in all.into_iter().flatten().enumerate() {
        let d = at - me;
        let to = (90.0 - d.y.atan2(d.x).to_degrees()).rem_euclid(360.0);
        o.text(&format!("{name} {:.0} feet, {to:.0}\u{b0}", d.length() / FOOT), x, y + (90.0 + 30.0 * i as f32) * unit, px, green, Align::Left);
    }
}

/// The directions along the upper edge, with the truck and deer that are down.
fn compass(o: &mut Overlay, h: &Hunt, view: &dh2_preview::render::Camera, s: Vec2, unit: f32) {
    let half = 330.0 * unit;
    let (x, y) = (s.x / 2.0, 34.0 * unit);
    o.fill([x - half, y - 20.0 * unit, x + half, y + 20.0 * unit], [0.0, 0.0, 0.0, 0.32]);
    // Degrees to the right of north; y points there.
    let heading = 90.0 - view.yaw.to_degrees();
    let off = |to: f32| (to - heading + 180.0).rem_euclid(360.0) - 180.0;
    let at = |to: f32| Some(x + off(to) / 65.0 * half).filter(|_| off(to).abs() < 62.0);
    for i in 0..24 {
        let to = i as f32 * 15.0;
        let Some(x) = at(to) else { continue };
        if i % 3 == 0 {
            let name = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][i / 3];
            o.text(name, x, y, if i % 6 == 0 { 26.0 } else { 19.0 } * unit, if i == 0 { GOLD } else { PALE }, Align::Middle);
        } else {
            o.fill([x - unit, y - 5.0 * unit, x + unit, y + 5.0 * unit], [1.0, 1.0, 1.0, 0.5]);
        }
    }
    let mut taken: Vec<f32> = Vec::new();
    for (name, to, far) in h.bearings(view) {
        let x = x + (to / 65.0).clamp(-1.0, 1.0) * half;
        o.fill([x - 1.5 * unit, y + 12.0 * unit, x + 1.5 * unit, y + 24.0 * unit], GREEN);
        // The nearest ones first, where there is no room for all.
        if taken.iter().all(|t| (t - x).abs() > 92.0 * unit) {
            o.text(&format!("{name} {far:.0} ft"), x, y + 38.0 * unit, 18.0 * unit, GREEN, Align::Middle);
            taken.push(x);
        }
    }
    let Some(herd) = &h.herd else { return };
    for i in h.hit.iter().filter(|&&i| herd.world.deer[i].lying) {
        let d = herd.place(*i).0 - Vec2::new(view.eye.x, view.eye.y);
        let to = 90.0 - d.y.atan2(d.x).to_degrees();
        let x = at(to).unwrap_or(x + half.copysign(off(to)));
        o.fill([x - 4.0 * unit, y + 12.0 * unit, x + 4.0 * unit, y + 24.0 * unit], GOLD);
        o.text(&format!("{:.0} ft", d.length() / FOOT), x, y + 38.0 * unit, 18.0 * unit, GOLD, Align::Middle);
    }
}
