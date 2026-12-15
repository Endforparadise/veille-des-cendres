// Entrées (clavier + tactile multipoint), interface (masques, Ferveur, carte, titres) et menus dessinés dans le jeu.
use super::*;
use draw::gift_icon;

pub enum It {
    Txt { x: f32, y: f32, s: f32, c: Color, serif: bool, t: String, al: f32 },
    Panel { r: Rect, bg: Color, line: Color },
    Dot { x: f32, y: f32, r: f32, c: Color },
    Puppet { x: f32, y: f32, c: usize, k: f32, a: f32 },
}

const ACC: u32 = 0xffb060;

/// carte de choix : titre, description, pied, couleur, action, active, classe à montrer
struct Card { name: String, desc: String, foot: String, col: u32, act: Act, on: bool, cls: Option<usize> }

impl Game {
    // ---------- texte ----------
    pub fn tw(&self, t: &str, s: f32, serif: bool) -> f32 {
        let f = if serif { &self.serif } else { &self.sans };
        let px = (s * self.ui_s).round().max(6.0) as u16;
        measure_text(t, Some(f), px, 1.0).width / self.ui_s
    }
    pub fn txt(&self, t: &str, x: f32, y: f32, s: f32, c: Color, serif: bool, al: f32, scale: f32) {
        let f = if serif { &self.serif } else { &self.sans };
        let px = (s * self.ui_s).round().max(6.0) as u16;
        let w = measure_text(t, Some(f), px, scale).width;
        draw_text_ex(t, x * self.ui_s - w * al, y * self.ui_s, TextParams { font: Some(f), font_size: px, font_scale: scale, color: c, ..Default::default() });
    }
    fn wrap(&self, t: &str, s: f32, max: f32) -> Vec<String> {
        let mut out = vec![];
        let mut cur = String::new();
        for w in t.split(' ') {
            let trial = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
            if self.tw(&trial, s, false) > max && !cur.is_empty() {
                out.push(cur);
                cur = w.to_string();
            } else {
                cur = trial;
            }
        }
        if !cur.is_empty() { out.push(cur); }
        out
    }

    // ---------- commandes tactiles ----------
    /// esquive, frapper, sauter, spécial
    fn btn_pos(&self) -> [(Vec2, f32); 4] {
        let (w, h) = (self.sw, VH);
        [(vec2(w - 190.0, h - 178.0), 32.0), (vec2(w - 90.0, h - 105.0), 46.0), (vec2(w - 198.0, h - 70.0), 38.0), (vec2(w - 86.0, h - 222.0), 32.0)]
    }
    fn stick_home(&self) -> Vec2 { vec2(125.0, VH - 115.0) }
    /// pause, et salle suivante en mode dieu
    fn top_btns(&self) -> [Vec2; 2] { [vec2(self.sw - 32.0, 126.0), vec2(self.sw - 74.0, 126.0)] }
    /// clic ou tap sur pause / téléport ; vrai si consommé
    fn top_tap(&mut self, p: Vec2) -> bool {
        let [pa, tp] = self.top_btns();
        if p.distance(pa) < 22.0 { self.open(Menu::Title); return true; }
        if self.god && p.distance(tp) < 22.0 { self.debug_next(); return true; }
        false
    }

    pub fn input(&mut self) {
        let kd = |ks: &[KeyCode]| ks.iter().any(|k| is_key_down(*k));
        let mut k = Keys {
            left: kd(&[KeyCode::Left, KeyCode::A, KeyCode::Q]),
            right: kd(&[KeyCode::Right, KeyCode::D]),
            up: kd(&[KeyCode::Up, KeyCode::W, KeyCode::Z]),
            down: kd(&[KeyCode::Down, KeyCode::S]),
            jump: kd(&[KeyCode::Space]),
            atk: kd(&[KeyCode::J, KeyCode::X]),
            dash: kd(&[KeyCode::K, KeyCode::C, KeyCode::LeftShift, KeyCode::RightShift]),
            spec: kd(&[KeyCode::L, KeyCode::V, KeyCode::E]),
        };
        let in_menu = self.menu != Menu::None;
        let s = self.ui_s;
        let mut tap: Option<Vec2> = None;
        for t in touches() {
            self.touch = true;
            let p = t.position / screen_dpi_scale() / s; // touches() est en pixels physiques
            match t.phase {
                TouchPhase::Started => {
                    if in_menu { tap = Some(p); continue; }
                    if self.top_tap(p) { continue; }
                    let bp = self.btn_pos();
                    let mut hit = false;
                    for (i, (c, r)) in bp.iter().enumerate() {
                        if p.distance(*c) < r * 1.3 && self.btn_id[i].is_none() { self.btn_id[i] = Some(t.id); hit = true; js::vib(8); break; }
                    }
                    if !hit && p.x < self.sw * 0.5 && self.stick_id.is_none() {
                        self.stick_id = Some(t.id);
                        self.stick_o = vec2(p.x.clamp(80.0, self.sw * 0.4), p.y.clamp(150.0, VH - 80.0));
                        self.stick = Some(Vec2::ZERO);
                    }
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if self.stick_id == Some(t.id) {
                        let mut v = (p - self.stick_o) / 62.0;
                        if v.length() > 1.0 { v = v.normalize(); }
                        self.stick = Some(v);
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if self.stick_id == Some(t.id) { self.stick_id = None; self.stick = None; }
                    for b in self.btn_id.iter_mut() { if *b == Some(t.id) { *b = None; } }
                }
            }
        }
        if in_menu {
            self.stick_id = None;
            self.stick = None;
            self.btn_id = [None; 4];
        }
        if let Some(v) = self.stick {
            k.left |= v.x < -0.28;
            k.right |= v.x > 0.28;
            k.up |= v.y < -0.6;
            k.down |= v.y > 0.6;
        }
        k.dash |= self.btn_id[0].is_some();
        k.atk |= self.btn_id[1].is_some();
        k.jump |= self.btn_id[2].is_some();
        k.spec |= self.btn_id[3].is_some();
        let prev = self.keys;
        self.keys = k;
        let pr = &mut self.press;
        pr.left |= k.left && !prev.left;
        pr.right |= k.right && !prev.right;
        pr.up |= k.up && !prev.up;
        pr.down |= k.down && !prev.down;
        pr.jump |= k.jump && !prev.jump;
        pr.atk |= k.atk && !prev.atk;
        pr.dash |= k.dash && !prev.dash;
        pr.spec |= k.spec && !prev.spec;
        if is_key_pressed(KeyCode::M) { self.sound = !self.sound; self.save(); }
        if !in_menu && !self.touch && is_mouse_button_pressed(MouseButton::Left) {
            let mp = vec2(mouse_position().0, mouse_position().1) / self.ui_s;
            self.top_tap(mp);
        }
        if !in_menu && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P)) { self.open(Menu::Title); }
        if self.god && !in_menu && is_key_pressed(KeyCode::N) { self.debug_next(); }
        if option_env!("VEILLE_DEBUG").is_some() && !in_menu {
            if is_key_pressed(KeyCode::N) { self.debug_next(); }
            if is_key_pressed(KeyCode::G) { self.meta.flags |= F_DASH | F_GRIP | F_WINGS; self.say("Debug : capacités accordées."); }
            if is_key_pressed(KeyCode::H) { self.meta.lueur += 100; self.p.fer = 99.0; }
        }
        if in_menu { self.menu_input(tap); }
    }

    /// debug : salle suivante, sur une case libre posée sur le sol
    fn debug_next(&mut self) {
        let j = (self.ri + 1) % NR;
        let rm = &self.rooms[j];
        let mut spot = None;
        if let Some(o) = rm.objs.iter().find(|o| o.0 == Ob::Camp) {
            spot = Some((o.1 as f32 * T + 40.0, o.2 as f32 * T - 28.0));
        }
        if spot.is_none() {
            'f: for y in (2..rm.h - 1).rev() {
                for x in 2..rm.w - 2 {
                    if rm.g[y][x] == b'.' && rm.g[y - 1][x] == b'.' && rm.g[y + 1][x] == b'#' {
                        spot = Some((x as f32 * T + 7.0, y as f32 * T + 3.0));
                        break 'f;
                    }
                }
            }
        }
        let (x, y) = spot.unwrap_or((64.0, 64.0));
        self.p.b.x = x;
        self.p.b.y = y;
        self.p.b.vx = 0.0;
        self.p.b.vy = 0.0;
        self.enter(j);
    }

    /// code secret : 5 taps rapides dans le vide sur l'écran titre débloquent le mode dieu
    fn secret_tap(&mut self) {
        if self.menu != Menu::Title || self.god_ok { return; }
        let now = get_time() as f32;
        self.secret = if now - self.secret.1 < 0.8 { (self.secret.0 + 1, now) } else { (1, now) };
        if self.secret.0 >= 5 {
            self.god_ok = true;
            self.sfx(Sx::Pick);
            self.save();
        }
    }

    fn act(&mut self, a: Act) {
        match a {
            Act::Continue => {
                self.menu = Menu::None;
                self.fade = 0.6;
                self.title = (2.6, DEFS[self.ri].name.to_string());
            }
            Act::NewGame => {
                if self.has(F_START) { self.open(Menu::Confirm) } else { self.new_game() }
            }
            Act::Wipe => self.new_game(),
            Act::Sound => { self.sound = !self.sound; self.save(); }
            Act::God => {
                self.god = !self.god;
                if self.god {
                    self.meta.flags |= F_DASH | F_GRIP | F_WINGS;
                    self.meta.lueur = self.meta.lueur.max(999);
                    self.p.hp = self.max_hp();
                }
                self.sfx(Sx::Pick);
                self.save();
            }
            Act::Class(c) => {
                let first = matches!(self.menu, Menu::Classes(true));
                self.sfx(Sx::Pick);
                self.pick_class(c, first);
            }
            Act::ToClasses => self.open(Menu::Classes(false)),
            Act::ToShop => self.open(Menu::Shop),
            Act::Up(i) => {
                let lv = if i == 0 { self.meta.up_hp } else { self.meta.up_dmg } as usize;
                let costs: &[i32] = if i == 0 { &UP_HP } else { &UP_DMG };
                if lv < costs.len() && self.meta.lueur >= costs[lv] {
                    self.meta.lueur -= costs[lv];
                    if i == 0 { self.meta.up_hp += 1 } else { self.meta.up_dmg += 1 }
                    self.p.hp = self.max_hp();
                    self.sfx(Sx::Pick);
                    self.lu_p = 0.3;
                    self.save();
                } else {
                    self.sfx(Sx::Wrong);
                }
            }
            Act::Close => {
                self.menu = Menu::None;
                self.sel = 0;
            }
            Act::Back => {
                let m = if self.menu == Menu::Confirm { Menu::Title } else { Menu::Camp };
                self.open(m);
            }
            Act::Respawn => {
                self.menu = Menu::None;
                self.respawn();
            }
        }
    }

    fn menu_input(&mut self, tap: Option<Vec2>) {
        let (_, bs) = self.menu_view();
        let mp = vec2(mouse_position().0, mouse_position().1) / self.ui_s;
        let hover = bs.iter().position(|(r, _, on)| *on && r.contains(mp));
        if let Some(h) = hover { if mouse_delta_position() != Vec2::ZERO { self.sel = h; } }
        if let Some(p) = tap {
            if let Some(h) = bs.iter().position(|(r, _, on)| *on && r.contains(p)) { self.sel = h; let a = bs[h].1; self.act(a); return; }
            self.secret_tap();
            return;
        }
        if !self.touch && is_mouse_button_pressed(MouseButton::Left) && hover.is_none() { self.secret_tap(); }
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(h) = hover { let a = bs[h].1; self.act(a); return; }
        }
        let choices: Vec<usize> = bs.iter().enumerate().filter(|(_, b)| matches!(b.1, Act::Class(_) | Act::Up(_))).map(|(i, _)| i).collect();
        for (n, kc) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5].iter().enumerate() {
            if is_key_pressed(*kc) {
                if let Some(&i) = choices.get(n) { if bs[i].2 { let a = bs[i].1; self.act(a); return; } }
            }
        }
        let n = bs.len();
        if n == 0 { return; }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::S) {
            for d in 1..=n { let i = (self.sel + d) % n; if bs[i].2 { self.sel = i; break; } }
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Z) {
            for d in 1..=n { let i = (self.sel + n - d) % n; if bs[i].2 { self.sel = i; break; } }
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::J) {
            let i = self.sel.min(n - 1);
            if bs[i].2 { let a = bs[i].1; self.act(a); }
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            if let Some(b) = bs.iter().find(|b| matches!(b.1, Act::Close | Act::Back)) { let a = b.1; self.act(a); }
        }
    }

    /// contenu du menu courant : éléments à dessiner + boutons (zone, action, actif)
    pub fn menu_view(&self) -> (Vec<It>, Vec<(Rect, Act, bool)>) {
        let mut items = vec![];
        let mut bs: Vec<(Rect, Act, bool)> = vec![];
        let ink = hx(0xe7e3da);
        let dim = ha(0xe7e3da, 0.72);
        let soft = hx(0xb9b2c8);
        let (title, paras, cards, btns): (String, Vec<(String, Color)>, Vec<Card>, Vec<(String, Act, bool)>) = match &self.menu {
            Menu::None => return (items, bs),
            Menu::Title => {
                let ctl = if self.touch {
                    "Joystick à gauche pour bouger et viser. Boutons : frapper, sauter, esquive, spécial. Joystick vers le haut pour interagir."
                } else {
                    "Flèches/WASD/ZQSD : bouger · Espace : sauter · J/X : frapper · K/Maj : esquive · L/V/E : spécial · Haut : interagir · M : son"
                };
                let mut b = vec![];
                if self.has(F_START) { b.push(("Continuer".to_string(), Act::Continue, true)); }
                b.push(("Nouvelle partie".to_string(), Act::NewGame, true));
                b.push((format!("Son : {}", if self.sound { "activé" } else { "coupé" }), Act::Sound, true));
                if self.god_ok { b.push((format!("Mode dieu : {}", if self.god { "activé" } else { "coupé" }), Act::God, true)); }
                let lead = if self.has(F_START) {
                    let n = (self.meta.flags & (F_B1 | F_B2 | F_B3)).count_ones();
                    format!("{} · {} boss vaincu{} sur 3 · {} Lueur.", CLASSES[self.meta.cls].name, n, if n > 1 { "s" } else { "" }, self.meta.lueur)
                } else {
                    "Le royaume d’Aubecendre s’est éteint. Choisis ta voie, rallume les feux de camp et trouve les dons qui ouvriront les chemins scellés.".to_string()
                };
                ("Veille des Cendres".into(), vec![(lead, ink), (ctl.into(), dim)], vec![], b)
            }
            Menu::Confirm => (
                "Recommencer ?".into(),
                vec![("Ta progression (dons, boss, fragments, Lueur et améliorations) sera effacée.".into(), ink)],
                vec![],
                vec![("Effacer et recommencer".into(), Act::Wipe, true), ("Retour".into(), Act::Back, true)],
            ),
            Menu::Classes(first) => {
                let cs = (0..5)
                    .map(|i| {
                        let c = &CLASSES[i];
                        let cur = !*first && i == self.meta.cls;
                        Card {
                            name: c.name.to_string(),
                            desc: c.desc.to_string(),
                            foot: if cur { format!("{} Masques · actuelle", c.hp) } else { format!("{} Masques", c.hp) },
                            col: c.col,
                            act: Act::Class(i),
                            on: true,
                            cls: Some(i),
                        }
                    })
                    .collect();
                let sel = if self.sel < 5 { self.sel } else { self.meta.cls };
                let c = &CLASSES[sel];
                let p = vec![
                    (if *first { "Choisis ta voie. Tu pourras en changer à chaque feu de camp.".to_string() } else { "Le feu te laisse changer de voie. Tes dons et ta progression restent.".to_string() }, ink),
                    (format!("Spécial de {} : {}. {}", c.name, c.spec, c.sdesc), hx(c.col)),
                ];
                let b = if *first { vec![] } else { vec![("Retour".to_string(), Act::Back, true)] };
                ("Les cinq voies".into(), p, cs, b)
            }
            Menu::Camp => (
                "Feu de camp".into(),
                vec![
                    ("Tes Masques sont restaurés et ce feu devient ton point de retour. Les ennemis de la région se relèvent.".into(), ink),
                    (format!("Lueur : {}", self.meta.lueur), hx(ACC)),
                ],
                vec![],
                vec![("Reprendre".into(), Act::Close, true), ("Changer de voie".into(), Act::ToClasses, true), ("Améliorer".into(), Act::ToShop, true)],
            ),
            Menu::Shop => {
                let mut cs = vec![];
                for i in 0..2 {
                    let (n, d, lv, costs): (&str, &str, i32, &[i32]) = if i == 0 { ("Masque supplémentaire", "+1 Masque, quelle que soit ta voie.", self.meta.up_hp, &UP_HP) } else { ("Arme affûtée", "+1 dégât à toutes tes attaques.", self.meta.up_dmg, &UP_DMG) };
                    let max = lv as usize >= costs.len();
                    let foot = if max { "Niveau maximum".to_string() } else { format!("Niv. {}/{} · {} Lueur", lv, costs.len(), costs[lv as usize]) };
                    let on = !max && self.meta.lueur >= costs[lv as usize];
                    cs.push(Card { name: n.into(), desc: d.into(), foot, col: ACC, act: Act::Up(i), on, cls: None });
                }
                (
                    "Forge du veilleur".into(),
                    vec![(format!("Dépose ta Lueur pour te renforcer. Tu as {} Lueur.", self.meta.lueur), ink)],
                    cs,
                    vec![("Retour".into(), Act::Back, true)],
                )
            }
            Menu::Gift(n) => {
                let (name, desc, col) = GIFTS[*n as usize];
                (format!("Don : {}", name), vec![(desc.into(), hx(col)), ("Des passages autrefois hors d’atteinte t’attendent. Pense à revenir en arrière.".into(), soft)], vec![], vec![("Continuer".into(), Act::Close, true)])
            }
            Menu::Death(lost) => {
                let l = if *lost > 0 { format!("Ton ombre garde {} Lueur là où tu es tombé. Frappe-la pour la récupérer.", lost) } else { "Tu n’avais pas de Lueur à perdre.".into() };
                (
                    "Ta flamme vacille".into(),
                    vec![(l, ink), (format!("Tu te relèves au feu de camp : {}.", DEFS[self.meta.camp].name), soft)],
                    vec![],
                    vec![("Se relever".into(), Act::Respawn, true)],
                )
            }
            Menu::Victory => (
                "Le Roi Cendré s’effondre".into(),
                vec![("La couronne s’éteint et la lumière revient sur Aubecendre. Merci d’avoir joué ! Tu peux continuer à explorer, essayer les autres voies ou dépenser ta Lueur.".into(), ink)],
                vec![],
                vec![("Continuer".into(), Act::Close, true)],
            ),
        };
        let is_cls = cards.iter().any(|c| c.cls.is_some());
        let cw = (self.sw - 24.0).min(if is_cls { 900.0 } else if cards.len() >= 2 { 640.0 } else { 600.0 });
        let x0 = (self.sw - cw) / 2.0;
        let pad = if is_cls { 16.0 } else { 24.0 };
        let inner = cw - pad * 2.0;
        let mut y = 0.0;
        let mut lay: Vec<It> = vec![];
        y += 36.0;
        lay.push(It::Txt { x: self.sw / 2.0, y, s: 30.0, c: ink, serif: true, t: title, al: 0.5 });
        y += 10.0;
        lay.push(It::Panel { r: Rect::new(self.sw / 2.0 - 40.0, y, 80.0, 1.5), bg: ha(ACC, 0.7), line: ha(ACC, 0.0) });
        y += 4.0;
        for (p, c) in &paras {
            for l in self.wrap(p, 15.0, inner) {
                y += 21.0;
                lay.push(It::Txt { x: self.sw / 2.0, y, s: 15.0, c: *c, serif: false, t: l, al: 0.5 });
            }
            y += 6.0;
        }
        if !cards.is_empty() {
            y += 10.0;
            let n = cards.len() as f32;
            let row = self.sw >= 520.0;
            let gap = 8.0;
            let w = if row { (inner - gap * (n - 1.0)) / n } else { inner };
            let ds = if is_cls { 12.5 } else { 13.5 };
            let wrapped: Vec<Vec<String>> = cards.iter().map(|c| self.wrap(&c.desc, ds, w - 20.0)).collect();
            let top_h = if is_cls && row { 104.0 } else { 0.0 };
            let mut hmax: f32 = 0.0;
            for wl in &wrapped { hmax = hmax.max(top_h + 50.0 + wl.len() as f32 * (ds + 4.5) + if is_cls { 40.0 } else { 22.0 }); }
            if !row { hmax = if is_cls { 58.0 } else { hmax.min(110.0) }; }
            for (i, c) in cards.iter().enumerate() {
                let (cx, cy) = if row { (x0 + pad + i as f32 * (w + gap), y) } else { (x0 + pad, y + i as f32 * (hmax + gap)) };
                let r = Rect::new(cx, cy, w, hmax);
                let sel = bs.len() == self.sel;
                lay.push(It::Panel { r, bg: if !c.on { ha(0x1b1a27, 0.5) } else if sel { ha(0x2c2533, 1.0) } else { hx(0x1a1720) }, line: if sel && c.on { hx(c.col) } else { ha(0xe7e3da, 0.16) } });
                let a = if c.on { 1.0 } else { 0.45 };
                if let (Some(k), true) = (c.cls, row) {
                    lay.push(It::Dot { x: cx + w / 2.0, y: cy + 80.0, r: 26.0, c: ha(c.col, if sel { 0.16 } else { 0.07 }) });
                    lay.push(It::Puppet { x: cx + w / 2.0, y: cy + 98.0, c: k, k: 1.45, a });
                    lay.push(It::Txt { x: cx + w / 2.0, y: cy + top_h + 22.0, s: 16.0, c: ha(c.col, a), serif: true, t: c.name.clone(), al: 0.5 });
                    for (j, l) in wrapped[i].iter().enumerate() {
                        lay.push(It::Txt { x: cx + w / 2.0, y: cy + top_h + 44.0 + j as f32 * (ds + 4.5), s: ds, c: ha(0xb9b2c8, a), serif: false, t: l.clone(), al: 0.5 });
                    }
                    lay.push(It::Txt { x: cx + w / 2.0, y: cy + hmax - 28.0, s: 12.0, c: ha(0xe7e3da, a * 0.7), serif: false, t: c.foot.clone(), al: 0.5 });
                    lay.push(It::Txt { x: cx + w / 2.0, y: cy + hmax - 10.0, s: 12.5, c: ha(c.col, a * 0.9), serif: false, t: CLASSES[k].spec.to_string(), al: 0.5 });
                } else if c.cls.is_some() {
                    lay.push(It::Dot { x: cx + 18.0, y: cy + 22.0, r: 6.0, c: ha(c.col, a) });
                    lay.push(It::Txt { x: cx + 32.0, y: cy + 27.0, s: 16.0, c: ha(c.col, a), serif: true, t: c.name.clone(), al: 0.0 });
                    lay.push(It::Txt { x: cx + 12.0, y: cy + 48.0, s: 12.0, c: ha(0xb9b2c8, a), serif: false, t: c.foot.clone(), al: 0.0 });
                } else {
                    lay.push(It::Dot { x: cx + 18.0, y: cy + 24.0, r: 5.0, c: ha(c.col, a) });
                    lay.push(It::Txt { x: cx + 30.0, y: cy + 30.0, s: 16.0, c: ha(0xe7e3da, a), serif: false, t: c.name.clone(), al: 0.0 });
                    for (j, l) in wrapped[i].iter().enumerate() {
                        lay.push(It::Txt { x: cx + 12.0, y: cy + 54.0 + j as f32 * 18.0, s: ds, c: ha(0xb9b2c8, a), serif: false, t: l.clone(), al: 0.0 });
                    }
                    lay.push(It::Txt { x: cx + 12.0, y: cy + hmax - 10.0, s: 12.5, c: ha(c.col, a * 0.85), serif: false, t: c.foot.clone(), al: 0.0 });
                }
                bs.push((r, c.act, c.on));
            }
            y += if row { hmax } else { n * (hmax + gap) - gap };
        }
        if !btns.is_empty() {
            y += 18.0;
            let ws: Vec<f32> = btns.iter().map(|b| self.tw(&b.0, 16.0, false) + 40.0).collect();
            let tot: f32 = ws.iter().sum::<f32>() + 10.0 * (ws.len() as f32 - 1.0);
            let stack = tot > inner;
            let mut bx = self.sw / 2.0 - tot / 2.0;
            for (i, b) in btns.iter().enumerate() {
                let r = if stack { Rect::new(self.sw / 2.0 - inner.min(300.0) / 2.0, y + i as f32 * 52.0, inner.min(300.0), 44.0) } else { Rect::new(bx, y, ws[i], 44.0) };
                let sel = bs.len() == self.sel;
                let pri = i == 0;
                lay.push(It::Panel { r, bg: if pri { if sel { hx(0xffc890) } else { hx(ACC) } } else if sel { hx(0x2c2533) } else { hx(0x1a1720) }, line: if sel { WHITE } else { ha(0xe7e3da, 0.25) } });
                lay.push(It::Txt { x: r.x + r.w / 2.0, y: r.y + 28.0, s: 16.0, c: if pri { hx(0x140c08) } else { ink }, serif: false, t: b.0.clone(), al: 0.5 });
                bs.push((r, b.1, b.2));
                bx += ws[i] + 10.0;
            }
            y += if stack { btns.len() as f32 * 52.0 - 8.0 } else { 44.0 };
        }
        y += 22.0;
        let top = ((VH - y) / 2.0).max(6.0);
        items.push(It::Panel { r: Rect::new(x0, top, cw, y), bg: Color::new(0.055, 0.045, 0.06, 0.95), line: ha(ACC, 0.35) });
        for it in lay {
            items.push(match it {
                It::Txt { x, y, s, c, serif, t, al } => It::Txt { x, y: y + top, s, c, serif, t, al },
                It::Panel { r, bg, line } => It::Panel { r: Rect::new(r.x, r.y + top, r.w, r.h), bg, line },
                It::Dot { x, y, r, c } => It::Dot { x, y: y + top, r, c },
                It::Puppet { x, y, c, k, a } => It::Puppet { x, y: y + top, c, k, a },
            });
        }
        for b in bs.iter_mut() { b.0.y += top; }
        (items, bs)
    }

    fn minimap(&self, g: &G) {
        let s = 1.25;
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for d in DEFS.iter() {
            x0 = x0.min(d.ox); y0 = y0.min(d.oy);
            x1 = x1.max(d.ox + d.w as i32); y1 = y1.max(d.oy + d.h as i32);
        }
        let (mw, mh) = ((x1 - x0) as f32 * s, (y1 - y0) as f32 * s);
        let (bx, by) = (self.sw - 14.0 - mw, 12.0);
        g.rect(bx - 4.0, by - 4.0, mw + 8.0, mh + 8.0, ha(0x0a0910, 0.55));
        let px = |gx: f32| bx + (gx - x0 as f32) * s;
        let py = |gy: f32| by + (gy - y0 as f32) * s;
        for (i, d) in DEFS.iter().enumerate() {
            if self.meta.seen & (1 << i) == 0 { continue; }
            let cur = i == self.ri;
            let (rx, ry, rw, rh) = (px(d.ox as f32), py(d.oy as f32), d.w as f32 * s, d.h as f32 * s);
            g.rect(rx, ry, rw, rh, if cur { ha(ACC, 0.28) } else { ha(0xebe6da, 0.1) });
            g.stroke(&Path::new().m(rx + 0.5, ry + 0.5).l(rx + rw - 0.5, ry + 0.5).l(rx + rw - 0.5, ry + rh - 0.5).l(rx + 0.5, ry + rh - 0.5).l(rx + 0.5, ry + 0.5), 1.0, if cur { hx(ACC) } else { ha(0xebe6da, 0.35) });
            for o in &self.rooms[i].objs {
                if o.0 == Ob::Camp {
                    let c = if self.meta.camp == i { hx(0xffd27a) } else { ha(0xffb060, 0.7) };
                    g.rect(px(d.ox as f32 + o.1 as f32) - 2.0, py(d.oy as f32 + o.2 as f32) - 4.0, 4.0, 4.0, c);
                }
            }
        }
        if let Some((r, x, y, _)) = self.meta.shade {
            let d = &DEFS[r];
            g.circ(px(d.ox as f32 + x / T), py(d.oy as f32 + y / T), 3.0, hx(0x6a4a9a));
        }
        let d = &DEFS[self.ri];
        let (ux, uy) = (px(d.ox as f32 + self.p.b.cx() / T), py(d.oy as f32 + self.p.b.cy() / T));
        g.circ(ux, uy, 3.0 + (self.time * 5.0).sin().abs(), hx(CLASSES[self.p.cls].col));
    }

    pub fn hud(&self, cam: Vec2) {
        let s = self.ui_s;
        let mut g = G::new();
        g.scl(s, s);
        let sw = self.sw;
        let t = self.time;
        let col = CLASSES[self.p.cls].col;
        let show = self.menu == Menu::None || matches!(self.menu, Menu::Gift(_) | Menu::Death(_));
        // invite d'interaction
        if self.playing() {
            if let Some(i) = self.near_obj() {
                let (o, x, y) = self.rooms[self.ri].objs[i];
                let l = match o { Ob::Camp => "Se reposer", Ob::Altar(_) => "Prendre le don", Ob::Shard(_) => "Ramasser", Ob::Chest(_) => "Ouvrir", _ => "Lire" };
                let lbl = format!("↑ {l}");
                let hgt = match o { Ob::Altar(_) => 96.0, Ob::Camp => 70.0, _ => 58.0 };
                let (ux, uy) = ((x as f32 * T + T / 2.0 - cam.x) * self.zm, (y as f32 * T - hgt - cam.y) * self.zm);
                let w = self.tw(&lbl, 15.0, false) + 34.0;
                g.rect(ux - w / 2.0, uy - 18.0, w, 26.0, ha(0x0a0910, 0.85));
                g.rect(ux - w / 2.0, uy + 7.0, w, 1.5, ha(ACC, 0.7));
                self.txt(&lbl, ux, uy, 15.0, hx(0xffd27a), false, 0.5, 1.0);
            }
        }
        if show && self.menu != Menu::Title {
            // masques
            let mh = self.max_hp();
            for k in 0..mh {
                let (x, y) = (22.0 + k as f32 * 24.0, 16.0);
                let full = k < self.p.hp;
                let p = Path::new().m(x, y).q(x + 9.0, y - 2.0, x + 18.0, y).l(x + 16.0, y + 14.0).q(x + 9.0, y + 22.0, x + 2.0, y + 14.0).l(x, y);
                g.fill(&p, if full { hx(0xebe6da) } else { ha(0xebe6da, 0.12) });
                if !full { g.stroke(&p, 1.5, ha(0xebe6da, 0.5)); }
                if full { g.rect(x + 5.0, y + 6.0, 2.0, 4.0, hx(0x3a2418)); g.rect(x + 11.0, y + 6.0, 2.0, 4.0, hx(0x3a2418)); }
            }
            if let Some((k, tt)) = self.m_break {
                let x = 22.0 + k as f32 * 24.0 + 9.0;
                let kk = 1.0 - tt / 0.5;
                g.alpha = 1.0 - kk;
                for i in 0..5 { let a = i as f32 * 1.26 + 0.3; g.rect(x + a.cos() * kk * 26.0 - 2.0, 24.0 + a.sin() * kk * 26.0 - 2.0, 4.0, 4.0, hx(0xebe6da)); }
                g.ring(x, 24.0, 6.0 + kk * 18.0, 2.0, hx(0xe0533d));
                g.alpha = 1.0;
            }
            // Ferveur : un segment = un spécial
            let (fx, fy, fw) = (22.0, 46.0, 118.8);
            let fer = self.p.fer.clamp(0.0, 99.0);
            g.rect(fx - 1.5, fy - 1.5, fw + 3.0, 9.0, ha(0x0a0910, 0.8));
            g.stroke(&Path::new().m(fx - 2.0, fy - 2.0).l(fx + fw + 2.0, fy - 2.0).l(fx + fw + 2.0, fy + 8.0).l(fx - 2.0, fy + 8.0).l(fx - 2.0, fy - 2.0), 1.0, ha(col, 0.45));
            g.rect(fx, fy, fw * fer / 99.0, 6.0, if fer >= SPEC_COST { hx(col) } else { ha(col, 0.5) });
            for k in 1..3 { g.rect(fx + fw * k as f32 / 3.0 - 0.75, fy - 1.5, 1.5, 9.0, hx(0x0a0910)); }
            if fer >= SPEC_COST { g.rect(fx, fy, fw * fer / 99.0, 1.5, ha(0xffffff, 0.4 + 0.3 * (t * 6.0).sin())); }
            // lueur
            let ls = 1.0 + self.lu_p * 1.6;
            g.save();
            g.tr(28.0, 70.0);
            g.scl(ls, ls);
            g.fill(&Path::new().m(0.0, -6.0).l(6.0, 0.0).l(0.0, 6.0).l(-6.0, 0.0), hx(ACC));
            g.restore();
            self.txt(&self.meta.lueur.to_string(), 42.0, 76.0, 17.0, if self.lu_p > 0.0 { hx(0xffd27a) } else { hx(0xe7e3da) }, false, 0.0, 1.0 + self.lu_p * 1.2);
            // dons
            let mut ix = 30.0;
            for (n, f) in [F_DASH, F_GRIP, F_WINGS].iter().enumerate() {
                if !self.has(*f) { continue; }
                let c = GIFTS[n].2;
                g.circ(ix, 98.0, 10.0, ha(0x0a0910, 0.7));
                g.ring(ix, 98.0, 10.0, 1.5, ha(c, 0.8));
                gift_icon(&g, n as u8, ix, 98.0, 0.6, hx(c));
                ix += 26.0;
            }
            self.minimap(&g);
        }
        if self.playing() {
            let [pa, tp] = self.top_btns();
            g.circ(pa.x, pa.y, 15.0, ha(0x0a0910, 0.6));
            g.ring(pa.x, pa.y, 15.0, 1.5, ha(0xebe6da, 0.4));
            g.rect(pa.x - 5.0, pa.y - 6.0, 3.5, 12.0, ha(0xebe6da, 0.8));
            g.rect(pa.x + 1.5, pa.y - 6.0, 3.5, 12.0, ha(0xebe6da, 0.8));
            if self.god {
                g.circ(tp.x, tp.y, 15.0, ha(0x0a0910, 0.6));
                g.ring(tp.x, tp.y, 15.0, 1.5, ha(0xffd27a, 0.7));
                for d in [-5.0, 2.0] { g.stroke(&Path::new().m(tp.x + d - 3.0, tp.y - 6.0).l(tp.x + d + 3.0, tp.y).l(tp.x + d - 3.0, tp.y + 6.0), 2.0, hx(0xffd27a)); }
                self.txt("MODE DIEU", tp.x - 22.0, tp.y + 5.0, 12.0, hx(0xffd27a), false, 1.0, 1.0);
            }
        }
        if self.title.0 > 0.0 {
            let a = (self.title.0.min(2.6 - self.title.0 + 0.3) * 1.5).clamp(0.0, 1.0);
            self.txt(&self.title.1, sw / 2.0, 92.0, 30.0, ha(0xe7e3da, a), true, 0.5, 1.0);
            g.rect(sw / 2.0 - 40.0, 104.0, 80.0, 1.5, ha(ACC, a));
        }
        if self.toast.0 > 0.0 && self.menu == Menu::None {
            let a = self.toast.0.clamp(0.0, 1.0);
            let lines = self.wrap(&self.toast.1, 16.0, (sw - 60.0).min(720.0));
            let w = lines.iter().map(|l| self.tw(l, 16.0, false)).fold(0.0, f32::max) + 32.0;
            g.rect(sw / 2.0 - w / 2.0, 124.0, w, 12.0 + 23.0 * lines.len() as f32, ha(0x0a0910, 0.85 * a));
            for (i, l) in lines.iter().enumerate() { self.txt(l, sw / 2.0, 146.0 + i as f32 * 23.0, 16.0, ha(0xe7e3da, a), false, 0.5, 1.0); }
        }
        if let Some(bi) = self.boss() {
            let b = &self.foes[bi];
            let w = 420.0f32.min(sw - 80.0);
            let x = sw / 2.0 - w / 2.0;
            let y = if self.touch { 70.0 } else { VH - 34.0 };
            g.rect(x - 2.0, y - 2.0, w + 4.0, 12.0, ha(0x0a0910, 0.8));
            g.rect(x, y, w * (b.hp.max(0) as f32 / b.max as f32), 8.0, hx(0xe0533d));
            self.txt(BOSS_NAMES[(b.bk as usize).min(2)], sw / 2.0, y - 8.0, 15.0, hx(0xe7e3da), true, 0.5, 1.0);
        }
        if self.bars > 0.0 {
            let h = self.bars.min(1.0).min(self.bars * 2.0).min((2.4 - self.bars) * 4.0 + 0.2) * 52.0;
            g.rect(0.0, 0.0, sw, h, BLACK);
            g.rect(0.0, VH - h, sw, h, BLACK);
        }
        // commandes tactiles
        if self.touch && self.playing() {
            let base = if self.stick_id.is_some() { self.stick_o } else { self.stick_home() };
            g.circ(base.x, base.y, 62.0, ha(0xebe6da, 0.06));
            g.ring(base.x, base.y, 62.0, 1.5, ha(0xebe6da, 0.22));
            let kn = base + self.stick.unwrap_or(Vec2::ZERO) * 62.0;
            g.circ(kn.x, kn.y, 26.0, ha(col, if self.stick.is_some() { 0.45 } else { 0.25 }));
            for (i, (c, r)) in self.btn_pos().iter().enumerate() {
                let on = self.btn_id[i].is_some();
                let ready = i != 3 || self.p.fer >= SPEC_COST;
                let lock = i == 0 && !self.has(F_DASH);
                g.circ(c.x, c.y, *r, ha(0xebe6da, if on { 0.24 } else { 0.08 }));
                g.ring(c.x, c.y, *r, 1.5, if i == 3 && ready { ha(col, 0.7) } else { ha(0xebe6da, 0.3) });
                let ic = ha(0xebe6da, if lock || !ready { 0.3 } else { 0.8 });
                match i {
                    0 => { for d in [-7.0, 5.0] { g.stroke(&Path::new().m(c.x + d - 5.0, c.y - 9.0).l(c.x + d + 4.0, c.y).l(c.x + d - 5.0, c.y + 9.0), 3.0, ic); } }
                    1 => {
                        g.line_butt(c.x - 13.0, c.y + 13.0, c.x + 13.0, c.y - 13.0, 4.0, ic);
                        g.line_butt(c.x - 13.0, c.y + 1.0, c.x - 1.0, c.y + 13.0, 3.0, ic);
                    }
                    2 => { g.stroke(&Path::new().m(c.x - 12.0, c.y + 6.0).l(c.x, c.y - 7.0).l(c.x + 12.0, c.y + 6.0), 3.5, ic); }
                    _ => {
                        let sc = if ready { ha(col, 0.9) } else { ic };
                        let mut p = Path::new();
                        for k in 0..10 {
                            let a = -PI / 2.0 + k as f32 * PI / 5.0;
                            let rr = if k % 2 == 0 { 13.0 } else { 5.5 };
                            p = if k == 0 { p.m(c.x + a.cos() * rr, c.y + a.sin() * rr) } else { p.l(c.x + a.cos() * rr, c.y + a.sin() * rr) };
                        }
                        g.fill(&p, sc);
                    }
                }
            }
        }
        if self.flash > 0.0 { g.rect(0.0, 0.0, sw, VH, Color::new(1.0, 0.95, 0.86, self.flash.min(0.8))); }
        if self.dim > 0.0 { g.rect(0.0, 0.0, sw, VH, Color::new(0.0, 0.0, 0.0, self.dim)); }
        if self.fade > 0.0 { g.rect(0.0, 0.0, sw, VH, Color::new(0.0, 0.0, 0.0, (self.fade * 2.4).min(1.0))); }
        // menus
        if self.menu != Menu::None {
            g.rect(0.0, 0.0, sw, VH, Color::new(0.02, 0.015, 0.02, 0.55));
            let (items, _) = self.menu_view();
            for it in &items {
                match it {
                    It::Panel { r, bg, line } => {
                        g.rect(r.x, r.y, r.w, r.h, *bg);
                        if line.a > 0.0 { g.stroke(&Path::new().m(r.x, r.y).l(r.x + r.w, r.y).l(r.x + r.w, r.y + r.h).l(r.x, r.y + r.h).l(r.x, r.y), 1.0, *line); }
                    }
                    It::Dot { x, y, r, c } => g.circ(*x, *y, *r, *c),
                    It::Txt { x, y, s, c, serif, t, al } => self.txt(t, *x, *y, *s, *c, *serif, *al, 1.0),
                    It::Puppet { x, y, c, k, a } => {
                        let mut q = pose();
                        q.bob = (t * 2.5 + *c as f32).sin() * 0.45;
                        match c {
                            1 => { q.sw = Some(0.35); q.ua[1] = 0.25; q.fa[1] = 0.25; }
                            2 => { q.sw = Some(0.9); q.sw2 = Some(1.0); }
                            3 => { q.sw = Some(PI); q.ua[1] = 0.5; q.fa[1] = 1.0; q.glow = true; }
                            4 => { q.sw = Some(2.6); q.ua = [0.4, 0.2]; q.fa = [1.4, 1.6]; }
                            _ => { q.ua = [-0.15, 0.3]; q.fa = [0.4, 0.75]; }
                        }
                        g.save();
                        g.tr(*x, *y);
                        g.alpha = *a;
                        puppet(&mut g, &q, CLASS_STY[*c], *k, t);
                        g.alpha = 1.0;
                        g.restore();
                    }
                }
            }
        }
    }
}
