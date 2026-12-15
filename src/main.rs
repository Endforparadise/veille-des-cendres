// Veille des Cendres — metroidvania médiéval (Rust + macroquad, compilé en WebAssembly).
// Un monde fixe de 9 salles reliées : capacités qui ouvrent de nouveaux chemins, énigmes, feux de camp,
// 3 boss et 5 classes jouables. Le monde est rendu dans une cible basse résolution (1 texel = 1 px),
// puis agrandi sans lissage ; l'éclairage est calculé par un shader.
mod art;
mod gfx;
mod rooms;

use art::*;
use gfx::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use rooms::*;
use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

const T: f32 = 32.0;
const VH: f32 = 544.0;
const STEP: f32 = 1.0 / 120.0;

fn rr() -> f32 {
    gen_range(0.0f32, 1.0)
}
fn approach(v: f32, t: f32, d: f32) -> f32 {
    if v < t { (v + d).min(t) } else { (v - d).max(t) }
}
fn sgn(v: f32) -> f32 {
    if v > 0.0 { 1.0 } else if v < 0.0 { -1.0 } else { 0.0 }
}
fn ov(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}
fn ovc(a: Rect, x: f32, y: f32, r: f32) -> bool {
    let cx = x.clamp(a.x, a.x + a.w);
    let cy = y.clamp(a.y, a.y + a.h);
    (x - cx).powi(2) + (y - cy).powi(2) < r * r
}

// ---------- Pont JavaScript : son, vibration, sauvegarde ----------
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn veille_sfx(k: i32);
    fn veille_vib(ms: i32);
    fn veille_save(i: i32, v: i32);
    fn veille_load(i: i32) -> i32;
}
#[cfg(target_arch = "wasm32")]
mod js {
    pub fn sfx(k: i32) { unsafe { super::veille_sfx(k) } }
    pub fn vib(ms: i32) { unsafe { super::veille_vib(ms) } }
    pub fn save(i: i32, v: i32) { unsafe { super::veille_save(i, v) } }
    pub fn load(i: i32) -> i32 { unsafe { super::veille_load(i) } }
}
#[cfg(not(target_arch = "wasm32"))]
mod js {
    pub fn sfx(_: i32) {}
    pub fn vib(_: i32) {}
    pub fn save(_: i32, _: i32) {}
    pub fn load(_: i32) -> i32 { -1 }
}
#[derive(Clone, Copy)]
enum Sx { Jump = 0, Slash, Slash2, Slash3, Hit, Hurt, Dash, Coin, Lever, Shoot, Boom, Pick, Arrow, Magic, Block, Rune, Wrong, Fire }

// ---------- Progression ----------
const F_DASH: u32 = 1 << 0;
const F_GRIP: u32 = 1 << 1;
const F_WINGS: u32 = 1 << 2;
const F_B1: u32 = 1 << 3;
const F_B2: u32 = 1 << 4;
const F_B3: u32 = 1 << 5;
const F_GCRYPT: u32 = 1 << 6;
const F_GCAGE: u32 = 1 << 7;
const F_SHARD0: u32 = 1 << 8;
const F_WALL: u32 = 1 << 10;
const F_START: u32 = 1 << 11;
const F_CHEST0: u32 = 1 << 12;
const F_GREMP: u32 = 1 << 14;
const SAVE_V: i32 = 3;

pub struct Cls { name: &'static str, hp: i32, spd: f32, desc: &'static str, spec: &'static str, sdesc: &'static str, col: u32 }
const CLASSES: [Cls; 5] = [
    Cls { name: "Chevalier", hp: 6, spd: 250.0, desc: "Épée et bouclier. Combo de trois coups, robuste et polyvalent.", spec: "Rempart", sdesc: "Lève le bouclier : bloque tout et renvoie les projectiles.", col: 0xb8bcc8 },
    Cls { name: "Archère", hp: 4, spd: 270.0, desc: "Arc long. Tire des flèches dans toutes les directions.", spec: "Pluie de flèches", sdesc: "Cinq flèches perçantes en éventail.", col: 0x7fc98a },
    Cls { name: "Assassin", hp: 4, spd: 290.0, desc: "Deux dagues très rapides. Dégâts doublés dans le dos.", spec: "Pas de l’ombre", sdesc: "Apparaît derrière l’ennemi le plus proche et le poignarde.", col: 0xc9c2ff },
    Cls { name: "Mage", hp: 3, spd: 240.0, desc: "Bâton arcanique : projectiles puissants. La Ferveur revient seule.", spec: "Nova", sdesc: "Explosion qui détruit les projectiles et allume les braseros.", col: 0x8fd8ff },
    Cls { name: "Berserker", hp: 7, spd: 225.0, desc: "Marteau lent et dévastateur. Brise les murs fissurés d’un coup.", spec: "Séisme", sdesc: "Frappe le sol et lance deux ondes de choc.", col: 0xff9a5a },
];
const UP_HP: [i32; 3] = [30, 60, 90];
const UP_DMG: [i32; 2] = [60, 120];
const SPEC_COST: f32 = 33.0;
const BOSS_NAMES: [&str; 3] = ["Le Chevalier Déchu", "Le Gardien des Cendres", "Le Roi Cendré"];
const GIFTS: [(&str, &str, u32); 3] = [
    ("Élan", "Appuie sur Esquive (K, C ou Maj) pour foncer, même en l’air. L’Élan traverse les voiles d’ombre et franchit les grands vides.", 0x6ff0d6),
    ("Griffes de lierre", "Saute contre un mur pour t’y agripper et glisser, puis saute encore pour rebondir. Les puits s’escaladent désormais.", 0x9ad07a),
    ("Cape du vent", "Appuie sur Saut une seconde fois en l’air pour un double saut. Les corniches royales sont à ta portée.", 0xc9c2ff),
];
const RUNE_ORDER: [u8; 3] = [1, 2, 0];

pub struct Room {
    i: usize,
    w: usize,
    h: usize,
    g: Vec<Vec<u8>>,
    objs: Vec<(Ob, i32, i32)>,
    spawns: Vec<(u8, i32, i32)>,
    bg: draw::Bg,
    cache: Option<RenderTarget>,
}
fn make_rooms(flags: u32) -> Vec<Room> {
    (0..NR)
        .map(|i| {
            let b = build(i);
            let mut g = b.g;
            if flags & F_WALL != 0 {
                for row in g.iter_mut() {
                    for c in row.iter_mut() {
                        if *c == b'C' { *c = b'.'; }
                    }
                }
            }
            Room { i, w: DEFS[i].w, h: DEFS[i].h, g, objs: b.objs, spawns: b.spawns, bg: draw::make_bg(i), cache: None }
        })
        .collect()
}

// ---------- Corps et collisions ----------
#[derive(Clone, Copy, Default)]
struct Body { x: f32, y: f32, w: f32, h: f32, vx: f32, vy: f32, on_g: bool, hit_wall: i32, drop: bool }
impl Body {
    fn r(&self) -> Rect { Rect::new(self.x, self.y, self.w, self.h) }
    fn cx(&self) -> f32 { self.x + self.w / 2.0 }
    fn cy(&self) -> f32 { self.y + self.h / 2.0 }
}
/// vue des tuiles depuis une salle ; au-delà des bords on lit la salle voisine
struct Map<'a> { rooms: &'a [Room], ri: usize, lock: bool, open: [bool; NR], dash: bool }
impl<'a> Map<'a> {
    fn cel(&self, tx: i32, ty: i32) -> (u8, usize) {
        let r = &self.rooms[self.ri];
        if self.lock && (tx <= 0 || tx >= r.w as i32 - 1) { return (b'#', self.ri); }
        if tx >= 0 && ty >= 0 && (tx as usize) < r.w && (ty as usize) < r.h { return (r.g[ty as usize][tx as usize], self.ri); }
        if self.lock { return (b'#', self.ri); }
        let d = &DEFS[self.ri];
        let (gx, gy) = (tx + d.ox, ty + d.oy);
        match room_at(gx, gy) {
            Some(j) => { let e = &DEFS[j]; (self.rooms[j].g[(gy - e.oy) as usize][(gx - e.ox) as usize], j) }
            None => (b'#', self.ri),
        }
    }
    fn cell(&self, tx: i32, ty: i32) -> u8 { self.cel(tx, ty).0 }
    fn solid(&self, tx: i32, ty: i32) -> bool {
        let (c, j) = self.cel(tx, ty);
        match c {
            b'#' | b'L' | b'C' => true,
            b'W' => !self.dash,
            b'G' => !self.open[j],
            _ => false,
        }
    }
    /// mur où l'on peut s'agripper (pas le marbre lisse)
    fn grip(&self, tx: i32, ty: i32) -> bool {
        let c = self.cell(tx, ty);
        self.solid(tx, ty) && c != b'L' && c != b'W'
    }
    fn floor(&self, tx: i32, ty: i32) -> bool { self.solid(tx, ty) || self.cell(tx, ty) == b'=' }
}
fn fl(v: f32) -> i32 { (v / T).floor() as i32 }
fn mv(m: &Map, a: &mut Body, dt: f32) {
    a.hit_wall = 0;
    let mut nx = a.x + a.vx * dt;
    let (y0, y1) = (fl(a.y), fl(a.y + a.h - 0.01));
    if a.vx > 0.0 {
        let tx = fl(nx + a.w - 0.01);
        for ty in y0..=y1 {
            if m.solid(tx, ty) { nx = tx as f32 * T - a.w; a.vx = 0.0; a.hit_wall = 1; break; }
        }
    } else if a.vx < 0.0 {
        let tx = fl(nx);
        for ty in y0..=y1 {
            if m.solid(tx, ty) { nx = (tx + 1) as f32 * T; a.vx = 0.0; a.hit_wall = -1; break; }
        }
    }
    a.x = nx;
    let mut ny = a.y + a.vy * dt;
    a.on_g = false;
    let (x0, x1) = (fl(a.x), fl(a.x + a.w - 0.01));
    if a.vy > 0.0 {
        let ob = a.y + a.h;
        let ty = fl(ny + a.h - 0.01);
        for tx in x0..=x1 {
            if m.solid(tx, ty) || (m.cell(tx, ty) == b'=' && ob <= ty as f32 * T + 0.5 && !a.drop) {
                ny = ty as f32 * T - a.h; a.vy = 0.0; a.on_g = true; break;
            }
        }
    } else if a.vy < 0.0 {
        let ty = fl(ny);
        for tx in x0..=x1 {
            if m.solid(tx, ty) { ny = (ty + 1) as f32 * T; a.vy = 0.0; break; }
        }
    }
    a.y = ny;
}
macro_rules! map {
    ($s:ident) => {
        map!($s, false)
    };
    ($s:ident, $d:expr) => {
        Map { rooms: &$s.rooms, ri: $s.ri, lock: $s.lock, open: $s.opens(), dash: $d }
    };
}

// ---------- Entités ----------
#[derive(Clone, Copy, PartialEq)]
enum Ek { Crawler, Spitter, Husk, Moth, Boss }
#[derive(Clone, Copy, PartialEq)]
enum St { Pat, App, Wind, Lunge, Rec, Idle, Walk, Tele, Charge, Stun, Crouch, Air, Volley, Summon }
#[derive(Clone, Copy)]
struct Foe {
    uid: u32, t: Ek, j: i32, b: Body, hp: i32, max: i32, v: i32, elite: bool, dir: f32, face: f32,
    fl: f32, cd: f32, t2: f32, kb_t: f32, kbx: f32, spd: f32, ch: f32, st: St, stt: f32, ph: f32,
    hx: f32, sq: f32, rec: f32, ag: bool, dead: bool, air_t: f32, fired: bool, p2: bool, bk: u8, n: i32,
}
impl Foe {
    fn facing(&self) -> f32 {
        match self.t {
            Ek::Husk | Ek::Crawler => self.dir,
            Ek::Moth => if self.b.vx == 0.0 { 1.0 } else { sgn(self.b.vx) },
            _ => self.face,
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Sk { Orb, Rock, Wave, Arrow, Bolt }
struct Shot { k: Sk, f: bool, x: f32, y: f32, vx: f32, vy: f32, r: f32, life: f32, d: i32, w: f32, h: f32, hit: Vec<u32>, pierce: bool }
impl Shot {
    fn new(k: Sk, f: bool, x: f32, y: f32, vx: f32, vy: f32, r: f32, d: i32) -> Shot {
        Shot { k, f, x, y, vx, vy, r, life: 4.0, d, w: 0.0, h: 0.0, hit: vec![], pierce: false }
    }
}
struct Drop { lu: bool, x: f32, y: f32, vx: f32, vy: f32, t: f32, got: bool }
struct Part { x: f32, y: f32, vx: f32, vy: f32, l: f32, ml: f32, c: Color, s: f32, g: f32, fly: bool }
struct Fx { x: f32, y: f32, c: u32, r: f32, l: f32, ml: f32 }

#[derive(Default)]
struct Pl {
    b: Body, face: f32, coyote: f32, jbuf: f32, air_j: i32, dash_t: f32, dash_cd: f32, can_dash: bool,
    atk_t: f32, atk_cd: f32, swing: Vec<u32>, bounced: bool, inv: f32, hurt_t: f32, hp: i32, jumping: bool,
    drop_t: f32, safe: (f32, f32), combo: i32, combo_t: f32, atk_q: f32, atk_len: f32,
    land: f32, atk_a: f32, ph: f32, cls: usize, fer: f32, guard: f32, wall: i32, wall_lock: f32, slam: bool,
    spec_t: f32, cast: f32, shadow: f32,
}
#[derive(Clone, Default)]
struct Meta { flags: u32, lueur: i32, up_hp: i32, up_dmg: i32, cls: usize, camp: usize, seen: u32, shade: Option<(usize, f32, f32, i32)> }

#[derive(Clone, Copy, Default)]
struct Keys { left: bool, right: bool, up: bool, down: bool, jump: bool, atk: bool, dash: bool, spec: bool }
#[derive(Clone, PartialEq)]
enum Menu { None, Title, Confirm, Classes(bool), Camp, Shop, Gift(u8), Death(i32), Victory }
#[derive(Clone, Copy, PartialEq)]
enum Act { Continue, NewGame, Wipe, Sound, God, Class(usize), ToClasses, ToShop, Up(usize), Close, Back, Respawn }

struct Game {
    rooms: Vec<Room>, ri: usize, meta: Meta, p: Pl,
    foes: Vec<Foe>, shots: Vec<Shot>, drops: Vec<Drop>, parts: Vec<Part>, ghosts: Vec<(f32, f32, f32, f32)>,
    rings: Vec<Fx>, sparks: Vec<(f32, f32, f32, f32)>,
    killed: HashSet<(usize, i32)>, ot: Vec<f32>, runes: Vec<u8>, gate_t: f32, gate_a: f32, wall_hp: i32,
    lock: bool, menu: Menu, pending: Option<(f32, Menu)>, time: f32, freeze: f32, shake: f32, fade: f32,
    toast: (f32, String), title: (f32, String), flash: f32, red_f: f32, bars: f32, lu_p: f32, dim: f32,
    m_break: Option<(i32, f32)>, cam: Vec2, keys: Keys, press: Keys, stick: Option<Vec2>, uid: u32, biome: usize,
    // affichage
    vw: f32, vh: f32, zm: f32, rt: Option<RenderTarget>, lrt: Option<RenderTarget>, mat: Material, mat2: Material, mat3: Material, brt: Option<RenderTarget>, rs: f32, sans: Font, serif: Font,
    ui_s: f32, sw: f32, touch: bool, stick_id: Option<u64>, stick_o: Vec2, btn_id: [Option<u64>; 4],
    sel: usize, sound: bool, acc: f32, fps: f32, god: bool, god_ok: bool, secret: (i32, f32),
}

impl Game {
    fn has(&self, f: u32) -> bool { self.meta.flags & f != 0 }
    fn shards(&self) -> i32 { ((self.meta.flags >> 8) & 3).count_ones() as i32 }
    fn max_hp(&self) -> i32 { CLASSES[self.p.cls].hp + self.meta.up_hp + self.shards() }
    fn playing(&self) -> bool { self.menu == Menu::None && !matches!(self.pending, Some((_, Menu::Death(_)))) }
    fn sfx(&self, k: Sx) { if self.sound { js::sfx(k as i32) } }
    fn rw(&self) -> f32 { self.rooms[self.ri].w as f32 * T }
    fn rh(&self) -> f32 { self.rooms[self.ri].h as f32 * T }
    fn opens(&self) -> [bool; NR] {
        let mut o = [false; NR];
        o[REMPARTS] = self.has(F_GREMP) || (self.ri == REMPARTS && self.gate_t > 0.0);
        o[OSSUAIRE] = self.has(F_GCRYPT);
        o[CLOCHER] = self.has(F_GCAGE);
        o
    }
    fn save(&self) {
        let m = &self.meta;
        let sh = m.shade.unwrap_or((usize::MAX, 0.0, 0.0, 0));
        let vals = [
            SAVE_V, m.flags as i32, m.lueur, m.up_hp, m.up_dmg, m.cls as i32, m.camp as i32, m.seen as i32,
            if m.shade.is_some() { sh.0 as i32 } else { -1 }, sh.1 as i32, sh.2 as i32, sh.3, self.sound as i32, self.god as i32, self.god_ok as i32,
        ];
        for (i, v) in vals.iter().enumerate() { js::save(i as i32, *v); }
    }
    fn load(&mut self) {
        let g = |i| js::load(i);
        if g(12) >= 0 { self.sound = g(12) != 0; }
        self.god = g(13) == 1;
        self.god_ok = g(14) == 1 || self.god;
        if g(0) != SAVE_V { return; }
        let sr = g(8);
        self.meta = Meta {
            flags: g(1) as u32, lueur: g(2).max(0), up_hp: g(3).clamp(0, 3), up_dmg: g(4).clamp(0, 2), cls: (g(5).clamp(0, 4)) as usize,
            camp: (g(6).clamp(0, NR as i32 - 1)) as usize, seen: g(7).max(1) as u32,
            shade: if sr >= 0 && (sr as usize) < NR { Some((sr as usize, g(9) as f32, g(10) as f32, g(11).max(0))) } else { None },
        };
        if self.rooms[self.meta.camp].objs.iter().all(|o| o.0 != Ob::Camp) { self.meta.camp = HUB; }
        self.p.cls = self.meta.cls;
        self.rooms = make_rooms(self.meta.flags);
    }

    // ---------- particules ----------
    fn burst(&mut self, x: f32, y: f32, n: usize, c: u32, sp: f32, g: f32, s: f32, l: f32) {
        for _ in 0..n {
            let a = rr() * TAU;
            let v = sp * (0.3 + rr() * 0.7);
            self.parts.push(Part { x, y, vx: a.cos() * v, vy: a.sin() * v, l: l * (0.5 + rr() * 0.5), ml: l, c: hx(c), s: s * (0.5 + rr() * 0.8), g, fly: false });
        }
    }
    fn part(&mut self, x: f32, y: f32, vx: f32, vy: f32, l: f32, c: u32, s: f32, g: f32) {
        self.parts.push(Part { x, y, vx, vy, l, ml: l, c: hx(c), s, g, fly: false });
    }
    fn ring(&mut self, x: f32, y: f32, c: u32, r: f32, l: f32) { self.rings.push(Fx { x, y, c, r, l, ml: l }); }
    fn say(&mut self, s: &str) { self.toast = (4.0, s.to_string()); }

    // ---------- salles ----------
    fn mk_e(&mut self, j: i32, k: u8, x: i32, y: i32) -> Foe {
        let elite = k.is_ascii_uppercase();
        let t = match k.to_ascii_lowercase() { b'c' => Ek::Crawler, b's' => Ek::Spitter, b'm' => Ek::Moth, _ => Ek::Husk };
        let (w, h, hp, v) = match t { Ek::Crawler => (28.0, 18.0, 3, 3), Ek::Spitter => (24.0, 30.0, 3, 4), Ek::Husk => (18.0, 30.0, 4, 5), _ => (24.0, 20.0, 2, 2) };
        let hp = hp + if elite { 3 } else { 0 };
        let x = x as f32 * T + T / 2.0 - w / 2.0;
        let y = if t == Ek::Moth { y as f32 * T } else { y as f32 * T - h };
        self.uid += 1;
        Foe {
            uid: self.uid, t, j, b: Body { x, y, w, h, ..Default::default() }, hp, max: hp, v, elite,
            dir: if rr() < 0.5 { -1.0 } else { 1.0 }, face: 1.0, fl: 0.0, cd: 1.0 + rr(), t2: rr() * 9.0, kb_t: 0.0, kbx: 0.0,
            spd: if elite { 78.0 } else { 55.0 }, ch: 0.0, st: St::Pat, stt: 0.0, ph: rr() * 6.0, hx: x, sq: 0.0, rec: 0.0,
            ag: false, dead: false, air_t: 0.0, fired: false, p2: false, bk: 0, n: 0,
        }
    }
    fn mk_boss(&mut self, bk: u8) -> Foe {
        let (hp, w, h, x) = match bk { 0 => (24, 30.0, 54.0, 22.0 * T), 1 => (32, 56.0, 76.0, 24.0 * T), _ => (42, 60.0, 82.0, 26.0 * T) };
        self.uid += 1;
        Foe {
            uid: self.uid, t: Ek::Boss, j: -1, b: Body { x, y: 16.0 * T - h, w, h, ..Default::default() }, hp, max: hp, v: 40 + bk as i32 * 15,
            elite: false, dir: -1.0, face: -1.0, fl: 0.0, cd: 0.0, t2: 0.0, kb_t: 0.0, kbx: 0.0, spd: 0.0, ch: 0.0, st: St::Idle, stt: 1.4,
            ph: 0.0, hx: 0.0, sq: 0.0, rec: 0.0, ag: false, dead: false, air_t: 0.0, fired: false, p2: false, bk, n: 0,
        }
    }
    fn boss(&self) -> Option<usize> { self.foes.iter().position(|f| f.t == Ek::Boss && !f.dead) }
    fn enter(&mut self, i: usize) {
        let prev = self.ri;
        self.ri = i;
        let first = self.meta.seen & (1 << i) == 0;
        self.meta.seen |= 1 << i;
        self.shots.clear();
        self.drops.clear();
        self.lock = false;
        self.gate_t = 0.0;
        self.ot = vec![0.0; self.rooms[i].objs.len()];
        self.runes = if self.has(F_GCRYPT) { RUNE_ORDER.to_vec() } else { vec![] };
        self.gate_a = if self.opens()[i] { 1.0 } else { 0.0 };
        self.wall_hp = 3;
        let sp = self.rooms[i].spawns.clone();
        let mut foes = vec![];
        for (j, &(k, x, y)) in sp.iter().enumerate() {
            if !self.killed.contains(&(i, j as i32)) { foes.push(self.mk_e(j as i32, k, x, y)); }
        }
        self.foes = foes;
        self.p.safe = (self.p.b.x, self.p.b.y);
        self.cam = self.cam_target();
        self.ghosts.clear();
        self.rings.clear();
        self.sparks.clear();
        for (j, r) in self.rooms.iter_mut().enumerate() {
            if j != i && j != prev { r.cache = None; }
        }
        let bio = DEFS[i].biome;
        if first || bio != self.biome { self.title = (2.6, DEFS[i].name.to_string()); }
        self.biome = bio;
        if i == TOUR && !self.has(F_GREMP) { self.meta.flags |= F_GREMP; }
        self.save();
    }
    fn camp_pos(&self, i: usize) -> (f32, f32) {
        let o = self.rooms[i].objs.iter().find(|o| o.0 == Ob::Camp).copied().unwrap_or((Ob::Camp, 12, 16));
        (o.1 as f32 * T + T / 2.0 + 34.0 - self.p.b.w / 2.0, o.2 as f32 * T - self.p.b.h)
    }
    fn respawn(&mut self) {
        let c = self.meta.camp;
        let cls = self.meta.cls;
        let fer = self.p.fer;
        self.p = Pl { b: Body { w: 18.0, h: 28.0, ..Default::default() }, face: 1.0, can_dash: true, atk_len: 0.14, cls, fer, ..Default::default() };
        let (x, y) = self.camp_pos(c);
        self.p.b.x = x;
        self.p.b.y = y;
        self.p.hp = self.max_hp();
        self.killed.clear();
        self.dim = 0.0;
        self.freeze = 0.0;
        self.enter(c);
        self.title = (2.6, DEFS[c].name.to_string());
        self.fade = 0.6;
        let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
        self.ring(cx, cy, CLASSES[cls].col, 80.0, 0.6);
        self.burst(cx, cy, 24, 0xffb060, 200.0, -60.0, 3.0, 0.9);
    }
    fn open(&mut self, m: Menu) {
        self.menu = m;
        self.sel = 0;
        self.keys = Keys::default();
        self.acc = 0.0;
    }
    fn new_game(&mut self) {
        let snd = self.sound;
        self.meta = Meta { seen: 1, ..Default::default() };
        self.rooms = make_rooms(0);
        self.sound = snd;
        self.p.fer = 0.0;
        self.open(Menu::Classes(true));
    }
    fn pick_class(&mut self, c: usize, first: bool) {
        self.meta.cls = c;
        self.p.cls = c;
        if first {
            self.meta.flags |= F_START;
            self.meta.camp = HUB;
            self.menu = Menu::None;
            self.respawn();
            self.say(if self.touch {
                "Joystick : bouger et viser. Boutons : frapper, sauter, esquive, spécial. Pousse le joystick vers le haut pour interagir."
            } else {
                "Flèches/WASD : bouger · Espace : sauter · J/X : frapper · K/Maj : esquive · L/V : spécial · Haut : interagir"
            });
        } else {
            self.p.hp = self.max_hp();
            self.menu = Menu::None;
            let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
            self.ring(cx, cy, CLASSES[c].col, 90.0, 0.6);
            self.burst(cx, cy, 30, CLASSES[c].col, 240.0, -40.0, 3.0, 0.9);
            self.flash = 0.3;
            self.say(&format!("Nouvelle voie : {}.", CLASSES[c].name));
        }
        self.save();
    }

    // ---------- joueur ----------
    fn hurt(&mut self, n: i32, sx: f32) {
        if self.god || self.p.inv > 0.0 || self.p.dash_t > 0.0 || self.p.shadow > 0.0 || !self.playing() { return; }
        if self.p.guard > 0.0 {
            self.sfx(Sx::Block);
            let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
            self.ring(cx + self.p.face * 10.0, cy, 0xd8e4ff, 40.0, 0.25);
            self.burst(cx + self.p.face * 12.0, cy, 8, 0xffffff, 200.0, 300.0, 2.0, 0.3);
            self.p.b.vx = if cx < sx { -180.0 } else { 180.0 };
            self.p.inv = 0.25;
            self.p.fer = (self.p.fer + 6.0).min(99.0);
            return;
        }
        self.m_break = Some((self.p.hp - 1, 0.5));
        let p = &mut self.p;
        p.hp -= n;
        p.inv = 1.1;
        p.hurt_t = 0.18;
        p.slam = false;
        p.b.vx = if p.b.cx() < sx { -280.0 } else { 280.0 };
        p.b.vy = -380.0;
        self.freeze = 0.12;
        self.shake = 10.0;
        self.red_f = 0.5;
        js::vib(60);
        self.sfx(Sx::Hurt);
        let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
        self.ring(cx, cy, 0xe0533d, 60.0, 0.35);
        self.burst(cx, cy, 16, 0xe7e3da, 220.0, 400.0, 3.0, 0.5);
        if self.p.hp <= 0 { self.die(); }
    }
    fn hazard(&mut self) {
        if !self.god {
            self.m_break = Some((self.p.hp - 1, 0.5));
            self.p.hp -= 1;
        }
        self.sfx(Sx::Hurt);
        self.shake = 8.0;
        self.red_f = 0.5;
        js::vib(60);
        let (cx, by) = (self.p.b.cx(), self.p.b.y + self.p.b.h);
        self.burst(cx, by, 14, 0xcfc8bb, 200.0, 400.0, 3.0, 0.5);
        if self.p.hp <= 0 { self.die(); return; }
        self.p.b.x = self.p.safe.0;
        self.p.b.y = self.p.safe.1;
        self.p.b.vx = 0.0;
        self.p.b.vy = 0.0;
        self.p.slam = false;
        self.p.inv = 1.0;
        self.freeze = 0.3;
        self.fade = 0.5;
    }
    fn die(&mut self) {
        self.dim = 0.01;
        js::vib(200);
        self.shake = 14.0;
        let lost = self.meta.lueur;
        self.meta.shade = if lost > 0 { Some((self.ri, self.p.b.x, self.p.b.y, lost)) } else { None };
        self.meta.lueur = 0;
        self.lock = false;
        for f in self.foes.iter_mut() { if f.t == Ek::Boss { f.dead = true; } }
        self.save();
        let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
        self.burst(cx, cy, 40, 0xffb060, 260.0, 100.0, 3.0, 1.2);
        self.pending = Some((0.65, Menu::Death(lost)));
    }
    fn melee(&self) -> bool { matches!(self.p.cls, 0 | 2 | 4) }
    fn reach(&self) -> f32 {
        match self.p.cls {
            2 => 38.0,
            4 => 56.0,
            _ => 46.0 * match self.p.combo { 3 => 1.4, 2 => 1.12, _ => 1.0 },
        }
    }
    fn atk_box(&self) -> Rect {
        let rc = self.reach();
        let a = self.p.atk_a;
        let (c, s) = (a.cos(), a.sin());
        let p = &self.p;
        let cx = p.b.cx() + c * rc * 0.55;
        let cy = p.b.cy() + s * rc * 0.55;
        let ex = if p.cls == 4 { 16.0 } else { 0.0 };
        let w = c.abs() * rc + s.abs() * (p.b.w + 22.0 + ex);
        let h = s.abs() * rc + c.abs() * (p.b.h + 14.0 + ex + if p.combo == 3 { 16.0 } else { 0.0 });
        Rect::new(cx - w / 2.0, cy - h / 2.0, w, h)
    }
    fn aim(&mut self) {
        let k = self.keys;
        let h = (k.right as i32 - k.left as i32) as f32;
        let v = (k.down as i32 - k.up as i32) as f32;
        let (mut dx, dy) = (h, v);
        let ranged = !self.melee();
        let p = &mut self.p;
        if dx == 0.0 && dy == 0.0 { dx = p.face; }
        if dy > 0.0 && dx == 0.0 && p.b.on_g { dx = p.face; }
        if dx != 0.0 { p.face = dx; }
        p.atk_a = dy.atan2(dx);
        if let Some(sv) = self.stick {
            if sv.length() > 0.35 {
                let mut a = sv.y.atan2(sv.x);
                if sv.x.abs() > 0.2 { p.face = sgn(sv.x); }
                if p.b.on_g && a.sin() > 0.35 && !ranged { a = if p.face > 0.0 { 0.55 } else { PI - 0.55 }; }
                p.atk_a = a;
            }
        }
    }
    fn start_atk(&mut self) {
        self.aim();
        let cls = self.p.cls;
        let up = self.meta.up_dmg;
        let p = &mut self.p;
        p.swing.clear();
        p.atk_q = 0.0;
        let (ca, sa) = (p.atk_a.cos(), p.atk_a.sin());
        match cls {
            1 | 3 => {
                let mage = cls == 3;
                p.combo = 1;
                p.atk_len = if mage { 0.24 } else { 0.2 };
                p.atk_t = p.atk_len;
                p.atk_cd = if mage { 0.42 } else { 0.28 };
                let (cx, cy) = (p.b.cx() + ca * 14.0, p.b.cy() - 3.0 + sa * 14.0);
                if !p.b.on_g && sa > 0.6 && !p.bounced { p.b.vy = p.b.vy.min(-330.0); p.bounced = true; p.jumping = false; }
                if mage {
                    let mut s = Shot::new(Sk::Bolt, true, cx, cy, ca * 520.0, sa * 520.0, 9.0, 2 + up);
                    s.life = 1.1;
                    self.shots.push(s);
                    self.sfx(Sx::Magic);
                    self.ring(cx, cy, 0x8fd8ff, 22.0, 0.2);
                } else {
                    let mut s = Shot::new(Sk::Arrow, true, cx, cy, ca * 760.0, sa * 760.0, 6.0, 1 + up);
                    s.life = 0.9;
                    self.shots.push(s);
                    self.sfx(Sx::Arrow);
                }
            }
            2 => {
                p.combo = if p.combo_t > 0.0 { p.combo % 2 + 1 } else { 1 };
                p.atk_len = 0.1;
                p.atk_t = p.atk_len;
                p.atk_cd = 0.16;
                p.combo_t = 0.4;
                p.b.vx += ca * 60.0;
                let c2 = p.combo == 2;
                self.sfx(if c2 { Sx::Slash2 } else { Sx::Slash });
            }
            4 => {
                p.combo = 1;
                p.atk_len = 0.26;
                p.atk_t = p.atk_len;
                p.atk_cd = 0.56;
                self.sfx(Sx::Slash3);
            }
            _ => {
                p.combo = if p.combo_t > 0.0 { p.combo % 3 + 1 } else { 1 };
                let c = p.combo;
                p.atk_len = if c == 3 { 0.2 } else { 0.14 };
                p.atk_t = p.atk_len;
                p.atk_cd = if c == 3 { 0.42 } else { p.atk_len + 0.03 };
                p.combo_t = if c == 3 { 0.0 } else { p.atk_len + 0.34 };
                self.sfx(match c { 3 => Sx::Slash3, 2 => Sx::Slash2, _ => Sx::Slash });
                let p = &mut self.p;
                if c == 3 {
                    p.b.vx = ca * 420.0;
                    if sa < -0.3 { p.b.vy = p.b.vy.min(-520.0); p.jumping = false; } else if sa > 0.3 && !p.b.on_g { p.b.vy = p.b.vy.max(640.0); }
                    self.shake = self.shake.max(3.0);
                    let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
                    for _ in 0..8 {
                        let r = 10.0 + rr() * 20.0;
                        self.part(cx - ca * r + (rr() - 0.5) * 10.0, cy - sa * r + (rr() - 0.5) * 16.0, -ca * (200.0 + rr() * 200.0), -sa * (200.0 + rr() * 200.0), 0.22, 0xe7e3da, 2.0, 0.0);
                    }
                } else if c == 2 {
                    p.b.vx += ca * 70.0;
                }
            }
        }
    }
    fn hurt_e(&mut self, i: usize, d: i32, dir: f32, kb: f32) {
        {
            let e = &mut self.foes[i];
            e.hp -= d;
            e.fl = 0.12;
            e.sq = 0.14;
            if e.t != Ek::Boss { e.kbx = dir * 240.0 * kb; e.kb_t = 0.14 * kb.min(1.6); }
        }
        self.p.fer = (self.p.fer + 11.0).min(99.0);
        self.freeze = self.freeze.max(0.06);
        self.shake = self.shake.max(4.0);
        self.sfx(Sx::Hit);
        js::vib(12);
        let e = self.foes[i];
        let (hx_, hy) = (e.b.cx() - dir * e.b.w * 0.3, e.b.cy());
        self.sparks.push((hx_, hy, rr() * PI, 0.14));
        self.burst(hx_, hy, 10, 0xf4efe4, 260.0, 300.0, 2.5, 0.35);
        self.burst(hx_, hy, 5, CLASSES[self.p.cls].col, 180.0, 0.0, 2.0, 0.3);
        if e.t == Ek::Boss && !e.p2 && e.hp < e.max / 2 && e.hp > 0 {
            self.foes[i].p2 = true;
            self.shake = 16.0;
            self.bars = 2.0;
            self.title = (2.6, ["Le Chevalier Déchu enrage", "Le Gardien s’embrase", "Le Roi Cendré se consume"][e.bk as usize].into());
            self.sfx(Sx::Boom);
            js::vib(120);
            self.burst(e.b.cx(), e.b.cy(), 40, 0xe0533d, 320.0, -50.0, 3.5, 1.0);
        }
        if self.foes[i].hp <= 0 && !self.foes[i].dead { self.kill(i); }
    }
    fn kill(&mut self, i: usize) {
        self.foes[i].dead = true;
        let e = self.foes[i];
        let (cx, cy) = (e.b.cx(), e.b.cy());
        let boss = e.t == Ek::Boss;
        self.burst(cx, cy, 26, if boss { 0xe0533d } else { 0x9b8fb0 }, 260.0, 300.0, 3.5, 0.8);
        self.ring(cx, cy, 0xe7e3da, if boss { 160.0 } else { 56.0 }, 0.4);
        self.ring(cx, cy, 0xffb060, if boss { 110.0 } else { 34.0 }, 0.55);
        for _ in 0..5 { self.part(cx + (rr() - 0.5) * 14.0, cy, (rr() - 0.5) * 30.0, -50.0 - rr() * 60.0, 1.2, 0xffb060, 4.0, -20.0); }
        self.freeze = self.freeze.max(0.08);
        self.shake = self.shake.max(7.0);
        js::vib(25);
        let n = (e.v * if e.elite { 2 } else { 1 }).min(if boss { 90 } else { 30 });
        for _ in 0..n { self.drops.push(Drop { lu: true, x: cx, y: cy, vx: (rr() - 0.5) * 300.0, vy: -150.0 - rr() * 250.0, t: 0.0, got: false }); }
        if !boss && rr() < 0.08 { self.drops.push(Drop { lu: false, x: cx, y: cy, vx: 0.0, vy: -200.0, t: 0.0, got: false }); }
        if boss {
            self.lock = false;
            self.meta.flags |= [F_B1, F_B2, F_B3][e.bk as usize];
            self.shake = 14.0;
            self.sfx(Sx::Boom);
            self.title = (3.0, "Victoire".into());
            for f in self.foes.iter_mut() { f.dead = true; }
            self.shots.clear();
            self.save();
            match e.bk {
                0 => self.say("La herse des remparts restera levée. Un autel s’éveille au fond de la tour…"),
                1 => self.say("Le Gardien n’est plus. Un autel s’éveille au fond du tombeau…"),
                _ => self.pending = Some((1.4, Menu::Victory)),
            }
            return;
        }
        self.killed.insert((self.ri, e.j));
    }
    fn obj_rect(&self, i: usize) -> Option<Rect> {
        let (o, x, y) = self.rooms[self.ri].objs[i];
        let (px, py) = (x as f32 * T, y as f32 * T);
        match o {
            Ob::Switch => Some(Rect::new(px + 4.0, py - 40.0, 24.0, 40.0)),
            Ob::Rune(_) => Some(Rect::new(px, py - 44.0, 32.0, 44.0)),
            Ob::Brazier => Some(Rect::new(px + 2.0, py - 40.0, 28.0, 40.0)),
            _ => None,
        }
    }
    fn hit_obj(&mut self, i: usize, nova: bool) {
        let (o, x, y) = self.rooms[self.ri].objs[i];
        let (cx, cy) = (x as f32 * T + T / 2.0, y as f32 * T - 24.0);
        match o {
            Ob::Switch => {
                if self.has(F_GREMP) { return; }
                if self.gate_t <= 0.0 { self.say("La herse se lève… Vite !"); }
                self.gate_t = 6.5;
                self.ot[i] = 6.5;
                self.sfx(Sx::Lever);
                self.shake = self.shake.max(6.0);
                self.burst(cx, cy, 12, 0xd8b040, 200.0, 300.0, 2.5, 0.4);
            }
            Ob::Rune(s) => {
                if nova || self.has(F_GCRYPT) || self.runes.contains(&s) { return; }
                if RUNE_ORDER[self.runes.len()] == s {
                    self.runes.push(s);
                    self.sfx(Sx::Rune);
                    self.ring(cx, cy, 0x6ff0d6, 50.0, 0.5);
                    self.burst(cx, cy, 14, 0x6ff0d6, 160.0, -40.0, 2.5, 0.6);
                    if self.runes.len() == 3 {
                        self.meta.flags |= F_GCRYPT;
                        self.shake = 12.0;
                        self.sfx(Sx::Boom);
                        self.say("Les trois runes chantent ensemble. La grille de l’ossuaire s’ouvre.");
                        self.save();
                    }
                } else {
                    self.runes.clear();
                    self.sfx(Sx::Wrong);
                    self.red_f = 0.3;
                    self.ring(cx, cy, 0xe0533d, 50.0, 0.4);
                    self.say("Les runes s’éteignent. Ce n’était pas le bon ordre.");
                }
            }
            Ob::Brazier => {
                if self.ot[i] <= 0.0 { self.sfx(Sx::Fire); }
                self.ot[i] = 14.0;
                self.burst(cx, cy - 8.0, 14, 0xffb060, 160.0, -200.0, 3.0, 0.6);
                let all = self.rooms[self.ri].objs.iter().enumerate().filter(|(_, o)| o.0 == Ob::Brazier).all(|(k, _)| self.ot[k] > 0.0);
                if all && !self.has(F_GCAGE) {
                    self.meta.flags |= F_GCAGE;
                    self.shake = 12.0;
                    self.sfx(Sx::Boom);
                    self.say("Les trois feux brûlent ensemble : la cage s’ouvre !");
                    self.save();
                } else if !self.has(F_GCAGE) {
                    let n = self.rooms[self.ri].objs.iter().enumerate().filter(|(k, o)| o.0 == Ob::Brazier && self.ot[*k] > 0.0).count();
                    self.toast = (2.0, format!("Brasero allumé ({n}/3)"));
                }
            }
            _ => {}
        }
    }
    fn hit_wall_c(&mut self, n: i32, x: f32, y: f32) {
        if self.has(F_WALL) { return; }
        self.wall_hp -= n;
        self.sfx(Sx::Hit);
        self.shake = self.shake.max(5.0);
        self.burst(x, y, 10, 0x8c8799, 200.0, 500.0, 3.0, 0.5);
        if self.wall_hp <= 0 {
            self.meta.flags |= F_WALL;
            for row in self.rooms[self.ri].g.iter_mut() {
                for c in row.iter_mut() { if *c == b'C' { *c = b'.'; } }
            }
            self.rooms[self.ri].cache = None;
            self.sfx(Sx::Boom);
            self.shake = 12.0;
            for k in 0..3 { self.burst(T / 2.0, (13 + k) as f32 * T + 16.0, 14, 0x8c8799, 260.0, 600.0, 4.0, 0.8); }
            self.say("Le mur s’effondre : un passage secret !");
            self.save();
        }
    }
    fn do_attack(&mut self) {
        let b = self.atk_box();
        let (sa, ca) = (self.p.atk_a.sin(), self.p.atk_a.cos());
        let down = sa > 0.5;
        let cls = self.p.cls;
        let fin = cls == 0 && self.p.combo == 3;
        let up = self.meta.up_dmg;
        let base = match cls { 4 => 3, _ => 1 } + up;
        let mut bounce = false;
        for i in 0..self.foes.len() {
            let e = self.foes[i];
            if e.dead || self.p.swing.contains(&e.uid) || !ov(b, e.b.r()) { continue; }
            self.p.swing.push(e.uid);
            let dir = if ca.abs() > 0.3 { sgn(ca) } else { let s = sgn(e.b.x - self.p.b.x); if s == 0.0 { 1.0 } else { s } };
            let mut d = base + fin as i32;
            if cls == 2 && sgn(self.p.b.cx() - e.b.cx()) == -e.facing() {
                d *= 2;
                self.burst(e.b.cx(), e.b.cy(), 10, 0xc9c2ff, 220.0, 0.0, 2.5, 0.4);
            }
            self.hurt_e(i, d, dir, if fin || cls == 4 { 2.2 } else { 1.0 });
            if down { bounce = true; }
            if fin || cls == 4 {
                self.freeze = self.freeze.max(0.11);
                self.shake = self.shake.max(9.0);
                js::vib(40);
                self.ring(e.b.cx(), e.b.cy(), 0xffffff, 70.0, 0.35);
                self.ring(e.b.cx(), e.b.cy(), CLASSES[cls].col, 110.0, 0.5);
                self.sfx(Sx::Boom);
            } else if ca.abs() > 0.7 {
                self.p.b.vx -= sgn(ca) * 90.0;
            }
        }
        let mut pops = vec![];
        for o in self.shots.iter_mut() {
            if !o.f && o.k != Sk::Wave && o.life > 0.0 && ovc(b, o.x, o.y, o.r) {
                o.life = 0.0;
                pops.push((o.x, o.y));
                if down { bounce = true; }
            }
        }
        for (x, y) in pops { self.burst(x, y, 8, 0xff9a7a, 160.0, 400.0, 3.0, 0.5); }
        // objets d'énigme
        for i in 0..self.rooms[self.ri].objs.len() {
            let id = 1_000_000 + i as u32;
            if self.p.swing.contains(&id) { continue; }
            if let Some(r) = self.obj_rect(i) {
                if ov(b, r) { self.p.swing.push(id); self.hit_obj(i, false); }
            }
        }
        // pics et mur fissuré
        let (mut spike, mut crack) = (false, None);
        {
            let m = map!(self);
            for y in fl(b.y)..=fl(b.y + b.h) {
                for x in fl(b.x)..=fl(b.x + b.w) {
                    let c = m.cell(x, y);
                    if c == b'^' && down { spike = true; }
                    if c == b'C' { crack = Some((x as f32 * T + T / 2.0, y as f32 * T + T / 2.0)); }
                }
            }
        }
        if spike { bounce = true; }
        if let Some((x, y)) = crack {
            if !self.p.swing.contains(&2_000_000) {
                self.p.swing.push(2_000_000);
                self.hit_wall_c(if cls == 4 { 3 } else { 1 }, x, y);
            }
        }
        if bounce && !self.p.bounced && !self.p.b.on_g {
            let wings = self.has(F_WINGS);
            let p = &mut self.p;
            p.bounced = true;
            p.b.vy = -620.0;
            p.jumping = false;
            p.air_j = wings as i32;
            p.can_dash = true;
        }
    }
    fn free(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let m = map!(self);
        for ty in fl(y)..=fl(y + h - 0.01) {
            for tx in fl(x)..=fl(x + w - 0.01) {
                if m.solid(tx, ty) { return false; }
            }
        }
        true
    }
    fn special(&mut self) {
        if self.p.spec_t > 0.0 || self.p.hurt_t > 0.0 { return; }
        if self.p.fer < SPEC_COST {
            self.sfx(Sx::Wrong);
            self.toast = (1.6, "Pas assez de Ferveur : frappe des ennemis pour la remplir.".into());
            return;
        }
        self.aim();
        self.p.fer -= SPEC_COST;
        self.p.spec_t = 0.4;
        self.p.cast = 0.3;
        let up = self.meta.up_dmg;
        let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
        let col = CLASSES[self.p.cls].col;
        self.ring(cx, cy, col, 60.0, 0.4);
        js::vib(30);
        match self.p.cls {
            0 => {
                self.p.guard = 1.6;
                self.sfx(Sx::Block);
            }
            1 => {
                let a = self.p.atk_a;
                for k in 0..5 {
                    let aa = a + (k as f32 - 2.0) * 0.14;
                    let mut s = Shot::new(Sk::Arrow, true, cx, cy - 3.0, aa.cos() * 820.0, aa.sin() * 820.0, 7.0, 2 + up);
                    s.pierce = true;
                    s.life = 1.0;
                    self.shots.push(s);
                }
                self.p.atk_len = 0.2;
                self.p.atk_t = 0.2;
                self.sfx(Sx::Arrow);
            }
            2 => {
                let mut best: Option<(usize, f32)> = None;
                for (i, e) in self.foes.iter().enumerate() {
                    if e.dead { continue; }
                    let d = ((e.b.cx() - cx).powi(2) + (e.b.cy() - cy).powi(2)).sqrt();
                    if d < 340.0 && best.map_or(true, |b| d < b.1) { best = Some((i, d)); }
                }
                self.ghosts.push((self.p.b.x, self.p.b.y, self.p.face, 0.4));
                self.burst(cx, cy, 20, 0x3a2a4a, 160.0, -40.0, 4.0, 0.6);
                self.sfx(Sx::Dash);
                if let Some((i, _)) = best {
                    let e = self.foes[i];
                    let f = e.facing();
                    let ty = if e.t == Ek::Moth { e.b.cy() - self.p.b.h / 2.0 } else { e.b.y + e.b.h - self.p.b.h };
                    let mut placed = false;
                    for side in [-f, f] {
                        let tx = e.b.cx() + side * (e.b.w / 2.0 + 14.0) - self.p.b.w / 2.0;
                        if self.free(tx, ty, self.p.b.w, self.p.b.h) {
                            self.p.b.x = tx;
                            self.p.b.y = ty;
                            self.p.face = -side;
                            placed = true;
                            break;
                        }
                    }
                    if placed {
                        self.p.b.vx = 0.0;
                        self.p.b.vy = 0.0;
                        self.p.inv = self.p.inv.max(0.4);
                        self.p.atk_a = if self.p.face > 0.0 { 0.0 } else { PI };
                        self.p.atk_len = 0.14;
                        self.p.atk_t = 0.14;
                        self.p.combo = 1;
                        let (nx, ny) = (self.p.b.cx(), self.p.b.cy());
                        self.burst(nx, ny, 20, 0xc9c2ff, 200.0, 0.0, 3.0, 0.5);
                        let f2 = self.p.face;
                        self.hurt_e(i, 4 + up * 2, f2, 1.4);
                        self.freeze = 0.1;
                        return;
                    }
                }
                self.p.shadow = 0.22;
                self.p.inv = self.p.inv.max(0.3);
            }
            3 => {
                self.sfx(Sx::Magic);
                self.flash = 0.25;
                self.shake = 8.0;
                self.ring(cx, cy, 0x8fd8ff, 140.0, 0.45);
                self.ring(cx, cy, 0xffffff, 90.0, 0.3);
                self.burst(cx, cy, 40, 0x8fd8ff, 340.0, 0.0, 3.0, 0.6);
                for o in self.shots.iter_mut() {
                    if !o.f && ((o.x - cx).powi(2) + (o.y - cy).powi(2)).sqrt() < 150.0 { o.life = 0.0; }
                }
                for i in 0..self.foes.len() {
                    let e = self.foes[i];
                    if !e.dead && ovc(e.b.r(), cx, cy, 130.0) { self.hurt_e(i, 3 + up, sgn(e.b.cx() - cx), 1.6); }
                }
                for i in 0..self.rooms[self.ri].objs.len() {
                    if let Some(r) = self.obj_rect(i) {
                        if ovc(r, cx, cy, 160.0) { self.hit_obj(i, true); }
                    }
                }
            }
            _ => {
                if self.p.b.on_g { self.quake(); } else {
                    self.p.slam = true;
                    self.p.b.vy = 1100.0;
                    self.p.b.vx = 0.0;
                }
            }
        }
    }
    fn quake(&mut self) {
        self.p.slam = false;
        let up = self.meta.up_dmg;
        let (cx, by) = (self.p.b.cx(), self.p.b.y + self.p.b.h);
        self.shake = 14.0;
        js::vib(60);
        self.sfx(Sx::Boom);
        self.ring(cx, by, 0xff9a5a, 120.0, 0.45);
        self.burst(cx, by, 30, 0x8c8799, 300.0, 500.0, 4.0, 0.7);
        for d in [-1.0f32, 1.0] {
            let mut s = Shot::new(Sk::Wave, true, cx - 11.0 + d * 10.0, by - 28.0, d * 420.0, 0.0, 0.0, 2 + up);
            s.w = 22.0;
            s.h = 28.0;
            s.life = 1.2;
            self.shots.push(s);
        }
        for i in 0..self.foes.len() {
            let e = self.foes[i];
            if !e.dead && ovc(e.b.r(), cx, by - 10.0, 70.0) { self.hurt_e(i, 3 + up, sgn(e.b.cx() - cx), 2.0); }
        }
        let hit_c = {
            let m = map!(self);
            (fl(by) - 3..=fl(by)).any(|y| (fl(cx) - 2..=fl(cx) + 2).any(|x| m.cell(x, y) == b'C'))
        };
        if hit_c { self.hit_wall_c(3, cx, by - 20.0); }
    }
    fn on_one_way(&self) -> bool {
        let m = map!(self);
        let p = &self.p.b;
        let ty = fl(p.y + p.h + 1.0);
        let mut one = false;
        for tx in fl(p.x)..=fl(p.x + p.w - 0.01) {
            if m.solid(tx, ty) { return false; }
            if m.cell(tx, ty) == b'=' { one = true; }
        }
        one
    }
    fn wall_side(&self, side: i32) -> bool {
        let m = map!(self);
        let p = &self.p.b;
        let tx = if side > 0 { fl(p.x + p.w + 1.0) } else { fl(p.x - 1.0) };
        let (a, b) = (fl(p.y + 6.0), fl(p.y + p.h - 6.0));
        (a..=b).all(|ty| m.grip(tx, ty))
    }
    fn obj_ok(&self, o: Ob) -> bool {
        match o {
            Ob::Altar(n) => {
                let f = [F_DASH, F_GRIP, F_WINGS][n as usize];
                let pre = [F_B1, F_B2, 0][n as usize];
                !self.has(f) && (pre == 0 || self.has(pre))
            }
            Ob::Shard(n) => !self.has(F_SHARD0 << n),
            Ob::Chest(n) => !self.has(F_CHEST0 << n),
            _ => true,
        }
    }
    fn near_obj(&self) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, &(t, x, y)) in self.rooms[self.ri].objs.iter().enumerate() {
            if !matches!(t, Ob::Camp | Ob::Altar(_) | Ob::Shard(_) | Ob::Chest(_) | Ob::Plaque(_)) || !self.obj_ok(t) { continue; }
            let (ox, oy) = (x as f32 * T + T / 2.0, y as f32 * T);
            let dx = (self.p.b.cx() - ox).abs();
            if dx < 46.0 && (self.p.b.y + self.p.b.h - oy).abs() < 40.0 && best.map_or(true, |(_, d)| dx < d) { best = Some((i, dx)); }
        }
        best.map(|b| b.0)
    }
    fn interact(&mut self) {
        let Some(i) = self.near_obj() else { return };
        let (t, x, y) = self.rooms[self.ri].objs[i];
        let (cx, cy) = (x as f32 * T + T / 2.0, y as f32 * T - 30.0);
        match t {
            Ob::Camp => {
                self.meta.camp = self.ri;
                self.p.hp = self.max_hp();
                self.killed.clear();
                self.sfx(Sx::Pick);
                self.ring(cx, cy, 0xffb060, 80.0, 0.6);
                self.save();
                self.open(Menu::Camp);
            }
            Ob::Altar(n) => {
                self.meta.flags |= [F_DASH, F_GRIP, F_WINGS][n as usize];
                self.p.hp = self.max_hp();
                self.sfx(Sx::Pick);
                self.flash = 0.6;
                self.ring(cx, cy, GIFTS[n as usize].2, 120.0, 0.7);
                self.burst(cx, cy, 40, GIFTS[n as usize].2, 260.0, -60.0, 3.0, 1.0);
                self.save();
                self.open(Menu::Gift(n));
            }
            Ob::Shard(n) => {
                self.meta.flags |= F_SHARD0 << n;
                self.p.hp = self.max_hp();
                self.sfx(Sx::Pick);
                self.flash = 0.4;
                self.ring(cx, cy, 0xebe6da, 80.0, 0.6);
                self.burst(cx, cy, 30, 0xebe6da, 220.0, -60.0, 3.0, 0.8);
                self.say("Fragment de masque : +1 Masque, pour toujours.");
                self.save();
            }
            Ob::Chest(n) => {
                self.meta.flags |= F_CHEST0 << n;
                self.sfx(Sx::Lever);
                let amt = if n == 0 { 50 } else { 35 };
                for _ in 0..amt { self.drops.push(Drop { lu: true, x: cx, y: cy, vx: (rr() - 0.5) * 300.0, vy: -200.0 - rr() * 250.0, t: 0.0, got: false }); }
                self.burst(cx, cy, 20, 0xd8b040, 200.0, 300.0, 3.0, 0.6);
                self.say("Un coffre de veilleur, rempli de Lueur !");
                self.save();
            }
            Ob::Plaque(n) => self.say(PLAQUES[n as usize]),
            _ => {}
        }
    }
    fn cam_target(&self) -> Vec2 {
        let (rw, rh, vw, vh) = (self.rw(), self.rh(), self.vw, self.vh);
        let p = &self.p;
        let tx = if rw <= vw { (rw - vw) / 2.0 } else { (p.b.cx() - vw / 2.0 + p.face * 40.0).clamp(0.0, rw - vw) };
        let ty = if rh <= vh { (rh - vh) / 2.0 } else { (p.b.cy() - vh * 0.55).clamp(0.0, rh - vh) };
        vec2(tx, ty)
    }
    /// passe dans la salle voisine quand le centre du joueur sort de la salle
    fn check_room(&mut self) -> bool {
        let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
        if cx >= 0.0 && cy >= 0.0 && cx < self.rw() && cy < self.rh() { return false; }
        let d = &DEFS[self.ri];
        let (gx, gy) = (cx + d.ox as f32 * T, cy + d.oy as f32 * T);
        let Some(j) = room_at(fl(gx), fl(gy)) else { return false };
        let e = &DEFS[j];
        self.p.b.x += (d.ox - e.ox) as f32 * T;
        self.p.b.y += (d.oy - e.oy) as f32 * T;
        self.enter(j);
        true
    }
    fn unstick(&mut self) {
        let dash = self.p.dash_t > 0.0;
        let (x, y, w, h) = (self.p.b.x, self.p.b.y, self.p.b.w, self.p.b.h);
        let blocked = {
            let m = map!(self, dash);
            (fl(y + 2.0)..=fl(y + h - 2.0)).any(|ty| (fl(x + 1.0)..=fl(x + w - 1.0)).any(|tx| m.solid(tx, ty)))
        };
        if !blocked { return; }
        for d in 1..24 {
            for s in [-1.0f32, 1.0] {
                let nx = x + s * d as f32 * 4.0;
                if self.free(nx, y, w, h) { self.p.b.x = nx; return; }
            }
        }
    }

    // ---------- mise à jour ----------
    fn step(&mut self, dt: f32) {
        if self.freeze > 0.0 { self.freeze -= dt; self.press = Keys::default(); return; }
        self.time += dt;
        let k = self.keys;
        let pr = self.press;
        let god = self.god;
        if god { self.meta.flags |= F_DASH | F_GRIP | F_WINGS; self.meta.lueur = self.meta.lueur.max(999); }
        let wings = self.has(F_WINGS);
        let can_dash = self.has(F_DASH);
        let grip = self.has(F_GRIP);
        let spd = CLASSES[self.p.cls].spd;
        {
            let p = &mut self.p;
            p.inv -= dt; p.atk_cd -= dt; p.dash_cd -= dt; p.coyote -= dt; p.jbuf -= dt; p.atk_t -= dt; p.hurt_t -= dt;
            p.drop_t -= dt; p.combo_t -= dt; p.ph += p.b.vx.abs() * dt * 0.055; p.atk_q -= dt; p.guard -= dt; p.wall_lock -= dt;
            p.spec_t -= dt; p.cast -= dt;
            if p.cls == 3 { p.fer = (p.fer + 3.0 * dt).min(99.0); }
            if god { p.fer = 99.0; if !p.b.on_g { p.air_j = p.air_j.max(1); } }
            if pr.jump { p.jbuf = 0.12; }
            if p.b.on_g { p.coyote = 0.1; p.air_j = wings as i32; p.can_dash = true; p.bounced = false; }
        }
        self.fade = (self.fade - dt).max(0.0);
        if self.gate_t > 0.0 { self.gate_t -= dt; }
        for t in self.ot.iter_mut() { *t -= dt; }
        let opn = self.opens()[self.ri];
        self.gate_a = approach(self.gate_a, if opn { 1.0 } else { 0.0 }, dt * if opn { 2.5 } else { 4.0 });
        let dir = (k.right as i32 - k.left as i32) as f32;
        if self.p.shadow > 0.0 {
            // pas de l'ombre sans cible : glissade invisible
            let p = &mut self.p;
            p.shadow -= dt;
            p.b.vy = 0.0;
            p.b.vx = p.face * 720.0;
            let (x, y, f) = (p.b.x, p.b.y, p.face);
            if rr() < 0.5 { self.ghosts.push((x, y, f, 0.25)); }
        } else if self.p.dash_t > 0.0 {
            let p = &mut self.p;
            p.dash_t -= dt;
            p.b.vy = 0.0;
            p.b.vx = p.face * 640.0;
            let (x, y, f) = (p.b.x, p.b.y, p.face);
            let (cx, cy) = (p.b.cx(), p.b.cy());
            self.ghosts.push((x, y, f, 0.28));
            self.parts.push(Part { x: cx, y: cy + (rr() - 0.5) * 20.0, vx: 0.0, vy: 0.0, l: 0.25, ml: 0.25, c: hx(0x6ff0d6), s: 3.0, g: 0.0, fly: false });
            if self.p.dash_t <= 0.0 {
                // ne jamais s'arrêter au milieu d'un voile
                let inside = {
                    let m = map!(self);
                    let b = &self.p.b;
                    (fl(b.y)..=fl(b.y + b.h - 0.01)).any(|ty| (fl(b.x)..=fl(b.x + b.w - 0.01)).any(|tx| m.cell(tx, ty) == b'W'))
                };
                if inside { self.p.dash_t = STEP; } else { self.p.b.vx = self.p.face * 250.0; }
            }
        } else {
            {
                let p = &mut self.p;
                let slow = if p.guard > 0.0 { 0.45 } else { 1.0 };
                if p.slam {
                    p.b.vx = 0.0;
                    p.b.vy = 1100.0;
                } else if p.hurt_t <= 0.0 && p.combo == 3 && p.atk_t > 0.0 && p.cls == 0 {
                    p.b.vx = approach(p.b.vx, 0.0, 1400.0 * dt);
                } else if p.hurt_t <= 0.0 && p.wall_lock <= 0.0 {
                    let atk_slow = if p.cls == 4 && p.atk_t > 0.0 { 0.35 } else { 1.0 };
                    p.b.vx = approach(p.b.vx, dir * spd * slow * atk_slow, if p.b.on_g { 2600.0 } else { 1700.0 } * dt);
                    if dir != 0.0 && p.atk_t <= 0.0 { p.face = dir; }
                }
                if !p.slam { p.b.vy = (p.b.vy + 2100.0 * dt).min(900.0); }
            }
            // griffes de lierre : glissade contre un mur
            self.p.wall = 0;
            if grip && !self.p.b.on_g && !self.p.slam && self.p.wall_lock <= 0.0 && dir != 0.0 && self.p.b.vy > -120.0 {
                let side = dir as i32;
                if self.wall_side(side) {
                    let p = &mut self.p;
                    p.wall = side;
                    p.b.vy = p.b.vy.min(140.0);
                    p.face = -dir;
                    p.can_dash = true;
                    p.air_j = wings as i32;
                    if rr() < 0.3 {
                        let (x, y) = (p.b.cx() + dir * 9.0, p.b.y + p.b.h - 6.0);
                        self.part(x, y, -dir * 20.0, -20.0, 0.3, 0x9ad07a, 2.0, 100.0);
                    }
                }
            }
            let oneway = self.on_one_way();
            let p = &mut self.p;
            if k.down && p.jbuf > 0.0 && p.b.on_g && oneway {
                p.drop_t = 0.22; p.jbuf = 0.0; p.b.y += 2.0; p.b.on_g = false; p.coyote = 0.0;
            } else if p.jbuf > 0.0 && p.coyote > 0.0 {
                p.b.vy = -720.0; p.jbuf = 0.0; p.coyote = 0.0; p.b.on_g = false; p.jumping = true;
                let (x, y) = (p.b.cx(), p.b.y + p.b.h);
                self.sfx(Sx::Jump);
                self.burst(x, y, 6, 0x8c8799, 90.0, 200.0, 2.0, 0.4);
            } else if p.jbuf > 0.0 && p.wall != 0 {
                let w = p.wall as f32;
                p.b.vy = -700.0; p.b.vx = -w * 330.0; p.wall_lock = 0.16; p.face = -w; p.jbuf = 0.0; p.jumping = true; p.wall = 0;
                let (x, y) = (p.b.cx() + w * 9.0, p.b.cy());
                self.sfx(Sx::Jump);
                self.burst(x, y, 8, 0x9ad07a, 120.0, 200.0, 2.5, 0.4);
            } else if p.jbuf > 0.0 && p.air_j > 0 && !p.b.on_g {
                p.b.vy = -640.0; p.air_j -= 1; p.jbuf = 0.0; p.jumping = true;
                let (x, y) = (p.b.cx(), p.b.y + p.b.h);
                self.sfx(Sx::Jump);
                self.burst(x, y, 12, 0xc9c2ff, 140.0, 0.0, 2.5, 0.4);
                self.ring(x, y, 0xc9c2ff, 30.0, 0.3);
            }
            let p = &mut self.p;
            if p.jumping && !k.jump && p.b.vy < -260.0 && p.wall_lock <= 0.0 { p.b.vy = -260.0; }
            if pr.dash && can_dash && p.dash_cd <= 0.0 && p.can_dash && !p.slam {
                p.dash_t = 0.15; p.dash_cd = 0.5; p.can_dash = false; p.atk_t = 0.0;
                if p.wall != 0 { p.face = -p.wall as f32; } else if dir != 0.0 { p.face = dir; }
                p.wall = 0;
                self.sfx(Sx::Dash);
            } else if pr.dash && !can_dash {
                self.toast = (1.6, "Tu ne maîtrises pas encore l’Élan.".into());
            }
            if pr.spec && !self.p.slam { self.special(); }
            if pr.atk && !self.p.slam {
                if self.p.atk_cd <= 0.0 { self.start_atk(); } else if self.p.atk_t < self.p.atk_len - 0.05 { self.p.atk_q = 0.25; }
            } else if self.p.atk_q > 0.0 && self.p.atk_cd <= 0.0 {
                self.p.atk_q = 0.0;
                self.start_atk();
            }
        }
        let was_g = self.p.b.on_g;
        let vy_in = self.p.b.vy;
        self.p.b.drop = self.p.drop_t > 0.0;
        {
            let dash = self.p.dash_t > 0.0;
            let m = map!(self, dash);
            mv(&m, &mut self.p.b, dt);
        }
        self.unstick();
        if self.p.b.vy >= 0.0 { self.p.jumping = false; }
        self.p.land -= dt;
        if !was_g && self.p.b.on_g {
            if self.p.slam { self.quake(); }
            if vy_in > 380.0 {
                self.p.land = 0.13;
                let (cx, by) = (self.p.b.cx(), self.p.b.y + self.p.b.h);
                for s in [-1.0, 1.0] {
                    for _ in 0..4 { self.part(cx + s * 6.0, by - 2.0, s * (60.0 + rr() * 90.0), -20.0 - rr() * 40.0, 0.4, 0x8c8799, 3.0, 150.0); }
                }
                if vy_in > 800.0 { self.shake = self.shake.max(3.0); self.ring(cx, by, 0x8c8799, 34.0, 0.3); }
            }
        }
        if self.p.b.on_g && self.p.b.vx.abs() > 200.0 && rr() < 0.1 {
            let f = self.p.face;
            let (x, y) = (self.p.b.cx() - f * 6.0, self.p.b.y + self.p.b.h - 2.0);
            self.part(x, y, -f * 40.0, -30.0, 0.35, 0x6d6878, 2.5, 60.0);
        }
        let active = match self.p.cls { 4 => self.p.atk_t > 0.04 && self.p.atk_t < self.p.atk_len - 0.08, 2 => self.p.atk_t > 0.02, _ => self.p.atk_t > 0.04 };
        if active && self.melee() { self.do_attack(); }
        // pics
        {
            let m = map!(self);
            let p = &self.p.b;
            let mut hit = false;
            for y in fl(p.y)..=fl(p.y + p.h - 0.01) {
                for x in fl(p.x + 3.0)..=fl(p.x + p.w - 3.0) {
                    if m.cell(x, y) == b'^' && p.y + p.h > y as f32 * T + 14.0 { hit = true; }
                }
            }
            if hit && self.playing() { self.hazard(); self.press = Keys::default(); return; }
        }
        // position sûre
        if self.p.b.on_g {
            let m = map!(self);
            let p = &self.p.b;
            let fy = fl(p.y + p.h + 1.0);
            let (l, r) = (fl(p.x), fl(p.x + p.w - 0.01));
            let mut ok = m.floor(l, fy) && m.floor(r, fy);
            for x in l - 1..=r + 1 { if m.cell(x, fy - 1) == b'^' || m.cell(x, fy) == b'^' { ok = false; } }
            let near = self.foes.iter().any(|e| !e.dead && (e.b.x - p.x).abs() < 70.0 && (e.b.y - p.y).abs() < 70.0);
            if ok && !near { self.p.safe = (p.x, p.y); }
        }
        if pr.up { self.interact(); }
        if !self.playing() { self.press = Keys::default(); return; }
        if self.check_room() { self.press = Keys::default(); return; }
        // braise perdue
        if let Some((r, x, y, n)) = self.meta.shade {
            if r == self.ri && ((self.p.b.x - x).powi(2) + (self.p.b.y - y).powi(2)).sqrt() < 30.0 {
                self.meta.lueur += n;
                self.meta.shade = None;
                self.lu_p = 0.4;
                self.sfx(Sx::Pick);
                let (cx, cy) = (self.p.b.cx(), self.p.b.cy());
                self.ring(cx, cy, 0xffb060, 90.0, 0.6);
                self.burst(cx, cy, 30, 0xffb060, 240.0, -60.0, 3.0, 0.9);
                self.say(&format!("Tu retrouves ta braise perdue : +{n} Lueur."));
                self.save();
            }
        }
        // boss
        let bk = match self.ri {
            TOUR if !self.has(F_B1) && self.p.b.x > 6.0 * T => Some(0u8),
            TOMBEAU if !self.has(F_B2) && self.p.b.x > 7.0 * T => Some(1),
            TRONE if !self.has(F_B3) && self.p.b.x > 8.0 * T && self.p.b.y > 8.0 * T => Some(2),
            _ => None,
        };
        if let Some(bk) = bk {
            if self.boss().is_none() {
                let b = self.mk_boss(bk);
                self.foes.push(b);
                self.lock = true;
                self.shake = 12.0;
                self.bars = 2.4;
                js::vib(100);
                self.sfx(Sx::Boom);
                self.title = (3.0, BOSS_NAMES[bk as usize].into());
                self.burst(b.b.cx(), b.b.y + b.b.h, 40, 0xe0533d, 300.0, 200.0, 3.5, 1.0);
            }
        }
        for i in 0..self.foes.len() {
            if self.foes[i].dead { continue; }
            if self.foes[i].t == Ek::Boss { self.up_boss(i, dt) } else { self.up_e(i, dt) }
        }
        let pb = Rect::new(self.p.b.x + 2.0, self.p.b.y + 2.0, self.p.b.w - 4.0, self.p.b.h - 2.0);
        for i in 0..self.foes.len() {
            let e = self.foes[i];
            if !e.dead && ov(pb, Rect::new(e.b.x + 3.0, e.b.y + 3.0, e.b.w - 6.0, e.b.h - 4.0)) { self.hurt(1, e.b.cx()); }
        }
        self.up_shots(dt);
        self.up_drops(dt);
        self.ambient();
        let tg = self.cam_target();
        self.cam.x += (tg.x - self.cam.x) * (dt * 6.0).min(1.0);
        self.cam.y += (tg.y - self.cam.y) * (dt * 5.0).min(1.0);
        self.toast.0 -= dt;
        self.title.0 -= dt;
        self.foes.retain(|f| !f.dead);
        self.press = Keys::default();
    }
    fn ambient(&mut self) {
        let x = self.cam.x + rr() * self.vw;
        let bio = DEFS[self.ri].biome;
        match bio {
            1 => {
                if rr() < 0.25 { let y = self.cam.y - 4.0; self.part(x, y, -30.0 - rr() * 40.0, 50.0 + rr() * 40.0, 12.0, 0xcfd8e8, rr() * 1.6 + 0.6, 0.0); }
            }
            2 => {
                if rr() < 0.05 { self.parts.push(Part { x, y: self.cam.y, vx: 0.0, vy: 60.0, l: 3.0, ml: 3.0, c: hx(0x8ec5d6), s: 2.0, g: 900.0, fly: false }); }
            }
            _ => {}
        }
        if rr() < 0.25 {
            let c = if self.boss().is_some() { 0xe0533d } else if rr() < 0.2 { 0xffb060 } else { 0x7d7888 };
            let y = self.cam.y + self.vh + 4.0;
            self.part(x, y, (rr() - 0.5) * 14.0, -20.0 - rr() * 30.0, 9.0, c, rr() * 1.8 + 0.6, 0.0);
        }
        // braises des feux de camp et des braseros
        let n = self.rooms[self.ri].objs.len();
        for i in 0..n {
            let (o, ox, oy) = self.rooms[self.ri].objs[i];
            let lit = match o { Ob::Camp => true, Ob::Brazier => self.ot[i] > 0.0 || self.has(F_GCAGE), Ob::Torch => true, _ => false };
            if lit && rr() < if o == Ob::Torch { 0.03 } else { 0.12 } {
                let (px, py) = (ox as f32 * T + T / 2.0, oy as f32 * T - if o == Ob::Camp { 16.0 } else if o == Ob::Torch { 6.0 } else { 34.0 });
                self.parts.push(Part { x: px + (rr() - 0.5) * 12.0, y: py, vx: (rr() - 0.5) * 20.0, vy: -40.0 - rr() * 40.0, l: 1.0, ml: 1.0, c: hx(if rr() < 0.5 { 0xffb060 } else { 0xff7a3a }), s: 2.0, g: 0.0, fly: true });
            }
        }
    }
    fn fx(&mut self, dt: f32) {
        let mut splash = vec![];
        {
            let m = map!(self);
            for q in self.parts.iter_mut() {
                q.l -= dt;
                q.vy += q.g * dt;
                if q.fly { q.vx += (rr() - 0.5) * 120.0 * dt; }
                q.x += q.vx * dt;
                q.y += q.vy * dt;
                if q.g > 800.0 && m.solid(fl(q.x), fl(q.y)) { q.l = 0.0; splash.push((q.x, fl(q.y) as f32 * T)); }
            }
        }
        for (x, y) in splash { self.burst(x, y, 4, 0x8ec5d6, 70.0, 500.0, 2.0, 0.3); }
        self.parts.retain(|q| q.l > 0.0);
        let pc = if self.touch { 350 } else { 700 };
        if self.parts.len() > pc { let n = self.parts.len() - pc; self.parts.drain(0..n); }
        for g in self.ghosts.iter_mut() { g.3 -= dt; }
        self.ghosts.retain(|g| g.3 > 0.0);
        for r in self.rings.iter_mut() { r.l -= dt; }
        self.rings.retain(|r| r.l > 0.0);
        for s in self.sparks.iter_mut() { s.3 -= dt; }
        self.sparks.retain(|s| s.3 > 0.0);
        for e in self.foes.iter_mut() { e.sq -= dt; }
        self.shake = (self.shake - dt * 30.0).max(0.0);
        self.flash = (self.flash - dt * 1.6).max(0.0);
        self.red_f = (self.red_f - dt * 1.4).max(0.0);
        self.bars = (self.bars - dt).max(0.0);
        self.lu_p = (self.lu_p - dt).max(0.0);
        if let Some((k, t)) = self.m_break { self.m_break = if t - dt <= 0.0 { None } else { Some((k, t - dt)) }; }
        if self.dim > 0.0 { self.dim = (self.dim + dt * 0.9).min(0.85); }
    }
    fn up_e(&mut self, i: usize, dt: f32) {
        let mut e = self.foes[i];
        e.fl -= dt; e.t2 += dt; e.kb_t -= dt; e.rec -= dt;
        let (px, py) = (self.p.b.cx(), self.p.b.cy());
        let (ex, ey) = (e.b.cx(), e.b.cy());
        let (dx, dy) = (px - ex, py - ey);
        let dist = (dx * dx + dy * dy).sqrt();
        let (rw, rh) = (self.rw(), self.rh());
        let mut hurt_me = false;
        {
            let m = map!(self);
            match e.t {
                Ek::Crawler => {
                    e.b.vx = if e.kb_t > 0.0 { e.kbx } else { e.dir * e.spd };
                    e.b.vy = (e.b.vy + 2100.0 * dt).min(900.0);
                    mv(&m, &mut e.b, dt);
                    if e.kb_t <= 0.0 {
                        if e.b.hit_wall != 0 { e.dir *= -1.0; } else if e.b.on_g {
                            let fx = if e.dir > 0.0 { e.b.x + e.b.w + 2.0 } else { e.b.x - 2.0 };
                            let (tx, ty) = (fl(fx), fl(e.b.y + e.b.h + 2.0));
                            if !m.floor(tx, ty) || m.cell(tx, ty - 1) == b'^' { e.dir *= -1.0; }
                        }
                    }
                }
                Ek::Moth => {
                    if e.kb_t > 0.0 { e.b.vx = e.kbx; e.b.vy = -60.0; } else if dist < 330.0 || e.ag {
                        e.ag = true;
                        let mx = if e.elite { 160.0 } else { 120.0 };
                        e.b.vx = (e.b.vx + sgn(dx) * 300.0 * dt).clamp(-mx, mx);
                        e.b.vy = (e.b.vy + sgn(dy - 8.0) * 300.0 * dt).clamp(-mx, mx);
                    } else {
                        e.b.vx = (e.hx - e.b.x) * 0.8;
                        e.b.vy = (e.t2 * 2.0).sin() * 30.0;
                    }
                    e.b.x = (e.b.x + e.b.vx * dt).clamp(T, rw - T - e.b.w);
                    e.b.y = (e.b.y + e.b.vy * dt + (e.t2 * 6.0).sin() * 0.4).clamp(T, rh - 2.0 * T - e.b.h);
                }
                Ek::Husk => {
                    e.b.vy = (e.b.vy + 2100.0 * dt).min(900.0);
                    e.stt -= dt;
                    let sp = if e.elite { 1.3 } else { 1.0 };
                    if e.kb_t > 0.0 {
                        e.b.vx = e.kbx;
                        if e.st == St::Wind || e.st == St::Lunge { e.st = St::Rec; e.stt = 0.4; }
                    } else {
                        match e.st {
                            St::Pat => { e.b.vx = e.dir * 45.0; if dist < 270.0 && dy.abs() < 70.0 { e.st = St::App; } }
                            St::App => {
                                if dx != 0.0 { e.dir = sgn(dx); }
                                e.b.vx = e.dir * 85.0 * sp;
                                if dx.abs() < 95.0 && dy.abs() < 50.0 { e.st = St::Wind; e.stt = 0.45 / sp; } else if dist > 420.0 { e.st = St::Pat; }
                            }
                            St::Wind => { e.b.vx = 0.0; if e.stt <= 0.0 { e.st = St::Lunge; e.stt = 0.26; if self.sound { js::sfx(Sx::Slash2 as i32) } } }
                            St::Lunge => { e.b.vx = e.dir * 360.0 * sp; if e.stt <= 0.0 { e.st = St::Rec; e.stt = 0.65; } }
                            _ => { e.b.vx = approach(e.b.vx, 0.0, 1600.0 * dt); if e.stt <= 0.0 { e.st = St::App; } }
                        }
                    }
                    mv(&m, &mut e.b, dt);
                    e.ph += e.b.vx.abs() * dt * 0.06;
                    if e.b.on_g && e.kb_t <= 0.0 {
                        let fx = if e.dir > 0.0 { e.b.x + e.b.w + 2.0 } else { e.b.x - 2.0 };
                        let (tx, ty) = (fl(fx), fl(e.b.y + e.b.h + 2.0));
                        let edge = !m.floor(tx, ty) || m.cell(tx, ty - 1) == b'^';
                        if e.b.hit_wall != 0 || edge {
                            if e.st == St::Pat { e.dir *= -1.0; } else { e.b.vx = 0.0; e.b.x -= e.dir; }
                        }
                    }
                    if e.st == St::Lunge || (e.st == St::Rec && e.stt > 0.5) {
                        let sw = Rect::new(if e.dir > 0.0 { e.b.x + e.b.w } else { e.b.x - 30.0 }, e.b.y + 4.0, 30.0, 16.0);
                        if ov(self.p.b.r(), sw) { hurt_me = true; }
                    }
                }
                _ => {
                    e.b.vx = if e.kb_t > 0.0 { e.kbx } else { 0.0 };
                    e.b.vy = (e.b.vy + 2100.0 * dt).min(900.0);
                    mv(&m, &mut e.b, dt);
                    e.face = if dx == 0.0 { 1.0 } else { sgn(dx) };
                    e.cd -= dt;
                    if e.cd <= 0.0 && dist < 470.0 {
                        e.ch += dt;
                        if e.ch > 0.5 {
                            let a = dy.atan2(dx);
                            let spread: &[f32] = if e.elite { &[-0.25, 0.0, 0.25] } else { &[0.0] };
                            for s in spread {
                                self.shots.push(Shot::new(Sk::Orb, false, ex, e.b.y + 6.0, (a + s).cos() * 210.0, (a + s).sin() * 210.0, 7.0, 1));
                            }
                            e.cd = 2.2 + rr() * 0.7;
                            e.ch = 0.0;
                            e.rec = 0.3;
                            if self.sound { js::sfx(Sx::Shoot as i32) }
                        }
                    }
                }
            }
        }
        self.foes[i] = e;
        if hurt_me { self.hurt(1, e.b.cx()); }
    }
    fn up_boss(&mut self, i: usize, dt: f32) {
        let mut b = self.foes[i];
        b.fl -= dt;
        b.stt -= dt;
        b.b.vy = (b.b.vy + 2100.0 * dt).min(1100.0);
        let px = self.p.b.cx();
        let bx = b.b.cx();
        let ph2 = b.hp < b.max / 2;
        let sg = if px - bx == 0.0 { b.face } else { sgn(px - bx) };
        let go = |b: &mut Foe, s: St, t: f32| { b.st = s; b.stt = t; b.fired = false; };
        let rw = self.rw();
        let bk = b.bk;
        let mut hurt_me = false;
        match b.st {
            St::Idle => {
                b.b.vx = approach(b.b.vx, 0.0, 2000.0 * dt);
                b.face = sg;
                if b.stt <= 0.0 {
                    let d = (px - bx).abs();
                    let r = rr();
                    let moths = self.foes.iter().filter(|f| f.t == Ek::Moth && !f.dead).count();
                    if bk == 2 && r < 0.18 && moths < 2 {
                        go(&mut b, St::Summon, 0.8);
                    } else if bk == 0 {
                        if d > 220.0 {
                            if r < 0.5 { go(&mut b, St::Tele, if ph2 { 0.35 } else { 0.5 }) } else { go(&mut b, St::Crouch, 0.35) }
                        } else if r < 0.5 {
                            b.n = 0;
                            go(&mut b, St::Wind, if ph2 { 0.22 } else { 0.32 })
                        } else if r < 0.75 {
                            go(&mut b, St::Crouch, 0.35)
                        } else {
                            go(&mut b, St::Walk, 0.6)
                        }
                    } else if d > 280.0 && r < 0.45 {
                        go(&mut b, St::Tele, if ph2 { 0.4 } else { 0.6 })
                    } else if r < 0.4 {
                        go(&mut b, St::Crouch, 0.35)
                    } else if r < 0.7 {
                        go(&mut b, St::Volley, 0.5)
                    } else {
                        go(&mut b, St::Walk, 0.9)
                    }
                }
            }
            St::Walk => { b.face = sg; b.b.vx = b.face * if ph2 { 150.0 } else { 100.0 }; if b.stt <= 0.0 { go(&mut b, St::Idle, 0.2) } }
            St::Tele => { b.b.vx = 0.0; if b.stt <= 0.0 { go(&mut b, St::Charge, 1.4); self.sfx(Sx::Dash); } }
            St::Charge => {
                b.b.vx = b.face * match bk { 0 => if ph2 { 560.0 } else { 470.0 }, _ => if ph2 { 620.0 } else { 510.0 } };
                if rr() < 0.5 { self.part(bx, b.b.y + b.b.h, -b.face * 80.0, -40.0, 0.4, 0x7d7888, 3.0, 200.0); }
            }
            St::Wind => {
                b.b.vx = 0.0;
                b.face = sg;
                if b.stt <= 0.0 { go(&mut b, St::Lunge, 0.18); self.sfx(Sx::Slash2); }
            }
            St::Lunge => {
                b.b.vx = b.face * 460.0;
                let sw = Rect::new(if b.face > 0.0 { b.b.x + b.b.w } else { b.b.x - 44.0 }, b.b.y + 6.0, 44.0, 30.0);
                if ov(self.p.b.r(), sw) { hurt_me = true; }
                if b.stt <= 0.0 {
                    b.n += 1;
                    if b.n < 3 { go(&mut b, St::Wind, if ph2 { 0.14 } else { 0.22 }) } else { go(&mut b, St::Rec, 0.7) }
                }
            }
            St::Rec => { b.b.vx = approach(b.b.vx, 0.0, 2400.0 * dt); if b.stt <= 0.0 { go(&mut b, St::Idle, 0.3) } }
            St::Stun => { b.b.vx = 0.0; if b.stt <= 0.0 { go(&mut b, St::Idle, 0.4) } }
            St::Crouch => {
                b.b.vx = 0.0;
                if b.stt <= 0.0 { b.b.vy = -950.0; b.b.vx = ((px - bx) / 0.9).clamp(-430.0, 430.0); b.air_t = 0.0; go(&mut b, St::Air, 3.0); }
            }
            St::Air => { b.air_t += dt; }
            St::Summon => {
                b.b.vx = 0.0;
                if b.stt <= 0.4 && !b.fired {
                    b.fired = true;
                    for s in [-1.0f32, 1.0] {
                        let mx = ((bx + s * 120.0) / T).clamp(2.0, rw / T - 3.0) as i32;
                        let mut m = self.mk_e(-1, b'm', mx, 5);
                        m.ag = true;
                        self.foes.push(m);
                        self.burst(mx as f32 * T + T / 2.0, 5.0 * T, 16, 0xb5ab9e, 160.0, 0.0, 3.0, 0.6);
                    }
                    self.sfx(Sx::Magic);
                } else if b.stt <= 0.0 { go(&mut b, St::Idle, 0.5) }
            }
            _ => {
                b.b.vx = 0.0;
                if b.stt <= 0.0 && !b.fired {
                    b.fired = true;
                    let n = if ph2 { 5 } else { 3 };
                    let a0 = (self.p.b.y - b.b.y - 20.0).atan2(px - bx);
                    for k in 0..n {
                        let a = a0 + (k as f32 - (n - 1) as f32 / 2.0) * 0.22;
                        self.shots.push(Shot::new(Sk::Orb, false, bx + b.face * 20.0, b.b.y + 18.0, a.cos() * 230.0, a.sin() * 230.0, 8.0, 1));
                    }
                    self.sfx(Sx::Shoot);
                    b.stt = 0.7;
                } else if b.stt <= 0.0 && b.fired { go(&mut b, St::Idle, if ph2 { 0.3 } else { 0.6 }) }
            }
        }
        {
            let m = map!(self);
            mv(&m, &mut b.b, dt);
        }
        if b.st == St::Charge && (b.b.hit_wall != 0 || b.stt <= 0.0) {
            if b.b.hit_wall != 0 {
                self.shake = 12.0;
                self.sfx(Sx::Boom);
                if bk > 0 {
                    for _ in 0..(if ph2 { 4 } else { 3 } + bk as i32 - 1) {
                        let x = (px + (rr() - 0.5) * 360.0).clamp(2.0 * T, rw - 2.0 * T);
                        self.shots.push(Shot::new(Sk::Rock, false, x, T + 6.0, 0.0, 0.0, 8.0, 1));
                    }
                }
            }
            go(&mut b, St::Stun, if bk == 0 { 0.6 } else { 0.8 });
        }
        if b.st == St::Air && b.b.on_g && b.air_t > 0.15 {
            self.shake = 14.0;
            js::vib(50);
            self.sfx(Sx::Boom);
            let bx = b.b.cx();
            let by = b.b.y + b.b.h;
            self.ring(bx, by, 0xe0533d, 120.0, 0.45);
            self.burst(bx, by, 20, 0x7d7888, 260.0, 500.0, 3.5, 0.6);
            if bk > 0 || ph2 {
                for d in [-1.0, 1.0] {
                    let mut s = Shot::new(Sk::Wave, false, bx - 10.0, by - 26.0, d * if ph2 { 340.0 } else { 280.0 }, 0.0, 0.0, 1);
                    s.w = 20.0;
                    s.h = 26.0;
                    s.life = 3.0;
                    self.shots.push(s);
                }
            }
            if bk == 2 && ph2 {
                for _ in 0..3 {
                    let x = (px + (rr() - 0.5) * 300.0).clamp(2.0 * T, rw - 2.0 * T);
                    self.shots.push(Shot::new(Sk::Rock, false, x, T + 6.0, 0.0, 0.0, 8.0, 1));
                }
            }
            go(&mut b, St::Idle, if ph2 { 0.4 } else { 0.7 });
        }
        self.foes[i] = b;
        if hurt_me { self.hurt(1, b.b.cx()); }
    }
    fn up_shots(&mut self, dt: f32) {
        let guard = self.p.guard > 0.0;
        for si in 0..self.shots.len() {
            {
                let o = &mut self.shots[si];
                o.life -= dt;
                if o.k == Sk::Rock { o.vy = (o.vy + 900.0 * dt).min(700.0); }
                o.x += o.vx * dt;
                o.y += o.vy * dt;
            }
            let (x, y, r, w, h, vx, vy, f, k, d) = {
                let o = &self.shots[si];
                (o.x, o.y, o.r, o.w, o.h, o.vx, o.vy, o.f, o.k, o.d)
            };
            if self.shots[si].life <= 0.0 { continue; }
            if k == Sk::Wave {
                let hitw = { let m = map!(self); m.solid(fl(x + if vx > 0.0 { w } else { 0.0 }), fl(y + h - 4.0)) };
                if hitw { self.shots[si].life = 0.0; }
                if rr() < 0.6 { self.part(x + w / 2.0, y + h, (rr() - 0.5) * 60.0, -120.0 - rr() * 80.0, 0.35, if f { 0xff9a5a } else { 0xe0533d }, 3.0, 300.0); }
                let rect = Rect::new(x, y, w, h);
                if f {
                    for fi in 0..self.foes.len() {
                        let e = self.foes[fi];
                        if !e.dead && !self.shots[si].hit.contains(&e.uid) && ov(e.b.r(), rect) {
                            self.shots[si].hit.push(e.uid);
                            self.hurt_e(fi, d, sgn(vx), 1.2);
                        }
                    }
                } else if ov(self.p.b.r(), rect) { self.hurt(1, x + w / 2.0); }
                continue;
            }
            let (solid, crack) = { let m = map!(self); (m.solid(fl(x), fl(y)), m.cell(fl(x), fl(y)) == b'C') };
            if solid {
                self.shots[si].life = 0.0;
                if f && crack { self.hit_wall_c(1, x, y); }
                let c = if f { CLASSES[self.p.cls].col } else { 0xe0533d };
                self.burst(x, y, 5, c, 100.0, 400.0, 3.0, 0.5);
                continue;
            }
            if f {
                if k == Sk::Arrow && rr() < 0.4 { self.part(x, y, 0.0, 0.0, 0.15, 0xe7e3da, 1.5, 0.0); }
                if k == Sk::Bolt { self.part(x + (rr() - 0.5) * 6.0, y + (rr() - 0.5) * 6.0, 0.0, 0.0, 0.25, 0x8fd8ff, 2.5, 0.0); }
                for fi in 0..self.foes.len() {
                    let e = self.foes[fi];
                    if !e.dead && !self.shots[si].hit.contains(&e.uid) && ovc(e.b.r(), x, y, r) {
                        self.shots[si].hit.push(e.uid);
                        self.hurt_e(fi, d, if vx == 0.0 { 1.0 } else { sgn(vx) }, 1.0);
                        if !self.shots[si].pierce { self.shots[si].life = 0.0; break; }
                    }
                }
                for i in 0..self.rooms[self.ri].objs.len() {
                    let id = 1_000_000 + i as u32;
                    if self.shots[si].hit.contains(&id) { continue; }
                    if let Some(rc) = self.obj_rect(i) {
                        if ovc(rc, x, y, r) { self.shots[si].hit.push(id); self.hit_obj(i, false); }
                    }
                }
            } else {
                let p = &self.p;
                let pr = Rect::new(p.b.x + 2.0, p.b.y + 2.0, p.b.w - 4.0, p.b.h - 4.0);
                if guard && ovc(Rect::new(pr.x - 10.0, pr.y - 6.0, pr.w + 20.0, pr.h + 12.0), x, y, r) {
                    // le bouclier renvoie le projectile
                    let dd = 2 + self.meta.up_dmg;
                    let o = &mut self.shots[si];
                    o.f = true;
                    o.vx = -vx * 1.4;
                    o.vy = -vy * 1.4;
                    o.d = dd;
                    o.life = 2.0;
                    self.sfx(Sx::Block);
                    self.ring(x, y, 0xd8e4ff, 30.0, 0.25);
                } else if ovc(pr, x, y, r) && p.inv <= 0.0 && p.dash_t <= 0.0 && p.shadow <= 0.0 {
                    self.shots[si].life = 0.0;
                    self.hurt(1, x);
                }
            }
        }
        self.shots.retain(|o| o.life > 0.0);
    }
    fn up_drops(&mut self, dt: f32) {
        let (pcx, pcy) = (self.p.b.cx(), self.p.b.cy());
        let mut got = vec![];
        {
            let m = map!(self);
            for d in self.drops.iter_mut() {
                d.t += dt;
                let (dx, dy) = (pcx - d.x, pcy - d.y);
                let dist = (dx * dx + dy * dy).sqrt().max(0.001);
                if d.t > 0.35 && (dist < 110.0 || d.t > 3.5) {
                    let v = (700.0 - dist).max(320.0);
                    d.x += dx / dist * v * dt;
                    d.y += dy / dist * v * dt;
                } else {
                    d.vy = (d.vy + 1300.0 * dt).min(700.0);
                    let nx = d.x + d.vx * dt;
                    if m.solid(fl(nx), fl(d.y)) { d.vx *= -0.5; } else { d.x = nx; }
                    let ny = d.y + d.vy * dt;
                    let (ty, tx) = (fl(ny + 4.0), fl(d.x));
                    if d.vy > 0.0 && m.floor(tx, ty) && d.y + 4.0 <= ty as f32 * T + 1.0 { d.y = ty as f32 * T - 4.0; d.vy *= -0.35; d.vx *= 0.8; } else { d.y = ny; }
                }
                if dist < 18.0 { d.got = true; got.push((d.lu, d.x, d.y)); }
            }
        }
        for (lu, x, y) in got {
            if lu {
                self.meta.lueur += 1;
                self.lu_p = 0.25;
                self.sfx(Sx::Coin);
                if rr() < 0.4 { self.ring(x, y, 0xffb060, 16.0, 0.25); }
            } else {
                self.p.hp = (self.p.hp + 1).min(self.max_hp());
                self.sfx(Sx::Pick);
                self.ring(x, y, 0xebe6da, 40.0, 0.4);
            }
        }
        self.drops.retain(|d| !d.got);
    }
}

mod draw;
mod ui;

fn window_conf() -> Conf {
    Conf { window_title: "Veille des Cendres".into(), high_dpi: true, sample_count: 1, window_width: 1280, window_height: 720, ..Default::default() }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand((macroquad::miniquad::date::now() * 1000.0) as u64);
    let mut g = Game::new();
    g.load();
    let c = g.meta.camp;
    let (x, y) = g.camp_pos(c);
    g.p.b.x = x;
    g.p.b.y = y;
    g.enter(c);
    g.p.hp = g.max_hp();
    g.title.0 = 0.0;
    g.fade = 0.0;
    g.open(Menu::Title);
    loop {
        let mut dt = get_frame_time().min(0.05);
        if option_env!("VEILLE_DEBUG").is_some() && is_key_down(KeyCode::T) { dt *= 0.04; }
        g.fps = g.fps * 0.95 + (1.0 / get_frame_time().max(0.001)) * 0.05;
        g.layout();
        g.input();
        if let Some((t, m)) = g.pending.clone() {
            if t - dt <= 0.0 { g.pending = None; g.open(m); } else { g.pending = Some((t - dt, m)); }
        }
        if g.playing() {
            g.acc += dt;
            let mut first = true;
            while g.acc >= STEP && g.playing() {
                if !first { g.press = Keys::default(); }
                g.step(STEP);
                g.acc -= STEP;
                first = false;
            }
        } else {
            g.acc = 0.0;
            g.time += dt;
        }
        g.fx(dt);
        g.draw();
        next_frame().await;
    }
}
