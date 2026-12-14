// Le monde : 9 salles posées sur une grille globale (en tuiles). Chaque salle a son origine,
// ses tuiles, ses objets et ses ennemis. Les ouvertures de deux salles voisines se font face.
//
// Tuiles : '#' pierre, 'L' marbre lisse (impossible de s'y agripper), '=' plateforme traversable,
// '^' pics, 'C' mur fissuré, 'W' voile d'ombre (traversable seulement en Élan), 'G' herse / grille.
// Ennemis : h soldat, c scarabée, s cracheur, m phalène (majuscule = élite).

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ob {
    Camp,
    Switch,
    Rune(u8),
    Brazier,
    Altar(u8),
    Shard(u8),
    Plaque(u8),
    Torch,
    Mural,
    Throne,
    Chest(u8),
}

pub const NR: usize = 9;
pub const HUB: usize = 0;
pub const REMPARTS: usize = 1;
pub const TOUR: usize = 2;
pub const OSSUAIRE: usize = 3;
pub const TOMBEAU: usize = 4;
pub const RELIQ: usize = 5;
pub const CLOCHER: usize = 6;
pub const GALERIE: usize = 7;
pub const TRONE: usize = 8;

pub struct RoomDef {
    pub name: &'static str,
    pub ox: i32,
    pub oy: i32,
    pub w: usize,
    pub h: usize,
    pub biome: usize,
}
pub const DEFS: [RoomDef; NR] = [
    RoomDef { name: "Halle du Bourg", ox: 0, oy: 0, w: 40, h: 17, biome: 0 },
    RoomDef { name: "Remparts", ox: 40, oy: 0, w: 60, h: 17, biome: 1 },
    RoomDef { name: "Tour de garde", ox: 100, oy: 0, w: 32, h: 17, biome: 1 },
    RoomDef { name: "Ossuaire", ox: 0, oy: 17, w: 60, h: 17, biome: 2 },
    RoomDef { name: "Tombeau du Gardien", ox: 60, oy: 17, w: 34, h: 17, biome: 2 },
    RoomDef { name: "Reliquaire", ox: -10, oy: 17, w: 10, h: 17, biome: 2 },
    RoomDef { name: "Clocher", ox: 0, oy: -34, w: 20, h: 34, biome: 3 },
    RoomDef { name: "Galerie royale", ox: 20, oy: -34, w: 50, h: 17, biome: 4 },
    RoomDef { name: "Salle du trône", ox: 70, oy: -34, w: 36, h: 17, biome: 4 },
];
pub const BIOMES: [&str; 5] = ["Bourg", "Remparts", "Crypte", "Clocher", "Palais"];

pub const PLAQUES: [&str; 8] = [
    "Les anciens veilleurs montaient au clocher en s’agrippant aux murs du puits.",
    "Un voile d’ombre scelle l’ossuaire. Seul un élan fulgurant peut le traverser.",
    "Le mécanisme des remparts ne lève la herse qu’un court instant. Frappe-le, puis cours !",
    "Trois runes, un seul ordre. La fresque au-dessus s’en souvient.",
    "Le mur, à gauche, sonne creux…",
    "Reliquaire des veilleurs. Ce qui est caché récompense les curieux.",
    "Trois braseros doivent brûler ensemble pour ouvrir la cage. Leur feu ne dure pas.",
    "Le marbre royal est trop lisse pour s’y agripper. Seuls ceux qui volent atteignent le trône.",
];

pub struct Built {
    pub g: Vec<Vec<u8>>,
    pub objs: Vec<(Ob, i32, i32)>,
    pub spawns: Vec<(u8, i32, i32)>,
}

struct B {
    w: usize,
    h: usize,
    g: Vec<Vec<u8>>,
    o: Vec<(Ob, i32, i32)>,
    s: Vec<(u8, i32, i32)>,
}
impl B {
    fn new(w: usize, h: usize) -> B {
        let mut g = vec![vec![b'.'; w]; h];
        for y in 0..h {
            for x in 0..w {
                if y == 0 || y == h - 1 || x == 0 || x == w - 1 {
                    g[y][x] = b'#';
                }
            }
        }
        B { w, h, g, o: vec![], s: vec![] }
    }
    fn r(&mut self, x: usize, y: usize, w: usize, h: usize, c: u8) -> &mut Self {
        for j in y..y + h {
            for i in x..x + w {
                if i < self.w && j < self.h {
                    self.g[j][i] = c;
                }
            }
        }
        self
    }
    fn ob(&mut self, o: Ob, x: i32, y: i32) -> &mut Self {
        self.o.push((o, x, y));
        self
    }
    fn en(&mut self, k: u8, x: i32, y: i32) -> &mut Self {
        self.s.push((k, x, y));
        self
    }
    fn done(self) -> Built {
        Built { g: self.g, objs: self.o, spawns: self.s }
    }
}

pub fn build(i: usize) -> Built {
    let d = &DEFS[i];
    let mut b = B::new(d.w, d.h);
    match i {
        HUB => {
            b.r(1, 0, 3, 1, b'.').r(4, 1, 1, 12, b'#').r(39, 11, 1, 5, b'.');
            // enclos de l'ossuaire : voile à gauche, trou dans le sol
            b.r(27, 12, 8, 1, b'#').r(27, 13, 1, 3, b'W').r(34, 13, 1, 3, b'#').r(30, 16, 2, 1, b'.');
            b.r(10, 12, 5, 1, b'=').r(16, 9, 6, 1, b'=');
            b.ob(Ob::Camp, 12, 16).ob(Ob::Plaque(0), 6, 16).ob(Ob::Plaque(1), 23, 16);
            b.ob(Ob::Torch, 8, 12).ob(Ob::Torch, 19, 12).ob(Ob::Torch, 37, 12);
        }
        REMPARTS => {
            b.r(0, 11, 1, 5, b'.').r(59, 11, 1, 5, b'.');
            b.r(12, 14, 2, 2, b'#').r(22, 15, 4, 1, b'^').r(44, 15, 3, 1, b'^');
            b.r(28, 13, 4, 1, b'=').r(32, 10, 4, 1, b'=').r(36, 7, 6, 1, b'=');
            b.r(28, 2, 5, 1, b'=');
            b.r(49, 7, 3, 1, b'#');
            b.r(52, 1, 1, 10, b'#').r(52, 11, 1, 5, b'G');
            b.ob(Ob::Switch, 40, 7).ob(Ob::Chest(0), 30, 2).ob(Ob::Shard(0), 50, 7).ob(Ob::Plaque(2), 4, 16);
            b.ob(Ob::Torch, 7, 12).ob(Ob::Torch, 20, 12).ob(Ob::Torch, 48, 12).ob(Ob::Torch, 56, 12);
            b.en(b'h', 9, 16).en(b'c', 18, 16).en(b'm', 26, 6).en(b's', 34, 10).en(b'c', 56, 16);
        }
        TOUR => {
            b.r(0, 11, 1, 5, b'.');
            b.r(6, 12, 4, 1, b'=').r(22, 12, 4, 1, b'=');
            b.ob(Ob::Altar(0), 27, 16).ob(Ob::Torch, 3, 12).ob(Ob::Torch, 16, 8).ob(Ob::Torch, 29, 12);
        }
        OSSUAIRE => {
            b.r(30, 0, 2, 1, b'.').r(29, 1, 1, 12, b'#').r(32, 1, 1, 12, b'#');
            b.r(0, 13, 1, 3, b'C');
            b.r(59, 11, 1, 5, b'.').r(55, 1, 1, 10, b'#').r(55, 11, 1, 5, b'G');
            b.r(8, 12, 4, 1, b'=').r(14, 9, 4, 1, b'=').r(19, 12, 3, 1, b'=');
            b.r(42, 12, 5, 1, b'=').r(47, 15, 2, 1, b'^');
            b.ob(Ob::Camp, 24, 16).ob(Ob::Rune(0), 38, 16).ob(Ob::Rune(1), 44, 12).ob(Ob::Rune(2), 51, 16);
            b.ob(Ob::Mural, 44, 5).ob(Ob::Plaque(3), 35, 16).ob(Ob::Plaque(4), 3, 16);
            b.ob(Ob::Torch, 6, 11).ob(Ob::Torch, 26, 11).ob(Ob::Torch, 40, 9).ob(Ob::Torch, 57, 11);
            b.en(b'c', 12, 16).en(b'h', 19, 16).en(b's', 34, 16).en(b'm', 49, 6);
        }
        TOMBEAU => {
            b.r(0, 11, 1, 5, b'.');
            b.r(7, 11, 5, 1, b'=').r(22, 11, 5, 1, b'=');
            b.ob(Ob::Altar(1), 27, 16).ob(Ob::Torch, 3, 12).ob(Ob::Torch, 30, 12);
        }
        RELIQ => {
            b.r(9, 13, 1, 3, b'.');
            b.ob(Ob::Shard(1), 2, 16).ob(Ob::Chest(1), 5, 16).ob(Ob::Plaque(5), 7, 16).ob(Ob::Torch, 4, 10);
        }
        CLOCHER => {
            b.r(1, 33, 3, 1, b'.').r(19, 2, 1, 4, b'.');
            b.r(12, 30, 5, 1, b'=').r(6, 27, 5, 1, b'=').r(1, 24, 5, 1, b'#').r(6, 21, 5, 1, b'=');
            b.r(12, 18, 7, 1, b'#').r(6, 15, 5, 1, b'=').r(13, 12, 5, 1, b'=').r(13, 9, 5, 1, b'=').r(13, 6, 6, 1, b'=');
            // cage de la Cape du vent
            b.r(7, 1, 6, 1, b'#').r(7, 6, 6, 1, b'#').r(7, 2, 1, 4, b'#').r(12, 2, 1, 4, b'G');
            b.ob(Ob::Camp, 8, 33).ob(Ob::Plaque(6), 12, 33).ob(Ob::Brazier, 16, 33).ob(Ob::Brazier, 3, 24).ob(Ob::Brazier, 16, 18);
            b.ob(Ob::Altar(2), 10, 6);
            b.en(b'm', 9, 19).en(b'm', 4, 10);
        }
        GALERIE => {
            b.r(0, 2, 1, 4, b'.').r(1, 6, 6, 1, b'#');
            b.r(9, 15, 31, 1, b'^');
            for (x, top) in [(12, 12), (18, 11), (24, 12), (30, 11), (36, 12)] {
                b.r(x, top, 2, 16 - top, b'#');
            }
            b.r(43, 13, 4, 1, b'=').r(39, 11, 3, 1, b'=');
            b.r(43, 6, 6, 1, b'L').r(49, 6, 1, 10, b'L').r(49, 2, 1, 4, b'.');
            b.ob(Ob::Camp, 3, 6).ob(Ob::Plaque(7), 46, 16);
            b.ob(Ob::Torch, 9, 4).ob(Ob::Torch, 21, 4).ob(Ob::Torch, 33, 4).ob(Ob::Torch, 45, 9);
            b.en(b'm', 16, 7).en(b'm', 28, 6).en(b's', 30, 11).en(b'H', 45, 16);
        }
        _ => {
            b.r(0, 2, 1, 4, b'.').r(1, 6, 5, 1, b'#');
            b.r(9, 12, 5, 1, b'=').r(23, 12, 5, 1, b'=');
            b.ob(Ob::Throne, 31, 16).ob(Ob::Torch, 8, 8).ob(Ob::Torch, 18, 6).ob(Ob::Torch, 28, 8);
        }
    }
    b.done()
}

/// salle qui contient la tuile globale (gx, gy)
pub fn room_at(gx: i32, gy: i32) -> Option<usize> {
    DEFS.iter().position(|d| gx >= d.ox && gx < d.ox + d.w as i32 && gy >= d.oy && gy < d.oy + d.h as i32)
}
