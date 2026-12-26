//! The menus' letters: 15x15 cells, 8 in a row, from the space on.

use crate::picture::{Picture, Rect};

const CELL: i32 = 15;
const ACROSS: i32 = 8;
/// A cell without the seven tenths that count as empty (0x46ef60).
const SPACE: i32 = 5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Middle,
    Right,
}

impl Align {
    /// From a control's style.
    pub fn of(style: u32) -> Align {
        match style & 3 {
            0 => Align::Left,
            1 => Align::Middle,
            _ => Align::Right,
        }
    }
}

pub struct Font {
    sheet: Picture,
    /// In pixels of the sheet.
    widths: Vec<i32>,
}

impl Font {
    /// Finds how wide each letter is (0x46efc0): its cell without the empty columns on the
    /// right. The last row of a cell isn't looked at.
    pub fn new(sheet: Picture) -> Font {
        let n = (sheet.width / CELL).min(ACROSS) * (sheet.height / CELL);
        let (k, first) = (sheet.scale, sheet.at(0, 0));
        // A clean sheet has letters where there is something, the original's where it isn't blank.
        let some = |x, y| if sheet.alpha.is_some() { sheet.alpha(x, y) > 40 } else { sheet.at(x, y) != first };
        let width = |i: i32| {
            let (left, top) = (i % ACROSS * CELL * k, i / ACROSS * CELL * k);
            let used = |x: &i32| (0..(CELL - 1) * k).any(|y| some(left + x, top + y));
            (0..CELL * k).rev().find(used).map_or(0, |x| x + 1)
        };
        let mut widths: Vec<i32> = (0..n).map(width).collect();
        if let Some(w) = widths.first_mut() {
            *w = SPACE * k;
        }
        Font { sheet, widths }
    }

    fn glyph(&self, c: char) -> Option<usize> {
        let i = (c as usize).checked_sub(0x20)?;
        (i < self.widths.len()).then_some(i)
    }

    pub fn width(&self, text: &str) -> i32 {
        let pixels: i32 = text.chars().filter_map(|c| self.glyph(c)).map(|i| self.widths[i]).sum();
        (pixels + self.sheet.scale - 1) / self.sheet.scale
    }

    pub fn line(&self, to: &mut Picture, text: &str, x: i32, y: i32) {
        let (k, cell) = (self.sheet.scale, CELL * self.sheet.scale);
        // Where the letters go, in pixels of the sheet.
        let (mut x, y) = (x * k, y * k);
        for i in text.chars().filter_map(|c| self.glyph(c)) {
            let (w, g) = (self.widths[i], i as i32);
            let (left, top) = (g % ACROSS * cell, g / ACROSS * cell);
            if g > 0 {
                // The last row belongs to the letter below: some reach up into it.
                let h = cell - k;
                let at = [x, y, x + w, y + h].map(|n| n * to.scale / k);
                to.draw_pixels(&self.sheet, [left, top, left + w, top + h], at);
            }
            x += w;
        }
    }

    /// Breaks a text into lines that fit, at spaces and after a `-`, and where it says so
    /// (0x46eb00).
    pub fn wrap(&self, text: &str, width: i32) -> Vec<String> {
        let mut lines = Vec::new();
        for part in text.split('\n') {
            let mut line = String::new();
            for piece in part.split_inclusive([' ', '-']) {
                // Each space or `-` is a piece of its own: one that doesn't fit goes on alone.
                let word = piece.trim_end_matches([' ', '-']);
                for piece in [word, &piece[word.len()..]] {
                    if !line.trim().is_empty() && self.width(&line) + self.width(piece) > width {
                        lines.push(line.trim().to_string());
                        line.clear();
                    }
                    line += piece;
                }
            }
            lines.push(line.trim().to_string());
        }
        lines
    }

    /// Text in a rectangle. `&&` is how Windows texts say `&`.
    pub fn text(&self, to: &mut Picture, text: &str, r: Rect, align: Align) {
        let width = r[2] - r[0];
        for (i, line) in self.wrap(&text.replace("&&", "&"), width).iter().enumerate() {
            let y = r[1] + i as i32 * CELL;
            if y > r[3] {
                break;
            }
            let free = width - self.width(line);
            let x = match align {
                Align::Left => 0,
                Align::Middle => free / 2,
                Align::Right => free,
            };
            self.line(to, line, r[0] + x, y);
        }
    }

    /// How sharp the letters are: see [`Picture`].
    pub fn scale(&self) -> i32 {
        self.sheet.scale
    }

    pub fn height(&self) -> i32 {
        CELL
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use dh2_formats::texture::TRANSPARENT;

    /// Every letter is a black block 4 wide.
    pub fn sheet() -> Picture {
        let mut p = Picture::new(120, 180);
        p.fill(p.whole(), TRANSPARENT);
        for i in 1..96 {
            let (x, y) = (i % 8 * 15, i / 8 * 15);
            p.fill([x + 1, y + 2, x + 4, y + 10], [0; 3]);
        }
        p
    }

    #[test]
    fn measures_and_wraps() {
        let f = Font::new(sheet());
        assert_eq!(f.width("ab c"), 4 + 4 + 5 + 4);
        assert_eq!(f.wrap("aa bb cc", 21), ["aa bb", "cc"]);
        assert_eq!(f.wrap("abcdefghij k", 20), ["abcdefghij", "k"]);
        assert_eq!(f.wrap("aa-bb\ncc", 13), ["aa-", "bb", "cc"]);
        let mut p = Picture::new(40, 40);
        p.fill(p.whole(), [255; 3]);
        f.text(&mut p, "a&&", [10, 0, 30, 15], Align::Right);
        assert_eq!((p.at(22, 5), p.at(23, 5), p.at(27, 5)), ([255; 3], [0; 3], [0; 3]));
    }
}
