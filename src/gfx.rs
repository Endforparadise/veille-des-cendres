// Petite API de dessin façon canvas 2D au-dessus de macroquad : chemins (lignes, courbes, arcs),
// pile de transformations, et un mode « flash blanc » pour les coups reçus.
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

pub fn hx(c: u32) -> Color {
    Color::from_rgba((c >> 16) as u8, ((c >> 8) & 255) as u8, (c & 255) as u8, 255)
}
pub fn ha(c: u32, a: f32) -> Color {
    let mut k = hx(c);
    k.a = a;
    k
}

#[derive(Default, Clone)]
pub struct Path {
    pub p: Vec<Vec2>,
    cur: Vec2,
}
impl Path {
    pub fn new() -> Self {
        Path { p: Vec::with_capacity(24), cur: Vec2::ZERO }
    }
    pub fn m(mut self, x: f32, y: f32) -> Self {
        self.cur = vec2(x, y);
        self.p.push(self.cur);
        self
    }
    pub fn l(self, x: f32, y: f32) -> Self {
        self.m(x, y)
    }
    pub fn q(mut self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        let a = self.cur;
        let c = vec2(cx, cy);
        let b = vec2(x, y);
        let n = (((c - a).length() + (b - c).length()) / 3.5).clamp(4.0, 18.0) as usize;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            self.p.push(a * u * u + c * 2.0 * u * t + b * t * t);
        }
        self.cur = b;
        self
    }
    pub fn arc(mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Self {
        let n = (((a1 - a0).abs() * r / 2.0).ceil() as usize).clamp(4, 40);
        for i in 0..=n {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            self.p.push(vec2(cx + a.cos() * r, cy + a.sin() * r));
        }
        self.cur = *self.p.last().unwrap();
        self
    }
    pub fn ell(mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, a0: f32, a1: f32) -> Self {
        let n = ((rx.max(ry) * 2.0) as usize).clamp(8, 44);
        let (s, c) = rot.sin_cos();
        for i in 0..=n {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            let (x, y) = (a.cos() * rx, a.sin() * ry);
            self.p.push(vec2(cx + x * c - y * s, cy + x * s + y * c));
        }
        self.cur = *self.p.last().unwrap();
        self
    }
}

pub struct G {
    pub m: Affine2,
    st: Vec<(Affine2, f32)>,
    pub white: bool,
    pub alpha: f32,
    /// couleur unie imposée (contours, liseré de lumière)
    pub solid: Option<Color>,
}
impl G {
    pub fn new() -> Self {
        G { m: Affine2::IDENTITY, st: vec![], white: false, alpha: 1.0, solid: None }
    }
    pub fn reset(&mut self) {
        self.m = Affine2::IDENTITY;
        self.st.clear();
        self.white = false;
        self.alpha = 1.0;
    }
    pub fn save(&mut self) {
        self.st.push((self.m, self.alpha));
    }
    pub fn restore(&mut self) {
        if let Some((m, a)) = self.st.pop() {
            self.m = m;
            self.alpha = a;
        }
    }
    pub fn tr(&mut self, x: f32, y: f32) {
        self.m = self.m * Affine2::from_translation(vec2(x, y));
    }
    pub fn rot(&mut self, a: f32) {
        self.m = self.m * Affine2::from_angle(a);
    }
    pub fn scl(&mut self, x: f32, y: f32) {
        self.m = self.m * Affine2::from_scale(vec2(x, y));
    }
    #[inline]
    pub fn tp(&self, x: f32, y: f32) -> Vec2 {
        self.m.transform_point2(vec2(x, y))
    }
    #[inline]
    fn k(&self) -> f32 {
        self.m.matrix2.determinant().abs().sqrt()
    }
    #[inline]
    pub fn c(&self, c: Color) -> Color {
        let mut o = if let Some(s) = self.solid { Color::new(s.r, s.g, s.b, c.a * s.a) } else if self.white { Color::new(1.0, 1.0, 1.0, c.a) } else { c };
        o.a *= self.alpha;
        o
    }
    pub fn fill(&self, p: &Path, c: Color) {
        let n = p.p.len();
        if n < 3 {
            return;
        }
        let col = self.c(c);
        let pts: Vec<Vec2> = p.p.iter().map(|v| self.m.transform_point2(*v)).collect();
        let mut cen = Vec2::ZERO;
        for v in &pts {
            cen += *v;
        }
        cen /= n as f32;
        for i in 0..n {
            draw_triangle(cen, pts[i], pts[(i + 1) % n], col);
        }
    }
    pub fn stroke(&self, p: &Path, w: f32, c: Color) {
        let col = self.c(c);
        let ww = w * self.k();
        let pts: Vec<Vec2> = p.p.iter().map(|v| self.m.transform_point2(*v)).collect();
        for i in 1..pts.len() {
            draw_line(pts[i - 1].x, pts[i - 1].y, pts[i].x, pts[i].y, ww, col);
            if ww > 1.6 && i + 1 < pts.len() {
                draw_circle(pts[i].x, pts[i].y, ww * 0.5, col);
            }
        }
    }
    /// segment à bouts arrondis
    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: Color) {
        let col = self.c(c);
        let a = self.tp(x1, y1);
        let b = self.tp(x2, y2);
        let ww = w * self.k();
        draw_line(a.x, a.y, b.x, b.y, ww, col);
        if ww > 1.6 {
            draw_circle(a.x, a.y, ww * 0.5, col);
            draw_circle(b.x, b.y, ww * 0.5, col);
        }
    }
    pub fn line_butt(&self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: Color) {
        let a = self.tp(x1, y1);
        let b = self.tp(x2, y2);
        draw_line(a.x, a.y, b.x, b.y, w * self.k(), self.c(c));
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let col = self.c(c);
        let a = self.tp(x, y);
        let b = self.tp(x + w, y);
        let cc = self.tp(x + w, y + h);
        let d = self.tp(x, y + h);
        draw_triangle(a, b, cc, col);
        draw_triangle(a, cc, d, col);
    }
    pub fn circ(&self, x: f32, y: f32, r: f32, c: Color) {
        self.fill(&Path::new().ell(x, y, r, r, 0.0, 0.0, TAU), c);
    }
    pub fn ell(&self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Color) {
        self.fill(&Path::new().ell(x, y, rx, ry, rot, 0.0, TAU), c);
    }
    pub fn ring(&self, x: f32, y: f32, r: f32, w: f32, c: Color) {
        self.stroke(&Path::new().arc(x, y, r, 0.0, TAU), w, c);
    }
    /// croissant de lame : épais au milieu, effilé aux pointes, la queue s'efface (dégradé par sommet)
    pub fn crescent(&self, cx: f32, cy: f32, r: f32, thick: f32, a0: f32, a1: f32, c: Color, tail: f32) {
        let n = 24;
        let mut vs: Vec<Vertex> = Vec::with_capacity((n + 1) * 2);
        let mut idx: Vec<u16> = Vec::with_capacity(n * 6);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let a = a0 + (a1 - a0) * t;
            let w = thick * (PI * t).sin().powf(0.6) * (0.35 + 0.65 * t);
            let (o, inn) = (self.tp(cx + a.cos() * (r + w * 0.35), cy + a.sin() * (r + w * 0.35)), self.tp(cx + a.cos() * (r - w * 0.65), cy + a.sin() * (r - w * 0.65)));
            let mut col = self.c(c);
            col.a *= t.powf(tail);
            vs.push(Vertex::new(o.x, o.y, 0.0, 0.0, 0.0, col));
            vs.push(Vertex::new(inn.x, inn.y, 0.0, 0.0, 0.0, col));
            if i > 0 {
                let b = (i * 2) as u16;
                idx.extend_from_slice(&[b - 2, b - 1, b, b - 1, b + 1, b]);
            }
        }
        draw_mesh(&Mesh { vertices: vs, indices: idx, texture: None });
    }
    /// bande entre deux arcs concentriques (traînées de lame)
    pub fn band(&self, cx: f32, r0: f32, x1: f32, r1: f32, a0: f32, a1: f32, c: Color) {
        let col = self.c(c);
        let n = 14;
        let mut prev: Option<(Vec2, Vec2)> = None;
        for i in 0..=n {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            let o = self.tp(cx + a.cos() * r0, a.sin() * r0);
            let inn = self.tp(x1 + a.cos() * r1, a.sin() * r1);
            if let Some((po, pi)) = prev {
                draw_triangle(po, o, inn, col);
                draw_triangle(po, inn, pi, col);
            }
            prev = Some((o, inn));
        }
    }
}

/// rectangle en dégradé vertical (coordonnées déjà transformées)
pub fn grad_rect(x: f32, y: f32, w: f32, h: f32, top: Color, bot: Color) {
    let v = |px: f32, py: f32, c: Color| Vertex::new(px, py, 0.0, 0.0, 0.0, c);
    let mesh = Mesh {
        vertices: vec![v(x, y, top), v(x + w, y, top), v(x + w, y + h, bot), v(x, y + h, bot)],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&mesh);
}
