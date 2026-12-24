//! Spielregeln: alles, was sich pro Zeitschritt verändert. Kein Zeichnen, keine Browserfunktionen.
use crate::{farm::*, fun::*, math::*, world::*};

pub struct Plant { pub x: f32, pub z: f32, pub g: f32, pub rot: f32, pub var: u8, pub gold: bool }
pub struct Animal { pub x: f32, pub z: f32, pub yaw: f32, pub tx: f32, pub tz: f32, pub wait: f32, pub ph: f32, pub spd: f32 }
pub struct SiteState { pub open: bool, pub pop: f32, pub plants: Vec<Plant>, pub out: u32, pub inp: [u32; 3], pub t: f32, pub lvl: u32, pub paid: f64, pub animals: Vec<Animal> }
/// Ware auf dem Weg in einen Stapel: fliegt vom Startpunkt zum Platz.
#[derive(Clone, Copy)]
pub struct Carried { pub item: u8, pub from: P, pub t: f32, pub gold: bool, pub b: u8 } // b: Schwungstufe beim Ernten
#[derive(Clone, Copy)]
pub struct Look { pub skin: [f32; 3], pub shirt: [f32; 3], pub pants: [f32; 3], pub hair: [f32; 3], pub style: u8, pub hat: u8, pub hatc: [f32; 3], pub kind: u8, pub bag: bool, pub size: f32 }
pub struct Actor { pub x: f32, pub z: f32, pub yaw: f32, pub mv: f32, pub spd: f32, pub ph: f32, pub lean: f32, pub carry: Vec<Carried>, pub look: Look, pub cd: f32, pub reach: f32 }
pub struct Helper { pub a: Actor, pub job: u8, pub level: u8, pub full: bool, pub fetch: u8, pub to: Drop, src: u8, plant: Option<(usize, usize)>, berth: Option<[f32; 4]>, firm: bool } // fetch: Zutat, die gerade geholt wird, 255 keine
// src: Quelle, bei der er bleibt (SRC_*), plant: seine Pflanze, berth: Ziel und eigener Stehplatz davor, firm: steht dort und lässt sich nicht wegschieben
const SRC_NONE: u8 = 0; const SRC_SITE: u8 = 1; const SRC_CRATE: u8 = 2; const SRC_STAND: u8 = 3;
/// So viel Platz halten Helfer untereinander.
pub const GAP: f32 = 0.5;
/// Wohin ein beladener Helfer geht.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drop { None, Stand, Compost, Site(usize), Crate(i32, i32) }
pub struct Customer { pub a: Actor, pub id: u32, pub spot: usize, pub item: u8, pub n: u32, pub want: u32, pub front: bool, pub wait: f32, pub gone: bool, pub exit: f32, pub happy: f32 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sink { Open, Counter, Machine(usize), Belt(usize, f32), Crate(usize) }
/// Ware auf einem Band. air: Rest des Sprungs aus einer Kiste, die bei `from` steht.
pub struct BeltItem { pub t: f32, pub item: u8, pub air: f32, pub from: P }
/// Lagerkiste mit Inhalt je Ware.
pub struct Store { pub x: i32, pub z: i32, pub have: [u32; ITEMS], pub cd: f32 }
pub struct Belt { pub path: Vec<(i32, i32)>, pub items: Vec<BeltItem>, pub src: Option<usize>, pub sink: Sink, pub cd: f32, pub pop: f32, pub arm: f32, pub aim: f32,
    pub run: f32, pub stops: Vec<(f32, usize)>, wait: f32, gate: Option<(f32, f32)> } // run: Weg der Pfeile, stops: Kisten am Rand, wait: so lange wartet das vorderste Stück, gate: hier lässt das Band jemanden einfädeln
#[derive(Clone, Copy, PartialEq)]
pub enum Fx { None, Stock(u8), Money(f64), In(usize, usize), Compost }
pub struct Fly { pub mesh: usize, pub from: P, pub to: P, pub t: f32, pub dur: f32, pub fx: Fx }
pub struct Spark { pub mesh: usize, pub p: P, pub v: P, pub t: f32, pub life: f32, pub s: f32 }
pub struct Float { pub p: P, pub amount: f64, pub t: f32, pub id: u32 }
#[derive(Clone, Copy, PartialEq)]
pub struct Thing { pub kind: u8, pub x: i32, pub z: i32 } // 1 Lagerkiste, 2 Regner, 3 Vogelscheuche

/// Zustand einer Vogelscheuche: left Krähen erschreckt sie noch, tilt 0 steht sie, 1 hängt sie, shake wackelt nach.
pub struct Straw { pub x: f32, pub z: f32, pub left: u8, pub tilt: f32, pub shake: f32, pub rest: f32 }

/// Auftrag: Ware, gewünscht, geladen. phase 0 kommt, 1 wartet, 2 fährt. Leere Liste: noch keiner gewählt. left: Rest der Eilzeit.
pub struct Order { pub want: Vec<(u8, u32, u32)>, pub x: f32, pub phase: u8, pub t: f32, pub pay: f64, pub fame: u32, pub time: f32, pub left: f32 }

pub const EV_ORDER: u8 = 8; pub const EV_PICK: u8 = 1; pub const EV_DROP: u8 = 2; pub const EV_COIN: u8 = 3; pub const EV_PAY: u8 = 4; pub const EV_UNLOCK: u8 = 5; pub const EV_BUILD: u8 = 6; pub const EV_SALE: u8 = 7;

pub struct Game {
    pub rng: Rng, pub t: f32, pub money: f64, pub earned: f64, pub played: f64,
    pub gear: [u8; 3], pub open: [bool; UNLOCKS.len()], pub paid: [f32; UNLOCKS.len()], pub zone: u8, pub stand: u8, pub stand_pop: f32,
    pub sites: Vec<SiteState>, pub player: Actor, pub helpers: Vec<Helper>, pub hired: bool, pub cashier: Option<Actor>, pub cust: Vec<Customer>, pub belts: Vec<Belt>, pub things: Vec<(Thing, f32)>, pub straw: Vec<Straw>, pub stores: Vec<Store>, pub side: [bool; 2],
    pub stock: [u32; ITEMS], pub cash: f64, pub fly: Vec<Fly>, pub sparks: Vec<Spark>, pub floats: Vec<Float>, pub events: Vec<u8>, pub ids: u32,
    pub input: [f32; 2], pub building: bool, pub dirty: bool, tcut: f32, tdrop: f32, tcash: f32, tpay: f32, spawn_cd: f32, pub fun: Fun,
    pub level: [u32; ITEMS], pub fame: u32, pub truck: bool, pub order: Option<Order>, next_order: f32, pub truck_mode: u8, pub driver: Option<Actor>, pub shop: u32, pub crate_lvl: u32, visit: u8,
}

pub fn cap(gear: u8) -> usize { 8 + gear as usize * 4 }
pub fn reach(gear: u8) -> f32 { 1.05 + gear as f32 * 0.35 }
pub fn speed(gear: u8) -> f32 { 3.7 + gear as f32 * 0.6 }
fn d2(ax: f32, az: f32, bx: f32, bz: f32) -> f32 { (ax - bx).powi(2) + (az - bz).powi(2) }

impl Store {
    /// Die n grössten Posten.
    pub fn top(&self, n: usize) -> Vec<(u8, u32)> { let mut v: Vec<(u8, u32)> = (0..ITEMS as u8).map(|i| (i, self.have[i as usize])).filter(|q| q.1 > 0).collect(); v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))); v.truncate(n); v }
}
impl Belt { fn new(path: Vec<(i32, i32)>, pop: f32) -> Self { Belt { path, items: vec![], src: None, sink: Sink::Open, cd: 0.5, pop, arm: 0., aim: 0., run: 0., stops: vec![], wait: 0., gate: None } } }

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
        // Seitenwiesen erreicht man über den Querweg
        let (here, there) = (self.x.abs() > 9.6, x.abs() > 9.6); if (here || there) && !(here && there && self.x * x > 0.) && self.z < 9.6 {
            let dz = LANE - self.z; if here { if dz.abs() > 0.25 { self.walk(self.x, LANE, v, dt) } else { self.walk(self.x.signum() * 9.3, LANE, v, dt) }; return false }
            let lane = if x < 0. { -0.9 } else { 0.9 }; if dz.abs() < 0.25 || self.x * x > 0. && self.x.abs() > 1.35 && dz.abs() < 3. { self.walk(x.signum() * 10., LANE, v, dt) } else if self.x.abs() > 1.35 { self.walk(lane, self.z, v, dt) } else { self.walk(self.x.clamp(-1.2, 1.2), LANE, v, dt) }; return false
        }
        if here && there && self.x * x > 0. { return self.walk(x, z, v, dt) }
        if self.z > 9.6 && z < 9.6 { if (self.x - 6.9).abs() > 0.12 { self.walk(6.9, self.z, v, dt) } else { self.walk(6.9, 8.8, v, dt) }; return false }
        let lane = if x + self.x * 0.2 < 0. { -0.9 } else { 0.9 };
        // Knapp neben dem Weg schräg zurück, sonst kippt die Wegwahl bei jedem Ausweichen
        if (z - self.z).abs() > 3. { if self.x.abs() > 1.2 && self.x.abs() < 1.9 { self.walk(self.x.signum() * 1.1, self.z + (z - self.z).signum(), v, dt) } else if self.x.abs() > 1.35 { self.walk(lane, self.z, v, dt) } else { self.walk(self.x.clamp(-1.2, 1.2), z, v, dt) }; false } else { self.walk(x, z, v, dt) }
    }
    pub fn take(&mut self, item: u8, from: P) { self.carry.push(Carried { item, from, t: 0., gold: false, b: 0 }) }
    pub fn animate(&mut self, dt: f32) { self.spd += (self.mv - self.spd) * (dt * 13.).min(1.); self.ph += dt * self.spd * 2.75; self.lean += (self.spd * 0.04 - self.lean) * (dt * 5.).min(1.); self.reach = (self.reach - dt * 4.).max(0.); for c in &mut self.carry { c.t = (c.t + dt * 4.2).min(1.) } }
}

impl Game {
    pub fn new(seed: u32) -> Self {
        let rng = Rng(seed | 1);
        let sites = SITES.iter().map(|_| {
            SiteState { open: false, pop: 1., plants: vec![], out: 0, inp: [0; 3], t: 0., lvl: 0, paid: 0., animals: vec![] }
        }).collect();
        let look = Look { skin: col(0xf8c9a4), shirt: col(0xf4664f), pants: col(0x3b6cc9), hair: col(0x8a4f2a), style: 0, hat: 1, hatc: [1.; 3], kind: 0, bag: false, size: 1. };
        let mut g = Game { rng, t: 0., money: 0., earned: 0., played: 0., gear: [0; 3], open: [false; UNLOCKS.len()], paid: [0.; UNLOCKS.len()], zone: 0, stand: 0, stand_pop: 1., sites, player: Actor::new(-1.2, 6.8, look), helpers: vec![], hired: false, cashier: None, cust: vec![], belts: vec![], things: vec![], straw: vec![], stores: vec![], side: [false; 2],
            stock: [0; ITEMS], cash: 0., fly: vec![], sparks: vec![], floats: vec![], events: vec![], ids: 1, input: [0.; 2], building: false, dirty: true, tcut: 0., tdrop: 0., tcash: 0., tpay: 0., spawn_cd: 0., fun: Fun::new(), level: [0; ITEMS], fame: 0, truck: false, order: None, next_order: 2., truck_mode: T_SELF, driver: None, shop: 0, crate_lvl: 0, visit: 0 };
        for s in 0..SITES.len() { g.fill_site(s) } for p in &mut g.sites[0].plants { p.g = if p.rot.fract().abs() < 0.8 { 1. } else { 0.5 } }
        g.unlock(0, true); g.stock[0] = 2; g.fill_queue(); g
    }
    pub fn fill_queue(&mut self) { self.cust.clear(); for s in 0..SPOTS[self.stand as usize].len() { for j in 0..2 { self.spawn(s, Some(j)) } } }

    pub fn available(&self, i: usize) -> bool { !self.open[i] && UNLOCKS[i].needs.iter().all(|&n| self.open[n]) }
    /// Hat dieser Ausbau ein Feld am Boden? Der Laden nicht, zu ihm wird der Stand selbst (siehe `next_stand`).
    pub fn plot(&self, i: usize) -> bool { self.available(i) && !matches!(UNLOCKS[i].gives, Gives::Stand(k) if k >= SHOP) }
    /// Nächster Ausbau des Stands, auch wenn dafür noch Land fehlt.
    pub fn next_stand(&self) -> Option<usize> { (0..UNLOCKS.len()).find(|&i| UNLOCKS[i].gives == Gives::Stand(self.stand + 1)) }
    pub fn buy_stand(&mut self) -> bool { let Some(i) = self.next_stand().filter(|&i| self.available(i)) else { return false }; let c = UNLOCKS[i].price as f64 - self.paid[i] as f64; if self.money < c { return false } self.money -= c; self.paid[i] = UNLOCKS[i].price as f32; self.unlock(i, false); let w = self.stand_w(); self.burst(0., COUNTER_Z, w, 30); true }
    pub fn unlock(&mut self, i: usize, quiet: bool) {
        if self.open[i] { return } self.open[i] = true; let u = &UNLOCKS[i];
        match u.gives {
            Gives::Site(s) => { self.sites[s].open = true; self.sites[s].pop = if quiet { 1. } else { 0. }; let g = &mut self.sites[s]; if !quiet { for p in &mut g.plants { p.g = p.g.min(0.85) } } self.relink() }
            Gives::Helper => { self.hired = true; if !quiet { self.hire(0) } }
            Gives::Cashier => { let mut l = self.random_look(); l.kind = 2; l.hat = 2; l.hatc = col(0x1c9c97); l.shirt = col(0xfffaf0); self.cashier = Some(Actor::new(self.pallet_x() - 1.2, 9., l)) }
            Gives::Stand(k) => { self.stand = k; self.stand_pop = if quiet { 1. } else { 0. }; if !quiet { for c in &mut self.cust { c.spot = c.spot.min(SPOTS[k as usize].len() - 1) } } self.relink() }
            Gives::Zone(k) => { self.zone = self.zone.max(k); }
            Gives::Side(k) => self.side[k] = true,
            Gives::Truck => { self.truck = true; self.next_order = 1.5 }
        }
        self.dirty = true;
        if !quiet { self.events.push(EV_UNLOCK); if !matches!(u.gives, Gives::Stand(k) if k >= SHOP) { self.burst(u.x, u.z, u.w.min(5.), 22) } if let Gives::Side(k) = u.gives { for i in 0..4 { self.burst(SIDE[k] * (10. + i as f32 * 2.6), LANE, 4., 10) } } }
    }
    pub fn burst(&mut self, x: f32, z: f32, w: f32, n: usize) { for i in 0..n { let a = i as f32 / n as f32 * 6.283; let k = self.rng.r(1., 2.6); let star = i % 3 == 0; let v = if star { [a.sin() * k, self.rng.r(3.5, 5.5), a.cos() * k] } else { [a.sin() * k, self.rng.r(0.4, 1.2), a.cos() * k] }; self.sparks.push(Spark { mesh: if star { crate::mesh::STAR } else { crate::mesh::PUFF }, p: [x + a.sin() * w * 0.4, 0.3, z + a.cos() * w * 0.35], v, t: 0., life: self.rng.r(0.6, 1.1), s: self.rng.r(0.8, 1.9) }) } }

    pub fn random_look(&mut self) -> Look {
        let r = &mut self.rng; const S: [u32; 5] = [0xfad2ae, 0xf0b88c, 0xcf8f62, 0x9c6240, 0x6d432d]; const H: [u32; 7] = [0x3a2720, 0x5d3825, 0x9a5a2c, 0xe3b04e, 0xc4552e, 0xd9d4cc, 0x26222b]; const C: [u32; 9] = [0x6d8ff2, 0xf79ab7, 0xffcf52, 0x63c5b4, 0xfffaf0, 0xb18cea, 0xf4664f, 0x8fcb62, 0x4bb3e0]; const P_: [u32; 6] = [0x44527a, 0x80604c, 0x3a766f, 0xb95a70, 0xe8dcc4, 0x5a5f73];
        Look { skin: col(S[r.n(5)]), shirt: col(C[r.n(9)]), pants: col(P_[r.n(6)]), hair: col(H[r.n(7)]), style: r.n(5) as u8, hat: if r.f() < 0.22 { 2 + r.n(2) as u8 } else { 0 }, hatc: col(C[r.n(9)]), kind: 3 + r.n(3) as u8, bag: r.f() < 0.4, size: r.r(0.93, 1.06) }
    }
    pub fn hire(&mut self, level: u8) { let mut l = self.random_look(); l.kind = 1; l.hat = 2; l.hatc = col(0xffc531); l.pants = col(0x5f7450); let job = self.free_job(); self.helpers.push(Helper { a: Actor::new(-7.2, 8.4, l), job, level, full: false, fetch: 255, to: Drop::None, src: SRC_NONE, plant: None, berth: None, firm: false }) }
    fn free_job(&self) -> u8 { (0..SITES.len()).filter(|&i| self.sites[i].open).min_by_key(|&i| self.helpers.iter().filter(|h| h.job as usize == i).count() * 10 + self.belts.iter().filter(|b| b.src == Some(i)).count() * 10).unwrap_or(0) as u8 }

    /// So viel von einer Ware liegt am Stand, bevor niemand mehr nachlegt.
    pub fn stock_cap(&self) -> u32 { 20 + 4 * self.stand as u32 }
    /// Vorrat am Stand und in allen Kisten.
    pub fn total(&self, item: u8) -> u32 { self.stock[item as usize] + self.stores.iter().map(|c| c.have[item as usize]).sum::<u32>() }
    pub fn stand_w(&self) -> f32 { STAND_W[self.stand as usize] }
    pub fn pallet_x(&self) -> f32 { self.stand_w() / 2. + 1.55 }
    /// Der Kompost steht links neben dem Stand und nimmt Ware, die am Stand keinen Platz mehr hat.
    pub fn compost(&self) -> (f32, f32) { (-self.stand_w() / 2. - 1.25, 10.3) }
    /// Kein Platz mehr am Stand für diese Ware?
    pub fn stand_full(&self, item: u8) -> bool { self.stock[item as usize] + self.incoming(item) >= self.stock_cap() }
    /// Was eine Ware gerade einbringt, ohne den Zuschlag durch den Ruf.
    pub fn worth(&self, item: u8) -> f64 { price(item, self.level[item as usize]) }
    /// Ruf bringt 2 % je Punkt, ab 50 noch 1 %.
    pub fn fame_bonus(&self) -> f64 { let f = self.fame as f64; 0.02 * f.min(50.) + 0.01 * (f - 50.).max(0.) }
    /// Der Laden bringt 5 % je Ausbau und 5 % je Einrichtungsstufe.
    pub fn shop_bonus(&self) -> f64 { 1. + 0.05 * (self.stand.saturating_sub(SHOP - 1) as f64 + self.shop as f64) }
    pub fn crates(&self) -> usize { self.things.iter().filter(|t| t.0.kind == CRATE_K).count() }
    /// Zuschlag auf alles: Laden, Ruf und 10 % je Vorteil „Stammkundschaft“.
    pub fn bonus(&self) -> f64 { self.shop_bonus() * (1. + self.fame_bonus()) * (1. + 0.1 * self.fun.perks[P_PRICE] as f64) }
    /// Geldmenge, die als ein Schein auf der Palette liegt.
    pub fn note(&self) -> f64 { (self.types().iter().map(|&t| self.worth(t)).fold(0., f64::max) * self.bonus() * 0.5).max(8.) }
    /// Wie viel davon der Lieferwagen noch braucht.
    pub fn truck_need(&self, item: u8) -> u32 { if self.truck_mode != T_SELF { return 0 } self.order.as_ref().filter(|o| o.phase == 1).and_then(|o| o.want.iter().find(|w| w.0 == item)).map_or(0, |w| w.1 - w.2) }
    /// Belegte Plätze im Korb. Gold und Auftragsware zählen nicht mit.
    pub fn load_n(&self) -> usize { let c = &self.player.carry; let mine: usize = self.order.as_ref().filter(|o| o.phase == 1 && self.truck_mode == T_SELF).map_or(0, |o| o.want.iter().map(|w| (w.1 - w.2).min(c.iter().filter(|c| c.item == w.0 && !c.gold).count() as u32) as usize).sum()); c.iter().filter(|c| !c.gold).count().saturating_sub(mine) }
    fn carried(&self, item: u8) -> u32 { self.player.carry.iter().filter(|c| c.item == item).count() as u32 }
    /// Bleibt im Korb, weil es zum angenommenen Auftrag gehört.
    fn reserved(&self, item: u8) -> bool { let n = self.truck_need(item); n > 0 && self.carried(item) <= n }
    /// So viel lassen Helfer und Bänder auf einer Ablage für den Auftrag liegen.
    fn spare(&self, item: u8) -> u32 { self.truck_need(item).saturating_sub(self.carried(item)) }
    /// Offene Maschine, die diese Ware verarbeitet.
    fn eaten(&self, item: u8, room: bool) -> bool { (0..SITES.len()).any(|s| self.sites[s].open && slot_of(s, item).is_some_and(|k| !room || self.sites[s].inp[k] < IN_CAP)) }
    /// Für Helfer: Braucht gerade niemand mehr etwas davon?
    fn enough(&self, k: usize, item: u8) -> bool { self.stock[item as usize] + self.incoming(item) + self.heading(k, |t| t == Drop::Stand, item) >= self.stock_cap() && !self.eaten(item, true) && self.store_near(0., 0., |c| c.have[item as usize] < self.crate_cap()).is_none() }
    /// Nächste Kiste, auf die `f` zutrifft.
    fn store_near(&self, x: f32, z: f32, f: impl Fn(&Store) -> bool) -> Option<usize> { (0..self.stores.len()).filter(|&i| f(&self.stores[i])).min_by(|&a, &b| { let d = |i: usize| d2(self.stores[i].x as f32, self.stores[i].z as f32, x, z); d(a).total_cmp(&d(b)) }) }
    /// So viel fasst jede Kiste von jeder Ware.
    pub fn crate_cap(&self) -> u32 { CRATE_CAP + CRATE_STEP * self.crate_lvl }
    /// Gleicht den Inhalt der Kisten mit den gebauten Kisten ab.
    pub fn sync_stores(&mut self) {
        let at: Vec<(i32, i32)> = self.things.iter().filter(|t| t.0.kind == CRATE_K).map(|t| (t.0.x, t.0.z)).collect(); if at.len() == self.stores.len() && at.iter().zip(&self.stores).all(|(a, c)| *a == (c.x, c.z)) { return }
        let mut old = std::mem::take(&mut self.stores); self.stores = at.into_iter().map(|a| old.iter().position(|c| (c.x, c.z) == a).map_or(Store { x: a.0, z: a.1, have: [0; ITEMS], cd: 0. }, |i| old.swap_remove(i))).collect();
        for c in old { for i in 0..ITEMS { self.stock[i] += c.have[i] } } self.relink()
    }
    /// Was andere Helfer als k gerade zu diesem Ziel tragen.
    fn heading(&self, k: usize, to: impl Fn(Drop) -> bool, it: u8) -> u32 { self.helpers.iter().enumerate().filter(|(j, h)| *j != k && h.full && to(h.to)).map(|(_, h)| h.a.carry.iter().filter(|c| c.item == it).count() as u32).sum() }
    /// Beste Ablage für Helfer k: eigene Maschine, sonst Maschinen und Stand im Wechsel nach Vorrat. Was andere schon hintragen, zählt mit, und für ein paar Stück muss Platz sein. Sonst läuft er vergeblich hin und her.
    fn drop_for(&self, k: usize, it: u8) -> Drop {
        let h = &self.helpers[k]; let (s, x, z) = (h.job as usize, h.a.x, h.a.z); let need = (h.a.carry.len() as u32).clamp(1, 3); let cap = self.crate_cap();
        let stock = self.stock[it as usize] + self.incoming(it) + self.heading(k, |t| t == Drop::Stand, it); let g = &self.sites[s]; let d = &SITES[s];
        let inp = |m: usize, q: usize| self.sites[m].inp[q] + self.heading(k, |t| t == Drop::Site(m), it); let held = |i: usize| { let c = &self.stores[i]; c.have[it as usize] + self.heading(k, |t| t == Drop::Crate(c.x, c.z), it) };
        if let Some(q) = slot_of(s, it) { if inp(s, q) + need <= IN_CAP || d.kind == Kind::Machine && g.out < 12 && self.fed(s) { return Drop::Site(s) } }
        let hungry = |most: u32| (0..SITES.len()).filter(|&m| self.sites[m].open).filter_map(|m| slot_of(m, it).map(|q| (inp(m, q), m))).filter(|q| q.0 < most).min().map(|q| Drop::Site(q.1));
        if stock >= 6 { if let Some(m) = hungry(14) { return m } }
        let at = |i: usize| Drop::Crate(self.stores[i].x, self.stores[i].z); let own = d.recipe.iter().any(|r| r.0 == it); if own || stock >= 6 { if let Some(i) = self.feed_crate(it, if own { self.top_most(it) } else { 14 }).filter(|&i| held(i) < cap) { return at(i) } }
        if stock + need <= self.stock_cap() { return Drop::Stand } if let Some(m) = hungry(IN_CAP + 1 - need) { return m }
        let near = (0..self.stores.len()).filter(|&i| held(i) + need <= cap).min_by(|&a, &b| { let d = |i: usize| d2(self.stores[i].x as f32, self.stores[i].z as f32, x, z); d(a).total_cmp(&d(b)) });
        if let Some(i) = near { at(i) } else if it != d.item && self.stand_full(it) { Drop::Compost } else { Drop::Stand }
    }
    fn load_truck(&mut self, item: u8, from: P) { if let Some(o) = &mut self.order { for w in &mut o.want { if w.0 == item { w.2 += 1 } } let to = [o.x - 0.7, 1.2, PARK.1]; self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to, t: 0., dur: 0.4, fx: Fx::None }) } }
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
            let mach = (0..SITES.len()).find(|&i| { let q = SITES[i].tin; self.sites[i].open && !SITES[i].recipe.is_empty() && (e.0 - q.0).abs() + (e.1 - q.1).abs() == 1 });
            let sink = if e.1 >= 8 && (e.0 as f32).abs() <= hw { Sink::Counter } else if let Some(m) = mach { Sink::Machine(m) } else if let Some(s) = ahead.into_iter().find_map(hit) { s } else if let Some(i) = self.stores.iter().position(|c| (c.x - e.0).abs() + (c.z - e.1).abs() == 1) { Sink::Crate(i) } else { Sink::Open };
            self.belts[k].stops = p.iter().enumerate().flat_map(|(t, q)| self.stores.iter().enumerate().filter(move |(_, c)| (c.x - q.0).abs() + (c.z - q.1).abs() == 1).map(move |(i, _)| (t as f32, i))).filter(|s| sink != Sink::Crate(s.1)).collect();
            self.belts[k].src = src; self.belts[k].sink = sink;
        }
    }
    /// Ist ein Feld frei zum Bauen?
    pub fn free_cell(&self, x: i32, z: i32) -> bool {
        let (fx, fz) = (x as f32, z as f32); if x.abs() > 9 { if !self.on_side(fx, fz, 0.5) || DECO.iter().any(|d| d2(fx, fz, d.0, d.1) < (d.2 + 0.4).powi(2)) { return false } } else if z > 9 || fz - 0.5 < NORTH[self.zone as usize] || (x <= -7 && z >= 8) || (x >= 7 && z >= 8) { return false }
        for s in &SITES { let m = if s.kind == Kind::Machine { 0.1 } else { 0.42 }; if (fx - s.x).abs() < s.w / 2. + m && (fz - s.z).abs() < s.d / 2. + m { return false } if s.tray == (x, z) || s.tin == (x, z) { return false } }
        !self.things.iter().any(|t| t.0.x == x && t.0.z == z) && !self.on_belt(x, z) && !self.on_pen_plot(fx, fz)
    }
    /// Liegt der Punkt auf einer gekauften Seitenwiese, mit Abstand m zum Rand?
    pub fn on_side(&self, x: f32, z: f32, m: f32) -> bool { (0..2).any(|k| self.side[k] && { let q = x * SIDE[k]; q > SIDE_X.0 - 0.9 && q < SIDE_X.1 - m && z > SIDE_Z.0 + m && z < SIDE_Z.1 - m }) }
    /// Preis eines Bauteils. Jede weitere Vogelscheuche kostet das Dreifache, jede weitere Kiste das Doppelte.
    pub fn tool_cost(&self, k: u8) -> u32 { if k == SCARE { 800 * 3u32.pow(self.scares() as u32) } else if k == CRATE_K { 150 * 2u32.pow(self.crates().min(CRATE_MAX) as u32) } else { TOOL_COST[k as usize] } }
    /// Von dieser Sorte steht schon die Höchstzahl?
    pub fn tool_max(&self, k: u8) -> bool { k == SCARE && self.scares() >= SCARE_MAX || k == CRATE_K && self.crates() >= CRATE_MAX }
    pub fn scares(&self) -> usize { self.things.iter().filter(|t| t.0.kind == SCARE).count().min(SCARE_MAX) }
    /// Vogelscheuchen gibt es mit dem ersten zusätzlichen Land.
    pub fn scare_open(&self) -> bool { self.open[7] }
    pub fn on_belt(&self, x: i32, z: i32) -> bool { self.belts.iter().any(|b| b.path.contains(&(x, z))) }
    pub fn add_belt(&mut self, path: Vec<(i32, i32)>, quiet: bool) { self.belts.push(Belt::new(path, if quiet { 1. } else { 0. })); self.relink(); self.dirty = true; if !quiet { self.events.push(EV_BUILD) } }
    /// Reisst ab, was auf dem Feld steht, und gibt den Erlös zurück.
    pub fn remove_at(&mut self, x: i32, z: i32) -> u32 {
        let back = if let Some(i) = self.things.iter().position(|t| t.0.x == x && t.0.z == z) { let k = self.things.remove(i).0.kind; self.tool_cost(k) } else if let Some(i) = self.belts.iter().position(|b| b.path.contains(&(x, z))) { let b = self.belts.remove(i); b.path.len() as u32 * TOOL_COST[0] } else { 0 };
        if back > 0 { self.money += back as f64; self.sync_stores(); self.relink(); self.dirty = true; self.burst(x as f32, z as f32, 1., 8); self.events.push(EV_BUILD) } back
    }
    /// Wohin die Ware am Ende einer Kette von Bändern gelangt.
    fn goes_to(&self, k: usize) -> Sink { let mut s = self.belts[k].sink; for _ in 0..self.belts.len() { if let Sink::Belt(o, _) = s { s = self.belts[o].sink } else { break } } s }
    /// Was am Ziel eines Bands von einer Ware schon liegt oder gerade hineinfliegt, und wie viel dort höchstens liegen soll.
    fn level_at(&self, goal: Sink, item: u8) -> (u32, u32) {
        match goal {
            Sink::Counter => (self.stock[item as usize] + self.incoming(item), self.stock_cap()),
            Sink::Machine(m) => slot_of(m, item).map_or((0, 0), |q| (self.sites[m].inp[q] + self.fly.iter().filter(|f| f.fx == Fx::In(m, q)).count() as u32, IN_CAP)),
            Sink::Crate(i) => (self.stores[i].have[item as usize], self.crate_cap()),
            _ => (0, u32::MAX / 2),
        }
    }
    /// Die Bänder hinter Band b, jeweils mit der Stelle, an der man darauf landet.
    fn chain(&self, b: &Belt) -> Vec<(usize, f32)> { let mut v = vec![]; let mut s = b.sink; while let Sink::Belt(o, at) = s { if v.len() >= self.belts.len() { break } v.push((o, at)); s = self.belts[o].sink } v }
    /// Bänder stauen sich nicht an vollen Zielen: Die Quelle legt nur auf, was hinten noch Platz hat, und Theke, Maschine und Kiste nehmen an, was schon unterwegs ist.
    fn step_belts(&mut self, dt: f32) {
        const V: f32 = 1.7; const GAP: f32 = 0.62; const LOW: u32 = 10;
        let goals: Vec<Sink> = (0..self.belts.len()).map(|k| self.goes_to(k)).collect(); for c in &mut self.stores { c.cd -= dt } self.feed_from_crates();
        for k in 0..self.belts.len() {
            let goal = goals[k]; let on_way = |g: &Game, item: u8| g.belts.iter().zip(&goals).filter(|q| *q.1 == goal).map(|q| q.0.items.iter().filter(|i| i.item == item).count()).sum::<usize>() as u32;
            // Quelle: zählt den freien Platz in Kisten am Weg mit
            let mut put = None;
            if let (Some(s), true) = (self.belts[k].src, self.belts[k].cd < dt && self.belts[k].items.iter().all(|i| i.t > 0.35)) {
                let it = SITES[s].item; let room = |b: &Belt, at: f32| b.stops.iter().filter(|q| q.0 >= at).map(|q| self.crate_cap().saturating_sub(self.stores[q.1].have[it as usize])).sum::<u32>();
                let (have, most) = self.level_at(goal, it); let more = room(&self.belts[k], 0.) + self.chain(&self.belts[k]).iter().map(|&(o, at)| room(&self.belts[o], at)).sum::<u32>(); if have + on_way(self, it) < most + more { put = Some(s) }
            }
            // Kisten legen wieder auf, was am Ziel knapp wird. Beginnt das Band an der Kiste, leert es sie.
            for n in 0..self.belts[k].stops.len() {
                let (at, i) = self.belts[k].stops[n]; if matches!(goal, Sink::Open | Sink::Crate(_)) || self.stores[i].cd > 0. || self.belts[k].items.iter().any(|q| (q.t - at).abs() < GAP) { continue }
                let relay = at == 0. && self.belts[k].src.is_none(); let pick = (0..ITEMS as u8).filter(|&it| self.stores[i].have[it as usize] > 0).map(|it| { let (have, most) = self.level_at(goal, it); (have + on_way(self, it), it, if relay { most } else { most.min(LOW) }) }).filter(|q| q.0 < q.2).min();
                if let Some((_, item, _)) = pick { let c = &mut self.stores[i]; c.have[item as usize] -= 1; c.cd = 0.5; let from = [c.x as f32, 0.75, c.z as f32]; self.belts[k].items.push(BeltItem { t: at, item, air: 1., from }) }
            }
            let mut b = std::mem::replace(&mut self.belts[k], Belt::new(vec![], 1.));
            b.pop = (b.pop + dt * 2.).min(1.); b.cd -= dt; b.arm = (b.arm - dt * 1.6).max(0.); b.gate = b.gate.map(|g| (g.0, g.1 - dt)).filter(|g| g.1 > 0.);
            if let Some(s) = put {
                let d = &SITES[s]; let (px, pz) = (b.path[0].0 as f32, b.path[0].1 as f32); let mut lay = |g: &mut Game, x: f32, y: f32, z: f32, cd: f32| { b.aim = (x - px).atan2(z - pz); b.arm = 1.; b.cd = cd; b.items.push(BeltItem { t: -0.75, item: d.item, air: 0., from: [0.; 3] }); g.fly.push(Fly { mesh: ITEM[d.item as usize].mesh, from: [x, y, z], to: [px, 0.4, pz], t: 0., dur: 0.42, fx: Fx::None }) };
                if d.kind == Kind::Bed { if let Some(i) = self.ripe(s, px, pz) { let p = &mut self.sites[s].plants[i]; p.g = 0.06; let (x, z) = (p.x, p.z); lay(self, x, 0.6, z, 1.05) } }
                else if self.sites[s].out > self.spare(d.item) { self.sites[s].out -= 1; let (tx, tz) = self.tray(s); lay(self, tx, 0.5, tz, 0.9) }
            }
            b.items.sort_by(|x, y| y.t.total_cmp(&x.t)); let end = b.path.len() as f32 - 1. + if let Sink::Belt(..) = b.sink { 0.6 } else { 0.25 }; let chain = self.chain(&b); let (mut lim, mut i, mut moved, mut held) = (end, 0, false, false);
            while i < b.items.len() {
                if let Some((at, _)) = b.gate { if b.items[i].t <= at - GAP + 0.02 { lim = lim.min(at - GAP) } }
                let was = b.items[i].t; let it = &mut b.items[i]; it.air = (it.air - dt * 3.2).max(0.); it.t = (it.t + dt * V).min(lim.max(it.t)); let (now, item) = (it.t, it.item); moved |= now > was + 1e-4;
                // Vorbei an einer Kiste: Was hinten zu viel wäre, kommt hinein
                if let Some(&(at, c)) = b.stops.iter().find(|q| was < q.0 && now >= q.0 && self.stores[q.1].have[item as usize] < self.crate_cap()) {
                    let (have, most) = self.level_at(goal, item); let ahead = b.items[..i].iter().filter(|q| q.item == item).count() + chain.iter().map(|&(o, from)| self.belts[o].items.iter().filter(|q| q.item == item && q.t > from).count()).sum::<usize>();
                    if goal != Sink::Open && have + ahead as u32 >= most { let q = b.path[at as usize]; let c = &mut self.stores[c]; c.have[item as usize] += 1; c.cd = c.cd.max(0.4); let to = [c.x as f32, 0.6, c.z as f32]; self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from: [q.0 as f32, 0.45, q.1 as f32], to, t: 0., dur: 0.35, fx: Fx::None }); b.items.remove(i); continue }
                }
                if now >= end - 1e-3 {
                    let e = b.path[b.path.len() - 1]; let from = [e.0 as f32, 0.45, e.1 as f32];
                    let done = match b.sink {
                        Sink::Counter => { let to = self.stock_pos(item); self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to, t: 0., dur: 0.35, fx: Fx::Stock(item) }); true }
                        Sink::Machine(m) => { if slot_of(m, item).is_some() { self.feed(m, item, from) } else { self.drop_compost(item, from) } true }
                        Sink::Crate(c) => { let c = &mut self.stores[c]; c.have[item as usize] += 1; let to = [c.x as f32, 0.6, c.z as f32]; self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to, t: 0., dur: 0.35, fx: Fx::None }); true }
                        Sink::Belt(o, at) if o != k => {
                            if self.belts[o].items.iter().all(|q| (q.t - at).abs() > 0.55) { self.belts[o].items.push(BeltItem { t: at, item, air: 0., from }); self.belts[o].gate = None; true }
                            else { // Reissverschluss: Knappes darf sofort dazwischen, anderes nach kurzem Warten
                                held = true; let next = self.belts[o].items.iter().filter(|q| q.t < at - 0.5).max_by(|x, y| x.t.total_cmp(&y.t)).map(|q| q.item); let rare = next.is_some_and(|n| self.level_at(goal, item).0 < self.level_at(goal, n).0);
                                if b.wait > if rare { 0. } else { 1.2 } && self.belts[o].gate.is_none_or(|g| g.0 == at) { self.belts[o].gate = Some((at, 0.1)) } false } }
                        _ => false };
                    if done { b.wait = 0.; b.items.remove(i); continue }
                }
                lim = b.items[i].t - GAP; i += 1;
            }
            b.wait = if held { b.wait + dt } else { 0. }; if moved || b.items.is_empty() { b.run = (b.run + dt * V) % 0.5 }
            self.belts[k] = b;
        }
    }

    /* ---- Ernte ---- */
    pub fn ripe(&self, s: usize, x: f32, z: f32) -> Option<usize> { self.sites[s].plants.iter().enumerate().filter(|p| p.1.g >= 1. && !p.1.gold).min_by(|a, b| d2(a.1.x, a.1.z, x, z).total_cmp(&d2(b.1.x, b.1.z, x, z))).map(|p| p.0) }
    /// Wie `ripe`, aber nur für die Spielfigur: Goldpflanzen zuerst.
    fn ripe_own(&self, s: usize, x: f32, z: f32, r: f32, room: bool) -> Option<usize> { self.sites[s].plants.iter().position(|p| p.gold && d2(p.x, p.z, x, z) < r * r).or_else(|| if room { self.ripe(s, x, z).filter(|&i| { let p = &self.sites[s].plants[i]; d2(p.x, p.z, x, z) < r * r }) } else { None }) }
    fn harvest(&mut self, s: usize, x: f32, z: f32, r: f32) -> Option<(u8, P)> { let i = self.ripe(s, x, z)?; let p = &mut self.sites[s].plants[i]; if d2(p.x, p.z, x, z) > r * r { return None } p.g = 0.06; let q = [p.x, 0.6, p.z]; let v = self.rng.r(-0.8, 0.8); self.sparks.push(Spark { mesh: crate::mesh::PUFF, p: [q[0], 0.3, q[2]], v: [v, 0.8, 0.4], t: 0., life: 0.4, s: 0.5 }); Some((SITES[s].item, q)) }
    pub fn drop_stock(&mut self, item: u8, from: P) { let to = self.stock_pos(item); self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to, t: 0., dur: 0.3, fx: Fx::Stock(item) }) }
    pub(crate) fn feed(&mut self, s: usize, item: u8, from: P) { if let Some(q) = slot_of(s, item) { let t = SITES[s].tin; self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to: [t.0 as f32 + (q as f32 - (SITES[s].recipe.len() - 1) as f32 / 2.) * 0.45, 0.5, t.1 as f32], t: 0., dur: 0.32, fx: Fx::In(s, q) }) } }
    fn drop_compost(&mut self, item: u8, from: P) { let (x, z) = self.compost(); self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from, to: [x, 0.75, z], t: 0., dur: 0.35, fx: Fx::Compost }) }
    fn incoming(&self, item: u8) -> u32 { self.fly.iter().filter(|f| f.fx == Fx::Stock(item)).count() as u32 }

    /* ---- Spieler ---- */
    pub fn solid(&self, x: f32, z: f32) -> bool {
        let n = NORTH[self.zone as usize]; if (!(-9.2..=9.2).contains(&x) || z < n + 0.5 || z > 13.8) && !self.on_side(x, z, 0.5) { return true } if x.abs() > 9.6 && DECO.iter().any(|d| d2(x, z, d.0, d.1) < (d.2 + 0.28).powi(2)) { return true }
        let r = 0.28; let inb = |cx: f32, cz: f32, w: f32, d: f32| (x - cx).abs() < w / 2. + r && (z - cz).abs() < d / 2. + r;
        if inb(0., COUNTER_Z + 0.05, self.stand_w() + 0.7, 1.05) || self.hired && inb(-8., 9.7, 1.5, 1.4) { return true } let c = self.compost(); if inb(c.0, c.1, 0.95, 0.85) { return true }
        SITES.iter().zip(&self.sites).any(|(d, s)| s.open && d.kind != Kind::Bed && (if d.item == FLOUR_ { d2(x, z, d.x, d.z) < 2.6 } else { inb(d.x, d.z, d.w, d.d) } || inb(d.tray.0 as f32, d.tray.1 as f32, 0.6, 0.6) || !d.recipe.is_empty() && inb(d.tin.0 as f32, d.tin.1 as f32, 0.6 * d.recipe.len() as f32, 0.6))) || self.things.iter().any(|t| t.0.kind == 1 && inb(t.0.x as f32, t.0.z as f32, 0.7, 0.7))
    }
    fn step_player(&mut self, dt: f32) {
        let v = self.pace(); let (ix, iz) = (self.input[0], self.input[1]); let l = ix.hypot(iz).min(1.);
        if l > 0.1 && !self.building {
            let (nx, nz) = (self.player.x + ix * v * dt, self.player.z + iz * v * dt); let stuck = self.solid(self.player.x, self.player.z);
            if stuck || !self.solid(nx, self.player.z) { self.player.x = nx } if stuck || !self.solid(self.player.x, nz) { self.player.z = nz }
            self.player.mv = v * l; self.player.turn(ix.atan2(iz), dt);
        } else { self.player.mv = 0. }
        if self.building { return }
        let (x, z) = (self.player.x, self.player.z); let room = self.room(); let rc = self.grab();
        self.tcut -= dt; self.tdrop -= dt; self.tcash -= dt; self.tpay -= dt;
        if self.tcut < 0. { let empty = self.load_n() < room; let quick = 0.1 / (1. + 0.12 * self.fun.stage as f32);
            let free = |g: &Self, item: u8| empty || g.spare(item) > 0;
            for s in 0..SITES.len() { let d = &SITES[s]; if !self.sites[s].open { continue }
                if d.kind == Kind::Bed { if (x - d.x).abs() > d.w / 2. + rc || (z - d.z).abs() > d.d / 2. + rc { continue }
                    if let Some(i) = self.ripe_own(s, x, z, rc, free(self, d.item)) { let p = &mut self.sites[s].plants[i]; let gold = p.gold; p.gold = false; p.g = 0.06; let q = [p.x, 0.6, p.z]; let v = self.rng.r(-0.8, 0.8); self.sparks.push(Spark { mesh: if gold { crate::mesh::STAR } else { crate::mesh::PUFF }, p: [q[0], 0.3, q[2]], v: [v, if gold { 4. } else { 0.8 }, 0.4], t: 0., life: 0.4, s: if gold { 1.6 } else { 0.5 } });
                        self.player.take(d.item, q); self.own_pick(d.item, gold, quick); break } }
                else { let (tx, tz) = self.tray(s); if free(self, d.item) && self.sites[s].out > 0 && d2(x, z, tx, tz) < 2.1 { self.sites[s].out -= 1; self.player.take(d.item, [tx, 0.6, tz]); self.own_pick(d.item, false, quick); break } } }
        }
        if self.tdrop < 0. && !self.player.carry.is_empty() {
            let near = (0..SITES.len()).find(|&s| self.sites[s].open && !SITES[s].recipe.is_empty() && d2(x, z, SITES[s].tin.0 as f32, SITES[s].tin.1 as f32) < 2.1);
            let food = near.and_then(|s| self.player.carry.iter().rposition(|c| !c.gold && !self.reserved(c.item) && slot_of(s, c.item).is_some_and(|k| self.sites[s].inp[k] < IN_CAP)).map(|i| (s, i)));
            let load = if d2(x, z, DOCK.0, DOCK.1) < 2.6 { self.player.carry.iter().rposition(|c| self.truck_need(c.item) > 0) } else { None };
            if let Some((s, i)) = food { let t = self.player.carry.remove(i).item; self.tdrop = 0.09; self.events.push(EV_DROP); self.swing(0.); self.feed(s, t, [x, 1.6, z]) }
            else if let Some(i) = load { let c = self.player.carry.remove(i); self.tdrop = 0.09; self.events.push(EV_DROP); self.swing(0.); self.load_truck(c.item, [x, 1.6, z]); if c.gold { let a = self.gold_value(c.item, c.b) * 1.5; self.pay_now(a, c.item) } }
            else if z > 8.1 && z < 9.9 && x.abs() < self.stand_w() / 2. + 0.5 {
                if let Some(i) = (0..self.player.carry.len()).rev().find(|&i| !self.reserved(self.player.carry[i].item)) { let c = self.player.carry.remove(i); let y = 1. + self.player.carry.len() as f32 * 0.2; self.hand_over(c, [x, y, z]); self.tdrop = 0.07; self.events.push(EV_DROP) }
            }
        }
        // Kiste: Überschuss hinein, heraus kommt, was am Stand oder im Auftrag fehlt
        // Futter: Wer welches mitbringt, lagert im Stehen ein, wer keines hat, bekommt es für hungrige Tiere heraus. Das gilt, bis man von der Kiste weggeht.
        if let Some(i) = self.store_near(x, z, |c| d2(c.x as f32, c.z as f32, x, z) < 2.1) { let at = [self.stores[i].x as f32, 0.6, self.stores[i].z as f32]; let still = self.player.mv == 0.;
            if self.visit == 0 { self.visit = if self.player.carry.iter().any(|c| !c.gold && is_feed(c.item) && !self.reserved(c.item)) { 1 } else { 2 } }
            let put = |it: u8| if self.is_fodder(it) { self.visit == 1 && (still || self.stand_full(it) && self.hungry(it) == 0) } else { self.stand_full(it) };
            if self.tdrop < 0. { if let Some(q) = self.player.carry.iter().rposition(|c| !c.gold && !self.reserved(c.item) && put(c.item) && self.stores[i].have[c.item as usize] < self.crate_cap()) { let item = self.player.carry.remove(q).item; self.stores[i].have[item as usize] += 1; self.tdrop = 0.08; self.events.push(EV_DROP); self.fly.push(Fly { mesh: ITEM[item as usize].mesh, from: [x, 1.6, z], to: at, t: 0., dur: 0.3, fx: Fx::None }) } }
            if self.tcut < 0. { let free = self.load_n() < room; let need = |it: u8| self.visit == 2 && self.hungry(it) > self.carried(it); let short = |it: u8| self.spare(it) > 0 || free && (need(it) || (self.visit == 2 || !self.is_fodder(it)) && self.stock[it as usize] + self.carried(it) < 12);
                if let Some(item) = (0..ITEMS as u8).filter(|&it| self.stores[i].have[it as usize] > 0 && short(it)).min_by_key(|&it| (!need(it), self.stock[it as usize] + self.carried(it))) { self.stores[i].have[item as usize] -= 1; self.player.take(item, at); self.player.reach = 1.; self.tcut = 0.09; self.events.push(EV_PICK) } }
        } else { self.visit = 0 }
        let px = self.pallet_x(); if self.cash > 0. && self.tcash < 0. && d2(x, z, px, 10.2) < 3.2 { self.tcash = 0.045; let a = (self.cash / 14.).floor().max((self.note() * 0.6).floor()).min(self.cash); self.cash -= a; self.fly.push(Fly { mesh: crate::mesh::BILL, from: [px, 0.7, 10.2], to: [x, 0.9, z], t: 0., dur: 0.25, fx: Fx::Money(a) }) }
        if self.player.mv == 0. && self.money > 0. { if let Some(u) = self.plots().into_iter().find(|u| (x - u.x).abs() <= u.w / 2. - 0.1 && (z - u.z).abs() <= u.d / 2. - 0.1).filter(|u| self.money >= 1. || self.money >= u.price - u.paid - 0.5) {
            let a = (u.price * dt as f64 / 1.3).max(20. * dt as f64).min(u.price - u.paid).min(self.money);
            if self.tpay < 0. { self.tpay = 0.07; let (ox, oz) = (self.rng.r(-0.5, 0.5), self.rng.r(-0.5, 0.5)); self.fly.push(Fly { mesh: crate::mesh::COIN, from: [x, 1.1, z], to: [x + ox, 0.05, z + oz], t: 0., dur: 0.3, fx: Fx::None }); self.events.push(EV_PAY) }
            self.pay_plot(&u, a) } }
    }

    /// Nach jedem eigenen Handgriff: Schwung, Ziele, Gold.
    fn own_pick(&mut self, item: u8, gold: bool, quick: f32) {
        self.swing(if gold { 6. } else { 1. }); let b = self.fun.stage; if let Some(c) = self.player.carry.last_mut() { c.b = b; c.gold = gold } self.player.reach = 1.; self.tcut = quick; if self.visit == 2 && !gold && is_feed(item) { self.visit = 1 } self.events.push(if gold { EV_GOLD } else { EV_PICK }); self.count(G_PICK, item, 1); if gold { self.count(G_GOLD, 0, 1) }
    }

    /* ---- Helfer ---- */
    /// Freier Stehplatz vor einem Ziel: nebeneinander, dann in zweiter und dritter Reihe. away: Richtung vom Ziel weg. Der Platz bleibt, bis das Ziel wechselt.
    fn berth(&mut self, k: usize, x: f32, z: f32, away: f32) -> (f32, f32) {
        if let Some(b) = self.helpers[k].berth.filter(|b| (b[0] - x).abs() + (b[1] - z).abs() < 0.3) { return (b[2], b[3]) }
        let mut taken: Vec<(f32, f32)> = self.helpers.iter().enumerate().filter(|q| q.0 != k).filter_map(|q| q.1.berth.map(|b| (b[2], b[3]))).collect(); if self.cashier.is_some() { taken.push((self.pallet_x() - 1.15, 9.05)) }
        let mut at = (x, z); 'find: for row in 0..4 { for i in [0i32, 1, -1, 2, -2] { let q = (x + i as f32 * 0.6, z + row as f32 * 0.6 * away); if taken.iter().all(|t| d2(t.0, t.1, q.0, q.1) >= GAP * GAP) { at = q; break 'find } } }
        self.helpers[k].berth = Some([x, z, at.0, at.1]); at
    }
    /// Wie viele Stück dieser Zutat andere Helfer von Standort s schon holen oder bringen.
    fn fetching(&self, k: usize, s: usize, q: usize) -> u32 { let it = SITES[s].recipe[q].0; self.helpers.iter().enumerate().filter(|(j, h)| *j != k && h.job as usize == s && if h.full { h.to == Drop::Site(s) } else { h.src != SRC_NONE && h.fetch as usize == q }).map(|(_, h)| if h.full { h.a.carry.iter().filter(|c| c.item == it).count() as u32 } else { 5 + h.level as u32 * 2 }).sum() }
    /// Reife Pflanze für Helfer k: Er bleibt bei seiner, andere lassen sie ihm.
    fn own_plant(&mut self, k: usize, s: usize) -> Option<(f32, f32)> {
        let good = |p: &Plant| p.g >= 1. && !p.gold; let (x, z) = (self.helpers[k].a.x, self.helpers[k].a.z); let ps = &self.sites[s].plants;
        let mine = self.helpers[k].plant.filter(|q| q.0 == s && ps.get(q.1).is_some_and(good)).map(|q| q.1).or_else(|| {
            let taken: Vec<(f32, f32)> = self.helpers.iter().enumerate().filter(|q| q.0 != k).filter_map(|q| q.1.plant.filter(|p| p.0 == s).and_then(|p| ps.get(p.1)).map(|p| (p.x, p.z))).collect();
            ps.iter().enumerate().filter(|q| good(q.1) && taken.iter().all(|t| d2(t.0, t.1, q.1.x, q.1.z) > 0.64)).min_by(|a, b| d2(a.1.x, a.1.z, x, z).total_cmp(&d2(b.1.x, b.1.z, x, z))).map(|q| q.0) });
        self.helpers[k].plant = mine.map(|i| (s, i)); mine.map(|i| (ps[i].x, ps[i].z))
    }
    fn step_helpers(&mut self, dt: f32) {
        for k in 0..self.helpers.len() { let h = &mut self.helpers[k]; h.firm = false; let (berth, plant) = (h.berth, h.plant); self.step_helper(k, dt); let h = &mut self.helpers[k]; if !h.firm && h.berth == berth && h.a.mv == 0. { h.berth = None } if h.full || h.plant == plant && h.a.mv == 0. && plant.is_some_and(|p| self.sites[p.0].plants.get(p.1).is_none_or(|p| p.g < 1.)) { h.plant = None } }
        self.spread(dt);
        let px = self.pallet_x() - 1.15; let (cash, note) = (self.cash, self.note().floor()); if let Some(c) = &mut self.cashier { c.walk(px, 9.05, 1.6, dt); if c.mv == 0. { c.turn(0., dt) } c.cd -= dt; if cash >= 1. && c.cd < 0. && c.mv == 0. { c.cd = 0.14; c.reach = 1.; let a = (cash / 6.).ceil().max(note).min(cash); self.cash -= a; let p = [c.x, 1., c.z]; self.fly.push(Fly { mesh: crate::mesh::BILL, from: [px + 1.15, 0.7, 10.2], to: p, t: 0., dur: 0.3, fx: Fx::Money(a) }) } }
    }
    /// Helfer weichen einander aus. Wer an seinem Platz steht, bleibt stehen. Der Schub ist schwächer als der Schritt, darum kommt jeder vorbei.
    fn spread(&mut self, dt: f32) {
        for k in 1..self.helpers.len() { for j in 0..k {
            let (a, b) = (&self.helpers[j], &self.helpers[k]); let (dx, dz) = (b.a.x - a.a.x, b.a.z - a.a.z); let d = dx.hypot(dz); if d >= GAP || a.firm && b.firm { continue }
            // Genau aufeinander: Die Nummer entscheidet über die Richtung
            let (ux, uz) = if d > 0.02 { (dx / d, dz / d) } else { let w = (j * 5 + k * 3) as f32; (w.sin(), w.cos()) }; let p = ((GAP - d) * 5.).min(1.4) * dt; let (wa, wb) = if a.firm { (0., 1.) } else if b.firm { (1., 0.) } else { (0.5, 0.5) };
            // Beim Gehen auch zur Seite, damit zwei Entgegenkommende sich nicht aufhalten
            let q = if a.a.mv > 0. || b.a.mv > 0. { p } else { 0. }; let (sx, sz) = (ux * p - uz * q, uz * p + ux * q);
            let h = &mut self.helpers[j].a; h.x -= sx * wa; h.z -= sz * wa; let h = &mut self.helpers[k].a; h.x += sx * wb; h.z += sz * wb;
        } }
    }
    fn step_helper(&mut self, k: usize, dt: f32) {
        let (lv, job) = (self.helpers[k].level, self.helpers[k].job); let v = (2.3 + lv as f32 * 0.45) * (1. + 0.06 * self.perk(P_HELPER)); let room = 5 + lv as usize * 2;
        self.helpers[k].a.cd -= dt; let ready = self.helpers[k].a.cd < 0.; let (x, z) = (self.helpers[k].a.x, self.helpers[k].a.z); let n = self.helpers[k].a.carry.len();
        if job as usize >= SITES.len() || !self.sites[job as usize].open { self.go(k, -6.6 + (k % 4) as f32 * 0.8, 8.2, -1., v, dt); return }
        let s = job as usize; let d = &SITES[s];
        // Voll beladen: Ziel wählen, hingehen, abladen. Geht dort nichts mehr, wird neu gewählt.
        if self.helpers[k].full {
            self.helpers[k].src = SRC_NONE; let it = self.helpers[k].a.carry.last().map(|c| c.item).unwrap_or(d.item); if self.helpers[k].to == Drop::None { self.helpers[k].to = self.drop_for(k, it) } let to = self.helpers[k].to;
            let (tx, tz, away) = match to { Drop::Site(m) => (SITES[m].tin.0 as f32, SITES[m].tin.1 as f32 + 0.95, 1.), Drop::Compost => (self.compost().0, 9.3, -1.), Drop::Crate(x, z) => { let a = if z > 7 { -1. } else { 1. }; (x as f32, z as f32 + 0.9 * a, a) } _ => (self.slot(it), 9.05, -1.) };
            if self.go(k, tx, tz, away, v, dt) && ready { let from = [x, 1.2, z];
                let ok = match to { Drop::Site(m) => slot_of(m, it).is_some_and(|q| self.sites[m].inp[q] < IN_CAP), Drop::Compost => true, Drop::Crate(x, z) => self.stores.iter().any(|c| (c.x, c.z) == (x, z) && c.have[it as usize] < self.crate_cap()), _ => !self.stand_full(it) };
                if !ok { self.helpers[k].to = Drop::None; self.helpers[k].a.cd = 0.3; return }
                self.helpers[k].a.cd = 0.12; self.helpers[k].a.carry.pop(); match to { Drop::Site(m) => self.feed(m, it, from), Drop::Compost => self.drop_compost(it, from), Drop::Crate(x, z) => { if let Some(c) = self.stores.iter_mut().find(|c| (c.x, c.z) == (x, z)) { c.have[it as usize] += 1 } self.fly.push(Fly { mesh: ITEM[it as usize].mesh, from, to: [x as f32, 0.6, z as f32], t: 0., dur: 0.3, fx: Fx::None }) } _ => self.drop_stock(it, from) } }
            if self.helpers[k].a.carry.is_empty() { self.helpers[k].full = false; self.helpers[k].to = Drop::None } return
        }
        if n >= room { self.helpers[k].full = true; return }
        // Was holen? Einmal entschieden, bleibt es dabei, solange es dort etwas gibt.
        let mut from = s; let mach = !d.recipe.is_empty(); let src = self.helpers[k].src; let has = |g: &Game, src: u8, it: u8| match src { SRC_SITE => g.source(it).is_some(), SRC_CRATE => g.stores.iter().any(|c| c.have[it as usize] > 0), SRC_STAND => g.stock[it as usize] >= 4, _ => false };
        // Maschinen: zuerst die Zutat holen, die am ehesten ausgeht
        if mach && n == 0 { let q = self.helpers[k].fetch as usize; let keep = src != SRC_NONE && if q < d.recipe.len() { has(self, src, d.recipe[q].0) && self.sites[s].inp[q] < IN_CAP - 3 } else { self.sites[s].out > 0 };
            if !keep { let g = &self.sites[s]; let inp = |q: usize| g.inp[q] + self.fetching(k, s, q); let f = if g.out >= 4 { 255 } else { (0..d.recipe.len()).filter(|&q| inp(q) < 14 && (self.total(d.recipe[q].0) >= 4 || self.source(d.recipe[q].0).is_some())).min_by_key(|&q| inp(q) / d.recipe[q].1).or_else(|| self.top_up(s).then_some(0)).map_or(255, |q| q as u8) }; let h = &mut self.helpers[k]; h.fetch = f; h.src = SRC_NONE } }
        let fetch = self.helpers[k].fetch as usize;
        if mach && fetch < d.recipe.len() { let it = d.recipe[fetch].0; let low = self.sites[s].inp[fetch] < 14; if n > 0 && n as u32 + self.sites[s].inp[fetch] >= IN_CAP && !self.top_up(s) { self.helpers[k].full = true; return }
            let mut src = self.helpers[k].src; if !has(self, src, it) { if n >= 3 { self.helpers[k].full = true; return } src = if self.source(it).is_some() { SRC_SITE } else if low && has(self, SRC_CRATE, it) { SRC_CRATE } else if low && self.stock[it as usize] >= 4 { SRC_STAND } else { SRC_NONE }; self.helpers[k].src = src }
            match src { SRC_SITE => from = self.source(it).unwrap_or(s), SRC_CRATE => { self.from_store(k, it, v, dt); return }
                SRC_STAND => { let tx = self.slot(it); if self.go(k, tx, 9.05, -1., v, dt) && ready { self.stock[it as usize] -= 1; let p = self.stock_pos(it); let a = &mut self.helpers[k].a; a.take(it, p); a.cd = 0.15 } return }
                _ => { if n > 0 { self.helpers[k].full = true; self.helpers[k].a.mv = 0. } else { self.rest(k, s, v, dt) } return } } }
        else if n == 0 && self.enough(k, d.item) { self.helpers[k].src = SRC_NONE; self.rest(k, s, v, dt); return }
        else if !mach {
            // Nichts zu ernten und der Stand wird leer: aus der Kiste nachlegen
            if src == SRC_CRATE && !has(self, src, d.item) { let h = &mut self.helpers[k]; h.src = SRC_NONE; if n > 0 { h.full = true; return } }
            if self.helpers[k].src == SRC_NONE && self.stock[d.item as usize] + self.incoming(d.item) + self.heading(k, |t| t == Drop::Stand, d.item) < 8 && self.source(d.item).is_none() && has(self, SRC_CRATE, d.item) { self.helpers[k].src = SRC_CRATE }
            if self.helpers[k].src == SRC_CRATE { self.from_store(k, d.item, v, dt); return }
        } else if self.sites[s].out > 0 { self.helpers[k].src = SRC_SITE }
        if SITES[from].kind == Kind::Bed {
            if let Some((px, pz)) = self.own_plant(k, from) {
                if d2(px, pz, x, z) > 0.62 { self.helpers[k].a.route(px, pz, v, dt); } else { self.helpers[k].a.mv = 0. }
                if ready { if let Some((it, p)) = self.harvest(from, x, z, 0.9) { let a = &mut self.helpers[k].a; a.take(it, p); a.reach = 1.; a.cd = 0.42 - lv as f32 * 0.06 } }
            } else if n > 1 { self.helpers[k].full = true } else { self.helpers[k].a.mv = 0.;
                // Die reifen Pflanzen gehören schon anderen Helfern: Zutat aus Kiste oder Stand holen statt zu warten
                if mach && from != s { let it = SITES[from].item; if self.sites[s].inp[fetch] < 14 { if has(self, SRC_CRATE, it) { self.helpers[k].src = SRC_CRATE } else if self.stock[it as usize] >= 4 { self.helpers[k].src = SRC_STAND } } } }
        } else { let (tx, tz) = self.tray(from); if self.go(k, tx + 0.3, tz + 0.95, 1., v, dt) { if self.sites[from].out > self.spare(SITES[from].item) { if ready { self.sites[from].out -= 1; let it = SITES[from].item; let a = &mut self.helpers[k].a; a.take(it, [tx, 0.6, tz]); a.cd = 0.25 } } else if n >= 3 || mach && n > 0 { self.helpers[k].full = true } } }
    }
    /// Nichts zu tun: am eigenen Standort warten, nicht hinter der Theke im Weg.
    fn rest(&mut self, k: usize, s: usize, v: f32, dt: f32) { let d = &SITES[s]; let (x, z) = if d.kind == Kind::Bed { (d.x, d.z + d.d / 2. + 0.3) } else { (d.tray.0 as f32 + 0.3, d.tray.1 as f32 + 0.95) }; self.go(k, x, z, 1., v, dt); }
    /// Helfer k geht an seinen Platz vor dem Ziel und dreht sich dort zu ihm. true, wenn er steht.
    fn go(&mut self, k: usize, x: f32, z: f32, away: f32, v: f32, dt: f32) -> bool { let (tx, tz) = self.berth(k, x, z, away); let h = &mut self.helpers[k]; let there = h.a.route(tx, tz, v, dt); h.firm = there; if there { h.a.turn(if away > 0. { std::f32::consts::PI } else { 0. }, dt) } there }

    /// Helfer k holt Ware aus der nächsten Kiste.
    fn from_store(&mut self, k: usize, it: u8, v: f32, dt: f32) {
        let (x, z) = (self.helpers[k].a.x, self.helpers[k].a.z); let Some(i) = self.store_near(x, z, |c| c.have[it as usize] > 0) else { return }; let (cx, cz) = (self.stores[i].x as f32, self.stores[i].z as f32); let s = if cz > 7. { -1. } else { 1. };
        if self.go(k, cx, cz + 0.9 * s, s, v, dt) { let a = &mut self.helpers[k].a; if a.cd < 0. { self.stores[i].have[it as usize] -= 1; a.take(it, [cx, 0.6, cz]); a.cd = 0.15 } }
    }
    /// Standort, an dem diese Ware gerade abholbereit ist.
    pub(crate) fn source(&self, item: u8) -> Option<usize> { (0..SITES.len()).filter(|&i| self.sites[i].open && SITES[i].item == item).map(|i| (self.sites[i].out as usize + self.sites[i].plants.iter().filter(|p| p.g >= 1. && !p.gold).count(), i)).filter(|q| q.0 > 0).max().map(|q| q.1) }

    /* ---- Lieferwagen ---- */
    fn step_truck(&mut self, dt: f32) {
        if !self.truck { return } if self.truck_mode == T_DRIVER { self.step_driver(dt) } let Some(mut o) = self.order.take() else { if self.truck_mode == T_OFF { return } self.next_order -= dt; if self.next_order < 0. { self.order = Some(Order { want: vec![], x: if self.side[1] { -38. } else { -26. }, phase: 0, t: 0., pay: 0., fame: 0, time: 0., left: 0. }) } return }; o.t += dt;
        match o.phase {
            0 => { o.x += ((PARK.0 - o.x) * 1.4).clamp(0.4, 9.) * dt; if PARK.0 - o.x < 0.05 { o.phase = 1; o.t = 0.; if o.want.is_empty() && self.truck_mode == T_SELF { self.new_offers(); self.events.push(EV_BUILD) } } }
            1 if self.truck_mode == T_OFF => { o.phase = 2; o.t = 0. }
            1 if self.truck_mode == T_DRIVER => {}
            1 => { if !o.want.is_empty() { o.left = (o.left - dt).max(0.) } if !o.want.is_empty() && o.want.iter().all(|w| w.2 >= w.1) {
                let fast = o.left > 0.; let pay = o.pay * if fast { 2. } else { 1. }; self.fame += o.fame + fast as u32; self.fun.book[7] += pay; self.count(G_ORDER, 0, 1); if fast { self.count(G_EXPRESS, 0, 1) } self.fun.news.push([if fast { N_EXPRESS } else { N_ORDER } as f32, (o.fame + fast as u32) as f32, 0.]); self.swing(4.); o.phase = 2; o.t = 0.; self.ids += 1; self.floats.push(Float { p: [DOCK.0, 2.2, DOCK.1], amount: pay, t: 0., id: self.ids }); self.events.push(EV_ORDER); self.burst(DOCK.0, DOCK.1, 2., 18);
                let part = (pay / 10.).floor(); for i in 0..10 { let a = if i == 0 { pay - part * 9. } else { part }; let (x, z) = (self.player.x, self.player.z); self.fly.push(Fly { mesh: crate::mesh::BILL, from: [o.x, 1.4, PARK.1], to: [x, 0.9, z], t: -0.1 * i as f32, dur: 0.45, fx: Fx::Money(a) }) }
            } }
            _ => { if o.t > 0.7 { o.x += ((o.t - 0.7) * 5.).min(9.) * dt } if o.x > if self.side[0] { 39. } else { 27. } { self.next_order = if self.truck_mode == T_DRIVER { self.rng.r(14., 22.) } else { self.rng.r(4., 8.) }; return } }
        }
        self.order = Some(o);
    }

    /// Umstellen, wer den Wagen belädt. Bereits Geladenes wird bezahlt.
    pub fn set_truck(&mut self, mode: u8) {
        if !self.truck || mode > T_OFF || mode == self.truck_mode || mode == T_DRIVER && self.driver.is_none() { return }
        self.give_up(); self.fun.offers.clear(); if let Some(d) = &mut self.driver { for c in std::mem::take(&mut d.carry) { self.stock[c.item as usize] += 1 } }
        self.truck_mode = mode; if mode == T_SELF && self.order.as_ref().is_some_and(|o| o.phase == 1) { self.new_offers() } else if self.order.is_none() { self.next_order = 1. } self.swap_goals()
    }
    pub fn hire_driver(&mut self) { let mut l = self.random_look(); l.kind = 1; l.hat = 2; l.hatc = col(0x2aa7c9); l.pants = col(0x3b5f8a); self.driver = Some(Actor::new(DOCK.0, 13., l)) }
    /// So viel nimmt der Fahrer auf einer Fahrt mit.
    pub fn driver_load(&self) -> u32 { 10 + 3 * self.crates() as u32 }
    /// Der Fahrer lädt, wovon am Stand am meisten liegt, und lässt der Kundschaft einen Rest. Eilzeit und Aufschlag gibt es nur für eigene Aufträge.
    fn step_driver(&mut self, dt: f32) {
        let Some(mut d) = self.driver.take() else { return }; d.cd -= dt; let (sx, sz) = (self.stand_w() / 2. + 0.35, 11.7); let (tx, tz) = (PARK.0 - 0.9, 15.1);
        let ready = self.order.as_ref().is_some_and(|o| o.phase == 1);
        if ready && self.order.as_ref().unwrap().want.is_empty() && d.carry.is_empty() {
            let mut l: Vec<(u32, u8)> = self.types().into_iter().map(|i| (self.stock[i as usize], i)).filter(|q| q.0 >= 10).collect(); l.sort_by(|a, b| b.cmp(a)); l.truncate(4); let most = self.driver_load() / l.len().max(1) as u32;
            let want: Vec<(u8, u32, u32)> = l.iter().map(|q| (q.1, (q.0 - 6).min(most), 0)).collect(); if !want.is_empty() { self.order.as_mut().unwrap().want = want }
        }
        // Was noch am Stand abzuholen ist
        let left: Option<u8> = self.order.as_ref().filter(|o| o.phase == 1).and_then(|o| o.want.iter().find(|w| w.2 + (d.carry.iter().filter(|c| c.item == w.0).count() as u32) < w.1).map(|w| w.0)); let n = d.carry.len();
        if ready && (n >= 12 || n > 0 && (left.is_none() || d.z > 13.5)) {
            if d.walk(tx, tz, 3.4, dt) { d.turn(1.5, dt); if d.cd < 0. { d.cd = 0.07; if let Some(c) = d.carry.pop() { let from = [d.x, 1.2, d.z]; self.load_truck(c.item, from) } } }
        } else if let (true, Some(i)) = (ready, left) {
            if d.walk(sx, sz, 3.4, dt) { d.turn(std::f32::consts::PI, dt); if d.cd < 0. { if self.stock[i as usize] > 0 { d.cd = 0.09; self.stock[i as usize] -= 1; let p = self.stock_pos(i); d.take(i, p) } else if let Some(w) = self.order.as_mut().and_then(|o| o.want.iter_mut().find(|w| w.0 == i)) { w.1 = w.2 + d.carry.iter().filter(|c| c.item == i).count() as u32 } } }
        } else if d.walk(DOCK.0 - 0.2, 13., 2.6, dt) { d.turn(0., dt) }
        self.driver = Some(d); let done = self.order.as_ref().is_some_and(|o| o.phase == 1 && !o.want.is_empty() && o.want.iter().all(|w| w.2 >= w.1)); if !done { return }
        let bonus = self.bonus(); let k = 1.15 * (1. + 0.2 * self.fun.perks[P_ORDER] as f64); let w = std::mem::take(&mut self.order.as_mut().unwrap().want); let pay = (w.iter().map(|w| w.2 as f64 * self.worth(w.0)).sum::<f64>() * bonus * k).round(); let o = self.order.as_mut().unwrap(); o.phase = 2; o.t = 0.; if pay < 1. { return }
        self.fame += 1; self.cash += pay; self.fun.acc += pay; self.fun.book[0] += pay; self.ids += 1; let px = self.pallet_x(); self.floats.push(Float { p: [PARK.0 - 1., 2.4, 15.2], amount: pay, t: 0., id: self.ids }); self.fly.push(Fly { mesh: crate::mesh::BILL, from: [PARK.0 - 1., 1.4, 15.2], to: [px, 0.6, 10.2], t: 0., dur: 0.5, fx: Fx::None }); self.events.push(EV_SALE)
    }

    /* ---- Kunden ---- */
    fn spawn(&mut self, spot: usize, at: Option<usize>) {
        // Dieselbe fehlende Ware wünscht sich nur ein Kunde, und höchstens die Hälfte der Plätze wartet auf Fehlendes. Sonst steht der Verkauf vor vollem Stand still.
        let dry = self.cust.iter().filter(|c| !c.gone && self.stock[c.item as usize] < c.n).count() < (SPOTS[self.stand as usize].len() / 2).max(1);
        let t = self.types(); let ok: Vec<u8> = t.iter().copied().filter(|&i| self.stock[i as usize] >= 3 || dry && !self.cust.iter().any(|c| c.item == i && !c.gone)).collect(); let t = if ok.is_empty() { t } else { ok }; let item = t[self.rng.n(t.len())]; let most = (2 + self.open.iter().filter(|o| **o).count() / 3).min(9); let base = 1 + self.rng.n(most) as u32; let more = (base as f32 * 0.1 * self.crates() as f32 + self.rng.f()) as u32; let want = base + more.min(self.total(item) / 4); let look = self.random_look(); let left = self.rng.f() < 0.5;
        let (x, z) = match at { Some(j) => (SPOTS[self.stand as usize][spot], 11.75 + j as f32 * 1.2), None => ((if left { -18. } else { 18. }) * if self.player.x.abs() > 8. { 1.9 } else { 1. }, 14.6 + self.rng.r(-0.35, 0.35)) };
        let mut a = Actor::new(x, z, look); if at.is_some() { a.yaw = std::f32::consts::PI } self.ids += 1; self.cust.push(Customer { a, id: self.ids, spot, item, n: want, want, front: false, wait: 0., gone: false, exit: 0., happy: 0. });
    }
    fn step_customers(&mut self, dt: f32) {
        let far = self.player.x.abs() > 8.; let serve = 0.24 / (1. + 0.15 * self.stand.saturating_sub(SHOP - 1) as f32); let bonus = self.bonus(); let spots = SPOTS[self.stand as usize]; let mut count = vec![0usize; spots.len()]; let mut i = 0;
        while i < self.cust.len() {
            let c = &mut self.cust[i]; c.happy = (c.happy - dt).max(0.);
            if c.gone { let ex = c.exit; let z = 14.7; let done = if c.a.z < 14. { c.a.walk(c.a.x + ex.signum() * 0.5, z, 2.3, dt); false } else { c.a.walk(ex, z, 2.3, dt) || !far && c.a.x.abs() > 19. }; if done { self.cust.remove(i); } else { i += 1 } continue }
            let j = count[c.spot]; count[c.spot] += 1; let (tx, tz) = (spots[c.spot], 11.75 + j as f32 * 1.2);
            let there = if (c.a.x - tx).abs() > 0.5 && c.a.z > 13.9 { c.a.walk(tx, c.a.z, 2.3, dt); false } else { c.a.walk(tx, tz, 2.3, dt) };
            if there { c.a.turn(std::f32::consts::PI, dt) } c.front = j == 0 && there; c.a.cd -= dt; if c.front { c.wait += dt }
            let it = c.item as usize; let each = price(it as u8, self.level[it]) * bonus;
            if c.front && c.n > 0 && c.a.cd < 0. && self.stock[it] > 0 { c.a.cd = serve; c.n -= 1; self.stock[it] -= 1; let p = self.stock_pos(it as u8); self.cust[i].a.take(it as u8, p) }
            else if c.front && c.n == 0 && c.a.cd < -0.3 {
                let quick = c.wait < 9.; let pay = (c.want as f64 * each).round(); let tip = if quick { (pay / 5.).floor().max(1.) } else { 0. }; c.gone = true; c.happy = 1.6; let left = self.rng.f() < 0.5; let c = &mut self.cust[i]; c.exit = if left { -35. } else { 35. };
                let (x, z) = (c.a.x, c.a.z); self.cash += pay + tip; self.fun.acc += pay + tip; self.fun.book[0] += pay + tip; self.ids += 1; self.floats.push(Float { p: [x, 2.1, z], amount: pay + tip, t: 0., id: self.ids }); self.events.push(EV_SALE);
                let px = self.pallet_x(); self.fly.push(Fly { mesh: crate::mesh::BILL, from: [x, 1.2, z], to: [px, 0.6, 10.2], t: 0., dur: 0.45, fx: Fx::None });
            }
            i += 1;
        }
        self.spawn_cd -= dt; if self.spawn_cd < 0. { let long = if self.stand == 0 { 3 } else { 2 }; if let Some((s, &n)) = count.iter().enumerate().min_by_key(|c| *c.1) { if n < long { self.spawn(s, None); self.spawn_cd = 1.1 / (1. + 0.15 * self.stand.saturating_sub(SHOP - 1) as f32) } } }
    }

    fn step_sites(&mut self, dt: f32) {
        let spr: Vec<(f32, f32)> = self.things.iter().filter(|t| t.0.kind == 2).map(|t| (t.0.x as f32, t.0.z as f32)).collect();
        let grow = 1. + 0.06 * self.perk(P_GROW); let rate: Vec<f32> = (0..SITES.len()).map(|s| self.rate(s)).collect();
        for ((d, s), rate) in SITES.iter().zip(&mut self.sites).zip(rate) {
            if !s.open { continue } s.pop = (s.pop + dt * 1.7).min(1.);
            for p in &mut s.plants { if p.g < 1. { let wet = spr.iter().any(|q| d2(q.0, q.1, p.x, p.z) < WET_R * WET_R); p.g = (p.g + dt / d.grow / SLOW * rate * if wet { 1.6 } else { 1. } * grow).min(1.) } }
            // Tiere und Maschinen arbeiten nur mit vollem Trog
            if d.kind != Kind::Bed && s.out < 12 && d.recipe.iter().zip(&s.inp).all(|(r, n)| *n >= r.1) { s.t += dt * rate; if s.t > d.grow { s.t = 0.; for (r, n) in d.recipe.iter().zip(&mut s.inp) { *n -= r.1 } s.out += 1 } }
            for a in &mut s.animals { a.wait -= dt; let hen = matches!(d.item, 6 | 11); let (dx, dz) = (a.tx - a.x, a.tz - a.z); let l = dx.hypot(dz); let v = if hen { 0.85 } else { 0.42 };
                if l > 0.08 { a.x += dx / l * v * dt; a.z += dz / l * v * dt; a.yaw += angle(a.yaw, dx.atan2(dz)) * (dt * 4.).min(1.); a.spd += (1. - a.spd) * dt * 6.; a.ph += dt * if hen { 13. } else { 5. } } else { a.spd *= 1. - (dt * 6.).min(1.); a.ph += dt; if a.wait < 0. { a.wait = self.rng.r(2., 7.); a.tx = d.x + self.rng.r(if hen { -2.5 } else { -1.8 }, if hen { 2.6 } else { 2. }); a.tz = d.z + self.rng.r(if hen { 0. } else { 0.5 }, d.d / 2. - if hen { 0.4 } else { 0.9 }) } } }
        }
    }
    pub fn step(&mut self, dt: f32) {
        self.t += dt; self.played += dt as f64; self.sync_stores(); self.stand_pop = (self.stand_pop + dt * 1.7).min(1.); for t in &mut self.things { t.1 = (t.1 + dt * 2.).min(1.) } self.step_straw(dt);
        self.step_player(dt); self.step_helpers(dt); self.step_truck(dt); self.step_customers(dt); self.step_sites(dt); self.step_belts(dt); self.step_fun(dt);
        let mut i = 0; while i < self.fly.len() { self.fly[i].t += dt / self.fly[i].dur; if self.fly[i].t < 1. { i += 1; continue } let f = self.fly.swap_remove(i); match f.fx { Fx::Stock(k) => self.stock[k as usize] += 1, Fx::Money(a) => { self.money += a; self.earned += a; self.events.push(EV_COIN) } Fx::In(s, q) => { self.sites[s].inp[q] += 1; if s == 4 { self.fun.fed = true } } Fx::Compost => { for s in &mut self.sites { for p in &mut s.plants { if p.g < 1. { p.g = (p.g + 0.02).min(1.) } } } self.sparks.push(Spark { mesh: crate::mesh::PUFF, p: f.to, v: [0., 0.9, 0.2], t: 0., life: 0.5, s: 0.6 }) } Fx::None => {} } }
        for s in &mut self.sparks { s.t += dt / s.life; for k in 0..3 { s.p[k] += s.v[k] * dt } if s.mesh == crate::mesh::STAR { s.v[1] -= 11. * dt } } self.sparks.retain(|s| s.t < 1.);
        for f in &mut self.floats { f.t += dt / 1.3 } self.floats.retain(|f| f.t < 1.);
        self.player.animate(dt); for h in &mut self.helpers { h.a.animate(dt) } for c in &mut self.cust { c.a.animate(dt) } if let Some(c) = &mut self.cashier { c.animate(dt) } if let Some(c) = &mut self.driver { c.animate(dt) }
    }

    /// Nächster Schritt für Neulinge: (Hinweisnummer, Zielpunkt).
    pub fn goal(&self) -> Option<(u8, P)> {
        if self.fame == 0 && self.truck_mode == T_SELF && self.order.as_ref().is_some_and(|o| o.phase == 1) { return Some((if self.fun.offers.is_empty() { 5 } else { 6 }, [DOCK.0, 0.5, DOCK.1])) }
        // Wer noch nie gefüttert hat, erfährt, was die Hühner wollen
        if self.sites[4].open && !self.fun.fed && !self.fed(4) && !self.helpers.iter().any(|h| h.job == 4) { return Some((7, [SITES[4].tin.0 as f32, 1.1, SITES[4].tin.1 as f32])) }
        if self.open[2] { return None } let p = &self.player; let next = if self.open[1] { 2 } else { 1 }; let u = &UNLOCKS[next];
        if self.cash >= 12. || self.cash > 0. && self.money + self.cash >= (u.price as f64 - self.paid[next] as f64) { return Some((3, [self.pallet_x(), 1.4, 10.2])) }
        if self.money >= u.price as f64 - self.paid[next] as f64 { return Some((4, [u.x, 1.2, u.z])) }
        if p.carry.len() >= 4 || !p.carry.is_empty() && p.z > 7.6 { return Some((2, [0., 2.1, 9.1])) }
        let s = if self.open[1] && self.stock[1] < self.stock[0] { 1 } else { 0 }; Some((1, [SITES[s].x, 1.5, SITES[s].z]))
    }

    /* ---- Spielstand ---- */
    pub fn save(&self) -> Vec<u8> {
        let mut o = vec![b'G', b'S', 7]; o.extend((self.money + self.fly.iter().map(|f| if let Fx::Money(a) = f.fx { a } else { 0. }).sum::<f64>()).to_le_bytes()); o.extend(self.earned.to_le_bytes()); o.extend(self.played.to_le_bytes()); o.extend(self.cash.to_le_bytes()); o.extend(self.gear);
        o.push(UNLOCKS.len() as u8); for i in 0..UNLOCKS.len() { o.push(self.open[i] as u8); o.extend(self.paid[i].to_le_bytes()) }
        o.push(self.helpers.len() as u8); for h in &self.helpers { o.extend([h.job, h.level]) }
        o.push(ITEMS as u8); for i in 0..ITEMS { let c = self.player.carry.iter().chain(self.driver.iter().flat_map(|d| &d.carry)).filter(|c| c.item as usize == i).count() as u32 + if self.truck_mode == T_DRIVER { self.order.as_ref().filter(|o| o.phase == 1).map_or(0, |o| o.want.iter().filter(|w| w.0 as usize == i).map(|w| w.2).sum()) } else { 0 }; o.extend((self.stock[i] + self.incoming(i as u8) + c).to_le_bytes()) }
        o.push(SITES.len() as u8); for s in &self.sites { o.extend([s.out as u8, s.inp[0] as u8]) }
        o.extend((self.belts.len() as u16).to_le_bytes()); for b in &self.belts { o.extend((b.path.len() as u16).to_le_bytes()); for c in &b.path { o.extend([c.0 as i8 as u8, c.1 as i8 as u8]) } }
        o.extend((self.things.len() as u16).to_le_bytes()); for t in &self.things { o.extend([t.0.kind, t.0.x as i8 as u8, t.0.z as i8 as u8]) }
        // ab Version 2
        for s in &self.sites { o.extend([s.inp[1] as u8, s.inp[2] as u8]) } for l in &self.level { o.extend(l.to_le_bytes()) } o.extend(self.fame.to_le_bytes());
        let w: &[(u8, u32, u32)] = self.order.as_ref().filter(|o| o.phase < 2 && self.truck_mode == T_SELF).map_or(&[], |o| &o.want); o.push(w.len() as u8); for w in w { o.push(w.0); o.extend([w.1 as u8, w.2 as u8]) }
        // ab Version 3
        let q = self.order.as_ref().filter(|_| !w.is_empty()).map_or((0., 0, 0., 0.), |o| (o.pay, o.fame, o.time, o.left)); o.extend(q.0.to_le_bytes()); o.extend(q.1.to_le_bytes()); o.extend(q.2.to_le_bytes()); o.extend(q.3.to_le_bytes());
        let f = &self.fun; o.extend(f.rate.to_le_bytes()); for x in [f.stars, f.rank, f.picks] { o.extend(x.to_le_bytes()) } o.push(PERKS as u8); for x in f.perks { o.extend(x.to_le_bytes()) }
        o.push(f.goals.len() as u8); for g in &f.goals { o.extend([g.kind, g.item, g.stars as u8]); o.extend(g.need.to_le_bytes()); o.extend(g.have.to_le_bytes()) }
        // ab Version 4
        o.extend([self.truck_mode, self.driver.is_some() as u8]); o.extend(self.shop.to_le_bytes());
        // ab Version 5: Inhalt der Kisten
        o.extend((self.stores.len() as u16).to_le_bytes()); for c in &self.stores { o.extend([c.x as i8 as u8, c.z as i8 as u8]); for n in c.have { o.extend((n as u16).to_le_bytes()) } }
        // ab Version 6: Ausbau der Standorte
        for s in &self.sites { o.extend((s.lvl as u16).to_le_bytes()); o.extend(s.paid.to_le_bytes()) } o.push(self.fun.fed as u8);
        // ab Version 7: Lagerstufe
        o.push(self.crate_lvl as u8);
        o
    }
    /// Höfe von vor dem Ausbau: Beete sind ganz bepflanzt, die Tiere bleiben und haben Futter für den Anfang. Wer Kühe oder Schafe hat, bekommt das Haferfeld dazu.
    fn old_farm(&mut self) {
        for s in 0..SITES.len() { if !self.sites[s].open { continue } let l = match SITES[s].kind { Kind::Bed => PARTS, Kind::Pen => herd(s).0 as u32 - 1, Kind::Machine => 0 }; self.set_level(s, l); if SITES[s].kind == Kind::Pen && !SITES[s].recipe.is_empty() { self.sites[s].inp = [IN_CAP, 0, 0]; let t = SITES[s].tin; self.remove_at(t.0, t.1); } }
        for (x, z) in self.things.iter().map(|t| (t.0.x, t.0.z)).collect::<Vec<_>>() { if self.on_pen_plot(x as f32, z as f32) { self.remove_at(x, z); } }
        if self.open[12] || self.open[27] { for i in [14, 16] { self.unlock(i, true) } self.set_level(9, PARTS) } self.level[OAT_ as usize] = self.level[WHEAT_ as usize]; self.fun.fed = true
    }
    pub fn load(b: &[u8], seed: u32) -> Option<Game> {
        struct R<'a>(&'a [u8]); impl R<'_> { fn n<const N: usize>(&mut self) -> Option<[u8; N]> { let (a, r) = self.0.split_first_chunk::<N>()?; self.0 = r; Some(*a) } fn u8(&mut self) -> Option<u8> { Some(self.n::<1>()?[0]) } fn f64(&mut self) -> Option<f64> { let x = f64::from_le_bytes(self.n()?); (x.is_finite() && x >= 0.).then_some(x) } fn u16(&mut self) -> Option<usize> { Some(u16::from_le_bytes(self.n()?) as usize) } }
        let mut r = R(b); let v = r.n::<3>()?; if v[..2] != *b"GS" || !(1..=7).contains(&v[2]) { return None } let mut g = Game::new(seed); g.stock = [0; ITEMS];
        g.money = r.f64()?; g.earned = r.f64()?; g.played = r.f64()?; g.cash = r.f64()?; g.gear = r.n::<3>()?.map(|x| x.min(BASKET_MAX)); g.gear[1] = g.gear[1].min(5); g.gear[2] = g.gear[2].min(5);
        let n = r.u8()? as usize; for i in 0..n { let o = r.u8()? != 0; let p = f32::from_le_bytes(r.n()?); if i < UNLOCKS.len() { if o { g.unlock(i, true) } g.paid[i] = if p.is_finite() { p } else { 0. } } }
        for _ in 0..r.u8()? { let (j, l) = (r.u8()?, r.u8()?); g.hire(l.min(4)); let h = g.helpers.last_mut()?; h.job = j; }
        let hs = g.helpers.len(); for (i, h) in g.helpers.iter_mut().enumerate() { h.a.x = -1. + 2. * i as f32 / hs as f32; h.a.z = 8. }
        let ni = r.u8()? as usize; for i in 0..ni { let v = u32::from_le_bytes(r.n()?); if i < ITEMS { g.stock[i] = v } }
        let mut ns = 0; for i in 0..r.u8()? as usize { let (o, p) = (r.u8()?, r.u8()?); if i < SITES.len() { g.sites[i].out = o as u32; g.sites[i].inp[0] = p as u32 } ns = i + 1 }
        for _ in 0..r.u16()? { let n = r.u16()?; let mut p = vec![]; for _ in 0..n { p.push((r.u8()? as i8 as i32, r.u8()? as i8 as i32)) } if !p.is_empty() { g.add_belt(p, true) } }
        for _ in 0..r.u16()? { let q = r.n::<3>()?; if (1..=SCARE).contains(&q[0]) { g.things.push((Thing { kind: q[0], x: q[1] as i8 as i32, z: q[2] as i8 as i32 }, 1.)) } }
        if v[2] >= 2 {
            for i in 0..ns { let q = r.n::<2>()?; if i < SITES.len() { g.sites[i].inp[1] = q[0] as u32; g.sites[i].inp[2] = q[1] as u32 } }
            for i in 0..ni { let l = u32::from_le_bytes(r.n()?); if i < ITEMS { g.level[i] = l.min(MAX_LEVEL) } } g.fame = u32::from_le_bytes(r.n()?);
            let mut want = vec![]; for _ in 0..r.u8()? { let q = r.n::<3>()?; if (q[0] as usize) < ITEMS { want.push((q[0], q[1] as u32, q[2].min(q[1]) as u32)) } } if !want.is_empty() && g.truck { let pay = (want.iter().map(|w| w.1 as f64 * g.worth(w.0)).sum::<f64>() * 3. * g.bonus()).round(); g.order = Some(Order { want, x: PARK.0, phase: 1, t: 0., pay, fame: 1, time: 0., left: 0. }) }
        }
        if v[2] >= 3 {
            let (pay, fame, time, left) = (r.f64()?, u32::from_le_bytes(r.n()?), f32::from_le_bytes(r.n()?), f32::from_le_bytes(r.n()?)); if let Some(o) = &mut g.order { o.pay = pay; o.fame = fame; o.time = if time.is_finite() { time } else { 0. }; o.left = if left.is_finite() { left } else { 0. } }
            g.fun.rate = r.f64()?; g.fun.stars = u32::from_le_bytes(r.n()?); g.fun.rank = u32::from_le_bytes(r.n()?); g.fun.picks = u32::from_le_bytes(r.n()?); for i in 0..r.u8()? as usize { let x = r.u16()? as u16; if i < PERKS { g.fun.perks[i] = x } }
            for _ in 0..r.u8()? { let q = r.n::<3>()?; let need = u32::from_le_bytes(r.n()?); let have = u32::from_le_bytes(r.n()?); if g.fun.goals.len() < 3 && (q[1] as usize) < ITEMS { g.fun.goals.push(Goal { kind: q[0], item: q[1], need, have, stars: q[2] as u32 }) } } if g.fun.picks > 0 { g.draw_perks() }
        }
        if v[2] >= 4 { let q = r.n::<2>()?; if q[1] != 0 { g.hire_driver() } g.truck_mode = if q[0] > T_OFF || q[0] == T_DRIVER && g.driver.is_none() { T_SELF } else { q[0] }; g.shop = u32::from_le_bytes(r.n()?).min(SHOP_MAX) }
        g.sync_stores(); if v[2] >= 5 { for _ in 0..r.u16()? { let q = r.n::<2>()?; let mut have = [0; ITEMS]; for i in 0..ni { let n = r.u16()? as u32; if i < ITEMS { have[i] = n } } if let Some(c) = g.stores.iter_mut().find(|c| (c.x, c.z) == (q[0] as i8 as i32, q[1] as i8 as i32)) { c.have = have } } }
        if v[2] >= 6 { for i in 0..ns { let l = r.u16()? as u32; let p = r.f64()?; if i < SITES.len() { g.set_level(i, l.min(200)); g.sites[i].paid = p } } g.fun.fed = r.u8()? != 0 } else { g.old_farm() }
        if v[2] >= 7 { g.crate_lvl = (r.u8()? as u32).min(CRATE_LVL_MAX) }
        // Stufen des Vorteils für Hofrunden darf man neu vergeben
        g.fun.picks += std::mem::take(&mut g.fun.perks[P_RUN]) as u32; g.swap_goals();
        g.relink(); g.fill_queue(); g.events.clear(); g.fun.news.clear(); g.sparks.clear(); g.player.z = 7.6; Some(g)
    }
}
