struct Screen { size: vec4f }
@group(0) @binding(0) var<uniform> screen: Screen;
@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var smoothly: sampler;

struct Out {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
    @location(2) @interpolate(flat) mode: f32,
    @location(3) px: vec2f,
    /// From the middle, before it is turned; half its size; and what each shape needs.
    @location(4) off: vec2f,
    @location(5) @interpolate(flat) half: vec2f,
    @location(6) @interpolate(flat) more: vec2f,
    @location(7) @interpolate(flat) edge: vec4f,
}

@vertex
fn vs(@builtin(vertex_index) i: u32, @location(0) rect: vec4f, @location(1) uv: vec4f, @location(2) color: vec4f, @location(3) more: vec4f) -> Out {
    let c = vec2f(f32(i & 1u), f32(i >> 1u));
    let px = mix(rect.xy, rect.zw, c);
    // Turned around its middle.
    let middle = (rect.xy + rect.zw) * 0.5;
    let d = px - middle;
    let s = sin(more.y);
    let k = cos(more.y);
    let at = middle + vec2f(d.x * k - d.y * s, d.x * s + d.y * k);
    var o: Out;
    o.at = vec4f(at / screen.size.xy * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    o.uv = mix(uv.xy, uv.zw, c);
    o.color = color;
    o.mode = more.x;
    o.px = px;
    o.off = d;
    o.half = (rect.zw - rect.xy) * 0.5;
    o.more = more.zw;
    o.edge = uv;
    return o;
}

fn spline(f: f32) -> vec4f {
    let g = 1.0 - f;
    return vec4f(g * g * g, 4.0 - 6.0 * f * f + 3.0 * f * f * f, 4.0 - 6.0 * g * g + 3.0 * g * g * g, f * f * f) / 6.0;
}

/// Smooth when enlarged a lot, and with firm edges.
fn enlarged(uv: vec2f) -> vec4f {
    let size = vec2f(textureDimensions(picture));
    let p = uv * size - 0.5;
    let base = floor(p);
    let wx = spline(p.x - base.x);
    let wy = spline(p.y - base.y);
    var soft = vec4f(0.0);
    for (var y = 0; y < 4; y++) {
        for (var x = 0; x < 4; x++) {
            let at = clamp(vec2i(base) + vec2i(x - 1, y - 1), vec2i(0), vec2i(size) - 1);
            soft += textureLoad(picture, at, 0) * wx[x] * wy[y];
        }
    }
    // The spline alone is too soft: a little of what it took away is added again.
    let plain = textureSampleLevel(picture, smoothly, uv, 0.0);
    let sharp = max(soft + (plain - soft) * 0.9, vec4f(0.0));
    let cover = smoothstep(0.3, 0.7, soft.a);
    return vec4f(sharp.rgb / max(sharp.a, 0.05) * cover, cover);
}

/// A picture drawn smaller than it is.
fn small(uv: vec2f, wide: vec2f) -> vec4f {
    var c = vec4f(0.0);
    for (var y = 0; y < 4; y++) {
        for (var x = 0; x < 4; x++) {
            c += textureSampleLevel(picture, smoothly, uv + (vec2f(f32(x), f32(y)) - 1.5) * 0.25 * wide, 0.0);
        }
    }
    return c / 16.0;
}

/// How much of a pixel is inside, by how far it is from the edge.
fn cover(far: f32) -> f32 {
    return clamp(0.5 - far, 0.0, 1.0);
}

/// How far it is to the line between two points.
fn beside(p: vec2f, a: vec2f, b: vec2f) -> f32 {
    let d = b - a;
    return length(p - a - d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0));
}

fn shape(i: Out) -> vec4f {
    let p = i.off;
    if i.mode < 6.5 {
        // Round corners, and an edge in another colour.
        let q = abs(p) - i.half + i.more.x;
        let far = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - i.more.x;
        let all = cover(far);
        let inner = select(all, cover(far + i.more.y), i.more.y > 0.0);
        let fill = i.color.a * inner;
        let line = i.edge.a * (all - inner);
        return vec4f(i.color.rgb * fill + i.edge.rgb * line, fill + line);
    }
    if i.mode < 7.5 {
        // A round piece of a map, darker at the edge.
        let far = length(p) / i.half.x;
        let c = small(i.uv, (i.edge.zw - i.edge.xy) / (i.half * 2.0));
        let a = cover(length(p) - i.half.x) * 0.94;
        return vec4f(c.rgb * (1.0 - 0.45 * smoothstep(0.6, 1.0, far)) * a, a);
    }
    if i.mode < 8.5 {
        // The ends fade.
        let a = i.color.a * (1.0 - smoothstep(0.55, 1.0, abs(p.x) / i.half.x));
        return vec4f(i.color.rgb * a, a);
    }
    if i.mode < 9.5 {
        // An arrowhead that points up: a light edge around the color, and a soft shadow.
        let q = vec2f(abs(p.x), p.y) / i.half.x;
        let tip = vec2f(0.0, -0.66);
        let wing = vec2f(0.50, 0.52);
        let notch = vec2f(0.0, 0.26);
        let outside = max(dot(q - tip, vec2f(wing.y - tip.y, tip.x - wing.x)), dot(q - notch, vec2f(notch.y - wing.y, wing.x)));
        let far = (min(beside(q, tip, wing), beside(q, wing, notch)) * sign(outside) - 0.05) * i.half.x;
        let edge = max(0.13 * i.half.x, 1.3);
        let a = max(cover(far - edge), 0.6 * (1.0 - smoothstep(edge, edge + 0.16 * i.half.x, far)));
        return vec4f(mix(vec3f(0.95) * cover(far - edge), i.color.rgb, cover(far)), a);
    }
    if i.mode < 10.5 {
        // Narrower at the bottom.
        let far = abs(p.x) - (i.half.x - (p.y + i.half.y) * i.more.x);
        let a = i.color.a * cover(far * 0.88);
        return vec4f(i.color.rgb * a, a);
    }
    if i.mode < 11.5 {
        // What is in view, up from the middle.
        let far = length(p) / i.half.x;
        let wide = abs(atan2(p.x, -p.y)) - i.more.x;
        let a = i.color.a * (1.0 - far) * clamp(0.5 - wide * length(p), 0.0, 1.0) * step(far, 1.0) * 1.6;
        return vec4f(i.color.rgb * a, a);
    }
    if i.mode < 12.5 {
        return small(i.uv, 1.0 / (i.half * 2.0)) * vec4f(i.color.rgb, 1.0) * i.color.a;
    }
    return fire(i.uv, i.more.x);
}

fn chance(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

/// Smooth, from -1 to 1.
fn noise(p: vec2f) -> f32 {
    let b = floor(p);
    let f = p - b;
    let k = f * f * (3.0 - 2.0 * f);
    let up = mix(chance(b), chance(b + vec2f(1.0, 0.0)), k.x);
    let down = mix(chance(b + vec2f(0.0, 1.0)), chance(b + vec2f(1.0, 1.0)), k.x);
    return mix(up, down, k.y) * 2.0 - 1.0;
}

/// One of the four parts of the picture of the fire. `p` is in its pixels.
fn part(n: f32, p: vec2f) -> vec3f {
    let size = vec2f(textureDimensions(picture)) * vec2f(0.25, 1.0);
    let q = clamp(p, vec2f(0.5), size - 0.5);
    return textureSampleLevel(picture, smoothly, vec2f((q.x / size.x + n) * 0.25, q.y / size.y), 0.0).rgb;
}

/// The painted flames, moved: the higher, the more. The color, and how much of it.
fn flames(p: vec2f, t: f32, seed: f32) -> vec4f {
    // The log they stand on.
    let base = 230.0 - (p.x - 222.0) * 0.325;
    let up = max(base - p.y, 0.0);
    let h = up / 100.0;
    let free = smoothstep(0.02, 0.75, h);
    // Swirls go up with the hot air, small ones on large ones.
    let one = noise(vec2f(p.x * 0.035 + seed, p.y * 0.030 + t * 2.3));
    let two = noise(vec2f(p.x * 0.085 + seed * 3.0, p.y * 0.060 + t * 4.4));
    let sway = noise(vec2f(t * 0.7, seed)) * 5.0;
    let side = (one * 11.0 + two * 4.5 + sway) * free;
    // Tongues grow and shrink.
    let tall = 1.0 + 0.34 * noise(vec2f(p.x * 0.045 + seed, t * 1.9)) + 0.12 * noise(vec2f(seed, t * 3.7));
    let q = vec2f(p.x + side, 0.0);
    let source = vec2f(q.x, 230.0 - (q.x - 222.0) * 0.325 - up / tall - two * 5.0 * free);
    let hot = part(3.0, source).b;
    // They tear at the top.
    let torn = max(0.0, noise(vec2f(p.x * 0.075 + seed, p.y * 0.050 + t * 3.4))) * smoothstep(0.35, 1.0, h);
    return vec4f(part(1.0, source), clamp(hot * 1.1 - torn * 1.3, 0.0, 1.0));
}

fn fire(uv: vec2f, t: f32) -> vec4f {
    let size = vec2f(textureDimensions(picture)) * vec2f(0.25, 1.0);
    let p = uv * size;
    let places = part(3.0, p);
    var c = part(0.0, p);
    // The whole fire burns brighter and darker, never the same way again.
    let beat = noise(vec2f(t * 1.3, 0.5)) * 0.5 + noise(vec2f(t * 3.1, 7.5)) * 0.32 + noise(vec2f(t * 7.3, 3.5)) * 0.18;
    if places.r > 0.0 {
        let back = flames(p, t * 0.9 + 31.0, 17.3);
        let front = flames(p, t, 0.0);
        // Flames only add light, or their edges would be darker than the wall.
        c += back.rgb * vec3f(1.0, 0.72, 0.5) * back.a * places.r * (0.5 + 0.35 * noise(vec2f(t * 0.8, 9.5)));
        c = max(c, mix(c, front.rgb * (1.0 + 0.12 * beat), front.a * places.r));
        // Sparks.
        for (var n = 0.0; n < 4.0; n += 1.0) {
            let life = t * (0.42 + 0.06 * n) + n * 0.37;
            let id = floor(life) + n * 57.0;
            let age = fract(life);
            let x = 245.0 + 48.0 * chance(vec2f(id, 1.0)) + sin(age * 7.0 + id) * 6.0 - age * 10.0;
            let y = 205.0 - age * (60.0 + 60.0 * chance(vec2f(id, 2.0)));
            let there = step(0.45, chance(vec2f(id, 3.0))) * (1.0 - age) * smoothstep(0.0, 0.1, age);
            c += vec3f(1.0, 0.42, 0.08) * exp(-dot(p - vec2f(x, y), p - vec2f(x, y)) * 0.9) * there * places.r * 1.5;
        }
    }
    c *= 1.0 + places.g * (0.45 * noise(p * 0.09 + vec2f(0.0, t * 0.8)) + 0.25 * beat);
    // Its light on the stones.
    c *= 1.0 + part(2.0, p).r * 0.55 * beat;
    return vec4f(c, 1.0);
}

@fragment
fn fs(i: Out) -> @location(0) vec4f {
    let middle = screen.size.xy * 0.5;
    let q = i.px - middle;
    let r = screen.size.y * 0.5;
    if i.mode < 0.5 {
        return vec4f(i.color.rgb * i.color.a, i.color.a);
    }
    if i.mode > 5.5 {
        return shape(i);
    }
    if i.mode < 1.5 {
        let a = textureSampleLevel(picture, smoothly, i.uv, 0.0).a * i.color.a;
        return vec4f(i.color.rgb * a, a);
    }
    if i.mode < 2.5 {
        return enlarged(i.uv) * vec4f(i.color.rgb, 1.0) * i.color.a;
    }
    if i.mode < 3.5 {
        return textureSampleLevel(picture, smoothly, i.uv, 0.0) * vec4f(i.color.rgb, 1.0) * i.color.a;
    }
    if i.mode < 4.5 {
        // Through a scope.
        let far = length(q);
        let lens = r * 0.86;
        let unit = max(r / 540.0, 0.7);
        let line = min(abs(q.x), abs(q.y));
        let along = max(abs(q.x), abs(q.y));
        let thick = select(0.75, 3.2, along > lens * 0.38) * unit;
        var a = (1.0 - smoothstep(thick - 0.6, thick + 0.6, line)) * 0.92;
        // The edge of the picture is dark.
        a = max(a, smoothstep(lens * 0.80, lens, far) * 0.75);
        a = max(a, smoothstep(lens - 1.5 * unit, lens, far));
        // Light on the tube.
        let rim = exp(-pow((far - lens * 1.035) / (lens * 0.012), 2.0)) * (0.55 + 0.45 * dot(normalize(q), vec2f(-0.6, -0.8)));
        let tube = vec3f(0.004) + vec3f(0.035) * max(rim, 0.0);
        return vec4f(tube * step(lens, far), 1.0) * a * i.color.a;
    }
    // Through binoculars.
    let side = vec2f(abs(q.x) - r * 0.62, q.y);
    let lens = r * 0.88;
    // The two pictures run into each other.
    let k = r * 0.12;
    let one = length(side) - lens;
    let other = length(vec2f(abs(q.x) + r * 0.62, q.y)) - lens;
    let h = clamp(0.5 + 0.5 * (other - one) / k, 0.0, 1.0);
    let edge = mix(other, one, h) - k * h * (1.0 - h);
    let a = max(smoothstep(-r * 0.10, 0.0, edge) * 0.8, smoothstep(-r * 0.02, r * 0.004, edge));
    return vec4f(vec3f(0.0), a) * i.color.a;
}
