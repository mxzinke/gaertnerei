//! Spielregeln: alles, was sich pro Zeitschritt verändert. Kein Zeichnen, keine Browserfunktionen.
use crate::{math::*, world::*};

pub struct Plant { pub x: f32, pub z: f32, pub g: f32, pub rot: f32, pub var: u8 }
pub struct Animal { pub x: f32, pub z: f32, pub yaw: f32, pub tx: f32, pub tz: f32, pub wait: f32, pub ph: f32, pub spd: f32 }
pub struct SiteState { pub open: bool, pub pop: f32, pub plants: Vec<Plant>, pub out: u32, pub inp: u32, pub t: f32, pub animals: Vec<Animal> }
/// Ware auf dem Weg in einen Stapel: fliegt vom Startpunkt zum Platz.
#[derive(Clone, Copy)]
pub struct Carried { pub item: u8, pub from: P, pub t: f32 }
#[derive(Clone, Copy)]
pub struct Look { pub skin: [f32; 3], pub shirt: [f32; 3], pub pants: [f32; 3], pub hair: [f32; 3], pub style: u8, pub hat: u8, pub hatc: [f32; 3], pub kind: u8, pub bag: bool, pub size: f32 }
pub struct Actor { pub x: f32, pub z: f32, pub yaw: f32, pub mv: f32, pub spd: f32, pub ph: f32, pub lean: f32, pub carry: Vec<Carried>, pub look: Look, pub cd: f32, pub reach: f32 }
pub struct Helper { pub a: Actor, pub job: u8, pub level: u8, pub full: bool, pub off: f32, pub fetch: bool }
pub struct Customer { pub a: Actor, pub id: u32, pub spot: usize, pub item: u8, pub n: u32, pub want: u32, pub front: bool, pub wait: f32, pub gone: bool, pub exit: f32, pub happy: f32 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sink { Open, Counter, Mill, Belt(usize, f32) }
pub struct BeltItem { pub t: f32, pub item: u8 }
pub struct Belt { pub path: Vec<(i32, i32)>, pub items: Vec<BeltItem>, pub src: Option<usize>, pub sink: Sink, pub cd: f32, pub pop: f32, pub arm: f32, pub aim: f32 }
#[derive(Clone, Copy, PartialEq)]
pub enum Fx { None, Stock(u8), Money(u32), MillIn, Compost }
pub struct Fly { pub mesh: usize, pub from: P, pub to: P, pub t: f32, pub dur: f32, pub fx: Fx }
pub struct Spark { pub mesh: usize, pub p: P, pub v: P, pub t: f32, pub life: f32, pub s: f32 }
pub struct Float { pub p: P, pub amount: i32, pub t: f32, pub id: u32 }
#[derive(Clone, Copy, PartialEq)]
pub struct Thing { pub kind: u8, pub x: i32, pub z: i32 } // 1 Lagerkiste, 2 Regner

pub const EV_PICK: u8 = 1; pub const EV_DROP: u8 = 2; pub const EV_COIN: u8 = 3; pub const EV_PAY: u8 = 4; pub const EV_UNLOCK: u8 = 5; pub const EV_BUILD: u8 = 6; pub const EV_SALE: u8 = 7;

pub struct Game {
    pub rng: Rng, pub t: f32, pub money: f64, pub earned: f64, pub played: f64,
    pub gear: [u8; 3], pub open: [bool; UNLOCKS.len()], pub paid: [f32; UNLOCKS.len()], pub zone: u8, pub stand: u8, pub stand_pop: f32,
    pub sites: Vec<SiteState>, pub player: Actor, pub helpers: Vec<Helper>, pub hired: bool, pub cashier: Option<Actor>, pub cust: Vec<Customer>, pub belts: Vec<Belt>, pub things: Vec<(Thing, f32)>,
    pub stock: [u32; ITEMS], pub cash: f64, pub fly: Vec<Fly>, pub sparks: Vec<Spark>, pub floats: Vec<Float>, pub events: Vec<u8>, pub ids: u32,
    pub input: [f32; 2], pub building: bool, pub dirty: bool, tcut: f32, tdrop: f32, tcash: f32, tpay: f32, spawn_cd: f32, pub blocked_hint: f32, pub stuck: f32,
}

pub fn cap(gear: u8) -> usize { 8 + gear as usize * 4 }
pub fn reach(gear: u8) -> f32 { 1.05 + gear as f32 * 0.35 }
pub fn speed(gear: u8) -> f32 { 3.7 + gear as f32 * 0.6 }
fn d2(ax: f32, az: f32, bx: f32, bz: f32) -> f32 { (ax - bx).powi(2) + (az - bz).powi(2) }

impl Actor {
    pub fn new(x: f32, z: f32, look: Look) -> Self { Actor { x, z, yaw: 0., mv: 0., spd: 0., ph: x * 3., lean: 0., carry: vec![], look, cd: 0., reach: 0. } }
    fn turn(&mut self, to: f32, dt: f32) { self.yaw += angle(self.yaw, to) * (dt * 11.).min(1.) }
    /// Ein Schritt Richtung Ziel; true, wenn angekommen.
    fn walk(&mut self, x: f32, z: f32, v: f32, dt: f32) -> bool {
        let (dx, dz) = (x - self.x, z - self.z); let d = dx.hypot(dz); if d < 0.09 { self.mv = 0.; return true }
        let s = d.min(v * dt); self.x += dx / d * s; self.z += dz / d * s; self.mv = v; self.turn(dx.atan2(dz), dt); false
    }
    /// Wie `walk`, nimmt für weite Wege den Mittelweg des Hofs.
    fn route(&mut self, x: f32, z: f32, v: f32, dt: f32) -> bool {
        let lane = if x + self.x * 0.2 < 0. { -0.9 } else { 0.9 };
        if (z - self.z).abs() > 3. { if self.x.abs() > 1.35 { self.walk(lane, self.z, v, dt) } else { self.walk(self.x.clamp(-1.2, 1.2), z, v, dt) }; false } else { self.walk(x, z, v, dt) }
    }
    pub fn take(&mut self, item: u8, from: P) { self.carry.push(Carried { item, from, t: 0. }) }
    pub fn animate(&mut self, dt: f32) { self.spd += (self.mv - self.spd) * (dt * 13.).min(1.); self.ph += dt * self.spd * 2.75; self.lean += (self.spd * 0.04 - self.lean) * (dt * 5.).min(1.); self.reach = (self.reach - dt * 4.).max(0.); for c in &mut self.carry { c.t = (c.t + dt * 4.2).min(1.) } }
}

impl Game {
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng(seed | 1);
        let sites = SITES.iter().map(|s| {
            let mut plants = vec![]; let mut animals = vec![];
            if s.kind == Kind::Bed { let nx = ((s.w - 0.35) / s.sp) as usize; for j in 0..s.rows { for i in 0..nx {
                let z = (j as f32 - (s.rows - 1) as f32 / 2.) * if s.rows == 3 { 1.16 } else { 0.58 };
                plants.push(Plant { x: s.x + (i as f32 - (nx - 1) as f32 / 2.) * (s.w - 0.5) / nx as f32, z: s.z + z, g: if rng.f() < 0.8 { 1. } else { rng.f() }, rot: rng.r(-0.5, 0.5) + if s.rows == 3 { 0. } else { rng.r(0., 6.) }, var: (j % 3) as u8 }) } } }
            if s.kind == Kind::Pen { for i in 0..if s.item == 6 { 6 } else { 3 } { let (x, z) = (s.x + rng.r(-1.5, 2.3), s.z + rng.r(-0.2, 1.4)); animals.push(Animal { x, z, yaw: rng.r(0., 6.), tx: x, tz: z, wait: i as f32, ph: rng.r(0., 9.), spd: 0. }) } }
            SiteState { open: false, pop: 1., plants, out: 0, inp: 0, t: 0., animals }
        }).collect();
        let look = Look { skin: col(0xf8c9a4), shirt: col(0xf4664f), pants: col(0x3b6cc9), hair: col(0x8a4f2a), style: 0, hat: 1, hatc: [1.; 3], kind: 0, bag: false, size: 1. };
        let mut g = Game { rng, t: 0., money: 0., earned: 0., played: 0., gear: [0; 3], open: [false; UNLOCKS.len()], paid: [0.; UNLOCKS.len()], zone: 0, stand: 0, stand_pop: 1., sites, player: Actor::new(-1.2, 6.8, look), helpers: vec![], hired: false, cashier: None, cust: vec![], belts: vec![], things: vec![],
            stock: [0; ITEMS], cash: 0., fly: vec![], sparks: vec![], floats: vec![], events: vec![], ids: 1, input: [0.; 2], building: false, dirty: true, tcut: 0., tdrop: 0., tcash: 0., tpay: 0., spawn_cd: 0., blocked_hint: 0., stuck: 0. };
        g.unlock(0, true); g.stock[0] = 2; g.fill_queue(); g
    }
    pub fn fill_queue(&mut self) { self.cust.clear(); for s in 0..SPOTS[self.stand as usize].len() { for j in 0..2 { self.spawn(s, Some(j)) } } }

    pub fn available(&self, i: usize) -> bool { !self.open[i] && UNLOCKS[i].needs.iter().all(|&n| self.open[n]) }
    pub fn unlock(&mut self, i: usize, quiet: bool) {
        if self.open[i] { return } self.open[i] = true; let u = &UNLOCKS[i];
        match u.gives {
            Gives::Site(s) => { self.sites[s].open = true; self.sites[s].pop = if quiet { 1. } else { 0. }; let g = &mut self.sites[s]; if !quiet { for p in &mut g.plants { p.g = p.g.min(0.85) } } self.relink() }
            Gives::Helper => { self.hired = true; if !quiet { self.hire(0) } }
            Gives::Cashier => { let mut l = self.random_look(); l.kind = 2; l.hat = 2; l.hatc = col(0x1c9c97); l.shirt = col(0xfffaf0); self.cashier = Some(Actor::new(self.pallet_x() - 1.2, 9., l)) }
            Gives::Stand(k) => { self.stand = k; self.stand_pop = if quiet { 1. } else { 0. }; if !quiet { for c in &mut self.cust { c.spot = c.spot.min(SPOTS[k as usize].len() - 1) } } self.relink() }
            Gives::Zone(k) => { self.zone = self.zone.max(k); }
        }
        self.dirty = true;
        if !quiet { self.events.push(EV_UNLOCK); self.burst(u.x, u.z, u.w.min(5.), 22) }
    }
    fn burst(&mut self, x: f32, z: f32, w: f32, n: usize) { for i in 0..n { let a = i as f32 / n as f32 * 6.283; let k = self.rng.r(1., 2.6); let star = i % 3 == 0; let v = if star { [a.sin() * k, self.rng.r(3.5, 5.5), a.cos() * k] } else { [a.sin() * k, self.rng.r(0.4, 1.2), a.cos() * k] }; self.sparks.push(Spark { mesh: if star { crate::mesh::STAR } else { crate::mesh::PUFF }, p: [x + a.sin() * w * 0.4, 0.3, z + a.cos() * w * 0.35], v, t: 0., life: self.rng.r(0.6, 1.1), s: self.rng.r(0.8, 1.9) }) } }

    pub fn random_look(&mut self) -> Look {
        let r = &mut self.rng; const S: [u32; 5] = [0xfad2ae, 0xf0b88c, 0xcf8f62, 0x9c6240, 0x6d432d]; const H: [u32; 7] = [0x3a2720, 0x5d3825, 0x9a5a2c, 0xe3b04e, 0xc4552e, 0xd9d4cc, 0x26222b]; const C: [u32; 9] = [0x6d8ff2, 0xf79ab7, 0xffcf52, 0x63c5b4, 0xfffaf0, 0xb18cea, 0xf4664f, 0x8fcb62, 0x4bb3e0]; const P_: [u32; 6] = [0x44527a, 0x80604c, 0x3a766f, 0xb95a70, 0xe8dcc4, 0x5a5f73];
        Look { skin: col(S[r.n(5)]), shirt: col(C[r.n(9)]), pants: col(P_[r.n(6)]), hair: col(H[r.n(7)]), style: r.n(5) as u8, hat: if r.f() < 0.22 { 2 + r.n(2) as u8 } else { 0 }, hatc: col(C[r.n(9)]), kind: 3 + r.n(3) as u8, bag: r.f() < 0.4, size: r.r(0.93, 1.06) }
    }
    pub fn hire(&mut self, level: u8) { let mut l = self.random_look(); l.kind = 1; l.hat = 2; l.hatc = col(0xffc531); l.pants = col(0x5f7450); let job = self.free_job(); let off = self.rng.r(-0.5, 0.5); self.helpers.push(Helper { a: Actor::new(-7.2, 8.4, l), job, level, full: false, off, fetch: false }) }
    fn free_job(&self) -> u8 { (0..SITES.len()).filter(|&i| self.sites[i].open).min_by_key(|&i| self.helpers.iter().filter(|h| h.job as usize == i).count() * 10 + self.belts.iter().filter(|b| b.src == Some(i)).count() * 10).unwrap_or(0) as u8 }

    pub fn stock_cap(&self) -> u32 { 20 + 12 * self.things.iter().filter(|t| t.0.kind == 1).count() as u32 }
    pub fn stand_w(&self) -> f32 { STAND_W[self.stand as usize] }
    pub fn pallet_x(&self) -> f32 { self.stand_w() / 2. + 1.55 }
    /// Der Kompost steht links neben dem Stand und nimmt Ware, die am Stand keinen Platz mehr hat.
    pub fn compost(&self) -> (f32, f32) { (-self.stand_w() / 2. - 1.6, 10.3) }
    /// Kein Platz mehr am Stand für diese Ware?
    pub fn stand_full(&self, item: u8) -> bool { self.stock[item as usize] + self.incoming(item) >= self.stock_cap() }
    pub fn types(&self) -> Vec<u8> { let mut v: Vec<u8> = vec![]; for (s, d) in self.sites.iter().zip(&SITES) { if s.open && !v.contains(&d.item) { v.push(d.item) } } v }
    pub fn slot(&self, item: u8) -> f32 { let t = self.types(); let i = t.iter().position(|&k| k == item).unwrap_or(0) as f32; let n = t.len() as f32; (i - (n - 1.) / 2.) * ((self.stand_w() - 0.5) / n).min(1.5) }
    pub fn stock_pos(&self, item: u8) -> P { [self.slot(item), 1.1, COUNTER_Z] }
    fn tray(&self, s: usize) -> (f32, f32) { (SITES[s].tray.0 as f32, SITES[s].tray.1 as f32) }

    /* ---- Fliessbänder ---- */
    pub fn relink(&mut self) {
        let paths: Vec<Vec<(i32, i32)>> = self.belts.iter().map(|b| b.path.clone()).collect(); let hw = self.stand_w() / 2.;
        for k in 0..self.belts.len() {
            let p = &paths[k]; let (sx, sz) = p[0]; let e = p[p.len() - 1];
            // Quelle: Ablage direkt daneben, sonst das nächstgelegene Beet
            let gap = |s: &Site| ((sx as f32 - s.x).abs() - s.w / 2.).max((sz as f32 - s.z).abs() - s.d / 2.);
            let src = (0..SITES.len()).filter(|&i| self.sites[i].open).filter(|&i| { let s = &SITES[i]; if s.kind == Kind::Bed { gap(s) < 1.15 } else { (sx - s.tray.0).abs() + (sz - s.tray.1).abs() == 1 } }).min_by(|&a, &b| { let k = |i: usize| if SITES[i].kind == Kind::Bed { gap(&SITES[i]) } else { -1. }; k(a).total_cmp(&k(b)) });
            let ahead: Vec<(i32, i32)> = if p.len() > 1 { let a = p[p.len() - 2]; vec![(2 * e.0 - a.0, 2 * e.1 - a.1)] } else { [(0, 1), (1, 0), (-1, 0), (0, -1)].map(|d| (e.0 + d.0, e.1 + d.1)).to_vec() };
            let hit = |c: (i32, i32)| paths.iter().enumerate().filter(|(j, _)| *j != k).find_map(|(j, q)| q.iter().position(|&x| x == c).map(|t| Sink::Belt(j, t as f32)));
            let mill = self.sites[MILL].open && (e.0 - MILL_IN.0).abs() + (e.1 - MILL_IN.1).abs() == 1;
            let sink = if e.1 >= 8 && (e.0 as f32).abs() <= hw { Sink::Counter } else if mill { Sink::Mill } else if let Some(s) = ahead.into_iter().find_map(hit) { s } else { Sink::Open };
            self.belts[k].src = src; self.belts[k].sink = sink;
        }
    }
    /// Ist ein Feld frei zum Bauen?
    pub fn free_cell(&self, x: i32, z: i32) -> bool {
        let (fx, fz) = (x as f32, z as f32); if !(-9..=9).contains(&x) || z > 9 || fz - 0.5 < NORTH[self.zone as usize] || (x <= -7 && z >= 8) || (x >= 7 && z >= 8) { return false }
        for (i, s) in SITES.iter().enumerate() { let _ = i; let m = if s.kind == Kind::Mill { 0.1 } else { 0.42 }; if (fx - s.x).abs() < s.w / 2. + m && (fz - s.z).abs() < s.d / 2. + m { return false } if s.tray == (x, z) { return false } }
        (x, z) != MILL_IN && !self.things.iter().any(|t| t.0.x == x && t.0.z == z) && !self.on_belt(x, z)
    }
    pub fn on_belt(&self, x: i32, z: i32) -> bool { self.belts.iter().any(|b| b.path.contains(&(x, z))) }
    pub fn add_belt(&mut self, path: Vec<(i32, i32)>, quiet: bool) { self.belts.push(Belt { path, items: vec![], src: None, sink: Sink::Open, cd: 0.5, pop: if quiet { 1. } else { 0. }, arm: 0., aim: 0. }); self.relink(); self.dirty = true; if !quiet { self.events.push(EV_BUILD) } }
    /// Reisst ab, was auf dem Feld steht, und gibt den Erlös zurück.
    pub fn remove_at(&mut self, x: i32, z: i32) -> u32 {
        let back = if let Some(i) = self.things.iter().position(|t| t.0.x == x && t.0.z == z) { TOOL_COST[self.things.remove(i).0.kind as usize] } else if let Some(i) = self.belts.iter().position(|b| b.path.contains(&(x, z))) { let b = self.belts.remove(i); b.path.len() as u32 * TOOL_COST[0] } else { 0 };
        if back > 0 { self.money += back as f64; self.relink(); self.dirty = true; self.burst(x as f32, z as f32, 1., 8); self.events.push(EV_BUILD) } back
    }
    fn step_belts(&mut self, dt: f32) {
        const V: f32 = 1.7; const GAP: f32 = 0.62; let cap = self.stock_cap();
        for k in 0..self.belts.len() {
            let mut b = std::mem::replace(&mut self.belts[k], Belt { path: vec![], items: vec![], src: None, sink: Sink::Open, cd: 0., pop: 1., arm: 0., aim: 0. });
            b.pop = (b.pop + dt * 2.).min(1.); b.cd -= dt; b.arm = (b.arm - dt * 1.6).max(0.);
            if let (Some(s), true) = (b.src, b.cd < 0. && b.items.iter().all(|i| i.t > 0.35)) {
                let d = &SITES[s]; let (px, pz) = (b.path[0].0 as f32, b.path[0].1 as f32);
                let waiting = self.belts.iter().map(|o| o.items.iter().filter(|i| i.item == d.item).count()).sum::<usize>() as u32 + b.items.iter().filter(|i| i.item == d.item).count() as u32;
                if b.sink == Sink::Mill || self.stock[d.item as usize] + waiting < cap {
                    if d.kind == Kind::Bed { if let Some(i) = self.ripe(s, px, pz) { let p = &mut self.sites[s].plants[i]; p.g = 0.06; let from = [p.x, 0.6, p.z]; b.aim = (p.x - px).atan2(p.z - pz); b.arm = 1.; b.cd = 1.05; b.items.push(BeltItem { t: -0.75, item: d.item }); self.fly.push(Fly { mesh: ITEM[d.item as usize].mesh, from, to: [px, 0.4, pz], t: 0., dur: 0.42, fx: Fx::None }) } }
                    else if self.sites[s].out > 0 { self.sites[s].out -= 1; let (tx, tz) = self.tray(s); b.aim = (tx - px).atan2(tz - pz); b.arm = 1.; b.cd = 0.9; b.items.push(BeltItem { t: -0.75, item: d.item }); self.fly.push(Fly { mesh: ITEM[d.item as usize].mesh, from: [tx, 0.5, tz], to: [px, 0.4, pz], t: 0., dur: 0.42, fx: Fx::None }) }
                }
            }
            b.items.sort_by(|x, y| y.t.total_cmp(&x.t)); let end = b.path.len() as f32 - 1. + if let Sink::Belt(..) = b.sink { 0.6 } else { 0.25 }; let mut lim = end; let mut i = 0;
            while i < b.items.len() {
                let it = &mut b.items[i]; it.t = (it.t + dt * V).min(lim.max(it.t)); 
                if it.t >= end - 1e-3 {
                    let (item, e) = (it.item, b.path[b.path.len() - 1]); let from = [e.0 as f32, 0.45, e.1 as f32];
                    let done = match b.sink {
                        Sink::Counter if self.stock[item as usize] < cap => { let to = self.stock_pos(item); self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to, t: 0., dur: 0.35, fx: Fx::Stock(item) }); true }
                        Sink::Mill if item == WHEAT_ && self.sites[MILL].inp < 20 => { self.fly.push(Fly { mesh: ITEM[2].mesh, from, to: [MILL_IN.0 as f32, 0.5, MILL_IN.1 as f32], t: 0., dur: 0.35, fx: Fx::MillIn }); true }
                        Sink::Belt(o, at) if o != k && self.belts[o].items.iter().all(|q| (q.t - at).abs() > 0.55) => { self.belts[o].items.push(BeltItem { t: at, item }); true }
                        _ => false };
                    if done { b.items.remove(i); continue }
                }
                lim = b.items[i].t - GAP; i += 1;
            }
            self.belts[k] = b;
        }
    }

    /* ---- Ernte ---- */
    pub fn ripe(&self, s: usize, x: f32, z: f32) -> Option<usize> { self.sites[s].plants.iter().enumerate().filter(|p| p.1.g >= 1.).min_by(|a, b| d2(a.1.x, a.1.z, x, z).total_cmp(&d2(b.1.x, b.1.z, x, z))).map(|p| p.0) }
    fn harvest(&mut self, s: usize, x: f32, z: f32, r: f32) -> Option<(u8, P)> { let i = self.ripe(s, x, z)?; let p = &mut self.sites[s].plants[i]; if d2(p.x, p.z, x, z) > r * r { return None } p.g = 0.06; let q = [p.x, 0.6, p.z]; let v = self.rng.r(-0.8, 0.8); self.sparks.push(Spark { mesh: crate::mesh::PUFF, p: [q[0], 0.3, q[2]], v: [v, 0.8, 0.4], t: 0., life: 0.4, s: 0.5 }); Some((SITES[s].item, q)) }
    fn drop_stock(&mut self, item: u8, from: P) { let to = self.stock_pos(item); self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to, t: 0., dur: 0.3, fx: Fx::Stock(item) }) }
    fn drop_compost(&mut self, item: u8, from: P) { let (x, z) = self.compost(); self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to: [x, 0.75, z], t: 0., dur: 0.35, fx: Fx::Compost }) }
    fn incoming(&self, item: u8) -> u32 { self.fly.iter().filter(|f| f.fx == Fx::Stock(item)).count() as u32 }

    /* ---- Spieler ---- */
    fn solid(&self, x: f32, z: f32) -> bool {
        let n = NORTH[self.zone as usize]; if !(-9.2..=9.2).contains(&x) || z < n + 0.5 || z > 13.8 { return true }
        let r = 0.28; let inb = |cx: f32, cz: f32, w: f32, d: f32| (x - cx).abs() < w / 2. + r && (z - cz).abs() < d / 2. + r;
        if inb(0., COUNTER_Z + 0.05, self.stand_w() + 0.7, 1.05) || self.hired && inb(-8., 9.7, 1.5, 1.4) { return true } let c = self.compost(); if inb(c.0, c.1, 0.95, 0.85) { return true }
        SITES.iter().zip(&self.sites).any(|(d, s)| s.open && match d.kind { Kind::Bed => false, Kind::Pen => inb(d.x, d.z, d.w, d.d) || inb(d.tray.0 as f32, d.tray.1 as f32, 0.6, 0.6), Kind::Mill => d2(x, z, d.x, d.z) < 2.6 || inb(d.tray.0 as f32, d.tray.1 as f32, 0.6, 0.6) || inb(MILL_IN.0 as f32, MILL_IN.1 as f32, 0.6, 0.6) }) || self.things.iter().any(|t| t.0.kind == 1 && inb(t.0.x as f32, t.0.z as f32, 0.7, 0.7))
    }
    fn step_player(&mut self, dt: f32) {
        let v = speed(self.gear[2]); let (ix, iz) = (self.input[0], self.input[1]); let l = ix.hypot(iz).min(1.);
        if l > 0.1 && !self.building {
            let (nx, nz) = (self.player.x + ix * v * dt, self.player.z + iz * v * dt); let stuck = self.solid(self.player.x, self.player.z);
            if stuck || !self.solid(nx, self.player.z) { self.player.x = nx } if stuck || !self.solid(self.player.x, nz) { self.player.z = nz }
            self.player.mv = v * l; self.player.turn(ix.atan2(iz), dt);
        } else { self.player.mv = 0. }
        if self.building { return }
        let (x, z) = (self.player.x, self.player.z); let room = cap(self.gear[0]); let rc = reach(self.gear[1]);
        self.tcut -= dt; self.tdrop -= dt; self.tcash -= dt; self.tpay -= dt; self.blocked_hint = (self.blocked_hint - dt).max(0.);
        if self.tcut < 0. && self.player.carry.len() < room {
            for s in 0..SITES.len() { let d = &SITES[s]; if !self.sites[s].open { continue }
                // Was am Stand keinen Platz mehr hat, bleibt stehen. Sonst füllt es nur den Korb.
                if self.stand_full(d.item) && !(d.item == WHEAT_ && self.sites[MILL].open) { if d.kind == Kind::Bed && (x - d.x).abs() < d.w / 2. && (z - d.z).abs() < d.d / 2. { self.blocked_hint = 0.3 } continue }
                if d.kind == Kind::Bed { if (x - d.x).abs() > d.w / 2. + rc || (z - d.z).abs() > d.d / 2. + rc { continue } if let Some((it, p)) = self.harvest(s, x, z, rc) { self.player.take(it, p); self.player.reach = 1.; self.tcut = 0.1; self.events.push(EV_PICK); break } }
                else { let (tx, tz) = self.tray(s); if self.sites[s].out > 0 && d2(x, z, tx, tz) < 2.1 { self.sites[s].out -= 1; self.player.take(d.item, [tx, 0.6, tz]); self.tcut = 0.1; self.events.push(EV_PICK); break } } }
        }
        if self.tdrop < 0. && !self.player.carry.is_empty() {
            let wheat = self.player.carry.iter().rposition(|c| c.item == WHEAT_);
            if let (true, Some(i)) = (self.sites[MILL].open && self.sites[MILL].inp < 20 && d2(x, z, MILL_IN.0 as f32, MILL_IN.1 as f32) < 2.1, wheat) { self.player.carry.remove(i); self.tdrop = 0.09; self.events.push(EV_DROP); self.fly.push(Fly { mesh: ITEM[2].mesh, from: [x, 1.6, z], to: [MILL_IN.0 as f32, 0.5, MILL_IN.1 as f32], t: 0., dur: 0.3, fx: Fx::MillIn }) }
            else if z > 8.1 && z < 9.9 && x.abs() < self.stand_w() / 2. + 0.5 {
                let i = (0..self.player.carry.len()).rev().find(|&i| !self.stand_full(self.player.carry[i].item));
                if let Some(i) = i { let t = self.player.carry.remove(i).item; let y = 1. + self.player.carry.len() as f32 * 0.2; self.drop_stock(t, [x, y, z]); self.tdrop = 0.08; self.events.push(EV_DROP) } else { self.blocked_hint = 1. }
            }
            else if let (true, Some(i)) = ({ let c = self.compost(); d2(x, z, c.0, c.1) < 1.8 }, (0..self.player.carry.len()).rev().find(|&i| self.stand_full(self.player.carry[i].item))) { let t = self.player.carry.remove(i).item; let y = 1. + self.player.carry.len() as f32 * 0.2; self.drop_compost(t, [x, y, z]); self.tdrop = 0.08; self.events.push(EV_DROP) }
        }
        // Korb voll mit Ware, die niemand annimmt: zum Kompost schicken
        self.stuck -= dt; let c = &self.player.carry; if c.len() >= room && c.iter().all(|c| self.stand_full(c.item) && !(c.item == WHEAT_ && self.sites[MILL].open && self.sites[MILL].inp < 20)) { self.stuck = 1.5 }
        let px = self.pallet_x(); if self.cash > 0. && self.tcash < 0. && d2(x, z, px, 10.2) < 3.2 { self.tcash = 0.045; let a = (self.cash / 14.).floor().max(5.).min(self.cash); self.cash -= a; self.fly.push(Fly { mesh: crate::mesh::BILL, from: [px, 0.7, 10.2], to: [x, 0.9, z], t: 0., dur: 0.25, fx: Fx::Money(a as u32) }) }
        if self.player.mv == 0. && self.money >= 1. { for i in 0..UNLOCKS.len() { let u = &UNLOCKS[i]; if !self.available(i) || (x - u.x).abs() > u.w / 2. - 0.1 || (z - u.z).abs() > u.d / 2. - 0.1 { continue }
            let left = u.price as f64 - self.paid[i] as f64; let a = (u.price as f64 * dt as f64 / 1.3).max(20. * dt as f64).min(left).min(self.money); self.paid[i] += a as f32; self.money -= a;
            if self.tpay < 0. { self.tpay = 0.07; let (ox, oz) = (self.rng.r(-0.5, 0.5), self.rng.r(-0.5, 0.5)); self.fly.push(Fly { mesh: crate::mesh::COIN, from: [x, 1.1, z], to: [x + ox, 0.05, z + oz], t: 0., dur: 0.3, fx: Fx::None }); self.events.push(EV_PAY) }
            if u.price as f32 - self.paid[i] < 0.5 { self.unlock(i, false) } break } }
    }

    /* ---- Helfer ---- */
    fn step_helpers(&mut self, dt: f32) {
        for k in 0..self.helpers.len() {
            let (lv, job) = (self.helpers[k].level, self.helpers[k].job); let v = 2.3 + lv as f32 * 0.45; let room = 5 + lv as usize * 2;
            self.helpers[k].a.cd -= dt; let ready = self.helpers[k].a.cd < 0.; let (x, z) = (self.helpers[k].a.x, self.helpers[k].a.z); let n = self.helpers[k].a.carry.len();
            macro_rules! go { ($x:expr, $z:expr) => { self.helpers[k].a.route($x, $z, v, dt) } }
            if job as usize >= SITES.len() || !self.sites[job as usize].open { let tx = -6.6 + (k % 4) as f32 * 0.8; if go!(tx, 8.2) { self.helpers[k].a.turn(0., dt) } continue }
            let s = job as usize; let d = &SITES[s];
            // Voll beladen: abliefern
            if self.helpers[k].full {
                let it = self.helpers[k].a.carry.last().map(|c| c.item).unwrap_or(d.item);
                if s == MILL && it == WHEAT_ && (self.sites[MILL].inp < 20 || self.sites[MILL].out < 12) { if go!(MILL_IN.0 as f32, MILL_IN.1 as f32 + 0.95) { self.helpers[k].a.turn(3.14, dt); if ready && self.sites[MILL].inp < 20 { self.helpers[k].a.cd = 0.12; self.helpers[k].a.carry.pop(); self.fly.push(Fly { mesh: ITEM[2].mesh, from: [x, 1.2, z], to: [MILL_IN.0 as f32, 0.5, MILL_IN.1 as f32], t: 0., dur: 0.3, fx: Fx::MillIn }) } } }
                // Reste einer früheren Aufgabe dürfen den Helfer nicht festhalten
                else if it != d.item && self.stand_full(it) { let (cx, _) = self.compost(); if go!(cx, 9.3) { self.helpers[k].a.turn(0., dt); if ready { self.helpers[k].a.cd = 0.12; self.helpers[k].a.carry.pop(); self.drop_compost(it, [x, 1.2, z]) } } }
                else { let tx = self.slot(it) + self.helpers[k].off * 0.6; if go!(tx, 9.05) { self.helpers[k].a.turn(0., dt); if ready && !self.stand_full(it) { self.helpers[k].a.cd = 0.12; self.helpers[k].a.carry.pop(); self.drop_stock(it, [x, 1.2, z]) } } }
                if self.helpers[k].a.carry.is_empty() { self.helpers[k].full = false } continue
            }
            if n >= room { self.helpers[k].full = true; continue }
            // Was holen?
            let mut from = s;
            if s == MILL { if n == 0 { self.helpers[k].fetch = self.sites[MILL].out < 4 && self.sites[MILL].inp < 14 } if self.helpers[k].fetch { from = [2, 9].into_iter().filter(|&w| self.sites[w].open).max_by_key(|&w| self.sites[w].plants.iter().filter(|p| p.g >= 1.).count()).unwrap_or(2) } }
            if !(s == MILL && self.helpers[k].fetch) && n == 0 && self.stand_full(d.item) { self.helpers[k].a.mv = 0.; continue }
            if SITES[from].kind == Kind::Bed {
                if let Some(i) = self.ripe(from, x, z) { let (px, pz) = (self.sites[from].plants[i].x, self.sites[from].plants[i].z);
                    if d2(px, pz, x, z) > 0.62 { go!(px, pz); } else { self.helpers[k].a.mv *= 0.8 }
                    if ready { if let Some((it, p)) = self.harvest(from, x, z, 0.9) { let a = &mut self.helpers[k].a; a.take(it, p); a.reach = 1.; a.cd = 0.42 - lv as f32 * 0.06 } }
                } else if n > 1 { self.helpers[k].full = true } else { self.helpers[k].a.mv = 0. }
            } else { let (tx, tz) = self.tray(from); let ox = self.helpers[k].off; if go!(tx + 0.3 + ox * 0.5, tz + 0.95) { self.helpers[k].a.turn(3.14, dt); if self.sites[from].out > 0 { if ready { self.sites[from].out -= 1; let it = SITES[from].item; let a = &mut self.helpers[k].a; a.take(it, [tx, 0.6, tz]); a.cd = 0.25 } } else if n >= 3 { self.helpers[k].full = true } } }
        }
        let px = self.pallet_x() - 1.15; let cash = self.cash; if let Some(c) = &mut self.cashier { c.walk(px, 9.05, 1.6, dt); if c.mv == 0. { c.turn(0., dt) } c.cd -= dt; if cash >= 1. && c.cd < 0. && c.mv == 0. { c.cd = 0.14; c.reach = 1.; let a = (cash / 6.).ceil().max(8.).min(cash); self.cash -= a; let p = [c.x, 1., c.z]; self.fly.push(Fly { mesh: crate::mesh::BILL, from: [px + 1.15, 0.7, 10.2], to: p, t: 0., dur: 0.3, fx: Fx::Money(a as u32) }) } }
    }

    /* ---- Kunden ---- */
    fn spawn(&mut self, spot: usize, at: Option<usize>) {
        // Fehlende Ware wünscht sich höchstens ein Kunde gleichzeitig, sonst blockiert sie alle Plätze.
        let t = self.types(); let ok: Vec<u8> = t.iter().copied().filter(|&i| self.stock[i as usize] >= 3 || !self.cust.iter().any(|c| c.item == i && !c.gone)).collect(); let t = if ok.is_empty() { t } else { ok }; let item = t[self.rng.n(t.len())]; let most = 2 + self.open.iter().filter(|o| **o).count() / 3; let want = 1 + self.rng.n(most) as u32; let look = self.random_look(); let left = self.rng.f() < 0.5;
        let (x, z) = match at { Some(j) => (SPOTS[self.stand as usize][spot], 11.75 + j as f32 * 1.2), None => (if left { -18. } else { 18. }, 14.6 + self.rng.r(-0.35, 0.35)) };
        let mut a = Actor::new(x, z, look); if at.is_some() { a.yaw = std::f32::consts::PI } self.ids += 1; self.cust.push(Customer { a, id: self.ids, spot, item, n: want, want, front: false, wait: 0., gone: false, exit: 0., happy: 0. });
    }
    fn step_customers(&mut self, dt: f32) {
        let spots = SPOTS[self.stand as usize]; let mut count = vec![0usize; spots.len()]; let mut i = 0;
        while i < self.cust.len() {
            let c = &mut self.cust[i]; c.happy = (c.happy - dt).max(0.);
            if c.gone { let ex = c.exit; let z = 14.7; let done = if c.a.z < 14. { c.a.walk(c.a.x + ex.signum() * 0.5, z, 2.3, dt); false } else { c.a.walk(ex, z, 2.3, dt) }; if done { self.cust.remove(i); } else { i += 1 } continue }
            let j = count[c.spot]; count[c.spot] += 1; let (tx, tz) = (spots[c.spot], 11.75 + j as f32 * 1.2);
            let there = if (c.a.x - tx).abs() > 0.5 && c.a.z > 13.9 { c.a.walk(tx, c.a.z, 2.3, dt); false } else { c.a.walk(tx, tz, 2.3, dt) };
            if there { c.a.turn(std::f32::consts::PI, dt) } c.front = j == 0 && there; c.a.cd -= dt; if c.front { c.wait += dt }
            let it = c.item as usize;
            if c.front && c.n > 0 && c.a.cd < 0. && self.stock[it] > 0 { c.a.cd = 0.24; c.n -= 1; self.stock[it] -= 1; let p = self.stock_pos(it as u8); self.cust[i].a.take(it as u8, p) }
            else if c.front && c.n == 0 && c.a.cd < -0.3 {
                let quick = c.wait < 9.; let pay = c.want * ITEM[it].price; let tip = if quick { (pay / 5).max(1) } else { 0 }; c.gone = true; c.happy = 1.6; let left = self.rng.f() < 0.5; let c = &mut self.cust[i]; c.exit = if left { -19. } else { 19. };
                let (x, z) = (c.a.x, c.a.z); self.cash += (pay + tip) as f64; self.ids += 1; self.floats.push(Float { p: [x, 2.1, z], amount: (pay + tip) as i32, t: 0., id: self.ids }); self.events.push(EV_SALE);
                let px = self.pallet_x(); self.fly.push(Fly { mesh: crate::mesh::BILL, from: [x, 1.2, z], to: [px, 0.6, 10.2], t: 0., dur: 0.45, fx: Fx::None });
            }
            i += 1;
        }
        self.spawn_cd -= dt; if self.spawn_cd < 0. { let long = if self.stand == 0 { 3 } else { 2 }; if let Some((s, &n)) = count.iter().enumerate().min_by_key(|c| *c.1) { if n < long { self.spawn(s, None); self.spawn_cd = 1.1 } } }
    }

    fn step_sites(&mut self, dt: f32) {
        let spr: Vec<(f32, f32)> = self.things.iter().filter(|t| t.0.kind == 2).map(|t| (t.0.x as f32, t.0.z as f32)).collect();
        for (d, s) in SITES.iter().zip(&mut self.sites) {
            if !s.open { continue } s.pop = (s.pop + dt * 1.7).min(1.);
            for p in &mut s.plants { if p.g < 1. { let wet = spr.iter().any(|q| d2(q.0, q.1, p.x, p.z) < 14.); p.g = (p.g + dt / d.grow * if wet { 1.6 } else { 1. }).min(1.) } }
            if d.kind == Kind::Pen { s.t += dt; if s.t > d.grow { if s.out < 12 { s.out += 1; s.t = 0. } else { s.t = d.grow } } }
            if d.kind == Kind::Mill && s.inp >= 2 && s.out < 12 { s.t += dt; if s.t > d.grow { s.t = 0.; s.inp -= 2; s.out += 1 } }
            for a in &mut s.animals { a.wait -= dt; let hen = d.item == 6; let (dx, dz) = (a.tx - a.x, a.tz - a.z); let l = dx.hypot(dz); let v = if hen { 0.85 } else { 0.42 };
                if l > 0.08 { a.x += dx / l * v * dt; a.z += dz / l * v * dt; a.yaw += angle(a.yaw, dx.atan2(dz)) * (dt * 4.).min(1.); a.spd += (1. - a.spd) * dt * 6.; a.ph += dt * if hen { 13. } else { 5. } } else { a.spd *= 1. - (dt * 6.).min(1.); a.ph += dt; if a.wait < 0. { a.wait = self.rng.r(2., 7.); a.tx = d.x + self.rng.r(if hen { -2.5 } else { -1.8 }, if hen { 2.6 } else { 2. }); a.tz = d.z + self.rng.r(if hen { 0. } else { 0.5 }, d.d / 2. - if hen { 0.4 } else { 0.9 }) } } }
        }
    }
    pub fn step(&mut self, dt: f32) {
        self.t += dt; self.played += dt as f64; self.stand_pop = (self.stand_pop + dt * 1.7).min(1.); for t in &mut self.things { t.1 = (t.1 + dt * 2.).min(1.) }
        self.step_player(dt); self.step_helpers(dt); self.step_customers(dt); self.step_sites(dt); self.step_belts(dt);
        let mut i = 0; while i < self.fly.len() { self.fly[i].t += dt / self.fly[i].dur; if self.fly[i].t < 1. { i += 1; continue } let f = self.fly.swap_remove(i); match f.fx { Fx::Stock(k) => self.stock[k as usize] += 1, Fx::Money(a) => { self.money += a as f64; self.earned += a as f64; self.events.push(EV_COIN) } Fx::MillIn => self.sites[MILL].inp += 1, Fx::Compost => { for s in &mut self.sites { for p in &mut s.plants { if p.g < 1. { p.g = (p.g + 0.02).min(1.) } } } self.sparks.push(Spark { mesh: crate::mesh::PUFF, p: f.to, v: [0., 0.9, 0.2], t: 0., life: 0.5, s: 0.6 }) } Fx::None => {} } }
        for s in &mut self.sparks { s.t += dt / s.life; for k in 0..3 { s.p[k] += s.v[k] * dt } if s.mesh == crate::mesh::STAR { s.v[1] -= 11. * dt } } self.sparks.retain(|s| s.t < 1.);
        for f in &mut self.floats { f.t += dt / 1.3 } self.floats.retain(|f| f.t < 1.);
        self.player.animate(dt); for h in &mut self.helpers { h.a.animate(dt) } for c in &mut self.cust { c.a.animate(dt) } if let Some(c) = &mut self.cashier { c.animate(dt) }
    }

    /// Nächster Schritt für Neulinge: (Hinweisnummer, Zielpunkt).
    pub fn goal(&self) -> Option<(u8, P)> {
        if self.stuck > 0. && !self.player.carry.is_empty() { let c = self.compost(); return Some((5, [c.0, 1.4, c.1])) }
        if self.open[2] { return None } let p = &self.player; let next = if self.open[1] { 2 } else { 1 }; let u = &UNLOCKS[next];
        if self.cash >= 12. || self.cash > 0. && self.money + self.cash >= (u.price as f64 - self.paid[next] as f64) { return Some((3, [self.pallet_x(), 1.4, 10.2])) }
        if self.money >= u.price as f64 - self.paid[next] as f64 { return Some((4, [u.x, 1.2, u.z])) }
        if p.carry.len() >= 4 || !p.carry.is_empty() && p.z > 7.6 { return Some((2, [0., 2.1, 9.1])) }
        let s = if self.open[1] && self.stock[1] < self.stock[0] { 1 } else { 0 }; Some((1, [SITES[s].x, 1.5, SITES[s].z]))
    }

    /* ---- Spielstand ---- */
    pub fn save(&self) -> Vec<u8> {
        let mut o = vec![b'G', b'S', 1]; o.extend((self.money + self.fly.iter().map(|f| if let Fx::Money(a) = f.fx { a as f64 } else { 0. }).sum::<f64>()).to_le_bytes()); o.extend(self.earned.to_le_bytes()); o.extend(self.played.to_le_bytes()); o.extend(self.cash.to_le_bytes()); o.extend(self.gear);
        o.push(UNLOCKS.len() as u8); for i in 0..UNLOCKS.len() { o.push(self.open[i] as u8); o.extend(self.paid[i].to_le_bytes()) }
        o.push(self.helpers.len() as u8); for h in &self.helpers { o.extend([h.job, h.level]) }
        o.push(ITEMS as u8); for i in 0..ITEMS { let c = self.player.carry.iter().filter(|c| c.item as usize == i).count() as u32; o.extend((self.stock[i] + self.incoming(i as u8) + c).to_le_bytes()) }
        o.push(SITES.len() as u8); for s in &self.sites { o.extend([s.out as u8, s.inp as u8]) }
        o.extend((self.belts.len() as u16).to_le_bytes()); for b in &self.belts { o.extend((b.path.len() as u16).to_le_bytes()); for c in &b.path { o.extend([c.0 as i8 as u8, c.1 as i8 as u8]) } }
        o.extend((self.things.len() as u16).to_le_bytes()); for t in &self.things { o.extend([t.0.kind, t.0.x as i8 as u8, t.0.z as i8 as u8]) }
        o
    }
    pub fn load(b: &[u8], seed: u32) -> Option<Game> {
        struct R<'a>(&'a [u8]); impl R<'_> { fn n<const N: usize>(&mut self) -> Option<[u8; N]> { let (a, r) = self.0.split_first_chunk::<N>()?; self.0 = r; Some(*a) } fn u8(&mut self) -> Option<u8> { Some(self.n::<1>()?[0]) } fn f64(&mut self) -> Option<f64> { let x = f64::from_le_bytes(self.n()?); (x.is_finite() && x >= 0.).then_some(x) } fn u16(&mut self) -> Option<usize> { Some(u16::from_le_bytes(self.n()?) as usize) } }
        let mut r = R(b); if r.n::<3>()? != [b'G', b'S', 1] { return None } let mut g = Game::new(seed); g.stock = [0; ITEMS];
        g.money = r.f64()?; g.earned = r.f64()?; g.played = r.f64()?; g.cash = r.f64()?; g.gear = r.n::<3>()?.map(|x| x.min(5));
        let n = r.u8()? as usize; for i in 0..n { let o = r.u8()? != 0; let p = f32::from_le_bytes(r.n()?); if i < UNLOCKS.len() { if o { g.unlock(i, true) } g.paid[i] = if p.is_finite() { p } else { 0. } } }
        for _ in 0..r.u8()? { let (j, l) = (r.u8()?, r.u8()?); g.hire(l.min(4)); let h = g.helpers.last_mut()?; h.job = j; }
        let hs = g.helpers.len(); for (i, h) in g.helpers.iter_mut().enumerate() { h.a.x = -1. + 2. * i as f32 / hs as f32; h.a.z = 8. }
        for i in 0..r.u8()? as usize { let v = u32::from_le_bytes(r.n()?); if i < ITEMS { g.stock[i] = v } }
        for i in 0..r.u8()? as usize { let (o, p) = (r.u8()?, r.u8()?); if i < SITES.len() { g.sites[i].out = o as u32; g.sites[i].inp = p as u32 } }
        for _ in 0..r.u16()? { let n = r.u16()?; let mut p = vec![]; for _ in 0..n { p.push((r.u8()? as i8 as i32, r.u8()? as i8 as i32)) } if !p.is_empty() { g.add_belt(p, true) } }
        for _ in 0..r.u16()? { let q = r.n::<3>()?; if q[0] == 1 || q[0] == 2 { g.things.push((Thing { kind: q[0], x: q[1] as i8 as i32, z: q[2] as i8 as i32 }, 1.)) } }
        g.relink(); g.fill_queue(); g.events.clear(); g.sparks.clear(); g.player.z = 7.6; Some(g)
    }
}
