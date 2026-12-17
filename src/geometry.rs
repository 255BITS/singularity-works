//! Small world-space mesh builder. Horizon alpha-blends the two-sided quads
//! without writing depth, so we sort each opaque object from back to front.
use mod_api::{WorldDepth, WorldQuad};
use std::f64::consts::TAU;
use std::ops::{Add, Mul, Sub};

#[derive(Default, Copy, Clone, Debug)]
pub struct V(pub f64, pub f64, pub f64);
pub const X: V = V(1., 0., 0.);
pub const Y: V = V(0., 1., 0.);
pub const Z: V = V(0., 0., 1.);
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        V(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f64> for V {
    type Output = V;
    fn mul(self, b: f64) -> V {
        V(self.0 * b, self.1 * b, self.2 * b)
    }
}
impl V {
    pub fn dot(self, b: V) -> f64 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn cross(self, b: V) -> V {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V {
        self * (1. / self.len().max(1.0e-8))
    }
    pub fn mix(self, b: V, t: f64) -> V {
        self + (b - self) * t
    }
    pub fn arr(self) -> [f64; 3] {
        [self.0, self.1, self.2]
    }
}
impl From<[f64; 3]> for V {
    fn from([x, y, z]: [f64; 3]) -> V {
        V(x, y, z)
    }
}

pub fn tint(a: u32, b: u32, f: f64) -> u32 {
    let t = f.clamp(0., 1.);
    let blend = |i: u32| {
        let x = ((a >> i) & 255) as f64;
        let y = ((b >> i) & 255) as f64;
        ((x + (y - x) * t + 0.5) as u32) << i
    };
    blend(24) | blend(16) | blend(8) | blend(0)
}
pub fn alpha(c: u32, opacity: f64) -> u32 {
    (c & 0xffffff) | (((255. * opacity.clamp(0., 1.)) as u32) << 24)
}
pub fn polar(u: V, v: V, phi: f64) -> V {
    let (s, c) = phi.sin_cos();
    u * c + v * s
}
#[derive(Copy, Clone)]
pub struct Frame {
    pub o: V,
    pub u: V,
    pub v: V,
    pub w: V,
}
impl Frame {
    pub fn facing(o: V, cam: V) -> Self {
        let w = (cam - o).norm();
        let u = if w.1.abs() > 0.9999 {
            X
        } else {
            Y.cross(w).norm()
        };
        let v = w.cross(u);
        Self { o, u, v, w }
    }
    pub fn p(&self, x: f64, y: f64, z: f64) -> V {
        self.o + self.u * x + self.v * y + self.w * z
    }
}

pub struct Mesh {
    pub quads: Vec<WorldQuad>,
    pub cam: V,
    // Optional, frame-local view direction. Offline geometry tests and
    // fixed cameras retain the complete scene.
    pub gaze: Option<V>,
}
impl Mesh {
    pub fn new(cam: V) -> Self {
        Self {
            quads: Vec::with_capacity(2400),
            cam,
            gaze: None,
        }
    }
    pub fn visible(&self, center: V, radius: f64) -> bool {
        let Some(look) = self.gaze else { return true };
        let d = center - self.cam;
        // Conservative cone, including plenty of room for camera bob,
        // widescreen and the wings of a craft just outside the frame.
        let depth = look.dot(d) + radius;
        depth > 0. && depth * depth * 5. > d.dot(d)
    }
    pub fn quad(&mut self, a: V, b: V, c: V, d: V, color: u32) {
        self.quads.push(WorldQuad::new(
            [a.arr(), b.arr(), c.arr(), d.arr()],
            color,
            WorldDepth::Tested,
        ));
    }
    pub fn panel(&mut self, o: V, u: V, v: V, c: u32) {
        self.quad(o - u + v, o - u - v, o + u - v, o + u + v, c);
    }
    pub fn dot(&mut self, o: V, r: f64, color: u32) {
        let f = Frame::facing(o, self.cam);
        self.quad(o + f.v * r, o - f.u * r, o - f.v * r, o + f.u * r, color);
    }
    pub fn disc(&mut self, o: V, u: V, v: V, k: usize, c: u32) {
        let mut start = o + u;
        for n in (1..=k).step_by(2) {
            let mid = o + polar(u, v, TAU * (n as f64) / (k as f64));
            let next = if n == k {
                o
            } else {
                o + polar(u, v, TAU * (n + 1) as f64 / k as f64)
            };
            self.quad(o, start, mid, next, c);
            start = next;
        }
    }
    pub fn ring(&mut self, o: V, u: V, v: V, width: f64, k: usize, c: u32) {
        self.arc(o, u, v, width, k, c, 0., TAU);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn arc(&mut self, o: V, u: V, v: V, width: f64, k: usize, c: u32, start: f64, angle: f64) {
        let mut prev = polar(u, v, start);
        for n in 1..=k {
            let p = polar(u, v, start + angle * n as f64 / k as f64);
            self.quad(
                o + prev,
                o + prev * (1. - width),
                o + p * (1. - width),
                o + p,
                c,
            );
            prev = p;
        }
    }
    pub fn strip(&mut self, a: V, b: V, w: f64, color: u32) {
        let h = (b - a).cross(self.cam - a).norm() * w;
        self.quad(a + h, a - h, b - h, b + h, color);
    }
    pub fn sort(&mut self, from: usize, forward: V) {
        // One scalar per face. Stable ordering preserves the seams on exact ties.
        self.quads[from..].sort_by_cached_key(|q| {
            let z = q
                .corners
                .iter()
                .map(|p| V::from(*p).dot(forward))
                .sum::<f64>();
            (z * 65536.) as i64
        });
    }
    pub fn block(&mut self, o: V, u: V, v: V, w: V, c: u32) {
        for (a, b, n, k) in [(u, w, v, 0.), (w, v, u, 0.19), (u, v, w, 0.34)] {
            let sign = if (self.cam - o).dot(n) > 0. { 1. } else { -1. };
            self.panel(o + n * sign, a, b, tint(c, 0xff091632, k));
        }
    }
}
