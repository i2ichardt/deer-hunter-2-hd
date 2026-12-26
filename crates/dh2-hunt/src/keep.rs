//! Keeps the hunters safe. They are written into a new file first, which then takes the place of
//! the old one, and the old one stays as `Hunter.cfg.old`. So there is a good one at any moment,
//! even if the computer goes off while it writes.

use dh2_formats::pack;
use dh2_formats::saves::Hunters;
use dh2_preview::scene::Any;
use std::io::Write;
use std::path::{Path, PathBuf};

fn beside(save: &Path, more: &str) -> PathBuf {
    let mut name = save.file_name().unwrap_or_default().to_os_string();
    name.push(more);
    save.with_file_name(name)
}

pub fn write(save: &Path, h: &Hunters) -> std::io::Result<()> {
    let new = beside(save, ".new");
    let mut f = std::fs::File::create(&new)?;
    f.write_all(&h.write())?;
    f.sync_all()?;
    drop(f);
    if save.exists() {
        std::fs::rename(save, beside(save, ".old"))?;
    }
    std::fs::rename(new, save)
}

/// A name for a damaged file that no other one has yet.
fn aside(save: &Path) -> PathBuf {
    (1..).map(|i| beside(save, &if i == 1 { ".damaged".into() } else { format!(".damaged{i}") })).find(|p| !p.exists()).unwrap_or_default()
}

/// The hunters of `save`, or the ones before the last change, or those of the original game. Also
/// what the player should know.
pub fn read(save: &Path, original: &Path) -> Any<(Hunters, Vec<String>)> {
    let mut told = Vec::new();
    let old = beside(save, ".old");
    if save.exists() {
        // One that can't be read at all may be fine: nothing may be written over it.
        let data = pack::bytes(save)?;
        match Hunters::read(&data) {
            Ok(h) => return Ok((h, told)),
            Err(_) => {
                let to = aside(save);
                std::fs::rename(save, &to).map_err(|e| format!("The file with your hunters is damaged and can't be put aside: {e}"))?;
                told.push(format!("The file with your hunters was damaged. It is kept as \"{}\".", to.file_name().unwrap_or_default().to_string_lossy()));
            }
        }
    }
    if old.exists()
        && let Ok(h) = pack::file(&old, Hunters::read)
    {
        // The game went off between the two steps of writing, or the newest one is damaged.
        told.push("Your hunters are as they were before the last change.".into());
        return Ok((h, told));
    }
    if told.is_empty() && original.exists() {
        match pack::file(original, Hunters::read) {
            Ok(h) => return Ok((h, told)),
            Err(_) => told.push("The hunters of the original game can't be used, because their file is damaged.".into()),
        }
    }
    Ok((Hunters::default(), told))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dh2_formats::saves::Hunter;

    #[test]
    fn a_damaged_file_never_costs_the_hunters() {
        let dir = std::env::temp_dir().join(format!("dh2 keep {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (save, none) = (dir.join("Hunter.cfg"), dir.join("nothing"));
        let names = |h: &Hunters| h.list.iter().map(|h| h.name.clone()).collect::<Vec<_>>();
        let mut h = Hunters::default();
        assert_eq!(read(&save, &none).unwrap(), (h.clone(), vec![]));
        h.list.push(Hunter::new("Ann"));
        write(&save, &h).unwrap();
        h.list.push(Hunter::new("Bob"));
        write(&save, &h).unwrap();
        assert_eq!(names(&read(&save, &none).unwrap().0), ["Ann", "Bob"]);

        // Cut off: the one before is used, and the damaged one stays.
        let whole = std::fs::read(&save).unwrap();
        std::fs::write(&save, &whole[..30]).unwrap();
        let (now, told) = read(&save, &none).unwrap();
        assert_eq!((names(&now), told.len()), (vec!["Ann".to_string()], 2));
        assert_eq!(std::fs::read(dir.join("Hunter.cfg.damaged")).unwrap(), whole[..30]);

        // Both are damaged: another name for it, and no hunters.
        std::fs::write(&save, b"what").unwrap();
        std::fs::write(dir.join("Hunter.cfg.old"), b"").unwrap();
        let (now, told) = read(&save, &none).unwrap();
        assert_eq!((now.list.len(), told.len()), (0, 1));
        assert_eq!(std::fs::read(dir.join("Hunter.cfg.damaged2")).unwrap(), b"what");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
