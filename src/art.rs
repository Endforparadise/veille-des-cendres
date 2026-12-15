// Marionnettes articulées (5 classes jouables, soldats, chevalier déchu, Gardien, Roi) et créatures.
// Chaque partie est posée image par image puis rendue dans une cible basse résolution : rendu pixel art.
use crate::gfx::*;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub struct Lim {
    pub hip: f32,
    pub th: f32,
    pub sh: f32,
    pub ua: f32,
    pub fa: f32,
    pub tor: f32,
    pub hr: f32,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Head {
    Hood,
    Helm,
    Bell,
    Hat,
    Horn,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Wpn {
    Sword,
    Bow,
    Daggers,
    Staff,
    Hammer,
}
pub struct Sty {
    pub l: Lim,
    pub tw: f32,
    pub lw: f32,
    pub aw: f32,
    pub cape: u32,
    pub cape_l: u32,
    pub skirt: u32,
    pub trim: u32,
    pub arm_b: u32,
    pub arm: u32,
    pub leg_b: u32,
    pub leg: u32,
    pub boot: u32,
    pub body: u32,
    pub plate: u32,
    pub belt: u32,
    pub head: Head,
    pub hood: u32,
    pub face: u32,
    pub eye: u32,
    pub helm: u32,
    pub helm_d: u32,
    pub blade: u32,
    pub edge: u32,
    pub hilt: u32,
    pub bw: f32,
    pub bl: f32,
    pub hand: u32,
    pub scarf: u32,
    pub lantern: bool,
    pub pauld: u32,
    pub pr: f32,
    pub wpn: Wpn,
    pub shield: u32,
    pub plume: u32,
    pub crown: bool,
}
pub const NONE: u32 = 0;

// proportions « marionnette » : grosse tête, petit corps, jambes courtes
const LH: Lim = Lim { hip: 9.5, th: 4.9, sh: 4.9, ua: 4.0, fa: 3.8, tor: 7.0, hr: 7.0 };

/// Chevalier : heaume à plumet, épée et bouclier
pub const KNIGHT: Sty = Sty {
    l: LH, tw: 7.2, lw: 3.2, aw: 2.8, cape: 0x6e1d22, cape_l: 0x8e2a2c, skirt: 0x4a505e, trim: 0xb8bcc8,
    arm_b: 0x4a4f5c, arm: 0x7c8292, leg_b: 0x2a2d36, leg: 0x3a3e4a, boot: 0x1a1c22, body: 0x5a6070,
    plate: 0xa8aebd, belt: 0x6b4a2a, head: Head::Helm, hood: NONE, face: NONE, eye: 0x6ff0d6,
    helm: 0xb8bcc8, helm_d: 0x6a6f80, blade: 0xeef2f6, edge: 0x6ff0d6, hilt: 0x8a6a3a, bw: 2.2, bl: 16.0,
    hand: 0x7c8292, scarf: NONE, lantern: false, pauld: 0xa8aebd, pr: 3.4, wpn: Wpn::Sword, shield: 0x2e4a7a,
    plume: 0xc0392b, crown: false,
};
/// Archère : capuche verte, arc long, carquois
pub const ARCHER: Sty = Sty {
    l: LH, tw: 6.2, lw: 2.9, aw: 2.5, cape: 0x2f5a3a, cape_l: 0x3f7350, skirt: NONE, trim: NONE,
    arm_b: 0x3a2f22, arm: 0x5b4a36, leg_b: 0x2a241b, leg: 0x3a3226, boot: 0x1e1a14, body: 0x4a3a2a,
    plate: 0x6b5236, belt: 0x8a6a3a, head: Head::Hood, hood: 0x2f5a3a, face: 0xe8dcc8, eye: 0x1c3b2a,
    helm: NONE, helm_d: NONE, blade: 0x8a5a2a, edge: 0xe7e3da, hilt: 0x5a3a1a, bw: 2.0, bl: 13.0,
    hand: 0xe8dcc8, scarf: NONE, lantern: false, pauld: NONE, pr: 0.0, wpn: Wpn::Bow, shield: NONE, plume: NONE,
    crown: false,
};
/// Assassin : masque sombre, écharpe pourpre, deux dagues
pub const ASSASSIN: Sty = Sty {
    l: LH, tw: 6.0, lw: 2.8, aw: 2.4, cape: NONE, cape_l: NONE, skirt: NONE, trim: NONE,
    arm_b: 0x241f2e, arm: 0x3a3348, leg_b: 0x1a1622, leg: 0x2a2433, boot: 0x0f0d14, body: 0x2a2433,
    plate: 0x3d3550, belt: 0x5a3a5a, head: Head::Hood, hood: 0x241f2e, face: 0x14111b, eye: 0xc9c2ff,
    helm: NONE, helm_d: NONE, blade: 0xd8d4e8, edge: 0xc9c2ff, hilt: 0x3a2a3a, bw: 1.7, bl: 9.0,
    hand: 0x3a3348, scarf: 0x8a2a4a, lantern: false, pauld: NONE, pr: 0.0, wpn: Wpn::Daggers, shield: NONE,
    plume: NONE, crown: false,
};
/// Mage : chapeau pointu, robe étoilée, bâton à orbe
pub const MAGE: Sty = Sty {
    l: LH, tw: 6.4, lw: 2.8, aw: 2.5, cape: 0x24305a, cape_l: 0x33447a, skirt: 0x2a3a6a, trim: 0xd8b040,
    arm_b: 0x24305a, arm: 0x3a4f8a, leg_b: 0x161e38, leg: 0x1e2848, boot: 0x10141f, body: 0x2a3a6a,
    plate: 0x3a4f8a, belt: 0xd8b040, head: Head::Hat, hood: 0x2a3a6a, face: 0x0f1020, eye: 0x8fd8ff,
    helm: NONE, helm_d: 0xd8b040, blade: 0x8fd8ff, edge: 0xe6fbff, hilt: 0x6a4a2a, bw: 2.0, bl: 24.0,
    hand: 0xe8dcc8, scarf: NONE, lantern: false, pauld: NONE, pr: 0.0, wpn: Wpn::Staff, shield: NONE,
    plume: NONE, crown: false,
};
/// Berserker : casque à cornes, barbe rousse, marteau de guerre
pub const BERSERK: Sty = Sty {
    l: Lim { hip: 9.5, th: 4.9, sh: 4.9, ua: 4.3, fa: 4.1, tor: 7.6, hr: 7.0 },
    tw: 8.6, lw: 3.7, aw: 3.4, cape: NONE, cape_l: NONE, skirt: 0x4a2a20, trim: 0x8a3a2a,
    arm_b: 0x8a6a50, arm: 0xb88a6a, leg_b: 0x2a221c, leg: 0x3a2f26, boot: 0x1a1510, body: 0x5a3a2a,
    plate: 0x8a5a3a, belt: 0x8a3a2a, head: Head::Horn, hood: NONE, face: NONE, eye: 0xff7a3a,
    helm: 0x5a5560, helm_d: 0x3a3640, blade: 0x7a7880, edge: 0xb0aeb8, hilt: 0x5a3a1a, bw: 3.0, bl: 20.0,
    hand: 0xb88a6a, scarf: NONE, lantern: false, pauld: 0x7a6a5a, pr: 4.6, wpn: Wpn::Hammer, shield: NONE,
    plume: NONE, crown: false,
};
pub const CLASS_STY: [&Sty; 5] = [&KNIGHT, &ARCHER, &ASSASSIN, &MAGE, &BERSERK];

pub const HUSK: Sty = Sty {
    l: Lim { hip: 10.0, th: 5.1, sh: 5.1, ua: 4.4, fa: 4.0, tor: 7.4, hr: 6.4 },
    tw: 7.0, lw: 3.2, aw: 3.0, cape: NONE, cape_l: NONE, skirt: 0x5a2a24, trim: 0x8a4a30,
    arm_b: 0x34303c, arm: 0x58535f, leg_b: 0x26222c, leg: 0x3a3640, boot: 0x15131a, body: 0x46404e,
    plate: 0x6d6a78, belt: 0x2a2026, head: Head::Helm, hood: NONE, face: NONE, eye: 0xe0533d,
    helm: 0x6d6a78, helm_d: 0x45424e, blade: 0xaaa49a, edge: 0xddd5c8, hilt: 0x3a2a22, bw: 2.2, bl: 14.0,
    hand: 0x58535f, scarf: NONE, lantern: false, pauld: 0x7a7686, pr: 3.0, wpn: Wpn::Sword, shield: NONE,
    plume: NONE, crown: false,
};
/// premier boss : le Chevalier Déchu
pub const FALLEN: Sty = Sty {
    l: Lim { hip: 11.0, th: 5.6, sh: 5.6, ua: 4.8, fa: 4.6, tor: 8.4, hr: 6.2 },
    tw: 7.8, lw: 3.4, aw: 3.2, cape: 0x2a1a20, cape_l: 0x3a2028, skirt: 0x3a1c22, trim: 0xe0533d,
    arm_b: 0x2c2834, arm: 0x4a4458, leg_b: 0x201c26, leg: 0x302a38, boot: 0x120f16, body: 0x3a3440,
    plate: 0x5a5068, belt: 0x2a2026, head: Head::Helm, hood: NONE, face: NONE, eye: 0xe0533d,
    helm: 0x4a4458, helm_d: 0x2c2834, blade: 0xb0a8b8, edge: 0xe0533d, hilt: 0x3a2a22, bw: 2.6, bl: 19.0,
    hand: 0x4a4458, scarf: NONE, lantern: false, pauld: 0x5a5068, pr: 3.6, wpn: Wpn::Sword, shield: 0x2a2030,
    plume: 0xe0533d, crown: false,
};
pub const BOSS: Sty = Sty {
    l: Lim { hip: 11.0, th: 5.6, sh: 5.6, ua: 4.8, fa: 4.6, tor: 8.8, hr: 6.6 },
    tw: 9.0, lw: 4.0, aw: 3.6, cape: 0x1b1824, cape_l: 0x262231, skirt: 0x4a1c1a, trim: 0xe0533d,
    arm_b: 0x2a2535, arm: 0x3d3750, leg_b: 0x1e1a27, leg: 0x2f2a3b, boot: 0x14111a, body: 0x2f2a3b,
    plate: 0x4a4560, belt: 0x5a5470, head: Head::Bell, hood: NONE, face: NONE, eye: 0xe0533d,
    helm: 0x3a3548, helm_d: 0x24202e, blade: 0x8f8a99, edge: 0xe0533d, hilt: 0x2a2633, bw: 3.2, bl: 26.0,
    hand: 0x3d3750, scarf: NONE, lantern: false, pauld: 0x4a4560, pr: 4.0, wpn: Wpn::Sword, shield: NONE,
    plume: NONE, crown: false,
};
/// boss final : le Roi Cendré
pub const KING: Sty = Sty {
    l: Lim { hip: 11.0, th: 5.6, sh: 5.6, ua: 4.8, fa: 4.6, tor: 8.8, hr: 6.6 },
    tw: 9.0, lw: 4.0, aw: 3.6, cape: 0x3a1020, cape_l: 0x5a1a30, skirt: 0x5a1a30, trim: 0xd8b040,
    arm_b: 0x3a2a1a, arm: 0x5a4628, leg_b: 0x241a12, leg: 0x3a2a1a, boot: 0x140e0a, body: 0x4a3a20,
    plate: 0x8a7040, belt: 0xd8b040, head: Head::Bell, hood: NONE, face: NONE, eye: 0xff9a3a,
    helm: 0x5a4628, helm_d: 0x3a2a1a, blade: 0xd8d0c0, edge: 0xff9a3a, hilt: 0xd8b040, bw: 3.4, bl: 28.0,
    hand: 0x5a4628, scarf: NONE, lantern: false, pauld: 0x8a7040, pr: 4.4, wpn: Wpn::Sword, shield: NONE,
    plume: NONE, crown: true,
};

#[derive(Clone, Copy)]
pub struct Q {
    pub lean: f32,
    pub bob: f32,
    pub crouch: f32,
    pub th: [f32; 2],
    pub kn: [f32; 2],
    pub ua: [f32; 2],
    pub fa: [f32; 2],
    pub sw: Option<f32>,
    pub sw2: Option<f32>,
    pub flow: f32,
    pub tilt: f32,
    pub glow: bool,
    pub hot: bool,
    pub palm: bool,
    pub pull: f32,
}
pub fn pose() -> Q {
    Q {
        lean: 0.0, bob: 0.0, crouch: 0.0, th: [-0.12, 0.12], kn: [0.15, 0.15], ua: [-0.2, 0.3], fa: [0.35, 0.6],
        sw: None, sw2: None, flow: 0.0, tilt: 0.0, glow: false, hot: false, palm: false, pull: 0.0,
    }
}
pub fn walk(q: &mut Q, ph: f32, amp: f32, lean: f32) {
    let (s, c) = (ph.sin(), ph.cos());
    q.lean = lean;
    q.th = [-s * amp, s * amp];
    q.kn = [c.max(0.0) * 1.4 + 0.15, (-c).max(0.0) * 1.4 + 0.15];
    q.ua = [s * amp * 0.9, -s * amp * 0.9];
    q.fa = [0.9, 0.9];
    q.bob = -c.abs() * 1.4;
}

#[inline]
fn v(a: f32, l: f32) -> Vec2 {
    vec2(a.sin() * l, a.cos() * l)
}
fn seg(g: &G, p: Vec2, a: f32, l: f32, w: f32, c: u32) -> Vec2 {
    let e = p + v(a, l);
    shaded(g, p, e, w, c);
    e
}
/// trait en volume : couleur de base, ombre propre d'un côté, reflet de l'autre (lumière en haut à gauche)
pub fn shaded(g: &G, p: Vec2, e: Vec2, w: f32, c: u32) {
    g.line(p.x, p.y, e.x, e.y, w, hx(c));
    if g.solid.is_some() || w < 1.2 { return; }
    let d = (e - p).normalize_or_zero();
    let mut n = vec2(-d.y, d.x);
    if n.y > 0.0 || (n.y == 0.0 && n.x > 0.0) { n = -n; }
    let (sh, hi) = (p - n * w * 0.24, e - n * w * 0.24);
    g.line(sh.x, sh.y, hi.x, hi.y, w * 0.42, hx(mix_c(c, 0x000000, 0.32)));
    let (a1, b1) = (p + n * w * 0.26, e + n * w * 0.26);
    g.line(a1.x, a1.y, b1.x, b1.y, w * 0.28, hx(mix_c(c, 0xffffff, 0.3)));
}
fn mix_c(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| -> f32 { ((a >> s) & 255) as f32 * (1.0 - t) + ((b >> s) & 255) as f32 * t };
    ((ch(16) as u32) << 16) | ((ch(8) as u32) << 8) | ch(0) as u32
}

/// deux yeux ovales qui brillent, avec un reflet
fn eyes(g: &G, x0: f32, x1: f32, y: f32, r: f32, c: u32, glow: bool) {
    let c = if glow { 0xfff0e0 } else { c };
    for x in [x0, x1] {
        g.circ(x, y, r * 0.3, ha(c, 0.22));
        g.ell(x, y, r * 0.13, r * 0.2, 0.0, hx(c));
        g.circ(x - r * 0.04, y - r * 0.07, r * 0.045, ha(0xffffff, 0.9));
    }
}

fn head(g: &G, x: f32, y: f32, s: &Sty, k: f32, q: &Q, time: f32) {
    let r = s.l.hr * k;
    let wv = (time * 8.0).sin() * k * (1.0 + q.flow);
    match s.head {
        Head::Hood => {
            g.fill(
                &Path::new().m(x - r * 0.5, y - r * 0.8).q(x - r * 1.6, y - r * 0.2, x - r * 1.9 + wv * 0.5, y + r * 0.9 + wv).l(x - r * 0.2, y + r * 0.5),
                hx(s.hood),
            );
            g.circ(x, y, r, hx(s.hood));
            g.ell(x + r * 0.38, y + r * 0.1, r * 0.58, r * 0.72, 0.0, hx(s.face));
            eyes(g, x + r * 0.12, x + r * 0.62, y + r * 0.02, r, s.eye, q.glow);
        }
        Head::Helm => {
            if s.plume != NONE {
                g.stroke(&Path::new().m(x, y - r * 0.9).q(x - r * 1.2, y - r * 2.1 + wv * 0.4, x - r * 2.7 + wv * 0.3, y - r * 0.9 + wv), 2.6 * k, hx(s.plume));
            }
            g.fill(&Path::new().arc(x, y, r, PI, TAU).l(x + r, y + r * 0.7).l(x - r, y + r * 0.7), hx(s.helm));
            g.rect(x - r, y + r * 0.1, r * 2.0, r * 0.6, hx(s.helm_d));
            g.ell(x + r * 0.5, y + r * 0.08, r * 0.5, r * 0.2, 0.0, hx(0x0a0810));
            for j in 0..5 { let a = PI + 0.35 + j as f32 * 0.6; g.circ(x + a.cos() * r * 0.88, y + r * 0.18 + a.sin() * r * 0.05, k * 0.32, hx(s.helm)); }
            for j in 0..3 { g.circ(x + r * 0.55 + j as f32 * r * 0.14, y + r * 0.48, k * 0.22, hx(0x0a0810)); }
            eyes(g, x + r * 0.28, x + r * 0.72, y + r * 0.08, r * 0.8, s.eye, q.glow);
            if s.plume == NONE {
                g.rect(x - k * 0.6, y - r - k * 2.5, k * 1.4, k * 2.6, hx(if s.trim != NONE { s.trim } else { s.helm }));
            } else {
                g.rect(x - r * 0.15, y - r * 0.95, r * 0.3, r * 1.6, hx(s.helm_d));
            }
        }
        Head::Bell => {
            g.fill(
                &Path::new().m(x - r * 1.05, y + r * 0.8).q(x - r * 1.1, y - r * 1.3, x, y - r * 1.35).q(x + r * 1.1, y - r * 1.3, x + r * 1.05, y + r * 0.8),
                hx(s.helm),
            );
            g.rect(x - r * 1.25, y + r * 0.6, r * 2.5, r * 0.4, hx(s.helm_d));
            if !s.crown {
                g.rect(x - k * 0.8, y - r * 1.75, k * 1.6, r * 0.5, hx(s.helm_d));
            }
            g.ell(x + r * 0.38, y - r * 0.1, r * 0.6, r * 0.22, 0.0, hx(0x0a0810));
            eyes(g, x + r * 0.15, x + r * 0.62, y - r * 0.1, r * 0.75, s.eye, q.glow);
            if s.crown {
                let (by, gold) = (y - r * 1.2, hx(0xd8b040));
                g.rect(x - r * 0.95, by - r * 0.3, r * 1.9, r * 0.32, gold);
                for i in 0..3 {
                    let cx = x - r * 0.7 + i as f32 * r * 0.7;
                    let hgt = if i == 1 { 0.95 } else { 0.7 };
                    g.fill(&Path::new().m(cx - r * 0.25, by - r * 0.28).l(cx, by - r * hgt - r * 0.3).l(cx + r * 0.25, by - r * 0.28), gold);
                }
                g.circ(x, by - r * 0.15, r * 0.14, hx(0xe0533d));
            }
        }
        Head::Hat => {
            g.circ(x, y, r * 0.95, hx(s.face));
            eyes(g, x + r * 0.18, x + r * 0.62, y + r * 0.05, r, s.eye, q.glow);
            g.fill(&Path::new().m(x - r * 0.95, y - r * 0.55).q(x - r * 0.4, y - r * 2.1, x - r * 1.5 + wv * 0.6, y - r * 3.1 + wv * 0.3).q(x + r * 0.4, y - r * 1.7, x + r * 0.95, y - r * 0.55), hx(s.hood));
            g.rect(x - r * 0.9, y - r * 0.95, r * 1.8, r * 0.38, hx(s.helm_d));
            g.ell(x + r * 0.1, y - r * 0.5, r * 1.9, r * 0.36, 0.0, hx(s.hood));
            g.circ(x - r * 1.5 + wv * 0.6, y - r * 3.1 + wv * 0.3, k * 0.9, hx(0xd8b040));
        }
        Head::Horn => {
            for (sx, dx) in [(-0.55f32, -1.0f32), (0.45, 1.0)] {
                let (bx, by) = (x + r * sx, y - r * 0.5);
                let (tx, ty) = (bx + dx * r * 1.1, by - r * 1.5);
                g.stroke(&Path::new().m(bx, by).q(bx + dx * r * 1.2, by - r * 0.1, tx, ty), 2.2 * k, hx(s.trim));
                g.line(tx - dx * k * 0.5, ty + k, tx + dx * k * 0.2, ty - k * 0.6, 1.2 * k, hx(0xf2ead8));
            }
            g.fill(&Path::new().m(x + r * 0.1, y + r * 0.3).l(x + r * 1.1, y + r * 0.4).q(x + r * 0.9, y + r * 1.4, x + r * 0.2, y + r * 1.7), hx(0xa85a2a));
            g.fill(&Path::new().arc(x, y, r, PI, TAU).l(x + r, y + r * 0.45).l(x - r, y + r * 0.45), hx(s.helm));
            g.rect(x - r, y - r * 0.05, r * 2.0, r * 0.45, hx(s.helm_d));
            g.rect(x + r * 0.3, y - r * 0.15, k * 1.2, r * 0.9, hx(s.helm_d));
            eyes(g, x + r * 0.45, x + r * 0.8, y + r * 0.15, r * 0.7, s.eye, q.glow);
        }
    }
}

/// arme tenue en `a`, orientée selon le vecteur unitaire `b`
fn weapon(g: &G, s: &Sty, q: &Q, a: Vec2, b: Vec2, k: f32, small: bool) {
    let (ax, ay, bx, by) = (a.x, a.y, b.x, b.y);
    let hot = q.hot;
    match s.wpn {
        Wpn::Sword | Wpn::Daggers => {
            let bl = if small { s.bl * 0.85 } else { s.bl };
            let gw = if s.wpn == Wpn::Daggers { 1.6 } else { 2.6 };
            g.line_butt(ax - bx * 2.0 * k, ay - by * 2.0 * k, ax + bx * 2.2 * k, ay + by * 2.2 * k, 1.6 * k, hx(s.hilt));
            g.line_butt(
                ax + bx * 2.2 * k - by * gw * k,
                ay + by * 2.2 * k + bx * gw * k,
                ax + bx * 2.2 * k + by * gw * k,
                ay + by * 2.2 * k - bx * gw * k,
                1.4 * k,
                hx(s.hilt),
            );
            let (tx, ty) = (ax + bx * bl * k, ay + by * bl * k);
            let bc = if hot { 0xffffff } else { s.blade };
            g.line_butt(ax + bx * 2.6 * k, ay + by * 2.6 * k, tx - bx * 1.5 * k, ty - by * 1.5 * k, s.bw * k, hx(bc));
            let hw = s.bw * 0.5 * k;
            g.fill(
                &Path::new()
                    .m(tx - bx * 1.6 * k - by * hw, ty - by * 1.6 * k + bx * hw)
                    .l(tx, ty)
                    .l(tx - bx * 1.6 * k + by * hw, ty - by * 1.6 * k - bx * hw),
                hx(bc),
            );
            let ew = s.bw * 0.3 * k;
            g.line_butt(ax + bx * 3.0 * k - by * ew, ay + by * 3.0 * k + bx * ew, tx - bx * 2.0 * k - by * ew, ty - by * 2.0 * k + bx * ew, 0.7 * k, hx(s.edge));
        }
        Wpn::Hammer => {
            let bl = s.bl;
            g.line_butt(ax - bx * 4.0 * k, ay - by * 4.0 * k, ax + bx * bl * k, ay + by * bl * k, 1.9 * k, hx(s.hilt));
            let c = vec2(ax + bx * (bl - 1.5) * k, ay + by * (bl - 1.5) * k);
            let p = vec2(-by, bx);
            let (hw, hd) = (6.5 * k, 3.4 * k);
            let col = hx(if hot { 0xffffff } else { s.blade });
            let pts = [c + p * hw - b * hd, c + p * hw + b * hd, c - p * hw * 0.8 + b * hd, c - p * hw * 0.8 - b * hd];
            g.fill(&Path::new().m(pts[0].x, pts[0].y).l(pts[1].x, pts[1].y).l(pts[2].x, pts[2].y).l(pts[3].x, pts[3].y), col);
            g.line_butt(pts[0].x, pts[0].y, pts[1].x, pts[1].y, 1.6 * k, hx(s.edge));
            g.line_butt(c.x - b.x * hd, c.y - b.y * hd, c.x + b.x * hd, c.y + b.y * hd, 1.0 * k, hx(0x3a3640));
        }
        Wpn::Staff => {
            let bl = s.bl;
            g.line_butt(ax - bx * 9.0 * k, ay - by * 9.0 * k, ax + bx * bl * k, ay + by * bl * k, 1.6 * k, hx(s.hilt));
            let (tx, ty) = (ax + bx * (bl + 1.5) * k, ay + by * (bl + 1.5) * k);
            g.stroke(&Path::new().m(tx - by * 2.6 * k - bx * 2.0 * k, ty + bx * 2.6 * k - by * 2.0 * k).q(tx - by * 3.4 * k + bx * 2.0 * k, ty + bx * 3.4 * k + by * 2.0 * k, tx + bx * 3.4 * k, ty + by * 3.4 * k), 1.2 * k, hx(s.hilt));
            let r = if q.glow { 3.4 } else { 2.5 } * k;
            g.circ(tx, ty, r * 1.5, ha(s.blade, 0.35));
            g.circ(tx, ty, r, hx(s.blade));
            g.circ(tx - r * 0.3, ty - r * 0.3, r * 0.45, hx(s.edge));
        }
        Wpn::Bow => {
            let l = s.bl * k;
            let p = vec2(-by, bx);
            let t1 = a + p * l - b * l * 0.35;
            let t2 = a - p * l - b * l * 0.35;
            let ctrl = a + b * l * 0.35;
            g.stroke(&Path::new().m(t1.x, t1.y).q(ctrl.x, ctrl.y, t2.x, t2.y), 1.9 * k, hx(s.blade));
            g.circ(t1.x, t1.y, 0.9 * k, hx(s.hilt));
            g.circ(t2.x, t2.y, 0.9 * k, hx(s.hilt));
            let sp = a - b * (l * 0.35 + q.pull * l * 0.6);
            g.stroke(&Path::new().m(t1.x, t1.y).l(sp.x, sp.y).l(t2.x, t2.y), 0.6 * k, hx(s.edge));
            if q.pull > 0.05 {
                let tip = a + b * l * 0.55;
                g.line_butt(sp.x, sp.y, tip.x, tip.y, 0.9 * k, hx(0xd8d0c0));
                g.fill(&Path::new().m(tip.x + p.x * 1.3 * k, tip.y + p.y * 1.3 * k).l(tip.x + b.x * 2.6 * k, tip.y + b.y * 2.6 * k).l(tip.x - p.x * 1.3 * k, tip.y - p.y * 1.3 * k), hx(0xe7e3da));
            }
            g.rect(a.x - 1.0 * k, a.y - 1.6 * k, 2.0 * k, 3.2 * k, hx(s.hilt));
        }
    }
}

/// dessine une marionnette dont les pieds sont en (0,0) du repère courant
pub fn puppet(g: &mut G, q: &Q, s: &Sty, k: f32, time: f32) {
    let l = s.l;
    let fl = q.flow;
    let wv = (time * 9.0).sin() * (1.0 + fl);
    let hxp = 0.0;
    let hy = -(l.hip - q.bob - q.crouch) * k;
    let ta = PI - q.lean;
    let nk = vec2(hxp + ta.sin() * l.tor * k, hy + ta.cos() * l.tor * k);
    let sh = vec2(nk.x - ta.sin() * 1.6 * k, nk.y - ta.cos() * 1.6 * k);
    if s.wpn == Wpn::Bow {
        // carquois dans le dos
        g.save();
        g.tr(sh.x - 2.5 * k, sh.y + 3.0 * k);
        g.rot(0.45 - q.lean * 0.5);
        g.rect(-1.8 * k, -4.5 * k, 3.6 * k, 10.0 * k, hx(0x5a3a1a));
        for i in 0..3 {
            g.line_butt(-1.0 * k + i as f32 * k, -4.5 * k, -1.2 * k + i as f32 * 1.3 * k, -7.5 * k, 1.0 * k, hx(0xe7e3da));
        }
        g.restore();
    }
    if s.cape != NONE {
        g.fill(
            &Path::new()
                .m(sh.x + 1.5 * k, sh.y - k)
                .q(hxp - (6.0 + fl * 7.0) * k, hy - 3.0 * k, hxp - (5.0 + fl * 11.0) * k, hy + (8.0 - fl * 5.0) * k + wv * 0.7 * k)
                .l(hxp - (1.0 + fl * 4.0) * k, hy + (6.0 - fl * 2.0) * k + wv * 0.4 * k)
                .l(hxp + 2.5 * k, hy + 2.0 * k),
            hx(s.cape),
        );
        g.fill(&Path::new().m(sh.x + 1.5 * k, sh.y - k).l(hxp + 2.5 * k, hy + 2.0 * k).l(hxp + 0.5 * k, hy + 3.0 * k), hx(s.cape_l));
    }
    if s.scarf != NONE {
        g.stroke(
            &Path::new().m(nk.x, nk.y + k).q(nk.x - (5.0 + fl * 4.0) * k, nk.y + wv * 0.8 * k, nk.x - (9.0 + fl * 9.0) * k, nk.y + (3.0 - fl * 2.0) * k + wv * 1.4 * k),
            1.8 * k,
            hx(s.scarf),
        );
    }
    let hip = vec2(hxp, hy);
    let arm = |g: &G, i: usize, c: u32| {
        let e = seg(g, sh, q.ua[i], l.ua * k, s.aw * k, c);
        seg(g, e, q.ua[i] + q.fa[i], l.fa * k, (s.aw - 0.4) * k, c)
    };
    let leg = |g: &mut G, i: usize, c: u32| {
        let kn = seg(g, hip, q.th[i], l.th * k, s.lw * k, c);
        let a2 = q.th[i] - q.kn[i];
        let f = seg(g, kn, a2, l.sh * k, (s.lw - 0.3) * k, c);
        g.save();
        g.tr(f.x, f.y);
        g.rot(-a2 * 0.5);
        // botte : tige à revers, bout arrondi, semelle
        let boot = Path::new().m(-1.8 * k, -2.4 * k).l(1.4 * k, -2.4 * k).l(1.5 * k, -1.2 * k).q(3.8 * k, -1.0 * k, 3.6 * k, 0.6 * k).l(3.6 * k, 1.3 * k).l(-2.0 * k, 1.3 * k);
        g.fill(&boot, hx(s.boot));
        if g.solid.is_none() {
            g.rect(-2.0 * k, 0.6 * k, 5.6 * k, 0.7 * k, hx(mix_c(s.boot, 0x000000, 0.5)));
            g.rect(-2.0 * k, -2.6 * k, 3.6 * k, 0.9 * k, hx(mix_c(s.boot, 0xffffff, 0.22)));
            g.line(0.2 * k, -1.0 * k, 2.4 * k, -0.6 * k, 0.4 * k, ha(0xffffff, 0.18));
        }
        g.restore();
        if s.pauld != NONE && g.solid.is_none() {
            g.circ(kn.x, kn.y, s.lw * 0.62 * k, hx(s.plate));
            g.circ(kn.x - 0.4 * k, kn.y - 0.4 * k, s.lw * 0.25 * k, ha(0xffffff, 0.35));
        }
    };
    let a0 = arm(g, 0, s.arm_b);
    if s.wpn == Wpn::Daggers {
        let sw2 = q.sw2.unwrap_or(q.ua[0] + q.fa[0] + 0.35);
        weapon(g, s, q, a0, v(sw2, 1.0), k, true);
    }
    if s.shield != NONE {
        g.save();
        g.tr(a0.x, a0.y);
        g.rot(q.sw2.unwrap_or(0.0) * 0.25);
        let p = Path::new().m(-5.0 * k, -6.0 * k).l(5.0 * k, -6.0 * k).l(5.0 * k, 1.0 * k).q(4.0 * k, 6.0 * k, 0.0, 9.0 * k).q(-4.0 * k, 6.0 * k, -5.0 * k, 1.0 * k).l(-5.0 * k, -6.0 * k);
        g.fill(&p, hx(s.shield));
        g.stroke(&p, 1.1 * k, hx(if s.trim != NONE { s.trim } else { 0xc8ccd8 }));
        g.rect(-0.7 * k, -4.5 * k, 1.4 * k, 10.0 * k, hx(0xd8b040));
        g.rect(-3.5 * k, -1.8 * k, 7.0 * k, 1.4 * k, hx(0xd8b040));
        g.restore();
    }
    leg(g, 0, s.leg_b);
    if s.skirt != NONE {
        g.fill(
            &Path::new()
                .m(hxp - 3.5 * k, hy - 2.5 * k)
                .l(hxp + 3.5 * k, hy - 2.5 * k)
                .l(hxp + (5.0 + q.lean * 3.0) * k, hy + 6.0 * k + wv * 0.4 * k)
                .l(hxp - (6.0 + fl * 4.0) * k, hy + 6.0 * k - wv * 0.4 * k),
            hx(s.skirt),
        );
        g.rect(hxp - (6.0 + fl * 4.0) * k, hy + 5.0 * k, (11.0 + fl * 4.0 + q.lean * 3.0) * k, 1.3 * k, hx(s.trim));
    }
    shaded(g, hip, nk, s.tw * k, s.body);
    g.line(hxp + s.tw * 0.28 * k, hy - k, nk.x + s.tw * 0.28 * k, nk.y + k, s.tw * 0.4 * k, hx(s.plate));
    torso_details(g, s, hip, q.lean, l.tor * k, s.tw * k, k, wv);
    leg(g, 1, s.leg);
    g.rect(hxp - 3.4 * k, hy - 1.6 * k, 7.0 * k, 1.9 * k, hx(s.belt));
    if g.solid.is_none() {
        // boucle et bourse
        g.rect(hxp + 0.6 * k, hy - 1.9 * k, 2.0 * k, 2.4 * k, hx(0xd8b040));
        g.rect(hxp + 1.1 * k, hy - 1.3 * k, 1.0 * k, 1.2 * k, hx(s.belt));
        g.fill(&Path::new().m(hxp - 3.0 * k, hy - 0.4 * k).l(hxp - 0.8 * k, hy - 0.4 * k).q(hxp - 0.6 * k, hy + 2.6 * k, hxp - 1.9 * k, hy + 2.8 * k).q(hxp - 3.2 * k, hy + 2.6 * k, hxp - 3.0 * k, hy - 0.4 * k), hx(mix_c(s.belt, 0x000000, 0.25)));
    }
    if s.lantern {
        g.rect(hxp + 2.5 * k, hy, 2.6 * k, 3.4 * k, hx(0x6ff0d6));
        g.rect(hxp + 2.5 * k, hy - 0.6 * k, 2.6 * k, k, hx(0x2a2838));
    }
    let hc = nk + vec2((ta - q.tilt).sin(), (ta - q.tilt).cos()) * (l.hr + 0.6) * k;
    head(g, hc.x, hc.y, s, k, q, time);
    if g.solid.is_none() && matches!(s.head, Head::Helm | Head::Bell | Head::Horn) {
        // reflet spéculaire du métal
        let r = l.hr * k;
        g.ell(hc.x - r * 0.3, hc.y - r * 0.55, r * 0.42, r * 0.16, -0.45, ha(0xffffff, 0.35));
        g.ell(hc.x - r * 0.45, hc.y - r * 0.5, r * 0.12, r * 0.07, -0.45, ha(0xffffff, 0.7));
    }
    if s.pauld != NONE {
        g.fill(&Path::new().arc(sh.x + 0.5 * k, sh.y + 0.5 * k, s.pr * k, PI, TAU), hx(s.pauld));
        g.rect(sh.x - (s.pr - 0.5) * k, sh.y + 0.4 * k, s.pr * 2.0 * k, 1.4 * k, hx(s.pauld));
    }
    let a = arm(g, 1, s.arm);
    let sw = q.sw.unwrap_or(q.ua[1] + q.fa[1] + 0.35);
    if q.palm {
        let p = v(q.ua[0] + q.fa[0], (l.ua + l.fa) * k);
        g.circ(sh.x + p.x, sh.y + p.y, 2.2 * k * (1.0 + (time * 20.0).sin() * 0.2), ha(s.edge, 0.85));
    }
    weapon(g, s, q, a, v(sw, 1.0), k, false);
    g.circ(a.x, a.y, 1.45 * k, hx(s.hand));
    if g.solid.is_none() {
        g.circ(a.x - 0.4 * k, a.y - 0.4 * k, 0.55 * k, ha(0xffffff, 0.25));
        let fa = q.ua[1] + q.fa[1];
        let c0 = a - v(fa, 1.6 * k);
        let n = vec2(fa.cos(), -fa.sin()) * s.aw * 0.55 * k;
        g.line(c0.x - n.x, c0.y - n.y, c0.x + n.x, c0.y + n.y, 0.9 * k, hx(mix_c(s.hand, 0x000000, 0.35)));
    }
}

/// détails du buste, dessinés dans le repère du torse (y vers le haut négatif, de la hanche au cou)
fn torso_details(g: &mut G, s: &Sty, hip: Vec2, lean: f32, tor: f32, tw: f32, k: f32, wv: f32) {
    if g.solid.is_some() { return; }
    g.save();
    g.tr(hip.x, hip.y);
    g.rot(lean);
    let (w, h) = (tw * 0.5, tor);
    let gold = hx(0xd8b040);
    let dark = |c: u32| hx(mix_c(c, 0x000000, 0.35));
    match s.wpn {
        Wpn::Sword if s.shield != NONE && s.cape != NONE && s.plume != NONE && s.eye != 0xe0533d => {
            // chevalier : cotte de mailles, tabard brodé d'un soleil
            for r in 0..4 {
                let y = -h * 0.95 + r as f32 * 1.3 * k;
                let mut x = -w * 0.9;
                while x < w * 0.9 { g.stroke(&Path::new().arc(x, y, 0.55 * k, 0.0, PI), 0.35 * k, ha(0xd8dce6, 0.55)); x += 1.1 * k; }
            }
            let tab = Path::new().m(-w * 0.62, -h * 0.72).l(w * 0.62, -h * 0.72).l(w * 0.55, 3.4 * k + wv * 0.2 * k).l(0.0, 4.6 * k + wv * 0.3 * k).l(-w * 0.55, 3.4 * k - wv * 0.2 * k);
            g.fill(&tab, hx(s.cape));
            g.stroke(&tab, 0.45 * k, gold);
            let (sx, sy) = (0.0, -h * 0.38);
            for j in 0..8 { let a = j as f32 * PI / 4.0; g.line(sx + a.cos() * 0.9 * k, sy + a.sin() * 0.9 * k, sx + a.cos() * 1.9 * k, sy + a.sin() * 1.9 * k, 0.4 * k, gold); }
            g.circ(sx, sy, 0.9 * k, gold);
        }
        Wpn::Bow => {
            // archère : gilet lacé, sangle du carquois
            g.line(-w * 0.2, -h * 0.9, -w * 0.2, -h * 0.1, 0.5 * k, dark(s.body));
            for j in 0..4 {
                let y = -h * 0.85 + j as f32 * h * 0.2;
                g.line(-w * 0.45, y, w * 0.05, y + h * 0.1, 0.35 * k, hx(0xe8dcc8));
                g.line(w * 0.05, y, -w * 0.45, y + h * 0.1, 0.35 * k, hx(0xe8dcc8));
            }
            g.line(-w * 1.0, -h * 0.95, w * 0.9, -h * 0.1, 0.9 * k, hx(0x5a3a1a));
            g.rect(w * 0.1 - 0.6 * k, -h * 0.5 - 0.6 * k, 1.2 * k, 1.2 * k, gold);
        }
        Wpn::Daggers => {
            // assassin : sangles croisées à boucles, fourreau
            g.line(-w, -h * 0.95, w, -h * 0.1, 0.8 * k, hx(0x3a2030));
            g.line(w, -h * 0.95, -w, -h * 0.1, 0.8 * k, hx(0x3a2030));
            g.rect(-0.7 * k, -h * 0.55 - 0.7 * k, 1.4 * k, 1.4 * k, hx(0xb8b0c8));
            g.line(w * 0.7, -h * 0.4, w * 1.1, -h * 0.05, 1.0 * k, hx(0x241f2e));
            for j in 0..3 { g.circ(-w * 0.6 + j as f32 * w * 0.6, -h * 0.18, 0.35 * k, hx(0x8a2a4a)); }
        }
        Wpn::Staff => {
            // mage : pan de robe à galon doré, runes brodées, col
            g.line(0.0, -h * 0.95, 0.0, 3.0 * k, w * 0.5, dark(s.body));
            g.line(-w * 0.25, -h * 0.95, -w * 0.25, 3.0 * k, 0.4 * k, gold);
            g.line(w * 0.25, -h * 0.95, w * 0.25, 3.0 * k, 0.4 * k, gold);
            for j in 0..3 { let y = -h * 0.7 + j as f32 * h * 0.28; g.circ(0.0, y, 0.45 * k, hx(0x8fd8ff)); }
            g.ell(0.0, -h * 0.98, w * 0.8, 1.0 * k, 0.0, hx(mix_c(s.cape, 0xffffff, 0.1)));
        }
        Wpn::Hammer => {
            // berserker : col de fourrure, sangles en X, cicatrice
            for j in 0..7 { let x = -w * 0.95 + j as f32 * w * 0.32; g.ell(x, -h * 0.98, 1.2 * k, 1.6 * k, 0.3 * (j as f32 - 3.0) * 0.2, hx(if j % 2 == 0 { 0x8a6a4a } else { 0x6a4a32 })); }
            g.line(-w * 0.9, -h * 0.8, w * 0.8, -h * 0.05, 0.9 * k, hx(0x3a2418));
            g.circ(w * 0.0, -h * 0.42, 0.8 * k, hx(0x9a9aa8));
            g.line(w * 0.3, -h * 0.75, w * 0.6, -h * 0.55, 0.3 * k, hx(0xd88a6a));
        }
        _ => {
            if s.pauld != NONE {
                // soldats et boss : plastron riveté
                for j in 0..3 { let y = -h * 0.8 + j as f32 * h * 0.3; g.line(-w * 0.7, y, w * 0.7, y, 0.3 * k, ha(0x000000, 0.35)); g.circ(-w * 0.55, y + 0.6 * k, 0.3 * k, ha(0xffffff, 0.5)); g.circ(w * 0.55, y + 0.6 * k, 0.3 * k, ha(0xffffff, 0.5)); }
            }
            if s.crown {
                g.line(0.0, -h * 0.95, 0.0, -h * 0.1, 0.6 * k, gold);
                g.circ(0.0, -h * 0.55, 1.1 * k, hx(0xe0533d));
            }
        }
    }
    g.restore();
}

/// scarabée rampant : 6 pattes en tripode, carapace segmentée, mandibules
pub fn beetle(g: &G, t2: f32, kb: bool, el: bool) {
    let (ox, oy) = (0.0, 0.0);
    let ph = t2 * 15.0;
    let bob = if kb { -2.0 } else { ph.sin().abs() };
    let by = oy - 9.0 + bob;
    for back in [true, false] {
        for i in 0..3 {
            let fi = i as f32;
            let p = ph + fi * 2.1 + if back { PI } else { 0.0 };
            let sw = p.sin() * 0.55;
            let lift = p.cos().max(0.0) * 2.5;
            let (hxx, hy) = (ox - 7.0 + fi * 7.0, by + 3.0);
            let kx = hxx + sw.sin() * 5.0 + (fi - 1.0) * 3.0;
            let ky = hy - 6.0 - lift;
            let fx = kx + sw.sin() * 4.0 + (fi - 1.0) * 2.0;
            let c = if back { 0x33293f } else { 0x5c4b72 };
            g.stroke(&Path::new().m(hxx, hy).l(kx, ky).l(fx, oy - lift * 0.6), if back { 1.8 } else { 2.2 }, hx(c));
            if !back {
                g.rect(kx - 1.0, ky - 1.0, 2.0, 2.0, hx(0x7a6694));
            }
        }
    }
    g.fill(&Path::new().ell(ox, by, 14.0, 10.0, 0.0, PI, TAU).l(ox + 14.0, by + 3.0).l(ox - 14.0, by + 3.0), hx(0x2e2438));
    g.fill(&Path::new().ell(ox - 1.0, by - 1.0, 11.0, 7.5, 0.0, PI, TAU), hx(0x43355a));
    for x in [-5.0f32, 1.0, 7.0] {
        g.line(ox + x, by - 8.0 + x.abs() * 0.3, ox + x - 1.0, by + 2.0, 1.0, hx(0x2e2438));
    }
    g.rect(ox - 6.0, by - 8.0, 7.0, 1.5, hx(0x6b5a86));
    g.rect(ox - 9.0, by - 5.0, 4.0, 1.0, hx(0x6b5a86));
    if el {
        for x in [-6.0, 0.0, 6.0] {
            g.fill(&Path::new().m(ox + x - 2.0, by - 8.0).l(ox + x, by - 13.0).l(ox + x + 2.0, by - 8.0), hx(0xe0533d));
        }
    }
    let (hxx, hy) = (ox + 14.0, by + 1.0);
    g.circ(hxx, hy, 5.0, hx(0x1f1828));
    let m = if kb { 0.8 } else { 0.25 + (t2 * 6.0).sin().abs() * 0.45 };
    for s in [-1.0f32, 1.0] {
        let tip = hy + s * (1.0 + m * 4.0);
        g.fill(
            &Path::new().m(hxx + 3.0, hy + s * 0.5).q(hxx + 8.0, hy + s * (1.5 + m * 4.5), hxx + 11.0, tip - s * 2.0).l(hxx + 7.0, hy + s * (1.0 + m * 2.0)),
            hx(0x8a7898),
        );
    }
    let an = (t2 * 4.0).sin() * 0.3;
    g.stroke(&Path::new().m(hxx + 1.0, hy - 4.0).q(hxx + 5.0, hy - 10.0 + an * 3.0, hxx + 10.0, hy - 11.0 + an * 4.0), 1.0, hx(0x3a3048));
    g.rect(hxx + 1.0, hy - 2.0, 2.4, 2.4, hx(0xe0533d));
}

/// phalène : 4 ailes battantes à ocelles, antennes, pattes pendantes
pub fn moth(g: &mut G, t2: f32, ag: bool) {
    let ox = 0.0;
    let fl = (t2 * if ag { 18.0 } else { 12.0 }).sin();
    let cy = -14.0;
    let sweep = if ag { 0.35 } else { 0.0 };
    let wing = |g: &mut G, len: f32, wid: f32, ang: f32, lift: f32, c1: u32, c2: u32, spot: bool| {
        g.save();
        g.tr(ox, cy);
        g.rot(ang);
        g.scl(1.0, lift);
        g.fill(&Path::new().m(0.0, 0.0).q(len * 0.4, -wid, len, -wid * 0.4).q(len * 0.9, wid * 0.5, 0.0, 2.0), hx(c1));
        g.fill(&Path::new().m(len * 0.55, -wid * 0.3).q(len * 0.95, -wid * 0.5, len * 0.92, -wid * 0.05), hx(c2));
        if spot {
            g.circ(len * 0.58, -wid * 0.35, 2.6, hx(0xe7dccb));
            g.circ(len * 0.58, -wid * 0.35, 1.2, hx(0xe0533d));
        }
        g.restore();
    };
    let up = 0.25 + (fl + 1.0) * 0.5;
    wing(g, 13.0, 7.0, PI + 0.5 + sweep, -up, 0x6e665d, 0x8f877f, false);
    wing(g, 12.0, 6.0, -0.5 - sweep, -up, 0x6e665d, 0x8f877f, false);
    wing(g, 17.0, 9.0, PI + 0.15 + sweep, up, 0x8f877f, 0xb5ab9e, true);
    wing(g, 16.0, 9.0, -0.15 - sweep, up, 0x8f877f, 0xb5ab9e, true);
    for i in 0..3 {
        let fi = i as f32;
        let sw = (t2 * 5.0 + fi).sin() * 1.5;
        g.line(ox - 2.0 + fi * 2.0, cy + 4.0, ox - 3.0 + fi * 2.0 + sw, cy + 10.0, 1.0, hx(0x5e5852));
    }
    g.ell(ox, cy + 5.0, 3.0, 7.0, 0.0, hx(0xcfc6b8));
    g.ell(ox, cy - 1.0, 3.6, 4.0, 0.0, hx(0xe7dccb));
    for k in 0..3 {
        let y = cy + 3.0 + k as f32 * 2.5;
        g.line_butt(ox - 1.0, y, ox + 1.0, y, 0.8, hx(0xa69c8e));
    }
    let an = (t2 * 3.0).sin() * 0.3;
    for s in [-1.0f32, 1.0] {
        g.stroke(&Path::new().m(ox + s, cy - 4.0).q(ox + s * 4.0, cy - 9.0 + an, ox + s * 7.0, cy - 10.0 + an * 2.0), 1.0, hx(0xcfc6b8));
    }
    g.rect(ox - 2.5, cy - 2.0, 1.8, 1.8, hx(0xe0533d));
    g.rect(ox + 0.7, cy - 2.0, 1.8, 1.8, hx(0xe0533d));
}

/// cracheur : racines, tige à deux segments, bulbe dont les pétales s'ouvrent avant le tir
pub fn pod(g: &mut G, t2: f32, ch: f32, rec: f32, elite: bool) {
    let (ox, oy) = (0.0, 0.0);
    let ch = (ch / 0.5).clamp(0.0, 1.0);
    let rec = rec.max(0.0) / 0.3;
    let sway = (t2 * 2.0).sin() * 0.12 - rec * 0.5 + ch * 0.15;
    for s in [-1.0f32, 1.0] {
        g.stroke(&Path::new().m(ox, oy - 2.0).q(ox + s * 6.0, oy - 1.0, ox + s * 10.0, oy), 2.0, hx(0x2a1f24));
    }
    g.fill(&Path::new().ell(ox, oy - 2.0, 6.0, 3.0, 0.0, PI, TAU), hx(0x2a1f24));
    let (a1, a2, l1, l2) = (sway, sway * 1.6, 9.0, 8.0);
    let (x1, y1) = (ox + a1.sin() * l1, oy - 3.0 - a1.cos() * l1);
    let (x2, y2) = (x1 + a2.sin() * l2, y1 - a2.cos() * l2);
    g.stroke(&Path::new().m(ox, oy - 3.0).l(x1, y1).l(x2, y2), 4.0, hx(0x3d2e34));
    g.line(x1 + 1.0, y1, x1 + 5.0, y1 - 3.0, 1.0, hx(0x5a4450));
    g.ell(x1 + 5.0, y1 - 3.0, 3.0, 1.5, -0.5, hx(0x4f6a4a));
    let (hxx, hy) = (x2 + a2.sin() * 6.0, y2 - a2.cos() * 6.0);
    let inf = 1.0 + ch * 0.18 + if elite { 0.12 } else { 0.0 };
    g.save();
    g.tr(hxx, hy);
    g.rot(a2 + 0.25);
    g.scl(inf, inf);
    g.ell(0.0, 0.0, 9.0, 8.0, 0.0, hx(0x43323a));
    g.ell(-2.0, -3.0, 5.0, 3.0, 0.0, hx(0x5a4450));
    let op = 0.15 + ch * 0.85;
    g.ell(7.0, 0.0, 2.0 + op * 3.0, 1.0 + op * 3.0, 0.0, ha(0xe0533d, 0.35 + ch * 0.65));
    for s in [-1.0f32, 1.0] {
        g.save();
        g.tr(7.0, s * 2.0);
        g.rot(s * (0.2 + op * 0.9));
        g.fill(&Path::new().m(0.0, 0.0).q(4.0, s, 7.0, s * 0.5).q(4.0, s * 3.0, 0.0, s * 2.5), hx(0x6b4a58));
        g.restore();
    }
    for k in [-5.0, -1.0, 3.0] {
        g.fill(&Path::new().m(k - 2.0, -7.0).l(k, -11.0 - if elite { 2.0 } else { 0.0 }).l(k + 2.0, -7.0), hx(0x5a4450));
    }
    g.restore();
}
