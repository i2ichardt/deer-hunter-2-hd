//! What the new version shows on the screen during a hunt: a round map, a compass, the weapon and
//! what is in the pack. All sizes are for a screen 1080 high and grow with it.

use std::f32::consts::FRAC_PI_2;
use crate::art::fade_edges;
use crate::cheats::Cheat;
use crate::kit::GPS;
use crate::keys::{Action, Keys};
use crate::hunt::{FOOT, Hunt};
use crate::overlay::{Align, Color, Image, Overlay, WHITE};
use crate::weapon::{KINDS, State};
use dh2_formats::pack;
use dh2_preview::render::Camera;
use dh2_preview::scene::{Any, Scene};
use glam::Vec2;
use std::path::Path;

/// Width and height of the picture of the whole land.
const TOPO: usize = 2048;
/// How wide the land is, and how much of it the round map shows to each side.
const LAND: f32 = 65536.0;

const SLATE: Color = [0.022, 0.026, 0.031, 0.82];
const EDGE: Color = [0.75, 0.80, 0.85, 0.30];
const CHIP: Color = [0.62, 0.65, 0.68, 0.92];
const DARK: Color = [0.02, 0.025, 0.03, 1.0];
const TEXT: Color = [0.88, 0.90, 0.92, 1.0];
const FAINT: Color = [0.60, 0.64, 0.68, 0.85];
const GOLD: Color = [0.98, 0.78, 0.42, 1.0];
/// What the GPS shows.
const GREEN: Color = [0.62, 0.95, 0.45, 1.0];

/// Places to the left and to the right of the screen, and how far everything is from its edges.
const MARGIN: f32 = 50.0;
const SLOT: f32 = 78.0;
const PITCH: f32 = 89.0;

pub struct Hud {
    guns: Vec<Image>,
    /// By their numbers; the first is not one.
    items: Vec<Image>,
    pub topo: Image,
}

/// What of the game it can't see for itself.
pub struct Shown<'a> {
    pub weapon: &'a str,
    pub binoculars: bool,
    pub truck: Option<Vec2>,
    pub keys: &'a Keys,
}

/// The hunter on a map, who looks where the arrowhead points.
pub fn hunter(o: &mut Overlay, at: Vec2, size: f32, view: &Camera) {
    o.pointer([at.x - size, at.y - size, at.x + size, at.y + size], [0.02, 0.30, 1.0, 1.0], FRAC_PI_2 - view.yaw);
}

/// What the hunter has in view, on a map.
pub fn looks(o: &mut Overlay, at: Vec2, far: f32, view: &Camera) {
    o.cone([at.x - far, at.y - far, at.x + far, at.y + far], [0.60, 0.80, 1.0, 0.36], FRAC_PI_2 - view.yaw, (view.fov.to_radians() / 2.0).max(0.3));
}

impl Hud {
    /// Only the new version has one.
    pub fn open(dir: &Path, o: &mut Overlay) -> Any<Option<Hud>> {
        let dir = dir.join("hud");
        if !dir.is_dir() {
            return Ok(None);
        }
        let mut read = |name: String| -> Any<Image> {
            let (w, h, mut rgba) = pack::png(&dir.join(name))?;
            fade_edges(&mut rgba);
            Ok(o.image(w, h, &rgba))
        };
        let guns = (1..=9).map(|i| read(format!("weapon-{i}.png"))).collect::<Any<_>>()?;
        let items = (1..=13).map(|i| read(format!("item-{i}.png"))).collect::<Any<_>>()?;
        let topo = o.image(TOPO as u32, TOPO as u32, &vec![0; TOPO * TOPO * 4]);
        Ok(Some(Hud { guns, items, topo }))
    }

    pub fn enter(&self, o: &Overlay, s: &Scene) {
        o.write(self.topo, &topo(s));
    }

    pub fn draw(&self, o: &mut Overlay, h: &Hunt, view: &Camera, s: Vec2, more: &Shown) {
        let u = s.y / 1080.0;
        self.round_map(o, h, view, u, more);
        compass(o, h, view, s, u);
        let r = [s.x - (MARGIN + 122.0) * u, 50.0 * u, s.x - MARGIN * u, 94.0 * u];
        o.shape(r, SLATE, EDGE, 8.0 * u, 1.5 * u);
        key(o, if more.keys.has_pad() { more.keys.pause() } else { "ESC" }, r[0] + 31.0 * u, 72.0 * u, 40.0 * u, u);
        o.text("BACK", r[0] + 58.0 * u, 72.0 * u, 20.0 * u, TEXT, Align::Left);
        self.weapon(o, h, s, u, more);
        if h.range.is_none() {
            self.pack(o, h, s, u, more);
        }
    }

    fn round_map(&self, o: &mut Overlay, h: &Hunt, view: &Camera, u: f32, more: &Shown) {
        let (m, r) = (Vec2::new(150.0, 150.0) * u, 100.0 * u);
        let me = Vec2::new(h.cam.eye.x, h.cam.eye.y);
        let around = |p: Vec2, r: f32| [p.x - r, p.y - r, p.x + r, p.y + r];
        let (x, y, n) = (me.x / LAND, 1.0 - me.y / LAND, h.plot / LAND);
        o.disc(self.topo, around(m, r), [x - n, y - n, x + n, y + n]);
        looks(o, m, r, view);
        // Up is north. Things that are too far are left out, or shown at the edge.
        let on = |p: Vec2, edge: bool| {
            let d = (p - me) / h.plot * Vec2::new(1.0, -1.0);
            let far = d.length();
            if far < 0.93 { Some(m + d * r) } else { edge.then(|| m + d / far * 0.93 * r) }
        };
        let dot = |o: &mut Overlay, p: Vec2, size: f32, c: Color| {
            let size = size * u;
            o.shape(around(p, size + 1.2 * u), [0.0, 0.0, 0.0, 0.7 * c[3]], [0.0; 4], size + 1.2 * u, 0.0);
            o.shape(around(p, size), c, [0.0; 4], size, 0.0);
        };
        for t in &h.signs {
            if let Some(p) = on(t.at, false) {
                dot(o, p, if t.blood { 2.0 } else { 1.4 }, if t.blood { [0.75, 0.03, 0.02, 1.0] } else { [0.80, 0.55, 0.28, 0.85] });
            }
        }
        for l in h.left.iter().filter(|_| h.cheats.has(Cheat::SupaTracker)) {
            if let Some(p) = on(l.at, false) {
                dot(o, p, 2.2, [0.95, 0.65, 0.20, 1.0]);
            }
        }
        for (p, name) in h.known() {
            if let Some(p) = on(p, false) {
                dot(o, p, 3.2, if name.is_empty() { WHITE } else { GOLD });
            }
        }
        for p in [h.kit.decoy.map(|d| d.0), h.kit.dripper].into_iter().flatten().filter_map(|p| on(p, false)) {
            dot(o, p, 3.0, [0.35, 0.85, 0.35, 1.0]);
        }
        for p in h.places.iter().filter(|_| h.kit.has(GPS)).filter_map(|m| on(m.1, true)) {
            dot(o, p, 3.4, GREEN);
        }
        if let Some(p) = more.truck.and_then(|p| on(p, true)) {
            dot(o, p, 4.0, [0.10, 0.35, 0.90, 1.0]);
        }
        if let Some(herd) = &h.herd {
            for i in h.hit.iter().filter(|&&i| herd.world.deer[i].lying) {
                if let Some(p) = on(herd.place(*i).0, true) {
                    dot(o, p, 4.0, GOLD);
                }
            }
        }
        hunter(o, m, 19.0 * u, view);
        o.shape(around(m, r + 3.0 * u), [0.0; 4], [0.10, 0.12, 0.14, 0.95], r + 3.0 * u, 4.0 * u);
        o.shape(around(m, r + 4.0 * u), [0.0; 4], EDGE, r + 4.0 * u, 1.5 * u);
        for (name, d) in [("N", Vec2::NEG_Y), ("E", Vec2::X), ("S", Vec2::Y), ("W", Vec2::NEG_X)] {
            let p = m + d * (r + 1.0 * u);
            o.shape(around(p, 11.5 * u), [0.05, 0.06, 0.07, 0.96], EDGE, 5.0 * u, 1.0 * u);
            o.text(name, p.x, p.y, 17.0 * u, if name == "N" { GOLD } else { TEXT }, Align::Middle);
        }
        let name = more.keys.name(Action::Map);
        let wide = chip(o, &name, 21.0, u);
        let (y, half) = (m.y + r + 32.0 * u, 54.5 * u + wide / 2.0);
        o.shape([m.x - half, y - 15.0 * u, m.x + half, y + 15.0 * u], SLATE, EDGE, 6.0 * u, 1.5 * u);
        key(o, &name, m.x - half + 7.5 * u + wide / 2.0, y, wide, u);
        o.text("TOPO MAP", m.x - half + 14.0 * u + wide, y, 16.5 * u, TEXT, Align::Left);
    }

    fn weapon(&self, o: &mut Overlay, h: &Hunt, s: Vec2, u: f32, more: &Shown) {
        let (l, r, b) = (MARGIN * u, (MARGIN + 334.0) * u, s.y - 40.0 * u);
        let t = b - 118.0 * u;
        o.shape([l, t, r, b], SLATE, EDGE, 9.0 * u, 1.5 * u);
        if let Some(&i) = KINDS.iter().position(|k| k.name == h.gun.kind.name).and_then(|i| self.guns.get(i)) {
            let k = (300.0 * u / i.width).min(74.0 * u / i.height);
            let (w, high) = (i.width * k / 2.0, i.height * k / 2.0);
            let (x, y) = ((l + r) / 2.0, t + 43.0 * u);
            o.small(i, [x - w, y - high, x + w, y + high], WHITE);
        }
        let y = b - 20.0 * u;
        let mut free = r - 16.0 * u;
        let kind = h.gun.kind;
        if h.gun.state == State::Load && !h.gun.one_by_one() {
            o.text("LOADING", free, y, 17.0 * u, GOLD, Align::Right);
            free -= o.width("LOADING", 17.0 * u);
        } else if kind.load.is_some() {
            // A round for each that fits in, and dark ones for those that are gone.
            for i in 0..kind.clip {
                let x = free - (kind.clip - i) as f32 * 9.0 * u;
                let there = i < h.gun.loaded;
                o.shape([x, y - 9.0 * u, x + 6.0 * u, y + 9.0 * u], if there { [0.70, 0.47, 0.17, 1.0] } else { [0.0, 0.0, 0.0, 0.35] }, if there { [0.0; 4] } else { EDGE }, 3.0 * u, 1.0 * u);
            }
            free -= kind.clip as f32 * 9.0 * u + 9.0 * u;
            let all = format!(" / {}", kind.clip);
            o.text(&all, free, y, 18.0 * u, FAINT, Align::Right);
            free -= o.width(&all, 18.0 * u);
            let left = h.gun.loaded.to_string();
            o.text(&left, free, y, 24.0 * u, if h.gun.loaded == 0 { [0.9, 0.12, 0.06, 1.0] } else { WHITE }, Align::Right);
            free -= o.width(&left, 24.0 * u);
        }
        let name = more.weapon.to_uppercase();
        let room = free - 12.0 * u - (l + 14.0 * u);
        let mut px = 18.0 * u;
        while px > 9.0 * u && o.width(&name, px) > room {
            px -= 0.5 * u;
        }
        o.text(&name, l + 14.0 * u, y, px, TEXT, Align::Left);
        if h.crouched {
            let y = t - 20.0 * u;
            o.shape([l, y - 14.0 * u, l + 104.0 * u, y + 14.0 * u], SLATE, EDGE, 6.0 * u, 1.0 * u);
            o.text("CROUCHED", l + 52.0 * u, y, 15.0 * u, TEXT, Align::Middle);
        }
    }

    fn pack(&self, o: &mut Overlay, h: &Hunt, s: Vec2, u: f32, more: &Shown) {
        let k = &h.kit;
        let left = s.x - (MARGIN + 5.0 * PITCH + SLOT) * u;
        let top = s.y - 147.0 * u;
        for (i, &item) in k.slots.iter().enumerate() {
            let x = left + i as f32 * PITCH * u;
            let r = [x, top, x + SLOT * u, top + SLOT * u];
            // In use: the binoculars, the dripper, the GPS, the decoy, the stand and the jacket.
            let on = match item {
                1 => more.binoculars,
                3 => k.dripper.is_some(),
                4 => k.gps,
                5 => k.decoy.is_some(),
                9 => k.stand.is_some(),
                _ => false,
            };
            let Some(&picture) = (item as usize).checked_sub(1).and_then(|n| self.items.get(n)) else {
                o.shape(r, [SLATE[0], SLATE[1], SLATE[2], 0.32], [EDGE[0], EDGE[1], EDGE[2], 0.14], 9.0 * u, 1.5 * u);
                continue;
            };
            o.shape(r, SLATE, if on { GOLD } else { EDGE }, 9.0 * u, if on { 2.5 } else { 1.5 } * u);
            // The decoy and the stand fill two slots: the second one is paler.
            let second = k.slots[..i].contains(&item);
            let edge = 7.0 * u;
            o.small(picture, [r[0] + edge, r[1] + edge, r[2] - edge, r[3] - edge], [1.0, 1.0, 1.0, if second { 0.35 } else { 1.0 }]);
            // The binoculars have a button of their own.
            let name = Some(more.keys.name(Action::Item(i))).filter(|n| n != "-" || item != 1).unwrap_or_else(|| more.keys.name(Action::Binoculars));
            if name == "-" {
                continue;
            }
            let wide = chip(o, &name, 23.0, u);
            key(o, &name, (r[0] + r[2]) / 2.0, r[3] + 21.0 * u, wide, u);
        }
    }
}

/// How wide a key with this name is, at least `least`.
fn chip(o: &mut Overlay, name: &str, least: f32, u: f32) -> f32 {
    (o.width(name, 16.0 * u) + 10.0 * u).max(least * u)
}

/// A key of the keyboard, `wide` across.
fn key(o: &mut Overlay, name: &str, x: f32, y: f32, wide: f32, u: f32) {
    let (w, h) = (wide / 2.0, 12.0 * u);
    o.shape([x - w, y - h, x + w, y + h], CHIP, [0.0; 4], 4.0 * u, 0.0);
    o.letters(name, x, y, 16.0 * u, DARK, Align::Middle);
}

/// The directions, the heading in degrees, the wind, and deer that are down.
fn compass(o: &mut Overlay, h: &Hunt, view: &Camera, s: Vec2, u: f32) {
    let half = 400.0 * u;
    let (x, y) = (s.x / 2.0, 68.0 * u);
    o.fading([x - half, y - 18.0 * u, x + half, y + 18.0 * u], [0.05, 0.058, 0.068, 0.72]);
    // Degrees to the right of north; y points there.
    let heading = (90.0 - view.yaw.to_degrees()).rem_euclid(360.0);
    let off = |to: f32| (to - heading + 180.0).rem_euclid(360.0) - 180.0;
    for i in 0..24 {
        let d = off(i as f32 * 15.0);
        let (at, near) = (x + d / 90.0 * half, d.abs() / 90.0);
        // The number is in the middle, and the ends fade.
        if near > 0.95 || (at - x).abs() < 46.0 * u {
            continue;
        }
        let a = ((0.95 - near) / 0.25).min(1.0);
        if i % 3 == 0 {
            let main = i % 6 == 0;
            let c = if i == 0 { GOLD } else if main { TEXT } else { FAINT };
            o.text(["N", "NE", "E", "SE", "S", "SW", "W", "NW"][i / 3], at, y, if main { 24.0 } else { 17.0 } * u, [c[0], c[1], c[2], c[3] * a], Align::Middle);
        } else {
            o.shape([at - u, y - 5.0 * u, at + u, y + 5.0 * u], [0.8, 0.84, 0.88, 0.7 * a], [0.0; 4], u, 0.0);
        }
    }
    o.text(&format!("{}\u{b0}", heading.round() as i32 % 360), x, y, 24.0 * u, WHITE, Align::Middle);
    o.shape([x - 1.5 * u, y - 22.0 * u, x + 1.5 * u, y - 14.0 * u], WHITE, [0.0; 4], 1.5 * u, 0.0);
    let mut below = y + 18.0 * u;
    // Up is straight ahead.
    if let Some(wind) = h.herd.as_ref().map(|h| &h.world.wind).filter(|w| w.now != [0.0; 3]) {
        o.tab([x - 98.0 * u, below, x + 98.0 * u, below + 28.0 * u], SLATE, 0.6);
        let text = format!("WIND: {:.0} mph", wind.mph());
        let half = (o.width(&text, 17.0 * u) + 26.0 * u) / 2.0;
        o.text(&text, x - half, below + 14.0 * u, 17.0 * u, TEXT, Align::Left);
        let to = wind.now[0].atan2(wind.now[2]).to_degrees() as f32;
        let (m, r) = (Vec2::new(x + half - 9.0 * u, below + 14.0 * u), 10.0 * u);
        o.pointer([m.x - r, m.y - r, m.x + r, m.y + r], WHITE, (to - heading).to_radians());
        below += 28.0 * u;
    }
    marks(o, h, view, s, u);
    let Some(herd) = &h.herd else { return };
    for i in h.hit.iter().filter(|&&i| herd.world.deer[i].lying) {
        let d = herd.place(*i).0 - Vec2::new(view.eye.x, view.eye.y);
        let to = off(90.0 - d.y.atan2(d.x).to_degrees()).clamp(-80.0, 80.0);
        let x = x + to / 90.0 * half;
        o.shape([x - 4.0 * u, y + 12.0 * u, x + 4.0 * u, y + 20.0 * u], GOLD, [0.0; 4], 4.0 * u, 0.0);
        o.text(&format!("{:.0} ft", d.length() / FOOT), x, below + 14.0 * u, 18.0 * u, GOLD, Align::Middle);
    }
}

/// Over the compass, the marks on the GPS: in which direction they are, and how far. Those behind
/// the hunter are at its ends, with an arrow.
fn marks(o: &mut Overlay, h: &Hunt, view: &Camera, s: Vec2, u: f32) {
    let mut taken: Vec<[f32; 3]> = Vec::new();
    for (name, to, far) in h.bearings(view) {
        let end = to.abs() > 80.0;
        let x = s.x / 2.0 + to.clamp(-80.0, 80.0) / 90.0 * 400.0 * u;
        let feet = format!("{far:.0} ft");
        let text = match () {
            _ if !end => feet,
            _ if to < 0.0 => format!("\u{2039} {feet}"),
            _ => format!("{feet} \u{203a}"),
        };
        let half = (o.width(&text, 16.0 * u) + 28.0 * u) / 2.0 + 5.0 * u;
        o.shape([x - 1.5 * u, 50.0 * u, x + 1.5 * u, 58.0 * u], GREEN, [0.0; 4], 1.5 * u, 0.0);
        // Nearer ones come first; the others go above them, or only have a line on the compass.
        let Some(y) = [38.0, 13.0].map(|y| y * u).into_iter().find(|y| taken.iter().all(|t| t[1] != *y || (t[0] - x).abs() > t[2] + half + 3.0 * u)) else { continue };
        taken.push([x, y, half]);
        o.shape([x - half, y - 11.0 * u, x + half, y + 11.0 * u], SLATE, [GREEN[0], GREEN[1], GREEN[2], 0.45], 11.0 * u, 1.0 * u);
        let at = x - half + 11.0 * u;
        o.shape([at - 9.0 * u, y - 9.0 * u, at + 9.0 * u, y + 9.0 * u], GREEN, [0.0; 4], 9.0 * u, 0.0);
        o.letters(&name.to_string(), at, y, 15.0 * u, DARK, Align::Middle);
        o.text(&text, at + 14.0 * u, y, 16.0 * u, TEXT, Align::Left);
    }
}

/// The land as on a map for hikers: woods, and lines of the same height. North is at the top.
fn topo(s: &Scene) -> Vec<u8> {
    let cell = LAND / TOPO as f32;
    // Woods, coarsely and then smoothed.
    const COARSE: usize = 256;
    let mut woods = vec![0.0f32; COARSE * COARSE];
    for (_, p) in s.plants.iter().filter(|p| p.1.size > 60.0 && !s.soft_kinds[p.0]) {
        let at = |v: f32| (v / LAND * COARSE as f32) as usize;
        let (x, y) = (at(p.pos[0]), at(p.pos[1]));
        if x < COARSE && y < COARSE {
            woods[y * COARSE + x] += 0.5;
        }
    }
    let wood = |x: f32, y: f32| {
        let (x, y) = ((x / LAND * COARSE as f32 - 0.5).clamp(0.0, COARSE as f32 - 1.01), (y / LAND * COARSE as f32 - 0.5).clamp(0.0, COARSE as f32 - 1.01));
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - j as f32);
        let w = |i: usize, j: usize| woods[j * COARSE + i].min(1.0);
        (w(i, j) * (1.0 - fx) + w(i + 1, j) * fx) * (1.0 - fy) + (w(i, j + 1) * (1.0 - fx) + w(i + 1, j + 1) * fx) * fy
    };
    let (low, high) = s.heights.iter().fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
    // About forty lines from the lowest to the highest place, at a round number of feet.
    let step = [2.0, 5.0, 10.0, 20.0, 40.0, 80.0].into_iter().map(|f| f * FOOT).find(|f| (high - low) / f < 45.0).unwrap_or(160.0 * FOOT);
    let row = |j: usize| -> Vec<f32> { (0..=TOPO).map(|i| s.ground((i as f32 + 0.5) * cell, (j as f32 + 0.5) * cell)).collect() };
    let mut out = vec![255; TOPO * TOPO * 4];
    let mut next = row(0);
    for j in 0..TOPO {
        let this = std::mem::replace(&mut next, row(j + 1));
        for i in 0..TOPO {
            let h = this[i];
            let slope = Vec2::new(this[i + 1] - h, next[i] - h);
            let light = (1.0 + (slope.x - slope.y) / cell * 1.3).clamp(0.6, 1.35);
            let k = wood((i as f32 + 0.5) * cell, (j as f32 + 0.5) * cell);
            // How many pixels it is to the next line. Flat land has none.
            let level = (h / step).round();
            let far = (h - level * step).abs() / slope.length().max(step * 0.02);
            let main = level.rem_euclid(5.0) < 0.5;
            let line = (if main { 2.2 } else { 1.5 } - far).clamp(0.0, 1.0) * if main { 0.9 } else { 0.7 };
            let at = ((TOPO - 1 - j) * TOPO + i) * 4;
            for (c, (open, wood)) in [(112.0, 62.0), (118.0, 78.0), (84.0, 52.0)].into_iter().enumerate() {
                let land: f32 = (open + (wood - open) * k) * light;
                out[at + c] = (land + ([24.0, 26.0, 16.0][c] - land) * line).clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}
