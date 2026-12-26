//! Makes a plain copy of the CD work like an installed game.
//!
//! The installer puts the maps in the game's main folder. On the CD they are in `Maps`, where
//! the game never looks: with no map found, "Choose Location" crashes at 0x4113bf. And files
//! copied from a CD are read-only, so hunters and settings could not be saved.

use crate::log;
use std::fs;
use std::path::Path;

fn is_map(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("gmx"))
}

fn writable(p: &Path) {
    if let Ok(m) = fs::metadata(p) {
        let mut a = m.permissions();
        if a.readonly() {
            #[allow(clippy::permissions_set_readonly_false)]
            a.set_readonly(false);
            let _ = fs::set_permissions(p, a);
        }
    }
}

/// `dir` is the game's folder.
pub fn repair(dir: &Path) {
    writable(&dir.join("Hunter.cfg"));
    writable(&dir.join("Dh2.cfg"));
    let Ok(maps) = fs::read_dir(dir.join("Maps")) else { return };
    let (mut done, mut failed) = (0, 0);
    for m in maps.flatten().map(|e| e.path()).filter(|p| is_map(p)) {
        let to = dir.join(m.file_name().unwrap_or_default());
        if to.exists() {
            continue;
        }
        match fs::copy(&m, &to) {
            Ok(_) => done += 1,
            Err(_) => failed += 1,
        }
        writable(&to);
    }
    if done + failed > 0 {
        log::line(&format!("maps: {done} copied from Maps to the game's folder, where the game looks ({failed} failed)"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_missing_maps_only() {
        let d = std::env::temp_dir().join(format!("dh2-layout-{}", std::process::id()));
        fs::create_dir_all(d.join("Maps")).unwrap();
        fs::write(d.join("Maps/GA1.gmx"), "new").unwrap();
        fs::write(d.join("Maps/GA2.GMX"), "new").unwrap();
        fs::write(d.join("Maps/notes.txt"), "x").unwrap();
        fs::write(d.join("GA1.gmx"), "mine").unwrap();
        repair(&d);
        assert_eq!(fs::read_to_string(d.join("GA1.gmx")).unwrap(), "mine");
        assert_eq!(fs::read_to_string(d.join("GA2.GMX")).unwrap(), "new");
        assert!(!d.join("notes.txt").exists());
        fs::remove_dir_all(&d).unwrap();
    }
}
