//! Small scenes with a known answer. The real proof is `DH2_RENDER=compare`, which draws the
//! game's own frames with both renderers.

use dh2_render::{Camera, Edges, Options, Renderer, Target, Texture, Viewport};

const W: usize = 64;
const H: usize = 48;
const SKY: u8 = 7;
const CLEAR: u8 = 0;
const VIEW: Viewport = Viewport { x: 8, y: 4, width: 48, height: 40 };

/// Four quarters: 1 2 above 3 4.
static QUARTERS: [u8; 64] = {
    let mut p = [0; 64];
    let mut i = 0;
    while i < 64 {
        p[i] = 1 + (i % 8 / 4) as u8 + 2 * (i / 32) as u8;
        i += 1;
    }
    p
};
const QUARTERS_TEXTURE: Texture<'static> = Texture { pixels: &QUARTERS, width: 8, height: 8, levels: 1 };

fn draw(f: impl FnOnce(&mut Renderer<'static>, &mut Target)) -> (Vec<u8>, Vec<u16>) {
    let (mut pixels, mut depth) = (vec![99; W * H], vec![0; W * H]);
    let mut target = Target { width: W, height: H, pixels: &mut pixels, depth: &mut depth };
    let camera = Camera::new([0.0; 3], [0.0; 3], 90.0, VIEW.height as f32 / VIEW.width as f32, VIEW, 1.0, 10_000.0);
    let options = Options { triangle_levels: false, sprite_levels: false, cull_backs: false, sky_color: Some(SKY), sky: None, clear_color: CLEAR };
    f(&mut Renderer::begin(camera, options, H), &mut target);
    (pixels, depth)
}

/// An upright square around the middle of the view, `size` to each side, as two triangles.
fn square(size: f32, z: f32) -> [([[f32; 3]; 3], [[f32; 2]; 3]); 2] {
    let corner = |x: f32, y: f32| ([x * size, y * size, z], [(x + 1.0) / 2.0, (1.0 - y) / 2.0]);
    let (a, b, c, d) = (corner(-1.0, 1.0), corner(1.0, 1.0), corner(1.0, -1.0), corner(-1.0, -1.0));
    [[a, b, c], [a, c, d]].map(|t| (t.map(|p| p.0), t.map(|p| p.1)))
}

fn at(p: &[u8], x: usize, y: usize) -> u8 {
    p[y * W + x]
}

#[test]
fn an_empty_scene_is_sky_inside_the_view_only() {
    let (pixels, _) = draw(|r, t| r.flush(t));
    for y in 0..H {
        for x in 0..W {
            let inside = (8..56).contains(&x) && (4..44).contains(&y);
            assert_eq!(at(&pixels, x, y), if inside { SKY } else { 99 }, "at {x},{y}");
        }
    }
}

#[test]
fn a_square_shows_its_texture_the_right_way_up() {
    let (pixels, depth) = draw(|r, t| {
        for (corners, uv) in square(50.0, 100.0) {
            r.solid(corners, uv, QUARTERS_TEXTURE);
        }
        r.flush(t);
    });
    let (cx, cy) = (32, 24);
    assert_eq!([at(&pixels, cx - 5, cy - 5), at(&pixels, cx + 4, cy - 5)], [1, 2]);
    assert_eq!([at(&pixels, cx - 5, cy + 4), at(&pixels, cx + 4, cy + 4)], [3, 4]);
    assert_eq!(at(&pixels, 9, 5), SKY);
    // The depth buffer holds 65536 / distance.
    assert!((654..=656).contains(&depth[cy * W + cx]), "{}", depth[cy * W + cx]);
}

#[test]
fn nothing_is_drawn_outside_the_view() {
    let (pixels, _) = draw(|r, t| {
        for (corners, uv) in square(5000.0, 100.0) {
            r.solid(corners, uv, QUARTERS_TEXTURE);
        }
        r.flush(t);
    });
    for y in 0..H {
        for x in 0..W {
            let inside = (8..56).contains(&x) && (4..44).contains(&y);
            assert_eq!(at(&pixels, x, y) == 99, !inside, "at {x},{y}");
        }
    }
}

#[test]
fn the_nearer_square_wins_in_any_order() {
    static NEAR: [u8; 1] = [50];
    static FAR: [u8; 1] = [60];
    let one = |pixels: &'static [u8]| Texture { pixels, width: 1, height: 1, levels: 1 };
    let scene = |order: [usize; 2]| {
        let both = [(20.0, 100.0, one(&NEAR)), (100.0, 200.0, one(&FAR))];
        draw(|r, t| {
            for i in order {
                let (size, z, texture) = both[i];
                for (corners, uv) in square(size, z) {
                    r.solid(corners, uv, texture);
                }
            }
            r.flush(t);
        })
    };
    let (a, b) = (scene([0, 1]), scene([1, 0]));
    assert_eq!(at(&a.0, 32, 24), 50);
    assert_eq!(at(&a.0, 32, 17), 60);
    assert_eq!(a, b);
}

#[test]
fn cutouts_let_the_background_through() {
    static HOLES: [u8; 4] = [CLEAR, 20, 30, CLEAR];
    let holes = Texture { pixels: &HOLES, width: 2, height: 2, levels: 1 };
    let (pixels, _) = draw(|r, t| {
        r.flush(t);
        for (corners, uv) in square(50.0, 100.0) {
            r.cutout(corners, uv, holes, Edges::Clamp, t);
        }
    });
    assert_eq!([at(&pixels, 27, 19), at(&pixels, 36, 19)], [SKY, 20]);
    assert_eq!([at(&pixels, 27, 28), at(&pixels, 36, 28)], [30, SKY]);
}

#[test]
fn sprites_stand_on_their_foot_and_hide_behind_nearer_things() {
    let sprite = |z: f32, wall: f32| {
        draw(|r, t| {
            for (corners, uv) in square(10.0, wall) {
                r.solid(corners, uv, Texture { pixels: &[80], width: 1, height: 1, levels: 1 });
            }
            r.flush(t);
            r.sprite([0.0, 0.0, z], 5.0, false, 0.0, QUARTERS_TEXTURE, t);
        })
        .0
    };
    let front = sprite(100.0, 200.0);
    assert_eq!([at(&front, 30, 18), at(&front, 33, 18)], [1, 2]);
    assert_eq!([at(&front, 30, 22), at(&front, 33, 22)], [3, 4]);
    let behind = sprite(100.0, 50.0);
    assert_eq!(at(&behind, 31, 22), 80);
}
