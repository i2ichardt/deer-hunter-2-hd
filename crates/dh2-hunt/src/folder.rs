//! Which version to play: with our new assets, or with the files of the player's own copy of the
//! original. This is a mod of that game, so it needs the copy for both. It is looked for here: in
//! the usual folders, and on a CD, whose files are copied.

use dh2_formats::pack;
use dh2_preview::scene::Any;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

const NOTE: &str = "Game folder.txt";
/// What was copied from the CD, beside this program.
const COPIED: &str = "Original game";
const EXE: &str = "Deer Hunter 2.exe";
const NEEDED: [&str; 5] = ["DH2.cat", EXE, "Graphics", "Resources", "Sound"];

/// The player's copy of the original.
#[derive(Debug, Clone, PartialEq)]
pub enum Copy {
    /// It can be played from this folder.
    Ready(PathBuf),
    /// It is laid out as on the CD, with the maps in a folder of their own, and slow.
    Disc(PathBuf),
}

fn has_maps(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|all| all.flatten().any(|f| is(&f.path(), "gmx")))
}

fn is(file: &Path, ending: &str) -> bool {
    file.extension().and_then(OsStr::to_str).is_some_and(|e| e.eq_ignore_ascii_case(ending))
}

fn look(dir: &Path) -> Option<Copy> {
    if !NEEDED.iter().all(|n| dir.join(n).exists()) {
        return None;
    }
    if has_maps(dir) {
        return Some(Copy::Ready(dir.into()));
    }
    has_maps(&dir.join("Maps")).then(|| Copy::Disc(dir.into()))
}

/// The same for what a player chose, who may have taken a folder inside of it or around it.
fn look_near(dir: &Path) -> Option<Copy> {
    let inside = || std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.is_dir());
    look(dir).or_else(|| look(dir.parent()?)).or_else(|| inside().find_map(|p| look(&p)))
}

fn own() -> Any<PathBuf> {
    Ok(std::env::current_exe()?.parent().ok_or("this program is nowhere")?.into())
}

/// The folder with the new assets, beside this program or where `DH2_ASSETS` says.
pub fn new_assets() -> Option<PathBuf> {
    let beside = || Some(own().ok()?.join("assets"));
    std::env::var_os("DH2_ASSETS").map(PathBuf::from).or_else(beside).filter(|d| pack::is_new(d))
}

const CHOICE: &str = "Version.txt";

/// The version that was played the last time, or the new one the first time. None if there is no
/// copy of the original, which both need: the installer puts one beside this program.
pub fn last_played() -> Any<Option<PathBuf>> {
    let new = new_assets();
    // Windows can start a program inside a zip file, but then it is all alone.
    let original = match find(if new.is_some() { NEEDS } else { ALONE })? {
        Some(Copy::Ready(p)) => p,
        Some(Copy::Disc(from)) => {
            say(COPYING, rfd::MessageLevel::Info);
            copy(&from, |_| ())?
        }
        None => return Ok(None),
    };
    let last = std::fs::read_to_string(own()?.join(CHOICE)).unwrap_or_default();
    Ok(Some(which(new, original, &last)))
}

fn which(new: Option<PathBuf>, original: PathBuf, last: &str) -> PathBuf {
    match new {
        Some(new) if last.trim() != "original" => new,
        _ => original,
    }
}

/// The other version than the one in `dir`. None if there is none, or the player doesn't want to
/// say where it is.
pub fn other(dir: &Path) -> Any<Option<Copy>> {
    if pack::is_new(dir) { find(WHAT) } else { Ok(new_assets().map(Copy::Ready)) }
}

/// The version in `dir` is played now, and the next time too.
pub fn remember(dir: &Path) {
    if let Ok(own) = own() {
        // Only saves choosing again.
        let _ = std::fs::write(own.join(CHOICE), if pack::is_new(dir) { "new" } else { "original" });
    }
}

/// The folder of the original beside this program, where it was the last time, or in a usual
/// place.
fn installed() -> Any<Option<PathBuf>> {
    let own = own()?;
    let mut places: Vec<PathBuf> = std::fs::read_to_string(own.join(NOTE)).ok().map(|s| s.trim().into()).into_iter().collect();
    places.push(own.clone());
    places.push(own.join(COPIED));
    places.extend(own.parent().map(Into::into));
    let homes = ["USERPROFILE", "ProgramFiles(x86)", "ProgramFiles", "SystemDrive"];
    for home in homes.iter().filter_map(std::env::var_os) {
        // "C:" alone would mean the current folder of that drive.
        let mut home = home;
        home.push("\\");
        let home = PathBuf::from(home);
        // Where the installer of this mod puts it.
        places.push(home.join("Deer Hunter II HD").join(COPIED));
        for maker in ["", "WizardWorks", "GT Interactive", "Sunstorm Interactive", "Games"] {
            places.push(home.join(maker).join("Deer Hunter II"));
            places.push(home.join(maker).join("Deer Hunter 2"));
        }
    }
    Ok(places.iter().find_map(|p| match look(p) {
        Some(Copy::Ready(p)) => Some(p),
        _ => None,
    }))
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn SetErrorMode(mode: u32) -> u32;
}

/// A CD in a drive, or a disc image that Windows shows as one.
fn on_disc() -> Option<Copy> {
    const CD: u32 = 5;
    const NO_QUESTIONS: u32 = 1;
    ('A'..='Z').map(|c| format!("{c}:\\")).find_map(|root| {
        let name: Vec<u16> = root.encode_utf16().chain([0]).collect();
        // SAFETY: the name ends with a zero. An empty drive must not make Windows ask for a disc.
        let is_cd = unsafe {
            SetErrorMode(NO_QUESTIONS);
            GetDriveTypeW(name.as_ptr()) == CD
        };
        is_cd.then(|| look(Path::new(&root)))?
    })
}

const NEEDS: &str = "This is a mod for Deer Hunter II from 1998, and it needs your own copy of that game. It isn't in the usual folders, and no Deer Hunter II CD is in a drive.

The easiest way is to close this and use \"Install Deer Hunter II HD\" from the download.

If the original is installed on this PC, you can also click OK and choose its folder. If you have the CD, put it in the drive, click OK and choose that drive.";

const COPYING: &str = "Your Deer Hunter II CD was found. Click OK to copy the game from it. That takes a few minutes and is needed only once. The game then starts by itself.";

const WHAT: &str = "To play the original version, the game needs the files of your own copy of Deer Hunter II from 1998. They aren't in the usual folders, and no Deer Hunter II CD is in a drive.

If the game is installed on this PC, click OK and choose its folder.

If you have the CD, put it in the drive, click OK and choose that drive. If you have a disc image (.iso), double-click it first: Windows then shows it as a drive.

Click Cancel to go back.";

const ALONE: &str = "The folder \"assets\" isn't beside this program.

If you started it from inside the zip file, click Cancel and unzip all of that first: right-click it and choose \"Extract All...\". Then start the game from the new folder.

To play only the original version from 1998, click OK and choose its folder or CD.";

/// What is wrong with a folder that isn't the original's.
fn wrong(dir: &Path) -> String {
    let again = "\n\nClick OK to choose another folder, or Cancel to go back.";
    if dir.join(EXE).exists() {
        let missing: Vec<&str> = NEEDED.into_iter().filter(|n| !dir.join(n).exists()).collect();
        let missing = if missing.is_empty() { "its maps".into() } else { missing.join(", ") };
        return format!("Deer Hunter II is in this folder, but a part of it is missing: {missing}.\n\nIt may have been installed so that it needs the CD to play. Put the CD in the drive and choose that drive instead.{again}");
    }
    format!("Deer Hunter II isn't in this folder:\n{}\n\nThe right one has the file \"{EXE}\" in it, and the folders \"Graphics\", \"Resources\" and \"Sound\". Other Deer Hunter games don't work here.{again}", dir.display())
}

/// The original, from the player if need be. None if they don't want to say.
fn find(question: &str) -> Any<Option<Copy>> {
    if let Some(p) = installed()? {
        return Ok(Some(Copy::Ready(p)));
    }
    if let Some(disc) = on_disc() {
        return Ok(Some(disc));
    }
    let mut text = question.to_string();
    loop {
        let go = rfd::MessageDialog::new().set_title("Deer Hunter II").set_description(text).set_buttons(rfd::MessageButtons::OkCancel).show();
        if go != rfd::MessageDialogResult::Ok {
            return Ok(None);
        }
        // The CD may have been put in by now.
        if let Some(disc) = on_disc() {
            return Ok(Some(disc));
        }
        let Some(p) = rfd::FileDialog::new().set_title("Choose the folder of Deer Hunter II, or its CD").pick_folder() else { return Ok(None) };
        let found = look_near(&p);
        if let Some(Copy::Ready(p)) = &found {
            // Only saves asking again.
            let _ = std::fs::write(own()?.join(NOTE), p.to_string_lossy().as_bytes());
        }
        if found.is_some() {
            return Ok(found);
        }
        text = wrong(&p);
    }
}

/// Copies what the game needs from the CD to a folder beside this program, and tells how much of it
/// is done, in percent.
pub fn copy(disc: &Path, tell: impl Fn(u32)) -> Any<PathBuf> {
    copy_to(disc, &own()?.join(COPIED), tell)
}

fn copy_to(disc: &Path, to: &Path, tell: impl Fn(u32)) -> Any<PathBuf> {
    // Only a whole one gets the right name.
    let part = to.with_extension("part");
    let mut files = Vec::new();
    for name in ["Graphics", "Resources", "Sound"] {
        list(&disc.join(name), Path::new(name), &mut files)?;
    }
    for name in ["DH2.cat", EXE] {
        files.push((disc.join(name), name.into()));
    }
    // The title page.
    for name in ["splash.bmp", "splash.wav"] {
        if disc.join(name).is_file() {
            files.push((disc.join(name), name.into()));
        }
    }
    for f in std::fs::read_dir(disc)?.chain(std::fs::read_dir(disc.join("Maps"))?) {
        let f = f?.path();
        if is(&f, "gmx") || is(&f, "adf") {
            files.push((f.clone(), f.file_name().unwrap_or_default().into()));
        }
    }
    let size = |f: &Path| std::fs::metadata(f).map_or(0, |m| m.len());
    let all: u64 = files.iter().map(|f| size(&f.0)).sum::<u64>().max(1);
    if part.exists() {
        std::fs::remove_dir_all(&part)?;
    }
    let mut done = 0;
    for (from, name) in &files {
        tell((done * 100 / all) as u32);
        let to = part.join(name);
        std::fs::create_dir_all(to.parent().unwrap_or(&part))?;
        // Not fs::copy: files from a CD would stay read-only.
        std::fs::read(from).and_then(|b| std::fs::write(&to, b)).map_err(|e| format!("{}: {e}", from.display()))?;
        done += size(from);
    }
    if to.exists() {
        std::fs::remove_dir_all(to)?;
    }
    std::fs::rename(&part, to)?;
    match look(to) {
        Some(Copy::Ready(p)) => Ok(p),
        _ => Err("the copy isn't complete".into()),
    }
}

/// All files in a folder, and their names from there.
fn list(dir: &Path, name: &Path, all: &mut Vec<(PathBuf, PathBuf)>) -> Any<()> {
    for f in std::fs::read_dir(dir)? {
        let f = f?;
        let name = name.join(f.file_name());
        if f.path().is_dir() { list(&f.path(), &name, all)? } else { all.push((f.path(), name)) }
    }
    Ok(())
}

pub fn tell(text: &str) {
    say(text, rfd::MessageLevel::Error);
}

fn say(text: &str, level: rfd::MessageLevel) {
    rfd::MessageDialog::new().set_title("Deer Hunter II").set_level(level).set_description(text).show();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny copy of the original; the maps are where `maps` says.
    fn game(name: &str, maps: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dh2-folder-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for f in ["DH2.cat", EXE, "Graphics/a.bmp", "Resources/b.mip", "Sound/deep/c.wav", "Fox.adf"].map(String::from).into_iter().chain([format!("{maps}GA1.GMX")]) {
            let f = dir.join(f);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "x").unwrap();
        }
        dir
    }

    #[test]
    fn an_installed_copy_is_found_also_from_near_it() {
        let dir = game("near", "");
        let ready = Some(Copy::Ready(dir.clone()));
        assert_eq!((look(&dir), look_near(&dir.join("Sound"))), (ready.clone(), ready.clone()));
        let around = std::env::temp_dir().join(format!("dh2-folder-around-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&around);
        std::fs::create_dir_all(&around).unwrap();
        assert_eq!(look_near(&around.join("nothing")), None);
        std::fs::rename(&dir, around.join("DH2")).unwrap();
        assert_eq!(look_near(&around), Some(Copy::Ready(around.join("DH2"))));
        std::fs::remove_dir_all(&around).unwrap();
    }

    #[test]
    fn a_disc_is_copied_as_the_game_wants_it() {
        let disc = game("disc", "Maps/");
        assert_eq!(look(&disc), Some(Copy::Disc(disc.clone())));
        let to = disc.join("to/Original game");
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        let last = std::cell::Cell::new(0);
        assert_eq!(copy_to(&disc, &to, |p| last.set(p)).unwrap(), to);
        assert!(last.get() > 50 && to.join("GA1.GMX").exists() && to.join("Fox.adf").exists() && to.join("Sound/deep/c.wav").exists());
        assert!(!to.with_extension("part").exists());
        std::fs::remove_dir_all(&disc).unwrap();
    }

    /// With DH2_DISC, a folder laid out as the CD: copies it to DH2_DISC_TO, to be played from there.
    #[test]
    #[ignore = "needs DH2_DISC and DH2_DISC_TO"]
    fn a_whole_disc_is_copied() {
        let [from, to] = ["DH2_DISC", "DH2_DISC_TO"].map(|n| PathBuf::from(std::env::var_os(n).unwrap()));
        assert!(matches!(look_near(&from), Some(Copy::Disc(_))));
        assert_eq!(copy_to(&from, &to, |_| ()).unwrap(), to);
    }

    #[test]
    fn it_starts_what_was_played_the_last_time() {
        let [new, old] = ["assets", "Original game"].map(PathBuf::from);
        for (assets, last, want) in [(true, "", &new), (true, "new", &new), (true, "original\n", &old), (false, "new", &old)] {
            assert_eq!(&which(assets.then(|| new.clone()), old.clone(), last), want);
        }
    }

    #[test]
    fn it_says_what_is_missing() {
        let dir = game("part", "");
        std::fs::remove_dir_all(dir.join("Graphics")).unwrap();
        assert_eq!(look(&dir), None);
        assert!(wrong(&dir).contains("missing: Graphics."));
        std::fs::remove_file(dir.join(EXE)).unwrap();
        assert!(wrong(&dir).contains("isn't in this folder"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
