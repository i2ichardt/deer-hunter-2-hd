//! Repairs `Dh2.cfg`, the cause of the crash at startup.
//!
//! The file on the CD was saved by an older build of the game. Its graphics block is 60 bytes
//! and starts with the name of the display driver, the text "display" with a length byte. The
//! final game expects 76 bytes that start with numbers. So it reads the wrong bytes into the
//! wrong settings, runs out of file, says "Config file error, resetting to defaults", and
//! resets. That reset leaves out the display driver's GUID and the flag "use the main
//! display", which keep what was misread: {7D0, 1, 1, 1} and 0. DirectDraw refuses that GUID
//! (DDERR_INVALIDDIRECTDRAWGUID), the game goes on without a screen, and crashes at 0x4581a9
//! when it prepares the mouse cursor.

use crate::log;

const NAME: &str = "Dh2.cfg";
/// Length byte and text of the old block's first field.
const OLD_START: &[u8] = b"\x07display";
/// Where the block starts: after the title, the copyright, the version and 6 numbers.
const AT: usize = 0x5c;
const OLD_LEN: usize = 60;
const NEW_LEN: usize = 76;
/// First field after the sound numbers that follow the block, to be sure of the old layout.
const SOUND: &[u8] = b"\x14Primary Sound Driver";

/// The graphics block as the final game reads it (CGraphicsData::Serialize, 0x4016d0), with
/// what the game's own setup picks for the fastest class of PC (0x401fa0, level 5).
fn graphics_block() -> Vec<u8> {
    let mut b = Vec::with_capacity(NEW_LEN);
    let mut put = |v: u32| b.extend_from_slice(&v.to_le_bytes());
    put(5); // +28 detail level
    put(50); // +2c
    put(50); // +30
    put(0); // +34
    put(1); // +38
    put(1); // +3c
    put(1); // +44
    put(1); // +40
    put(1); // +08
    put(2); // +0c
    put(1); // +04
    put(1); // +20 1: 8-bit colour with the game's own renderer, 0: 16-bit
    put(1); // +24 1: the main display, 0: the display named by the GUID
    for _ in 0..4 {
        put(0); // +10 GUID
    }
    put(10_000); // +48
    put(0); // +4c
    b
}

/// The file in the final game's format, or None if it isn't the old one.
fn convert(d: &[u8]) -> Option<Vec<u8>> {
    let sound = AT + OLD_LEN + 16;
    if d.get(AT..AT + OLD_START.len()) != Some(OLD_START) || d.get(sound..sound + SOUND.len()) != Some(SOUND) {
        return None;
    }
    Some([&d[..AT], &graphics_block(), &d[AT + OLD_LEN..]].concat())
}

pub fn repair() {
    let Ok(d) = std::fs::read(NAME) else {
        log::line("Dh2.cfg: not there, the game will make one");
        return;
    };
    let Some(new) = convert(&d) else { return };
    let _ = std::fs::write("Dh2.cfg.cd", &d);
    // Files copied from a CD are read-only.
    if let Ok(m) = std::fs::metadata(NAME) {
        let mut p = m.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        let _ = std::fs::set_permissions(NAME, p);
    }
    match std::fs::write(NAME, &new) {
        Ok(()) => log::line("Dh2.cfg: was in the old format from the CD, repaired (old one kept as Dh2.cfg.cd)"),
        Err(e) => log::line(&format!("Dh2.cfg: old format, and could not be repaired: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_the_old_block_once() {
        let mut old = vec![7u8; AT];
        old.extend_from_slice(OLD_START);
        old.resize(AT + OLD_LEN, 0);
        old.extend_from_slice(&[1; 16]);
        old.extend_from_slice(SOUND);
        old.extend_from_slice(b"rest");
        let new = convert(&old).unwrap();
        assert_eq!(new.len(), old.len() + NEW_LEN - OLD_LEN);
        assert_eq!(&new[..AT], &old[..AT]);
        assert_eq!(&new[AT + NEW_LEN..], &old[AT + OLD_LEN..]);
        assert_eq!(convert(&new), None);
        assert_eq!(convert(&old[..100]), None);
    }
}
