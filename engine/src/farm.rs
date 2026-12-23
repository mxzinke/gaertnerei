//! Ausbau der Standorte: Beete wachsen in drei Teilen und lassen sich danach düngen, Ställe füllen sich Tier um Tier, Maschinen werden schneller.
use crate::{game::*, world::*};

/// Feld am Boden, auf dem man durch Stehenbleiben bezahlt. id: Nummer in UNLOCKS, dahinter die Standorte.
pub struct Plot { pub id: usize, pub x: f32, pub z: f32, pub w: f32, pub d: f32, pub price: f64, pub paid: f64 }
/// So viele Teile hat ein Beet, bevor es Dünger braucht.
pub const PARTS: u32 = 2;
pub const DUNG_MAX: u32 = 20; pub const FAST_MAX: u32 = 20;
/// Tiere, mit denen ein Stall so schnell liefert wie in SITES angegeben, und Höchstzahl.
pub fn herd(s: usize) -> (usize, usize) { match SITES[s].item { 6 => (6, 10), 11 => (7, 12), _ => (3, 6) } }
/// Feld vor dem Stall für das nächste Tier.
fn pen_plot(s: usize) -> (f32, f32) { match SITES[s].item { 6 => (-7.8, -3.5), 7 => (-7.8, -11.5), 11 => (-7.2, -34.2), _ => (11.4, 0.95) } }
fn nx(s: &Site) -> usize { ((s.w - 0.35) / s.sp) as usize }
/// Offene Spalten eines Beets je Stufe.
fn cols(s: &Site, l: u32) -> usize { let n = nx(s); match l { 0 => n.div_ceil(3), 1 => (2 * n + 1) / 3, _ => n } }
/// Seite, von der aus ein Beet wächst: 1 vom linken Rand, -1 vom rechten. Immer vom Hofweg her.
fn side(s: &Site) -> f32 { if s.x > 0. { 1. } else { -1. } }
/// Mitte und Breite des Beetstücks von Spalte a bis b.
fn strip(s: &Site, a: usize, b: usize) -> (f32, f32) { let k = s.w / nx(s) as f32; (s.x + side(s) * ((a + b) as f32 / 2. * k - s.w / 2.), (b - a) as f32 * k) }

pub fn site_price(s: usize) -> f64 { UNLOCKS.iter().find(|u| u.gives == Gives::Site(s)).map_or(0., |u| u.price as f64) }
/// Kosten der nächsten Stufe, 0 wenn fertig.
pub fn site_cost(s: usize, l: u32) -> f64 {
    let p = site_price(s); let c = match SITES[s].kind {
        Kind::Bed if l < PARTS => p.max(60.) * [0.5, 1.1][l as usize],
        Kind::Bed => if l >= PARTS + DUNG_MAX { 0. } else { p.max(400.) * 0.8 * 1.5f64.powi((l - PARTS) as i32) },
        Kind::Pen => if l as usize + 1 >= herd(s).1 { 0. } else { match SITES[s].item { 6 => 260. * 1.55f64.powi(l as i32), 7 => 9000. * 1.9f64.powi(l as i32), 11 => 6e6 * 1.6f64.powi(l as i32), _ => 16000. * 1.9f64.powi(l as i32) } },
        Kind::Machine => if l >= FAST_MAX { 0. } else { p * 0.5 * 1.7f64.powi(l as i32) },
    };
    if c < 1. { return 0. } let r = 10f64.powf(c.log10().floor() - 1.).max(1.); (c / r).round() * r
}

impl Game {
    /// Mitte und Breite des bepflanzten Teils.
    pub fn bed_open(&self, s: usize) -> (f32, f32) { let d = &SITES[s]; strip(d, 0, cols(d, self.sites[s].lvl)) }
    /// Pflanzt oder holt nach, was zur Stufe des Standorts gehört.
    pub fn fill_site(&mut self, s: usize) {
        let d = &SITES[s]; let l = self.sites[s].lvl;
        if d.kind == Kind::Bed { let n = nx(d); while self.sites[s].plants.len() < cols(d, l) * d.rows {
            let k = self.sites[s].plants.len(); let (c, j) = (k / d.rows, k % d.rows); let i = if d.x > 0. { c } else { n - 1 - c }; let z = (j as f32 - (d.rows - 1) as f32 / 2.) * match d.rows { 2 => 1.75, 3 => 1.16, _ => 0.58 };
            let g = self.rng.r(0.2, 0.9); let rot = self.rng.r(-0.5, 0.5) + if d.rows == 3 { 0. } else { self.rng.r(0., 6.) };
            self.sites[s].plants.push(Plant { x: d.x + (i as f32 - (n - 1) as f32 / 2.) * (d.w - 0.5) / n as f32, z: d.z + z, g, rot, var: (j % 3) as u8, gold: false }) } }
        if d.kind == Kind::Pen { while self.sites[s].animals.len() < (l as usize + 1).min(herd(s).1) { let (x, z) = (d.x + self.rng.r(-1.5, 2.3), d.z + self.rng.r(-0.2, 1.4)); let (yaw, ph) = (self.rng.r(0., 6.), self.rng.r(0., 9.)); let wait = self.sites[s].animals.len() as f32; self.sites[s].animals.push(Animal { x, z, yaw, tx: x, tz: z, wait, ph, spd: 0. }) } }
    }
    pub fn set_level(&mut self, s: usize, l: u32) { self.sites[s].lvl = l; self.fill_site(s); self.dirty = true }
    /// Nächste Stufe eines offenen Standorts, 0 wenn es keine gibt.
    pub fn next_cost(&self, s: usize) -> f64 { if self.sites[s].open { site_cost(s, self.sites[s].lvl) } else { 0. } }
    /// Dünger und schnellere Maschinen kauft man im Menü, neue Beetteile und Tiere auf dem Feld davor.
    pub fn in_menu(&self, s: usize) -> bool { self.next_cost(s) > 0. && match SITES[s].kind { Kind::Bed => self.sites[s].lvl >= PARTS, Kind::Pen => false, Kind::Machine => true } }
    pub fn buy_level(&mut self, s: usize) -> bool { let c = self.next_cost(s); if !self.in_menu(s) || self.money < c { return false } self.money -= c; self.set_level(s, self.sites[s].lvl + 1); let d = &SITES[s]; self.events.push(EV_BUILD); self.burst(d.x, d.z, d.w, 16); true }
    /// Wie schnell ein Standort im Vergleich zur Angabe in SITES arbeitet.
    pub fn rate(&self, s: usize) -> f32 { let l = self.sites[s].lvl; match SITES[s].kind { Kind::Bed => 1. + 0.1 * l.saturating_sub(PARTS) as f32, Kind::Pen => self.sites[s].animals.len() as f32 / herd(s).0 as f32, Kind::Machine => 1. + 0.1 * l as f32 } }
    /// Hat der Standort alle Zutaten für das nächste Stück? Beete brauchen nichts.
    pub fn fed(&self, s: usize) -> bool { SITES[s].recipe.iter().zip(&self.sites[s].inp).all(|(r, n)| *n >= r.1) }
    /// Steht auf diesem Feld etwas im Weg zum Tierkauf?
    pub fn on_pen_plot(&self, x: f32, z: f32) -> bool { (0..SITES.len()).any(|s| SITES[s].kind == Kind::Pen && self.sites[s].open && { let p = pen_plot(s); (x - p.0).abs() < 1.3 && (z - p.1).abs() < 0.95 } && self.next_cost(s) > 0.) }
    pub fn site_plot(&self, s: usize) -> Option<Plot> {
        let c = self.next_cost(s); if c == 0. || self.in_menu(s) { return None } let d = &SITES[s]; let l = self.sites[s].lvl;
        let (x, z, w, h) = if d.kind == Kind::Bed { let (x, w) = strip(d, cols(d, l), cols(d, l + 1)); (x, d.z, w.max(1.5), 2.6) } else { let p = pen_plot(s); (p.0, p.1, 1.9, 1.4) };
        Some(Plot { id: UNLOCKS.len() + s, x, z, w, d: h, price: c, paid: self.sites[s].paid })
    }
    /// Alle Felder, auf denen man gerade etwas kaufen kann.
    pub fn plots(&self) -> Vec<Plot> {
        let mut v: Vec<Plot> = (0..UNLOCKS.len()).filter(|&i| self.plot(i)).map(|i| { let u = &UNLOCKS[i]; Plot { id: i, x: u.x, z: u.z, w: u.w, d: u.d, price: u.price as f64, paid: self.paid[i] as f64 } }).collect();
        v.extend((0..SITES.len()).filter_map(|s| self.site_plot(s))); v
    }
    pub fn pay_plot(&mut self, p: &Plot, a: f64) {
        self.money -= a; let done = p.price - p.paid - a < 0.5; if p.id < UNLOCKS.len() { self.paid[p.id] += a as f32; if done { self.unlock(p.id, false) } return }
        let s = p.id - UNLOCKS.len(); self.sites[s].paid += a; if done { self.sites[s].paid = 0.; self.set_level(s, self.sites[s].lvl + 1); self.events.push(EV_UNLOCK); self.burst(p.x, p.z, p.w, 14) }
    }

    /* ---- Futterkisten: Kisten neben der Futterpalette eines Stalls ---- */
    pub fn is_fodder(&self, it: u8) -> bool { is_feed(it) && (0..SITES.len()).any(|s| self.sites[s].open && eats(s, it)) }
    /// Steht auf dem Feld eine Kiste, die einen Stall mit dieser Ware versorgt?
    pub fn feeds(&self, c: (i32, i32), it: u8) -> bool { (0..SITES.len()).any(|s| self.sites[s].open && eats(s, it) && beside(c, SITES[s].tin)) }
    /// Futterkiste mit weniger als `most` Stück dieser Ware.
    pub fn feed_crate(&self, it: u8, most: u32) -> Option<usize> { (0..self.stores.len()).filter(|&i| self.stores[i].have[it as usize] < most && self.feeds((self.stores[i].x, self.stores[i].z), it)).min_by_key(|&i| self.stores[i].have[it as usize]) }
    /// Soll der Helfer eines Stalls Vorrat für die Futterkiste holen? Nur frisch vom Feld.
    pub fn top_up(&self, s: usize) -> bool { SITES[s].kind == Kind::Pen && SITES[s].recipe.first().is_some_and(|r| self.source(r.0).is_some() && self.stores.iter().any(|c| beside((c.x, c.z), SITES[s].tin) && c.have[r.0 as usize] < self.top_most(r.0))) }
    /// So voll macht dieser Helfer die Futterkiste. Ist am Stand wenig da, bleibt es bei einer kleinen Reserve.
    pub fn top_most(&self, it: u8) -> u32 { if self.stock[it as usize] >= 6 { self.crate_cap() } else { CRATE_CAP } }
    /// Wie viel Futter hungrigen Tieren fehlt. Ställe mit gefüllter Futterkiste zählen nicht.
    pub fn hungry(&self, it: u8) -> u32 { (0..SITES.len()).filter(|&s| self.sites[s].open && eats(s, it) && self.sites[s].inp[0] < IN_CAP / 2 && !self.stores.iter().any(|c| beside((c.x, c.z), SITES[s].tin) && c.have[it as usize] > 0)).map(|s| IN_CAP - self.sites[s].inp[0]).sum() }
    /// Futterkisten füllen die Palette nach.
    pub fn feed_from_crates(&mut self) {
        for s in 0..SITES.len() { if !self.sites[s].open || SITES[s].kind != Kind::Pen { continue } let Some(&(it, _)) = SITES[s].recipe.first() else { continue };
            let there = self.sites[s].inp[0] + self.fly.iter().filter(|f| f.fx == Fx::In(s, 0)).count() as u32; if there >= IN_CAP { continue }
            if let Some(c) = self.stores.iter_mut().find(|c| c.cd <= 0. && c.have[it as usize] > 0 && beside((c.x, c.z), SITES[s].tin)) { c.have[it as usize] -= 1; c.cd = 0.25; let from = [c.x as f32, 0.75, c.z as f32]; self.feed(s, it, from) } }
    }
}
/// Frisst dieser Stall die Ware?
fn eats(s: usize, it: u8) -> bool { SITES[s].kind == Kind::Pen && slot_of(s, it).is_some() }
/// Ist die Ware für irgendein Tier Futter?
pub fn is_feed(it: u8) -> bool { (0..SITES.len()).any(|s| eats(s, it)) }
/// Liegen die Felder nebeneinander, auch über Eck?
pub fn beside(a: (i32, i32), b: (i32, i32)) -> bool { a != b && (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1 }
