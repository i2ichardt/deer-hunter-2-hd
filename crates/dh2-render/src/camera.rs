//! The camera, and cutting triangles at the edges of the picture.

pub type V3 = [f32; 3];
type Matrix = [[f32; 4]; 4];

pub fn sub(a: V3, b: V3) -> V3 {
    core::array::from_fn(|i| a[i] - b[i])
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[1] as f64 * b[1] as f64 + a[2] as f64 * b[2] as f64 + a[0] as f64 * b[0] as f64
}
/// The original's cross product: b x a.
pub fn cross(a: V3, b: V3) -> V3 {
    let ([ax, ay, az], [bx, by, bz]) = (a.map(f64::from), b.map(f64::from));
    [(by * az - ay * bz) as f32, (ax * bz - bx * az) as f32, (bx * ay - ax * by) as f32]
}
pub fn normalized(a: V3) -> V3 {
    let len = dot(a, a).sqrt();
    if len > 0.001 { a.map(|x| (x as f64 * (1.0 / len)) as f32) } else { [0.0; 3] }
}

fn identity() -> Matrix {
    core::array::from_fn(|i| core::array::from_fn(|j| (i == j) as u8 as f32))
}
fn mul(a: &Matrix, b: &Matrix) -> Matrix {
    core::array::from_fn(|i| core::array::from_fn(|j| (0..4).fold(0.0f64, |s, k| b[k][j] as f64 * a[i][k] as f64 + s) as f32))
}
/// Turning around x, then y, then z. Angles are degrees.
fn rotation(angles: V3) -> Matrix {
    let [(sx, cx), (sy, cy), (sz, cz)] = angles.map(|a| (a as f64 * 0.01745329252388889).sin_cos()).map(|(s, c)| (s as f32, c as f32));
    let (mut x, mut y, mut z) = (identity(), identity(), identity());
    (x[1][1], x[1][2], x[2][1], x[2][2]) = (cx, -sx, sx, cx);
    (y[0][0], y[0][2], y[2][0], y[2][2]) = (cy, sy, -sy, cy);
    (z[0][0], z[0][1], z[1][0], z[1][1]) = (cz, -sz, sz, cz);
    mul(&z, &mul(&x, &y))
}
fn apply(m: &Matrix, v: V3) -> V3 {
    core::array::from_fn(|j| (m[0][j] as f64 * v[0] as f64 + m[1][j] as f64 * v[1] as f64 + m[2][j] as f64 * v[2] as f64 + m[3][j] as f64) as f32)
}

/// The part of the screen that shows the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub position: V3,
    pub angles: V3,
    pub fov: f32,
    pub view: Viewport,
    pub near: f32,
    pub far: f32,
    /// Pixels for each unit sideways at distance 1.
    pub scale: [f32; 2],
    pub center: [f32; 2],
    /// `scale` as a part of half the viewport: |x| * edge <= z is inside the picture.
    edge: [f32; 2],
    to_view: Matrix,
    turn: Matrix,
}

impl Camera {
    /// `angles` in degrees (up/down, compass, tilt), `fov` in degrees from top to bottom,
    /// `aspect` is the viewport's height / width.
    pub fn new(position: V3, angles: V3, fov: f32, aspect: f32, view: Viewport, near: f32, far: f32) -> Self {
        let r = rotation(angles);
        let turn: Matrix = core::array::from_fn(|i| core::array::from_fn(|j| r[j][i]));
        let mut away = identity();
        away[3][..3].copy_from_slice(&position.map(|x| -x));
        let half = [view.width as f64 * 0.5, view.height as f64 * 0.5];
        let zoom = (1.0 / (fov as f64 * 0.5 * 0.01745329252388889).tan()) as f32 as f64;
        let scale = [(zoom * aspect as f64 * half[0]) as f32, (zoom * half[1]) as f32];
        Camera {
            position,
            angles,
            fov,
            view,
            near,
            far,
            scale,
            center: [(view.x as f64 + half[0] - 0.5) as f32, (view.y as f64 + half[1] - 0.5) as f32],
            edge: [(scale[0] as f64 / half[0]) as f32, (scale[1] as f64 / half[1]) as f32],
            to_view: mul(&away, &turn),
            turn,
        }
    }

    pub fn turn(&self, v: V3) -> V3 {
        apply(&self.turn, v)
    }
    pub fn place(&self, v: V3) -> V3 {
        apply(&self.to_view, v)
    }
    pub fn vertex(&self, world: V3) -> Vertex {
        let at = self.place(world);
        self.tagged(at)
    }
    fn tagged(&self, at: V3) -> Vertex {
        Vertex { at, limit: [at[0] as f64 * self.edge[0] as f64, (at[1] * self.edge[1]) as f64] }
    }

    pub fn project(&self, p: V3) -> [f32; 2] {
        let over = if p[2] as f64 > 0.01 { 1.0 / p[2] as f64 } else { 1.0 };
        [
            (p[0] as f64 * self.scale[0] as f64 * over + self.center[0] as f64) as f32,
            (self.center[1] as f64 - p[1] as f64 * self.scale[1] as f64 * over) as f32,
        ]
    }

    /// Cuts off what lies outside one edge of the picture. Which steps are rounded to f32
    /// differs between the coordinates; it follows the original (0x464740 to 0x465040).
    pub fn clip(&self, ring: &[Vertex], edge: Edge) -> Vec<Vertex> {
        let sideways = matches!(edge, Edge::Left | Edge::Right);
        let sign = if matches!(edge, Edge::Left | Edge::Bottom) { -1.0 } else { 1.0 };
        cut(ring, |v| edge.room(v), |a, b| {
            let limit = |v: &Vertex| v.limit[!sideways as usize] as f32 as f64 * sign;
            let ([xa, ya, za], [xb, yb, zb]) = (a.at.map(f64::from), b.at.map(f64::from));
            let short = |x: f64| x as f32 as f64;
            let dz = short(zb - za);
            let t = (limit(a) - za) / (dz - (limit(b) - limit(a)));
            let y = if sideways { short(yb - ya) * t } else { (yb - ya) * short(t) };
            self.tagged([((xb - xa) * short(t) + xa) as f32, (y + ya) as f32, (short(t) * dz + za) as f32])
        })
    }
    pub fn clip_far(&self, ring: &[Vertex]) -> Vec<Vertex> {
        let far = self.far as f64;
        // A corner exactly at the limit counts as too far.
        cut(ring, |v| if v.at[2] >= self.far { (far - v.at[2] as f64).min(-1e-30) } else { far - v.at[2] as f64 }, |a, b| {
            let ([xa, ya, za], [xb, yb, zb]) = (a.at.map(f64::from), b.at.map(f64::from));
            let dz = zb - za;
            let t = if dz == 0.0 { 0.0 } else { (far - za) / dz };
            let (dx, dy) = ((xb - xa) as f32 as f64, (yb - ya) as f32 as f64);
            self.tagged([(t * dx + xa) as f32, (t * dy + ya) as f32, (dz * t + za) as f32])
        })
    }
}

/// `room` is how far inside a corner is, below 0 outside. A corner exactly on the line stays.
fn cut(ring: &[Vertex], room: impl Fn(&Vertex) -> f64, between: impl Fn(&Vertex, &Vertex) -> Vertex) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(ring.len() + 1);
    for (i, a) in ring.iter().enumerate() {
        let b = &ring[(i + 1) % ring.len()];
        let (ra, rb) = (room(a), room(b));
        if ra >= 0.0 {
            out.push(*a);
        }
        if (ra > 0.0 && rb < 0.0) || (ra < 0.0 && rb > 0.0) {
            out.push(between(a, b));
        }
    }
    out
}

/// A corner as the camera sees it.
#[derive(Clone, Copy)]
pub struct Vertex {
    pub at: V3,
    /// Compared with the distance. The original keeps the first one unrounded here.
    limit: [f64; 2],
}

impl Vertex {
    pub fn outside(&self) -> u8 {
        [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right].iter().filter(|e| e.room(self) < 0.0).fold(0, |s, e| s | e.bit())
    }
}

#[derive(Clone, Copy)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    pub fn bit(self) -> u8 {
        1 << self as u8
    }
    fn room(self, v: &Vertex) -> f64 {
        let (z, [x, y]) = (v.at[2] as f64, v.limit);
        match self {
            Edge::Top => z - y,
            Edge::Bottom => z + y,
            Edge::Left => z + x,
            Edge::Right => z - x,
        }
    }
}
