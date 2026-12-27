//! dh2-hunt: Deer Hunter II from its menus to a hunt, with modern graphics and controls.
#![windows_subsystem = "windows"]

mod art;
mod cheats;
mod damage;
mod ears;
mod fault;
mod folder;
mod game;
mod held;
mod hud;
mod hunt;
mod kit;
mod overlay;
mod pads;
mod range;
mod keep;
mod keys;
mod settings;
mod rest;
mod solid;
mod splash;
mod test;
mod voice;
mod weapon;

use dh2_formats::{export, pack};
use dh2_preview::render;
use dh2_preview::scene::Any;
use game::{Ask, Game, Input};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
use winit::window::{CursorGrabMode, Fullscreen, Icon, Window, WindowId};

const HELP: &str = "\
dh2-hunt [GAME] [HUNTERS] [--window] plays, in the whole screen or in a window. GAME is the folder
    of the new assets, or of the original Deer Hunter II, which is only read. Without it, the
    version that was played the last time is taken, or the new one, and there must be a copy of the
    original in a usual place: see folder.rs. F2 in the main menu changes it.
    The hunters and their trophies are kept in the file HUNTERS, or else in Hunter.cfg beside this
    program. The first time they are copied from the original game
dh2-hunt GAME HUNTERS --quiet        the same in a window that leaves the mouse and keyboard alone, without sound
dh2-hunt GAME --test FOLDER          plays a hunt by itself, without a window or sound, and saves
    pictures of it in FOLDER. --maps instead looks at every map, --wildlife at a fox and a crow,
    --weapons at every weapon, --range walks about the shelter of the target range and rests every
    weapon there, --controller uses only a game controller,
    --rooms walks into a barn and a cabin, --places climbs the fire tower and walks through the
    farmhouse and the ruined cabin, and
    --speed measures how fast each quality is. DH2_CARD=software draws without the graphics card";

pub struct Card {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: wgpu::Adapter,
}

/// The graphics card, through Vulkan, or DirectX 12 where that doesn't work. Only one of them is
/// started: with both, NVIDIA's driver for DirectX, which had nothing to do, now and then crashed
/// at the end of the program.
pub fn card(window: Option<&Arc<Window>>) -> Any<(Card, Option<wgpu::Surface<'static>>)> {
    let ways = match wgpu::Backends::from_env() {
        _ if software() => vec![wgpu::Backends::DX12],
        Some(b) => vec![b],
        None => vec![wgpu::Backends::VULKAN, wgpu::Backends::DX12],
    };
    let mut why = None;
    for (i, &b) in ways.iter().enumerate() {
        match card_through(b, window, i + 1 == ways.len()) {
            Ok(c) => return Ok(c),
            Err(e) => why = Some(e),
        }
    }
    Err(why.unwrap_or_else(|| "there is no graphics card".into()))
}

/// For measuring: Windows' own drawing on the processor, which is slower than any graphics card.
fn software() -> bool {
    std::env::var("DH2_CARD").is_ok_and(|v| v == "software")
}

/// The faster card, if there are two. One that is only a program is far too slow, so that it has to
/// be allowed.
fn card_through(backends: wgpu::Backends, window: Option<&Arc<Window>>, any: bool) -> Any<(Card, Option<wgpu::Surface<'static>>)> {
    let mut about = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    about.backends = backends;
    let instance = wgpu::Instance::new(about);
    let surface = window.map(|w| instance.create_surface(w.clone())).transpose()?;
    let options = wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: surface.as_ref(), force_fallback_adapter: software(), ..Default::default() };
    let adapter = pollster::block_on(instance.request_adapter(&options))?;
    if !any && adapter.get_info().device_type == wgpu::DeviceType::Cpu {
        return Err("there is no graphics card".into());
    }
    eprintln!("Drawing with {} ({:?})", adapter.get_info().name, adapter.get_info().backend);
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY, ..Default::default() }))?;
    Ok((Card { device, queue, adapter }, surface))
}

struct Shown {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    game: Game,
}

/// How far the files of the original are copied from its CD.
enum Copying {
    Percent(u32),
    Done(Result<PathBuf, String>),
}

fn copying(percent: u32) -> String {
    format!("Copying the original Deer Hunter II from its CD: {percent} %\n\nThis is needed only once.")
}

struct App {
    dir: PathBuf,
    save: PathBuf,
    full: bool,
    quiet: bool,
    shown: Option<Shown>,
    last: Instant,
    /// What the pointer was told last: held, and visible.
    pointer: Option<(bool, bool)>,
    front: bool,
    failed: Option<String>,
    copying: Option<std::sync::mpsc::Receiver<Copying>>,
    pads: Option<pads::Pads>,
}

impl App {
    fn open(&mut self, events: &ActiveEventLoop) -> Any<()> {
        let full = self.full.then_some(Fullscreen::Borderless(None));
        let look = Window::default_attributes().with_title("Deer Hunter II").with_inner_size(winit::dpi::LogicalSize::new(1600, 900)).with_fullscreen(full).with_active(!self.quiet).with_skip_taskbar(self.quiet).with_window_icon(Icon::from_resource(1, None).ok()).with_visible(false);
        // A test isn't to be in anybody's way.
        let look = if self.quiet { look.with_position(winit::dpi::PhysicalPosition::new(-20000, -20000)) } else { look };
        let window = Arc::new(events.create_window(look)?);
        let splash = splash::Splash::show(&window, &self.dir);
        let (Card { device, queue, adapter }, surface) = card(Some(&window))?;
        let surface = surface.ok_or("the window can't be drawn to")?;
        let size = window.inner_size();
        let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("the window can't be drawn to")?;
        if let Some(f) = surface.get_capabilities(&adapter).formats.into_iter().find(|f| f.is_srgb()) {
            config.format = f;
        }
        surface.configure(&device, &config);
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32);
        // Quiet in both ways.
        let ears = if self.quiet { ears::Ears::Nothing } else { ears::card(&self.dir) };
        let mut game = match (Game::new(&self.dir, &self.save, &device, &queue, config.format, ears, seed), folder::new_assets()) {
            // Or a damaged original, which is started because it was played last, would lock the
            // player out of the new version as well.
            (Err(e), Some(new)) if !pack::is_new(&self.dir) => {
                let ears = if self.quiet { ears::Ears::Nothing } else { ears::card(&new) };
                let mut game = Game::new(&new, &self.save, &device, &queue, config.format, ears, seed)?;
                game.failed = Some(format!("The original version can't be played, so this is the new one. {}", game::advice(&e.to_string(), false)));
                self.dir = new;
                game
            }
            (game, _) => game?,
        };
        game.is_full_screen(self.full);
        game.open(&splash);
        window.set_min_inner_size(Some(winit::dpi::LogicalSize::new(640, 480)));
        self.shown = Some(Shown { window, surface, config, device, queue, game });
        self.last = Instant::now();
        Ok(())
    }

    /// Holds the pointer while the mouse turns the view.
    fn hold_pointer(&mut self) {
        let Some(s) = &self.shown else { return };
        let held = self.front && s.game.takes_mouse();
        let wanted = (held, !held && (!self.front || s.game.shows_pointer()));
        if self.pointer == Some(wanted) {
            return;
        }
        self.pointer = Some(wanted);
        if wanted.0 {
            let _ = s.window.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| s.window.set_cursor_grab(CursorGrabMode::Confined));
        } else {
            let _ = s.window.set_cursor_grab(CursorGrabMode::None);
        }
        s.window.set_cursor_visible(wanted.1);
    }

    /// Goes on with the other version, whose files are in this folder.
    fn play(&mut self, to: PathBuf) {
        let Some(s) = &mut self.shown else { return };
        // There is only one sound card.
        s.game.ears = ears::Ears::Nothing;
        let ears = if self.quiet { ears::Ears::Nothing } else { ears::card(&to) };
        match Game::new(&to, &self.save, &s.device, &s.queue, s.config.format, ears, s.game.seed) {
            Ok(mut g) => {
                g.is_full_screen(s.window.fullscreen().is_some());
                folder::remember(&to);
                (s.game, self.dir) = (g, to);
            }
            Err(e) => {
                s.game.failed = Some(format!("The other version can't be played. {}", game::advice(&e.to_string(), pack::is_new(&to))));
                s.game.ears = if self.quiet { ears::Ears::Nothing } else { ears::card(&self.dir) };
            }
        }
    }

    /// Copies the original from its CD, while the menu shows how far it is.
    fn copy(&mut self, from: PathBuf) {
        let Some(s) = &mut self.shown else { return };
        let (tell, news) = std::sync::mpsc::channel();
        s.game.busy = Some(copying(0));
        self.copying = Some(news);
        std::thread::spawn(move || {
            let done = folder::copy(&from, |p| _ = tell.send(Copying::Percent(p))).map_err(|e| e.to_string());
            let _ = tell.send(Copying::Done(done));
        });
    }

    fn step(&mut self, events: &ActiveEventLoop) -> Any<()> {
        fault::note_problems();
        let dt = self.last.elapsed().as_secs_f32().min(0.1);
        self.last = Instant::now();
        let Some(s) = &mut self.shown else { return Ok(()) };
        use wgpu::CurrentSurfaceTexture as T;
        let frame = match s.surface.get_current_texture() {
            T::Success(t) => t,
            T::Suboptimal(_) | T::Outdated | T::Lost => {
                s.surface.configure(&s.device, &s.config);
                return Ok(());
            }
            _ => return Ok(()),
        };
        let size = (s.config.width, s.config.height);
        if let Some(p) = &mut self.pads {
            p.read(&mut s.game, self.front);
        }
        s.game.step(dt, &frame.texture.create_view(&Default::default()), size)?;
        s.queue.present(frame);
        if let Some(news) = self.copying.as_ref().and_then(|c| c.try_iter().last()) {
            match news {
                Copying::Percent(p) => s.game.busy = Some(copying(p)),
                Copying::Done(done) => {
                    (self.copying, s.game.busy) = (None, None);
                    match done {
                        Ok(to) => self.play(to),
                        Err(e) => s.game.failed = Some(format!("The files couldn't be copied from the CD: {e}")),
                    }
                    return Ok(());
                }
            }
        }
        for a in std::mem::take(&mut s.game.asks) {
            match a {
                Ask::Quit => events.exit(),
                Ask::Version => {
                    // Questions would be behind a window that fills the screen.
                    let full = s.window.fullscreen();
                    s.window.set_fullscreen(None);
                    let to = folder::other(&self.dir);
                    s.window.set_fullscreen(full);
                    match to {
                        Ok(Some(folder::Copy::Ready(to))) => self.play(to),
                        Ok(Some(folder::Copy::Disc(from))) => self.copy(from),
                        Ok(None) => (),
                        Err(e) => s.game.failed = Some(format!("The other version can't be played: {e}")),
                    }
                    break;
                }
                Ask::FullScreen => {
                    let full = s.window.fullscreen().is_none().then_some(Fullscreen::Borderless(None));
                    s.game.set_full_screen(full.is_some());
                    s.window.set_fullscreen(full);
                }
                Ask::Trophy => {
                    let folder = self.save.parent().unwrap_or(Path::new("."));
                    s.game.failed = Some(match s.game.keep_trophy(folder) {
                        Ok(file) => format!("The trophy is saved as a picture:\n{}", file.display()),
                        Err(e) => format!("The picture of the trophy can't be saved: {e}"),
                    });
                }
                Ask::Picture => {
                    let (device, queue, format) = (s.device.clone(), s.queue.clone(), s.config.format);
                    let mut result = Ok(());
                    let p = render::read(&device, &queue, format, size, |out| result = s.game.step(0.0, out, size))?;
                    result?;
                    let folder = self.save.parent().unwrap_or(Path::new("."));
                    if let Some(name) = (1..1000).map(|i| folder.join(format!("Deer Hunter II {i}.png"))).find(|n| !n.exists()) {
                        export::png(&name, size.0, size.1, &p)?;
                    }
                }
            }
        }
        self.hold_pointer();
        Ok(())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.shown.is_none() {
            if let Err(e) = self.open(events) {
                self.failed = Some(game::advice(&e.to_string(), pack::is_new(&self.dir)));
                events.exit();
            }
        }
    }

    /// The window was closed, perhaps in the middle of a hunt.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(s) = &mut self.shown {
            s.game.ears = ears::Ears::Nothing;
            s.game.failed = None;
            s.game.close();
            self.failed = self.failed.take().or(s.game.failed.take());
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let WindowEvent::RedrawRequested = event {
            if let Err(e) = self.step(events) {
                self.failed = Some(game::advice(&e.to_string(), pack::is_new(&self.dir)));
                events.exit();
            }
            if let Some(s) = &self.shown {
                s.window.request_redraw();
            }
            return;
        }
        if let WindowEvent::Focused(front) = event
            && !self.quiet
        {
            self.front = front;
            self.pointer = None;
        }
        let Some(s) = &mut self.shown else { return };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::Focused(false) => s.game.input(Input::Left),
            WindowEvent::CursorMoved { position, .. } => s.game.input(Input::At(position.x as f32, position.y as f32)),
            WindowEvent::MouseInput { state, button, .. } => s.game.input(Input::Button(button, state == ElementState::Pressed)),
            WindowEvent::MouseWheel { delta, .. } => s.game.input(Input::Wheel(match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
            })),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                (s.config.width, s.config.height) = (size.width, size.height);
                s.surface.configure(&s.device, &s.config);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let down = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(k) = event.physical_key
                    && !(event.repeat && s.game.hunting())
                {
                    s.game.input(Input::Key(k, down));
                }
                if down {
                    for c in event.text.iter().flat_map(|t| t.chars()) {
                        s.game.input(Input::Text(c));
                    }
                }
            }
            _ => (),
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: winit::event::DeviceId, event: DeviceEvent) {
        if let (DeviceEvent::MouseMotion { delta: (x, y) }, true, Some(s)) = (event, self.front, &mut self.shown) {
            if s.game.takes_mouse() {
                s.game.input(Input::Moved(x as f32, y as f32));
            }
        }
    }
}

fn run(mut args: Vec<String>) -> Any<()> {
    let window = args.iter().position(|a| a == "--window").map(|i| args.remove(i)).is_some();
    let quiet = args.iter().position(|a| a == "--quiet").map(|i| args.remove(i)).is_some();
    if args.first().is_some_and(|a| a.starts_with('-')) {
        println!("{HELP}");
        return Ok(());
    }
    let dir = match args.first() {
        Some(d) => d.into(),
        None => match folder::last_played()? {
            Some(d) => d,
            None => return Ok(()),
        },
    };
    if let [_, k, out] = &args[..]
        && ["--test", "--maps", "--wildlife", "--weapons", "--range", "--pages", "--speed", "--weather", "--rooms", "--places", "--holes", "--hunts", "--cheats", "--controller", "--switch"].contains(&k.as_str())
    {
        return test::play(&dir, Path::new(out), k);
    }
    if let [_, k, out] = &args[..]
        && k == "--damage"
    {
        return damage::run(&dir, Path::new(out));
    }
    // Not the name of a file: a test that this version doesn't know must not start the game.
    if let Some(a) = args.iter().skip(1).find(|a| a.starts_with("--")) {
        return Err(format!("{a} is unknown").into());
    }
    let save = match args.get(1) {
        Some(p) => p.into(),
        None => {
            // Someone may have put this program into the folder of the original.
            let own = std::env::current_exe()?;
            let same = own.parent().and_then(|p| p.canonicalize().ok()) == dir.canonicalize().ok();
            own.with_file_name(if same { "Hunter of dh2-hunt.cfg" } else { "Hunter.cfg" })
        }
    };
    // Never the original's own file.
    let real = |p: &Path| p.canonicalize().ok();
    if real(&save).is_some_and(|p| Some(p) == real(&dir.join("Hunter.cfg"))) {
        return Err("The hunters can't be kept in the original game's own file".into());
    }
    let full = !window && !quiet && settings::Settings::beside(&save).full_screen;
    let mut app = App { dir, save, full, quiet, shown: None, last: Instant::now(), pointer: None, front: !quiet, failed: None, copying: None, pads: if quiet { None } else { pads::Pads::open() } };
    EventLoop::new()?.run_app(&mut app)?;
    let failed = app.failed.take();
    // The window must not cover the message, if there is one.
    if let Some(s) = &app.shown {
        s.window.set_visible(false);
    }
    // The program ends right after this. Taking the graphics card's things apart first would only
    // give the driver's own threads a chance to crash: NVIDIA's did, with DirectX 12.
    std::mem::forget(app);
    failed.map_or(Ok(()), |e| Err(e.into()))
}

fn main() {
    fault::watch();
    let run = std::panic::catch_unwind(|| run(std::env::args().skip(1).collect()));
    // What happened is in the report by now.
    fault::note_problems();
    let run = run.unwrap_or_else(|_| Err("Something went wrong in the game itself. \"Crash report.txt\", beside the program, says what. Your hunters are safe.".into()));
    if let Err(e) = run {
        eprintln!("{e}");
        if !std::env::args().any(|a| a.starts_with("--") && a != "--window") {
            folder::tell(&format!("Deer Hunter II can't go on.\n\n{}", game::advice(&e.to_string(), true)));
        }
        fault::end(1);
    }
    fault::end(0);
}
