//! dh2-menu: tries the menus. It never writes to the game's folder, and is silent without --sound.
//! Built as a console program, so that `play` can say what happens.

use dh2_formats::saves::Hunters;
use dh2_menu::{Key, Menu, assets, sounds};
use dh2_sound::{RATE, wav};
use std::path::Path;

const HELP: &str = "\
dh2-menu window GAME [HUNTERS] [--sound]     shows the menus in a window. Changes to the hunters are
    written to the file HUNTERS and read from it the next time, or else forgotten
dh2-menu play GAME STEPS OUT.png     does the steps and saves what is on the screen then
dh2-menu listen GAME STEPS OUT.wav   does the steps and saves what is heard meanwhile
    steps, with a comma between them: X:Y (mouse goes there), X:Y! (and clicks),
    +MS (time passes), =TEXT (types), enter, escape. For example 320:240!,+9000,1100:230!";

fn main() -> assets::Any<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let sound = args.last().is_some_and(|a| a == "--sound");
    args.truncate(args.len() - sound as usize);
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["window", game] => window(Path::new(game), None, sound),
        ["window", game, hunters] => window(Path::new(game), Some(Path::new(hunters)), sound),
        ["play", game, steps, out] => play(Path::new(game), steps, Path::new(out)),
        ["listen", game, steps, out] => listen(Path::new(game), steps, Path::new(out)),
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}

fn open(game: &Path, hunters: &Path) -> assets::Any<(Menu, assets::Assets)> {
    let hunters = match std::fs::read(hunters) {
        Ok(d) => Hunters::read(&d)?,
        Err(_) => Hunters::default(),
    };
    let menu = Menu::new(assets::read_screens(game)?, assets::read_locations(game)?, hunters, 0);
    Ok((menu, assets::Assets::open(game)?))
}

fn window(game: &Path, own: Option<&Path>, sound: bool) -> assets::Any<()> {
    if let Some(file) = own {
        let folder = std::path::absolute(file)?.parent().map(Path::to_path_buf).unwrap_or_default();
        if folder.canonicalize()?.starts_with(game.canonicalize()?) {
            return Err("the hunters can't be written into the game's folder".into());
        }
    }
    let first = own.filter(|f| f.exists()).map_or_else(|| game.join("Hunter.cfg"), Path::to_path_buf);
    let (mut m, mut a) = open(game, &first)?;
    let speaker = if sound {
        // The menus work without a sound card too.
        sounds::speaker(game).unwrap_or_else(|e| {
            println!("no sound: {e}");
            None
        })
    } else {
        None
    };
    dh2_menu::window::run(&mut m, &mut a, speaker.as_ref(), |m| {
        if let Some(file) = own {
            std::fs::write(file, m.hunters.write())?;
        }
        Ok(())
    })
}

fn play(game: &Path, steps: &str, out: &Path) -> assets::Any<()> {
    let (mut m, mut a) = open(game, &game.join("Hunter.cfg"))?;
    let mut pointer = false;
    follow(&mut m, steps, |step, m| {
        pointer |= step.contains(':');
        let events = m.events();
        if !events.is_empty() {
            println!("{step}: {events:?}");
        }
    })?;
    println!("{:?} {:?}", m.screen, m.dialog);
    m.draw(&mut a, pointer)?.write_png(out)
}

fn listen(game: &Path, steps: &str, out: &Path) -> assets::Any<()> {
    let (mut m, _) = open(game, &game.join("Hunter.cfg"))?;
    let mut s = sounds::open(game)?;
    let mut heard = Vec::new();
    follow(&mut m, steps, |_, m| {
        // Two samples, left and right, for each frame.
        let until = m.now() as usize * RATE as usize / 1000;
        heard.extend(s.render(until - heard.len() / 2));
        m.events().iter().for_each(|e| sounds::obey(&mut s, e));
    })?;
    Ok(std::fs::write(out, wav::write_stereo(RATE, &heard))?)
}

/// Does the steps, and tells `after` when each is done and whenever time has passed.
fn follow(m: &mut Menu, steps: &str, mut after: impl FnMut(&str, &mut Menu)) -> assets::Any<()> {
    after("start", m);
    for step in steps.split(',').filter(|s| !s.is_empty()) {
        if let Some(ms) = step.strip_prefix('+') {
            for _ in 0..ms.parse::<u32>()? / 11 {
                m.tick(m.now() + 11);
                after(step, m);
            }
        } else if let Some(text) = step.strip_prefix('=') {
            text.chars().for_each(|c| m.letter(c));
        } else if let Some((x, y)) = step.split_once(':') {
            let click = y.ends_with('!');
            m.mouse_move(x.parse()?, y.trim_end_matches('!').parse()?);
            if click {
                m.mouse_down();
                m.mouse_up();
            }
        } else {
            m.key(match step {
                "enter" => Key::Enter,
                "escape" => Key::Escape,
                _ => Key::Other,
            });
        }
        after(step, m);
    }
    Ok(())
}
