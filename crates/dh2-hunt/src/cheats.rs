//! The original's cheat codes (0x424a90). There the hunter types them into a line of text, a voice
//! answers, and the trophies of that hunt say "Cheated!" (0x430000).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cheat {
    Snow,
    Rain,
    Light,
    Thunder,
    Swig,
    Flash,
    SupaFlash,
    Wright,
    DeadEye,
    Circle,
    Shoot,
    Tracker,
    Honey,
    DooLittle,
    FreeSpace,
    BadDream,
    MagicBullet,
    ShoeDeal,
    WeatherStop,
    CaddyShack,
    ShowSights,
    Bandolier,
    DeerZilla,
    Blizzard,
    SupaTracker,
    Friday13,
    /// Has nothing to show here. For most of them that is so in the original as well.
    Nothing,
    SightIn,
}

use Cheat::*;

/// Each word without the "DH2" before it, what it does, and what to say: for something that stays
/// until the word is typed again, when it begins and when it ends.
pub const ALL: [(&str, Cheat, &str, &str); 31] = [
    ("SNOW", Snow, "It begins to snow.", ""),
    ("RAIN", Rain, "It begins to rain.", ""),
    ("LIGHT", Light, "Lightning.", ""),
    ("THUNDER", Thunder, "Thunder.", ""),
    ("SWIG", Swig, "A swig for steady hands: your aim doesn't sway.", "Your aim sways again."),
    ("FLASH", Flash, "You are ten times as fast.", "You are as fast as before."),
    ("SUPAFLASH", SupaFlash, "You are fifty times as fast.", "You are as fast as before."),
    // Something for its makers.
    ("VECTORS", Nothing, "Nothing to see: this code only helped the game's makers.", ""),
    ("WRIGHT", Wright, "You can fly. Look up and walk.", "You come down again."),
    // Lets the hunter walk through deer, which never stop anybody here.
    ("SIDEWIND", Nothing, "No deer stands in your way. Here none ever did.", ""),
    ("DEADEYE", DeadEye, "You see what your shots see.", "You stay with your weapon again."),
    ("CIRCLE", Circle, "You stay beside the nearest deer. Look around to circle it.", "You go your own way again."),
    ("SHOOT", Shoot, "There is your deer.", ""),
    ("TRACKER", Tracker, "All deer are on the map.", "The deer are off the map."),
    // One more page of the original's GPS, for a pet deer. It was never finished: see docs/HUNT.md.
    ("GPSGAMEVDEER", Nothing, "A pet deer for the GPS. Its makers never finished it.", ""),
    ("HONEY", Honey, "Deer can't resist a call or a scent.", "Deer are choosy again."),
    ("DOOLITTLE", DooLittle, "Deer aren't afraid of you.", "Deer are afraid of you again."),
    ("FREESPACE", FreeSpace, "Nothing stops you, not even trees.", "Trees and walls are solid again."),
    ("BADDREAM", BadDream, "Your shots crawl.", "Your shots fly as before."),
    ("MAGICBULLET", MagicBullet, "Your shots fly straight and never drop.", "Your shots drop again."),
    // Nothing in the original asks for this word. It is given what the name says.
    ("BULLETCAM", DeadEye, "You see what your shots see.", "You stay with your weapon again."),
    ("SHOEDEAL", ShoeDeal, "Running doesn't tire you.", "Running tires you again."),
    ("WEATHERSTOP", WeatherStop, "The weather clears.", ""),
    ("SIGHTIN", SightIn, "Your sights are true.", "Your sights are as you left them."),
    ("CADDYSHACK", CaddyShack, "You can leave the area.", "The area has an edge again."),
    ("SHOWSIGHTS", ShowSights, "You see how far your aim sways.", "The numbers are gone."),
    ("BANDOLIER", Bandolier, "You never run out of rounds.", "Your rounds run out again."),
    ("DEERZILLA", DeerZilla, "The deer are four times as large.", "The deer are as large as before."),
    ("BLIZZARD", Blizzard, "The weather changes every minute.", "The weather takes its time again."),
    ("SUPATRACKER", SupaTracker, "All tracks, droppings and scrapes are on the map.", "Only what you found is on the map."),
    ("FRIDAY13", Friday13, "Deer bleed much more.", "Deer bleed as before."),
];

/// Those that happen once.
const ONCE: [Cheat; 7] = [Snow, Rain, Light, Thunder, Shoot, WeatherStop, Nothing];

/// What the hunter typed in this hunt.
#[derive(Debug, Clone, Default)]
pub struct Cheats {
    on: Vec<Cheat>,
    pub used: bool,
}

impl Cheats {
    pub fn has(&self, c: Cheat) -> bool {
        self.on.contains(&c)
    }

    /// Finds a code in what was typed, wherever it is in there, and switches it. Returns what it
    /// does and what to say.
    pub fn typed(&mut self, text: &str) -> Option<(Cheat, &'static str)> {
        let text = text.to_uppercase();
        let (_, cheat, on, off) = ALL.iter().find(|a| text.contains(&format!("DH2{}", a.0)))?;
        self.used = true;
        if ONCE.contains(cheat) {
            return Some((*cheat, on));
        }
        if let Some(i) = self.on.iter().position(|c| c == cheat) {
            self.on.remove(i);
            return Some((*cheat, off));
        }
        self.on.push(*cheat);
        Some((*cheat, on))
    }

    /// How many times as fast the hunter is.
    pub fn haste(&self) -> f32 {
        if self.has(SupaFlash) { 50.0 } else if self.has(Flash) { 10.0 } else { 1.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_is_found_by_its_word() {
        for (word, cheat, on, off) in ALL {
            let mut c = Cheats::default();
            assert_eq!(c.typed(&format!(" dh2{}", word.to_lowercase())), Some((cheat, on)), "{word}");
            assert_eq!(c.has(cheat), !ONCE.contains(&cheat), "{word}");
            assert_eq!(ONCE.contains(&cheat), off.is_empty(), "{word}");
            c.typed(&format!("DH2{word}"));
            assert!(!c.has(cheat) && c.used, "{word}");
        }
    }

    #[test]
    fn other_words_do_nothing() {
        let mut c = Cheats::default();
        assert_eq!((c.typed("SNOW"), c.typed("DH2"), c.typed("")), (None, None, None));
        assert!(!c.used);
    }
}
