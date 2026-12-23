//! Was nur die Spielfigur kann: Ernteschwung, Goldpflanzen, Krähen, das ausgebüxte Huhn, Hofrunden, Aufträge, Ziele und Vorteile.
use crate::{game::*, math::*, world::*};
use std::collections::VecDeque;

pub const EV_STAGE: u8 = 9; pub const EV_CROW: u8 = 10; pub const EV_ARCH: u8 = 11; pub const EV_STAR: u8 = 12; pub const EV_FAIL: u8 = 13; pub const EV_CAW: u8 = 14; pub const EV_GOLD: u8 = 15;
/// Meldungen für die Oberfläche: Nummer und zwei Werte.
pub const N_CROWS: u8 = 1; pub const N_CROWS_DONE: u8 = 2; pub const N_CROWS_GONE: u8 = 3; pub const N_HEN: u8 = 4; pub const N_HEN_DONE: u8 = 5; pub const N_RUN: u8 = 6; pub const N_RUN_DONE: u8 = 7; pub const N_RUN_FAIL: u8 = 8; pub const N_GOAL: u8 = 9; pub const N_ORDER: u8 = 10; pub const N_EXPRESS: u8 = 11; pub const N_RANK: u8 = 12; pub const N_GOLD_LOST: u8 = 13; pub const N_STRAW: u8 = 14; pub const N_STRAW_DONE: u8 = 15;

/// phase: 0 fliegt an, 1 frisst, 2 flieht
pub struct Crow { pub x: f32, pub y: f32, pub z: f32, pub yaw: f32, pub phase: u8, pub t: f32, pub cd: f32, pub from: P, pub to: [f32; 2], pub site: usize, pub plant: usize, pub brave: bool }
pub struct Hen { pub a: Animal, pub dir: f32, pub think: f32, pub breath: f32 }
/// Hofrunde: Bögen mit Laufrichtung. Wartet, bis der erste Bogen durchlaufen wird.
pub struct Run { pub arch: Vec<(f32, f32, f32)>, pub i: usize, pub t: f32, pub par: f32 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Goal { pub kind: u8, pub item: u8, pub need: u32, pub have: u32, pub stars: u32 }
pub const G_PICK: u8 = 0; pub const G_GOLD: u8 = 1; pub const G_CROW: u8 = 2; pub const G_ORDER: u8 = 3; pub const G_EXPRESS: u8 = 4; pub const G_SWING: u8 = 5; pub const G_RUN: u8 = 6; pub const G_HEN: u8 = 7; pub const G_SELL: u8 = 8;
#[derive(Clone, Debug)]
pub struct Offer { pub want: Vec<(u8, u32, u32)>, pub pay: f64, pub fame: u32, pub time: f32 }

pub const PERKS: usize = 12;
pub const P_BASKET: usize = 0; pub const P_HOLD: usize = 1; pub const P_SWING: usize = 2; pub const P_LUCK: usize = 3; pub const P_GOLD: usize = 4; pub const P_TIME: usize = 5; pub const P_ORDER: usize = 6; pub const P_HELPER: usize = 7; pub const P_PRICE: usize = 8; pub const P_SCARE: usize = 9; pub const P_RUN: usize = 10; pub const P_GROW: usize = 11;
/// Höchste Stufe je Vorteil, 0 = ohne Grenze.
pub const PERK_MAX: [u16; PERKS] = [12, 6, 0, 8, 0, 6, 0, 10, 0, 6, 0, 10];
/// Punkte, ab denen eine Schwungstufe beginnt.
pub const SWING: [f32; 6] = [0., 8., 20., 38., 62., 80.];

pub struct Fun {
    pub swing: f32, pub hold: f32, pub stage: u8, pub rate: f64, pub acc: f64, sold: f64, sold_t: f32,
    gold_cd: f32, crow_cd: f32, hen_cd: f32, run_cd: f32, pub crows: Vec<Crow>, crow_n: u32, crow_hit: u32, pub crow_straw: u32, pub hen: Option<Hen>, pub run: Option<Run>,
    pub stars: u32, pub rank: u32, pub picks: u32, pub pick: [u8; 3], pub perks: [u16; PERKS], pub goals: Vec<Goal>, pub offers: Vec<Offer>, pub news: Vec<[f32; 3]>, pub book: [f64; 9], seen: [bool; 4],
}
/// Einnahmen je Quelle, nur zum Abstimmen: Stand, Schwung, Überschuss, Gold, Krähen, Huhn, Runden, Ziele, Aufträge
impl Fun { pub fn new() -> Self { Fun { swing: 0., hold: 0., stage: 0, rate: 0., acc: 0., sold: 0., sold_t: 0., gold_cd: 25., crow_cd: 30., hen_cd: 40., run_cd: 20., crows: vec![], crow_n: 0, crow_hit: 0, crow_straw: 0, hen: None, run: None, stars: 0, rank: 0, picks: 0, pick: [0, 1, 2], perks: [0; PERKS], goals: vec![], offers: vec![], news: vec![], book: [0.; 9], seen: [false; 4] } } }

/// Laufgitter für Hofrunden, halbe Meter.
const GW: usize = 87; const GH: usize = 104;
fn spot(i: usize) -> (f32, f32) { ((i % GW) as f32 / 2. - 21.5, (i / GW) as f32 / 2. - 41.5) }

impl Game {
    pub fn perk(&self, p: usize) -> f32 { self.fun.perks[p] as f32 }
    /// So viel, wie der Stand in s Sekunden von selbst einbringt. Hält alle Belohnungen in jeder Spielphase lohnend.
    pub fn sec(&self, s: f64) -> f64 { let t = self.types(); let mean = t.iter().map(|&i| self.worth(i)).sum::<f64>() / t.len().max(1) as f64; (self.fun.rate.max(mean * 0.3 * self.bonus()) * s).ceil() }
    pub fn room(&self) -> usize { cap(self.gear[0]) + self.fun.perks[P_BASKET] as usize * 3 }
    pub fn pace(&self) -> f32 { speed(self.gear[2]) * (1. + 0.06 * self.fun.stage as f32) }
    pub fn grab(&self) -> f32 { reach(self.gear[1]) * (1. + 0.07 * self.fun.stage as f32) }
    pub fn hold_max(&self) -> f32 { 3.2 + 0.5 * self.perk(P_HOLD) }
    fn tell(&mut self, k: u8, a: f32, b: f32) { self.fun.news.push([k as f32, a, b]) }
    /// Geld fliegt zur Spielfigur.
    pub fn earn(&mut self, a: f64, from: P, show: bool) {
        let to = [self.player.x, 0.9, self.player.z]; let n = if show { 4 } else { 1 }; let part = (a / n as f64).floor();
        for i in 0..n { let x = if i == 0 { a - part * (n - 1) as f64 } else { part }; self.fly.push(Fly { mesh: crate::mesh::COIN, from, to, t: -0.12 * i as f32, dur: 0.4, fx: Fx::Money(x) }) }
        if show { self.ids += 1; self.floats.push(Float { p: [from[0], from[1] + 0.8, from[2]], amount: a, t: 0., id: self.ids }) }
    }

    /* ---- Schwung ---- */
    pub fn swing(&mut self, n: f32) {
        self.fun.hold = self.hold_max(); if n <= 0. { return } let f = &mut self.fun; f.swing = (f.swing + n).min(SWING[5]);
        let s = SWING[..5].iter().rposition(|&q| f.swing >= q).unwrap() as u8; if s > f.stage { f.stage = s; self.events.push(EV_STAGE); if s == 4 { self.count(G_SWING, 0, 1) } }
    }
    fn step_swing(&mut self, dt: f32) {
        let f = &mut self.fun; f.acc_rate(dt); if f.hold > 0. { f.hold -= dt; if f.hold <= 0. && f.stage > 0 { f.stage -= 1; f.swing = SWING[f.stage as usize]; f.hold = 1.1 } else if f.hold <= 0. { f.swing = 0. } }
        if f.sold > 0. { f.sold_t -= dt; if f.sold_t < 0. { let a = f.sold; f.sold = 0.; self.ids += 1; self.floats.push(Float { p: [self.player.x, 2.3, self.player.z], amount: a, t: 0., id: self.ids }) } }
        if self.fun.stage > 1 && self.player.mv > 1. && self.rng.f() < dt * 9. * self.fun.stage as f32 { let (x, z) = (self.player.x + self.rng.r(-0.25, 0.25), self.player.z + self.rng.r(-0.25, 0.25)); self.sparks.push(Spark { mesh: crate::mesh::STAR, p: [x, 0.35, z], v: [0., 1.6, 0.], t: 0., life: 0.45, s: 0.5 + 0.2 * self.fun.stage as f32 }) }
    }
    /// Abgabe am Stand. Gold und Schwung zahlen sofort. Was keinen Platz mehr hat, geht zum halben Preis weg.
    pub fn hand_over(&mut self, c: Carried, from: P) {
        let w = self.worth(c.item) * self.bonus(); let b = c.b as f64 * 0.35 * (1. + 0.25 * self.fun.perks[P_SWING] as f64); let mut a = w * b; if !c.gold { self.fun.book[1] += a }
        if c.gold { a = self.gold_value(c.item, c.b); self.fun.book[3] += a } else if self.stand_full(c.item) { a += w * 0.5; self.fun.book[2] += w * 0.5; let to = self.stock_pos(c.item); self.fly.push(Fly { mesh: ITEM[c.item as usize].mesh, from, to, t: 0., dur: 0.3, fx: Fx::None }) } else { self.drop_stock(c.item, from) }
        self.count(G_SELL, 0, 1); self.swing(0.); self.pay_now(a, c.item);
    }
    pub fn pay_now(&mut self, a: f64, item: u8) { let a = a.round(); if a >= 1. { let p = self.stock_pos(item); self.fun.sold += a; self.fun.sold_t = 0.35; self.earn(a, p, false) } }
    pub fn gold_value(&self, item: u8, b: u8) -> f64 { ((self.worth(item) * self.bonus() * 6.).max(self.sec(4.)) * (1. + 0.3 * self.fun.perks[P_GOLD] as f64) * (1. + 0.25 * b as f64)).round() }

    /* ---- Goldpflanzen ---- */
    fn step_gold(&mut self, dt: f32) {
        if !self.open[1] { return } self.fun.gold_cd -= dt; if self.fun.gold_cd > 0. { return } let luck = self.perk(P_LUCK); self.fun.gold_cd = self.rng.r(13., 24.) / (1. + 0.12 * luck);
        let n: usize = self.sites.iter().map(|s| s.plants.iter().filter(|p| p.gold).count()).sum(); if n >= 3 + luck as usize / 2 { return }
        let beds: Vec<usize> = (0..SITES.len()).filter(|&i| self.sites[i].open && SITES[i].kind == Kind::Bed).collect(); let s = beds[self.rng.n(beds.len())]; let i = self.rng.n(self.sites[s].plants.len());
        let p = &mut self.sites[s].plants[i]; p.gold = true; p.g = 1.; let at = [p.x, 0.7, p.z]; for k in 0..7 { let a = k as f32 * 0.9; self.sparks.push(Spark { mesh: crate::mesh::STAR, p: at, v: [a.sin() * 1.4, 3.2, a.cos() * 1.4], t: 0., life: 0.7, s: 1. }) }
    }

    /* ---- Krähen ---- */
    fn step_crows(&mut self, dt: f32) {
        if self.fun.crows.is_empty() {
            if !self.open[2] { return } self.fun.crow_cd -= dt; if self.fun.crow_cd > 0. { return }
            let mut beds: Vec<usize> = (0..SITES.len()).filter(|&i| self.sites[i].open && SITES[i].kind == Kind::Bed && self.sites[i].plants.iter().filter(|p| p.g >= 1.).count() > 5).collect(); if beds.is_empty() { self.fun.crow_cd = 4.; return }
            let s = beds.swap_remove(self.rng.n(beds.len())); let n = 3 + (self.fun.rank / 2).min(6) as usize; let far = self.fun.rank.min(12) as f32;
            for k in 0..n { let p = self.crow_spot(s); let sd = if k % 2 == 0 { 1. } else { -1. }; let from = [SITES[s].x + sd * self.rng.r(9., 13.), self.rng.r(5., 7.), SITES[s].z - 7.]; let brave = self.rng.f() < far * 0.05; self.fun.crows.push(Crow { x: from[0], y: from[1], z: from[2], yaw: 0., phase: 0, t: -0.18 * k as f32, cd: 1.5, from, to: [p.1, p.2], site: s, plant: p.0, brave }) }
            self.fun.crow_n = n as u32; self.fun.crow_hit = 0; self.fun.crow_straw = 0; self.events.push(EV_CAW); self.tell(N_CROWS, n as f32, self.fun.seen[0] as u8 as f32); self.fun.seen[0] = true; return
        }
        let (px, pz) = (self.player.x, self.player.z); let r = 1.55 + 0.3 * self.perk(P_SCARE); let mut crows = std::mem::take(&mut self.fun.crows);
        for c in &mut crows {
            c.t += dt; match c.phase {
                0 => { let q = (c.t / 1.7).clamp(0., 1.); let e = q * q * (3. - 2. * q); c.x = lerp(c.from[0], c.to[0], e); c.z = lerp(c.from[2], c.to[1], e); c.y = lerp(c.from[1], 0.4, e) + (q * 3.14).sin() * 0.6; c.yaw = (c.to[0] - c.from[0]).atan2(c.to[1] - c.from[2]); if q >= 1. { c.phase = 1; c.t = 0. } }
                1 => {
                    let (dx, dz) = (c.to[0] - c.x, c.to[1] - c.z); let d = dx.hypot(dz); if d > 0.06 { c.x += dx / d * 1.6 * dt; c.z += dz / d * 1.6 * dt; c.y = 0.4 + (c.t * 14.).sin().abs() * 0.18; c.yaw += angle(c.yaw, dx.atan2(dz)) * (dt * 10.).min(1.) } else { c.y = 0.4; c.cd -= dt }
                    if c.cd < 0. { c.cd = 1.15; let p = &mut self.sites[c.site].plants[c.plant]; let at = [p.x, 0.5, p.z]; if p.g >= 1. { if p.gold { p.gold = false; self.fun.news.push([N_GOLD_LOST as f32, 0., 0.]) } p.g = 0.05; for k in 0..4 { let a = k as f32 * 1.7; self.sparks.push(Spark { mesh: crate::mesh::PUFF, p: at, v: [a.sin(), 0.8, a.cos()], t: 0., life: 0.5, s: 0.5 }) } } let q = self.crow_spot(c.site); c.plant = q.0; c.to = [q.1, q.2] }
                    if (c.x - px).hypot(c.z - pz) < r {
                        c.t = 0.; c.from = [c.x, c.y, c.z]; self.events.push(EV_CROW); self.count(G_CROW, 0, 1); self.swing(4.); let a = self.sec(1.5 * (1. + 0.4 * self.fun.perks[P_SCARE] as f64)); self.fun.book[4] += a; self.earn(a, [c.x, 0.8, c.z], true);
                        // Freche Krähen fliegen erst noch ins nächste Beet
                        let other = (0..SITES.len()).filter(|&i| i != c.site && self.sites[i].open && SITES[i].kind == Kind::Bed).min_by(|&a, &b| ((SITES[a].x - c.x).hypot(SITES[a].z - c.z)).total_cmp(&(SITES[b].x - c.x).hypot(SITES[b].z - c.z)));
                        if let (true, Some(s)) = (c.brave, other) { c.brave = false; c.site = s; let q = self.crow_spot(s); c.plant = q.0; c.to = [q.1, q.2]; c.phase = 0; c.cd = 1.2 } else { c.phase = 2; self.fun.crow_hit += 1; let l = (c.x - px).hypot(c.z - pz).max(0.1); c.to = [(c.x - px) / l * 6. + self.rng.r(-3., 3.), (c.z - pz) / l * 6. - 3.] }
                    } else if let Some(s) = self.straw.iter_mut().filter(|s| !c.brave && c.t > 0.3 && s.left > 0 && (s.x - c.x).hypot(s.z - c.z) < SCARE_R).min_by(|a, b| (a.x - c.x).hypot(a.z - c.z).total_cmp(&(b.x - c.x).hypot(b.z - c.z))) {
                        // Vor der Vogelscheuche fliehen alle ausser den frechen, Geld gibt es dafür nicht
                        s.left -= 1; s.shake = 1.; let (dx, dz) = (c.x - s.x, c.z - s.z); let l = dx.hypot(dz).max(0.1); c.phase = 2; c.t = 0.; c.to = [dx / l * 6., dz / l * 6. - 3.]; self.fun.crow_straw += 1; self.events.push(EV_CROW);
                        if s.left == 0 { let old = self.fun.seen[3]; self.fun.seen[3] = true; self.fun.news.push([N_STRAW as f32, old as u8 as f32, 0.]) }
                    } else if c.t > 14. { c.phase = 2; c.t = 0.; c.to = [self.rng.r(-7., 7.), -7.] }
                }
                _ => { c.x += c.to[0] * dt; c.z += c.to[1] * dt; c.y += (2. + c.t * 3.) * dt; c.yaw = c.to[0].atan2(c.to[1]) }
            }
        }
        let busy = crows.iter().any(|c| c.phase < 2); crows.retain(|c| c.phase < 2 || c.t < 2.2); self.fun.crows = crows;
        if !busy && self.fun.crow_n > 0 {
            let (n, hit, straw) = (self.fun.crow_n, self.fun.crow_hit, self.fun.crow_straw); self.fun.crow_n = 0; if straw >= n { self.tell(N_STRAW_DONE, n as f32, 0.) } else if hit + straw >= n { let a = self.sec(8.); self.earn(a, [px, 2., pz], true); self.tell(N_CROWS_DONE, n as f32, 0.) } else { self.tell(N_CROWS_GONE, (n - hit - straw) as f32, 0.) }
            self.fun.crow_cd = self.rng.r(34., 58.) * (1. - 0.02 * self.fun.rank.min(15) as f32);
        }
    }
    /// Vogelscheuchen: hängen nach acht Krähen schief und stehen nach einer Pause von selbst wieder auf, im Vorbeigehen sofort.
    pub fn step_straw(&mut self, dt: f32) {
        let at: Vec<(f32, f32)> = self.things.iter().filter(|t| t.0.kind == SCARE).map(|t| (t.0.x as f32, t.0.z as f32)).collect();
        self.straw.retain(|s| at.contains(&(s.x, s.z))); for (x, z) in at { if !self.straw.iter().any(|s| s.x == x && s.z == z) { self.straw.push(Straw { x, z, left: SCARE_N, tilt: 0., shake: 0., rest: 0. }) } }
        let (px, pz) = (self.player.x, self.player.z); let mut fixed = vec![];
        for s in &mut self.straw { s.shake = (s.shake - dt * 1.4).max(0.); if s.left == 0 { s.rest += dt; if s.rest > SCARE_REST { s.left = SCARE_N; s.shake = 1. } } else { s.rest = 0. } let to = 1. - s.left as f32 / SCARE_N as f32; let to = if to < 1. { to * 0.3 } else { 1. }; s.tilt += (to - s.tilt) * (dt * 7.).min(1.); if s.left < SCARE_N && !self.building && (s.x - px).hypot(s.z - pz) < 1.35 { if s.left == 0 { fixed.push([s.x, 1.2, s.z]) } s.left = SCARE_N; s.shake = 1. } }
        for p in fixed { self.swing(3.); self.events.push(EV_BUILD); for k in 0..7 { let a = k as f32 * 0.9; self.sparks.push(Spark { mesh: crate::mesh::STAR, p, v: [a.sin() * 1.6, 3., a.cos() * 1.6], t: 0., life: 0.6, s: 1. }) } }
    }
    /// Nächster Fressplatz in einem Beet: am liebsten Gold, sonst irgendetwas Reifes.
    fn crow_spot(&mut self, s: usize) -> (usize, f32, f32) { let n = self.sites[s].plants.len(); let mut i = self.rng.n(n); for _ in 0..6 { if self.sites[s].plants[i].g >= 1. { break } i = self.rng.n(n) } if self.rng.f() < 0.25 { if let Some(k) = self.sites[s].plants.iter().position(|p| p.gold) { i = k } } let p = &self.sites[s].plants[i]; (i, p.x, p.z) }

    /* ---- Ausgebüxtes Huhn ---- */
    fn step_hen(&mut self, dt: f32) {
        if !self.sites[4].open { return } let Some(mut h) = self.fun.hen.take() else {
            self.fun.hen_cd -= dt; if self.fun.hen_cd < 0. { let (x, z) = (-1.5, -4.6); self.fun.hen = Some(Hen { a: Animal { x, z, yaw: 0., tx: 0., tz: 0., wait: 0., ph: 0., spd: 0. }, dir: 0., think: 0., breath: 0. }); self.tell(N_HEN, self.fun.seen[1] as u8 as f32, 0.); self.fun.seen[1] = true; self.events.push(EV_CAW) } return };
        let (dx, dz) = (h.a.x - self.player.x, h.a.z - self.player.z); let d = dx.hypot(dz); let scared = d < 3.4; h.think -= dt; if scared { h.breath += dt } else { h.breath = (h.breath - dt * 2.).max(0.) } if h.breath > 3.4 { h.breath = -0.7 }
        if h.think < 0. { h.think = if scared { 0.2 } else { self.rng.r(0.8, 2.) }; let mut best = (-1e9f32, h.dir); for k in 0..16 { let a = k as f32 * 0.3927; let (sx, sz) = (a.sin(), a.cos()); let mut free = 0.; for q in 1..=4 { if self.blocked(h.a.x + sx * q as f32 * 0.4, h.a.z + sz * q as f32 * 0.4) { break } free += 1. } if free < 1. { continue }
            let away = if scared { (h.a.x + sx * free * 0.4 - self.player.x).hypot(h.a.z + sz * free * 0.4 - self.player.z) * 1.6 } else { 0. }; let v = away + free * 0.35 - angle(h.dir, a).abs() * 0.25 + self.rng.r(0., 0.9); if v > best.0 { best = (v, a) } } h.dir = best.1 }
        let v = if !scared { 1.1 } else if h.breath < 0. { 0.6 } else { speed(self.gear[2]) * (0.84 + 0.01 * self.fun.rank.min(12) as f32) }; let (nx, nz) = (h.a.x + h.dir.sin() * v * dt, h.a.z + h.dir.cos() * v * dt); if !self.blocked(nx, nz) { h.a.x = nx; h.a.z = nz } else { h.think = 0. }
        h.a.yaw += angle(h.a.yaw, h.dir) * (dt * 12.).min(1.); h.a.spd += ((v / 2.5).min(1.5) - h.a.spd) * (dt * 8.).min(1.); h.a.ph += dt * (6. + v * 4.);
        if d < 0.8 { let p = [h.a.x, 0.5, h.a.z]; for _ in 0..2 { let b = self.fun.stage; self.player.take(6, p); if let Some(c) = self.player.carry.last_mut() { c.gold = true; c.b = b } } let a = self.sec(12.); self.fun.book[5] += a; self.earn(a, p, true); self.swing(10.); self.count(G_HEN, 0, 1); self.tell(N_HEN_DONE, 0., 0.); self.events.push(EV_GOLD); self.burst(p[0], p[2], 1., 14); self.fun.hen_cd = self.rng.r(80., 130.); return }
        self.fun.hen = Some(h);
    }
    fn blocked(&self, x: f32, z: f32) -> bool { self.solid(x, z) || z > 9.2 || SITES.iter().zip(&self.sites).any(|(d, s)| s.open && d.kind == Kind::Pen && (x - d.x).abs() < d.w / 2. + 0.2 && (z - d.z).abs() < d.d / 2. + 0.2) }

    /* ---- Hofrunden ---- */
    fn new_run(&mut self) -> Option<Run> {
        let free: Vec<bool> = (0..GW * GH).map(|i| { let (x, z) = spot(i); !self.solid(x, z) && z < 9.4 }).collect();
        let good: Vec<usize> = (0..GW * GH).filter(|&i| { let (x, z) = spot(i); free[i] && [(0.85, 0.), (-0.85, 0.), (0., 0.85), (0., -0.85)].iter().all(|q| !self.solid(x + q.0, z + q.1)) && z < 8.6 && !SITES.iter().zip(&self.sites).any(|(d, s)| s.open && d.kind == Kind::Bed && (x - d.x).abs() < d.w / 2. + 0.15 && (z - d.z).abs() < d.d / 2. + 0.15) }).collect();
        if good.len() < 20 { return None } let near: Vec<usize> = good.iter().copied().filter(|&i| { let p = spot(i); let d = (p.0 - self.player.x).hypot(p.1 - self.player.z); d > 3. && d < 16. }).collect(); let pool = if near.is_empty() { &good } else { &near };
        let mut at = pool[self.rng.n(pool.len())]; let n = 6 + (self.fun.rank as usize / 2).min(8); let mut arch = vec![spot(at)]; let mut yaws = vec![0f32]; let mut len = 0f32;
        while arch.len() < n {
            let mut dist = vec![f32::MAX; GW * GH]; let mut prev = vec![usize::MAX; GW * GH]; let mut q = VecDeque::from([at]); dist[at] = 0.;
            while let Some(i) = q.pop_front() { if dist[i] > 15. { continue } let (cx, cz) = ((i % GW) as i32, (i / GW) as i32); for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (nx, nz) = (cx + dx, cz + dz); if nx < 0 || nz < 0 || nx >= GW as i32 || nz >= GH as i32 { continue } let j = nz as usize * GW + nx as usize; let nd = dist[i] + if dx != 0 && dz != 0 { 0.707 } else { 0.5 }; if free[j] && nd + 1e-3 < dist[j] { dist[j] = nd; prev[j] = i; q.push_back(j) } } }
            let next: Vec<usize> = good.iter().copied().filter(|&i| { let p = spot(i); dist[i] > 4.5 && dist[i] < 12. && arch.iter().all(|a| (a.0 - p.0).hypot(a.1 - p.1) > 2.6) }).collect(); if next.is_empty() { break }
            let i = next[self.rng.n(next.len())]; let mut b = i; for _ in 0..3 { if prev[b] != usize::MAX { b = prev[b] } } let (p, o) = (spot(i), spot(b)); if yaws.len() == 1 { let mut c = i; while prev[c] != at && prev[c] != usize::MAX { c = prev[c] } let c = spot(c); let s = spot(at); yaws[0] = (c.0 - s.0).atan2(c.1 - s.1) }
            yaws.push((p.0 - o.0).atan2(p.1 - o.1)); arch.push(p); len += dist[i]; at = i;
        }
        if arch.len() < 4 { return None } let par = (len / speed(self.gear[2]) + 0.12 * arch.len() as f32) * (0.85 - 0.003 * self.fun.rank.min(20) as f32); Some(Run { arch: arch.iter().zip(yaws).map(|(p, y)| (p.0, p.1, y)).collect(), i: 0, t: 0., par })
    }
    /// Sterne für eine Zeit: unter der Sollzeit drei, bis 1,3-fach zwei, bis 1,8-fach einer.
    pub fn run_stars(r: &Run) -> u32 { let q = r.t / r.par; if q <= 1. { 3 } else if q <= 1.3 { 2 } else if q <= 1.8 { 1 } else { 0 } }
    fn step_run(&mut self, dt: f32) {
        if !self.open[4] { return } let Some(mut r) = self.fun.run.take() else { self.fun.run_cd -= dt; if self.fun.run_cd < 0. { self.fun.run_cd = 8.; self.fun.run = self.new_run(); if self.fun.run.is_some() { self.tell(N_RUN, self.fun.seen[2] as u8 as f32, 0.); self.fun.seen[2] = true } } return };
        if r.i > 0 { r.t += dt } let a = r.arch[r.i]; let hit = (a.0 - self.player.x).hypot(a.1 - self.player.z) < 1.;
        // Ein neu gebautes Hindernis darf eine wartende Runde nicht sperren
        if self.solid(a.0, a.1) { self.fun.run_cd = 5.; return }
        if hit { r.i += 1; self.events.push(EV_ARCH); self.swing(3.); for k in 0..8 { let q = k as f32 * 0.785; self.sparks.push(Spark { mesh: crate::mesh::STAR, p: [a.0, 1.1, a.1], v: [q.sin() * 2., 2.6, q.cos() * 2.], t: 0., life: 0.6, s: 1. }) } }
        let s = Self::run_stars(&r); if r.i >= r.arch.len() { let n = r.arch.len() as f64; let pay = self.sec((6. + n * 1.5) * s as f64 * (1. + 0.25 * self.fun.perks[P_RUN] as f64)); self.fun.book[6] += pay; self.earn(pay, [a.0, 1.2, a.1], true); if s >= 2 { self.count(G_RUN, 0, 1) } if s == 3 { self.star(1) } self.tell(N_RUN_DONE, s as f32, r.t / r.par); self.events.push(EV_STAR); self.fun.run_cd = self.rng.r(55., 85.); return }
        if s == 0 { self.tell(N_RUN_FAIL, r.i as f32, r.arch.len() as f32); self.events.push(EV_FAIL); self.fun.run_cd = self.rng.r(35., 55.); return }
        self.fun.run = Some(r);
    }

    /* ---- Ziele, Sterne, Vorteile ---- */
    pub fn count(&mut self, kind: u8, item: u8, n: u32) { for g in &mut self.fun.goals { if g.kind == kind && (kind != G_PICK || g.item == item) { g.have = (g.have + n).min(g.need) } } }
    pub fn rank_need(&self) -> u32 { 4 + self.fun.rank * 6 / 5 - (self.fun.rank * 6 / 5).saturating_sub(24) }
    pub fn star(&mut self, n: u32) { self.fun.stars += n; while self.fun.stars >= self.rank_need() { self.fun.stars -= self.rank_need(); self.fun.rank += 1; self.fun.picks += 1; if self.fun.picks == 1 { self.draw_perks() } self.tell(N_RANK, self.fun.rank as f32, 0.) } }
    pub fn draw_perks(&mut self) { let mut l: Vec<u8> = (0..PERKS as u8).filter(|&p| { let p = p as usize; (PERK_MAX[p] == 0 || self.fun.perks[p] < PERK_MAX[p]) && match p { P_SCARE => self.open[2], P_RUN => self.open[4], P_TIME => self.truck && self.truck_mode == T_SELF, P_ORDER => self.truck && self.truck_mode != T_OFF, P_HELPER => self.hired, _ => true } }).collect(); for k in 0..3 { self.fun.pick[k] = l.swap_remove(self.rng.n(l.len())) } }
    pub fn choose(&mut self, k: usize) -> bool { if self.fun.picks == 0 || k > 2 { return false } let p = self.fun.pick[k] as usize; self.fun.perks[p] += 1; self.fun.picks -= 1; if self.fun.picks > 0 { self.draw_perks() } self.events.push(EV_UNLOCK); true }
    fn new_goal(&mut self, slot: usize) -> Goal {
        let mut l = vec![G_PICK, G_PICK, G_SELL, G_SWING]; l.push(G_GOLD); if self.open[2] { l.push(G_CROW) } if self.truck && self.truck_mode == T_SELF { l.extend([G_ORDER, G_ORDER]); if self.fun.rank > 1 { l.push(G_EXPRESS) } } if self.open[4] { l.push(G_RUN) } if self.sites[4].open { l.push(G_HEN) }
        l.retain(|&k| !self.fun.goals.iter().any(|g| g.kind == k)); let kind = if l.is_empty() { G_PICK } else { l[self.rng.n(l.len())] };
        let own: Vec<u8> = (0..SITES.len()).filter(|&i| self.sites[i].open && SITES[i].kind == Kind::Bed).map(|i| SITES[i].item).collect(); let item = if kind == G_PICK { own[self.rng.n(own.len())] } else { 0 };
        // Der erste Platz ist kurz, der dritte lang
        let base = match kind { G_PICK => 22., G_SELL => 30., G_GOLD => 2.4, G_CROW => 4., G_ORDER => 1.4, G_EXPRESS => 1., G_SWING => 1.4, G_RUN => 0.9, _ => 0.9 } * [0.8, 1.5, 2.6][slot] * (1. + 0.06 * self.fun.rank.min(25) as f32);
        let need = (base * self.rng.r(0.9, 1.15)).round().max(1.) as u32; let need = if kind == G_PICK || kind == G_SELL { (need + 2) / 5 * 5 } else { need }; Goal { kind, item, need, have: 0, stars: 1 + slot as u32 }
    }
    /// Ohne eigene Aufträge gibt es auch keine Ziele dazu.
    pub fn swap_goals(&mut self) { if self.truck_mode != T_SELF { for i in 0..self.fun.goals.len() { if matches!(self.fun.goals[i].kind, G_ORDER | G_EXPRESS) { self.fun.goals[i].kind = 255; let n = self.new_goal(i); self.fun.goals[i] = n } } } if self.fun.picks > 0 { self.draw_perks() } }
    fn step_goals(&mut self) {
        if !self.open[1] { return } while self.fun.goals.len() < 3 { let g = self.new_goal(self.fun.goals.len()); self.fun.goals.push(g) }
        for i in 0..3 { let g = self.fun.goals[i]; if g.have >= g.need { self.fun.goals[i].kind = 255; let n = self.new_goal(i); self.fun.goals[i] = n; let a = self.sec(6. * g.stars as f64); self.fun.book[7] += a; let p = [self.player.x, 1.8, self.player.z]; self.earn(a, p, true); self.tell(N_GOAL, g.stars as f32, i as f32); self.events.push(EV_STAR); self.star(g.stars) } }
    }

    /* ---- Aufträge am Lieferwagen ---- */
    pub fn new_offers(&mut self) {
        self.fun.offers.clear(); let count = if self.fame == 0 { 1 } else if self.fun.rank >= 5 { 3 } else { 2 };
        for k in 0..count {
            // Verarbeitetes nur, wenn die Maschine läuft oder schon etwas bereitliegt
            let mut t: Vec<u8> = self.types(); t.retain(|&i| (0..SITES.len()).any(|s| self.sites[s].open && SITES[s].item == i && (SITES[s].kind != Kind::Machine || self.sites[s].out > 0 || SITES[s].recipe.iter().zip(&self.sites[s].inp).all(|(r, n)| *n >= r.1)))); let room = self.room() as f32; let kinds = ((1 + k) + self.rng.n(2)).min(4).min(t.len()); let total = room.min(30.) * [0.5, 0.85, 1.3][k] * self.rng.r(0.85, 1.15) * if self.fame == 0 { 0.8 } else { 1. }; let mut want: Vec<(u8, u32, u32)> = vec![]; let (mut wait, mut far, mut side) = (0f32, 0f32, 0f32);
            for _ in 0..kinds {
                // Neueres kommt öfter dran
                let i = self.rng.n(t.len()).max(if self.rng.f() < 0.4 { self.rng.n(t.len()) } else { 0 }); let it = t.remove(i); let s = (0..SITES.len()).filter(|&s| self.sites[s].open && SITES[s].item == it).min_by(|&a, &b| SITES[b].z.total_cmp(&SITES[a].z)).unwrap(); let d = &SITES[s]; let mut n = (total / kinds as f32).round().max(2.) as u32;
                if d.kind != Kind::Bed { n = n.min(3 + 2 * k as u32 + if d.kind == Kind::Machine { 0 } else { 2 }); wait = wait.max((n as f32 - self.sites[s].out as f32).max(0.) * d.grow * 1.1) } else { n = n.min(self.sites[s].plants.len() as u32 + 6) }
                far = far.max(DOCK.1 - d.z); side += d.x.abs() * if d.x.abs() > 9.6 { 1.7 } else { 1. }; want.push((it, n, 0))
            }
            want.sort(); let n: u32 = want.iter().map(|w| w.1).sum(); let est = (far * 2. + side + 7.) / speed(self.gear[2]) + n as f32 * 0.14 + wait; let time = (est * 0.95 + 4.) * (1. - 0.012 * self.fun.rank.min(20) as f32) * (1. + 0.15 * self.perk(P_TIME));
            let goods: f64 = want.iter().map(|w| w.1 as f64 * self.worth(w.0)).sum::<f64>() * self.bonus(); let pay = goods * 0.4 + self.sec(est as f64 * [0.45, 0.6, 0.85][k]); let pay = pay * (1. + 0.2 * self.fun.perks[P_ORDER] as f64);
            self.fun.offers.push(Offer { want, pay: pay.round(), fame: [1, 1, 2][k], time: time.round() });
        }
    }
    pub fn accept(&mut self, k: usize) -> bool { if k >= self.fun.offers.len() { return false } let Some(o) = &mut self.order else { return false }; if o.phase != 1 || !o.want.is_empty() { return false } let f = self.fun.offers.swap_remove(k); o.want = f.want; o.pay = f.pay; o.fame = f.fame; o.time = f.time; o.left = f.time; self.fun.offers.clear(); self.events.push(EV_BUILD); true }
    /// Auftrag zurückgeben. Geladenes wird zum Standpreis bezahlt, danach gibt es neue Angebote.
    pub fn give_up(&mut self) -> bool { let Some(o) = &mut self.order else { return false }; if o.phase != 1 || o.want.is_empty() { return false } let w = std::mem::take(&mut o.want); let a: f64 = w.iter().map(|w| w.2 as f64 * self.worth(w.0)).sum::<f64>() * self.bonus(); if a >= 1. { self.earn(a.round(), [DOCK.0, 1., DOCK.1], true) } self.new_offers(); true }

    pub fn step_fun(&mut self, dt: f32) { self.step_swing(dt); self.step_gold(dt); self.step_crows(dt); self.step_hen(dt); self.step_run(dt); self.step_goals() }
}
impl Fun { fn acc_rate(&mut self, dt: f32) { self.rate += (self.acc / dt.max(1e-4) as f64 - self.rate) * (dt as f64 / 45.); self.acc = 0. } }
