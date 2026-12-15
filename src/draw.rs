// Rendu : tuiles médiévales mises en cache par salle, décors en parallaxe par biome, objets,
// entités, puis passe d'éclairage sur le GPU.
use super::*;
use macroquad::miniquad::{UniformDesc, UniformType};

const VS: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying mediump vec2 uv;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}
"#;
// Passe 1 (basse résolution) : carte de lumière. r = part d'obscurité, g = halo du héros.
const FS: &str = r#"#version 100
precision mediump float;
varying mediump vec2 uv;
uniform sampler2D Texture;
uniform vec4 lights[40];
uniform float nl;
uniform float dark;
uniform vec2 view;
uniform vec4 glow;
uniform float fy;
void main() {
    vec2 p = vec2(uv.x, mix(uv.y, 1.0 - uv.y, fy)) * view;
    float keep = 1.0;
    for (int i = 0; i < 40; i++) {
        if (float(i) >= nl) break;
        vec4 L = lights[i];
        float f = clamp(1.0 - length(p - L.xy) / L.z, 0.0, 1.0) * L.w;
        keep *= 1.0 - f * f * (3.0 - 2.0 * f);
    }
    float gd = clamp(1.0 - length(p - glow.xy) / glow.z, 0.0, 1.0);
    gl_FragColor = vec4(dark * keep, gd, 0.0, 1.0);
}
"#;
// Passe halo (basse résolution) : on garde les zones très lumineuses de la scène et on les étale
const FSB: &str = r#"#version 100
precision mediump float;
varying mediump vec2 uv;
uniform sampler2D Texture;
uniform vec2 rad;
vec3 hot(vec3 c) {
    float m = max(c.r, max(c.g, c.b));
    float sat = (m - min(c.r, min(c.g, c.b))) / max(m, 0.001);
    return c * smoothstep(0.65, 1.0, m) * (0.25 + 0.75 * sat);
}
void main() {
    vec3 acc = hot(texture2D(Texture, uv).rgb) * 2.0;
    for (int i = 0; i < 12; i++) {
        float a = float(i) * 0.5236;
        vec2 o = vec2(cos(a), sin(a));
        acc += hot(texture2D(Texture, uv + o * rad).rgb) * 0.8;
        acc += hot(texture2D(Texture, uv + o * rad * 0.45).rgb) * 1.2;
    }
    gl_FragColor = vec4(acc / 26.0, 1.0);
}
"#;
// Passe 2 (pleine résolution) : scène + carte de lumière lissée, braises, vignette, léger étalonnage.
const FS2: &str = r#"#version 100
precision mediump float;
varying mediump vec2 uv;
uniform sampler2D Texture;
uniform sampler2D lmap;
uniform sampler2D bmap;
uniform float tm;
uniform vec2 view;
uniform vec3 gcol;
uniform vec3 shadow;
uniform float vig;
uniform float bossg;
uniform float fy;
void main() {
    vec3 c = texture2D(Texture, uv).rgb;
    vec4 L = texture2D(lmap, uv);
    vec2 p = vec2(uv.x, mix(uv.y, 1.0 - uv.y, fy)) * view;
    c = mix(c, shadow, L.r);
    c += gcol * 0.14 * L.g * L.g;
    c += vec3(0.95, 0.4, 0.2) * 0.12 * bossg * clamp(1.0 - (view.y - p.y) / (view.y * 0.29), 0.0, 1.0);
    vec2 q = (p / view - 0.5) * vec2(view.x / view.y, 1.0);
    float v = smoothstep(0.35, 1.0, length(q));
    c *= 1.0 - v * 0.35;
    c = mix(c, vec3(0.878, 0.325, 0.239), vig * smoothstep(0.3, 0.95, length(q)));
    c += texture2D(bmap, uv).rgb * 0.75;
    float l = dot(c, vec3(0.299, 0.587, 0.114));
    c = mix(vec3(l), c, 0.88);
    // virage peint : ombres froides, lumières chaudes, grain de papier
    c += vec3(0.025, 0.012, -0.02) * l - vec3(0.0, 0.0, -0.025) * (1.0 - l);
    float n = fract(sin(dot(floor(uv * view * 3.0) + fract(tm) * 17.0, vec2(12.9898, 78.233))) * 43758.5453);
    c += (n - 0.5) * 0.03;
    c = c * c * (3.0 - 2.0 * c) * 0.35 + c * 0.65;
    gl_FragColor = vec4(c, 1.0);
}
"#;

pub const FLIP: f32 = 0.0;
/// résolution du cache de tuiles (pixels par unité)
const CS: f32 = 3.0;
pub const LFLIP: bool = false;

/// palette d'un biome : ciel haut, ciel bas, lointain, proche, obscurité, pierre, joint, pierre claire, arête, accent
struct Pal { top: u32, bot: u32, far: u32, mid: u32, dark: f32, st: u32, mo: u32, li: u32, cap: u32, acc: u32, shade: u32 }
const PALS: [Pal; 5] = [
    Pal { top: 0x101a28, bot: 0x2c3c50, far: 0x1e2c3c, mid: 0x111a26, dark: 0.5, st: 0x4c5664, mo: 0x161c25, li: 0x6e7a88, cap: 0x7f8c70, acc: 0x6a9a4e, shade: 0x060a14 },
    Pal { top: 0x0a1230, bot: 0x3a5682, far: 0x1c2c4e, mid: 0x0f1932, dark: 0.34, st: 0x4c5672, mo: 0x1a2034, li: 0x707c9a, cap: 0x93a0bc, acc: 0xb4c4e0, shade: 0x050a1c },
    Pal { top: 0x061210, bot: 0x1d4034, far: 0x15302a, mid: 0x0b1c17, dark: 0.58, st: 0x3c4c45, mo: 0x111a17, li: 0x58695f, cap: 0x6e8272, acc: 0x72d890, shade: 0x030a08 },
    Pal { top: 0x2a1410, bot: 0x74361f, far: 0x4c2418, mid: 0x2a130d, dark: 0.44, st: 0x5c4238, mo: 0x211612, li: 0x806050, cap: 0x9e7c5c, acc: 0xe8943c, shade: 0x120604 },
    Pal { top: 0x1c0c26, bot: 0x4e1e4c, far: 0x3a1a3e, mid: 0x1e0d24, dark: 0.42, st: 0x5c4c66, mo: 0x20182a, li: 0x7e6c8e, cap: 0x8e7c9c, acc: 0xe6b444, shade: 0x0a0412 },
];

/// pierre taillée irrégulière : face, biseau éclairé en haut, ombre en bas
fn stone(g: &G, x: f32, y: f32, w: f32, h: f32, c: u32, r: &mut Sd) {
    let j = |r: &mut Sd| (r.f() - 0.5) * 2.2;
    let (a, b, cc, d) = ((x + j(r), y + j(r)), (x + w + j(r), y + j(r)), (x + w + j(r), y + h + j(r)), (x + j(r), y + h + j(r)));
    g.fill(&Path::new().m(a.0, a.1).l(b.0, b.1).l(cc.0, cc.1).l(d.0, d.1), hx(c));
    let hi = mix(c, 0xffffff, 0.16);
    let lo = mix(c, 0x000000, 0.38);
    g.fill(&Path::new().m(a.0, a.1).l(b.0, b.1).l(b.0 - 2.0, b.1 + 3.0).l(a.0 + 2.0, a.1 + 3.0), hx(hi));
    g.fill(&Path::new().m(d.0, d.1).l(cc.0, cc.1).l(cc.0 - 2.0, cc.1 - 3.0).l(d.0 + 2.0, d.1 - 3.0), hx(lo));
    g.fill(&Path::new().m(b.0, b.1).l(cc.0, cc.1).l(cc.0 - 2.5, cc.1 - 3.0).l(b.0 - 2.5, b.1 + 3.0), hx(mix(c, 0x000000, 0.22)));
    g.stroke(&Path::new().m(a.0, a.1).l(b.0, b.1).l(cc.0, cc.1).l(d.0, d.1).l(a.0, a.1), 1.1, ha(0x05040a, 0.85));
    if r.f() < 0.25 {
        let (px, py) = (x + 4.0 + r.f() * (w - 10.0), y + 4.0 + r.f() * (h - 8.0));
        g.stroke(&Path::new().m(px, py).l(px + 3.0 + r.f() * 4.0, py + 2.0 + r.f() * 3.0).l(px + 2.0 + r.f() * 6.0, py + 6.0), 0.9, hx(lo));
    }
}

pub struct Sd(pub i64);
impl Sd {
    pub fn f(&mut self) -> f32 {
        self.0 = (self.0 * 16807) % 2147483647;
        ((self.0 - 1) as f64 / 2147483646.0) as f32
    }
}
pub struct Bg {
    far: Vec<(f32, f32, f32, f32)>,
    mid: Vec<(f32, f32, f32, f32)>,
    stars: Vec<(f32, f32, f32, f32)>,
    rays: Vec<(f32, f32, f32)>,
    fg: Vec<(f32, bool, f32, f32, f32)>,
}
pub fn make_bg(i: usize) -> Bg {
    let d = &DEFS[i];
    let mut r = Sd(i as i64 * 7919 + 101);
    let ww = d.w as f32 * T;
    let sw = 1600.0;
    let (mut far, mut mid, mut stars, mut rays, mut fg) = (vec![], vec![], vec![], vec![], vec![]);
    let mut x = -120.0;
    while x < ww * 0.25 + sw + 200.0 {
        far.push((x, 90.0 + r.f() * 90.0, 110.0 + r.f() * 170.0, r.f()));
        x += 170.0 + r.f() * 140.0;
    }
    let mut x = -60.0;
    while x < ww * 0.55 + sw + 200.0 {
        mid.push((x, r.f(), 120.0 + r.f() * 220.0, 26.0 + r.f() * 22.0));
        x += 150.0 + r.f() * 200.0;
    }
    for _ in 0..70 {
        stars.push((r.f() * sw, r.f() * VH * 0.7, r.f() * 1.6 + 0.4, r.f() * 7.0));
    }
    if d.biome != 1 && d.biome != 2 {
        let mut x = 120.0 + r.f() * 200.0;
        while x < ww {
            rays.push((x, 40.0 + r.f() * 50.0, r.f() * 6.0));
            x += 420.0 + r.f() * 420.0;
        }
    }
    let mut x = r.f() * 200.0;
    while x < ww * 1.3 + sw {
        fg.push((x, r.f() < 0.6, 24.0 + r.f() * 50.0, 50.0 + r.f() * 90.0, r.f() * 99.0));
        x += 220.0 + r.f() * 300.0;
    }
    Bg { far, mid, stars, rays, fg }
}

/// dessine un personnage avec ombre au sol, contour sombre et liseré de lumière (style « cel » pro)
pub fn fancy(g: &mut G, x: f32, y: f32, sx: f32, sy: f32, w: f32, rim: Color, draw: &mut dyn FnMut(&mut G)) {
    g.ell(x, y - 1.0, w * 0.55, 3.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
    let o = 1.1;
    g.solid = Some(Color::new(0.02, 0.015, 0.04, 1.0));
    for k in 0..8 {
        let a = k as f32 * PI / 4.0;
        let (dx, dy) = (a.cos() * o, a.sin() * o);
        g.save(); g.tr(x + dx, y + dy); g.scl(sx, sy); draw(g); g.restore();
    }
    g.solid = Some(rim);
    g.save(); g.tr(x - 0.9, y - 1.1); g.scl(sx, sy); draw(g); g.restore();
    g.solid = None;
    g.save(); g.tr(x, y); g.scl(sx, sy); draw(g); g.restore();
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| -> f32 { ((a >> s) & 255) as f32 * (1.0 - t) + ((b >> s) & 255) as f32 * t };
    ((ch(16) as u32) << 16) | ((ch(8) as u32) << 8) | ch(0) as u32
}

impl Game {
    pub fn new() -> Game {
        let sans = load_ttf_font_from_bytes(include_bytes!("../assets/sans.ttf")).unwrap();
        let serif = load_ttf_font_from_bytes(include_bytes!("../assets/serif.ttf")).unwrap();
        let mat = load_material(
            ShaderSource::Glsl { vertex: VS, fragment: FS },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("lights", UniformType::Float4).array(40),
                    UniformDesc::new("nl", UniformType::Float1),
                    UniformDesc::new("dark", UniformType::Float1),
                    UniformDesc::new("view", UniformType::Float2),
                    UniformDesc::new("glow", UniformType::Float4),
                    UniformDesc::new("fy", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();
        let mat2 = load_material(
            ShaderSource::Glsl { vertex: VS, fragment: FS2 },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("view", UniformType::Float2),
                    UniformDesc::new("gcol", UniformType::Float3),
                    UniformDesc::new("shadow", UniformType::Float3),
                    UniformDesc::new("vig", UniformType::Float1),
                    UniformDesc::new("bossg", UniformType::Float1),
                    UniformDesc::new("fy", UniformType::Float1),
                    UniformDesc::new("tm", UniformType::Float1),
                ],
                textures: vec!["lmap".to_string(), "bmap".to_string()],
                ..Default::default()
            },
        )
        .unwrap();
        let mat3 = load_material(
            ShaderSource::Glsl { vertex: VS, fragment: FSB },
            MaterialParams { uniforms: vec![UniformDesc::new("rad", UniformType::Float2)], ..Default::default() },
        )
        .unwrap();
        let mut g = Game {
            rooms: make_rooms(0), ri: 0, meta: Meta { seen: 1, ..Default::default() },
            p: Pl { b: Body { w: 18.0, h: 28.0, ..Default::default() }, face: 1.0, hp: 6, atk_len: 0.14, can_dash: true, ..Default::default() },
            foes: vec![], shots: vec![], drops: vec![], parts: vec![], ghosts: vec![], rings: vec![], sparks: vec![],
            killed: HashSet::new(), ot: vec![], runes: vec![], gate_t: 0.0, gate_a: 0.0, wall_hp: 3,
            lock: false, menu: Menu::None, pending: None, time: 0.0, freeze: 0.0, shake: 0.0, fade: 0.0,
            toast: (0.0, String::new()), title: (0.0, String::new()), flash: 0.0, red_f: 0.0, bars: 0.0, lu_p: 0.0, dim: 0.0,
            m_break: None, cam: Vec2::ZERO, keys: Keys::default(), press: Keys::default(), stick: None, uid: 0, biome: 99,
            vw: 600.0, vh: 375.0, zm: 1.45, rt: None, lrt: None, mat, mat2, mat3, brt: None, rs: 1.0, sans, serif, ui_s: 1.0, sw: 960.0, touch: false,
            stick_id: None, stick_o: Vec2::ZERO, btn_id: [None; 4], sel: 0, sound: true, acc: 0.0, fps: 60.0, god: false, god_ok: false, secret: (0, 0.0),
        };
        g.layout();
        g
    }

    pub fn layout(&mut self) {
        let (w, h) = (screen_width().max(1.0), screen_height().max(1.0));
        let vh = if h < 560.0 { 330.0 } else { 370.0 };
        let vw = (vh * w / h).round().clamp(300.0, 1088.0);
        self.zm = VH / vh;
        self.ui_s = h / VH;
        self.sw = w / self.ui_s;
        // rendu net : la scène est dessinée à la résolution réelle de l'écran (plafonnée)
        // suréchantillonnage ×2 (lissage des bords), borné par la taille max des textures et la charge GPU
        let out_h = h * screen_dpi_scale();
        let maxpx: f32 = if self.touch { 4.0e6 } else { 7.0e6 };
        let rs = (2.0 * out_h / vh).min(4096.0 / vw).min(2048.0 / vh).min((maxpx / (vw * vh)).sqrt()).max(1.0);
        if self.rt.is_none() || vw != self.vw || vh != self.vh || (rs - self.rs).abs() > 0.01 {
            let rt = render_target((vw * rs) as u32, (vh * rs) as u32);
            rt.texture.set_filter(FilterMode::Linear);
            self.rt = Some(rt);
            let lrt = render_target((vw / 2.0) as u32, (vh / 2.0) as u32);
            lrt.texture.set_filter(FilterMode::Linear);
            self.lrt = Some(lrt);
            let brt = render_target((vw / 2.0) as u32, (vh / 2.0) as u32);
            brt.texture.set_filter(FilterMode::Linear);
            self.brt = Some(brt);
        }
        self.rs = rs;
        self.vw = vw;
        self.vh = vh;
    }

    fn build_cache(&mut self, i: usize) {
        let rm = &self.rooms[i];
        let (w, h) = (rm.w as f32 * T, rm.h as f32 * T);
        let cs = CS.min(4096.0 / w).min(4096.0 / h);
        let rt = render_target((w * cs) as u32, (h * cs) as u32);
        rt.texture.set_filter(FilterMode::Linear);
        set_camera(&Camera2D { zoom: vec2(2.0 / w, 2.0 / h), target: vec2(w / 2.0, h / 2.0), render_target: Some(rt.clone()), ..Default::default() });
        clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        let g = G::new();
        let bio = DEFS[i].biome;
        let pl = &PALS[bio];
        let mut rnd = Sd(i as i64 * 977 + 13);
        let (rw, rh) = (rm.w as i32, rm.h as i32);
        let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= rw || y >= rh { b'#' } else { rm.g[y as usize][x as usize] };
        let s = |x: i32, y: i32| matches!(at(x, y), b'#' | b'L');
        for y in 0..rh {
            for x in 0..rw {
                let ch = at(x, y);
                let (px, py) = (x as f32 * T, y as f32 * T);
                if ch == b'#' {
                    let exposed = (-1..=1).any(|dy| (-1..=1).any(|dx| !s(x + dx, y + dy)));
                    if !exposed {
                        // masse profonde : sombre, quelques blocs devinés
                        g.rect(px, py, T, T, hx(mix(pl.mo, 0x000000, 0.45)));
                        if rnd.f() < 0.35 { stone(&g, px + 3.0, py + 3.0, T - 6.0, T - 6.0, mix(pl.mo, pl.st, 0.25), &mut rnd); }
                    } else {
                        g.rect(px, py, T, T, hx(pl.mo));
                        for k in 0..2 {
                            let y0 = py + k as f32 * 16.0;
                            let off = if (y * 2 + k) % 2 == 0 { 0.0 } else { 16.0 };
                            let mut bx = px - off;
                            while bx < px + T {
                                let a = bx.max(px) + 1.0;
                                let b = (bx + 32.0).min(px + T) - 1.0;
                                if b - a > 3.0 {
                                    let v = rnd.f();
                                    stone(&g, a, y0 + 1.0, b - a, 14.0, mix(pl.st, pl.li, v * 0.4), &mut rnd);
                                }
                                bx += 32.0;
                            }
                        }
                    }
                    if !s(x - 1, y) { g.rect(px, py, 3.0, T, ha(pl.li, 0.7)); }
                    if !s(x + 1, y) { g.rect(px + T - 3.0, py, 3.0, T, hx(mix(pl.mo, 0x000000, 0.4))); }
                    if !s(x, y + 1) && at(x, y + 1) != b'C' {
                        g.rect(px, py + T - 4.0, T, 4.0, hx(mix(pl.mo, 0x000000, 0.5)));
                        // racines, lierre ou chaînes qui pendent
                        if rnd.f() < 0.3 && y < rh - 1 {
                            let d = rnd.f();
                            let ox = px + 6.0 + rnd.f() * 20.0;
                            if bio == 1 || bio == 4 {
                                for k in 0..(3 + (d * 5.0) as i32) { g.ell(ox, py + T + 3.0 + k as f32 * 6.0, 1.6, 2.8, 0.0, hx(0x55525e)); }
                            } else {
                                let len = 16.0 + d * 34.0;
                                g.stroke(&Path::new().m(ox, py + T).q(ox + 8.0, py + T + len * 0.5, ox - 2.0, py + T + len), 2.0, hx(mix(pl.acc, 0x000000, 0.35)));
                                for k in 0..3 { let t = 0.3 + k as f32 * 0.25; g.ell(ox + 3.0 - k as f32 * 2.0, py + T + len * t, 3.0, 1.6, 0.6, hx(pl.acc)); }
                            }
                        }
                    }
                    if !s(x, y - 1) {
                        // arête : dalle claire + végétation / neige / dorures
                        g.rect(px, py, T, 5.0, hx(pl.cap));
                        g.rect(px, py, T, 1.5, hx(mix(pl.cap, 0xffffff, 0.3)));
                        g.rect(px, py + 5.0, T, 2.0, hx(mix(pl.cap, 0x000000, 0.45)));
                        if bio == 1 {
                            g.fill(&Path::new().m(px - 1.0, py + 1.0).q(px + 8.0, py - 4.0, px + 16.0, py - 2.0).q(px + 24.0, py - 5.0, px + T + 1.0, py + 1.0), hx(0xd6e0f0));
                        } else if bio == 4 {
                            g.rect(px, py + 2.0, T, 1.2, hx(0xe6b444));
                        } else {
                            for _ in 0..5 {
                                let gx = px + rnd.f() * T;
                                let hgt = 4.0 + rnd.f() * 8.0;
                                let lean = (rnd.f() - 0.5) * 6.0;
                                g.stroke(&Path::new().m(gx, py + 1.0).q(gx + lean * 0.3, py - hgt * 0.6, gx + lean, py - hgt), 1.4, hx(if rnd.f() < 0.5 { pl.acc } else { mix(pl.acc, 0x000000, 0.3) }));
                            }
                            if rnd.f() < 0.12 { let fx = px + rnd.f() * 26.0; g.circ(fx, py - 6.0, 1.8, hx(if bio == 3 { 0xf0c060 } else { 0xd8e0a0 })); }
                        }
                    }
                } else if ch == b'L' {
                    // marbre royal lisse
                    g.rect(px, py, T, T, hx(0x6e6274));
                    g.rect(px + 4.0, py, 6.0, T, hx(0x7e7286));
                    g.rect(px + 12.0, py, 2.0, T, hx(0x887c90));
                    g.rect(px + T - 3.0, py, 3.0, T, hx(0x4e4456));
                    if rnd.f() < 0.5 { let (a, b) = (rnd.f(), rnd.f()); g.stroke(&Path::new().m(px + 4.0, py + a * 10.0).q(px + 18.0, py + 14.0, px + 26.0, py + 20.0 + b * 10.0), 1.0, hx(0x5e5266)); }
                    if !s(x, y - 1) { g.rect(px, py, T, 3.0, hx(0xd8b040)); }
                    if !s(x, y + 1) { g.rect(px, py + T - 3.0, T, 3.0, hx(0xa88a30)); }
                    if y % 3 == 0 { g.rect(px, py, T, 1.0, hx(0x8a7a40)); }
                } else if ch == b'=' {
                    let (wood, dark, hi) = if bio == 4 { (0x5a3a2e, 0x341f18, 0xd8b040) } else { (0x5a4232, 0x2e2018, 0x7a5c44) };
                    g.rect(px, py, T, 7.0, hx(wood));
                    g.rect(px, py, T, 1.5, hx(hi));
                    g.rect(px, py + 7.0, T, 2.0, hx(dark));
                    let a = rnd.f();
                    g.rect(px + 10.0 + a * 10.0, py + 3.0, 6.0, 1.0, hx(dark));
                    let (l, r) = (at(x - 1, y) != b'=', at(x + 1, y) != b'=');
                    if l || r {
                        let sx = if l { px + 6.0 } else { px + T - 8.0 };
                        g.line_butt(sx + 1.0, py + 9.0, sx + 1.0, py + 20.0, 2.0, hx(0x3a3640));
                    }
                    g.rect(px + 2.0, py + 3.0, 2.0, 2.0, hx(0x2a2630));
                    g.rect(px + T - 4.0, py + 3.0, 2.0, 2.0, hx(0x2a2630));
                } else if ch == b'^' {
                    g.rect(px, py + T - 5.0, T, 5.0, hx(0x2a2630));
                    for k in 0..4 {
                        let bx = px + k as f32 * 8.0;
                        g.fill(&Path::new().m(bx, py + T - 4.0).l(bx + 4.0, py + 10.0).l(bx + 8.0, py + T - 4.0), hx(0x8a8694));
                        g.fill(&Path::new().m(bx + 4.0, py + 10.0).l(bx + 8.0, py + T - 4.0).l(bx + 4.0, py + T - 4.0), hx(0x55515e));
                        g.rect(bx + 3.0, py + 10.0, 2.0, 3.0, hx(0xa84a3a));
                    }
                }
            }
        }
        self.rooms[i].cache = Some(rt);
    }

    fn bg_x(&self) -> f32 { self.vw * self.zm }

    fn draw_bg(&self, g: &mut G) {
        let bio = DEFS[self.ri].biome;
        let pl = &PALS[bio];
        let b = &self.rooms[self.ri].bg;
        grad_rect(0.0, 0.0, self.vw, self.vh, hx(pl.top), hx(pl.bot));
        g.reset();
        g.scl(1.0 / self.zm, 1.0 / self.zm);
        let sw = self.bg_x();
        let t = self.time;
        let (cx, cy) = (self.cam.x, self.cam.y);
        let far = hx(pl.far);
        let mid = hx(pl.mid);
        let yo = -(cy * 0.12).min(120.0);
        match bio {
            1 => {
                for s in &b.stars { g.circ(s.0, s.1 * 0.8, s.2 * 0.6, ha(0xdfe6f2, 0.3 + 0.3 * (t * 1.3 + s.3).sin())); }
                let (mx, my) = (sw * 0.72 - cx * 0.03, 92.0 + yo * 0.3);
                g.circ(mx, my, 70.0, ha(0xbfd0e8, 0.06));
                g.circ(mx, my, 44.0, ha(0xbfd0e8, 0.1));
                g.circ(mx, my, 30.0, hx(0xe8e4d8));
                g.circ(mx - 9.0, my - 6.0, 6.0, hx(0xd0ccc0));
                g.circ(mx + 8.0, my + 8.0, 4.0, hx(0xd0ccc0));
                // donjons lointains
                for a in &b.far {
                    let x = a.0 - cx * 0.2;
                    if x > sw || x + a.1 < 0.0 { continue; }
                    let (w, h) = (a.1 * 0.6, a.2 + 60.0);
                    let top = VH - h + yo;
                    g.rect(x, top, w, h - yo, far);
                    for k in 0..((w / 12.0) as i32) { if k % 2 == 0 { g.rect(x + k as f32 * 12.0, top - 8.0, 8.0, 8.0, far); } }
                    if a.3 > 0.5 {
                        g.fill(&Path::new().m(x - 4.0, top - 8.0).l(x + w / 2.0, top - 8.0 - w * 1.1).l(x + w + 4.0, top - 8.0), far);
                        g.line_butt(x + w / 2.0, top - 8.0 - w * 1.1, x + w / 2.0, top - 28.0 - w * 1.1, 1.5, far);
                        g.rect(x + w / 2.0, top - 28.0 - w * 1.1, 10.0 + (t * 3.0 + a.3 * 9.0).sin() * 2.0, 6.0, far);
                    }
                    for k in 0..3 { if (a.3 * 10.0 + k as f32) as i32 % 2 == 0 { g.rect(x + w * 0.4, top + 30.0 + k as f32 * 40.0, 4.0, 7.0, ha(0xffb060, 0.5)); } }
                }
                for m in &b.mid {
                    let x = m.0 - cx * 0.45;
                    if x > sw + 40.0 || x + 200.0 < -40.0 { continue; }
                    let h = m.2 * 0.6 + 40.0;
                    g.rect(x, VH - h + yo * 1.5, 200.0, h - yo * 1.5, mid);
                    for k in 0..10 { if k % 2 == 0 { g.rect(x + k as f32 * 20.0, VH - h - 12.0 + yo * 1.5, 14.0, 12.0, mid); } }
                }
            }
            2 => {
                for a in &b.far {
                    let x = a.0 - cx * 0.25;
                    if x > sw || x + a.1 + 30.0 < 0.0 { continue; }
                    let (w, top0, p) = (a.1 + 30.0, 60.0 + a.3 * 40.0 + yo, 18.0);
                    let r = w / 2.0 - p;
                    let top = top0 + 30.0 + r;
                    g.rect(x, top0, p, VH - top0 - yo, far);
                    g.rect(x + w - p, top0, p, VH - top0 - yo, far);
                    g.rect(x + p, top0, w - 2.0 * p, 30.0, far);
                    let n = 10;
                    for k in 0..n {
                        let a0 = PI + PI * k as f32 / n as f32;
                        let a1 = PI + PI * (k + 1) as f32 / n as f32;
                        let (x0, x1) = (x + w / 2.0 + a0.cos() * r, x + w / 2.0 + a1.cos() * r);
                        let (y0, y1) = (top + a0.sin() * r, top + a1.sin() * r);
                        g.fill(&Path::new().m(x0, top0 + 29.0).l(x1, top0 + 29.0).l(x1, y1).l(x0, y0), far);
                    }
                    // niches à crânes
                    for k in 0..3 {
                        let ny = top + 40.0 + k as f32 * 50.0;
                        g.circ(x + p / 2.0, ny, 4.0, hx(mix(pl.far, 0xc8c0b0, 0.25)));
                        g.rect(x + p / 2.0 - 2.0, ny + 1.0, 1.5, 1.5, hx(pl.top));
                        g.rect(x + p / 2.0 + 0.5, ny + 1.0, 1.5, 1.5, hx(pl.top));
                    }
                }
                for m in &b.mid {
                    let x = m.0 - cx * 0.5;
                    if x > sw + 40.0 || x < -60.0 { continue; }
                    let o = (t * 0.6 + m.0).sin() * 3.0;
                    let len = m.2 * 0.9;
                    for k in 0..((len / 8.0) as i32) {
                        let yy = k as f32 * 8.0;
                        let xx = x + o * yy / len;
                        if k % 2 == 0 { g.rect(xx - 2.0, yy, 4.0, 6.0, mid) } else { g.rect(xx - 1.0, yy, 2.0, 8.0, mid) }
                    }
                    if m.1 < 0.4 { g.rect(x + o - 8.0, len, 16.0, 20.0, mid); }
                }
            }
            3 => {
                for a in &b.far {
                    let x = a.0 - cx * 0.2;
                    if x > sw || x + 160.0 < 0.0 { continue; }
                    let sway = (t * 0.5 + a.3 * 6.0).sin() * 0.05;
                    let bw = 40.0 + a.1 * 0.4;
                    g.save();
                    g.tr(x + bw, 40.0 + a.3 * 60.0 + yo);
                    g.rot(sway);
                    g.line_butt(0.0, -200.0, 0.0, 0.0, 3.0, far);
                    g.fill(&Path::new().m(-bw, bw * 1.3).q(-bw * 0.9, 0.0, 0.0, 0.0).q(bw * 0.9, 0.0, bw, bw * 1.3), far);
                    g.rect(-bw - 6.0, bw * 1.3 - 2.0, bw * 2.0 + 12.0, 8.0, far);
                    g.restore();
                }
                for m in &b.mid {
                    let x = m.0 - cx * 0.45;
                    if x > sw + 160.0 || x < -160.0 { continue; }
                    let y = 120.0 + m.1 * 260.0 + yo * 2.0;
                    g.save();
                    g.tr(x, y);
                    g.rot(if m.1 > 0.5 { 0.5 } else { -0.5 });
                    g.rect(-140.0, -6.0, 280.0, 12.0, mid);
                    g.restore();
                    g.rect(x - 7.0, y, 14.0, VH, mid);
                }
            }
            4 => {
                for a in &b.far {
                    let x = a.0 - cx * 0.22;
                    if x > sw || x + 140.0 < 0.0 { continue; }
                    let w = 36.0 + a.3 * 14.0;
                    g.rect(x, 50.0 + yo, w, VH, far);
                    g.rect(x - 6.0, 50.0 + yo, w + 12.0, 12.0, hx(mix(pl.far, 0xd8b040, 0.25)));
                    g.rect(x + w * 0.3, 70.0 + yo, 3.0, VH, hx(mix(pl.far, 0xffffff, 0.05)));
                    // vitrail entre les piliers
                    let wx = x + w + 40.0;
                    g.fill(&Path::new().m(wx, 230.0 + yo).l(wx, 130.0 + yo).q(wx + 22.0, 90.0 + yo, wx + 44.0, 130.0 + yo).l(wx + 44.0, 230.0 + yo), ha(0x5a2a5a, 0.6));
                    g.line_butt(wx + 22.0, 104.0 + yo, wx + 22.0, 230.0 + yo, 2.0, far);
                    g.line_butt(wx, 170.0 + yo, wx + 44.0, 170.0 + yo, 2.0, far);
                }
                for m in &b.mid {
                    let x = m.0 - cx * 0.5;
                    if x > sw + 60.0 || x < -60.0 { continue; }
                    let wv = (t * 1.1 + m.0).sin() * 3.0;
                    let h = 120.0 + m.1 * 80.0;
                    g.fill(&Path::new().m(x, 40.0 + yo).l(x + 30.0, 40.0 + yo).l(x + 30.0 + wv, h + yo).l(x + 15.0 + wv, h - 16.0 + yo).l(x + wv, h + yo), hx(0x3a1030));
                    g.rect(x - 2.0, 40.0 + yo, 34.0, 4.0, hx(0x8a7030));
                    g.circ(x + 15.0 + wv * 0.5, 80.0 + m.1 * 30.0 + yo, 6.0, hx(0x8a7030));
                }
            }
            _ => {
                // halle du bourg : grandes fenêtres gothiques et bannières
                for a in &b.far {
                    let x = a.0 - cx * 0.25;
                    if x > sw || x + 80.0 < 0.0 { continue; }
                    let (w, top) = (54.0, 90.0 + a.3 * 30.0 + yo);
                    g.rect(x - 16.0, 0.0, w + 32.0, VH, far);
                    g.fill(&Path::new().m(x, top + 160.0).l(x, top + 30.0).q(x + w / 2.0, top - 30.0, x + w, top + 30.0).l(x + w, top + 160.0), hx(0x1a2236));
                    g.fill(&Path::new().m(x + 4.0, top + 156.0).l(x + 4.0, top + 32.0).q(x + w / 2.0, top - 20.0, x + w - 4.0, top + 32.0).l(x + w - 4.0, top + 156.0), ha(0x3a4a6a, 0.5 + 0.1 * (t * 0.7 + a.3 * 5.0).sin()));
                    g.line_butt(x + w / 2.0, top, x + w / 2.0, top + 160.0, 3.0, far);
                    g.line_butt(x, top + 90.0, x + w, top + 90.0, 3.0, far);
                }
                for m in &b.mid {
                    let x = m.0 - cx * 0.55;
                    if x > sw + 40.0 || x < -60.0 { continue; }
                    if m.1 < 0.5 {
                        let wv = (t * 0.9 + m.0).sin() * 2.5;
                        g.fill(&Path::new().m(x, 30.0 + yo).l(x + 28.0, 30.0 + yo).l(x + 28.0 + wv, 150.0 + yo).l(x + 14.0 + wv, 138.0 + yo).l(x + wv, 150.0 + yo), hx(0x4a1a20));
                        g.rect(x - 2.0, 28.0 + yo, 32.0, 4.0, hx(0x6a5030));
                        g.fill(&Path::new().m(x + 14.0 + wv * 0.5, 70.0 + yo).l(x + 20.0 + wv * 0.5, 82.0 + yo).l(x + 14.0 + wv * 0.5, 94.0 + yo).l(x + 8.0 + wv * 0.5, 82.0 + yo), hx(0x8a6a30));
                    } else {
                        g.rect(x, 0.0, m.3, VH, mid);
                        g.rect(x - 4.0, VH - m.2 * 0.5, m.3 + 8.0, 10.0, mid);
                    }
                }
            }
        }
        let f0 = 0.45 * self.vh;
        // nappes de brume qui dérivent
        let mist = mix(pl.bot, 0xffffff, 0.18);
        for i in 0..5 {
            let span = sw + 900.0;
            let x = ((i as f32 * 470.0 + t * (8.0 + i as f32 * 3.0) - cx * 0.35).rem_euclid(span)) - 450.0;
            let y = VH * (0.45 + 0.09 * (i % 3) as f32) + yo * 0.8;
            for (rx, ry, a) in [(380.0, 90.0, 0.035), (260.0, 60.0, 0.045), (150.0, 36.0, 0.05)] {
                g.ell(x, y, rx, ry, 0.0, ha(mist, a));
            }
        }
        let fc = hx(mix(pl.bot, 0xffffff, 0.12));
        grad_rect(0.0, f0, self.vw, self.vh - f0, Color::new(fc.r, fc.g, fc.b, 0.0), Color::new(fc.r, fc.g, fc.b, 0.32));
    }

    fn draw_fg(&self, g: &mut G) {
        g.reset();
        g.scl(1.0 / self.zm, 1.0 / self.zm);
        let sw = self.bg_x();
        let c = hx(0x040308);
        let bio = DEFS[self.ri].biome;
        for f in &self.rooms[self.ri].bg.fg {
            let x = f.0 * self.zm - self.cam.x * self.zm * 1.3;
            let (h, w, s) = (f.2, f.3, f.4);
            if x < -w - 40.0 || x > sw + 40.0 { continue; }
            if f.1 {
                if bio != 2 {
                    // premier plan : touffes d'herbes et de ronces en ombre chinoise, au bord de l'image
                    let n = 5 + (s as i32 % 4);
                    for k in 0..n {
                        let bx = x + k as f32 * w / n as f32;
                        let hh = h * (0.9 + ((s + k as f32 * 1.7).sin() * 0.5 + 0.5) * 1.3);
                        let sway = (self.time * 1.1 + s + k as f32).sin() * 4.0;
                        let lean = ((s * 3.0 + k as f32).cos()) * hh * 0.35;
                        g.fill(&Path::new().m(bx - 5.0, VH).q(bx + lean * 0.3, VH - hh * 0.6, bx + lean + sway, VH - hh).q(bx + lean * 0.2 + 3.0, VH - hh * 0.5, bx + 5.0, VH), c);
                    }
                    continue;
                }
                if bio == 1 {
                    g.rect(x, VH - h * 0.5, w, h * 0.5, c);
                    for k in 0..((w / 18.0) as i32) { if k % 2 == 0 { g.rect(x + k as f32 * 18.0, VH - h * 0.5 - 10.0, 12.0, 10.0, c); } }
                } else {
                    // tas d'ossements bas, au ras du sol
                    let h = h * 0.45;
                    g.fill(&Path::new().m(x, VH).q(x + w * 0.2, VH - h, x + w * 0.5, VH - h * 0.8).q(x + w * 0.8, VH - h * 1.1, x + w, VH), c);
                }
            } else if bio == 2 || bio == 3 {
                for k in 0..((h * 1.6 / 9.0) as i32) {
                    let yy = k as f32 * 9.0;
                    let xx = x + (self.time + s).sin() * 3.0 * yy / (h * 1.6);
                    if k % 2 == 0 { g.rect(xx - 3.0, yy, 6.0, 7.0, c) } else { g.rect(xx - 1.5, yy, 3.0, 9.0, c) }
                }
            } else {
                g.stroke(&Path::new().m(x, 0.0).q(x + 12.0 + (self.time + s).sin() * 6.0, h, x - 4.0, h * 1.8), 4.0, c);
                g.stroke(&Path::new().m(x + 18.0, 0.0).q(x + 26.0, h * 0.6, x + 14.0 + (self.time * 1.3 + s).sin() * 5.0, h * 1.2), 2.0, c);
            }
        }
    }

    pub fn flame(&self, g: &G, x: f32, y: f32, s: f32, ph: f32) {
        let t = self.time;
        let fl = 1.0 + (t * 9.0 + ph).sin() * 0.06;
        for (r, a) in [(46.0, 0.05), (30.0, 0.07), (18.0, 0.1)] { g.circ(x, y - 8.0 * s, r * s * fl, ha(0xff8a3a, a)); }
        let f1 = (t * 11.0 + ph).sin() * 2.0 * s;
        let f2 = (t * 15.0 + ph * 2.0).sin() * 1.5 * s;
        g.fill(&Path::new().m(x - 7.0 * s, y).q(x - 8.0 * s, y - 10.0 * s, x + f1, y - 22.0 * s).q(x + 8.0 * s, y - 10.0 * s, x + 7.0 * s, y), hx(0xe0533d));
        g.fill(&Path::new().m(x - 5.0 * s, y).q(x - 5.0 * s, y - 8.0 * s, x + f2, y - 16.0 * s).q(x + 5.0 * s, y - 8.0 * s, x + 5.0 * s, y), hx(0xff9a3a));
        g.fill(&Path::new().m(x - 2.5 * s, y).q(x - 2.5 * s, y - 5.0 * s, x + f1 * 0.4, y - 9.0 * s).q(x + 2.5 * s, y - 5.0 * s, x + 2.5 * s, y), hx(0xffe8a0));
    }

    fn draw_obj(&self, g: &mut G, k: usize, o: (Ob, i32, i32)) {
        let (x, y) = (o.1 as f32 * T + T / 2.0, o.2 as f32 * T);
        let t = self.time;
        let ok = self.obj_ok(o.0);
        match o.0 {
            Ob::Camp => {
                for (i, dx) in [-14.0f32, -6.0, 3.0, 12.0].iter().enumerate() {
                    g.ell(x + dx, y - 3.0, 5.0, 3.5, 0.0, hx(if i % 2 == 0 { 0x3a3640 } else { 0x4a4650 }));
                }
                g.save(); g.tr(x, y - 6.0); g.rot(0.35); g.rect(-13.0, -2.5, 26.0, 5.0, hx(0x4a3020)); g.restore();
                g.save(); g.tr(x, y - 6.0); g.rot(-0.35); g.rect(-13.0, -2.5, 26.0, 5.0, hx(0x5a3a26)); g.restore();
                // épée plantée du veilleur
                g.line_butt(x - 20.0, y - 2.0, x - 22.0, y - 40.0, 3.0, hx(0x8a8694));
                g.line_butt(x - 27.0, y - 32.0, x - 16.0, y - 33.0, 2.5, hx(0x6a5030));
                g.circ(x - 22.0, y - 41.0, 2.0, hx(0x6a5030));
                self.flame(g, x, y - 7.0, 1.0, 0.0);
            }
            Ob::Torch => {
                g.rect(x - 2.0, y - 2.0, 4.0, 12.0, hx(0x3a3640));
                g.rect(x - 5.0, y - 4.0, 10.0, 4.0, hx(0x4a4650));
                self.flame(g, x, y - 4.0, 0.55, o.1 as f32);
            }
            Ob::Switch => {
                let on = self.has(F_GREMP) || self.ot.get(k).map_or(false, |v| *v > 0.0);
                g.rect(x - 12.0, y - 12.0, 24.0, 12.0, hx(0x3a3640));
                g.rect(x - 12.0, y - 12.0, 24.0, 2.0, hx(0x5a5664));
                g.circ(x, y - 12.0, 6.0, hx(0x5a5664));
                for i in 0..6 { let a = i as f32 * PI / 3.0 + if on { t * 4.0 } else { 0.0 }; g.rect(x + a.cos() * 7.0 - 1.5, y - 12.0 + a.sin() * 7.0 - 1.5, 3.0, 3.0, hx(0x5a5664)); }
                let a: f32 = if on { 0.9 } else { -0.9 };
                let (ex, ey) = (x + a.sin() * 26.0, y - 12.0 - a.cos() * 26.0);
                g.line_butt(x, y - 12.0, ex, ey, 4.0, hx(0x8a8399));
                g.circ(ex, ey, 5.0, hx(if on { 0xd8b040 } else { 0xe0533d }));
                if !on { g.circ(ex, ey, 9.0 + (t * 4.0).sin() * 2.0, ha(0xe0533d, 0.25)); }
            }
            Ob::Rune(s) => {
                let lit = self.runes.contains(&s);
                g.fill(&Path::new().m(x - 13.0, y).l(x - 11.0, y - 36.0).q(x, y - 46.0, x + 11.0, y - 36.0).l(x + 13.0, y), hx(0x3a4040));
                g.fill(&Path::new().m(x - 9.0, y).l(x - 8.0, y - 34.0).q(x - 3.0, y - 40.0, x + 2.0, y - 39.0).l(x - 2.0, y), hx(0x464e4e));
                let c = if lit { hx(0x6ff0d6) } else { ha(0x8a9a98, 0.6 + 0.2 * (t * 2.0 + s as f32).sin()) };
                rune_sym(g, s, x, y - 22.0, 7.0, c);
                if lit { g.circ(x, y - 22.0, 13.0, ha(0x6ff0d6, 0.15)); }
            }
            Ob::Mural => {
                let (w, h) = (150.0, 64.0);
                g.rect(x - w / 2.0 - 4.0, y - h / 2.0 - 4.0, w + 8.0, h + 8.0, hx(0x4a4636));
                g.rect(x - w / 2.0, y - h / 2.0, w, h, hx(0x2a2e2a));
                for i in 0..3 {
                    let sx = x - 48.0 + i as f32 * 48.0;
                    rune_sym(g, RUNE_ORDER[i], sx, y, 11.0, ha(0xc8bfa0, 0.85));
                    if i < 2 { g.fill(&Path::new().m(sx + 18.0, y - 4.0).l(sx + 28.0, y).l(sx + 18.0, y + 4.0), ha(0xc8bfa0, 0.6)); }
                }
                g.stroke(&Path::new().m(x - w / 2.0 + 6.0, y + h / 2.0 - 8.0).q(x, y + h / 2.0 - 16.0, x + w / 2.0 - 6.0, y + h / 2.0 - 8.0), 1.5, ha(0x8a8060, 0.6));
            }
            Ob::Brazier => {
                let lit = self.has(F_GCAGE) || self.ot.get(k).map_or(false, |v| *v > 0.0);
                g.line_butt(x - 10.0, y, x - 4.0, y - 22.0, 2.5, hx(0x3a3640));
                g.line_butt(x + 10.0, y, x + 4.0, y - 22.0, 2.5, hx(0x3a3640));
                g.line_butt(x, y, x, y - 22.0, 2.5, hx(0x2a2630));
                g.fill(&Path::new().m(x - 14.0, y - 30.0).q(x - 12.0, y - 20.0, x, y - 20.0).q(x + 12.0, y - 20.0, x + 14.0, y - 30.0), hx(0x5a5664));
                g.rect(x - 15.0, y - 31.0, 30.0, 3.0, hx(0x7a7684));
                if lit {
                    self.flame(g, x, y - 29.0, 1.1, o.1 as f32);
                    if !self.has(F_GCAGE) {
                        let left = self.ot.get(k).copied().unwrap_or(0.0) / 14.0;
                        g.rect(x - 12.0, y + 3.0, 24.0 * left, 2.0, hx(0xffb060));
                    }
                } else {
                    g.ell(x, y - 30.0, 9.0, 2.5, 0.0, hx(0x1a1618));
                }
            }
            Ob::Altar(n) => {
                g.rect(x - 16.0, y - 28.0, 32.0, 28.0, hx(0x2e2a3a));
                g.rect(x - 20.0, y - 32.0, 40.0, 5.0, hx(0x44405a));
                g.rect(x - 20.0, y - 4.0, 40.0, 4.0, hx(0x44405a));
                g.rect(x - 4.0, y - 22.0, 8.0, 14.0, hx(0x24202e));
                if ok {
                    let c = GIFTS[n as usize].2;
                    let fy = y - 54.0 + (t * 2.4).sin() * 4.0;
                    g.circ(x, fy, 16.0 + (t * 3.0).sin() * 2.0, ha(c, 0.18));
                    gift_icon(g, n, x, fy, 1.0, hx(c));
                } else if !self.has([F_DASH, F_GRIP, F_WINGS][n as usize]) {
                    // autel endormi : le boss veille encore
                    g.rect(x - 6.0, y - 40.0, 12.0, 6.0, hx(0x3a3648));
                }
            }
            Ob::Shard(_) => {
                if ok {
                    let fy = y - 26.0 + (t * 2.0).sin() * 3.0;
                    g.circ(x, fy, 12.0, ha(0xebe6da, 0.15));
                    g.fill(&Path::new().m(x - 6.0, fy - 7.0).q(x + 2.0, fy - 9.0, x + 7.0, fy - 6.0).l(x + 3.0, fy + 1.0).l(x + 6.0, fy + 7.0).q(x - 2.0, fy + 9.0, x - 6.0, fy + 3.0), hx(0xebe6da));
                    g.rect(x - 2.0, fy - 3.0, 2.0, 3.0, hx(0x1c3b2a));
                }
            }
            Ob::Plaque(_) => {
                g.rect(x - 2.0, y - 20.0, 4.0, 20.0, hx(0x3a3640));
                g.rect(x - 15.0, y - 38.0, 30.0, 22.0, hx(0x4a4650));
                g.rect(x - 13.0, y - 36.0, 26.0, 18.0, hx(0x3a3640));
                for i in 0..3 { g.rect(x - 10.0, y - 33.0 + i as f32 * 5.0, if i == 2 { 12.0 } else { 20.0 }, 1.5, hx(0x8a8694)); }
            }
            Ob::Chest(_) => {
                g.rect(x - 16.0, y - 18.0, 32.0, 18.0, hx(0x5a3a22));
                g.rect(x - 16.0, y - 18.0, 32.0, 2.0, hx(0x7a5432));
                for dx in [-12.0, 8.0] { g.rect(x + dx, y - 18.0, 4.0, 18.0, hx(0xa88a30)); }
                if ok {
                    g.fill(&Path::new().m(x - 16.0, y - 18.0).q(x, y - 30.0, x + 16.0, y - 18.0), hx(0x6a4428));
                    g.rect(x - 3.0, y - 20.0, 6.0, 6.0, hx(0xd8b040));
                    g.circ(x, y - 14.0, 10.0 + (t * 3.0).sin() * 2.0, ha(0xd8b040, 0.12));
                } else {
                    g.save(); g.tr(x - 16.0, y - 18.0); g.rot(-1.2); g.rect(0.0, -6.0, 32.0, 6.0, hx(0x6a4428)); g.restore();
                }
            }
            Ob::Throne => {
                g.rect(x - 34.0, y - 40.0, 68.0, 40.0, hx(0x3a2a1a));
                g.rect(x - 26.0, y - 120.0, 52.0, 90.0, hx(0x4a3420));
                g.rect(x - 20.0, y - 112.0, 40.0, 76.0, hx(0x5a1a30));
                g.fill(&Path::new().m(x - 26.0, y - 120.0).l(x, y - 150.0).l(x + 26.0, y - 120.0), hx(0x4a3420));
                g.rect(x - 38.0, y - 50.0, 12.0, 50.0, hx(0x5a4628));
                g.rect(x + 26.0, y - 50.0, 12.0, 50.0, hx(0x5a4628));
                g.rect(x - 34.0, y - 42.0, 68.0, 4.0, hx(0xd8b040));
                g.circ(x, y - 132.0, 5.0, hx(0xd8b040));
            }
        }
    }

    /// tuiles animées : herses, voiles d'ombre, mur fissuré
    fn draw_dyn(&self, g: &mut G) {
        let rm = &self.rooms[self.ri];
        let t = self.time;
        for x in 0..rm.w {
            let mut y = 0;
            while y < rm.h {
                let c = rm.g[y][x];
                if c == b'G' {
                    let y0 = y;
                    while y < rm.h && rm.g[y][x] == b'G' { y += 1; }
                    let full = (y - y0) as f32 * T;
                    let h = (full * (1.0 - self.gate_a)).max(6.0);
                    let (px, py) = (x as f32 * T, y0 as f32 * T);
                    let (bar, cross) = if self.ri == CLOCHER { (0xd8b040, 0xa88a30) } else { (0x5a5670, 0x46425a) };
                    for k in 0..4 {
                        let lx = px + 4.0 + k as f32 * 8.0;
                        g.line_butt(lx, py, lx, py + h, 3.0, hx(bar));
                        g.fill(&Path::new().m(lx - 2.0, py + h - 1.0).l(lx, py + h + 4.0).l(lx + 2.0, py + h - 1.0), hx(bar));
                    }
                    let mut cy = py + 12.0;
                    while cy < py + h - 4.0 { g.line_butt(px + 1.0, cy, px + T - 1.0, cy, 2.0, hx(cross)); cy += 22.0; }
                    continue;
                }
                if c == b'W' {
                    let (px, py) = (x as f32 * T, y as f32 * T);
                    g.rect(px, py, T, T, Color::new(0.08, 0.04, 0.14, 0.88));
                    for k in 0..4 {
                        let ph = t * 1.6 + k as f32 * 1.7 + y as f32;
                        let wx = px + 4.0 + k as f32 * 8.0 + ph.sin() * 3.0;
                        g.line_butt(wx, py, wx + (ph * 1.3).cos() * 2.0, py + T, 2.0, Color::new(0.45, 0.3, 0.7, 0.35 + 0.2 * ph.sin()));
                    }
                    if y == 0 || rm.g[y - 1][x] != b'W' { g.rect(px - 2.0, py, T + 4.0, 3.0, ha(0x9a7ad0, 0.5)); }
                } else if c == b'C' {
                    let (px, py) = (x as f32 * T, y as f32 * T);
                    let pl = &PALS[DEFS[self.ri].biome];
                    g.rect(px, py, T, T, hx(pl.mo));
                    for k in 0..2 {
                        let y0 = py + k as f32 * 16.0;
                        g.rect(px + 1.0, y0 + 2.0, T - 2.0, 13.0, hx(mix(pl.st, 0x7a7068, 0.25)));
                    }
                    let dmg = 3 - self.wall_hp.max(0);
                    let cc = hx(0x0c0a0e);
                    g.stroke(&Path::new().m(px + 6.0, py).l(px + 14.0, py + 10.0).l(px + 10.0, py + 18.0).l(px + 20.0, py + T), 1.5, cc);
                    if dmg >= 1 { g.stroke(&Path::new().m(px + T, py + 6.0).l(px + 18.0, py + 12.0).l(px + 22.0, py + 22.0), 1.5, cc); }
                    if dmg >= 2 { g.stroke(&Path::new().m(px, py + 20.0).l(px + 10.0, py + 16.0).l(px + 16.0, py + 26.0).l(px + 28.0, py + 30.0), 2.0, cc); }
                }
                y += 1;
            }
        }
    }

    /// végétation vivante propre à chaque zone, qui ondule au vent et s'écarte au passage du héros
    fn foliage(&self, g: &G, cam: Vec2) {
        let rm = &self.rooms[self.ri];
        let bio = DEFS[self.ri].biome;
        let pl = &PALS[bio];
        let t = self.time;
        let (x0, x1) = ((cam.x / T) as i32 - 1, ((cam.x + self.vw) / T) as i32 + 1);
        let (y0, y1) = ((cam.y / T) as i32, ((cam.y + self.vh) / T) as i32 + 1);
        let (rw, rh) = (rm.w as i32, rm.h as i32);
        let sol = |x: i32, y: i32| x >= 0 && y >= 0 && x < rw && y < rh && matches!(rm.g[y as usize][x as usize], b'#' | b'L');
        let (px, pfeet) = (self.p.b.cx(), self.p.b.y + self.p.b.h);
        for ty in y0.max(1)..y1.min(rh) {
            for tx in x0.max(0)..x1.min(rw) {
                if !sol(tx, ty) || sol(tx, ty - 1) || rm.g[(ty - 1) as usize][tx as usize] != b'.' { continue; }
                let h1 = ((tx * 7919 + ty * 104729) as u32).wrapping_mul(2654435761);
                let hf = |n: u32| ((h1.rotate_left(n * 5) >> 8) & 0xffff) as f32 / 65535.0;
                if hf(1) > 0.55 { continue; }
                let bx = tx as f32 * T + 4.0 + hf(2) * 24.0;
                let by = ty as f32 * T + 1.0;
                let wind = (t * 1.3 + bx * 0.02).sin() * 0.12 + (t * 2.7 + bx * 0.05).sin() * 0.05;
                let d = px - bx;
                let push = if d.abs() < 22.0 && (pfeet - by).abs() < 10.0 { -d.signum() * (1.0 - d.abs() / 22.0) * 0.7 } else { 0.0 };
                let bend = wind + push;
                let sz = 0.8 + hf(3) * 0.6;
                match bio {
                    2 => {
                        // champignons luisants et mousse
                        for j in 0..(1 + (hf(4) * 3.0) as i32) {
                            let mx = bx + j as f32 * 6.0 - 4.0;
                            let mh = (6.0 + hf(5 + j as u32) * 9.0) * sz;
                            let tip = vec2(mx + bend * mh * 0.6, by - mh);
                            g.stroke(&Path::new().m(mx, by).q(mx, by - mh * 0.6, tip.x, tip.y), 1.6, hx(0xb8c8c0));
                            g.circ(tip.x, tip.y, 9.0 * sz, ha(0x6ff0d6, 0.08 + 0.04 * (t * 2.0 + mx).sin()));
                            g.fill(&Path::new().m(tip.x - 5.0 * sz, tip.y + 1.0).q(tip.x, tip.y - 6.0 * sz, tip.x + 5.0 * sz, tip.y + 1.0), hx(0x3fb8a0));
                            g.circ(tip.x - 1.5, tip.y - 1.5 * sz, 1.0, ha(0xd8fff4, 0.9));
                        }
                    }
                    3 => {
                        // hautes herbes dorées à épis
                        for j in 0..5 {
                            let gx = bx + j as f32 * 3.0 - 6.0;
                            let gh = (14.0 + hf(6 + j as u32) * 14.0) * sz;
                            let tip = vec2(gx + bend * gh, by - gh + (bend * gh * 0.2).abs());
                            g.stroke(&Path::new().m(gx, by).q(gx + bend * gh * 0.3, by - gh * 0.6, tip.x, tip.y), 1.3, hx(mix(0xc89a4a, 0x6a4a22, hf(9 + j as u32) * 0.6)));
                            if j % 2 == 0 { g.ell(tip.x, tip.y, 1.6, 4.0, bend, hx(0xe8c070)); }
                        }
                    }
                    4 => {
                        // rosier : feuilles sombres et fleurs pourpres
                        for j in 0..4 {
                            let a = -PI / 2.0 + (j as f32 - 1.5) * 0.5 + bend;
                            let l = (8.0 + hf(7 + j as u32) * 8.0) * sz;
                            let e = vec2(bx + a.cos() * l, by + a.sin() * l);
                            g.stroke(&Path::new().m(bx, by).q(bx + a.cos() * l * 0.5 + 2.0, by + a.sin() * l * 0.5, e.x, e.y), 1.4, hx(0x2c4a2c));
                            g.ell(e.x - 2.0, e.y + 3.0, 3.0, 1.6, a, hx(0x355a34));
                            if j % 2 == 1 {
                                g.circ(e.x, e.y, 3.4 * sz, hx(0x8a1a3a));
                                g.circ(e.x + 0.6, e.y - 0.6, 1.8 * sz, hx(0xc8345a));
                            }
                        }
                    }
                    1 => {
                        // herbes givrées
                        for j in 0..4 {
                            let gx = bx + j as f32 * 3.5 - 5.0;
                            let gh = (6.0 + hf(6 + j as u32) * 8.0) * sz;
                            g.stroke(&Path::new().m(gx, by).q(gx + bend * gh * 0.3, by - gh * 0.6, gx + bend * gh, by - gh), 1.2, hx(0xa8b8cc));
                        }
                    }
                    _ => {
                        // fougères
                        for j in 0..3 {
                            let a = -PI / 2.0 + (j as f32 - 1.0) * 0.75 + bend;
                            let l = (12.0 + hf(7 + j as u32) * 9.0) * sz;
                            let mut prev = vec2(bx, by);
                            for k in 1..=6 {
                                let tk = k as f32 / 6.0;
                                let aa = a + tk * 0.9 * (j as f32 - 1.0 + bend * 2.0).signum() * 0.5;
                                let p2 = vec2(bx + aa.cos() * l * tk, by + aa.sin() * l * tk);
                                g.line(prev.x, prev.y, p2.x, p2.y, 1.2, hx(0x3e6a32));
                                let ls = 3.4 * (1.0 - tk * 0.7);
                                g.ell(p2.x + (aa + 1.4).cos() * ls * 0.6, p2.y + (aa + 1.4).sin() * ls * 0.6, ls, 1.1, aa + 1.4, hx(pl.acc));
                                g.ell(p2.x + (aa - 1.4).cos() * ls * 0.6, p2.y + (aa - 1.4).sin() * ls * 0.6, ls, 1.1, aa - 1.4, hx(mix(pl.acc, 0x000000, 0.2)));
                                prev = p2;
                            }
                        }
                    }
                }
            }
        }
    }

    /// météo de chaque zone : poussière, neige, spores, feuilles mortes, pétales
    fn weather(&self, g: &G, cam: Vec2) {
        let bio = DEFS[self.ri].biome;
        let t = self.time;
        let (w, h) = (self.vw + 80.0, self.vh + 80.0);
        let n = match bio { 1 => 70, 2 => 36, 3 => 26, 4 => 30, _ => 30 };
        for i in 0..n {
            let hs = ((i as u32 + 1).wrapping_mul(2654435761) >> 8) as f32 / 16777216.0;
            let hs2 = ((i as u32 + 7).wrapping_mul(40503) % 1000) as f32 / 1000.0;
            let (vx, vy) = match bio { 1 => (-18.0, 40.0 + hs2 * 30.0), 2 => (4.0, -14.0 - hs2 * 10.0), 3 => (-22.0, 26.0 + hs2 * 12.0), 4 => (-12.0, 20.0 + hs2 * 10.0), _ => (5.0, -4.0) };
            let x = (hs * w + vx * t + (t * 0.8 + i as f32).sin() * 12.0 - cam.x * 0.15).rem_euclid(w) + cam.x - 40.0;
            let y = (hs2 * h + vy * t - cam.y * 0.15).rem_euclid(h) + cam.y - 40.0;
            let spin = t * (1.5 + hs * 2.0) + i as f32;
            match bio {
                1 => g.circ(x, y, 0.8 + hs * 1.4, ha(0xeef2ff, 0.55)),
                2 => { g.circ(x, y, 4.0, ha(0x6ff0d6, 0.08)); g.circ(x, y, 1.1, ha(0xb8fff0, 0.7 + 0.3 * (t * 3.0 + hs * 9.0).sin())); }
                3 => g.ell(x, y, 3.2, 1.6 * spin.sin().abs() + 0.4, spin * 0.5, hx(if i % 3 == 0 { 0xc85a2a } else { 0xd89a3a })),
                4 => if i % 3 == 0 { g.circ(x, y, 1.0, ha(0xffd27a, 0.6)) } else { g.ell(x, y, 2.6, 1.4 * spin.sin().abs() + 0.3, spin * 0.4, hx(0xa8244a)) },
                _ => g.circ(x, y, 0.9 + hs, ha(0xe8e0c8, 0.25 + 0.2 * (t + hs * 6.0).sin())),
            }
        }
    }

    fn draw_foe(&self, g: &mut G, e: &Foe) {
        let t = self.time;
        let (cx, by) = (e.b.cx(), e.b.y + e.b.h);
        let sq = e.sq.max(0.0) / 0.14;
        if e.t == Ek::Boss {
            let (sty, k): (&Sty, f32) = match e.bk { 0 => (&FALLEN, 1.85), 1 => (&BOSS, 2.3), _ => (&KING, 2.45) };
            let q = pose_boss(e, t);
            g.white = e.fl > 0.0;
            fancy(g, cx, by + 2.0, e.face * (1.0 + sq * 0.08), 1.0 - sq * 0.06, e.b.w, ha(0xff9a70, 0.9), &mut |g| puppet(g, &q, sty, k, t));
            g.white = false;
            if matches!(e.st, St::Tele | St::Crouch | St::Wind | St::Summon) {
                for k in 0..3 { g.circ(cx, e.b.cy(), e.b.w * (0.6 + k as f32 * 0.25) + (t * 30.0).sin() * 4.0, ha(0xe0533d, 0.12)); }
            }
            return;
        }
        if e.elite { g.ell(cx, by - e.b.h / 2.0, e.b.w * 0.85, e.b.h * 0.8, 0.0, ha(0xe0533d, 0.14 + 0.08 * (e.t2 * 4.0).sin())); }
        g.white = e.fl > 0.0;
        let rim = ha(0xffd2a0, 0.75);
        match e.t {
            Ek::Husk => {
                let q = pose_husk(e, t);
                let k = if e.elite { 1.3 } else { 1.12 };
                fancy(g, cx, by + 1.0, e.dir * (1.0 + sq * 0.2), 1.0 - sq * 0.15, e.b.w, rim, &mut |g| puppet(g, &q, &HUSK, k, t));
            }
            Ek::Crawler => {
                let (t2, kb, el) = (e.t2, e.kb_t > 0.0, e.elite);
                fancy(g, cx, by + 1.0, e.dir * (1.0 + sq * 0.25), 1.0 - sq * 0.2, e.b.w, rim, &mut |g| beetle(g, t2, kb, el));
            }
            Ek::Moth => {
                let (t2, ag) = (e.t2, e.ag);
                fancy(g, cx, by + 1.0, e.facing() * (1.0 + sq * 0.25), 1.0 - sq * 0.2, 0.0, rim, &mut |g| moth(g, t2, ag));
            }
            _ => {
                let (t2, ch, rec, el) = (e.t2, e.ch, e.rec, e.elite);
                fancy(g, cx, by + 1.0, e.face * (1.0 + sq * 0.25), 1.0 - sq * 0.2, e.b.w, rim, &mut |g| pod(g, t2, ch, rec, el));
            }
        }
        g.white = false;
        if e.t == Ek::Husk && e.st == St::Wind { g.circ(cx - e.dir * 4.0, e.b.y - 12.0, 3.0, Color::new(1.0, 0.69, 0.6, 0.5 + 0.5 * (t * 40.0).sin())); }
    }

    fn draw_player(&self, g: &mut G) {
        let p = &self.p;
        let t = self.time;
        let cls = p.cls;
        let col = CLASSES[cls].col;
        if p.shadow > 0.0 { return; }
        if p.inv > 0.0 && (t * 20.0).floor() as i32 % 2 == 1 && p.dash_t <= 0.0 && p.guard <= 0.0 { return; }
        let sq = if p.land > 0.0 { -0.3 * p.land / 0.13 } else if p.b.on_g { 0.0 } else { (p.b.vy / 900.0).clamp(-0.12, 0.12) };
        let (cx, cy) = (p.b.cx(), p.b.cy() - 2.0);
        if p.guard > 0.0 {
            let a = (p.guard / 1.6).min(1.0);
            g.save();
            g.tr(cx, cy);
            g.scl(p.face, 1.0);
            g.stroke(&Path::new().arc(4.0, 0.0, 24.0, -1.1, 1.1), 3.0, ha(0xd8e4ff, 0.5 * a + 0.2 * (t * 20.0).sin().abs()));
            g.restore();
        }
        let q = self.pose_hero();
        let rim = hx(mix(col, 0xffffff, 0.45));
        fancy(g, p.b.cx(), p.b.y + p.b.h + 1.0, p.face * (1.0 - sq * 0.4), 1.0 + sq * 0.4, if p.b.on_g { p.b.w } else { 0.0 }, rim, &mut |g| puppet(g, &q, CLASS_STY[cls], 1.15, t));
        if let Some(sv) = self.stick {
            if sv.length() > 0.35 && p.atk_t <= 0.0 {
                g.save();
                g.tr(cx, cy);
                g.rot(sv.y.atan2(sv.x));
                g.fill(&Path::new().m(30.0, 0.0).l(23.0, -5.0).l(25.0, 0.0).l(23.0, 5.0), ha(col, 0.55));
                g.restore();
            }
        }
        if p.atk_t > 0.0 && self.melee() {
            let k = 1.0 - p.atk_t / p.atk_len;
            let c = p.combo;
            let rc = self.reach();
            let e = 1.0 - (1.0 - k).powi(3);
            let a = p.atk_a;
            g.save();
            g.tr(cx, cy);
            g.rot(a);
            if a.cos() < -0.01 || (a.cos().abs() <= 0.01 && p.face < 0.0) { g.scl(1.0, -1.0); }
            // traînées en croissant : halo coloré, lame pleine, cœur blanc ; la queue s'efface
            let slash = |g: &G, r: f32, th: f32, a0: f32, cur: f32, col: u32, fade: f32| {
                g.crescent(0.0, 0.0, r, th * 1.9, a0, cur, ha(col, 0.28 * fade), 1.4);
                g.crescent(0.0, 0.0, r, th, a0, cur, ha(mix(col, 0xffffff, 0.35), 0.9 * fade), 1.1);
                g.crescent(0.0, 0.0, r + th * 0.12, th * 0.32, a0, cur, ha(0xffffff, fade), 0.8);
            };
            match cls {
                4 => {
                    // coup de marteau : très large arc par-dessus l'épaule, braises au bout
                    let kk = (k * 1.25).min(1.0);
                    let e2 = kk * kk;
                    let (a0, a1) = (-2.5f32, 0.6f32);
                    let cur = a0 + (a1 - a0) * e2;
                    let fade = if k < 0.25 { k / 0.25 } else { 1.0 - (k - 0.25) * 0.9 };
                    slash(g, rc * 0.78, rc * 0.5, a0, cur, 0xff8a3a, fade.max(0.0));
                    if kk > 0.7 {
                        for j in 0..5 { let aa = cur - j as f32 * 0.12; g.circ(aa.cos() * rc * (0.9 + j as f32 * 0.05), aa.sin() * rc, 2.2 - j as f32 * 0.3, ha(0xffd27a, fade)); }
                    }
                }
                2 => {
                    // dagues : deux entailles rapides et fines
                    let sg = if c == 2 { -1.0 } else { 1.0 };
                    let (a0, a1) = (-1.1 * sg, 1.0 * sg);
                    let cur = a0 + (a1 - a0) * e;
                    let fade = 1.0 - k * 0.8;
                    slash(g, rc * 0.82, rc * 0.28, a0, cur, 0xa890ff, fade);
                    let a2 = cur - 0.35 * sg;
                    g.crescent(0.0, 0.0, rc * 0.62, rc * 0.16, a0 + 0.3 * sg, a2, ha(0xd8ccff, 0.7 * fade), 1.0);
                }
                _ => {
                    if c == 3 {
                        // estoc final : lame de lumière qui s'allonge, lignes de vitesse
                        let fade = 1.0 - k * 0.6;
                        let len = rc * (0.55 + e * 0.8);
                        g.alpha = fade;
                        g.fill(&Path::new().m(-8.0, -15.0).q(len * 0.55, -13.0, len + 4.0, 0.0).q(len * 0.55, 13.0, -8.0, 15.0), ha(0x7fb0ff, 0.3));
                        g.fill(&Path::new().m(-4.0, -9.0).q(len * 0.6, -7.0, len, 0.0).q(len * 0.6, 7.0, -4.0, 9.0), ha(0xb8d4ff, 0.85));
                        g.fill(&Path::new().m(4.0, -3.0).q(len * 0.7, -2.0, len + 8.0, 0.0).q(len * 0.7, 2.0, 4.0, 3.0), hx(0xffffff));
                        for (j, y) in [-20.0f32, -11.0, 11.0, 20.0].iter().enumerate() {
                            let o = (j as f32 * 7.0 + e * 30.0) % 18.0;
                            g.line(len * 0.15 - o, *y, len * 0.7 - o, *y * 0.55, 1.2, ha(0xe7eeff, 0.6));
                        }
                        g.alpha = 1.0;
                    } else {
                        // épée : larges croissants alternés haut / bas
                        let sg = if c == 2 { -1.0 } else { 1.0 };
                        let (a0, a1) = (-1.45 * sg, 1.35 * sg);
                        let cur = a0 + (a1 - a0) * e;
                        let fade = 1.0 - k * 0.7;
                        slash(g, rc * 0.84, rc * if c == 2 { 0.46 } else { 0.38 }, a0, cur, 0x6fa8ff, fade);
                        if k < 0.6 {
                            let tip = vec2(cur.cos(), cur.sin()) * rc * 0.9;
                            g.circ(tip.x, tip.y, 3.0 * (1.0 - k), ha(0xffffff, 0.9));
                        }
                    }
                }
            }
            g.restore();
        }
        if cls == 0 && p.combo_t > 0.0 && p.atk_t <= 0.0 && p.combo > 0 {
            for j in 0..3 {
                g.circ(cx - 8.0 + j as f32 * 8.0, p.b.y - 14.0, 2.5, ha(col, if j < p.combo { 0.9 } else { 0.25 }));
            }
        }
    }

    pub fn pose_hero(&self) -> Q {
        let p = &self.p;
        let t = self.time;
        let cls = p.cls;
        let mut q = pose();
        match cls {
            1 => { q.sw = Some(0.35); q.ua[1] = 0.25; q.fa[1] = 0.25; }
            3 => { q.sw = Some(PI); q.ua[1] = 0.5; q.fa[1] = 1.0; }
            4 => { q.sw = Some(2.6); q.ua[1] = 0.2; q.fa[1] = 1.6; q.ua[0] = 0.4; q.fa[0] = 1.4; }
            2 => { q.sw = Some(0.9); q.sw2 = Some(1.0); }
            _ => {}
        }
        if p.hurt_t > 0.0 {
            q.lean = -0.45; q.ua = [2.5, 2.2]; q.fa = [0.5, 0.4]; q.th = [-0.3, 0.45]; q.kn = [0.6, 0.3]; q.tilt = -0.3;
        } else if p.dash_t > 0.0 {
            q.lean = 0.95; q.th = [-1.0, -0.35]; q.kn = [1.2, 1.5]; q.ua = [-1.6, -1.3]; q.fa = [-0.3, -0.2]; q.flow = 1.6; q.crouch = 2.0;
        } else if p.wall != 0 {
            q.lean = -0.15; q.ua = [-2.3, -2.0]; q.fa = [0.3, 0.2]; q.th = [-0.6, 0.3]; q.kn = [1.2, 0.8]; q.flow = 0.4; q.crouch = 1.0;
        } else if p.slam {
            q.ua = [3.0, 3.0]; q.fa = [0.1, 0.1]; q.sw = Some(PI); q.th = [-0.4, 0.4]; q.kn = [1.0, 1.0]; q.flow = 1.0; q.hot = true;
        } else if !p.b.on_g {
            q.flow = 0.7;
            if p.b.vy < 0.0 { q.th = [-0.4, 1.0]; q.kn = [0.8, 1.6]; q.ua[0] = -0.9; q.fa[0] = -0.4; q.lean = 0.12; } else { q.th = [-0.15, 0.5]; q.kn = [0.4, 0.55]; q.ua[0] = 2.0; q.fa[0] = 0.3; q.lean = 0.04; }
            if cls == 0 || cls == 2 { if p.b.vy < 0.0 { q.ua[1] = 1.6; q.fa[1] = 0.5; } else { q.ua[1] = 2.4; q.fa[1] = 0.2; } }
        } else if p.b.vx.abs() > 30.0 {
            let (ua1, fa1, ua0, fa0) = (q.ua[1], q.fa[1], q.ua[0], q.fa[0]);
            walk(&mut q, p.ph, 0.85, 0.3);
            q.flow = 0.8;
            if cls == 1 || cls == 3 || cls == 4 { q.ua[1] = ua1 + q.ua[1] * 0.3; q.fa[1] = fa1; }
            if cls == 4 { q.ua[0] = ua0; q.fa[0] = fa0; }
        } else {
            let b = (t * 2.5).sin();
            q.bob = b * 0.45;
            if cls == 0 || cls == 2 { q.ua = [-0.15, 0.25 + b * 0.05]; q.fa = [0.4, 0.75 + b * 0.05]; }
        }
        if p.land > 0.0 { q.crouch = 3.0 * p.land / 0.13; }
        if p.guard > 0.0 {
            q.ua[0] = 1.5; q.fa[0] = -0.4; q.sw2 = Some(0.0); q.lean = 0.1;
        }
        if p.cast > 0.0 && cls == 3 {
            q.ua = [2.6, 2.4]; q.fa = [0.2, 0.2]; q.glow = true; q.sw = Some(PI - 0.2);
        }
        if p.atk_t > 0.0 {
            let k = 1.0 - p.atk_t / p.atk_len;
            let e = 1.0 - (1.0 - k).powi(3);
            let mut th = p.atk_a;
            if p.face < 0.0 { th = PI - th; }
            let aim = PI / 2.0 - th;
            match cls {
                1 => {
                    q.ua[1] = aim; q.fa[1] = 0.0; q.sw = Some(aim); q.ua[0] = aim + 0.15; q.fa[0] = -2.3 + k * 0.6; q.pull = (1.0 - k) * 0.15;
                    q.lean = 0.1 * th.cos() - 0.1;
                }
                3 => {
                    q.ua[1] = aim - 0.25; q.fa[1] = 0.1; q.sw = Some(aim); q.glow = k < 0.6; q.ua[0] = -0.6; q.fa[0] = 0.8; q.lean = 0.15 * th.cos();
                }
                2 => {
                    if p.combo == 2 { q.ua[0] = aim; q.fa[0] = 0.0; q.sw2 = Some(aim); q.ua[1] = -0.5; q.fa[1] = 0.6; } else { q.ua[1] = aim; q.fa[1] = 0.0; q.sw = Some(aim); q.ua[0] = -0.5; q.fa[0] = 0.6; }
                    q.lean = 0.3 * th.cos();
                    q.hot = k < 0.4;
                }
                4 => {
                    let kk = (k * 1.25).min(1.0);
                    let cur = aim + 2.4 - 2.9 * kk * kk;
                    q.ua[1] = cur; q.fa[1] = -0.1; q.sw = Some(cur); q.ua[0] = cur - 0.25; q.fa[0] = 0.3; q.hot = kk > 0.6;
                    q.lean = -0.2 + kk * 0.6 * th.cos(); q.th = [-0.6, 0.5]; q.kn = [0.6, 0.4];
                }
                _ => {
                    if p.combo == 3 {
                        q.ua[1] = aim; q.fa[1] = 0.0; q.sw = Some(aim); q.lean = 0.55 * th.cos() + 0.05; q.ua[0] = aim - 2.5; q.fa[0] = 0.3; q.hot = k < 0.5; q.th = [-0.7, 0.6]; q.kn = [0.8, 0.3];
                    } else {
                        let sg = if p.combo == 2 { -1.0 } else { 1.0 };
                        let (a0, a1) = (aim + 1.5 * sg, aim - 1.5 * sg);
                        let cur = a0 + (a1 - a0) * e;
                        q.ua[1] = cur; q.fa[1] = -0.15; q.sw = Some(cur - 0.1 * sg); q.ua[0] = -0.7; q.fa[0] = 0.5; q.lean = 0.22 * th.cos() - 0.1 * th.sin();
                    }
                }
            }
        }
        q
    }

    fn draw_shot(&self, g: &mut G, o: &Shot) {
        match o.k {
            Sk::Wave => {
                let c = if o.f { 0xff9a5a } else { 0xe0533d };
                g.fill(&Path::new().m(o.x, o.y + o.h).q(o.x + o.w / 2.0, o.y - 10.0, o.x + o.w, o.y + o.h), ha(c, 0.8));
            }
            Sk::Arrow => {
                let a = o.vy.atan2(o.vx);
                g.save();
                g.tr(o.x, o.y);
                g.rot(a);
                g.line_butt(-16.0, 0.0, 4.0, 0.0, 1.6, hx(0xc8b89a));
                g.fill(&Path::new().m(3.0, -3.0).l(9.0, 0.0).l(3.0, 3.0), hx(0xe7e3da));
                g.fill(&Path::new().m(-16.0, 0.0).l(-20.0, -3.5).l(-12.0, 0.0).l(-20.0, 3.5), hx(if o.pierce { 0x7fc98a } else { 0xb84a3a }));
                g.restore();
            }
            Sk::Bolt => {
                g.circ(o.x, o.y, o.r * 1.4, ha(0x8fd8ff, 0.3));
                g.circ(o.x, o.y, o.r * 0.8, hx(0x8fd8ff));
                g.circ(o.x, o.y, o.r * 0.4, hx(0xffffff));
            }
            Sk::Rock => {
                g.save();
                g.tr(o.x, o.y);
                g.rot(o.life * 6.0);
                g.fill(&Path::new().m(-8.0, -4.0).l(-2.0, -9.0).l(7.0, -6.0).l(9.0, 3.0).l(1.0, 9.0).l(-7.0, 6.0), hx(0x6a6470));
                g.rect(-3.0, -5.0, 5.0, 3.0, hx(0x8a8490));
                g.restore();
            }
            Sk::Orb => {
                if o.f {
                    g.circ(o.x, o.y, o.r, ha(0xd8e4ff, 0.7));
                    g.circ(o.x, o.y, o.r * 0.45, hx(0xffffff));
                } else {
                    g.circ(o.x, o.y, o.r, hx(0xe0533d));
                    g.circ(o.x, o.y, o.r * 0.45, hx(0xffc2b0));
                }
            }
        }
    }

    fn lights(&self, cam: Vec2) -> (Vec<Vec4>, usize) {
        let mut v: Vec<Vec4> = Vec::with_capacity(40);
        let (vw, vh) = (self.vw, self.vh);
        let mut add = |x: f32, y: f32, r: f32, a: f32| {
            let (x, y) = (x - cam.x, y - cam.y);
            if v.len() >= 40 || x < -r || x > vw + r || y < -r || y > vh + r { return; }
            v.push(vec4(x, y, r, a));
        };
        let fl = (self.time * 7.0).sin() * 6.0;
        add(self.p.b.cx(), self.p.b.cy(), 230.0 + fl, 1.0);
        for (k, &(t, x, y)) in self.rooms[self.ri].objs.iter().enumerate() {
            let (fx, fy) = (x as f32 * T + T / 2.0, y as f32 * T);
            let f2 = (self.time * 9.0 + x as f32).sin() * 8.0;
            match t {
                Ob::Camp => add(fx, fy - 20.0, 240.0 + f2, 1.0),
                Ob::Torch => add(fx, fy - 8.0, 150.0 + f2, 0.9),
                Ob::Brazier if self.has(F_GCAGE) || self.ot.get(k).map_or(false, |v| *v > 0.0) => add(fx, fy - 34.0, 190.0 + f2, 1.0),
                Ob::Altar(_) if self.obj_ok(t) => add(fx, fy - 54.0, 120.0, 0.85),
                Ob::Shard(_) if self.obj_ok(t) => add(fx, fy - 26.0, 80.0, 0.7),
                Ob::Rune(s) if self.runes.contains(&s) => add(fx, fy - 22.0, 90.0, 0.8),
                Ob::Mural => add(fx, fy, 110.0, 0.35),
                Ob::Throne => add(fx, fy - 80.0, 140.0, 0.5),
                _ => {}
            }
        }
        if let Some((r, x, y, _)) = self.meta.shade {
            if r == self.ri { add(x + 9.0, y + 14.0, 90.0, 0.8); }
        }
        for e in &self.foes { add(e.b.cx(), e.b.cy(), if e.t == Ek::Boss { 150.0 } else { 50.0 }, 0.6); }
        for o in &self.shots { add(o.x + o.w / 2.0, o.y + o.h / 2.0, if o.k == Sk::Bolt { 80.0 } else { 50.0 }, 0.8); }
        for d in self.drops.iter().take(12) { add(d.x, d.y, 24.0, 0.7); }
        let n = v.len();
        v.resize(40, Vec4::ZERO);
        (v, n)
    }

    pub fn draw(&mut self) {
        let ri = self.ri;
        if self.rooms[ri].cache.is_none() { self.build_cache(ri); }
        let rt = self.rt.clone().unwrap();
        let (vw, vh) = (self.vw, self.vh);
        set_camera(&Camera2D { zoom: vec2(2.0 / vw, 2.0 / vh), target: vec2(vw / 2.0, vh / 2.0), render_target: Some(rt.clone()), ..Default::default() });
        clear_background(BLACK);
        let mut g = G::new();
        self.draw_bg(&mut g);
        let (sx, sy) = ((rr() - 0.5) * self.shake / self.zm, (rr() - 0.5) * self.shake / self.zm);
        let cam = vec2((self.cam.x - sx).round(), (self.cam.y - sy).round());
        g.reset();
        g.tr(-cam.x, -cam.y);
        let objs = self.rooms[ri].objs.clone();
        for (k, &o) in objs.iter().enumerate() {
            if matches!(o.0, Ob::Mural | Ob::Torch) { self.draw_obj(&mut g, k, o); }
        }
        {
            let rm = &self.rooms[ri];
            let cache = rm.cache.as_ref().unwrap();
            draw_texture_ex(&cache.texture, -cam.x, -cam.y, WHITE, DrawTextureParams { dest_size: Some(vec2(rm.w as f32 * T, rm.h as f32 * T)), ..Default::default() });
        }
        self.draw_dyn(&mut g);
        self.foliage(&g, cam);
        for (k, &o) in objs.iter().enumerate() {
            if !matches!(o.0, Ob::Mural | Ob::Torch) { self.draw_obj(&mut g, k, o); }
        }
        if let Some((r, x, y, _)) = self.meta.shade {
            if r == ri {
                let bob = (self.time * 2.0).sin() * 3.0;
                let (cx, by) = (x + 9.0, y + 28.0 + bob);
                g.circ(cx, by - 14.0, 16.0, ha(0xffb060, 0.12));
                g.fill(&Path::new().m(cx - 9.0, by).q(cx - 10.0, by - 20.0, cx, by - 30.0).q(cx + 10.0, by - 20.0, cx + 9.0, by), ha(0x0a0810, 0.85));
                g.rect(cx + 1.0, by - 22.0, 2.0, 3.0, hx(0xffb060));
                g.rect(cx + 5.0, by - 22.0, 2.0, 3.0, hx(0xffb060));
                g.circ(cx, by - 8.0, 3.0 + (self.time * 5.0).sin(), hx(0xffb060));
            }
        }
        for d in &self.drops {
            if d.lu {
                g.save(); g.tr(d.x, d.y); g.rot(self.time * 4.0 + d.vx); g.rect(-3.0, -3.0, 6.0, 6.0, hx(0xffb060)); g.rect(-1.5, -1.5, 3.0, 3.0, hx(0xffe8a0)); g.restore();
            } else { g.ell(d.x, d.y, 6.0, 8.0, 0.0, hx(0xebe6da)); }
        }
        for e in &self.foes { self.draw_foe(&mut g, e); }
        for o in &self.shots { self.draw_shot(&mut g, o); }
        let gc = CLASSES[self.p.cls].col;
        for gh in &self.ghosts {
            let c = ha(if self.p.cls == 2 { 0x6a4a9a } else { gc }, gh.3 / 0.28 * 0.35);
            g.ell(gh.0 + self.p.b.w / 2.0, gh.1 + self.p.b.h - 9.0, 10.0, 9.0, 0.0, c);
            g.circ(gh.0 + self.p.b.w / 2.0, gh.1 + self.p.b.h - 25.0, 9.0, c);
        }
        if self.playing() || self.p.hp > 0 { self.draw_player(&mut g); }
        for r in &self.rings {
            let k = 1.0 - r.l / r.ml;
            g.ring(r.x, r.y, r.r * (0.2 + k * 0.8), 3.0 * (1.0 - k) + 1.0, ha(r.c, 1.0 - k));
        }
        for s in &self.sparks {
            // impact : éclat en étoile, entaille croisée et onde
            let k = 1.0 - s.3 / 0.14;
            let a0 = s.2;
            g.circ(s.0, s.1, 16.0 * (1.0 - k) + 4.0, ha(0xffffff, 0.35 * (1.0 - k)));
            g.ring(s.0, s.1, 8.0 + k * 26.0, 2.5 * (1.0 - k) + 0.5, ha(0xffe8c8, 1.0 - k));
            for j in 0..8 {
                let a = a0 + j as f32 * PI / 4.0;
                let long = if j % 2 == 0 { 1.0 } else { 0.5 };
                let r0 = 4.0 + k * 10.0;
                let r1 = r0 + (26.0 * (1.0 - k) + 6.0) * long;
                g.line(s.0 + a.cos() * r0, s.1 + a.sin() * r0, s.0 + a.cos() * r1, s.1 + a.sin() * r1, (3.2 * (1.0 - k) + 0.6) * long, WHITE);
            }
            let (dx, dy) = ((a0 + 0.8).cos(), (a0 + 0.8).sin());
            g.line(s.0 - dx * 22.0 * (1.0 - k * 0.5), s.1 - dy * 22.0 * (1.0 - k * 0.5), s.0 + dx * 22.0 * (1.0 - k * 0.5), s.1 + dy * 22.0 * (1.0 - k * 0.5), 2.0 * (1.0 - k), ha(0xfff4e0, 0.9));
        }
        for q in &self.parts {
            let mut c = q.c;
            c.a = (q.l / q.ml).clamp(0.0, 1.0) * if q.ml > 5.0 { 0.5 } else { 1.0 };
            g.circ(q.x, q.y, q.s * 0.6, c);
        }
        self.weather(&g, cam);
        self.draw_fg(&mut g);

        // ---- composition à l'écran avec l'éclairage ----
        set_default_camera();
        clear_background(BLACK);
        let (lv, n) = self.lights(cam);
        let bio = DEFS[ri].biome;
        let low = if self.p.hp == 1 && self.playing() { 0.22 + 0.14 * (self.time * 6.0).sin() } else { 0.0 };
        let gcol = hx(gc);
        self.mat.set_uniform_array("lights", &lv[..]);
        self.mat.set_uniform("nl", n as f32);
        self.mat.set_uniform("dark", PALS[bio].dark);
        self.mat.set_uniform("view", vec2(vw, vh));
        self.mat.set_uniform("glow", vec4(self.p.b.cx() - cam.x, self.p.b.cy() - cam.y, 170.0 / self.zm, 0.0));
        self.mat.set_uniform("fy", FLIP);
        let lrt = self.lrt.clone().unwrap();
        set_camera(&Camera2D { zoom: vec2(2.0 / vw, 2.0 / vh), target: vec2(vw / 2.0, vh / 2.0), render_target: Some(lrt.clone()), ..Default::default() });
        gl_use_material(&self.mat);
        draw_texture_ex(&rt.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(vw, vh)), ..Default::default() });
        gl_use_default_material();
        let brt = self.brt.clone().unwrap();
        self.mat3.set_uniform("rad", vec2(0.018 * vh / vw, 0.018));
        set_camera(&Camera2D { zoom: vec2(2.0 / vw, 2.0 / vh), target: vec2(vw / 2.0, vh / 2.0), render_target: Some(brt.clone()), ..Default::default() });
        gl_use_material(&self.mat3);
        draw_texture_ex(&rt.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(vw, vh)), ..Default::default() });
        gl_use_default_material();
        let sh = hx(PALS[bio].shade);
        self.mat2.set_texture("bmap", brt.texture.clone());
        self.mat2.set_uniform("tm", (self.time * 12.0).floor() / 12.0);
        self.mat2.set_texture("lmap", lrt.texture.clone());
        self.mat2.set_uniform("view", vec2(vw, vh));
        self.mat2.set_uniform("gcol", vec3(gcol.r, gcol.g, gcol.b));
        self.mat2.set_uniform("shadow", vec3(sh.r, sh.g, sh.b));
        self.mat2.set_uniform("vig", self.red_f.max(low));
        self.mat2.set_uniform("bossg", if self.boss().is_some() { 1.0f32 } else { 0.0f32 });
        self.mat2.set_uniform("fy", FLIP);
        set_default_camera();
        gl_use_material(&self.mat2);
        draw_texture_ex(&rt.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), flip_y: LFLIP, ..Default::default() });
        gl_use_default_material();
        // rais de lumière (après l'obscurité, comme une lueur)
        let sc = screen_height() / vh;
        g.reset();
        g.scl(sc, sc);
        g.tr(-cam.x, -cam.y);
        let rh = self.rh();
        for r in &self.rooms[ri].bg.rays {
            let (x, w) = (r.0, r.1);
            if x + w * 2.2 + 140.0 - cam.x < 0.0 || x - cam.x > vw { continue; }
            let a = 0.035 + 0.02 * (self.time * 0.7 + r.2).sin();
            let pts = [g.tp(x, T), g.tp(x + w, T), g.tp(x + w * 2.2 + 140.0, rh), g.tp(x + 140.0, rh)];
            let (ct, cb) = (Color::new(0.75, 0.82, 0.95, a), Color::new(0.75, 0.82, 0.95, 0.0));
            let vtx = |p: Vec2, c: Color| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c);
            draw_mesh(&Mesh { vertices: vec![vtx(pts[0], ct), vtx(pts[1], ct), vtx(pts[2], cb), vtx(pts[3], cb)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        }
        self.hud(cam);
    }
}

pub fn rune_sym(g: &G, s: u8, x: f32, y: f32, r: f32, c: Color) {
    match s {
        0 => g.ring(x, y, r * 0.8, r * 0.28, c),
        1 => g.stroke(&Path::new().m(x, y - r).l(x + r * 0.8, y).l(x, y + r).l(x - r * 0.8, y).l(x, y - r), r * 0.26, c),
        _ => g.stroke(&Path::new().m(x, y - r).l(x + r * 0.9, y + r * 0.7).l(x - r * 0.9, y + r * 0.7).l(x, y - r), r * 0.26, c),
    }
}
pub fn gift_icon(g: &G, n: u8, x: f32, y: f32, s: f32, c: Color) {
    match n {
        0 => {
            for d in [-5.0f32, 3.0] {
                g.stroke(&Path::new().m(x + (d - 4.0) * s, y - 8.0 * s).l(x + (d + 4.0) * s, y).l(x + (d - 4.0) * s, y + 8.0 * s), 2.5 * s, c);
            }
        }
        1 => {
            for k in 0..3 {
                let ox = (k as f32 - 1.0) * 5.0 * s;
                g.stroke(&Path::new().m(x + ox - 2.0 * s, y + 8.0 * s).q(x + ox + 4.0 * s, y, x + ox, y - 9.0 * s), 2.2 * s, c);
            }
        }
        _ => {
            g.fill(&Path::new().m(x - 4.0 * s, y - 9.0 * s).l(x + 4.0 * s, y - 9.0 * s).q(x + 12.0 * s, y + 2.0 * s, x + 9.0 * s, y + 10.0 * s).l(x, y + 6.0 * s).l(x - 9.0 * s, y + 10.0 * s).q(x - 12.0 * s, y + 2.0 * s, x - 4.0 * s, y - 9.0 * s), c);
        }
    }
}

pub fn pose_husk(e: &Foe, t: f32) -> Q {
    let mut q = pose();
    if e.kb_t > 0.0 {
        q.lean = -0.4; q.ua = [2.2, 2.0]; q.th = [-0.3, 0.4]; q.kn = [0.6, 0.3];
        return q;
    }
    match e.st {
        St::Wind => { let k = 1.0 - e.stt / 0.45; q.lean = -0.2; q.crouch = 2.0; q.ua = [0.6, 2.4 + k * 0.5]; q.fa = [0.4, 0.5]; q.sw = Some(3.3); q.glow = true; q.th = [-0.5, 0.4]; q.kn = [0.5, 0.6]; }
        St::Lunge => { q.lean = 0.6; q.ua = [-1.0, 1.5]; q.fa = [0.2, 0.0]; q.sw = Some(1.6); q.th = [-0.9, 0.8]; q.kn = [0.6, 0.4]; q.hot = true; }
        St::Rec => { q.lean = 0.35; q.ua = [-0.3, 0.5]; q.fa = [0.3, 0.2]; q.sw = Some(0.55); q.crouch = 1.5; }
        _ if e.b.vx.abs() > 5.0 => {
            let app = e.st == St::App;
            walk(&mut q, e.ph, if app { 0.8 } else { 0.55 }, if app { 0.25 } else { 0.1 });
            q.sw = Some(q.ua[1] + q.fa[1] + 0.5);
        }
        _ => { q.bob = (t * 2.0 + e.t2).sin() * 0.4; q.ua = [-0.1, 0.35]; q.sw = Some(0.6); }
    }
    q
}
pub fn pose_boss(b: &Foe, t: f32) -> Q {
    let mut q = pose();
    q.ua = [-0.1, 0.35]; q.fa = [0.3, 0.2]; q.sw = Some(0.25); q.bob = (t * 2.0).sin() * 0.4;
    if b.bk == 0 { q.ua[0] = 0.9; q.fa[0] = -0.2; q.sw2 = Some(0.0); }
    match b.st {
        St::Walk => { walk(&mut q, t * 7.0, 0.6, 0.15); q.sw = Some(0.5); q.ua[1] = 0.5; q.fa[1] = 0.2; }
        St::Tele | St::Wind => { q.lean = -0.25; q.crouch = 1.5; q.ua = [0.8, 2.9]; q.fa = [0.4, 0.3]; q.sw = Some(3.4); q.glow = true; q.th = [-0.6, 0.5]; q.kn = [0.5, 0.7]; }
        St::Charge | St::Lunge => { walk(&mut q, t * 14.0, 0.9, 0.6); q.ua[1] = 1.4; q.fa[1] = 0.0; q.sw = Some(1.6); q.ua[0] = -1.2; q.hot = true; }
        St::Stun | St::Rec => { q.lean = 0.8; q.tilt = 0.4; q.ua = [0.1, 0.2]; q.fa = [0.2, 0.1]; q.sw = Some(0.1); q.crouch = 2.0; q.kn = [0.6, 0.6]; q.th = [-0.3, 0.3]; }
        St::Crouch => { q.crouch = 4.0; q.th = [-0.9, 0.9]; q.kn = [1.6, 1.6]; q.ua = [0.4, 2.8]; q.sw = Some(3.3); q.glow = true; q.lean = 0.2; }
        St::Air => { q.th = [-0.5, 1.1]; q.kn = [1.2, 1.6]; q.ua = [1.5, 3.1]; q.fa = [0.5, 0.1]; q.sw = Some(3.3); q.flow = 1.0; }
        St::Volley | St::Summon => { q.ua = [1.7, 0.3]; q.fa = [0.3, 0.2]; q.palm = !b.fired; q.glow = !b.fired; q.lean = -0.1; }
        _ => {}
    }
    q
}
