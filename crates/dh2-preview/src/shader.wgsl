struct Globals {
    view_proj: mat4x4f,
    inverse: mat4x4f,
    shadow: array<mat4x4f, 3>,
    eye: vec4f,      // w: seconds
    sun: vec4f,      // direction to the sun; w: how far boughs are drawn twig by twig
    sun_color: vec4f,  // w: how far plants have depth
    sky_color: vec4f,  // light from above; w: how high the ground is under the viewer
    horizon: vec4f,  // w: fog density
    // x: draw like the original, y: snow, z: drawing shadows, w: clouds
    mode: vec4f,
    sun_at: vec4f,   // on the screen; z: visible
    // The new version. x: 1, or 0 for the original; y and z: layers of its grass and shrubs near
    // the ground; w: how much snow falls
    more: vec4f,
    // Woods with thick growth: x: 1; y: the layer that trails show; z: 1 if there are any
    wild: vec4f,
    // The glass of the scope in the hands: its middle on the screen, how far it goes from there in
    // heights of the screen, or 0 without one, and how far before the eye it is
    lens: vec4f,
    lens_to: vec4f,  // where it looks to, how much it enlarges, and how clearly it shows that
    weather: vec4f,  // how hard it rains, how wet everything is, and how far flakes were blown
    wind: vec4f,     // how far drops were blown, and how fast they are now
    house: vec4f,    // the middle of a building, and the cosine and sine of its turn
    house_size: vec4f,
    // The building one can go into, see rooms.rs: what is between its walls, what is under its roof,
    // and how high that is
    room: vec4f,
    cover: vec4f,
    roof: vec4f,
    // Its walls' holes that the sun shines through, and flames: see `Light` in pack.rs
    walls: array<vec4u, 16>,
    holes: array<vec4f, 40>,
    lamps: array<vec4f, 4>,
    within: vec4f,
    truck: vec4f,    // the middle of the truck, and the cosine and sine of its turn
    mill: vec4f,     // the turn of a vane in the wind, and how far the wheel before it has turned
    water: vec4f,    // how high still water stands, the first layer of what floats on it, and 1 if there is any
    sag: vec4f,      // how far the truck has come down: its middle, for each unit ahead and to the left
    view_near: mat4x4f, // `view_proj` for places as seen from the eye
    tires: vec4f,    // how much air its tires have lost: front left and right, rear left and right
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var pictures: texture_2d_array<f32>;
@group(1) @binding(1) var smp: sampler;
@group(1) @binding(2) var heights: texture_2d<f32>;
@group(1) @binding(3) var cells: texture_2d<u32>;
@group(1) @binding(4) var blocky: sampler;
@group(1) @binding(5) var trails: texture_2d<f32>;
@group(2) @binding(0) var shadow_map: texture_depth_2d_array;
@group(2) @binding(1) var shadow_smp: sampler_comparison;

const FINE: f32 = 64.0; // world units between two points of the ground
const LAST: f32 = 1022.0;

// Whether a building stands there.
fn built(p: vec2f) -> bool {
    let q = at_house(p);
    return all(q > g.house_size.xy + 3.0) && all(q < g.house_size.zw - 3.0);
}
fn at_house(p: vec2f) -> vec2f {
    let d = p - g.house.xy;
    return vec2f(d.x * g.house.z + d.y * g.house.w, d.y * g.house.z - d.x * g.house.w);
}
// Whether rain and snow don't get there.
fn covered(p: vec3f) -> bool {
    if (g.roof.y == 0.0) { return false; }
    let q = at_house(p.xy);
    let side = abs(select(q.y, q.x, g.roof.z > 0.0) / g.roof.z);
    let high = mix(g.roof.x, g.roof.y, pow(1.0 - min(side, 1.0), 0.6));
    return all(q > g.cover.xy) && all(q < g.cover.zw) && p.z - g.roof.w < high;
}
// 1 between the walls, 0 outside.
fn indoors(p: vec3f) -> f32 {
    let q = at_house(p.xy);
    let deep = min(q - g.room.xy, g.room.zw - q);
    return select(0.0, smoothstep(0.0, 2.0, min(deep.x, deep.y)), covered(p));
}
fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
// For the corners of a grid. In whole numbers, so that cells beside each other always agree about
// the corner they share; with fractions they differ far from 0, which shows as straight seams.
fn corner_hash(i: vec2i) -> f32 {
    var h = (bitcast<u32>(i.x) * 0x8da6b343u) ^ (bitcast<u32>(i.y) * 0xd8163841u);
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    return f32((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}
fn noise(p: vec2f) -> f32 {
    let i = vec2i(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(corner_hash(i), corner_hash(i + vec2i(1, 0)), u.x), mix(corner_hash(i + vec2i(0, 1)), corner_hash(i + 1), u.x), u.y);
}
fn fbm(p: vec2f) -> f32 {
    var a = 0.5;
    var q = p;
    var s = 0.0;
    for (var i = 0; i < 5; i++) {
        s += a * noise(q);
        q = mat2x2f(1.6, 1.2, -1.2, 1.6) * q;
        a *= 0.5;
    }
    return s;
}

fn ground(p: vec2f) -> f32 {
    let q = clamp(p / FINE, vec2f(0.0), vec2f(LAST));
    let i = vec2i(q);
    let f = q - vec2f(i);
    let a = textureLoad(heights, i, 0).x;
    let b = textureLoad(heights, i + vec2i(1, 0), 0).x;
    let c = textureLoad(heights, i + vec2i(0, 1), 0).x;
    let d = textureLoad(heights, i + vec2i(1, 1), 0).x;
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}
fn slope_at(i: vec2i) -> vec2f {
    let x = textureLoad(heights, i + vec2i(1, 0), 0).x - textureLoad(heights, i - vec2i(1, 0), 0).x;
    let y = textureLoad(heights, i + vec2i(0, 1), 0).x - textureLoad(heights, i - vec2i(0, 1), 0).x;
    return vec2f(x, y);
}
fn ground_normal(p: vec2f) -> vec3f {
    // Mixed from the slopes at the four points around it, so that no edges show.
    let q = clamp(p / FINE, vec2f(1.0), vec2f(LAST - 1.0));
    let i = vec2i(q);
    let f = q - vec2f(i);
    let s = mix(mix(slope_at(i), slope_at(i + vec2i(1, 0)), f.x), mix(slope_at(i + vec2i(0, 1)), slope_at(i + vec2i(1, 1)), f.x), f.y);
    return normalize(vec3f(-s, 2.0 * FINE));
}

// ---- Sky, fog and light

fn sky(d: vec3f) -> vec3f {
    let up = max(d.z, 0.0);
    let toward = max(dot(d, g.sun.xyz), 0.0);
    let zenith = g.sky_color.rgb * vec3f(0.55, 0.75, 1.1);
    var c = mix(g.horizon.rgb, zenith, 1.0 - exp(-up * 3.2));
    c += g.sun_color.rgb * (0.10 * pow(toward, 6.0) + 0.16 * pow(toward, 48.0));
    return c;
}
// A closed cover of cloud with soft folds.
fn overcast(d: vec3f) -> vec3f {
    let p = d.xy / (max(d.z, 0.0) + 0.22) + vec2f(g.eye.w * 0.003, 0.0);
    let fold = fbm(p * 0.9 + fbm(p * 1.7 + 3.0) * 0.9);
    let fine = fbm(p * vec2f(2.6, 4.2) + fold * 2.0);
    let toward = max(dot(d, g.sun.xyz), 0.0);
    let dark = g.sky_color.rgb * mix(vec3f(0.60, 0.67, 0.76), vec3f(0.76, 0.78, 0.81), g.mode.y * g.more.x);
    let pale = g.horizon.rgb * mix(1.18, 1.42, g.mode.y * g.more.x) + g.sun_color.rgb * 0.10 * pow(toward, 3.0);
    let c = mix(dark, pale, smoothstep(0.28, 0.72, fold * 0.75 + fine * 0.25));
    return mix(sky(d), c, smoothstep(0.0, 0.28, d.z));
}
fn sky_with_clouds(d: vec3f) -> vec3f {
    let shut = smoothstep(0.86, 0.97, g.mode.w);
    if (shut >= 1.0) { return overcast(d); }
    var c = sky(d);
    let toward = max(dot(d, g.sun.xyz), 0.0);
    if (d.z > 0.015) {
        let p = d.xy / (d.z + 0.12) * 1.4 + vec2f(g.eye.w * 0.004, 0.0);
        let n = fbm(p * 1.3 + fbm(p * 2.1) * 0.6);
        let amount = smoothstep(0.62 - g.mode.w * 0.35, 0.95 - g.mode.w * 0.2, n);
        let thick = smoothstep(0.5, 0.95, fbm(p * 1.3 + g.sun.xy * 0.12));
        let lit = g.sun_color.rgb * (0.30 + 0.5 * pow(toward, 8.0)) + g.sky_color.rgb * 0.75;
        let cloud = mix(lit, g.sky_color.rgb * 0.7 + g.horizon.rgb * 0.2, thick * 0.6);
        c = mix(c, cloud, amount * smoothstep(0.015, 0.2, d.z) * 0.9);
    }
    c += g.sun_color.rgb * 18.0 * smoothstep(0.99985, 0.99995, toward) * (1.0 - g.mode.w * 0.8);
    if (shut > 0.0) { c = mix(c, overcast(d), shut); }
    return c;
}
fn fog(c: vec3f, p: vec3f) -> vec3f {
    let v = p - g.eye.xyz;
    let far = length(v);
    let d = v / max(far, 0.001);
    // Thicker in the hollows.
    var low = 1.0 + mix(1.2, 0.25, g.mode.y * g.more.x) * exp(-max(p.z - g.sky_color.w + 150.0, 0.0) / 260.0);
    // Mist lies on still water.
    if (g.water.z > 0.5) { low = 1.0 + 1.6 * exp(-max(p.z - g.water.x, 0.0) / 34.0); }
    let amount = 1.0 - exp(-pow(far * g.horizon.w * low, 1.25));
    let haze = sky(normalize(vec3f(d.xy, max(d.z, 0.02) * 0.5 + 0.02)));
    return dusty(mix(c, haze, min(amount, 0.985)), d, far);
}

// What a quality level changes: see `Level` in render.rs.
override SHADOW_SIDE: f32 = 2048.0;
override TAPS: i32 = 10;
override GRASS_SIDE: u32 = 640u;
// How far blades stand apart, next to the best level.
override GRASS_GAP: f32 = 1.0;
override BLOOM: i32 = 24;
override SHAFTS: i32 = 40;
// Parts of a picture less solid than this are left out.
// Steps through the dust in a room.
override BEAMS: i32 = 18;
override CUT: f32 = 0.02;
// Smooths edges in the finished picture, where pixels have only one sample.
override SMOOTH: bool = false;
// Bumps of the ground from the pixels beside, which saves reading its picture twice more.
override PLAIN: bool = false;
// Steps along a reflection in still water.
override MIRROR: i32 = 32;
override TUFTS: u32 = 190u;
const TUFT_GAP: f32 = 7.5;
const LOW_GAP: f32 = 6.2;
// Has to be the same as in render.rs.
const DROPS: u32 = 14000u;

fn sunlight(p: vec3f, n: vec3f, pixel: vec2f) -> f32 {
    let far = distance(p, g.eye.xyz);
    var i = 0;
    if (far > 640.0) { i = 1; }
    if (far > 2800.0) { i = 2; }
    if (far > 11500.0) { return 0.75; }
    var texel = array<f32, 3>(0.8, 3.2, 12.5);
    let q = g.shadow[i] * vec4f(p + n * texel[i] * 1.6 * (2048.0 / SHADOW_SIDE), 1.0);
    let uv = q.xy * vec2f(0.5, -0.5) + 0.5;
    let turn = hash(pixel) * 6.283;
    var s = 0.0;
    // Light through clouds has no sharp edges.
    let spread = select(1.6, 2.4, i == 0) * (1.0 + 2.5 * g.mode.y * g.more.x) / SHADOW_SIDE;
    for (var k = 0; k < TAPS; k++) {
        let a = f32(k) * 2.39996 + turn;
        let r = sqrt((f32(k) + 0.5) / f32(TAPS)) * spread;
        s += textureSampleCompareLevel(shadow_map, shadow_smp, uv + r * vec2f(cos(a), sin(a)), i, q.z - 0.0004);
    }
    return s / f32(TAPS);
}

var<private> in_room: bool = false;
// The outside of a building, seen from inside: frames of windows and doors.
var<private> frame_: bool = false;

// ---- Rooms: the sun through windows, doors and the cracks between boards, and lamps

// How much sun comes through the walls to a place inside, and how far it is to the hole. Of the
// cracks only, or of all holes.
fn through_holes(p: vec3f, cracks: bool) -> vec2f {
    let q = at_house(p.xy);
    let s = vec2f(g.sun.x * g.house.z + g.sun.y * g.house.w, g.sun.y * g.house.z - g.sun.x * g.house.w);
    let to = (select(g.room.xy, g.room.zw, s > vec2f(0.0)) - q) / select(s, vec2f(0.0001), abs(s) < vec2f(0.0001));
    let t = max(min(to.x, to.y), 0.0);
    let wall = select(2 + i32(s.y > 0.0), i32(s.x > 0.0), to.x < to.y);
    let at = vec2f(select(q.x + s.x * t, q.y + s.y * t, to.x < to.y), p.z - g.roof.w + g.sun.z * t);
    // The sun is no point, so edges get softer the farther they are.
    let soft = select(2.4, 0.12, cracks) + t * 0.0055;
    // Only the nearest hole counts: they are farther apart than the light spreads.
    let along = select(vec2f(g.room.x, g.room.z), vec2f(g.room.y, g.room.w), to.x < to.y);
    let j = u32(clamp((at.x - along.x) / (along.y - along.x) * 64.0, 0.0, 63.0));
    let which = (g.walls[u32(wall) * 4u + j / 16u][(j / 4u) % 4u] >> ((j % 4u) * 8u)) & 255u;
    if (which == 0u) { return vec2f(0.0, t); }
    let h = g.holes[which - 1u];
    if (cracks && h.z > 1.0) { return vec2f(0.0, t); }
    let d = abs(at - h.xy);
    let part = clamp((min(h.zw, d + soft) - max(-h.zw, d - soft)) / (2.0 * soft), vec2f(0.0), vec2f(1.0));
    return vec2f(part.x * part.y, t);
}
// Whether trees or hills outside keep the sun from a hole.
fn sun_outside(p: vec3f) -> f32 {
    let q = g.shadow[0] * vec4f(p, 1.0);
    return textureSampleCompareLevel(shadow_map, shadow_smp, q.xy * vec2f(0.5, -0.5) + 0.5, 0, q.z - 0.0004);
}
const FLAME: vec3f = vec3f(1.0, 0.56, 0.20);
fn dusty(c: vec3f, d: vec3f, far: f32) -> vec3f {
    if (g.within.x <= 0.0) { return c; }
    var out = c;
    // The glow around flames. It is the same as adding up the light at each point of the way.
    for (var i = 0; i < i32(g.within.y); i++) {
        let l = g.lamps[i];
        let v = vec3f(g.house.xy + vec2f(l.x * g.house.z - l.y * g.house.w, l.x * g.house.w + l.y * g.house.z), l.z + g.roof.w) - g.eye.xyz;
        let b = dot(v, d);
        let h = sqrt(max(dot(v, v) - b * b, 0.0) + 1.2);
        out += FLAME * (0.055 * l.w * (0.97 + 0.03 * sin(g.eye.w * 7.0 + f32(i) * 2.0 + sin(g.eye.w * 3.1))) * (atan((far - b) / h) + atan(b / h)) / h);
    }
    if (BEAMS > 0 && g.within.z > 0.0) {
        // To the wall where one looks, or to what is before it.
        let q = at_house(g.eye.xy);
        let s = vec2f(d.x * g.house.z + d.y * g.house.w, d.y * g.house.z - d.x * g.house.w);
        let to = (select(g.room.xy, g.room.zw, s > vec2f(0.0)) - q) / select(s, vec2f(0.0001), abs(s) < vec2f(0.0001));
        let end = min(far, min(to.x, to.y));
        let step_ = end / f32(BEAMS);
        var sum = 0.0;
        // Steps begin elsewhere in each pixel, in a pattern that eyes don't notice.
        let on = g.view_proj * vec4f(g.eye.xyz + d * 100.0, 1.0);
        let start = fract(52.9829189 * fract(dot(floor(on.xy / on.w * vec2f(960.0, 540.0)), vec2f(0.06711056, 0.00583715))));
        for (var k = 0; k < BEAMS; k++) {
            let p = g.eye.xyz + d * (step_ * (f32(k) + start));
            let sun = through_holes(p, false);
            if (sun.x > 0.01 && covered(p)) { sum += sun.x * smoothstep(0.0, 110.0, step_ * (f32(k) + start)) * sun_outside(p + g.sun.xyz * (sun.y + 7.0)); }
        }
        out += g.sun_color.rgb * (sum * step_ * 0.0009 * (1.0 + 1.3 * pow(max(dot(d, g.sun.xyz), 0.0), 3.0)));
    }
    return out;
}
// Shadows are too coarse for what is right behind a wall or a roof, which the sun would shine through.
fn through_wall(p: vec3f) -> f32 {
    if (!in_room) { return 1.0; }
    return indoors(p + g.sun.xyz * 5.0 + vec3f(0.0, 0.0, 3.0));
}
fn shade(albedo: vec3f, n: vec3f, p: vec3f, open: f32, through: f32, shine: f32, pixel: vec2f) -> vec3f {
    let v = normalize(g.eye.xyz - p);
    let facing = dot(n, g.sun.xyz);
    let front = max(mix(facing, facing * 0.6 + 0.4, through), 0.0);
    // Light that comes through the leaves when looking toward the sun.
    let glow = through * pow(max(dot(-v, g.sun.xyz), 0.0), 3.0) * 0.9;
    // What is turned away gets none, so its shadow needs no look.
    var lit = 0.0;
    if (front > 0.0 || glow > 0.0 || shine > 0.0) { lit = sunlight(p, n, pixel) * through_wall(p); }
    if (in_room && front > 0.0 && g.within.z > 0.0) {
        // Shadows leak at the roof, so none comes but through a hole.
        lit *= smoothstep(0.0, 0.3, through_holes(p, false).x);
        let sun = through_holes(p, true);
        if (sun.x > 0.01) { lit = max(lit, sun.x * sun_outside(p + g.sun.xyz * (sun.y + 7.0))); }
    }
    var around = mix(g.horizon.rgb * mix(0.55 * (0.5 + albedo), vec3f(0.62), g.mode.y * g.more.x), g.sky_color.rgb * 1.0, n.z * 0.5 + 0.5);
    // Light bounces between the bright leaves above and those below.
    if (in_room) {
        // Day and lamps between brown boards.
        let warm = select(vec3f(1.38, 1.36, 1.36), vec3f(1.14, 1.04, 1.02), g.within.y > 0.0);
        around = mix(vec3f(0.62), around, 0.12) * warm;
    } else if (frame_) {
        around = mix(vec3f(brightness(around)), around, 0.25) * vec3f(0.66, 0.62, 0.55);
    } else if (swamp()) { around = around * 1.45 + vec3f(0.17, 0.15, 0.11);
    } else if (rainy()) { around = around * 1.38 + vec3f(0.085, 0.105, 0.070);
    } else if (brush()) { around = around * 1.35 + vec3f(0.07, 0.065, 0.055);
    } else if (south()) { around = around * 1.70 + vec3f(0.20, 0.19, 0.16); } else if (g.wild.x > 0.5) { around = around * 1.55 + vec3f(0.34, 0.25, 0.15); }
    let h = normalize(v + g.sun.xyz);
    let gloss = shine * pow(max(dot(n, h), 0.0), 40.0);
    return albedo * (g.sun_color.rgb * lit * (front * mix(1.0, open, 0.6) + glow * open) + around * open) + g.sun_color.rgb * lit * gloss;
}

// ---- Footprints: see tracks.rs

struct Pressed {
    at: vec2f,
    ahead: vec2f,
    deep: f32,
    kind: f32,
    side: f32,
    size: f32,
};
@group(3) @binding(0) var<storage, read> prints: array<Pressed>;
@group(3) @binding(1) var<storage, read> print_cells: array<u32>;
@group(3) @binding(2) var feet: texture_2d_array<f32>;
const CELLS: i32 = 128;
const CELL: f32 = 8.0;
const DEEP: u32 = 6u;

fn print_cell(p: vec2f) -> u32 {
    let c = vec2i(floor(p / CELL)) & vec2i(CELLS - 1);
    return u32(c.y * CELLS + c.x) * DEEP;
}
// How far the ground is pressed down at a place, and the rim that was pushed up around it.
fn pressed(p: vec2f, wide: f32) -> f32 {
    let first = print_cell(p);
    var down = 0.0;
    var rim = 0.0;
    for (var k = 0u; k < DEEP; k++) {
        let id = print_cells[first + k];
        if (id == 0u) { break; }
        let f = prints[id - 1u];
        let d = p - f.at;
        let at = vec2f(dot(d, vec2f(f.ahead.y, -f.ahead.x)) * f.side, -dot(d, f.ahead)) + 0.5;
        if (any(at < vec2f(0.0)) || any(at > vec2f(1.0))) { continue; }
        let mip = max(log2(wide / f.size * 256.0), 0.0);
        let deep = textureSampleLevel(feet, smp, at, i32(f.kind + 0.5), mip).x;
        let around = textureSampleLevel(feet, smp, at, i32(f.kind + 0.5), max(mip, 4.6)).x;
        let edge = min(min(at.x, 1.0 - at.x), min(at.y, 1.0 - at.y));
        down = max(down, deep * f.deep);
        rim = max(rim, around * (1.0 - deep) * f.deep * 0.35 * smoothstep(0.0, 0.08, edge));
    }
    return rim * (1.0 - smoothstep(0.0, 0.1, down)) - down;
}
fn has_prints(p: vec2f) -> bool {
    return all(abs(p - g.eye.xy) < vec2f(f32(CELLS / 2 - 1) * CELL)) && print_cells[print_cell(p)] != 0u;
}
// Whether something trod on the plants here: how flat they are, and which way they lie.
fn trodden(p: vec2f) -> vec3f {
    var most = vec3f(0.0);
    if (g.more.x < 0.5) { return most; }
    // The hunter's own legs part them.
    let own = p - g.eye.xy;
    most = vec3f(normalize(own + 0.001), 0.75 * (1.0 - smoothstep(3.0, 9.0, length(own))));
    if (!has_prints(p)) { return most; }
    let first = print_cell(p);
    for (var k = 0u; k < DEEP; k++) {
        let id = print_cells[first + k];
        if (id == 0u) { break; }
        let f = prints[id - 1u];
        let flat_ = 0.9 * (1.0 - smoothstep(f.size * 0.45, f.size * 0.45 + 1.5, distance(p, f.at)));
        if (flat_ > most.z) { most = vec3f(normalize(f.ahead), flat_); }
    }
    return most;
}

// ---- The ground

struct Ground {
    @builtin(position) clip: vec4f,
    @location(0) p: vec3f,
};
@vertex
fn vs_ground(@builtin(vertex_index) v: u32, @location(0) cell: vec2f) -> Ground {
    // Five corners by five: see `patch` in render.rs.
    let xy = (cell * 4.0 + vec2f(f32(v % 5u), f32(v / 5u))) * FINE;
    var o: Ground;
    o.p = vec3f(xy, ground(xy));
    o.clip = g.view_proj * vec4f(o.p, 1.0);
    return o;
}

fn cell_layer(c: vec2i) -> i32 {
    return i32(textureLoad(cells, clamp(c, vec2i(0), vec2i(255)), 0).x);
}
// Thick woods are those of Michigan, or of Georgia with its pines and sand.
fn south() -> bool { return g.wild.x > 1.5 && g.wild.x < 2.5; }
// The flooded woods of Louisiana.
fn swamp() -> bool { return g.wild.x > 2.5 && g.wild.x < 3.5; }
// The brush country of Texas: dry, bright and open.
fn brush() -> bool { return g.wild.x > 3.5 && g.wild.x < 4.5; }
// The rainforest of the Oregon coast: green, wet and dim.
fn rainy() -> bool { return g.wild.x > 4.5; }
// Where a run of water crosses the woods.
fn flows() -> bool { return g.wild.x < -0.5 || (rainy() && g.water.z < 0.5); }
// Thick woods in winter: hardwoods after the first snow, or old firs and cedars in deep snow.
fn hardwoods() -> bool { return g.wild.x < -0.5 && g.wild.x > -1.5; }
fn old_firs() -> bool { return g.wild.x < -1.5; }
// How far a place is from the middle of the nearest trail, less than 0 to one side of it, and half
// of that trail's width: see trails.rs.
fn trail(p: vec2f) -> vec2f {
    if (g.wild.z < 0.5) { return vec2f(128.0, 0.0); }
    let q = clamp((p / FINE + 0.5) / 1024.0, vec2f(0.0005), vec2f(0.9995));
    let t = textureSampleLevel(trails, smp, q, 0.0).xy;
    return vec2f((t.x * 255.0 - 127.5) / 127.0 * 128.0, t.y * 64.0);
}
// Less than 0 on the trail, and how far it is from its edge. The strip between the ruts of a road is
// not part of it.
fn trodden_way(p: vec2f) -> f32 {
    let t = trail(p);
    let far = abs(t.x);
    if (t.y > 14.0) { return abs(far - t.y * 0.62) - t.y * 0.34; }
    return far - t.y;
}
// How far a place is from the water of a run, less than 0 in it. It is wider than any trail.
fn water_way(p: vec2f) -> f32 {
    if (g.wild.z < 0.5) { return 128.0; }
    let far = textureSampleLevel(trails, smp, clamp((p / FINE + 0.5) / 1024.0, vec2f(0.0005), vec2f(0.9995)), 0.0).z;
    return abs((far * 255.0 - 127.5) / 127.0 * 128.0 + (noise(p / 64.0 + 9.0) - 0.5) * 34.0 + (noise(p / 21.0) - 0.5) * 12.0) - 5.0 - 17.0 * noise(p / 90.0 + 4.0) - 5.0 * noise(p / 13.0) - 2.0 * noise(p / 4.0) - select(0.0, 12.0, brush() || rainy());
}
// Round stones: how high they are, and a number for each.
fn pebbles(p: vec2f) -> vec2f {
    var best = vec2f(9.0, 0.0);
    let c = floor(p);
    for (var y = -1; y < 2; y++) {
        for (var x = -1; x < 2; x++) {
            let id = c + vec2f(f32(x), f32(y));
            let r = hash(id + 3.3);
            let d = length((id + 0.5 + 0.6 * (vec2f(hash(id), hash(id + 7.7)) - 0.5) - p) * vec2f(1.0, 0.8 + 0.5 * r)) / (0.36 + 0.26 * r);
            if (d < best.x) { best = vec2f(d, r); }
        }
    }
    return vec2f(sqrt(max(1.0 - best.x * best.x, 0.0)), best.y);
}
// The picture of the ground without a visible repeat: two turned copies mixed by noise.
fn ground_picture(p: vec2f, layer: i32, dx: vec2f, dy: vec2f) -> vec3f {
    let turn = mat2x2f(0.803, 0.596, -0.596, 0.803);
    // The litter of leaves has its real size: 10 feet of it are in a picture.
    let size = select(vec2f(256.0, 187.0), vec2f(36.0, 31.0), g.wild.x > 0.5);
    let a = textureSampleGrad(pictures, smp, p / size.x, layer, dx / size.x, dy / size.x).rgb;
    let b = textureSampleGrad(pictures, smp, turn * p / size.y + 0.37, layer, turn * dx / size.y, turn * dy / size.y).rgb;
    return mix(a, b, smoothstep(0.35, 0.65, noise(p / 170.0)));
}
fn ground_color(at: vec2f, dx: vec2f, dy: vec2f) -> vec3f {
    // Ragged edges where the picture would only be blurry.
    let rough = vec2f(noise(at * 0.35), noise(at * 0.35 + 17.0)) + 0.6 * vec2f(noise(at * 1.1), noise(at * 1.1 + 9.0)) - 0.8;
    let p = at + rough * (3.0 + 5.0 * g.mode.y) * (1.0 - 0.75 * g.more.x);
    let q = p / 256.0 - 0.5 + (vec2f(noise(p / 60.0), noise(p / 60.0 + 40.0)) - 0.5) * 0.8;
    let i = vec2i(floor(q));
    let f = smoothstep(vec2f(0.15), vec2f(0.85), fract(q));
    let l = vec4<i32>(cell_layer(i), cell_layer(i + vec2i(1, 0)), cell_layer(i + vec2i(0, 1)), cell_layer(i + vec2i(1, 1)));
    // Only their borders are ragged, not the leaves.
    let lies = select(p, at, g.wild.x > 0.5);
    var c = ground_picture(lies, l.x, dx, dy);
    if (any(l != vec4<i32>(l.x))) {
        c = mix(mix(c, ground_picture(lies, l.y, dx, dy), f.x), mix(ground_picture(lies, l.z, dx, dy), ground_picture(lies, l.w, dx, dy), f.x), f.y);
    }
    if (g.wild.z > 0.5) {
        // Sand shows through the needles in scraps.
        let scraps = select(0.0, 13.0 * smoothstep(0.46, 0.66, noise(at / 11.0) * 0.6 + noise(at / 3.7) * 0.4), south());
        let way = trodden_way(at) + rough.x * select(3.0, 9.0, south()) + scraps * smoothstep(-14.0, 0.0, trodden_way(at));
        if (way < 5.0) { c = mix(c, ground_picture(at, i32(g.wild.y + 0.5), dx, dy) * select(vec3f(0.98, 1.08, 0.95), vec3f(0.96, 0.96, 1.0), south()) * mix(0.92, 1.0, smoothstep(-6.0, 4.0, way)), 1.0 - smoothstep(-3.0, 5.0, way)); }
    }
    return c;
}
// Oak leaves that the first snow has not covered: their colour, and how much of them shows.
fn leaves_below(p: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
    let layer = i32(g.wild.w + 0.5);
    let turn = mat2x2f(0.803, 0.596, -0.596, 0.803);
    let a = textureSampleGrad(pictures, smp, p / 27.0, layer, dx / 27.0, dy / 27.0);
    let b = textureSampleGrad(pictures, smp, turn * p / 23.0 + 0.37, layer, turn * dx / 23.0, turn * dy / 23.0);
    let c = select(a, b, noise(p / 47.0) > 0.5);
    // Its alpha is how high each leaf lies: the snow has covered the lowest first. It is deepest
    // in the open and thin along the trails, where it has been trodden down.
    let high = c.a * 2.0 - 1.0;
    let way = trodden_way(p);
    let trod = 1.0 - smoothstep(-3.0, 5.0, way + (noise(p / 7.0) - 0.5) * 7.0);
    let lies = noise(p / 130.0 + 5.0) * 0.20 + noise(p / 31.0) * 0.27 + noise(p / 8.0 + 3.0) * 0.36 + noise(p / 2.6) * 0.21;
    let deep = mix(lies * 2.3 - 0.80, lies * 0.7 - 0.50, trod);
    let soft = 0.05 + 0.35 * smoothstep(0.1, 1.5, max(length(dx), length(dy)));
    let grey = vec3f(dot(c.rgb, vec3f(0.3, 0.59, 0.11)));
    return vec4f(mix(grey, c.rgb, 0.62) * vec3f(0.96, 0.86, 0.78) * mix(1.0, 0.70, trod), max(smoothstep(-soft, soft, high - deep), 0.92 * trod));
}
fn brightness(c: vec3f) -> f32 { return dot(c, vec3f(0.3, 0.59, 0.11)); }

// Smooth waves around 0, which show no grid when light falls on them.
fn slant(i: vec2i, f: vec2f) -> f32 {
    let a = corner_hash(i) * 6.2832;
    return dot(vec2f(cos(a), sin(a)), f);
}
fn waves(p: vec2f) -> f32 {
    let i = vec2i(floor(p));
    let f = p - floor(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let x = vec2f(1.0, 0.0);
    return mix(mix(slant(i, f), slant(i + vec2i(1, 0), f - x), u.x), mix(slant(i + vec2i(0, 1), f - x.yx), slant(i + 1, f - 1.0), u.x), u.y);
}
// The surface of the snow: long drifts across the wind, dips between them and small hollows.
fn drift(p: vec2f) -> f32 {
    let q = mat2x2f(0.88, 0.47, -0.47, 0.88) * p;
    let r = mat2x2f(0.31, 0.95, -0.95, 0.31) * p;
    let bend = vec2f(waves(r / 90.0), waves(r / 90.0 + 19.0)) * 0.8;
    let long = waves(q / vec2f(38.0, 84.0) + bend);
    let dips = waves(q / vec2f(13.0, 21.0) + bend * 1.7);
    let small = waves(r / vec2f(4.1, 6.5));
    return long * 5.5 + dips * 2.0 + small * 0.35;
}
const WHEELS = vec2f(21.65, 10.5);
// How much of the sky the ground sees below the truck and beside its wheels.
fn beneath(p: vec2f) -> f32 {
    let d = p - g.truck.xy;
    if (g.more.x < 0.5 || dot(g.truck.zw, g.truck.zw) < 0.5 || dot(d, d) > 2500.0) { return 1.0; }
    let q = abs(vec2f(dot(d, g.truck.zw), dot(d, vec2f(-g.truck.w, g.truck.z))));
    let body = max(q - vec2f(31.0, 10.0), vec2f(0.0));
    let wheel = max(abs(q - WHEELS) - vec2f(1.6, 1.2), vec2f(0.0));
    return (1.0 - 0.72 * (1.0 - smoothstep(0.0, 7.0, length(body)))) * (1.0 - 0.75 * (1.0 - smoothstep(0.0, 3.0, length(wheel))));
}
@fragment
fn fs_ground(at: Ground) -> @location(0) vec4f {
    var i = at;
    if (g.within.w > 0.0 && i.p.z < g.roof.w + 32.0) {
        // The hill doesn't fill the tunnel in it.
        let q = at_house(i.p.xy);
        if (all(q > g.room.xy + 2.0) && all(q < g.room.zw - 2.0)) { discard; }
    }
    let dx = dpdx(i.p.xy);
    let dy = dpdy(i.p.xy);
    if (g.mode.x > 0.5) {
        let raw = textureSampleGrad(pictures, blocky, i.p.xy / 256.0, cell_layer(vec2i(i.p.xy / 256.0)), dx / 256.0, dy / 256.0).rgb;
        return vec4f(raw, 1.0);
    }
    let far = distance(i.p, g.eye.xyz);
    let wide = max(length(dx), length(dy));
    var sunk = 0.0;
    var tilt = vec2f(0.0);
    if (g.more.x > 0.5 && has_prints(i.p.xy)) {
        // Looks into the print along the line of sight.
        let v = normalize(i.p - g.eye.xyz);
        let along = v.xy / max(-v.z, 0.12);
        if (far < 250.0) {
            var t = 0.0;
            for (var k = 0; k < 10; k++) {
                let h = -pressed(i.p.xy + along * t, wide);
                if (h <= t) { break; }
                t += (h - t) * 0.6;
            }
            i.p = vec3f(i.p.xy + along * t, i.p.z);
        }
        sunk = pressed(i.p.xy, wide);
        let e = max(0.045, wide * 0.7);
        tilt = vec2f(pressed(i.p.xy + vec2f(e, 0.0), wide) - sunk, pressed(i.p.xy + vec2f(0.0, e), wide) - sunk) / e;
    }
    var c = ground_color(i.p.xy, dx, dy);
    let was = brightness(c);
    var stony = vec3f(0.0);
    if (south()) { c = mix(vec3f(brightness(c)), c, 0.70) * vec3f(1.02, 0.95, 0.82);
        // Behind the grass and the palmetto that are drawn, the ground takes on their colours.
        let growth = noise(i.p.xy / 120.0 + 3.0) * 0.7 + noise(i.p.xy / 35.0) * 0.3;
        let seen = mix(vec3f(0.190, 0.122, 0.055), vec3f(0.085, 0.085, 0.030), smoothstep(0.52, 0.66, growth)) * (0.7 + 0.6 * noise(i.p.xy / 9.0));
        c = mix(c, seen, 0.80 * smoothstep(350.0, 1300.0, far) * smoothstep(2.0, 12.0, trodden_way(i.p.xy)));
    }
    else if (swamp()) {
        c = mix(vec3f(brightness(c)), c, 0.52) * vec3f(0.76, 0.70, 0.61);
        // Dark and wet at the shore.
        c *= mix(0.52, 1.0, smoothstep(-1.5, 3.0, i.p.z - g.water.x + 3.0 * (noise(i.p.xy / 14.0) - 0.5)));
    }
    else if (brush()) {
        c = mix(vec3f(brightness(c)), c, 0.86) * vec3f(0.98, 0.94, 0.88);
        // Far away the ground is what grows on it.
        let growth = noise(i.p.xy / 120.0 + 3.0) * 0.7 + noise(i.p.xy / 35.0) * 0.3;
        let seen = mix(vec3f(0.235, 0.165, 0.078), vec3f(0.115, 0.108, 0.040), smoothstep(0.50, 0.66, growth)) * (0.7 + 0.6 * noise(i.p.xy / 9.0));
        c = mix(c, seen, 0.75 * smoothstep(400.0, 1500.0, far) * smoothstep(2.0, 12.0, trodden_way(i.p.xy)) * smoothstep(0.0, 10.0, water_way(i.p.xy)));
        let bed_ = water_way(i.p.xy);
        if (bed_ < 26.0) {
            // The dry bed of a creek: gravel in long bars, sand between them, and worn slabs of pale rock.
            let detail = 1.0 - smoothstep(200.0, 900.0, far);
            let big = pebbles(i.p.xy / 2.3);
            let small = pebbles(i.p.xy / 0.9 + 40.0);
            let bars = smoothstep(0.40, 0.58, noise(i.p.xy / 38.0 + 7.0) * 0.7 + noise(i.p.xy / 9.0) * 0.3);
            let high = max(big.x * step(0.45, big.y), small.x * 0.55) * bars;
            let tone = mix(big.y, small.y, step(big.x * step(0.45, big.y), small.x * 0.55));
            let sand = c * vec3f(1.12, 1.10, 1.06);
            let stones_ = mix(vec3f(0.27, 0.205, 0.145), vec3f(0.56, 0.46, 0.35), tone) * mix(0.62, 1.12, smoothstep(0.0, 0.7, high));
            var bed = mix(sand, mix(sand * 0.85, stones_, smoothstep(0.02, 0.22, high)), mix(0.55 * bars, 1.0, detail) * step(0.001, bars));
            let layers = noise(i.p.xy / 52.0 + 21.0) * 0.75 + noise(i.p.xy / 11.0) * 0.25;
            let slab = smoothstep(0.62, 0.66, layers);
            let crack = smoothstep(0.0, 0.06, abs(fract(layers * 16.0) - 0.5));
            bed = mix(bed, vec3f(0.50, 0.415, 0.32) * (0.80 + 0.35 * noise(i.p.xy / 2.7)) * mix(0.55, 1.0, crack), slab * 0.9);
            // Its cut banks are bare earth.
            let bank = 1.0 - smoothstep(4.0, 17.0, bed_ + (noise(i.p.xy / 6.0) - 0.5) * 12.0);
            let floor_ = 1.0 - smoothstep(-3.0, 2.5, bed_ + (noise(i.p.xy / 4.0) - 0.5) * 6.0);
            let earth = vec3f(0.47, 0.35, 0.235) * (0.62 + 0.6 * noise(vec2f(i.p.z * 1.9, bed_ * 0.12)) + 0.2 * noise(i.p.xy / 1.7));
            c = mix(mix(c, earth, 0.85 * bank), bed, floor_);
            let e = 0.12;
            let q = i.p.xy / 2.3;
            stony = vec3f((vec2f(pebbles(q + vec2f(e, 0.0)).x, pebbles(q + vec2f(0.0, e)).x) - big.x) / e * step(0.45, big.y) * bars * detail * (1.0 - slab), floor_);
        }
    }
    else if (rainy()) {
        c = mix(vec3f(brightness(c)), c, 0.82) * vec3f(0.86, 0.86, 0.80);
        // Far away the ground is the ferns and the moss that cover it.
        let growth = noise(i.p.xy / 120.0 + 3.0) * 0.7 + noise(i.p.xy / 35.0) * 0.3;
        let seen = mix(vec3f(0.105, 0.125, 0.030), vec3f(0.050, 0.082, 0.024), smoothstep(0.40, 0.58, growth)) * (0.6 + 0.8 * noise(i.p.xy / 9.0));
        c = mix(c, seen, 0.75 * smoothstep(350.0, 1300.0, far) * smoothstep(2.0, 12.0, trodden_way(i.p.xy)));
        if (g.water.z > 0.5) { c = mix(vec3f(0.085, 0.072, 0.055) * (0.6 + 0.8 * noise(i.p.xy / 5.0)), c, smoothstep(0.5, 7.0, i.p.z - g.water.x + 6.0 * (noise(i.p.xy / 14.0) - 0.5))); }
    }
    else if (g.wild.x > 0.5) { c = mix(vec3f(brightness(c)), c, 0.66) * vec3f(0.98, 0.96, 0.76); }
    let bare = brightness(c);
    var litter = vec4f(0.0);
    if (g.more.x > 0.5 && g.mode.y > 0.5) {
        // Fresh snow has dusted whatever still looks out.
        let open_ = 1.0 - smoothstep(0.30, 0.55, brightness(c));
        c = mix(c, vec3f(0.66, 0.70, 0.76), open_ * (0.60 + 0.35 * noise(i.p.xy * 0.13)));
        if (hardwoods()) {
            litter = leaves_below(i.p.xy, dx, dy);
            c = mix(c, litter.rgb, litter.a);
        }
    }
    var n = ground_normal(i.p.xy);
    let near = 1.0 - smoothstep(300.0, 1500.0, far);
    let beside = vec2f(dpdx(bare), dpdy(bare));
    if (near > 0.0) {
        // Bumps from the picture itself, and grain finer than its pixels.
        let e = 1.2;
        if (PLAIN) {
            let area = dx.x * dy.y - dx.y * dy.x;
            let rise = vec2f(beside.x * dy.y - beside.y * dx.y, beside.y * dx.x - beside.x * dy.x) / (sign(area) * max(abs(area), 1e-6)) * min(e, wide);
            // Where snow lies on it, the picture below is darker, as in the other way.
            n = normalize(n - vec3f(clamp(rise, vec2f(-0.3), vec2f(0.3)) + bare - select(brightness(c), was, brush()), 0.0) * 3.0 * near);
        } else {
            let bx = brightness(ground_color(i.p.xy + vec2f(e, 0.0), dx, dy)) - select(brightness(c), was, brush());
            let by = brightness(ground_color(i.p.xy + vec2f(0.0, e), dx, dy)) - select(brightness(c), was, brush());
            n = normalize(n - vec3f(bx, by, 0.0) * 3.0 * near);
        }
        let grain = noise(i.p.xy * 1.7) * 0.6 + noise(i.p.xy * 4.1) * 0.4;
        c *= 1.0 + (grain - 0.5) * 0.5 * near * (1.0 - 0.7 * g.mode.y);
    }
    if (stony.z > 0.0) { n = normalize(mix(n, normalize(ground_normal(i.p.xy) - vec3f(stony.xy, 0.0) * 0.45), stony.z)); }
    var open = 0.9 * beneath(i.p.xy);
    if (sunk != 0.0 || any(tilt != vec2f(0.0))) {
        n = normalize(n - vec3f(tilt, 0.0) * 1.2);
        let depth = smoothstep(0.0, 0.35, -sunk);
        let white = smoothstep(0.35, 0.6, brightness(c));
        // Pressed snow is bluer, and pressed earth wet.
        c = mix(c * mix(vec3f(1.0), vec3f(0.42, 0.40, 0.38), depth), c * mix(vec3f(1.0), vec3f(0.50, 0.62, 0.80), depth), white);
        open *= 1.0 - 0.45 * depth;
    }
    c *= 0.82 + 0.36 * fbm(i.p.xy / 1400.0) + 0.1 * (noise(i.p.xy / 90.0) - 0.5);
    var shine = g.mode.y * 0.10;
    if (g.more.x > 0.5 && g.mode.y > 0.5) {
        // Soft drifts and dips, which the light finds.
        let white = smoothstep(0.35, 0.6, brightness(c));
        let e = 1.5;
        let h = drift(i.p.xy);
        // Deep snow lies in soft heaps over whatever is below.
        let heaps = select(1.0, 1.7, old_firs());
        var slope = vec2f(0.0);
        if (far < 3000.0 && white > 0.0) { slope = vec2f(drift(i.p.xy + vec2f(e, 0.0)) - h, drift(i.p.xy + vec2f(0.0, e)) - h) / e; }
        n = normalize(n - vec3f(slope, 0.0) * heaps * white * (1.0 - smoothstep(500.0, 3000.0, far)));
        c = mix(c, mix(vec3f(0.72, 0.78, 0.87), vec3f(0.87, 0.90, 0.94), smoothstep(-1.4, 1.2, h)), white * 0.75);
        // Single crystals catch the light.
        let glint = step(0.9985, hash(floor(i.p.xy * 6.0))) * near * white;
        shine += glint * 1.5;
    }
    let run = select(128.0, water_way(i.p.xy), flows());
    if (run < 13.0) {
        // Stones and wet earth along the water, with snow only on what is high and far enough from it.
        let big = pebbles(i.p.xy / 3.1);
        let small = pebbles(i.p.xy / 1.25 + 40.0);
        let detail = 1.0 - smoothstep(150.0, 700.0, far);
        let high = max(big.x * step(0.35, big.y), small.x * 0.45);
        let tone = mix(big.y, small.y, step(big.x * step(0.35, big.y), small.x * 0.45));
        let e = 0.12;
        let lean = vec2f(pebbles(i.p.xy / 3.1 + vec2f(e, 0.0)).x - big.x, pebbles(i.p.xy / 3.1 + vec2f(0.0, e)).x - big.x) / e;
        // Brown and grey gravel, wet; small and dark next to the leaves and the snow.
        var bed = mix(vec3f(0.040, 0.031, 0.023), mix(vec3f(0.075, 0.066, 0.056), vec3f(0.145, 0.122, 0.095), tone), mix(0.5, smoothstep(0.1, 0.8, high), detail));
        if (old_firs()) { bed *= vec3f(0.62, 0.78, 0.84); }
        if (rainy()) {
            // Dark round stones, and moss on those that the water doesn't reach.
            bed *= vec3f(0.88, 0.95, 0.92);
            bed = mix(bed, vec3f(0.085, 0.105, 0.022) * (0.5 + 0.9 * noise(i.p.xy * 2.3)), smoothstep(1.0, 6.0, run + 5.0 * high) * smoothstep(0.35, 0.6, noise(i.p.xy / 7.0)) * step(0.3, big.x));
        }
        bed *= 0.65 + 0.7 * noise(i.p.xy / 6.0 + 3.0);
        let bank = 1.0 - smoothstep(select(3.0, 0.5, old_firs()), select(9.0, 3.5, old_firs()), run + (noise(i.p.xy / 3.3) - 0.5) * 9.0 - 4.0 * high * step(0.35, big.y));
        c = mix(c, bed, bank);
        n = normalize(mix(n, normalize(ground_normal(i.p.xy) - vec3f(lean, 0.0) * 0.5 * detail * step(0.35, big.y)), bank));
        if (old_firs()) {
            // Ice along the edge, and caps of snow on the higher stones.
            let ice = smoothstep(-7.0, -2.0, run + (noise(i.p.xy / 5.0 + 2.0) - 0.5) * 12.0) * smoothstep(0.45, 0.6, noise(i.p.xy / 37.0));
            c = mix(c, vec3f(0.42, 0.48, 0.54), 0.75 * ice);
            c = mix(c, vec3f(0.80, 0.85, 0.92), smoothstep(0.55, 0.70, big.x) * step(0.95, big.y));
        }
        // Shallow water that runs between the higher stones, dark below and with the sky on it.
        let deep = smoothstep(0.0, 2.0, -run - 22.0 * max(big.x * step(0.88, big.y) - 0.45, 0.0));
        if (deep > 0.0) {
            let t = g.eye.w;
            let q = i.p.xy / 2.7;
            let push = vec2f(waves(q + vec2f(t * 1.1, t * 0.7)) + 0.6 * waves(q * 2.3 - vec2f(t * 1.7, -t * 1.3)), waves(q.yx + vec2f(-t * 0.9, t * 1.2)) + 0.6 * waves(q.yx * 2.1 + vec2f(t * 1.5, t))) * 0.22 * (1.0 - smoothstep(200.0, 900.0, far));
            let v = normalize(g.eye.xyz - i.p);
            let m = normalize(vec3f(push, 1.0));
            let edge = pow(1.0 - max(dot(m, v), 0.0), 5.0);
            let back = reflect(-v, m);
            // The woods stand between most of the sky and the water, and are brown in it.
            let up_ = sky(normalize(vec3f(back.xy, max(back.z, 0.05))));
            let seen = mix(brightness(up_) * select(vec3f(0.150, 0.125, 0.100), vec3f(0.115, 0.145, 0.085), rainy()), brightness(up_) * vec3f(0.62, 0.62, 0.61), smoothstep(0.10, 0.60, back.z));
            let lit = shade(c * select(vec3f(0.60, 0.46, 0.27), vec3f(0.34, 0.38, 0.34), old_firs() || rainy()), n, i.p, open, 0.0, 0.1, i.clip.xy);
            // White where it hurries over a stone.
            let foam = smoothstep(0.62, 0.80, noise(i.p.xy / 1.3 + vec2f(t * 1.4, t))) * smoothstep(select(0.50, 0.40, old_firs()), select(0.75, 0.62, old_firs()), noise(i.p.xy / 11.0)) * select(0.35, 0.8, old_firs());
            let below = shade(c, n, i.p, open, 0.0, 0.25, i.clip.xy);
            return vec4f(fog(mix(below, mix(lit, seen, 0.06 + 0.75 * edge) + foam * g.sky_color.rgb * 0.45, deep), i.p), 1.0);
        }
        shine = max(shine, 0.25 * bank);
    }
    if (g.weather.y > 0.0 && g.mode.y < 0.5) {
        let wet = g.weather.y;
        c *= mix(1.0, 0.68, wet);
        shine += 0.25 * wet;
        // Water stands in small hollows of level ground.
        let level = smoothstep(0.965, 0.995, ground_normal(i.p.xy).z);
        let q = mat2x2f(0.8, 0.6, -0.6, 0.8) * i.p.xy;
        let hollow = waves(q / 47.0) + waves(q.yx / 19.0 + 5.0) * 0.45 + waves(i.p.xy / 6.0) * 0.12;
        let pool = smoothstep(0.36, 0.41, hollow) * level * smoothstep(0.45, 1.0, wet) * (1.0 - smoothstep(500.0, 1600.0, far));
        var up = vec3f(0.0, 0.0, 1.0);
        if (pool > 0.0 && far < 260.0) { up = normalize(vec3f(ripples(i.p.xy) * (1.0 - far / 260.0), 1.0)); }
        let v = normalize(g.eye.xyz - i.p);
        let m = normalize(mix(n, up, pool));
        let edge = pow(1.0 - max(dot(m, v), 0.0), 5.0);
        let back = reflect(-v, m);
        // Trees stand between most of the sky and the ground.
        let seen = sky(normalize(vec3f(back.xy, max(back.z, 0.05)))) * mix(0.35, 1.0, smoothstep(0.05, 0.6, back.z));
        let lit = shade(c * mix(1.0, 0.45, pool), m, i.p, open, 0.0, shine, i.clip.xy);
        return vec4f(fog(mix(lit, seen, mix(0.10 * wet * edge, 0.06 + 0.85 * edge, pool)), i.p), 1.0);
    }
    return vec4f(fog(shade(c, n, i.p, open, 0.0, shine, i.clip.xy), i.p), 1.0);
}
// Rings around the drops that fall into water: how the surface leans.
fn ripples(p: vec2f) -> vec2f {
    var lean = vec2f(0.0);
    for (var k = 0; k < 3; k++) {
        let q = p / 2.6 + vec2f(f32(k) * 0.37, f32(k) * 0.71);
        let id = floor(q);
        let turn = g.eye.w * 1.6 + hash(id + f32(k) * 13.0) * 7.0;
        let age = fract(turn);
        let s = id + vec2f(floor(turn) % 64.0 * 3.1, f32(k) * 7.0);
        let d = fract(q) - vec2f(0.3) - 0.4 * vec2f(hash(s), hash(s + 5.0));
        let far = length(d);
        let wave = sin((far - age * 0.45) * 42.0) * exp(-pow((far - age * 0.45) * 9.0, 2.0)) * (1.0 - age);
        lean += d / max(far, 0.01) * wave * step(hash(s + 9.0), g.weather.x + 0.15);
    }
    return lean * 0.35;
}

// ---- Grass

struct Blade {
    @builtin(position) clip: vec4f,
    @location(0) p: vec3f,
    @location(1) color: vec3f,
    @location(2) n: vec3f,
    @location(3) up: f32,
};
// Blades along each side of a block. Has to be the same as in render.rs.
const BLOCK: u32 = 16u;
@vertex
fn vs_grass(@builtin(vertex_index) v: u32, @builtin(instance_index) n: u32) -> Blade {
    var o: Blade;
    o.clip = vec4f(0.0, 0.0, -2.0, 1.0);
    let outer = n >= GRASS_SIDE * GRASS_SIDE;
    let i = n % (GRASS_SIDE * GRASS_SIDE);
    let SIDE = GRASS_SIDE;
    let gap = select(1.5, 5.5, outer) * GRASS_GAP;
    // Block after block, so that those out of sight are left out: see `lawn` in render.rs.
    let block = i / (BLOCK * BLOCK);
    let in_block = i % (BLOCK * BLOCK);
    let across = SIDE / BLOCK;
    let id = floor(g.eye.xy / gap) + vec2f(f32(block % across * BLOCK + in_block % BLOCK), f32(block / across * BLOCK + in_block / BLOCK)) - f32(SIDE) * 0.5;
    let r1 = hash(id);
    let r2 = hash(id + 71.3);
    let r3 = hash(id + 193.7);
    let root = (id + vec2f(r1, r2)) * gap;
    if (built(root) || ((flows() || brush()) && water_way(root) < select(3.0, 4.0, rainy()))) { return o; }
    let far = distance(root, g.eye.xy);
    let reach = gap * f32(SIDE) * 0.5;
    let inner = 1.5 * GRASS_GAP * f32(SIDE) * 0.5;
    let fade = 1.0 - smoothstep(reach * 0.55, reach * 0.98, far);
    if (fade <= 0.0 || (outer && far < inner * 0.6) || r3 > fade + 0.15) { return o; }
    // Skip what is behind the camera.
    let z = ground(root);
    let c0 = g.view_proj * vec4f(root, z, 1.0);
    if (c0.w < -8.0 || abs(c0.x) > c0.w * 1.15 + 20.0 || z < g.water.x + 0.8) { return o; }
    let layer = cell_layer(vec2i(root / 256.0));
    // Where the picture of the ground is a little see-through, less grass grows.
    let ground_at = textureSampleLevel(pictures, smp, root / 256.0, layer, 3.0);
    if (r3 > ground_at.a) { return o; }
    if (g.wild.x > 0.5) {
        // Thin and dry between the leaves, and more of it beside the trails.
        let way = trodden_way(root);
        let there = max(smoothstep(0.93, 0.99, ground_at.a) * 0.35, 0.14 * (1.0 - smoothstep(6.0, 22.0, way))) + 0.02;
        if (south()) {
            if (way < -6.0 || r3 > 0.55 * smoothstep(-6.0, 5.0, way)) { return o; }
        } else if (swamp()) {
            if (way < -1.0 || r3 > 0.04 + 0.50 * smoothstep(0.50, 0.72, noise(root / 90.0 + 5.0) * 0.7 + noise(root / 23.0) * 0.3) * smoothstep(-1.0, 6.0, way)) { return o; }
        } else if (brush()) {
            if (way < -1.0 || r3 > (0.10 + 0.75 * smoothstep(0.90, 0.985, ground_at.a)) * smoothstep(-1.0, 6.0, way) * (0.35 + 0.65 * smoothstep(0.32, 0.6, noise(root / 40.0 + 5.0)))) { return o; }
        } else if (rainy()) {
            if (way < 0.0 || r3 > 0.03 + 0.22 * smoothstep(0.52, 0.70, noise(root / 60.0 + 5.0))) { return o; }
        } else if (way < 1.0 || r3 > there) { return o; }
    }
    var ground_c = select(ground_at.rgb, select(vec3f(0.30, 0.22, 0.11), mix(vec3f(0.28, 0.20, 0.09), vec3f(0.15, 0.16, 0.055), step(0.55, r1)), south()), g.wild.x > 0.5);
    if (swamp()) { ground_c = mix(vec3f(0.26, 0.21, 0.09), vec3f(0.12, 0.155, 0.045), step(0.30, r1)); }
    if (rainy()) { ground_c = mix(vec3f(0.075, 0.110, 0.030), vec3f(0.135, 0.165, 0.045), r1); }
    if (brush()) { ground_c = mix(vec3f(0.40, 0.295, 0.150), vec3f(0.24, 0.215, 0.085), step(0.78, r1)); }
    let patch_ = noise(root / 70.0) * 0.65 + noise(root / 17.0) * 0.35;
    var tall = mix(1.0, 4.6, smoothstep(0.32, 0.8, patch_)) * (0.6 + 0.8 * r2);
    if (g.mode.y > 0.5) {
        // Only dry stalks come through the snow, where it is thin.
        if (r3 > select(0.16, 0.05, g.more.x > 0.5) * smoothstep(0.5, 0.75, patch_) + 0.004) { return o; }
        ground_c = select(vec3f(0.20, 0.145, 0.075), vec3f(0.34, 0.27, 0.18), g.more.x > 0.5) * (0.6 + 0.7 * r1);
        tall *= 1.2;
    }
    tall *= min(fade * 1.6, 1.0);
    var tread = vec3f(0.0);
    if (far < 480.0) { tread = trodden(root); }
    tall *= 1.0 - 0.7 * tread.z;
    let a = r3 * 40.0;
    let side = vec2f(cos(a), sin(a));
    let bend = vec2f(-side.y, side.x);
    var wide = select(0.17, 0.5, outer) * GRASS_GAP * (0.7 + 0.6 * r1);
    if (south() || brush()) { wide *= 0.6; }
    // Fine up close, and wide enough to be seen farther away.
    if (g.more.x > 0.5) { wide *= mix(select(0.42, 0.24, g.mode.y > 0.5), 1.0, smoothstep(50.0, 520.0, far)); }
    // Three pieces, the last one pointed.
    var t_of = array<f32, 15>(0.0, 0.0, 0.4, 0.4, 0.0, 0.4, 0.4, 0.4, 0.75, 0.75, 0.4, 0.75, 0.75, 0.75, 1.0);
    var s_of = array<f32, 15>(-1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 0.0);
    let t = t_of[v];
    let s = s_of[v] * wide * (1.0 - t * 0.55);
    let wind = (noise(root / 130.0 + vec2f(g.eye.w * 0.7, g.eye.w * 0.3)) - 0.35) * 0.7;
    let lean = bend * (0.25 + 0.6 * r1) * t * t * tall + vec2f(0.8, 0.5) * wind * t * t * tall + tread.xy * tread.z * t * tall * 1.6;
    o.p = vec3f(root + side * s + lean, z + tall * t * (1.0 - 0.18 * r1) - 0.2);
    o.clip = g.view_proj * vec4f(o.p, 1.0);
    let dry = smoothstep(0.55, 0.95, r2) * 0.5;
    let tint = mix(ground_c * vec3f(1.05, 1.15, 0.85), vec3f(0.42, 0.33, 0.15) * (0.4 + brightness(ground_c) * 2.0), dry);
    o.color = tint * (0.75 + 0.6 * r1);
    o.n = normalize(ground_normal(root) + vec3f(bend * 0.45, 0.0));
    o.up = t;
    return o;
}
@fragment
fn fs_grass(i: Blade) -> @location(0) vec4f {
    var c = i.color * mix(0.55, 1.35, i.up);
    if (g.more.x > 0.5 && g.mode.y > 0.5) { c = mix(vec3f(0.62, 0.66, 0.72), vec3f(brightness(c)) * vec3f(1.12, 0.98, 0.84), smoothstep(0.0, 0.35, i.up)); }
    return vec4f(fog(shade(c, normalize(i.n), i.p, mix(0.4, 1.0, i.up), 0.55, 0.0, i.clip.xy), i.p), 1.0);
}

// ---- Tufts and small shrubs near the ground, in the new version

@vertex
fn vs_tuft(@builtin(vertex_index) v: u32, @builtin(instance_index) n: u32) -> Piece {
    var o: Piece;
    o.kept = 1.0;
    o.clip = vec4f(0.0, 0.0, -2.0, 1.0);
    let id = floor(g.eye.xy / TUFT_GAP) + vec2f(f32(n % TUFTS), f32(n / TUFTS)) - f32(TUFTS) * 0.5;
    let r1 = hash(id + 5.1);
    let r2 = hash(id + 83.7);
    let r3 = hash(id + 211.9);
    let r4 = hash(id + 317.3);
    let root = (id + vec2f(r1, r2)) * TUFT_GAP;
    if (built(root)) { return o; }
    let far = distance(root, g.eye.xy);
    let reach = TUFT_GAP * f32(TUFTS) * 0.5;
    let fade = 1.0 - smoothstep(reach * 0.7, reach * 0.98, far);
    if (fade <= 0.0 || far < 7.0) { return o; }
    let z = ground(root);
    let c0 = g.view_proj * vec4f(root, z, 1.0);
    if (c0.w < -20.0 || abs(c0.x) > c0.w * 1.15 + 40.0) { return o; }
    let bare = textureSampleLevel(pictures, smp, root / 256.0, cell_layer(vec2i(root / 256.0)), 4.0).a;
    // They stand in groups with open ground between.
    let group_ = noise(root / 150.0) * 0.62 + noise(root / 47.0) * 0.38;
    let snowy = g.mode.y > 0.5;
    let grows = select(0.05 + 0.7 * smoothstep(0.35, 0.75, group_), 0.03 + 0.50 * smoothstep(0.42, 0.78, group_), snowy);
    if (r3 > grows * mix(0.12, 1.0, smoothstep(0.3, 0.85, bare)) * select(1.0, 1.35, g.wild.x < -0.5) || trodden_way(root) < 3.0 || water_way(root) < 4.0) { return o; }
    // Brown bushes in thickets below the hardwoods, and evergreen ferns below the firs.
    let thicket = noise(root / 190.0 + 31.0);
    let shrub = r4 < select(select(select(0.05, 0.32, snowy), 0.40, hardwoods()), 0.10, old_firs()) * select(smoothstep(0.36, 0.6, noise(root / 95.0 + 31.0)), smoothstep(0.52, 0.66, thicket), hardwoods());
    let low = r4 > select(select(0.62, 0.45, old_firs()), 0.74, hardwoods());
    let card = select(select(0.0, 2.0, low), 2.0, shrub) + floor(r1 * 1.999);
    let layer = select(g.more.y, g.more.z, shrub) + card;
    let own_ = select(1.0, 0.45 + 0.75 * smoothstep(0.50, 0.72, thicket) * (0.55 + 0.75 * noise(root / 19.0)), hardwoods() && shrub);
    let size = own_ * select((select(8.5, 9.5, low) + 5.0 * r2) * select(1.0, 0.8, snowy), select(13.0, 17.0, snowy) + 11.0 * r2, shrub) * min(fade * 2.0, 1.0) * select(1.0, mix(0.5, 1.05, smoothstep(0.38, 0.7, group_)), snowy);
    var corner = array<vec2f, 6>(vec2f(-1.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0), vec2f(-1.0, 0.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
    let q = corner[v % 6u];
    let a = r2 * 6.283 + f32(v / 6u) * 1.047;
    let side = vec2f(cos(a), sin(a));
    let lean = vec2f(-side.y, side.x) * (f32(v / 6u) - 1.0) * 0.42;
    let wind = sway(vec4f(root, z, size), q.y, r1) * 2.0;
    var tread = vec3f(0.0);
    if (far < 480.0) { tread = trodden(root) * vec3f(1.0, 1.0, select(1.0, 0.35, shrub)); }
    o.p = vec3f(root + (side * q.x * 0.5 + lean * q.y + tread.xy * tread.z * q.y * 0.8) * size + wind, z + (q.y * (1.0 - 0.72 * tread.z) - 0.05) * size);
    // Both ends stand on the ground of a slope.
    o.p.z += clamp(ground(root + side * q.x * 0.5 * size) - z, -0.4 * size, 0.4 * size);
    o.n = normalize(ground_normal(root) + vec3f(side * q.x * 0.3, 0.0));
    // Not up to the edges, where the opposite one would show.
    o.uv = vec4f(q.x * 0.497 + 0.5, 0.997 - q.y * 0.994, 0.0, q.y);
    o.info = vec4f(0.0, 7.0, r3 / max(grows, 0.01), layer);
    o.open = mix(0.5, 1.0, sqrt(q.y));
    o.clip = g.view_proj * vec4f(o.p, 1.0);
    return o;
}

// ---- The thick growth of ferns, bushes, grass and seedlings in woods

@vertex
fn vs_low(@builtin(vertex_index) v: u32, @builtin(instance_index) n: u32) -> Piece {
    var o: Piece;
    o.kept = 1.0;
    o.clip = vec4f(0.0, 0.0, -2.0, 1.0);
    // Two squares around the viewer: the outer one has fewer and larger pieces.
    // And a small one of leaves that lie on the ground.
    let leaf = n >= TUFTS * TUFTS * 2u;
    let outer = n >= TUFTS * TUFTS && !leaf;
    let gap = select(select(LOW_GAP, LOW_GAP * 2.4, outer), 2.1, leaf);
    let i = n % (TUFTS * TUFTS);
    let id = floor(g.eye.xy / gap) + vec2f(f32(i % TUFTS), f32(i / TUFTS)) - f32(TUFTS) * 0.5;
    let r1 = hash(id + 5.1);
    let r2 = hash(id + 83.7);
    let r3 = hash(id + 211.9);
    let r4 = hash(id + 317.3);
    let r5 = hash(id + 433.1);
    let root = (id + vec2f(r1, r2)) * gap;
    if (built(root)) { return o; }
    let far = distance(root, g.eye.xy);
    let reach = gap * f32(TUFTS) * 0.5;
    var fade = 1.0 - smoothstep(reach * 0.72, reach * 0.98, far);
    let inner = LOW_GAP * f32(TUFTS) * 0.5;
    if (outer) { fade *= smoothstep(inner * 0.72, inner * 0.98, far); }
    if (fade <= 0.0 || (far < 9.0 && !leaf) || (leaf && v > 5u)) { return o; }
    let z = ground(root);
    let c0 = g.view_proj * vec4f(root, z, 1.0);
    if (c0.w < -30.0 || abs(c0.x) > c0.w * 1.15 + 60.0) { return o; }
    // Reeds and sedges stand in the water where it is shallow.
    let over = z - g.water.x;
    if (over < select(-6.0, 0.6, leaf)) { return o; }
    if (leaf) {
        // Cones lie here and there; needles are most of it.
        let cone = r5 < 0.10;
        if (r3 > select(0.8, select(0.20, 0.05, trodden_way(root) < 3.0), south())) { return o; }
        if (rainy() && (r3 > select(0.24, 0.42, trodden_way(root) < 2.0) * smoothstep(0.35, 0.65, noise(root / 45.0 + 8.0)) || (g.water.z < 0.5 && water_way(root) < 1.0))) { return o; }
        if (brush() && r3 > select(0.10, 0.03, trodden_way(root) < 1.0) + 0.10 * (1.0 - smoothstep(-4.0, 14.0, water_way(root)))) { return o; }
        let q = vec2f(f32(v == 1u || v == 2u || v == 4u), f32(v == 2u || v == 4u || v == 5u)) - 0.5;
        let a = r4 * 6.283;
        let s = (5.4 + 2.2 * r5) * fade;
        let flat_ = vec2f(q.x * cos(a) - q.y * sin(a), q.x * sin(a) + q.y * cos(a)) * s;
        // They lie one on the other, with a side up.
        let tip = (vec2f(r1, r2) - 0.5) * 0.36;
        o.p = vec3f(root + flat_, 0.0);
        o.p.z = ground(o.p.xy) + 0.10 + 0.10 * r5 + abs(dot(flat_, tip)) + dot(flat_, tip) * 0.6 + abs(tip.x) * 0.4;
        o.n = normalize(ground_normal(root) + vec3f(-tip * 1.6, 0.0));
        o.uv = vec4f(q + 0.5, 0.0, 0.5);
        o.info = vec4f(0.0, 7.0, r5, g.wild.w + select(floor(r3 * 4.99), select(1.0, 0.0, cone) + 2.0 * step(0.5, r4), south()));
        o.open = 0.9;
        o.clip = g.view_proj * vec4f(o.p, 1.0);
        o.near = o.p - g.eye.xyz;
        return o;
    }
    let way = trodden_way(root);
    if (way < 1.2 && !(south() && way > -9.0 && r3 < 0.10)) { return o; }
    let bare = textureSampleLevel(pictures, smp, root / 36.0, cell_layer(vec2i(root / 256.0)), 5.0).a;
    let beside = (1.0 - smoothstep(9.0, 24.0, way)) * select(1.0, 0.6, south());
    let field = smoothstep(0.93, 0.98, bare);
    let ferns = noise(root / 120.0 + 3.0) * 0.7 + noise(root / 35.0) * 0.3;
    let bushes = noise(root / 100.0 + 31.0) * 0.7 + noise(root / 31.0 + 9.0) * 0.3;
    // Grass, ferns, bushes, seedlings, and some of each.
    var kind = 0u;
    var grows = 0.0;
    if (r4 < max(beside * 0.75, field * 0.88)) {
        grows = 0.9;
    } else if (ferns > 0.50) {
        kind = 1u;
        grows = smoothstep(0.42, 0.56, ferns) * mix(0.97, 0.35, field);
    } else if (bushes > 0.48) {
        kind = 2u;
        grows = smoothstep(0.42, 0.56, bushes) * mix(0.92, 0.35, field);
    } else {
        kind = select(select(select(4u, 3u, r4 > 0.88), 0u, r4 < 0.35), 1u, r4 > 0.62 && r4 < 0.88);
        grows = mix(0.72, 0.4, field);
    }
    if (south()) {
        // Between the wiregrass, the palmetto and the gallberry the needles show.
        // Most is wiregrass, green or like straw, with a few high stalks.
        if (kind == 1u && ferns < 0.60) { kind = 0u; }
        if (kind == 2u && bushes < 0.54) { kind = 0u; }
        if (kind > 2u) { kind = select(select(0u, 3u, r4 > 0.60), 2u, r4 > 0.70); }
        grows *= mix(select(0.80, 0.70, kind == 0u || kind > 2u), 0.95, field);
    }
    if (swamp()) {
        // Palmettos and young bays on the ridges, ferns and sedges below them, and reeds at the shore.
        let shore = 1.0 - smoothstep(1.0, 9.0, over);
        let clumps = noise(root / 75.0 + 13.0) * 0.65 + noise(root / 24.0 + 2.0) * 0.35;
        kind = select(select(4u, 2u, bushes > 0.52), 1u, ferns > 0.52 && over > 5.0 && r4 > 0.55);
        grows = 0.46 * smoothstep(0.42, 0.62, max(max(ferns, bushes), clumps));
        if (r4 < 0.30) { kind = 0u; }
        if (r4 < shore) {
            kind = select(0u, 3u, noise(root / 60.0 + 21.0) > 0.56);
            grows = 0.80 * smoothstep(0.42, 0.60, clumps) * smoothstep(-6.0, -1.0, over);
        }
    }
    if (brush()) {
        // Bunches of golden grass, high and low, with bare ground between them; thorns, dry weeds, pads and yucca.
        let clumps = noise(root / 85.0 + 13.0) * 0.6 + noise(root / 26.0 + 2.0) * 0.4;
        kind = select(1u, 0u, r4 < 0.35 + 0.45 * field);
        grows = mix(0.26, 0.92, max(field, smoothstep(0.44, 0.62, clumps)));
        if (r4 > 0.86) { kind = 2u; }
        if (r4 > 0.955) { kind = select(3u, 4u, r5 > 0.62); }
        let dry = water_way(root);
        grows *= smoothstep(2.0, 14.0, dry) + 0.05;
    }
    if (rainy()) {
        // Sword ferns nearly everywhere, sorrel and small ferns below them, and salal and huckleberry in thickets.
        kind = select(1u, 0u, r4 < mix(0.30, 0.62, field));
        if (bushes > 0.55 && r4 > 0.55) { kind = 2u; }
        if (r4 > 0.93) { kind = select(3u, 4u, r5 > 0.25); }
        grows = mix(0.55, 0.96, smoothstep(0.36, 0.54, max(ferns, bushes)));
        if (g.water.z < 0.5) { grows *= smoothstep(1.0, 6.0, water_way(root)); } else { grows *= smoothstep(1.5, 6.0, over); }
    }
    if (r3 > grows * smoothstep(0.1, 0.7, select(bare, 1.0, over < 1.0))) { return o; }
    // Something else grows between them everywhere.
    let other = hash(id + 557.7);
    if (other < 0.34 && kind != 0u && !swamp() && !brush() && !rainy() && !(south() && other > 0.24)) { kind = select(select(select(4u, 0u, other < 0.24), 2u, other < 0.15), 1u, other < 0.08); }
    var cards = array<f32, 5>(0.0, 2.0, 4.0, 6.0, 7.0);
    var two = array<f32, 5>(2.0, 2.0, 2.0, 1.0, 1.0);
    // Never higher than the belly of a deer, which has to show.
    var feet = array<f32, 5>(1.6, 2.1, 1.9, 2.0, 1.8);
    // Palmetto and tall stalks are somewhat higher than ferns and seedlings.
    if (south()) { feet = array<f32, 5>(2.2, 2.7, 1.9, 2.6, 2.1); }
    if (swamp()) { feet = array<f32, 5>(1.9, 2.8, 2.4, 3.8, 1.6); }
    if (brush()) { feet = array<f32, 5>(2.5, 1.35, 2.3, 1.7, 1.9); }
    if (rainy()) { feet = array<f32, 5>(1.35, 2.7, 2.3, 2.9, 1.2); }
    let card = cards[kind] + floor(r5 * two[kind] * 0.999);
    let layer = select(g.more.y + card, g.more.z + card - 4.0, card > 3.5);
    var size = feet[kind] * 3.9 * (0.72 + 0.5 * r2) * min(fade * 2.0, 1.0) * select(1.0, 1.3, outer);
    // Lower beside the trail.
    size *= mix(0.55, 1.0, smoothstep(1.0, 15.0, way));
    var corner = array<vec2f, 6>(vec2f(-1.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0), vec2f(-1.0, 0.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
    let q = corner[v % 6u];
    let a = r2 * 6.283 + f32(v / 6u) * 1.047;
    let side = vec2f(cos(a), sin(a)) * select(1.0, -1.0, r1 > 0.5);
    // Ferns lie back, and show their fronds from above.
    let back = select(0.42, select(1.15, 0.60, south() || swamp() || brush()), kind == 1u);
    let lean = vec2f(-side.y, side.x) * (f32(v / 6u) - 1.0) * back;
    let wind = sway(vec4f(root, z, size), q.y, r1) * 2.0;
    var tread = vec3f(0.0);
    if (far < 480.0) { tread = trodden(root) * vec3f(1.0, 1.0, 0.6); }
    o.p = vec3f(root + (side * q.x * 0.5 + lean * q.y + tread.xy * tread.z * q.y * 0.8) * size + wind, z + (q.y * (1.0 - 0.72 * tread.z) * select(1.0, select(0.72, 0.88, south() || swamp() || brush()), kind == 1u) - 0.05) * size);
    o.p.z += clamp(ground(root + side * q.x * 0.5 * size) - z, -0.4 * size, 0.4 * size);
    o.n = normalize(ground_normal(root) + vec3f(side * q.x * 0.35 + lean * 0.4, 0.0));
    o.uv = vec4f(q.x * 0.497 + 0.5, 0.997 - q.y * 0.994, 0.0, q.y);
    o.info = vec4f(0.0, 7.0, r5, layer);
    o.open = mix(0.30, 1.0, pow(q.y, 0.7));
    o.clip = g.view_proj * vec4f(o.p, 1.0);
    o.near = o.p - g.eye.xyz;
    return o;
}

// ---- Falling snow

struct Flake {
    @builtin(position) clip: vec4f,
    @location(0) q: vec2f,
    @location(1) a: f32,
};
@vertex
fn vs_flake(@builtin(vertex_index) v: u32, @builtin(instance_index) n: u32) -> Flake {
    var corner = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
    let k = vec2f(f32(n % 97u), f32(n / 97u));
    let r = vec3f(hash(k), hash(k + 41.0), hash(k + 97.0));
    // Most are close by, where they can be seen.
    let side = select(420.0, 130.0, n % 3u == 0u);
    let t = g.eye.w;
    let fall = vec3f(1.5 * r.y, 2.0 * r.x - 1.0, -6.0 - 5.0 * r.y) * t + vec3f(g.weather.zw, 0.0) + vec3f(sin(t * 0.9 + r.x * 40.0), cos(t * 0.7 + r.y * 40.0), 0.0) * 1.6;
    let p = g.eye.xyz + (fract((r * side + fall - g.eye.xyz) / side) - 0.5) * side;
    var o: Flake;
    if (covered(p)) {
        o.clip = vec4f(0.0, 0.0, -1.0, 1.0);
        return o;
    }
    let c = g.view_proj * vec4f(p, 1.0);
    let size = 0.13 + 0.17 * r.x;
    let aspect = length(vec3f(g.view_proj[0].x, g.view_proj[1].x, g.view_proj[2].x)) / length(vec3f(g.view_proj[0].y, g.view_proj[1].y, g.view_proj[2].y));
    let tall = length(vec3f(g.view_proj[0].y, g.view_proj[1].y, g.view_proj[2].y));
    // Never smaller than about a pixel, but fainter instead.
    let least = c.w * 0.0011;
    let wide = max(size * tall, least);
    o.q = corner[v];
    o.clip = c + vec4f(o.q * vec2f(aspect, 1.0) * wide, 0.0, 0.0);
    let far = distance(p, g.eye.xyz) / (side * 0.5);
    o.a = 0.85 * min(size * tall / least, 1.0) * smoothstep(3.0, 12.0, c.w) * (1.0 - smoothstep(0.7, 1.0, far));
    return o;
}
@fragment
fn fs_flake(i: Flake) -> @location(0) vec4f {
    let a = i.a * (1.0 - smoothstep(0.25, 1.0, length(i.q)));
    return vec4f((g.horizon.rgb * 0.8 + g.sky_color.rgb * 0.45), a);
}

// ---- Rain: streaks as long as a drop falls while a camera would look, and splashes on the ground

@vertex
fn vs_rain(@builtin(vertex_index) v: u32, @builtin(instance_index) n: u32) -> Flake {
    var corner = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
    var o: Flake;
    o.q = corner[v];
    let k = vec2f(f32(n % 97u), f32(n / 97u));
    let r = vec3f(hash(k), hash(k + 41.0), hash(k + 97.0));
    let aspect = length(vec3f(g.view_proj[0].x, g.view_proj[1].x, g.view_proj[2].x)) / length(vec3f(g.view_proj[0].y, g.view_proj[1].y, g.view_proj[2].y));
    let tall = length(vec3f(g.view_proj[0].y, g.view_proj[1].y, g.view_proj[2].y));
    if (n >= DROPS) {
        // One after another, each somewhere else.
        let turn = g.eye.w * (5.0 + 2.0 * r.z) + r.x * 9.0;
        let age = fract(turn);
        let s = vec2f(floor(turn) % 512.0, r.y * 311.0);
        let side = 150.0;
        let at = g.eye.xy + (fract((vec2f(hash(s), hash(s + 17.0)) * side - g.eye.xy) / side) - 0.5) * side;
        // A soft spray that jumps up and spreads.
        let c = g.view_proj * vec4f(at, max(ground(at), g.water.x) + 0.1, 1.0);
        if (covered(vec3f(at, ground(at) + 0.1))) {
            o.clip = vec4f(0.0, 0.0, -1.0, 1.0);
            return o;
        }
        let size = vec2f(0.12 + 0.28 * age, 0.18 + 0.20 * sin(age * 3.1416)) * (0.6 + 0.8 * r.x) * tall;
        o.clip = c + vec4f(o.q.x * size.x * aspect, (o.q.y + 0.8) * size.y, 0.0, 0.0);
        o.a = -0.42 * (1.0 - age) * smoothstep(6.0, 14.0, c.w) * (1.0 - smoothstep(0.35, 0.5, distance(at, g.eye.xy) / side));
        return o;
    }
    let side = select(420.0, 130.0, n % 3u == 0u);
    let speed = 190.0 + 50.0 * hash(k + 7.0);
    let p = g.eye.xyz + (fract((r * side + vec3f(g.wind.xy, -speed * g.eye.w) - g.eye.xyz) / side) - 0.5) * side;
    let half_ = vec3f(g.wind.zw, -speed) * 0.013;
    let a = g.view_proj * vec4f(p - half_, 1.0);
    let b = g.view_proj * vec4f(p + half_, 1.0);
    if (min(a.w, b.w) < 4.0 || covered(p)) {
        o.clip = vec4f(0.0, 0.0, -1.0, 1.0);
        return o;
    }
    let c = select(a, b, o.q.y > 0.0);
    // Across the streak as it is on the screen.
    let along = normalize((b.xy / b.w - a.xy / a.w) / vec2f(aspect, 1.0) + vec2f(0.0, 1e-6));
    let least = c.w * 0.0018;
    let wide = max(0.030 * tall, least);
    o.clip = c + vec4f(vec2f(along.y, -along.x) * vec2f(aspect, 1.0) * o.q.x * wide, 0.0, 0.0);
    let far = distance(p, g.eye.xyz) / (side * 0.5);
    o.a = 0.46 * max(min(0.030 * tall / least, 1.0), 0.55) * smoothstep(5.0, 16.0, c.w) * (1.0 - smoothstep(0.7, 1.0, far));
    return o;
}
@fragment
fn fs_rain(i: Flake) -> @location(0) vec4f { return drop_(i); }
fn drop_(i: Flake) -> vec4f {
    let light = g.horizon.rgb * 0.75 + g.sky_color.rgb * 0.5;
    if (i.a < 0.0) {
        return vec4f(light, -i.a * (1.0 - smoothstep(0.0, 1.0, length(i.q))));
    }
    return vec4f(light, i.a * max(1.0 - i.q.x * i.q.x, 0.0) * (1.0 - smoothstep(0.5, 1.0, abs(i.q.y))));
}

// The same over still water, which is drawn after everything else.
@fragment
fn fs_wet_rain(i: Flake) -> @location(0) vec4f {
    if (1.0 / i.clip.w > textureLoad(far_map, vec2i(i.clip.xy), 0).x) { discard; }
    return drop_(i);
}

// ---- Plants and objects

struct Thing {
    @location(0) pos: vec4f,
    @location(1) normal: vec4f,
    @location(2) uv: vec4f,
    @location(3) at: vec4f,
    @location(4) more: vec4f, // angle, seed, layer, mirrored
};
struct Piece {
    @builtin(position) clip: vec4f,
    @location(0) p: vec3f,
    @location(1) n: vec3f,
    @location(2) uv: vec4f,
    @location(3) @interpolate(flat) info: vec4f, // layer, material, seed, layer of the leaves
    @location(4) open: f32,
    @location(5) @interpolate(flat) kept: f32, // how much of a leaf is left, that goes with distance
    // Where it is from the eye. Close to it, the world's own numbers are too coarse for a pixel.
    @location(6) near: vec3f,
};
fn sway(at: vec4f, up: f32, seed: f32) -> vec2f {
    let t = g.eye.w;
    let gust = noise(at.xy / 900.0 + vec2f(t * 0.25, 0.0));
    return vec2f(sin(t * 1.1 + seed * 20.0), cos(t * 0.8 + seed * 31.0)) * gust * up * up * at.w * 0.012;
}
@vertex
fn vs_thing(i: Thing) -> Piece { return placed(i); }
// A wheel around its own middle, whose tire is flat on the ground by so much. See truck.rs.
const TIRE: f32 = 5.184;
const RIM: f32 = 2.95;
fn flat_tire(p: vec3f, lost: f32) -> vec3f {
    let r = length(p.xz);
    var q = p;
    if (p.z < 0.0 && r > RIM) {
        // Below the rim there is less room between it and the ground, and the sides bulge out.
        let room = min(TIRE, (TIRE - 1.9 * lost) * r / -p.z);
        let part = (r - RIM) / (TIRE - RIM);
        let much = (TIRE - room) / (TIRE - RIM);
        let to = RIM + (room - RIM) * part;
        q = vec3f(p.x * to / r, p.y + sign(p.y) * much * 1.5 * sin(3.1416 * clamp(part, 0.0, 1.0)) * step(0.3, abs(p.y)), p.z * to / r);
        q.x += sign(p.x) * much * 0.25 * part;
    }
    return q - vec3f(0.0, 0.0, 1.9 * lost);
}
fn placed(i: Thing) -> Piece {
    var o: Piece;
    var c = cos(i.more.x);
    var s = sin(i.more.x);
    var p = i.pos.xyz * i.at.w;
    var n = i.normal.xyz;
    if (i.more.w > 1.5) {
        c = g.mill.x;
        s = g.mill.y;
        if (i.more.w > 2.5) {
            let w = mat2x2f(cos(g.mill.z), sin(g.mill.z), -sin(g.mill.z), cos(g.mill.z));
            let q = w * p.xz;
            let m = w * n.xz;
            p = vec3f(q.x, p.y, q.y);
            n = vec3f(m.x, n.y, m.y);
        }
    }
    let turn = mat2x2f(c, s, -s, c);
    if (i.more.w < -1.5) {
        let lost = g.tires[u32(-i.more.w - 1.5)];
        if (lost > 0.0) { p = flat_tire(p, lost); }
    } else if (i.more.w < -0.5) {
        let d = i.at.xy + turn * p.xy - g.truck.xy;
        p.z -= g.sag.x + g.sag.y * dot(d, g.truck.zw) + g.sag.z * dot(d, vec2f(-g.truck.w, g.truck.z));
    }
    if (i.normal.w != 3.0 && i.normal.w < 999.0) {
        let flutter = select(0.0, 0.0035, i.normal.w > 9.5 || i.normal.w == 6.0) * i.at.w;
        p += vec3f(sway(i.at, i.pos.z, i.more.y), 0.0) + flutter * sin(g.eye.w * 3.0 + i.pos.xyz * 50.0 + i.more.y * 9.0) * 0.6;
    }
    o.n = vec3f(turn * n.xy, n.z);
    o.uv = i.uv;
    // The fraction says when a leaf goes: 0 stays, and those just below 1 go first.
    let kind = floor(i.normal.w);
    let last = fract(i.normal.w);
    let away = distance(i.at.xy, g.eye.xy) / max(g.sun_color.w, 1.0);
    o.kept = select(1.0 - smoothstep(0.0, 0.06, away - 0.40 + 0.14 * last), 1.0, last < 0.001 || g.mode.x > 0.5 || g.mode.z > 0.5);
    if (o.kept <= 0.0) { p = vec3f(0.0); }
    o.info = vec4f(i.more.z, min(kind, 9.0), i.more.y, kind - 10.0);
    if (kind > 999.0) { o.info = vec4f(i.more.z, 3.0, i.more.y, kind - 1000.0); } else if (kind > 399.0) { o.info = vec4f(i.more.z, 8.0, i.more.y, kind - 400.0); }
    o.p = vec3f(turn * p.xy, p.z) + i.at.xyz;
    o.near = vec3f(turn * p.xy, p.z) + (i.at.xyz - g.eye.xyz);
    if ((i.normal.w == 0.0 && i.uv.w > 3.5) || i.uv.z < -8.5) {
        // What lies on the ground follows it.
        let up = ground(o.p.xy) - ground(i.at.xy);
        o.p.z += up;
        o.near.z += up;
    }
    o.open = i.pos.w;
    // The world's own numbers are so large that surfaces close behind each other would flicker.
    o.clip = g.view_near * vec4f(o.near, 1.0);
    return o;
}

struct Flat {
    @location(0) at: vec4f,
    @location(1) more: vec4f,
};
// The whole picture, turned to the viewer or the sun: for plants far away.
@vertex
fn vs_flat(@builtin(vertex_index) v: u32, i: Flat) -> Piece {
    var corner = array<vec2f, 6>(vec2f(-1.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0), vec2f(-1.0, 0.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
    let q = corner[v];
    var toward = normalize(g.eye.xy - i.at.xy);
    if (g.mode.z > 0.5) { toward = normalize(g.sun.xy); }
    let right = vec2f(-toward.y, toward.x);
    var o: Piece;
    o.p = i.at.xyz + vec3f(right * q.x * 0.5, q.y) * i.at.w + vec3f(sway(i.at, q.y, i.more.y), 0.0);
    // As round as a real crown.
    o.n = vec3f(right * q.x * 0.9 + toward * 0.75, q.y * 1.1 - 0.35);
    o.uv = vec4f(q.x * mix(0.5, -0.5, i.more.w) + 0.5, 1.0 - q.y, 0.0, 0.0);
    o.info = vec4f(i.more.z, 4.0, i.more.y, 0.0);
    o.open = 0.55 + 0.4 * q.y;
    o.kept = 1.0;
    o.clip = g.view_proj * vec4f(o.p, 1.0);
    return o;
}

// Materials: 0 wood, 3 objects, 4 a flat picture, 9 a spray of leaves; in the new version also
// 6 snow on the twigs of a tree close by, 7 tufts and 8 boughs.

// Whether another way to draw the same bough takes this pixel. `uv.w` is 1 for whole boughs of a
// tree that has twigs close by, and 2 for those twigs.
fn faded(i: Piece) -> bool {
    if ((i.info.y != 8.0 && i.info.y != 6.0) || i.uv.w < 0.5) { return false; }
    let away = smoothstep(g.sun.w * 0.75, g.sun.w, distance(i.p.xy, g.eye.xy));
    // Bough by bough, which one sees less than a change of single pixels.
    let own = noise(i.p.xy * 0.22 + i.p.z * vec2f(0.31, -0.27));
    let far = smoothstep(0.15, 0.85, own) < away || g.sun.w == 0.0;
    return far == (i.uv.w > 1.5);
}
// Whether a plant is drawn as its picture at a place of the screen, and not with depth.
fn flattened(i: Piece) -> bool {
    let away = distance(i.p.xy, g.eye.xy) / max(g.sun_color.w, 1.0);
    return g.mode.x < 0.5 && hash(floor(i.clip.xy)) * 0.98 + 0.01 < smoothstep(0.86, 0.98, away);
}
fn bough(i: Piece, flat_n: vec3f, v: vec3f, across: vec2f, down: vec2f) -> vec4f {
    var layer = i.info.w;
    // Snow lies on their upper side.
    let up = flat_n * sign(flat_n.z + 0.0001);
    if (g.mode.y > 0.5 && (dot(up, v) > -0.45 || up.z < 0.25) && (i.uv.w < 1.5 || up.z > 0.3)) { layer += i.uv.z; }
    return textureSampleGrad(pictures, smp, i.uv.xy, i32(layer + 0.5), across * 0.7, down * 0.7);
}
fn spray(i: Piece, across: vec2f, down: vec2f) -> vec4f {
    let at = vec2f(i.uv.z, -i.uv.w) * 0.5 + 0.5;
    return textureSampleGrad(pictures, smp, at, i32(i.info.w + 0.5), across * vec2f(0.5, -0.5), down * vec2f(0.5, -0.5));
}
struct Covered {
    @location(0) color: vec4f,
    @builtin(sample_mask) mask: u32,
};
// How many of the four samples of a pixel something half see-through covers. Leaving it to the graphics
// card draws a grid of dots. Which ones they are differs from plant to plant, so that two in a row
// cover more than one.
fn covering(a: f32, own: f32) -> u32 {
    if (CUT > 0.1) { return 0xffffffffu; }
    let few = (1u << u32(clamp(a, 0.0, 1.0) * 4.0 + 0.5)) - 1u;
    let turn = u32(fract(own * 97.0) * 3.99);
    return ((few << turn) | (few >> (4u - turn))) & 15u;
}
/// Whether it is glass, which one can see through.
fn pane(info: vec4f) -> bool { return info.y == 3.0 && g.more.x > 0.5 && abs(info.z - 0.22) < 0.01; }
@fragment
fn fs_thing(i: Piece, @builtin(front_facing) front: bool) -> Covered { return thing(i, front, vec4f(0.0)); }

// ---- What shots leave behind: see holes.rs

struct Hole {
    @builtin(position) clip: vec4f,
    @location(0) p: vec3f,
    @location(1) n: vec3f,
    @location(2) uv: vec4f,
    @location(3) @interpolate(flat) info: vec4f,
    @location(4) open: f32,
    @location(5) @interpolate(flat) kept: f32,
    @location(6) near: vec3f,
    @location(7) mark: vec4f, // where it is around the hole, what it is made of, and its own number
};
@vertex
fn vs_hole(i: Thing, @location(5) mark: vec4f) -> Hole {
    let o = placed(i);
    return Hole(o.clip, o.p, o.n, o.uv, o.info, o.open, o.kept, o.near, mark);
}
@fragment
fn fs_hole(i: Hole, @builtin(front_facing) front: bool) -> Covered {
    return thing(Piece(i.clip, i.p, i.n, i.uv, i.info, i.open, i.kept, i.near), front, i.mark);
}
struct Struck {
    color: vec3f,
    much: f32,   // how much of that color there is
    covers: f32, // how much of the surface is drawn again
    high: f32,   // how far it stands out
    deep: f32,   // how dark it is in there
    gloss: f32,
};
fn struck(mark: vec4f) -> Struck {
    let q = mark.xy;
    let own = mark.w * 61.0;
    let r = length(q);
    let around = q / max(r, 0.001);
    let ragged = noise(around * 2.3 + own) - 0.5;
    let torn = noise(around * 6.0 + own + 40.0) - 0.5;
    var o = Struck(vec3f(0.0), 0.0, 1.0 - smoothstep(0.9, 0.98, r), 0.0, 0.0, 0.0);
    let kind = i32(mark.z + 0.5);
    if (kind == 1) {
        // Sheet metal: a dent, the paint off around the hole, and its edge bent in.
        let bare = 0.36 + 0.16 * ragged + 0.10 * torn;
        o.color = vec3f(0.36, 0.37, 0.38) * (0.75 + 0.5 * noise(around * 9.0 + r * 3.0 + own));
        o.much = 1.0 - smoothstep(bare - 0.03, bare + 0.03, r);
        o.gloss = 0.78 * o.much;
        o.high = -0.9 * pow(1.0 - smoothstep(0.10, 0.85, r), 2.0);
        o.deep = 1.0 - smoothstep(0.165, 0.20, r + 0.03 * torn);
        // Some rust has begun at the edge of the paint.
        o.color = mix(o.color, vec3f(0.16, 0.075, 0.03), 0.5 * smoothstep(bare - 0.10, bare, r));
    } else if (kind == 2 || kind == 3) {
        // Splinters along the grain; bark breaks off around it.
        let fibre = noise(vec2f(q.x * 15.0 + own, q.y * 1.7)) - 0.5;
        let long = select(vec2f(1.65, 0.80), vec2f(1.35, 0.95), kind == 3);
        let d = length(q * long) + 0.42 * fibre + 0.20 * ragged;
        o.color = mix(vec3f(0.25, 0.16, 0.08), vec3f(0.42, 0.29, 0.165), noise(vec2f(q.x * 22.0, q.y * 2.0) + own)) * select(1.0, 0.85, kind == 3);
        o.much = (1.0 - smoothstep(0.44, 0.54, d)) * 0.92;
        o.high = -0.5 * (1.0 - smoothstep(0.30, 0.62, d)) + 0.35 * fibre * o.much;
        o.deep = max(1.0 - smoothstep(0.15, 0.21, r * (1.0 + 0.5 * torn)), 0.55 * smoothstep(0.17, 0.26, fibre) * o.much);
        o.covers *= 1.0 - smoothstep(0.62, 0.72, d);
    } else if (kind == 4) {
        // A bowl of clean stone, and its dust around.
        let bowl = 0.42 + 0.30 * ragged + 0.10 * torn;
        o.color = vec3f(0.50, 0.49, 0.46) * (0.78 + 0.4 * noise(q * 9.0 + own));
        let inside = 1.0 - smoothstep(bowl - 0.05, bowl + 0.03, r);
        o.much = max(inside * 0.9, 0.42 * (1.0 - smoothstep(0.2, 0.95, r)));
        o.high = -1.1 * inside * (1.0 - r / bowl) + 0.2 * noise(q * 7.0 + own) * inside;
        o.deep = 0.45 * (1.0 - smoothstep(0.05, 0.16, r));
    } else if (kind == 5) {
        // A small hole, and cracks in all directions with some around it.
        let turn = atan2(q.y, q.x) / 6.2832 + 0.5;
        let part = turn * 13.0;
        let which = floor(part);
        let bend = (noise(vec2f(r * 5.0, which + own)) - 0.5) * 0.35;
        let line = abs(fract(part) - 0.5 + bend - (hash(vec2f(which, own)) - 0.5) * 0.5) * r * 0.48;
        let long = 0.35 + 0.62 * hash(vec2f(which + 7.0, own));
        let ring = min(abs(r - 0.24 - 0.05 * hash(vec2f(which, own + 3.0))), abs(r - 0.47 - 0.08 * hash(vec2f(which, own + 5.0))) + 0.03 * step(0.5, hash(vec2f(which, own + 9.0))));
        let thin = max(fwidth(r) * 0.7, 0.006);
        let crack = max((1.0 - smoothstep(thin * 0.5, thin * 1.6, line)) * (1.0 - smoothstep(long - 0.05, long, r)), 0.7 * (1.0 - smoothstep(thin * 0.4, thin * 1.4, ring)));
        let frost = 1.0 - smoothstep(0.10, 0.17 + 0.05 * torn, r);
        o.color = vec3f(0.62, 0.68, 0.70);
        o.much = 1.0;
        o.covers = max(crack * 0.85, frost);
        o.deep = 1.0 - smoothstep(0.075, 0.095, r);
        o.high = crack;
    } else {
        // Cloth, sand and rubber close again around it.
        let dark = select(0.22, 0.17, kind == 7);
        o.much = 0.55 * (1.0 - smoothstep(dark, dark + 0.35 + 0.2 * ragged, r));
        o.color = vec3f(0.03, 0.028, 0.025);
        o.high = -0.7 * (1.0 - smoothstep(0.15, 0.7, r));
        o.deep = 1.0 - smoothstep(dark * 0.8, dark, r * (1.0 + 0.5 * torn));
    }
    return o;
}
// Where on the picture of its bark a place of a tree looks. The picture is small, so every patch of a
// foot or two shows another part of it, some of them the other way around, and no two trees are alike.
struct Bark {
    here: vec4f, // sides and shift of the patch, and of the one that it goes over into
    next: vec4f,
    share: f32,
    look: f32, // how bright the picture is there
};
fn bark_patch(k: f32, seed: f32) -> vec4f {
    let r = vec3f(hash(vec2f(k, seed * 91.0)), hash(vec2f(k + 37.0, seed * 57.0)), hash(vec2f(k + 71.0, seed * 23.0)));
    return vec4f(select(-1.0, 1.0, r.x > 0.5), 1.0, r.y, r.z);
}
fn bark_parts(p: vec3f, seed: f32) -> Bark {
    let q = vec3f(p.xy * 0.095, p.z * 0.045) + seed * vec3f(53.0, 31.0, 19.0);
    let k = (noise3(q) * 0.8 + noise(q.xy * 2.3 + q.zz * vec2f(1.7, -1.3)) * 0.2) * 7.0;
    return Bark(bark_patch(floor(k), seed), bark_patch(floor(k) + 1.0, seed), fract(k), 0.0);
}
// How far the pieces of a broken window reach in from its edge at a place: straight edges and points.
fn jagged(p: vec3f, size: f32) -> f32 {
    let d = p.xy - g.truck.xy;
    return pieces(vec3f(dot(d, g.truck.zw), dot(d, vec2f(-g.truck.w, g.truck.z)), p.z), size);
}
fn pieces(p: vec3f, size: f32) -> f32 {
    let q = p / size;
    let a = abs(fract(dot(q, vec3f(0.41, 0.33, 0.29))) * 2.0 - 1.0);
    let b = abs(fract(dot(q, vec3f(0.24, -0.27, -0.53))) * 2.0 - 1.0);
    let c = abs(fract(dot(q, vec3f(0.11, 0.09, 0.13))) * 2.0 - 1.0);
    return size * (0.06 + 1.9 * min(a, b) * (0.35 + c));
}
fn thing(i: Piece, front: bool, mark: vec4f) -> Covered {
    let bark = i.info.y == 0.0 && i.uv.w > 2.5;
    let layer = i32(select(i.info.x, i.uv.z, bark) + 0.5);
    let leaves = i.info.y == 9.0;
    let gone = faded(i);
    let uv_across = dpdx(i.uv.xy);
    let uv_down = dpdy(i.uv.xy);
    let step_across = dpdx(i.near);
    let step_down = dpdy(i.near);
    let across_ = dpdx(i.uv.zw);
    let down_ = dpdy(i.uv.zw);
    let toward = normalize(g.eye.xyz - i.p);
    let flat_n = normalize(cross(dpdx(i.p), dpdy(i.p)));
    let card = i.info.y == 8.0 || i.info.y == 7.0;
    // Pictures cost the most here, so only the one that shows is read.
    var t: vec4f;
    var leaf = vec4f(0.0);
    var parts = Bark(vec4f(1.0, 1.0, 0.0, 0.0), vec4f(0.0), 0.0, 0.0);
    if (card) {
        t = bough(i, flat_n, toward, uv_across, uv_down);
    } else if (bark && i.uv.w < 4.5 && g.mode.x < 0.5) {
        parts = bark_parts(i.p, i.info.z);
        t = textureSampleGrad(pictures, smp, i.uv.xy * parts.here.xy + parts.here.zw, layer, uv_across, uv_down);
        // Only where two patches meet are both of them read. The higher parts of one reach into the cracks of the next.
        parts.share = clamp((parts.share - 0.66) / 0.34, 0.0, 1.0);

        parts.look = brightness(t.rgb);
        if (distance(i.p, g.eye.xyz) > 700.0) { parts.share = 0.0; }
        if (parts.share > 0.0) {
            let u = textureSampleGrad(pictures, smp, i.uv.xy * parts.next.xy + parts.next.zw, layer, uv_across, uv_down);
            parts.share = smoothstep(0.20, 0.80, parts.share + 0.9 * (brightness(u.rgb) - brightness(t.rgb)) * (1.0 - abs(2.0 * parts.share - 1.0)));
            t = mix(t, u, parts.share);
            if (parts.share > 0.5) { parts.look = brightness(u.rgb); }
        }
    } else if (!leaves) {
        t = textureSampleGrad(pictures, smp, i.uv.xy, layer, uv_across, uv_down);
    } else {
        leaf = spray(i, across_, down_);
        // The game's picture gives the color of this part of the tree.
        t = textureSampleLevel(pictures, smp, i.uv.xy, layer, 2.5);
        t = vec4f(t.rgb * (0.25 + 2.3 * leaf.r) * mix(vec3f(0.95, 1.0, 0.85), vec3f(1.25, 1.08, 0.75), leaf.g), leaf.a);
    }
    var a = t.a;
    let soft = fwidth(a);
    if (g.mode.x > 0.5) {
        t = textureSampleGrad(pictures, blocky, i.uv.xy, layer, vec2f(0.0), vec2f(0.0));
        if (i.info.y < 2.5 || i.info.y > 3.5) { if (t.a < 0.5) { discard; } }
        return Covered(vec4f(t.rgb, 1.0), 0xffffffffu);
    }
    let v = normalize(g.eye.xyz - i.p);
    if (leaves) {
        // Sprays seen from the side would look like streaks.
        a *= smoothstep(0.05, 0.3, abs(dot(normalize(cross(dpdx(i.p), dpdy(i.p))), v)));
    }
    if (i.info.y == 8.0) {
        a *= smoothstep(0.02, select(0.22, 0.34, g.wild.x > 0.5), abs(dot(flat_n, v)));
        // Nothing hangs right before the eyes.
        if (g.wild.x > 0.5) { a *= smoothstep(12.0, 34.0, distance(i.p, g.eye.xyz)); }
    }
    if (gone || (i.info.y != 3.0 && i.info.y != 7.0 && g.sun_color.w > 0.0 && flattened(i) != (i.info.y == 4.0))) { discard; }
    a *= i.kept;
    if (i.info.y == 7.0 && g.mode.y > 0.5) {
        // Snow has drifted around the foot, which must not show the edges of the card.
        let drifted = 0.05 + 0.12 * noise(i.p.xy * 0.16);
        a *= smoothstep(drifted * 0.35, drifted, i.uv.w + (noise(i.p.xy * 1.7) - 0.5) * 0.06);
    }
    let broken = i.info.y == 3.0 && i.uv.z > 15.0;
    let mirror = broken && i.uv.w > 25.0;
    var inner = select(-9.0, i.uv.z - 20.0 - jagged(i.p, max(i.uv.w, 0.1)), broken);
    if (mirror) {
        // Places on its glass: see `marks` in truck.rs.
        let q = vec2f(i.uv.w - 30.0, i.uv.z - 22.0);
        inner = min(1.115 - abs(q.x), 0.695 - abs(q.y)) - pieces(vec3f(3.0, q), 0.55);
    }
    let thin = max(fwidth(inner), 0.02);
    if (pane(i.info) && inner > 0.0) { discard; }
    if (pane(i.info)) {
        // Glass shows more of the sky the flatter one looks at it.
        a = mix(0.25, 0.5, smoothstep(0.55, 0.95, 1.0 - abs(dot(flat_n, v))));
        // Without samples to share, every fourth point is glass.
        if (CUT > 0.1 && ((u32(i.clip.x) | u32(i.clip.y)) & 1u) != 0u) { discard; }
    } else if (i.info.y == 3.0 || i.info.y == 0.0) {
        a = 1.0;
    } else if (i.info.y == 6.0) {
        // Snow has no straight edges.
        a = 1.0;
        let q = i.p.xy + i.p.z * vec2f(0.7, -0.6);
        let ragged = 1.1 * noise(q * 0.42) + 0.55 * noise(q * 1.5) + 0.40 * noise(q * 5.0);
        // In places it has slid off, and needles look out.
        if (abs(i.uv.x) > ragged - 0.28) { discard; }
    } else {
        let sharp = clamp((a - 0.45) / max(soft, 0.02) + 0.5, 0.0, 1.0);
        // The sky shows through bare crowns, which a sharp edge would close.
        a = select(sharp, min(sharp, mix(smoothstep(0.0, 0.62, a), a, g.mode.y) + (hash(i.clip.xy) - 0.5) * 0.22 * smoothstep(0.0, 0.1, a) * (1.0 - smoothstep(0.45, 0.75, a))), CUT < 0.1 && g.more.x > 0.5 && i.info.y == 4.0);
        // Far bunches of needles are a haze, not a leaf.
        if (south() && i.info.y == 4.0) { a = smoothstep(0.04, 0.80, t.a * i.kept); }
        else if (south() && card && i.info.y != 7.0) { a = mix(a, smoothstep(0.04, 0.9, t.a) * i.kept, 0.9 * smoothstep(30.0, 190.0, distance(i.p, g.eye.xyz))); }
        if (a < max(CUT, 0.125)) { discard; }
    }
    var c = t.rgb;
    var n = normalize(i.n);
    var through = 0.0;
    var shine = 0.0;
    var open = i.open;
    var gloss = 0.0;
    var from_ = i.p;
    var buried = 0.0;
    // The inside of a building: its skin says how light it is there instead.
    let inside = i.info.y == 3.0 && g.more.x > 0.5 && i.info.z > 0.05 && i.info.z < 0.2;
    if (i.info.y == 3.0) {
        // Skins of the new version say in their alpha channel what shines.
        if (g.more.x > 0.5 && !inside) { gloss = clamp((1.0 - t.a) / 0.43, 0.0, 1.0); }
        if (dot(n, v) < 0.0) { n = -n; }
        if (i.info.w > 0.5) {
            // What it is made of, sharp up close, with its bumps in the light.
            let kind = i32(i.info.w + 0.5);
            let close = textureSampleGrad(pictures, smp, i.uv.zw, kind, across_, down_);
            c *= mix(vec3f(1.0), close.rgb * 2.0, select(0.9, 0.68, inside));
            let deep = 0.17 * (1.0 - smoothstep(60.0, 420.0, distance(i.p, g.eye.xyz)));
            if (deep > 0.0) {
                let h = vec2f(textureSampleGrad(pictures, smp, i.uv.zw + across_, kind, across_, down_).a, textureSampleGrad(pictures, smp, i.uv.zw + down_, kind, across_, down_).a) - close.a;
                let r1 = cross(step_down, n);
                let r2 = cross(n, step_across);
                let whole = dot(step_across, r1);
                n = normalize(abs(whole) * n - sign(whole) * (h.x * r1 + h.y * r2) * deep);
            }
        }
        // Their pictures were painted dark, for a game without light.
        c = pow(c, vec3f(0.85)) * 1.35;
        shine = 0.05 * smoothstep(0.02, 0.2, brightness(c));
        // Dirt and shade near the ground.
        var above = i.p.z - ground(i.p.xy);
        if (g.within.w > 0.0 && indoors(i.p) > 0.0) { above = i.p.z - g.roof.w; }
        open = mix(0.45, 1.0, smoothstep(0.0, 14.0, above));
        in_room = inside;
        frame_ = g.within.x > 0.0 && covered(i.p);
        if (inside) {
            open = t.a * 2.0;
        } else if (g.within.w > 0.0 && indoors(i.p) > 0.0) {
            // A tunnel gets its light from the front, and eyes get used to it.
            let deep = clamp((at_house(i.p.xy).y - g.room.y) / (g.room.w - g.room.y), 0.0, 1.0);
            open *= mix(1.0, mix(2.6, 1.25, sqrt(deep)) * mix(0.42, 1.0, g.within.x), indoors(i.p));
            frame_ = false;
        } else if (g.roof.y > 0.0) {
            // The walls' own logs and the door, seen from inside.
            open *= mix(1.0, 0.42, indoors(i.p));
        }
        if (i.info.w > 0.5 && g.more.x > 0.5 && above < 4.5 && !inside) {
            // Earth and leaves, or snow, have gathered around the foot of what stands here for long.
            let heap = 0.5 + 3.6 * noise(i.p.xy * 0.33) * noise(i.p.xy * 0.09 + 11.0) + 0.7 * noise(i.p.xy * 1.9 + i.p.z);
            // Floors stay clean.
            buried = (1.0 - smoothstep(heap * 0.55, heap, above)) * (1.0 - smoothstep(0.75, 0.95, normalize(i.n).z));
            if (buried > 0.0 && g.mode.y < 0.5) {
                let earth = textureSampleLevel(pictures, smp, i.p.xy / 256.0, cell_layer(vec2i(i.p.xy / 256.0)), 1.0).rgb;
                c = mix(c, select(earth * 0.5, vec3f(0.024, 0.026, 0.015), rainy()), buried * 0.92);
                n = normalize(mix(n, vec3f(0.0, 0.0, 1.0), buried * 0.7));
                gloss *= 1.0 - buried;
            }
        }
    } else if (card) {
        let white = smoothstep(0.35, 0.6, brightness(c)) * g.mode.y * select(1.0, 1.0 - smoothstep(1.15, 1.4, c.r / max(c.b, 0.001)), g.wild.x < -0.5);
        // In winter the green is dull and bluish.
        let green_ = smoothstep(0.02, 0.15, (c.g - max(c.r, c.b)) / max(c.g, 0.001)) * g.mode.y * (1.0 - white) * select(1.0, 0.2, g.wild.x < -0.5);
        // Dry leaves of beeches and oaks.
        let tan_ = select(0.0, smoothstep(1.15, 1.45, c.r / max(c.b, 0.001)), g.wild.x < -0.5);
        c = mix(c, mix(vec3f(brightness(c)), c, 0.54) * vec3f(1.38, 1.52, 1.64) + vec3f(0.021, 0.028, 0.030), green_);
        // Snow all around throws light into the boughs.
        open = mix(open, max(open, 0.62), g.mode.y);
        // So are twigs, and the snow on boughs is less bright than that on open ground.
        if (g.mode.y > 0.5 && i.info.y == 8.0) {
            c = mix(c, mix(vec3f(brightness(c)), c, 0.45) * vec3f(1.0, 1.0, 1.04), (1.0 - green_) * (1.0 - white) * (1.0 - 0.75 * tan_) * select(1.0, 0.4, g.wild.x < -0.5));
            c *= mix(vec3f(1.0), select(vec3f(0.74, 0.79, 0.86), vec3f(0.82, 0.84, 0.87), old_firs()), white);
        }
        c *= mix(mix(vec3f(0.80, 0.86, 0.88), vec3f(1.18, 1.10, 1.0), select(i.info.z, 0.35 + 0.65 * i.info.z, g.wild.x < -0.5)) * 1.15, vec3f(1.05), white);
        through = 0.7 * (1.0 - white);
        n = normalize(n + vec3f(0.0, 0.0, (brightness(t.rgb) - 0.15) * 0.5));
        // Whatever is white is on top, in the open.
        open = mix(open, min(open * 1.25 + 0.12, 1.0), white);
        if (i.info.y == 7.0 && g.mode.y < 0.5 && g.wild.x < 0.5) {
            // Without snow around it, grass has deeper colours, and dries in places.
            let green = c.g > c.r * 1.05;
            let grey = vec3f(brightness(c));
            let dry = noise(i.p.xy / 60.0 + 7.0);
            c = select(c * vec3f(0.60, 0.47, 0.30), mix(mix(grey, c, 0.62) * vec3f(0.62, 0.55, 0.50), grey * vec3f(0.95, 0.72, 0.38), dry * 0.6), green);
        }
        let fresh = old_firs() && t.g > t.r * 1.05;
        if (i.info.y == 7.0 && fresh) {
            // Leaves that stay green, with snow on the upper ones.
            let load = smoothstep(0.52, 0.72, noise(i.p.xy * 0.9 + i.p.z * 0.7) * 0.6 + noise(i.p.xy * 3.1 + i.p.z * 2.3) * 0.4 + i.uv.w * 0.16);
            c = t.rgb * vec3f(0.92, 1.0, 0.95) * mix(0.45, 1.0, i.uv.w);
            c = mix(c, vec3f(0.66, 0.71, 0.78), load * select(0.38, 0.62, old_firs()));
        } else if (i.info.y == 7.0 && hardwoods()) {
            // In their own colours, with a little snow on them.
            let bush = i.info.w > g.more.z - 0.5 && i.info.w < g.more.z + 3.5;
            c = mix(vec3f(brightness(t.rgb)), t.rgb, select(0.62, 0.30, bush)) * select(vec3f(1.0, 0.97, 0.95), vec3f(1.75, 1.48, 1.18), bush) * (1.0 + 0.35 * fract(i.info.z * 7.0)) * mix(0.62, 1.12, i.uv.w);
            c = mix(c, vec3f(0.62, 0.65, 0.69), select(0.32, 0.15, bush) * smoothstep(0.60, 0.74, noise(i.p.xy * 1.7 + i.p.z * 1.4) * 0.7 + noise(i.p.xy * 5.0 + i.p.z * 4.0) * 0.3));
        } else if (i.info.y == 7.0 && g.mode.y > 0.5) {
            // Pale, dry stalks that come out of the snow, with frost on their tips.
            let frosted = smoothstep(0.3, 0.55, brightness(c)) * smoothstep(0.0, 0.08, c.b - c.r + 0.06);
            let stalk = mix(vec3f(brightness(c)), c, 0.75) * vec3f(0.80, 0.73, 0.65);
            c = mix(stalk, c, frosted);
            c *= mix(0.62, 1.0, smoothstep(0.0, 0.35, i.uv.w));
            c = mix(vec3f(0.78, 0.83, 0.90), c, 0.92 - 0.25 * noise(i.p.xy * 0.5 + i.p.z));
        }
    } else if (i.info.y == 6.0) {
        // Rough on top, and in its own shade below.
        let q = i.p.xy * 0.9 + i.p.z * vec2f(0.7, -0.5);
        let bumps = vec2f(noise(q) + 0.5 * noise(q * 2.7), noise(q + 31.0) + 0.5 * noise(q * 2.7 + 17.0)) - 0.75;
        n = normalize(n + vec3f(bumps * 0.9, 0.0));
        c = mix(vec3f(0.34, 0.41, 0.52), vec3f(0.66, 0.71, 0.80), smoothstep(-0.1, 0.95, n.z)) * (0.86 + 0.2 * noise(q * 0.6 + 5.0));
        through = 0.25;
        open = clamp(open * 1.1 + 0.1, 0.62, 1.0);
    } else if (g.more.x > 0.5 && i.info.y == 4.0) {
        // Drawn from the plant itself.
        c *= mix(vec3f(0.82, 0.87, 0.89), vec3f(1.16, 1.09, 1.0), i.info.z) * 1.2 * mix(vec3f(1.0), vec3f(0.92, 1.0, 1.08), g.mode.y);
        // A crown shades itself: in clumps, and most on the side away from the sun and below.
        let clump = noise(i.uv.xy * 9.0 + i.info.z * 91.0) * 0.5 + noise(i.uv.xy * 26.0 + i.info.z * 53.0) * 0.5;
        let to_sun = clump + dot(n, g.sun.xyz) * 0.12 + (0.42 - i.uv.y) * 0.45;
        let shaded = mix(0.17, 0.95, smoothstep(0.42, 0.88, to_sun));
        // Wood has little colour, and stands in the open.
        let wood_ = 1.0 - smoothstep(0.25, 0.5, (max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b))) / max(max(c.r, max(c.g, c.b)), 0.001));
        c *= mix(mix(shaded, 0.8, wood_), mix(0.72, 0.92, smoothstep(0.30, 0.85, to_sun)), g.mode.y);
        through = 0.8;
        open = 0.9;
        // Its picture is flat, and would lie in its own shadow here and there.
        from_ += g.sun.xyz * 110.0;
    } else if (i.info.y > 0.5) {
        // The pictures have their own shading: take some out, and vary the trees a little.
        if (!leaves) { c = mix(c, c / max(brightness(c), 0.04) * 0.2, 0.25); }
        c *= mix(vec3f(0.82, 0.86, 0.9), vec3f(1.2, 1.12, 1.0), i.info.z) * 1.25;
        n = normalize(n + (select(brightness(t.rgb) - 0.25, leaf.r - 0.3, leaves)) * vec3f(0.0, 0.0, 0.8));
        through = 0.75;
    }
    if (g.wild.x > 0.5 && (card || i.info.y == 4.0)) {
        // Late in autumn: much brown between the colours, and trees of a kind differ.
        let own = i.info.z;
        let grey = vec3f(brightness(c));
        if (swamp()) {
            if (i.info.y == 7.0 && i.info.w > g.wild.w - 0.5) {
                c = mix(grey, c, 0.48) * vec3f(0.74, 0.67, 0.58) * (0.55 + 0.5 * fract(own * 5.0));
            } else {
                // Moss is grey-green, the cypresses anything from rust to copper.
                let green = smoothstep(0.0, 0.12, (c.g - c.r) / max(c.g, 0.001));
                let gold = smoothstep(0.42, 0.62, c.g / max(c.r, 0.001)) * smoothstep(0.35, 0.6, (c.r - c.b) / max(c.r, 0.001)) * (1.0 - green);
                c = mix(grey, c, mix(select(0.76 + 0.20 * fract(own * 7.0), 0.55, i.info.y == 7.0), 0.46, green)) * mix(vec3f(0.98, 0.86, 0.78), mix(vec3f(0.92, 0.84, 0.72), vec3f(0.74, 0.76, 0.62), smoothstep(0.15, 0.35, (c.g - c.b) / max(c.g, 0.001))), green) * (0.80 + 0.30 * fract(own * 11.0));
                c *= mix(vec3f(1.0), vec3f(1.04, 0.74, 0.62), gold * select(1.0, 0.35, i.info.y == 7.0));
            }
        } else if (rainy()) {
            // Deep, wet greens; the maples are half yellow, and vine maples may be red.
            let green = smoothstep(0.0, 0.12, (c.g - c.r) / max(c.g, 0.001));
            if (i.info.y == 7.0 && i.info.w > g.wild.w - 0.5) {
                c = mix(grey, c, 0.72) * vec3f(0.80, 0.70, 0.62) * (0.55 + 0.6 * fract(own * 5.0));
            } else if (i.info.y == 7.0) {
                c = mix(grey, c, mix(0.68, 0.60, green)) * mix(vec3f(0.62, 0.58, 0.50), vec3f(0.60, 0.68, 0.62), green) * (0.62 + 0.42 * fract(own * 5.0));
            } else {
                c = mix(grey, c, mix(0.74, 0.58, green)) * mix(vec3f(0.90, 0.86, 0.66), vec3f(0.92, 0.86, 0.68), green) * (0.74 + 0.34 * fract(own * 11.0));
            }
        } else if (brush()) {
            let green = smoothstep(0.0, 0.12, (c.g - c.r) / max(c.g, 0.001));
            if (i.info.y == 7.0 && i.info.w > g.wild.w - 0.5) {
                // Pale stones and dry pods on the ground.
                c = mix(grey, c, 0.45) * vec3f(0.92, 0.88, 0.82) * (0.7 + 0.4 * fract(own * 5.0));
            } else if (i.info.y == 7.0) {
                // Dry grass is straw in the light and brown below; few bunches are as pale as the others are dark.
                let tone = mix(vec3f(0.48, 0.36, 0.25), vec3f(0.70, 0.55, 0.37), fract(own * 5.0));
                c = mix(grey, c, 0.62) * mix(tone, vec3f(0.66, 0.70, 0.62), green);
            } else {
                // Mesquites are anything from olive to a dull gold.
                c = mix(grey, c, mix(0.50, 0.70, green)) * mix(vec3f(0.74, 0.70, 0.62), mix(vec3f(0.68, 0.68, 0.52), vec3f(0.88, 0.74, 0.50), fract(own * 7.0)), green) * (0.72 + 0.32 * fract(own * 11.0));
            }
        } else if (south()) {
            if (i.info.y == 7.0 && i.info.w > g.wild.w - 0.5) {
                c = mix(grey, c, 0.60) * vec3f(0.95, 0.90, 0.62) * (0.6 + 0.4 * fract(own * 5.0));
            } else if (i.info.y == 7.0 && c.r > c.g * 1.02) {
                // Straw.
                c = mix(grey, c, 0.60) * mix(vec3f(0.62, 0.68, 0.42), vec3f(0.80, 0.76, 0.58), fract(own * 3.0)) * (0.8 + 0.3 * own);
            } else {
                // Needles are olive in the sun; the oaks are anything from rust to brown.
                let green = smoothstep(0.0, 0.12, (c.g - c.r) / max(c.g, 0.001));
                c = mix(mix(grey, c, 0.52 + 0.22 * fract(own * 7.0)) * vec3f(0.86, 0.90, 0.72), mix(grey, c, select(0.58, 0.56, i.info.y == 7.0)) * select(vec3f(1.20, 1.13, 0.96), vec3f(0.60, 0.62, 0.50), i.info.y == 7.0), green) * (0.86 + 0.28 * fract(own * 11.0));
            }
        } else if (i.info.y == 7.0 && i.info.w > g.wild.w - 0.5) {
            // Most have turned brown.
            c = mix(grey, c, mix(0.34, 0.66, step(0.7, own))) * vec3f(0.74, 0.62, 0.44) * (0.55 + 0.55 * fract(own * 5.0));
        } else if (i.info.y == 7.0) {
            // Yellow leaves would turn pink if they only lost colour.
            let warm = smoothstep(0.05, 0.4, (c.r - c.b) / max(c.r, 0.001));
            // Bracken is copper and tan.
            let red_ = smoothstep(2.1, 3.4, c.r / max(c.g, 0.001));
            c = mix(c, vec3f(brightness(c)) * vec3f(2.1, 1.15, 0.60) * 1.35, red_ * 0.62);
            c = mix(grey, c, 0.62) * mix(vec3f(0.92), vec3f(0.96, 0.80, 0.62), warm);
            // Pale leaves of seedlings are yellow and ochre, not white.
            let pale = smoothstep(0.22, 0.5, c.g) * warm;
            c = mix(c, c * vec3f(0.60, 0.42, 0.20), pale * 0.9);
            c *= 0.80 + 0.4 * own;
        } else {
            let green = smoothstep(0.0, 0.12, (c.g - c.r) / max(c.g, 0.001));
            c = mix(grey, c, mix(0.80 - 0.22 * fract(own * 7.0), 0.85, green));
            // Some still hold a little green, others are nearly brown.
            // Birches and maples are at their most golden.
            let gold = smoothstep(0.45, 0.62, c.g / max(c.r, 0.001)) * (1.0 - green);
            c *= mix(vec3f(1.0), vec3f(1.30, 1.10, 0.55), gold);
            c *= mix(mix(vec3f(0.86, 1.10, 0.8), vec3f(1.0, 0.88, 0.85), fract(own * 13.0)), vec3f(1.38, 1.04, 0.95), green);
        }
        // Little light comes down between the trees.
        let above = i.p.z - ground(i.p.xy);
        let far = distance(i.p.xy, g.eye.xy);
        // Much more of it below pines that stand far apart.
        let shut = select(select(1.0, 0.35, south()), 0.7, swamp()) * select(1.0, 0.25, brush());
        open *= mix(1.0, mix(0.35, 1.0, smoothstep(0.0, 130.0, above)), shut * smoothstep(200.0, 1400.0, far));
        c *= mix(1.0, mix(0.5, 1.0, smoothstep(0.0, 110.0, above)), shut * smoothstep(400.0, 1800.0, far));
    }
    if (bark) {
        let far = distance(i.p, g.eye.xyz);
        let above = i.p.z - ground(i.p.xy);
        let lying = i.uv.w > 3.5;
        // Its bumps, in the light.
        let deep = select(0.32, 0.20, south()) * (1.0 - smoothstep(120.0, 700.0, far));
        if (deep > 0.0) {
            let part = select(parts.here, parts.next, parts.share > 0.5);
            let q = i.uv.xy * part.xy + part.zw;
            let across = uv_across * part.xy;
            let down = uv_down * part.xy;
            let here = select(brightness(c), parts.look, i.uv.w < 4.5);
            // Where two patches meet there are no bumps of either.
            let h = (vec2f(brightness(textureSampleGrad(pictures, smp, q + across, layer, uv_across, uv_down).rgb), brightness(textureSampleGrad(pictures, smp, q + down, layer, uv_across, uv_down).rgb)) - here) * abs(2.0 * parts.share - 1.0);
            let r1 = cross(step_down, n);
            let r2 = cross(n, step_across);
            let whole = dot(step_across, r1);
            n = normalize(abs(whole) * n - sign(whole) * (h.x * r1 + h.y * r2) * deep);
        }
        if (i.uv.w < 3.1) {
            if (south()) {
                // Plates of grey and red, which fires have blackened near the ground.
                c = mix(vec3f(brightness(c)), c, 0.45 + 0.40 * fract(i.info.z * 7.0)) * vec3f(0.92, 0.90, 0.88);
                c *= 0.72 + 0.56 * noise(vec2f(i.uv.x * 0.9 + i.info.z * 71.0, i.p.z * 0.035));
                let burnt = 1.0 - smoothstep(4.0, 30.0 + 26.0 * fract(i.info.z * 13.0), above + (noise(i.p.xy * 0.5 + i.p.z * 0.16) - 0.5) * 22.0);
                c = mix(c, vec3f(brightness(c)) * vec3f(0.42, 0.36, 0.33), burnt * 0.85);
            } else {
                c = mix(vec3f(brightness(c)), c, 0.55) * vec3f(0.80, 0.77, 0.72);
            }
        }
        // Lighter and darker, greyer and browner sides, which a small picture can't have.
        let wide = vec3f(i.p.xy * 0.06, i.p.z * 0.025) + i.info.z * vec3f(61.0, 17.0, 29.0);
        let tone = noise3(wide * 1.6);
        c = mix(vec3f(brightness(c)) * vec3f(1.04, 1.02, 0.96), c, 0.45 + 0.75 * noise(wide.xy * 1.7 + wide.zz * vec2f(1.1, 2.3) + 19.0)) * (0.70 + 0.60 * tone);
        c *= (0.62 + 0.24 * i.info.z) * mix(1.0, mix(0.55, 1.0, smoothstep(0.0, 130.0, above)), smoothstep(400.0, 1800.0, far));
        if (i.uv.w > 3.1 && i.uv.w < 3.4) {
            // Birch: the dark bands and scars that one sees from far.
            let around = atan2(i.n.y, i.n.x);
            let band = noise(vec2f(around * 1.1 + i.info.z * 50.0, i.p.z * 1.1)) * 0.6 + noise(vec2f(around * 2.6 + 9.0, i.p.z * 2.6)) * 0.4;
            let old = 1.0 - smoothstep(4.0, 60.0, above);
            let scar = smoothstep(0.62 - 0.12 * old, 0.74, band);
            c = mix(mix(vec3f(brightness(c)), c, 0.6) * vec3f(1.22, 1.15, 1.04), vec3f(0.045, 0.038, 0.033), scar * 0.86);
        }
        if (g.water.z > 0.5) {
            // Water has stood higher, and left its mark; what it touches now is dark.
            let up = i.p.z - g.water.x + 3.0 * (noise(i.p.xy * 0.4) - 0.5);
            c *= mix(vec3f(0.34, 0.32, 0.30), vec3f(1.0), smoothstep(0.5, 4.5, up)) * mix(0.80, 1.0, smoothstep(9.0, 15.0, up));
        }
        // Moss at the foot of a trunk, and on top of one that lies there.
        let q = vec3f(i.p.xy * 0.21, i.p.z * 0.12) + i.info.z * vec3f(37.0, 11.0, 53.0);
        let mossy = lying || above < 20.0 || rainy() || old_firs();
        var clump = 0.0;
        if (mossy) { clump = noise3(q) * 0.6 + 0.2; }
        if (mossy && far < 900.0) { clump += (noise3(q * 3.7) - 0.5) * 0.4; }
        var moss = 0.0;
        if (lying) {
            moss = smoothstep(0.52, 0.68, clump + (normalize(i.n).z - 0.75) * 0.30 + (i.info.z - 0.5) * 0.3) * step(i.uv.w, 4.5) * select(select(1.0, 0.5, south()), 0.0, brush());
            c *= select(vec3f(0.80), vec3f(1.12, 1.0, 0.86), south() || brush());
        } else {
            moss = select(1.0, 0.0, south() || swamp() || brush()) * (1.0 - smoothstep(3.0, 15.0, above)) * smoothstep(0.42, 0.56, clump + (1.0 - above / 15.0) * 0.16 - 0.05);
        }
        if (rainy()) {
            // Moss covers whatever holds still: the feet of trunks, all of a maple, and logs from above.
            let up = normalize(i.n).z;
            let old = fract(i.info.z * 13.0);
            moss = smoothstep(0.46, 0.62, clump + 0.34 * (1.0 - smoothstep(6.0, 90.0 + 160.0 * old, above)) - 0.16 + select(0.0, 0.16, up > 0.1 || up < -0.1));
            if (lying) { moss = smoothstep(0.30, 0.52, clump + up * 0.26) * step(i.uv.w, 4.5); }
            c *= vec3f(0.92, 0.95, 0.92);
        } else if (old_firs()) {
            // It rains here for most of the year: moss far up the trunks, and thick on every limb.
            let up = normalize(i.n).z;
            moss = smoothstep(0.50, 0.64, clump + 0.26 * (1.0 - smoothstep(10.0, 160.0, above)) - 0.15 + select(0.0, 0.16, up > 0.1 || up < -0.1)) * select(1.0, 0.6, lying);
            c *= vec3f(1.14, 1.0, 0.88);
        } else if (hardwoods()) { moss *= 0.4; }
        if (moss > 0.004) {
        let fine = select(0.5, noise3(i.p * vec3f(2.1, 2.1, 1.5)), far < 500.0);
        c = mix(c, select(vec3f(0.062, 0.076, 0.022), vec3f(0.082, 0.094, 0.026), old_firs() || rainy()) * (0.35 + 0.7 * fine + 0.4 * noise3(i.p * 0.55 + i.info.z * 40.0)), moss * 0.85);
        }
        open *= mix(0.45, 1.0, smoothstep(0.0, select(14.0, 5.0, lying), above));
    } else if (i.info.y == 0.0 && i.uv.w > 0.5) {
        let around = atan2(i.n.y, i.n.x);
        let near = 1.0 - smoothstep(250.0, 1200.0, distance(i.p, g.eye.xyz));
        if (i.uv.w > 1.5) {
            // Birch: pale, with short dark bands around it.
            let band = noise(vec2f(around * 1.6 + i.info.z * 50.0, i.p.z * 1.1)) * 0.6 + noise(vec2f(around * 5.0, i.p.z * 2.3)) * 0.4;
            let scar = smoothstep(0.63, 0.74, band);
            c = i.uv.rgb * (0.85 + 0.3 * noise(vec2f(around * 3.0, i.p.z * 0.3)));
            c = mix(c, vec3f(0.035, 0.03, 0.028), scar * (0.35 + 0.6 * near));
        } else {
            // Plates between deep cracks that run up the trunk.
            let bend = noise(vec2f(around * 2.0, i.p.z * 0.09)) * 1.4;
            let crack = abs(noise(vec2f(around * 4.5 + bend, i.p.z * 0.14)) - 0.5) * 2.0;
            let small = abs(noise(vec2f(around * 11.0 + bend * 2.0, i.p.z * 0.42)) - 0.5) * 2.0;
            let plate = smoothstep(0.02, 0.5, crack) * 0.65 + smoothstep(0.0, 0.45, small) * 0.35;
            c = i.uv.rgb * mix(0.85, 0.35 + 0.95 * plate, near) * (0.85 + 0.3 * noise(i.p.xy * 3.0 + i.p.z));
            n = normalize(n + (plate - 0.5) * 0.35 * near * vec3f(-i.n.y, i.n.x, 0.2));
        }
        open *= mix(0.55, 1.0, smoothstep(0.0, 14.0, i.p.z - ground(i.p.xy)));
        if (g.mode.y > 0.5) {
            // Blown against one side, and piled up at its foot.
            let side = dot(normalize(i.n.xy + 0.0001), vec2f(0.8, 0.6));
            let stuck = smoothstep(0.80, 1.05, side * 0.5 + noise(vec2f(around * 5.0, i.p.z * 0.35)) * 0.75) * 0.75;
            let foot = 1.0 - smoothstep(0.5, 3.5, i.p.z - ground(i.p.xy) + noise(i.p.xy * 0.9) * 2.0);
            c = mix(c, vec3f(0.80, 0.85, 0.92), max(stuck, foot));
        }
    } else if (i.info.y == 0.0) {
        // Bark: long ridges up the trunk.
        let around = atan2(i.n.y, i.n.x) * 7.0;
        let ridge = noise(vec2f(around * 1.5, i.p.z * 0.16)) * 0.6 + noise(vec2f(around * 4.0, i.p.z * 0.5)) * 0.4;
        // The picture's trunk is only a few pixels wide, so part of its color is made up.
        c = mix(min(mix(vec3f(brightness(c)), c, 0.5), vec3f(0.3)), vec3f(0.13, 0.10, 0.078), 0.6) * (0.4 + 1.1 * ridge);
        open *= mix(0.5, 1.0, smoothstep(0.0, 20.0, i.p.z - ground(i.p.xy)));
    }
    if (g.mode.y > 0.5 && !card && i.info.y != 6.0 && !(g.more.x > 0.5 && i.info.y == 4.0)) {
        // A little fresh snow on whatever faces up.
        var settle = smoothstep(0.55, 0.9, n.z + (noise(i.p.xy * 0.4) - 0.5) * 0.5) * select(select(0.25, 0.75, g.more.x > 0.5 && i.info.y == 0.0), 0.85, i.info.y == 3.0);
        if (g.more.x > 0.5 && i.info.y == 3.0) {
            // Even on level places and thin on slopes. Glass is wiped, and what is under something stays dry.
            let q = i.p.xy * 0.33 + i.p.yx * vec2f(0.21, -0.17);
            // Rough things such as roofs hold it on steep slopes too.
            let rough = i.info.w > 0.5;
            let level = mix(n.z, select(normalize(i.n).z, 0.0, dot(i.n, v) < 0.0), select(0.0, 0.7, rough));
            settle = select(0.88, 0.94, rough) * smoothstep(select(0.62, 0.52, rough), select(0.92, 0.72, rough), level + (fbm(q) - 0.5) * 0.30) * select(step(0.25, i.info.z), smoothstep(0.25, 0.55, i.info.z + (noise(i.p.xy * 0.35 + i.p.zz * 0.5) - 0.5) * 0.3), rough) * (1.0 - smoothstep(0.75, 0.9, gloss));
        }
        if (leaves) {
            // It lies in clumps on the boughs, whose own green is darker than the picture's mix.
            let q = i.p * 0.2;
            let clump = 0.5 + (noise(q.xy) + noise(q.yz + 7.0) + noise(q.zx + 3.0) - 1.5) * 0.45 + (noise(q.xy * 3.3) + noise(q.yz * 3.3) - 1.0) * 0.2;
            settle = 0.9 * smoothstep(0.62, 0.78, clump * 0.8 + leaf.b * 0.22 + 0.06 + (n.z - 0.6) * 0.25);
            c = mix(vec3f(brightness(c)), c, 1.5) * 0.6;
        }
        settle = max(settle, buried * 0.92 * step(0.25, i.info.z));
        // Stones in the hardwoods are mostly bare: the snow has slid off them or melted.
        if (hardwoods() && i.info.y == 3.0 && i.info.w <= 0.5) { settle *= smoothstep(0.54, 0.70, fbm(i.p.xy * 0.07 + 9.0)); }
        // Only a little blows in under a roof, and none between walls.
        if (i.info.y == 3.0 && covered(i.p)) { settle *= 0.35 * (1.0 - indoors(i.p)); }
        c = mix(c, vec3f(0.8, 0.85, 0.92), settle);
        gloss *= 1.0 - settle;
    }
    if (g.weather.y > 0.0 && g.mode.y < 0.5 && !inside) {
        c *= mix(1.0, 0.74, g.weather.y);
        shine += 0.05 * g.weather.y;
    }
    if (broken) {
        if (inner > 0.0) {
            // Into the lamp: a dull bowl, dark towards the edge.
            c = vec3f(0.17, 0.17, 0.165) * (0.45 + 0.9 * noise(i.p.xy * 1.3 + i.p.z * 1.7)) * smoothstep(-0.1, 0.5, inner);
            gloss = 0.35;
            open *= 0.55;
            if (mirror) {
                // Behind a mirror there is only a black plate.
                c = vec3f(0.012, 0.012, 0.013);
                gloss = 0.1;
                shine = 0.02;
            }
        } else {
            // The edge of the glass is bright where it broke.
            let bright = smoothstep(-0.05 - thin, 0.0, inner);
            c = mix(c, c * 1.6 + vec3f(0.18, 0.21, 0.20), bright);
            if (pane(i.info)) {
                // Full of small cracks, it is no longer clear.
                c = mix(c, vec3f(0.36, 0.42, 0.41), 0.55);
                a = max(a, max(0.42, 0.85 * bright));
            }
        }
    }
    if (mark.z > 8.5) {
        // Pieces of glass on their way or on the ground: some of them catch the light.
        c = mix(vec3f(0.30, 0.37, 0.36), t.rgb * 1.5, mark.x) * (0.6 + 0.9 * mark.y);
        n = normalize(i.n);
        if (dot(n, v) < 0.0) { n = -n; }
        n = normalize(n + 0.5 * vec3f(hash(vec2f(mark.y, 1.0)) - 0.5, hash(vec2f(mark.y, 2.0)) - 0.5, 0.0));
        gloss = 0.75;
        shine = 0.25;
        open = 1.0;
        a = 1.0;
    } else if (mark.z > 7.5) {
        // An arrow: its shaft, the vane that is up, the others and the nock.
        c = select(select(select(vec3f(0.95, 0.30, 0.03), vec3f(0.72, 0.72, 0.66), mark.x < 2.5), vec3f(0.95, 0.25, 0.02), mark.x < 1.5), vec3f(0.055, 0.06, 0.055), mark.x < 0.5);
        n = normalize(i.n);
        if (dot(n, v) < 0.0) { n = -n; }
        gloss = select(0.0, 0.55, mark.x < 0.5);
        shine = 0.03;
        open = 1.0;
        a = 1.0;
    } else if (mark.z > 0.5) {
        let s = struck(mark);
        a = s.covers;
        c = mix(mix(c, s.color, s.much), vec3f(0.006, 0.005, 0.004), s.deep);
        gloss = mix(mix(gloss, s.gloss, s.much), 0.0, s.deep);
        shine *= 1.0 - s.deep;
        open *= 1.0 - 0.8 * s.deep;
        // The light falls on its slopes.
        let slope = vec2f(dpdx(s.high), dpdy(s.high)) * length(step_across) / max(length(dpdx(mark.xy)), 1e-5) * 0.55;
        let r1 = cross(step_down, n);
        let r2 = cross(n, step_across);
        let whole = dot(step_across, r1);
        n = normalize(abs(whole) * n - sign(whole) * (slope.x * r1 + slope.y * r2));
        if (a < 0.02) { discard; }
    }
    var out = shade(c, n, from_, open, through, shine, i.clip.xy);
    if (inside) {
        // The glass of lamps.
        for (var k = 0; k < i32(g.within.y); k++) {
            let l = g.lamps[k];
            let q = vec3f(at_house(i.p.xy), i.p.z - g.roof.w) - l.xyz;
            let lamp_at = g.house.xy + vec2f(l.x * g.house.z - l.y * g.house.w, l.x * g.house.w + l.y * g.house.z);
            let flame = 1.0 - smoothstep(0.84, 0.92, length(q.xy)) ;
            if (flame > 0.0 && abs(q.z) < 1.55 && abs(i.n.z) < 0.8 && max(t.r, t.g) > 0.3) {
                // The flame is in the middle of it, wide below and thin above.
                let beside = abs(v.x * (i.p.y - lamp_at.y) - v.y * (i.p.x - lamp_at.x)) / max(length(v.xy), 0.01);
                let high = q.z + 0.55 - v.z / max(length(v.xy), 0.2) * length(q.xy);
                let wide = 0.21 * smoothstep(-0.1, 0.2, high) * (1.0 - smoothstep(0.2, 0.85, high)) + 0.001;
                let burns = 1.0 - smoothstep(wide * 0.6, wide * 1.3, beside);
                let halo = exp(-(beside * beside * 5.0 + (high - 0.4) * (high - 0.4) * 1.6));
                // Not brighter than what bleeds in `fs_last`, which would show it many times.
                out = mix(FLAME * (vec3f(0.20, 0.24, 0.34) + vec3f(0.55, 0.62, 0.70) * halo), vec3f(1.25, 0.95, 0.50), burns);
            }
        }
    }
    if (gloss > 0.02) {
        // The sky and the ground in it. Chrome is bright itself, glass and paint only at an angle.
        let r = reflect(-v, n);
        let metal = smoothstep(0.75, 0.9, gloss) * smoothstep(0.18, 0.4, brightness(c));
        let edge = pow(1.0 - max(dot(n, v), 0.0), 5.0);
        let much = gloss * gloss * mix(0.05 + 0.75 * edge, 0.75, metal);
        let below = mix(vec3f(0.10, 0.09, 0.07), vec3f(0.55, 0.60, 0.68), g.mode.y) * g.sky_color.rgb;
        let woods = below * mix(0.35, 0.6, g.mode.y);
        var seen = mix(below, woods, smoothstep(-0.25, -0.02, r.z));
        // The woods around it stand up into the sky.
        let round_ = atan2(r.y, r.x) * 9.0;
        let crowns = 0.10 + 0.22 * noise(vec2f(round_, 3.0)) + 0.12 * noise(vec2f(round_ * 4.0, 9.0));
        seen = mix(seen, sky(normalize(vec3f(r.xy, max(r.z, 0.02)))), smoothstep(crowns - 0.06, crowns + 0.06, r.z));
        let spot = pow(max(dot(r, g.sun.xyz), 0.0), mix(12.0, 220.0, gloss)) * sunlight(i.p, n, i.clip.xy) * gloss * 1.6;
        out = mix(out, seen * mix(vec3f(1.0), c * 1.15, metal), much * open) + spot * g.sky_color.rgb;
    }
    return Covered(vec4f(fog(out, i.p), 1.0), covering(a, i.info.z + i.info.w * 0.37 + i.info.x * 0.13));
}
@fragment
fn fs_shadow(i: Piece) {
    let t = textureSample(pictures, smp, i.uv.xy, i32(select(i.info.x, i.info.w, i.info.y == 8.0) + 0.5));
    if (pane(i.info)) { discard; }
    let a = select(t.a, spray(i, dpdx(i.uv.zw), dpdy(i.uv.zw)).a, i.info.y == 9.0);
    if (a < 0.4 && i.info.y != 3.0 && i.info.y != 0.0) { discard; }
}

// ---- Deer

struct Corner {
    @location(0) pos: vec3f,
    @location(1) normal: vec3f,
    @location(2) uv: vec2f,
    @location(3) bones: vec4u,
    @location(4) weights: vec4f,
};
struct Hide {
    @builtin(position) clip: vec4f,
    @location(0) p: vec3f,
    @location(1) n: vec3f,
    @location(2) uv: vec2f,
    @location(3) @interpolate(flat) coat: vec2f, // coat, bumps
    @location(4) own: vec3f, // place on the standing deer
};
@group(3) @binding(0) var<storage, read> bones: array<mat4x4f>;
@group(3) @binding(1) var coats: texture_2d_array<f32>;
@group(3) @binding(2) var bumps: texture_2d_array<f32>;

@vertex
fn vs_deer(i: Corner, @builtin(instance_index) which: u32) -> Hide {
    let first = which * 35u;
    let b = vec4u(first) + i.bones;
    let m = bones[b.x] * i.weights.x + bones[b.y] * i.weights.y + bones[b.z] * i.weights.z + bones[b.w] * i.weights.w;
    var o: Hide;
    o.p = (m * vec4f(i.pos, 1.0)).xyz;
    o.n = (m * vec4f(i.normal, 0.0)).xyz;
    o.uv = i.uv;
    o.coat = bones[first + 34u][0].xy;
    o.own = i.pos;
    o.clip = g.view_proj * vec4f(o.p, 1.0);
    return o;
}
@fragment
fn fs_deer(i: Hide, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    let antler = i.uv.x > 1.5;
    let coat = i32(i.coat.x + 0.5);
    var c = textureSample(coats, smp, i.uv, coat).rgb;
    let bump = textureSample(bumps, smp, i.uv, i32(i.coat.y + 0.5)).xyz * 2.0 - 1.0;
    let dx = dpdx(i.p);
    let dy = dpdy(i.p);
    let ux = dpdx(i.uv);
    let uy = dpdy(i.uv);
    var n = normalize(i.n);
    let v = normalize(g.eye.xyz - i.p);
    if (g.mode.x > 0.5) { return vec4f(c, 1.0); }
    if (antler) {
        // Dark and rough at the foot, pale at the tips.
        let t = i.uv.x - 2.0;
        c = mix(mix(vec3f(0.12, 0.072, 0.042), vec3f(0.27, 0.19, 0.13), min(t / 0.35, 1.0)), vec3f(0.5, 0.41, 0.32), max(t - 0.35, 0.0) / 0.65);
    } else {
        // The bumps' directions, from how the picture lies on the skin.
        let a = cross(dy, n);
        let b = cross(n, dx);
        let t = a * ux.x + b * uy.x;
        let u = a * ux.y + b * uy.y;
        let s = inverseSqrt(max(max(dot(t, t), dot(u, u)), 1e-20));
        n = normalize(n + (t * s * bump.x - u * s * bump.y) * 0.7);
        // Hair: short streaks along the body, only close by.
        let near = 1.0 - smoothstep(60.0, 260.0, distance(i.p, g.eye.xyz));
        let hair = noise(i.own.xz * vec2f(260.0, 900.0)) * 0.6 + noise(i.own.xy * vec2f(500.0, 1700.0)) * 0.4 - 0.5;
        c *= 1.0 + hair * 0.35 * near;
    }
    if (dot(n, v) < 0.0) { n = normalize(n - v * dot(n, v) * 1.05); }
    let under = mix(0.45, 1.0, smoothstep(0.0, 12.0, i.p.z - ground(i.p.xy)));
    var light = shade(c, n, i.p, under, 0.15, 0.03, i.clip.xy);
    // The ends of the hairs catch the light along the outline.
    let edge = pow(1.0 - max(dot(n, v), 0.0), 3.0);
    let behind = pow(max(dot(-v, g.sun.xyz), 0.0), 2.0);
    if (!antler) {
        light += (c + 0.05) * edge * (g.sky_color.rgb * 0.25 + g.sun_color.rgb * sunlight(i.p, n, i.clip.xy) * (0.1 + 0.6 * behind));
    }
    return vec4f(fog(light, i.p), 1.0);
}
@fragment
fn fs_nothing() {}

// ---- The whole screen

struct Screen {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
};
@vertex
fn vs_screen(@builtin(vertex_index) v: u32) -> Screen {
    let p = vec2f(f32((v << 1u) & 2u), f32(v & 2u));
    return Screen(vec4f(p * 2.0 - 1.0, 1.0, 1.0), vec2f(p.x, 1.0 - p.y));
}
@fragment
fn fs_sky(i: Screen) -> @location(0) vec4f {
    let ndc = vec2f(i.uv.x, 1.0 - i.uv.y) * 2.0 - 1.0;
    let q = g.inverse * vec4f(ndc, 0.5, 1.0);
    let d = normalize(q.xyz / q.w - g.eye.xyz);
    if (g.mode.x > 0.5) { return vec4f(mix(vec3f(0.62, 0.76, 0.72), vec3f(0.35, 0.55, 0.62), clamp(d.z, 0.0, 1.0)), 0.0); }
    // Alpha marks the open sky, where the light shafts come from.
    return vec4f(dusty(sky_with_clouds(d), d, 1000.0), 0.0);
}

// ---- Still water: a level plane over the finished scene, which it shows upside down

@group(3) @binding(4) var depth_4: texture_depth_multisampled_2d;
@group(3) @binding(5) var depth_1: texture_depth_2d;
@group(3) @binding(6) var behind: texture_2d<f32>;
@group(3) @binding(7) var behind_smp: sampler;
@group(3) @binding(8) var far_map: texture_2d<f32>;

fn looking(uv: vec2f) -> vec3f {
    let q = g.inverse * vec4f(vec2f(uv.x, 1.0 - uv.y) * 2.0 - 1.0, 0.5, 1.0);
    return normalize(q.xyz / q.w - g.eye.xyz);
}
// How far the plane of the water is along the line of sight, as depth.
fn to_water(d: vec3f) -> f32 {
    let t = (g.water.x - g.eye.z) / d.z;
    if (d.z > -0.0002 || t < 0.0) { return 1e9; }
    return (g.view_proj * vec4f(g.eye.xyz + d * t, 1.0)).w;
}
fn as_far(depth: f32) -> f32 { return 3.0 / max(1.0 - depth * (89997.0 / 90000.0), 1e-6); }
// How far everything is, and how much of the pixel has water before it.
@fragment
fn fs_far_4(i: Screen) -> @location(0) vec2f {
    let w = to_water(looking(i.uv));
    var near = 1e9;
    var under = 0.0;
    var count = 0.0;
    for (var k = 0; k < 4; k++) {
        let f = as_far(textureLoad(depth_4, vec2i(i.clip.xy), k));
        near = min(near, f);
        if (f > w) { under += f; count += 1.0; }
    }
    return vec2f(select(near, under / count, count > 0.0), count * 0.25);
}
@fragment
fn fs_far(i: Screen) -> @location(0) vec2f {
    let f = as_far(textureLoad(depth_1, vec2i(i.clip.xy), 0));
    return vec2f(f, select(0.0, 1.0, f > to_water(looking(i.uv))));
}

// What stands around the water where the screen doesn't show it: crowns with the sky between them.
fn woods_beyond(r: vec3f) -> vec3f {
    let a = atan2(r.y, r.x);
    let up = max(r.z, 0.0);
    let q = vec2f(a * 5.0, up * 6.0);
    let crowns = noise(q) * 0.55 + noise(q * 2.7 + 7.0) * 0.30 + noise(q * 7.0 + 3.0) * 0.15;
    let shut = smoothstep(0.36, 0.60, crowns + 0.40 - up * 0.75);
    let stems = smoothstep(0.55, 0.75, noise(vec2f(a * 42.0, up * 0.8))) * (1.0 - smoothstep(0.2, 0.6, up));
    let leaf = mix(vec3f(0.050, 0.042, 0.028), vec3f(0.14, 0.075, 0.032), noise(q * 1.7 + 31.0)) * (1.0 - 0.45 * stems);
    let sky_ = sky(normalize(vec3f(r.xy, up * 0.8 + 0.05)));
    return mix(sky_ * 0.9, leaf * (g.sky_color.rgb * 0.9 + g.sun_color.rgb * 0.16) + sky_ * 0.08, shut * 0.9);
}
fn on_screen(p: vec3f) -> vec3f {
    let c = g.view_proj * vec4f(p, 1.0);
    return vec3f(c.xy / c.w * vec2f(0.5, -0.5) + 0.5, c.w);
}
fn mirror(p: vec3f, r: vec3f, pixel: vec2f) -> vec3f {
    let size = vec2f(textureDimensions(far_map));
    let other = woods_beyond(r);
    let start = fract(52.9829189 * fract(dot(floor(pixel), vec2f(0.06711056, 0.00583715))));
    var last = 0.0;
    var q = vec3f(0.0);
    let first = 3.0 + distance(p, g.eye.xyz) * 0.012;
    let grow = pow(5000.0 / first, 1.0 / f32(MIRROR));
    var t = first * mix(1.0, grow, start);
    for (var k = 0; k < MIRROR; k++) {
        q = on_screen(p + r * t);
        if (q.z < 3.0 || any(q.xy < vec2f(0.0)) || any(q.xy > vec2f(1.0))) { break; }
        let f = textureLoad(far_map, vec2i(q.xy * size), 0).x;
        if (q.z > f && q.z - f < (t - last) * 1.3 + 10.0) {
            var a = last;
            var b = t;
            for (var m = 0; m < 5; m++) {
                let c = (a + b) * 0.5;
                q = on_screen(p + r * c);
                if (q.z > textureLoad(far_map, vec2i(q.xy * size), 0).x) { b = c; } else { a = c; }
            }
            let edge = min(q.xy, 1.0 - q.xy);
            return mix(other, textureSampleLevel(behind, behind_smp, q.xy, 0.0).rgb, smoothstep(0.0, 0.10, edge.x) * smoothstep(0.0, 0.10, edge.y));
        }
        last = t;
        t *= grow;
    }
    // Nothing before the sky, if that is on the screen.
    q = on_screen(p + r * 60000.0);
    let edge = min(q.xy, 1.0 - q.xy);
    if (q.z > 3.0 && edge.x > 0.0 && edge.y > 0.0) {
        let s = textureSampleLevel(behind, behind_smp, q.xy, 0.0);
        return mix(other, s.rgb, smoothstep(0.0, 0.10, edge.x) * smoothstep(0.0, 0.10, edge.y) * (1.0 - smoothstep(0.1, 0.5, s.a)));
    }
    return other;
}
fn afloat(p: vec2f, which: f32, dx: vec2f, dy: vec2f) -> vec4f {
    let layer = i32(g.water.y + which + 0.5);
    let turn = mat2x2f(0.616, 0.788, -0.788, 0.616);
    let a = textureSampleGrad(pictures, smp, p / 16.0, layer, dx / 16.0, dy / 16.0);
    let b = textureSampleGrad(pictures, smp, turn * p / 19.0 + 0.4, layer, turn * dx / 19.0, turn * dy / 19.0);
    return mix(a, b, smoothstep(0.40, 0.60, noise(p / 27.0)));
}
@fragment
fn fs_water(i: Screen) -> @location(0) vec4f {
    let d = looking(i.uv);
    let t = (g.water.x - g.eye.z) / min(d.z, -0.0002);
    let p = vec3f(g.eye.xy + d.xy * t, g.water.x);
    let dx = dpdx(p.xy);
    let dy = dpdy(p.xy);
    let seen = textureLoad(far_map, vec2i(i.clip.xy), 0).xy;
    if (seen.y <= 0.0 || d.z > -0.0002) { discard; }
    let w = (g.view_proj * vec4f(p, 1.0)).w;
    // How much water is between the surface and what is below it.
    let deep = max(seen.x / w - 1.0, 0.0) * t;
    let wide = max(length(dx), length(dy));
    // Hardly a ripple: the water stands. Rain stirs it.
    let time = g.eye.w;
    let s = p.xy / 13.0 + vec2f(time * 0.16, time * 0.10);
    let s2 = p.xy / 4.1 - vec2f(time * 0.21, time * 0.13);
    let e = 0.35;
    var wave = vec2f(noise(s + vec2f(e, 0.0)) - noise(s - vec2f(e, 0.0)), noise(s + vec2f(0.0, e)) - noise(s - vec2f(0.0, e))) * 0.020
        + vec2f(noise(s2 + vec2f(e, 0.0)) - noise(s2 - vec2f(e, 0.0)), noise(s2 + vec2f(0.0, e)) - noise(s2 - vec2f(0.0, e))) * 0.011 * (1.0 + 7.0 * g.weather.x);
    wave *= (0.35 + 1.1 * noise(p.xy / 210.0 + vec2f(time * 0.02, 0.0))) * (1.0 - smoothstep(1.5, 9.0, wide));
    let n = normalize(vec3f(-wave, 1.0));
    var r = reflect(d, n);
    r.z = max(r.z, 0.004);
    r = normalize(r);
    let lit = sunlight(p, vec3f(0.0, 0.0, 1.0), i.clip.xy);
    let day = g.sky_color.rgb * 0.8 + g.horizon.rgb * 0.3 + g.sun_color.rgb * 0.30 * lit;

    // Water the colour of tea: what is below shows only where it is shallow.
    let uv = i.uv + wave * vec2f(1.0, -1.0) * min(deep * 0.05, 1.0) * 0.5;
    let bed = textureSampleLevel(behind, behind_smp, uv, 0.0).rgb;
    let passes = exp(-deep * vec3f(0.050, 0.082, 0.150));
    let below = bed * passes * 0.85 + vec3f(0.017, 0.0135, 0.0065) * day * (1.0 - passes);
    let slant = 0.03 + 0.97 * pow(1.0 - clamp(dot(-d, n), 0.0, 1.0), 4.2);
    var c = mix(below, mirror(p, r, i.clip.xy) * vec3f(0.80, 0.78, 0.74), slant);
    c += g.sun_color.rgb * lit * 5.0 * pow(max(dot(r, g.sun.xyz), 0.0), 420.0) * slant;

    // Duckweed keeps to calm places near the shore and between the trunks, needles drift farther out.
    let bottom = g.water.x - ground(p.xy);
    let calm = 1.0 - smoothstep(6.0, 20.0, bottom);
    let big = noise(p.xy / 330.0 + 5.0) * 0.55 + noise(p.xy / 96.0 + vec2f(time * 0.0015, 3.0)) * 0.30 + noise(p.xy / 23.0) * 0.15;
    let weed = big + 0.12 * calm - 0.10;
    let straw = noise(p.xy / 210.0 + 41.0) * 0.5 + noise(p.xy / 57.0 + 17.0) * 0.32 + noise(p.xy / 15.0 + 3.0) * 0.18 + 0.10 * calm;
    var on = vec4f(0.0);
    let thin = smoothstep(0.47, 0.53, weed);
    let thick = smoothstep(0.545, 0.60, weed);
    if (thin > 0.0) {
        on = afloat(p.xy, 2.0, dx, dy);
        on.a *= thin;
        if (thick > 0.0) { let q = afloat(p.xy, 0.0, dx, dy); on = mix(on, q, thick); }
    }
    let lies = smoothstep(0.55, 0.64, straw) * (1.0 - thick);
    if (lies > 0.0) {
        let q = afloat(p.xy + 7.0, select(1.0, 3.0, straw > 0.66), dx, dy);
        let k = q.a * lies;
        on = vec4f(mix(on.rgb, q.rgb, k / max(k + on.a * (1.0 - k), 1e-4)), k + on.a * (1.0 - k));
    }
    if (on.a > 0.0) {
        var f = mix(vec3f(brightness(on.rgb)), on.rgb, 0.66) * vec3f(0.80, 0.80, 0.62);
        let up = vec3f(0.0, 0.0, 1.0);
        f *= g.sun_color.rgb * lit * max(g.sun.z, 0.0) * 1.1 + g.sky_color.rgb * 0.95 + vec3f(0.12, 0.11, 0.08);
        // Far away one looks at their edges, and sees less of the water between them.
        c = mix(c, f, on.a * (1.0 - 0.45 * pow(1.0 - max(-d.z, 0.0), 6.0)));
    }
    // Mist drifts low over it.
    let drift_ = fbm(p.xy / 420.0 + vec2f(time * 0.012, time * 0.006));
    let mist = (1.0 - exp(-max(t - 160.0, 0.0) * 0.00022 * smoothstep(0.25, 0.75, drift_))) * 0.45;
    c = mix(c, sky(normalize(vec3f(d.xy, 0.05))) * 0.92, mist);
    return vec4f(fog(c, p), seen.y * smoothstep(0.0, 0.5, deep));
}

@group(1) @binding(0) var frame: texture_2d<f32>;
@group(1) @binding(1) var frame_smp: sampler;

fn film(x: vec3f) -> vec3f {
    return clamp(x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14), vec3f(0.0), vec3f(1.0));
}
// Blends along edges: the difference between the corners around a pixel says which way they run.
fn smoothed(uv: vec2f, pixel: vec2f) -> vec3f {
    let at = vec2f(-0.5, 0.5);
    let m = textureSampleLevel(frame, frame_smp, uv, 0.0).rgb;
    let k = array<f32, 5>(
        seen_as(textureSampleLevel(frame, frame_smp, uv + at.xx * pixel, 0.0).rgb), seen_as(textureSampleLevel(frame, frame_smp, uv + at.yx * pixel, 0.0).rgb),
        seen_as(textureSampleLevel(frame, frame_smp, uv + at.xy * pixel, 0.0).rgb), seen_as(textureSampleLevel(frame, frame_smp, uv + at.yy * pixel, 0.0).rgb), seen_as(m));
    let low = min(min(min(k[0], k[1]), min(k[2], k[3])), k[4]);
    let high = max(max(max(k[0], k[1]), max(k[2], k[3])), k[4]);
    if (high - low < max(0.03, high * 0.10)) { return m; }
    var d = vec2f(k[2] + k[3] - k[0] - k[1], k[0] + k[2] - k[1] - k[3]);
    d = clamp(d / (min(abs(d.x), abs(d.y)) + max((k[0] + k[1] + k[2] + k[3]) * 0.03, 0.004)), vec2f(-6.0), vec2f(6.0)) * pixel;
    let a = (textureSampleLevel(frame, frame_smp, uv - d / 6.0, 0.0).rgb + textureSampleLevel(frame, frame_smp, uv + d / 6.0, 0.0).rgb) * 0.5;
    let b = a * 0.5 + (textureSampleLevel(frame, frame_smp, uv - d * 0.5, 0.0).rgb + textureSampleLevel(frame, frame_smp, uv + d * 0.5, 0.0).rgb) * 0.25;
    let l = seen_as(b);
    return select(b, a, l < low || l > high);
}
// How bright the eye finds it on the screen.
fn seen_as(c: vec3f) -> f32 { return sqrt(brightness(film(c * g.sun_at.w))); }
@fragment
fn fs_final(i: Screen) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(frame));
    let wide = vec2f(size.x / size.y, 1.0);
    // Through the scope of the weapon in the hands: enlarged, once the eye is behind it.
    let off = (i.uv - g.lens.xy) * wide / max(g.lens.z, 1e-6);
    let glass = g.lens.z > 0.0 && dot(off, off) < 1.0;
    let clear = g.lens_to.w;
    // At rest one looks at the glass, not through it; that ends soon as it comes up.
    let slanted = length((g.lens.xy - g.lens_to.xy) * wide) / max(g.lens.z, 1e-6);
    let aside = smoothstep(3.0, 4.2, slanted) * (1.0 - smoothstep(0.02, 0.30, clear));
    var uv = i.uv;
    var beside = 0.0;
    if (glass) {
        uv = g.lens_to.xy + (uv - g.lens_to.xy) / mix(1.0, g.lens_to.z, clear);
        // Around the glass is the weapon, which isn't seen through it: it is dark there.
        let by = (uv - g.lens.xy) * wide;
        beside = smoothstep(0.70, 0.96, length(by) / g.lens.z) * clear;
        uv = g.lens.xy + by * min(1.0, g.lens.z * 0.96 / max(length(by), 1e-6)) / wide;
    }
    var c = textureSampleLevel(frame, frame_smp, uv, 0.0).rgb;
    if (SMOOTH && g.mode.x < 0.5) { c = smoothed(uv, 1.0 / size); }
    if (glass && aside > 0.0) {
        // What is seen in it from there is not sharp.
        var soft = c;
        for (var k = 0; k < 12; k++) {
            let a = f32(k) * 2.39996;
            let r = sqrt((f32(k) + 0.5) / 12.0) * 0.016;
            soft += textureSampleLevel(frame, frame_smp, uv + vec2f(cos(a) / wide.x, sin(a)) * r, 0.0).rgb;
        }
        c = mix(c, soft / 13.0, aside);
    }
    if (g.mode.x > 0.5) { return vec4f(c, 1.0); }
    // Bright things bleed a little.
    var bloom = vec3f(0.0);
    for (var k = 0; k < BLOOM; k++) {
        let a = f32(k) * 2.39996;
        let r = sqrt((f32(k) + 0.5) / f32(BLOOM)) * 0.022;
        let s = textureSampleLevel(frame, frame_smp, uv + vec2f(cos(a), sin(a) * size.x / size.y) * r, 0.0).rgb;
        // In its own color: snow is only a little blue.
        let much = brightness(min(s, vec3f(6.0)));
        bloom += min(s, vec3f(6.0)) * max(much - 0.95, 0.0) / max(much, 0.001);
    }
    c += bloom / f32(BLOOM) * 0.35;
    if (g.sun_at.z > 0.0) {
        let step_ = (g.sun_at.xy - i.uv) / f32(SHAFTS);
        var at = i.uv + step_ * hash(i.clip.xy);
        var shafts = 0.0;
        var w = 1.0;
        for (var k = 0; k < SHAFTS; k++) {
            if (any(at < vec2f(0.0)) || any(at > vec2f(1.0))) { break; }
            shafts += (1.0 - textureSampleLevel(frame, frame_smp, at, 0.0).a) * w;
            w *= pow(0.96, 40.0 / f32(SHAFTS));
            at += step_;
        }
        let near = exp(-distance(i.uv * vec2f(size.x / size.y, 1.0), g.sun_at.xy * vec2f(size.x / size.y, 1.0)) * 1.6);
        c += g.sun_color.rgb * shafts / f32(SHAFTS) * near * 0.16 * g.sun_at.z;
    }
    if (glass) {
        // The eye is a little to the side: the dark of the tube comes in from there.
        let side = length(off + (g.lens.xy - g.lens_to.xy) * wide / g.lens.z * 0.8);
        let edge = 1.0 - 0.75 * smoothstep(0.80, 1.0, length(off));
        c *= edge * mix(mix(0.62, 0.26, aside) * (1.0 - smoothstep(0.75, 1.9, side)) + 0.05, 1.0 - smoothstep(0.86, 1.05, side) * 0.7, clear);
        c *= 1.0 - beside * 0.97;
        // From behind and aside one looks at the inside of the eyepiece, with the glass deep in it.
        c *= 1.0 - aside * 0.93 * smoothstep(0.76, 0.81, length(off + vec2f(0.03, 0.0)));
        // Deep in it, darker towards the bottom, with a soft glint of the sky.
        c *= 1.0 - aside * (0.35 + 0.35 * smoothstep(-0.5, 0.6, off.y));
        c += aside * g.sky_color.rgb * 0.09 * exp(-dot(off - vec2f(-0.22, -0.30), (off - vec2f(-0.22, -0.30)) * vec2f(14.0, 5.0)));
        c += g.sky_color.rgb * vec3f(0.020, 0.028, 0.040) * (1.0 - clear) * smoothstep(0.2, 1.0, 0.5 - off.y * 0.5);
        // The cross is as in the view through the scope.
        let q = abs((i.uv - g.lens_to.xy) * wide) / g.lens.z;
        let pixel = 1.0 / size.y / g.lens.z;
        let thick = max(select(0.0016, 0.0069, max(q.x, q.y) > 0.38), pixel * 0.5);
        c *= 1.0 - clear * 0.94 * (1.0 - smoothstep(thick - pixel * 0.6, thick + pixel * 0.6, min(q.x, q.y)));
    }
    c = film(c * g.sun_at.w);
    let grey = brightness(c);
    c = mix(vec3f(grey), c, 1.08);
    let e = i.uv - 0.5;
    c *= 1.0 - dot(e, e) * 0.45;
    return vec4f(c + (hash(i.clip.xy) - 0.5) / 255.0, 1.0);
}

// ---- The weapon in the hands

struct Part {
    place: mat4x4f, // before the eye
    other: vec4f,   // how much of the second pose, brightness of a shot
};
struct Held {
    clip: mat4x4f,
    world: mat4x4f, // from before the eye
    sun: mat4x4f,   // to its own shadows
    parts: array<Part, 40>,
};
@group(3) @binding(0) var<storage, read> held: Held;
@group(3) @binding(1) var cloth: texture_2d_array<f32>;
@group(3) @binding(2) var own_shadow: texture_depth_2d;

struct HeldCorner {
    @location(0) pos: vec3f,
    @location(1) normal: vec4f, // w: how open it lies
    @location(2) uv: vec2f,
    @location(3) rest: vec4i,   // w: stuff
    @location(4) pos2: vec3f,
    @location(5) normal2: vec4f,
};
struct Grip {
    @builtin(position) clip: vec4f,
    @location(0) p: vec3f,
    @location(1) n: vec3f,
    @location(2) rest: vec3f,
    @location(3) open: f32,
    @location(4) @interpolate(flat) stuff: u32,
    @location(5) own: vec3f, // in its own shadows
    @location(6) @interpolate(flat) turn0: vec3f, // how the part is turned
    @location(7) @interpolate(flat) turn1: vec3f,
    @location(8) @interpolate(flat) turn2: vec3f,
    @location(9) @interpolate(flat) burst: f32,
    @location(10) at: vec3f, // on the screen, before the division by z
};

@vertex
fn vs_held(i: HeldCorner, @builtin(instance_index) which: u32) -> Grip {
    let part = held.parts[which];
    let q = part.place * vec4f(mix(i.pos, i.pos2, part.other.x), 1.0);
    var o: Grip;
    let whole = held.world * part.place;
    o.p = (held.world * q).xyz;
    o.n = (whole * vec4f(mix(i.normal.xyz, i.normal2.xyz, part.other.x), 0.0)).xyz;
    o.rest = vec3f(i.rest.xyz) / 32767.0;
    o.open = i.normal.w;
    o.stuff = u32(i.rest.w);
    let s = held.sun * q;
    o.own = vec3f(s.xy * vec2f(0.5, -0.5) + 0.5, s.z);
    o.turn0 = whole[0].xyz;
    o.turn1 = whole[1].xyz;
    o.turn2 = whole[2].xyz;
    o.burst = part.other.y;
    // In front of everything else.
    o.clip = held.clip * q;
    o.at = o.clip.xyw;
    o.clip.z *= 0.04;
    return o;
}
@vertex
fn vs_held_shadow(i: HeldCorner, @builtin(instance_index) which: u32) -> @builtin(position) vec4f {
    let part = held.parts[which];
    // The burst of a shot throws none.
    if (i.rest.w == 15) { return vec4f(2.0, 2.0, 2.0, 1.0); }
    return held.sun * part.place * vec4f(mix(i.pos, i.pos2, part.other.x), 1.0);
}

// Color and roughness, and how much of a metal each is, in the order of STUFF in weapons_blender.py.
const STUFF = array<vec4f, 31>(
    vec4f(0.080, 0.083, 0.089, 0.24), vec4f(0.030, 0.030, 0.031, 0.42), vec4f(0.42, 0.42, 0.41, 0.28), vec4f(0.55, 0.55, 0.54, 0.24), vec4f(0.72, 0.47, 0.17, 0.28),
    vec4f(0.16, 0.155, 0.15, 0.42), vec4f(0.215, 0.078, 0.030, 0.50), vec4f(0.36, 0.165, 0.060, 0.30), vec4f(0.075, 0.080, 0.045, 0.6), vec4f(0.45, 0.022, 0.018, 0.42),
    vec4f(0.75, 0.74, 0.68, 0.5), vec4f(0.05, 0.047, 0.040, 0.7), vec4f(0.22, 0.22, 0.23, 0.5), vec4f(0.20, 0.105, 0.055, 0.26), vec4f(0.003, 0.003, 0.003, 0.9),
    vec4f(1.0, 0.62, 0.24, 1.0), vec4f(0.004, 0.007, 0.011, 0.06), vec4f(0.80, 0.76, 0.73, 0.85), vec4f(0.9, 0.9, 0.9, 0.85), vec4f(0.022, 0.022, 0.022, 0.75),
    vec4f(0.9, 0.05, 0.02, 0.4), vec4f(0.10, 0.85, 0.08, 0.4), vec4f(0.165, 0.060, 0.024, 0.52), vec4f(0.022, 0.022, 0.023, 0.55), vec4f(0.026, 0.026, 0.027, 0.55),
    vec4f(0.020, 0.020, 0.022, 0.35), vec4f(0.85, 0.62, 0.02, 0.45), vec4f(0.62, 0.60, 0.52, 0.48), vec4f(0.2, 0.08, 0.03, 0.26),
    vec4f(0.50, 0.41, 0.26, 0.30), vec4f(0.30, 0.13, 0.045, 0.28));
const METAL = array<f32, 31>(1.0, 0.25, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);

fn noise3(p: vec3f) -> f32 {
    let z = floor(p.z);
    let f = p.z - z;
    let shift = vec2f(37.0, 17.0);
    return mix(noise(p.xy + z * shift), noise(p.xy + (z + 1.0) * shift), f * f * (3.0 - 2.0 * f));
}

// What a smooth thing mirrors: the sky, a dark line of trees, and the ground.
fn mirrored(r: vec3f, rough: f32) -> vec3f {
    let earth = g.horizon.rgb * mix(vec3f(0.16, 0.14, 0.10), vec3f(0.72, 0.74, 0.78), g.mode.y);
    let above = mix(sky(normalize(vec3f(r.xy, max(r.z, 0.02)))), g.sky_color.rgb * 0.8 + g.horizon.rgb * 0.25, rough);
    let blur = 0.06 + rough * 0.7;
    let trees = 0.45 * (1.0 - smoothstep(0.10, 0.34 + rough * 0.4, abs(r.z - 0.06)));
    return mix(earth, above, smoothstep(-blur, blur, r.z)) * (1.0 - trees);
}

fn shadowed(at: vec3f, pixel: vec2f) -> f32 {
    let turn = hash(pixel + 7.0) * 6.283;
    var s = 0.0;
    for (var k = 0; k < TAPS; k++) {
        let a = f32(k) * 2.39996 + turn;
        let r = sqrt((f32(k) + 0.5) / f32(TAPS)) * 2.6 / 2048.0;
        s += textureSampleCompareLevel(own_shadow, shadow_smp, at.xy + r * vec2f(cos(a), sin(a)), at.z - 0.0012);
    }
    return s / f32(TAPS);
}

fn wood(q: vec3f, dark: vec3f, light: vec3f) -> vec3f {
    // Growth rings cut along: broad wavy bands that run with the stock, and fine streaks and pores.
    let bend = noise3(vec3f(q.y * 5.0, q.z * 16.0, q.x * 16.0)) + 0.4 * noise3(vec3f(q.y * 13.0, q.z * 45.0, q.x * 45.0));
    let across = q.z + q.x * 0.35 + bend * 0.034;
    let rings = noise(vec2f(across * 150.0, q.y * 2.5));
    let streaks = noise(vec2f(across * 480.0, q.y * 7.0));
    let fibre = noise(vec2f((q.z + q.x * 0.8) * 1700.0, q.y * 45.0));
    let t = 0.30 + rings * 0.38 + streaks * 0.22 + noise3(q * vec3f(30.0, 7.0, 30.0)) * 0.20 - 0.10;
    return mix(dark, light, clamp(t, 0.0, 1.0)) * (0.80 + 0.26 * smoothstep(0.12, 0.5, fibre));
}

@fragment
fn fs_held(i: Grip, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    if (g.lens.z > 0.0) {
        // Behind the scope's glass is what one sees through it: see `fs_final`.
        let k = vec2f(held.clip[0].x, held.clip[2].y);
        let here = i.at.xy / i.at.z;
        let middle = (g.lens.xy - 0.5) * vec2f(2.0, -2.0);
        let far = (here - middle) * vec2f(k.y / k.x, 1.0) * 0.5;
        // To the right, up and ahead of the eye.
        let from_glass = i.at.z * vec3f(here / k, 1.0) - g.lens.w * vec3f(middle / k, 1.0);
        let axis = vec3f((g.lens_to.xy - 0.5) * vec2f(2.0, -2.0) / k, 1.0);
        if (length(far) < g.lens.z && dot(from_glass, axis) > -0.0003) { discard; }
    }
    let kind = i.stuff;
    var s = STUFF[kind];
    let metal = METAL[kind];
    let q = i.rest;
    let turn = mat3x3f(i.turn0, i.turn1, i.turn2);
    let v = normalize(g.eye.xyz - i.p);
    var n = normalize(i.n);
    if (kind == 15u) {
        return vec4f(s.rgb * 9.0 * i.burst, 1.0);
    }
    var c = s.rgb;
    var rough = s.w;
    var bump = vec3f(0.0);
    if (kind == 6u || kind == 22u) { c = wood(q, vec3f(0.016, 0.0075, 0.005), vec3f(0.185, 0.078, 0.036)); }
    if (kind == 7u) { c = wood(q, vec3f(0.14, 0.050, 0.014), vec3f(0.42, 0.20, 0.070)) * (0.85 + 0.3 * sin(q.y * 520.0 + 5.0 * noise3(q * 60.0))); }
    if (kind == 28u) {
        // Curly maple, stained red: dark and light stripes across the grain.
        let curl = sin(q.y * 430.0 + 7.0 * noise3(q * vec3f(38.0, 14.0, 38.0)) + 3.0 * noise3(q * 130.0));
        c = wood(q, vec3f(0.085, 0.022, 0.007), vec3f(0.30, 0.100, 0.028)) * (0.80 + 0.30 * curl * noise3(q * 22.0 + 4.0));
    }
    if (kind == 30u) { c = wood(q, vec3f(0.150, 0.052, 0.015), vec3f(0.40, 0.175, 0.058)); }
    if (kind == 29u) { c = s.rgb * (0.7 + 0.5 * noise3(q * vec3f(40.0, 12.0, 40.0))); }
    if (kind == 13u) { c = wood(q, vec3f(0.050, 0.018, 0.008), vec3f(0.155, 0.062, 0.026)); }
    if (kind == 22u || kind == 23u) {
        // Checkering: two sets of lines across each other.
        let u = vec2f(q.y + q.z * 1.7, q.y - q.z * 1.7) * 400.0;
        let w = abs(fract(u) - 0.5) * 2.0;
        let far = clamp(fwidth(u.x) * 1.6, 0.0, 1.0);
        let line = min(1.0 - w.x, 1.0 - w.y);
        c *= mix(mix(0.20, 1.15, smoothstep(0.0, 0.50, line)), 0.7, far);
        bump = vec3f(0.0, sign(fract(u.x) - 0.5) + sign(fract(u.y) - 0.5), sign(fract(u.x) - 0.5) - sign(fract(u.y) - 0.5)) * 0.22 * (1.0 - far);
    }
    if (kind == 17u || kind == 18u || kind == 27u) {
        // Printed cloth, seen from whichever side it faces most.
        let m = normalize(cross(dpdx(q), dpdy(q)) + vec3f(1e-9));
        let w = pow(abs(m), vec3f(5.0)) + 1e-4;
        let k = select(select(3.6, 6.5, kind == 27u), 3.4, kind == 17u);
        let a = textureSample(cloth, smp, q.yz * k + 0.31, 0).rgb;
        let b = textureSample(cloth, smp, q.yx * k + 0.57, 0).rgb;
        let d = textureSample(cloth, smp, q.xz * k, 0).rgb;
        c = (a * w.x + b * w.z + d * w.y) / (w.x + w.y + w.z);
        // Washed often: less green and orange. The gloves are of plainer, brown cloth.
        if (kind != 27u) { c = mix(dot(c, vec3f(0.3, 0.6, 0.1)) * vec3f(1.16, 0.98, 0.76), c, select(0.38, 0.30, kind == 17u)); }
        // Its leaves are faded into the bark.
        if (kind == 18u) { c = mix(vec3f(0.150, 0.124, 0.092), c, 0.72); }
        if (kind == 17u) { c = mix(vec3f(0.150, 0.124, 0.092), c, 0.75) * 1.15; }
        // How the pieces are sewn together, on the open hand: see weapons_hands.py.
        let u = q / 1.12;
        if (kind == 17u) {
            // The inner side and the tips of the thumb and fingers are of plain cloth.
            let tip = max(u.y - 0.150, dot(u - vec3f(-0.030, 0.050, -0.013), vec3f(-0.62, 0.78, 0.0)) - 0.052 - 9.0 * step(-0.045, u.x));
            let plain = max(smoothstep(-0.0060, -0.0068, u.z), smoothstep(0.0, 0.0008, tip));
            let blot = noise3(u * 34.0 + 3.0) * 0.65 + noise3(u * 90.0) * 0.35;
            c = mix(c, vec3f(0.040, 0.034, 0.028), 0.60 * smoothstep(0.52, 0.60, blot));
            c = mix(c, vec3f(0.215, 0.140, 0.082), 0.45 * smoothstep(0.40, 0.32, blot));
            c = mix(c, vec3f(0.098, 0.084, 0.060), max(plain * 0.45, smoothstep(0.0, 0.0008, tip) * 0.85));
            c *= 1.0 - 0.65 * exp(-pow(min(min(abs(u.z + 0.0064), abs(tip)), abs(u.y - 0.006)) / 0.0006, 2.0));
        }
        if (kind == 18u) {
            // A cuff with a plain tab, and a long seam up the arm.
            let a = atan2(u.z, u.x);
            let back = -0.016 - u.y;
            let edge = max(abs(back - 0.0255) - 0.0150, (abs(a + 2.33) - 0.72) * 0.045);
            c = mix(c, vec3f(0.112, 0.098, 0.060) * (0.7 + 0.6 * noise3(q * 900.0)), 0.9 * smoothstep(0.0, -0.0006, edge));
            var seam = min(abs(edge), min(abs(back - 0.0480), abs(back - 0.0050)));
            if (back > 0.048) { seam = min(seam, abs(a + 1.25 + 0.35 * sin(back * 9.0)) * 0.06); }
            c *= 1.0 - 0.6 * exp(-pow(seam / 0.0006, 2.0));
        }
        c = max(c, vec3f(0.012)) * s.rgb;
        let weave = q * 1900.0;
        // The same print on something hard has no threads.
        let near = select(1.0 - clamp(fwidth(weave.y + weave.z) * 0.5, 0.0, 1.0), 0.0, kind == 27u);
        c *= 1.0 + (sin(weave.y + weave.x) * sin(weave.z + weave.x) * 0.22 + noise3(q * 700.0) * 0.3 - 0.15) * near;
        if (kind == 17u) {
            // The gloves are of ribbed cloth, and creased where they are worn.
            let rib = (u.x * 0.8 + u.y + u.z * 0.6) * 2600.0;
            c *= 1.0 + 0.26 * sin(rib) * (1.0 - clamp(fwidth(rib) * 0.45, 0.0, 1.0));
            let crease = abs(noise3(u * vec3f(95.0, 60.0, 95.0)) - 0.5);
            c *= 1.0 - 0.13 * (1.0 - smoothstep(0.0, 0.030, crease));
        }
        bump = (vec3f(noise3(q * 260.0), noise3(q * 260.0 + 9.0), noise3(q * 260.0 + 21.0)) - 0.5) * select(0.28, 0.0, kind == 27u);
    } else if (kind != 16u) {
        // Nothing that is used stays perfectly even.
        let worn = noise3(q * vec3f(60.0, 25.0, 60.0)) * 0.6 + noise3(q * 420.0) * 0.4;
        rough = clamp(rough * (0.72 + 0.56 * worn), 0.05, 1.0);
        if (kind == 1u || kind == 24u || kind == 19u) { bump = (vec3f(noise3(q * 2600.0), noise3(q * 2600.0 + 9.0), noise3(q * 2600.0 + 21.0)) - 0.5) * 0.05; }
    }
    n = normalize(n + turn * bump / METRE);
    if (dot(n, v) < 0.0) { n = normalize(n - v * dot(n, v) * 1.02); }

    let open = i.open * i.open * 0.35 + i.open * 0.65;
    let lit = sunlight(i.p, n, i.clip.xy) * shadowed(i.own, i.clip.xy);
    let l = g.sun.xyz;
    let h = normalize(v + l);
    let nl = max(dot(n, l), 0.0);
    let nv = max(dot(n, v), 0.02);
    let nh = max(dot(n, h), 0.0);
    let base = mix(vec3f(0.04), c, metal);
    let flat_ = c * (1.0 - metal);
    let a2 = pow(max(rough, 0.09), 4.0);
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let k = (rough + 1.0) * (rough + 1.0) / 8.0;
    var gloss = min(a2 / (d * d) / (4.0 * (nl * (1.0 - k) + k) * (nv * (1.0 - k) + k)), 60.0) * (base + (1.0 - base) * pow(1.0 - max(dot(h, v), 0.0), 5.0));
    // Oil in the wood, not varnish on it.
    gloss *= select(1.0, 0.3, kind == 6u || kind == 22u);
    // Cloth is lit a little around its edges.
    let soft = select(0.0, 0.25, kind == 17u || kind == 18u);
    var light = g.sun_color.rgb * lit * (flat_ * mix(nl, nl * 0.8 + 0.2, soft) + gloss * nl);
    // From all around: the sky, and the ground's glow from below.
    let earth = g.horizon.rgb * mix(vec3f(0.26, 0.23, 0.17), vec3f(0.80, 0.82, 0.86), g.mode.y);
    light += flat_ * mix(earth, g.sky_color.rgb * 0.95 + g.horizon.rgb * 0.15, n.z * 0.5 + 0.5) * open;
    let r4 = rough * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04);
    let a004 = min(r4.x * r4.x, exp2(-9.28 * nv)) * r4.x + r4.y;
    let part = vec2f(-1.04, 1.04) * a004 + r4.zw;
    let shine = clamp(pow(nv + open, 1.0 + rough * 2.0) - 1.0 + open, 0.0, 1.0);
    // Blackened steel mirrors hardly any color.
    var around = mirrored(reflect(-v, n), rough);
    if (kind < 2u) { around = brightness(around) * vec3f(1.03, 1.0, 0.96); }
    // Cloth and oiled wood take the light of the sky in rather than mirror it.
    if (kind == 17u || kind == 18u) { around *= 0.3; }
    if (kind == 6u || kind == 22u) { around *= 0.55; }
    light += around * (base * part.x + part.y) * shine;
    if (kind == 16u) {
        // Coated glass: blue and green at a slant.
        light = light * vec3f(0.55, 0.95, 1.25) + vec3f(0.004, 0.010, 0.022) * pow(1.0 - nv, 2.0) * 8.0;
    }
    if (kind == 20u || kind == 21u || kind == 26u) { light += c * (g.sky_color.rgb + g.horizon.rgb) * 0.8; }
    // A thin line that is far brighter than the rest would show many times over in the glow.
    let most = max(light.r, max(light.g, light.b));
    if (most > 0.9) { light *= (0.9 + 0.7 * (1.0 - exp((0.9 - most) / 0.7))) / most; }
    light += c * vec3f(9.0, 5.0, 1.9) * i.burst * 0.25 * open;
    return vec4f(light, 1.0);
}
const METRE: f32 = 26.24672;
