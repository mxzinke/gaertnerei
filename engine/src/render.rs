//! Baut aus dem Spielzustand die Zeichenliste: Instanzen je Modell, Kamera, Beschriftungen, Bodenkarte.
use crate::{game::*, math::*, mesh::*, world::*};
use std::f32::consts::PI;

pub const YAW: f32 = 0.36; pub const PITCH: f32 = 0.9; const FOV: f32 = 26. * PI / 180.;
pub const MAP_W: usize = 384; pub const MAP_H: usize = 640; // Bodenkarte, 8 Punkte je Meter
pub const MAP_X: f32 = -24.; pub const MAP_Z: f32 = -56.;
type Inst = [f32; 16];

pub struct View {
    pub w: f32, pub h: f32, pub look: [f32; 2], pub width: f32, pub want: f32, pub zoom: f32, pub pan: [f32; 2], pub cam: P, pub vp: [f32; 16], pub sun_vp: [f32; 16],
    lists: Vec<[Vec<Inst>; 3]>, pub inst: Vec<Inst>, pub draws: Vec<[u32; 4]>, pub labels: Vec<f32>, pub decals: Vec<f32>, pub map: Vec<u8>, scenery: Vec<(usize, P, f32, f32, [f32; 3])>, planes: [[f32; 4]; 4], pub ghost: Vec<(i32, i32)>, pub ghost_kind: u8, pub ghost_ok: bool, ghost_col: Option<[f32; 3]>, pub snap: bool,
}
/// Höhe, auf der Ware in einer Kiste liegt.
const CRATE_Y: f32 = 0.7;
const W1: [f32; 3] = [1., 1., 1.];
/// Zuschlag auf das Wiegen: Das Modell wird golden gezeichnet.
const GOLD: f32 = 2.;

/// Punkt und Richtung auf einem Band; t zählt Felder, Kurven sind Viertelkreise.
pub fn belt_at(p: &[(i32, i32)], t: f32) -> (f32, f32, f32) {
    let n = p.len(); let i = ((t + 0.5).floor().max(0.) as usize).min(n - 1); let f = t - i as f32; let c = (p[i].0 as f32, p[i].1 as f32);
    let din = if i > 0 { (p[i].0 - p[i - 1].0, p[i].1 - p[i - 1].1) } else if n > 1 { (p[1].0 - p[0].0, p[1].1 - p[0].1) } else { (0, 1) }; let out = if i + 1 < n { (p[i + 1].0 - p[i].0, p[i + 1].1 - p[i].1) } else { din };
    let (dx, dz) = (din.0 as f32, din.1 as f32); let (ox, oz) = (out.0 as f32, out.1 as f32);
    if din == out || (din.0 + out.0 == 0 && din.1 + out.1 == 0) { return (c.0 + dx * f, c.1 + dz * f, dx.atan2(dz)) }
    let a = (f + 0.5).clamp(0., 1.) * PI / 2.; let (s, k) = a.sin_cos(); // Mittelpunkt des Bogens: c - din/2 + out/2
    (c.0 - dx * 0.5 + ox * 0.5 - ox * 0.5 * k + dx * 0.5 * s, c.1 - dz * 0.5 + oz * 0.5 - oz * 0.5 * k + dz * 0.5 * s, (dx * k + ox * s).atan2(dz * k + oz * s))
}

/// Blickmitte: im Hof etwas zur Mitte gezogen, auf den Seitenwiesen folgt sie der Figur.
pub fn look_x(x: f32) -> f32 { x.signum() * (x.abs().min(9.2) * 0.75 + (x.abs() - 9.2).max(0.)) }

impl View {
    pub fn new() -> Self {
        let mut v = View { w: 1., h: 1., look: [0., 6.], width: 13., want: 13., zoom: 1., pan: [0.; 2], cam: [0.; 3], vp: [0.; 16], sun_vp: [0.; 16], lists: (0..COUNT).map(|_| [vec![], vec![], vec![]]).collect(), inst: vec![], draws: vec![], labels: vec![], decals: vec![], map: vec![0; MAP_W * MAP_H * 4], scenery: vec![], planes: [[0.; 4]; 4], ghost: vec![], ghost_kind: 0, ghost_ok: false, ghost_col: None, snap: true };
        let mut put = |m: usize, x: f32, z: f32, s: f32, i: u32, c: [f32; 3]| v.scenery.push((m, [x, 0., z], hash(i * 7 + 3) * 6.28, s, c));
        for i in 0..640u32 { let (x, z) = (hash(i * 4) * 80. - 40., hash(i * 4 + 1) * 90. - 58.); let k = hash(i * 4 + 2); if x.abs() < 11.4 && z > -44. && z < 21.8 || z > 12.4 && z < 21.6 { continue }
            let m = if k < 0.36 { TREE_A } else if k < 0.68 { TREE_B } else if k < 0.78 { TREE_C } else if k < 0.93 { BUSH } else { ROCK }; put(m, x, z, 0.85 + hash(i * 4 + 3) * 0.55, i, W1) }
        // Wald auf noch nicht gekauftem Land
        for i in 0..145u32 { let (x, z) = (hash(i * 5 + 900) * 19. - 9.5, -5.6 - hash(i * 5 + 901) * 39.); let k = hash(i * 5 + 902); put(if k < 0.4 { TREE_A } else if k < 0.7 { TREE_B } else if k < 0.8 { TREE_C } else { BUSH }, x, z, 0.8 + hash(i * 5 + 903) * 0.45, i + 500, W1) }
        for i in 0..1150u32 { let (x, z) = (hash(i * 3 + 2000) * 64. - 32., hash(i * 3 + 2001) * 78. - 52.); if z > 12.6 && z < 20.8 { continue } let f = hash(i * 3 + 2002); let c = [0xffffff, 0xffd34f, 0xff9dbc, 0xb59cf5][(f * 97.) as usize % 4]; put(if f < 0.68 { TUFT } else { FLOWER }, x, z, 0.8 + f * 0.6, i + 800, col(c)) }
        v
    }
    fn seen(&self, x: f32, y: f32, z: f32, r: f32) -> bool { self.planes.iter().all(|p| p[0] * x + p[1] * y + p[2] * z + p[3] > -r) }
    fn put(&mut self, mesh: usize, m: &Mat, tint: [f32; 3], sway: f32) { let layer = if self.ghost_col.is_some() { 2 } else if matches!(mesh, GH_GLASS | SHOP_1_GLASS | SHOP_2_GLASS | SHOP_3_GLASS) { 1 } else { 0 }; self.put_in(layer, mesh, m, tint, sway) }
    fn put_in(&mut self, layer: usize, mesh: usize, m: &Mat, tint: [f32; 3], sway: f32) {
        let a = &m.0; let k = (a[0] * a[0] + a[4] * a[4] + a[8] * a[8]).max(a[1] * a[1] + a[5] * a[5] + a[9] * a[9]).sqrt(); if !self.seen(a[3], a[7], a[11], RADIUS[mesh] * k + 1.2) { return }
        let t = self.ghost_col.unwrap_or(tint); let mut i = [0f32; 16]; i[..12].copy_from_slice(a); i[12] = t[0]; i[13] = t[1]; i[14] = t[2]; i[15] = sway; self.lists[mesh][layer].push(i)
    }
    fn at(&mut self, mesh: usize, x: f32, y: f32, z: f32, yaw: f32, s: f32) { let m = Mat::at(x, y, z).ry(yaw).su(s); self.put(mesh, &m, W1, 0.) }

    pub fn camera(&mut self, g: &Game, dt: f32) {
        let aspect = self.w / self.h; let base = if g.building { 17. } else { 15.2 + g.stand.min(3) as f32 * 1.1 }; self.want = (base * self.zoom).clamp(9., 27.);
        let (rx, bx) = ((YAW.cos(), -YAW.sin()), (YAW.sin(), YAW.cos()));
        let (tx, tz) = if g.building { (self.pan[0], self.pan[1]) } else { (look_x(g.player.x), g.player.z - 0.3) };
        let k = if self.snap { 1. } else { 1. - (-dt * 5.).exp() }; self.look[0] += (tx - self.look[0]) * k; self.look[1] += (tz - self.look[1]) * k; self.width += (self.want - self.width) * if self.snap { 1. } else { 1. - (-dt * 4.).exp() }; self.snap = false;
        let th = (FOV / 2.).tan(); let d = self.width / 2. / (th * aspect); let (sp, cp) = PITCH.sin_cos(); let f = [-bx.0 * cp, -sp, -bx.1 * cp]; let r = [rx.0, 0., rx.1]; let u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]]; 
        let e = [self.look[0] - f[0] * d, -f[1] * d, self.look[1] - f[2] * d]; self.cam = e; let (n, fa) = ((d - 14.).max(1.), d + 60.); let dot = |a: &[f32; 3], b: &[f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (sx, sy) = (1. / (th * aspect), 1. / th); let (za, zb) = (-(fa + n) / (n - fa), 2. * fa * n / (n - fa)); // Tiefe entlang f
        let rows = [[r[0] * sx, r[1] * sx, r[2] * sx, -dot(&r, &e) * sx], [u[0] * sy, u[1] * sy, u[2] * sy, -dot(&u, &e) * sy], [f[0] * za, f[1] * za, f[2] * za, -dot(&f, &e) * za + zb], [f[0], f[1], f[2], -dot(&f, &e)]];
        for i in 0..4 { for j in 0..4 { self.vp[j * 4 + i] = rows[i][j] } }
        for (i, (a, s)) in [(0, 1f32), (0, -1.), (1, 1.), (1, -1.)].iter().enumerate() { let mut p = [0f32; 4]; for j in 0..4 { p[j] = rows[3][j] + rows[*a][j] * s } let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt(); self.planes[i] = p.map(|x| x / l) }
        // Sonne: senkrecht auf den sichtbaren Ausschnitt eingepasst
        let l = SUN_DIR; let sr = { let (x, z) = (l[2], -l[0]); let q = x.hypot(z); [x / q, 0., z / q] }; let su = [l[1] * sr[2] - l[2] * sr[1], l[2] * sr[0] - l[0] * sr[2], l[0] * sr[1] - l[1] * sr[0]]; let half = (self.width / 2. / aspect / sp).max(self.width / 2.) * 1.12 + 2.; let tex = 2. * half / 2048.;
        let c = [self.look[0], 0., self.look[1]]; let (px, py) = ((dot(&sr, &c) / tex).round() * tex, (dot(&su, &c) / tex).round() * tex); let pz = dot(&l, &c); let dep = 34.;
        let rows = [[sr[0] / half, sr[1] / half, sr[2] / half, -px / half], [su[0] / half, su[1] / half, su[2] / half, -py / half], [-l[0] / dep, -l[1] / dep, -l[2] / dep, pz / dep], [0., 0., 0., 1.]]; for i in 0..4 { for j in 0..4 { self.sun_vp[j * 4 + i] = rows[i][j] } }
    }
    pub fn project(&self, p: P) -> (f32, f32) { let m = &self.vp; let c = |i: usize| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i]; let w = c(3); ((c(0) / w * 0.5 + 0.5) * self.w, (0.5 - c(1) / w * 0.5) * self.h) }
    /// Bildschirmpunkt auf Bodenhöhe `y`.
    pub fn pick(&self, sx: f32, sy: f32, y: f32) -> (f32, f32) {
        let aspect = self.w / self.h; let th = (FOV / 2.).tan(); let (a, b) = ((sx / self.w * 2. - 1.) * th * aspect, (1. - sy / self.h * 2.) * th); let (sp, cp) = PITCH.sin_cos(); let f = [-YAW.sin() * cp, -sp, -YAW.cos() * cp]; let r = [YAW.cos(), 0., -YAW.sin()]; let u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
        let d = [f[0] + r[0] * a + u[0] * b, f[1] + r[1] * a + u[1] * b, f[2] + r[2] * a + u[2] * b]; let t = (y - self.cam[1]) / d[1]; (self.cam[0] + d[0] * t, self.cam[2] + d[2] * t)
    }

    /* ---- Figuren ---- */
    fn person(&mut self, a: &Actor, t: f32, front_carry: bool, wave: f32) {
        if !self.seen(a.x, 0.8, a.z, 3.) { return }
        let l = &a.look; let k = (a.spd / 2.2).min(1.); let s = a.ph.sin(); let c = a.ph.cos(); let run = (a.spd / 4.5).min(1.); let idle = (t * 2.1 + a.x).sin(); let carry = !a.carry.is_empty();
        let bob = (c.abs() - 0.5) * 0.05 * k + idle * 0.006 * (1. - k); let hero = l.kind == 0;
        // Wartende schauen sich im Garten um. Laufrichtung und Waren bleiben unverändert.
        let glance = if l.kind >= 3 && a.z > 12.35 {
            (1. - k) * (t * 0.67 + a.x * 2. + l.style as f32).sin()
        } else { 0. };
        let root = Mat::at(a.x, 0., a.z).ry(a.yaw + glance * 0.86).su(l.size * if hero { 1.16 } else { 1. });
        self.put_in(1, CONTACT, &root.t(0., 0.018, 0.).s(1.05, 1., 0.82), W1, 0.);
        let pants = l.pants; let skirt = l.kind == 5; let legc = if skirt { l.skin } else { pants }; let low = match l.kind { 0 => LEG_BOOT, 4 => LEG_SNEAK, _ => LEG_LOW }; let lowc = if l.kind == 0 { col(0x27b0a3) } else { legc };
        for (sd, sw) in [(-1f32, s), (1., -s)] {
            let hip = root.t(sd * 0.115, 0.455 + bob * 0.6, 0.).rx(-sw * (0.62 + run * 0.35) * k); self.put(LEG_UP, &hip, legc, 0.);
            let lift = (if sd < 0. { -c } else { c }).max(0.); self.put(low, &hip.t(0., -0.2, 0.).rx(lift * (0.75 + run * 0.6) * k + 0.05), lowc, 0.);
        }
        let tor = root.t(0., 0.46 + bob, 0.).rx(0.05 * k + run * 0.13).ry(s * 0.13 * k).rz(s * 0.035 * k);
        match l.kind {
            0 => { self.put(TORSO, &tor, l.shirt, 0.); self.put(OVERALL, &tor, W1, 0.) }
            1 => { self.put(TORSO_STRIPE, &tor, col(0x4fae5a), 0.); self.put(HIPS, &tor, pants, 0.); self.put(APRON, &tor, col(0x2f8f55), 0.) }
            2 => { self.put(TORSO, &tor, l.shirt, 0.); self.put(HIPS, &tor, pants, 0.); self.put(APRON, &tor, col(0x1c9c97), 0.) }
            4 => { self.put(TORSO_STRIPE, &tor, l.shirt, 0.); self.put(HIPS, &tor, pants, 0.) }
            5 => { self.put(TORSO, &tor, l.shirt, 0.); self.put(SKIRT, &tor.rx(-0.05 * k), l.shirt, 0.) }
            _ => { self.put(TORSO, &tor, l.shirt, 0.); self.put(HIPS, &tor, pants, 0.) }
        }
        let head = tor.t(0., 0.51, 0.025).ry(glance * 0.72 - s * 0.1 * k + if k < 0.2 { (t * 0.7 + a.z * 2.).sin() * 0.16 } else { 0. }).rx(-0.05 * k - run * 0.1 + idle * 0.024 - if hero { 0.31 } else { 0.17 }).rz(-s * 0.02 * k + glance * 0.08).su(if hero { 1.15 } else { 1.08 });
        self.put(HEAD, &head, l.skin, 0.);
        let style = [HAIR_SHORT, HAIR_BOB, HAIR_BUN, HAIR_TAIL, HAIR_CURL][l.style as usize]; if l.hat == 0 { self.put(style, &head, l.hair, 0.) } else { self.put(HAIR_UNDER, &head, l.hair, 0.) }
        match l.hat { 1 => self.put(HAT_STRAW, &head.t(0., 0.415, -0.025).rx(-0.23), W1, 0.), 2 => self.put(HAT_CAP, &head.t(0., 0.397, -0.015).rx(-0.2), l.hatc, 0.), 3 => self.put(HAT_SUN, &head.t(0., 0.39, -0.045).rx(-0.24), l.hatc, 0.), _ => {} }
        let hold = front_carry && carry; let low_arm = if l.kind == 0 || l.kind == 1 { ARM_GLOVE } else { ARM_LOW };
        for (sd, sw) in [(-1f32, -s), (1., s)] {
            let (mut up, mut el, mut out) = (-sw * (0.55 + run * 0.4) * k - 0.02, -0.25 - 0.75 * run * k, 0.2 + 0.05 * idle); if hold { up = -0.55; el = -1.05; out = 0.12 } if a.reach > 0. && sd > 0. { let q = (a.reach * PI).sin(); up = lerp(up, -1.5, q); el = lerp(el, -0.3, q) } if wave > 0. && sd > 0. { up = -0.15; el = -0.2; out = 2.45 + (t * 13.).sin() * 0.3 }
            let sh = tor.t(sd * 0.215, 0.375, 0.).rz(sd * out).rx(up); self.put(ARM_UP, &sh, if l.kind == 1 { col(0x4fae5a) } else { l.shirt }, 0.); self.put(low_arm, &sh.t(0., -0.165, 0.).rx(el), l.skin, 0.);
        }
        if l.kind == 3 && !l.bag {
            self.put(BAG, &tor.t(0., 0.17, -0.222).ry(PI).su(1.24), l.hatc, 0.);
        }
        if l.kind == 0 { self.put(BASKET, &tor.t(0., 0.08, -0.33).rx(0.06), W1, 0.) } else if l.bag && !hold { self.put(BAG, &tor.t(0.33, -0.05, 0.02).ry(PI / 2.), l.hatc, 0.) }
        // Stapel: fliegende Waren landen auf ihrem Platz
        let mut y = if front_carry { 0.1 } else { 0.42 }; let z0 = if front_carry { 0.4 } else { -0.34 }; let base = root.t(0., 0.46 + bob, 0.);
        for (i, q) in a.carry.iter().enumerate() {
            let f = 1. - (1. - q.t).powi(2); let fi = i as f32; let bend = -a.lean * fi * fi * 0.045 * if front_carry { 0.4 } else { 1. }; let wob = (a.ph * 2. + fi * 0.35).sin() * 0.004 * fi * k;
            let m = base.t(wob, y, z0 + bend).ry(if i % 2 == 0 { 0.08 } else { -0.1 }).su(0.9); let w = m.pos(); let mut n = m; for (k, i3) in [3, 7, 11].iter().enumerate() { n.0[*i3] = lerp(q.from[k], w[k], f) } n.0[7] += (f * PI).sin() * 0.7; self.put(ITEM[q.item as usize].mesh, &n, W1, if q.gold { GOLD } else { 0. }); y += ITEM[q.item as usize].h * 0.92;
        }
    }
    fn hen(&mut self, a: &Animal, t: f32) { let peck = if a.spd < 0.3 { ((t * 1.3 + a.ph * 0.2).sin() * 3. - 1.6).clamp(0., 1.) } else { 0. }; let b = Mat::at(a.x, 0.06 + (a.ph.sin().abs()) * 0.03 * a.spd, a.z).ry(a.yaw).su(0.92); let m = b.t(0., 0.02, 0.).rz(a.ph.sin() * 0.06 * a.spd).rx(peck * 0.35); self.put_in(1, CONTACT, &Mat::at(a.x, 0.018, a.z).su(0.65), W1, 0.); self.put(HEN_BODY, &m, W1, 0.); self.put(HEN_HEAD, &m.t(0., 0.5 - peck * 0.2, 0.17 + peck * 0.14 + (a.ph).sin() * 0.025 * a.spd).rx(peck * 1.1), W1, 0.); for s in [-1f32, 1.] { self.put(HEN_LEG, &b.t(s * 0.08, 0.17, 0.).rx(s * a.ph.sin() * 0.6 * a.spd), W1, 0.) } }
    fn sheep(&mut self, a: &Animal, t: f32) { let graze = if a.spd < 0.3 { ((t * 0.6 + a.ph * 0.1).sin() * 2.).clamp(0., 1.) } else { 0. }; let b = Mat::at(a.x, 0.03, a.z).ry(a.yaw); self.put_in(1, CONTACT, &b.t(0., -0.012, 0.).s(1., 1., 1.5), W1, 0.); self.put(SHEEP_BODY, &b.t(0., a.ph.sin().abs() * 0.02 * a.spd, 0.), W1, 0.); self.put(SHEEP_HEAD, &b.t(0., 0.8 - graze * 0.36, 0.36 + graze * 0.06).rx(graze * 0.65).ry((t * 0.7 + a.x).sin() * 0.14), W1, 0.);
        for (i, (x, z)) in [(-0.15, 0.24), (0.15, 0.24), (-0.15, -0.24), (0.15, -0.24)].iter().enumerate() { let q = if i == 0 || i == 3 { a.ph.sin() } else { -a.ph.sin() }; self.put(SHEEP_LEG, &b.t(*x, 0.38, *z).rx(q * 0.4 * a.spd), W1, 0.) } }
    /// Reichweite beim Bauen.
    fn ring(&mut self, x: f32, z: f32, r: f32, t: f32) { for i in 0..40 { let a = i as f32 * PI / 20. + t * 0.2; let m = Mat::at(x + a.cos() * r, 0.14, z + a.sin() * r).rx(-PI / 2.).su(3.); self.put(STAR, &m, W1, 0.) } }
    /// Vogelscheuche. Hängt sie schief, zeigt ein Pfeil darauf.
    fn scare(&mut self, x: f32, z: f32, s: f32, t: f32, w: Option<&Straw>) {
        let (tilt, shake) = w.map_or((0., 0.), |w| (w.tilt, w.shake)); let m = Mat::at(x, 0.02, z).ry(YAW * 0.6).rz(tilt * 0.95 + (t * 26.).sin() * 0.16 * shake + (t * 1.4 + x).sin() * 0.02).su(s * 1.25); self.put(SCARECROW, &m, W1, 0.);
        if self.ghost_col.is_some() { self.ring(x, z, SCARE_R, t) }
        if w.is_some_and(|w| w.left == 0) { let m = Mat::at(x, 1.9 + (t * 5.).sin().abs() * 0.3, z).ry(YAW).rx(-0.55).su(0.75); self.put(ARROW, &m, W1, 0.) }
    }
    fn cow(&mut self, a: &Animal, t: f32) { let graze = if a.spd < 0.3 { ((t * 0.5 + a.ph * 0.1).sin() * 2.).clamp(0., 1.) } else { 0. }; let b = Mat::at(a.x, 0.05, a.z).ry(a.yaw); self.put_in(1, CONTACT, &b.t(0., -0.032, 0.).s(1.4, 1., 2.3), W1, 0.); self.put(COW_BODY, &b.t(0., a.ph.sin().abs() * 0.015 * a.spd, 0.), W1, 0.); self.put(COW_HEAD, &b.t(0., 1.2 - graze * 0.45, 0.82 + graze * 0.14).rx(graze * 0.6 + 0.05).ry((t * 0.6 + a.x).sin() * 0.12), W1, 0.);
        for (i, (x, z)) in [(-0.2, 0.36), (0.2, 0.36), (-0.2, -0.42), (0.2, -0.42)].iter().enumerate() { let q = if i == 0 || i == 3 { a.ph.sin() } else { -a.ph.sin() }; self.put(COW_LEG, &b.t(*x, 0.6, *z).rx(q * 0.35 * a.spd), W1, 0.) } self.put(COW_TAIL, &b.t(0., 1.02, -0.7).rz((t * 2.3 + a.x).sin() * 0.3), W1, 0.) }

    fn belt(&mut self, path: &[(i32, i32)], g: f32, run: f32) {
        let n = path.len();
        for i in 0..n {
            let (x, z) = (path[i].0 as f32, path[i].1 as f32); if self.ghost_col.is_none() && !self.seen(x, 0., z, 1.5) { continue }
            let din = if i > 0 { (path[i].0 - path[i - 1].0, path[i].1 - path[i - 1].1) } else if n > 1 { (path[1].0 - path[0].0, path[1].1 - path[0].1) } else { (0, 1) }; let out = if i + 1 < n { (path[i + 1].0 - path[i].0, path[i + 1].1 - path[i].1) } else { din };
            let yaw = (din.0 as f32).atan2(din.1 as f32); let m = Mat::at(x, 0., z).ry(yaw).su(g); let cross = din.1 * out.0 - din.0 * out.1; self.put(if cross == 0 { BELT } else if cross > 0 { BELT_R } else { BELT_L }, &m, W1, 0.); if i == 0 { self.put(BELT_START, &m, W1, 0.) }
        }
        for i in 0..n * 2 { let q = i as f32 * 0.5 + run % 0.5 - 0.5; if q > n as f32 - 0.6 { continue } let (x, z, a) = belt_at(path, q); let m = Mat::at(x, 0.385, z).ry(a).su(g); self.put(CHEVRON, &m, W1, 0.) }
    }
    fn thing(&mut self, k: u8, x: f32, z: f32, s: f32, t: f32) { if k == 1 { self.at(CRATE, x, 0.03, z, 0., s) } else { self.at(SPRINKLER, x, 0.03, z, 0., s); let a = t * 2.2 + x; self.at(SPR_HEAD, x, 0.75 * s, z, a, s); if self.ghost_col.is_none() { for i in 0..18 { let f = (t * 1.1 + i as f32 / 9.).fract(); let sd = if i < 9 { 0. } else { PI }; let q = a - f * 1.1 + sd; let r = 0.3 + f * 3.1; self.at(DROP, x + q.cos() * r, 0.8 + f * 1.5 - f * f * 2.25, z - q.sin() * r, 0., 1.15 - f * 0.4) } } else { self.ring(x, z, WET_R, t) } } }

    pub fn frame(&mut self, g: &Game, dt: f32) {
        self.camera(g, dt); let t = g.t; let north = NORTH[g.zone as usize];
        let sc = std::mem::take(&mut self.scenery);
        for (m, p, r, s, c) in &sc { let small = *m == TUFT || *m == FLOWER; let side = g.on_side(p[0], p[2], -0.9); if side { if !small || g.on_side(p[0], p[2], 0.9) && p[0].abs() > 8.5 || p[0].abs() < 9.7 { continue } } let inside = p[0].abs() < 10.6 && p[2] > north - 0.9; if small { if inside && (p[0].abs() < 9.2 && !(p[0].abs() > 8.5) || p[2] < north + 0.4) || !self.seen(p[0], 0., p[2], 0.5) { continue } } else if inside { continue } if !self.seen(p[0], 1.5, p[2], 3.4) { continue }
            let q = Mat::at(p[0], 0., p[2]).ry(*r).su(*s); let sway = if small { 0.35 } else if *m == ROCK { 0. } else { 0.045 }; self.put(*m, &q, *c, sway) }
        self.scenery = sc;
        let mut z = 11.4; while z > north { for k in 0..2 { if g.side[k] && z < SIDE_Z.1 + 0.3 && z > SIDE_Z.0 - 0.3 { continue } self.at(HEDGE, SIDE[k] * 10.2, 0., z, PI / 2., 1.) } z -= 1.62 }
        for k in 0..2 { if !g.side[k] { continue } let s = SIDE[k]; for i in 0..8 { let x = s * (11.05 + i as f32 * 1.5); for z in [SIDE_Z.0 - 0.6, SIDE_Z.1 + 0.55] { self.at(HEDGE, x, 0., z, 0., 1.) } } for i in 0..9 { self.at(HEDGE, s * (SIDE_X.1 + 0.6), 0., SIDE_Z.0 + 0.1 + i as f32 * 1.6, PI / 2., 1.) }
            let d = DECO[k]; if k == 0 { self.at(POND, d.0, 0., d.1, 0.4, 1.); for (i, r) in [(0, 0.85f32), (1, 0.62)] { let a = t * 0.32 + i as f32 * 2.6; let yaw = a + PI; self.at(DUCK, d.0 + a.cos() * r, 0.06 + (t * 2. + i as f32).sin() * 0.012, d.1 - a.sin() * r, yaw, 1. - 0.3 * i as f32) } } else { self.at(OAK, d.0, 0., d.1, 0.3, 1.) } } for i in 0..13 { let x = -9.4 + i as f32 * 1.57; self.at(HEDGE, x, 0., north - 0.6, 0., 1.) }
        // Blumenkübel beidseits des Zugangs. Der Gehweg für die Kundschaft bleibt frei.
        for side in [-1f32, 1.] {
            for (i, x) in [2.4, 3.35, 6.8, 7.72, 10.1].iter().enumerate() {
                let scale = if i % 2 == 0 { 1.24 } else { 0.92 };
                let base = Mat::at(side * x, 0., 15.54).ry(side * i as f32 * 0.53);
                self.put(PLANTER, &base.su(scale), col([0xff5275, 0xffb52e, 0xc499ff][i % 3]), 0.);
                self.put_in(1, CONTACT, &base.t(0., 0.016, 0.).su(scale * 1.34), W1, 0.);
            }
        }
        // Standorte
        for (d, s) in SITES.iter().zip(&g.sites) {
            if !s.open || !self.seen(d.x, 1., d.z, 7.) { continue } let k = pop(s.pop);
            match d.kind {
                Kind::Bed => { self.at(BED, d.x, 0., d.z, 0., k); let glass = d.item == 3;
                    for p in &s.plants { let q = p.g; let (px, pz) = (d.x + (p.x - d.x) * k, d.z + (p.z - d.z) * k); let gold = if p.gold { GOLD } else { 0. }; if q < 0.28 && d.item != 10 { self.at(SPROUT, px, 0.24, pz, p.rot, (0.45 + q * 2.6) * k); continue }
                        let ripe = if q >= 1. { 1. } else { 0.25 + q * 0.55 }; let tree = d.item == 10; let big = match d.item { 0 => 1.3, 1 => 1.08, 2 => 1.22, 3 => 1.05, 4 => 1.1, 13 => 1.45, 15 => 1.08, _ => 1. }; let ripe = if tree { if q >= 1. { 1. } else { 0.88 + q * 0.1 } } else { ripe }; let m = Mat::at(px, 0.2, pz).ry(if d.item == 15 { p.rot * 0.15 } else { p.rot }).su(big * ripe * k * (1. + 0.08 * (p.rot * 9.).sin()) * if p.gold { 1.6 + 0.08 * (t * 5.).sin() } else { 1. }); let c = if d.item == 0 { col([0xf4456c, 0xffb327, 0xff8ab2][p.var as usize]) } else { W1 }; self.put(d.mesh, &m, c, gold + if glass { 0.03 } else if d.item == 5 { 0.02 } else if tree { 0.04 } else { 0.16 }); if tree && q > 0.75 { self.put(APPLES, &m, W1, 0.04 + gold) } if p.gold { for j in 0..3 { let f = (t * 0.7 + j as f32 / 3. + p.rot).fract(); let a = j as f32 * 2.1 + t; self.at(STAR, px + a.sin() * 0.34, 0.5 + f * 1.1, pz + a.cos() * 0.34, a, (1. - f) * 2.2) } } }
                    if glass { let m = Mat::at(d.x, 0., d.z).su(k); self.put(GH_FRAME, &m, W1, 0.); self.put(GH_GLASS, &m, W1, 0.) } }
                Kind::Pen => {
                    let (hw, hd) = (d.w / 2., d.d / 2.); let nx = (d.w / 1.2).round() as i32; let nz = (d.d / 1.2).round() as i32; let (sx, sz) = (d.w / nx as f32 / 1.2, d.d / nz as f32 / 1.2);
                    for a in 0..nx { let x = d.x - hw + (a as f32 + 0.5) * d.w / nx as f32; for sd in [-1f32, 1.] { let m = Mat::at(x, 0., d.z + sd * hd).s(sx * k, k, 1.); self.put(FENCE, &m, W1, 0.) } }
                    for a in 0..nz { let z = d.z - hd + (a as f32 + 0.5) * d.d / nz as f32; for sd in [-1f32, 1.] { let m = Mat::at(d.x + sd * hw, 0., z).ry(PI / 2.).s(sz * k, k, 1.); self.put(FENCE, &m, W1, 0.) } }
                    let hen = d.item == 6; if d.item == 14 { self.at(SHED, d.x - 1.5, 0., d.z - 1.1, 0., k); self.at(HAY, d.x + 0.6, 0., d.z - 1.6, 0.5, k * 0.9); self.at(TROUGH, d.x + 2., 0., d.z - 1.3, 0., k); for a in &s.animals { self.sheep(a, t) } } else if d.item == 11 { for (j, (x, z)) in [(-1.9, -1.2), (0.1, -1.5), (1.9, -0.9)].into_iter().enumerate() { self.at(HIVE, d.x + x, 0., d.z + z, 0.25 - 0.2 * j as f32, k); } for j in 0..14u32 { let (x, z) = (hash(j * 3 + 71) * 5.2 - 2.6, hash(j * 3 + 72) * 4. - 1.8); if z < -0.3 { continue } self.put(LAVENDER, &Mat::at(d.x + x, 0.02, d.z + z).su(0.8 * k), W1, 0.16) } for a in &s.animals { let y = 0.95 + (t * 2.1 + a.x).sin() * 0.22; let m = Mat::at(a.x, y, a.z).ry(a.yaw).rz((t * 23. + a.z).sin() * 0.12).su(1.5); self.put(BEE, &m, W1, 0.) } } else { if hen { self.at(COOP, d.x - 1.5, 0., d.z - 1.15, 0., k) } else { self.at(BARN, d.x - 1.05, 0., d.z - 1.55, 0., k); self.at(HAY, d.x + 1.5, 0., d.z - 2., 0.4, k); self.at(HAY, d.x + 2.2, 0., d.z - 1.2, 1.7, k) } self.at(TROUGH, d.x + if hen { 1.6 } else { 1.4 }, 0., d.z + if hen { -1.7 } else { 2.35 }, 0., k);
                    for a in s.animals.iter().skip(if hen && g.fun.hen.is_some() { 1 } else { 0 }) { if hen { self.hen(a, t) } else { self.cow(a, t) } } }
                }
                Kind::Machine if d.item != FLOUR_ => { self.at(d.mesh, d.x, 0., d.z, 0., k); if s.out < 12 && d.recipe.iter().zip(&s.inp).all(|(r, n)| *n >= r.1) { let c = if d.item == 9 { [-1.15, 3.45, -0.6] } else { [-1.09, 3.15, -0.64] }; for j in 0..4 { let f = (t * 0.45 + j as f32 / 4.).fract(); self.at(PUFF, d.x + c[0] + f * 0.5, c[1] + f * 1.5, d.z + c[2], f * 3., (0.5 + f * 2.4) * (1. - f * f)) } } }
                Kind::Machine => { self.at(MILL_, d.x, 0., d.z, 0., k); let busy = s.inp[0] >= 2 && s.out < 12; let m = Mat::at(d.x, 3.38 * k, d.z + 1.3 * k).rz(t * if busy { 1.5 } else { 0.25 }).su(k * 0.92); self.put(SAILS, &m, W1, 0.) }
            }
            if d.kind != Kind::Bed { self.pile((d.tray.0 as f32, d.tray.1 as f32), 1., d.item, s.out, k) }
            for (q, r) in d.recipe.iter().enumerate() { let n = d.recipe.len() as f32; self.pile((d.tin.0 as f32 + (q as f32 - (n - 1.) / 2.) * 0.72, d.tin.1 as f32), if n > 1. { 0.68 } else { 1. }, r.0, s.inp[q].min(12), k) }
            // Ein Stern je 25 Stufen der Sorte
            if d.kind == Kind::Bed { let n = (g.level[d.item as usize] / 25).min(7); for q in 0..n { let m = Mat::at(d.x + (q as f32 - (n - 1) as f32 / 2.) * 0.5, 0.42, d.z + d.d / 2. + 0.02).rx(-0.35).su(1.15); self.put(STAR, &m, W1, 0.) } }
        }
        // Verkaufsstand
        self.at(STAND_MESH[g.stand as usize], 0., 0., COUNTER_Z, 0., if g.stand >= SHOP { 1. } else { pop(g.stand_pop) }); if g.stand >= SHOP { let (a, b) = SHOP_MESH[(g.stand - SHOP) as usize]; let k = pop(g.stand_pop); self.at(a, 0., 0., COUNTER_Z, 0., k); self.at(b, 0., 0., COUNTER_Z, 0., k) } let px = g.pallet_x(); self.at(PALLET, px, 0., 10.2, 0., 1.); let c = g.compost(); self.at(COMPOST, c.0, 0., c.1, 0.12, 1.);
        let n = (g.cash / g.note()).ceil().min(99.) as usize; for i in 0..n { let c = i % 9; self.at(BILL, px + (c % 3) as f32 * 0.54 - 0.54, 0.16 + (i / 9) as f32 * 0.088, 10.2 + (c / 3) as f32 * 0.33 - 0.33, if (i * 7) % 5 == 0 { 0.09 } else { -0.03 }, 1.) }
        let kinds = g.types().len(); for it in g.types() { let c = g.slot(it); let (gx, sc) = if kinds > 13 { (0.27, 0.5) } else if kinds > 9 { (0.36, 0.64) } else { (0.5, 0.8) }; let n = g.stock[it as usize].min(12) as usize; let h = ITEM[it as usize].h; for i in 0..n { let q = i % 4; self.at(ITEM[it as usize].mesh, c + ((q % 2) as f32 - 0.5) * gx, 0.98 + (i / 4) as f32 * h * 1.12 * sc, COUNTER_Z + (q / 2) as f32 * 0.5 - 0.25, (i as f32 * 1.7).sin() * 0.12, sc) } }
        if g.hired { self.at(HUT, -8.1, 0., 9.6, 0.15, 1.) } self.at(BARROW, 9.15, 0., 11., -0.9, 1.);
        if let Some(d) = &g.driver { if g.truck_mode == T_DRIVER { self.person(d, t, true, 0.) } }
        if let Some(o) = &g.order { let dy = if o.phase == 1 { 0. } else { (t * 17.).sin() * 0.012 }; let m = Mat::at(o.x, dy, PARK.1); self.put(crate::mesh::VAN, &m, W1, 0.) }
        for b in &g.belts { self.belt(&b.path, pop(b.pop), b.run); for q in &b.items { if q.t < 0. && b.src.is_some() { continue } let (x, z, a) = belt_at(&b.path, q.t); let k = q.air; self.at(ITEM[q.item as usize].mesh, lerp(x, q.from[0], k), lerp(0.39, q.from[1], k) + (k * PI).sin() * 0.6, lerp(z, q.from[2], k), a, 0.85) }
            if b.src.is_some() { let (x, z) = (b.path[0].0 as f32, b.path[0].1 as f32); let side = { let s = &SITES[b.src.unwrap()]; if s.kind == Kind::Bed { let (dx, dz) = (s.x - x, s.z - z); let (ex, ez) = (dx.abs() - s.w / 2., dz.abs() - s.d / 2.); if ex > ez { (dx.signum() * 0.62, 0.) } else { (0., dz.signum() * 0.62) } } else { ((s.tray.0 as f32 - x) * 0.55, (s.tray.1 as f32 - z) * 0.55) } }; let q = (b.arm * PI).sin(); let home = (-side.0).atan2(-side.1); let yaw = home + angle(home, b.aim) * q; let m = Mat::at(x + side.0, 0.25, z + side.1).ry(yaw).su(pop(b.pop)); self.put(ARM_BASE, &m, W1, 0.); self.put(ARM_FORE, &m.t(0., 0.95, 0.12).rx(0.35 + q * 0.5), W1, 0.) } }
        for (q, p) in &g.things { if q.kind == SCARE { self.scare(q.x as f32, q.z as f32, pop(*p), t, g.straw.iter().find(|s| s.x == q.x as f32 && s.z == q.z as f32)); continue } self.thing(q.kind, q.x as f32, q.z as f32, pop(*p), t) }
        // Kisteninhalt: sechs Plätze obenauf, verteilt auf die Sorten
        for c in &g.stores { let v = c.top(6); let all: u32 = v.iter().map(|q| q.1).sum(); let n = v.len(); for i in 0..6usize.min(all as usize) { let (it, _) = v[i % n]; if v[i % n].1 as usize <= i / n { continue } self.at(ITEM[it as usize].mesh, c.x as f32 + ((i % 3) as f32 - 1.) * 0.24, CRATE_Y, c.z as f32 + (i / 3) as f32 * 0.3 - 0.15, (i as f32 * 1.7).sin() * 0.3, 0.52) } }
        // Figuren
        self.person(&g.player, t, false, 0.); for h in &g.helpers { self.person(&h.a, t, true, 0.) } for c in &g.cust { self.person(&c.a, t, true, if c.gone { c.happy - 0.6 } else { 0. }) } if let Some(c) = &g.cashier { self.person(c, t, true, 0.); self.at(REGISTER, g.pallet_x() - 1.2, 0.98, COUNTER_Z + 0.05, PI, 0.9) }
        for f in &g.fly { let q = f.t.clamp(0., 1.); let p = [0, 1, 2].map(|i| lerp(f.from[i], f.to[i], q)); self.at(f.mesh, p[0], p[1] + (q * PI).sin() * 0.9, p[2], q * 4., 0.9) }
        for s in &g.sparks { let k = s.s * if s.mesh == STAR { 1. - s.t * s.t } else { (0.4 + s.t) * (1. - s.t) * 1.8 }; let m = Mat::at(s.p[0], s.p[1], s.p[2]).ry(YAW).rx(-0.8).rz(s.t * 5.).su(k.max(0.01)); self.put(s.mesh, &m, W1, 0.) }
        for i in 0..5u32 { let q = t * 0.35 + i as f32 * 2.2; let (x, z) = ([-6., 5., 6., -5., 0.][i as usize] + (q * 1.3).sin() * 2.6 + (q * 3.1).cos() * 0.5, [4., 5., 1., 0., 7.][i as usize] + (q * 0.9).cos() * 2.4); let y = 1.3 + (q * 4.).sin() * 0.25; let yaw = q * 1.4; let fl = (t * 15. + i as f32).sin() * 0.9; let c = col([0xffffff, 0xffc84a, 0xff9ec4, 0x9fc8ff, 0xffe98a][i as usize]); for sd in [1f32, -1.] { let m = Mat::at(x, y, z).ry(yaw).rz(sd * fl).s(sd, 1., 1.); self.put_in(1, WING, &m, c, 0.) } }
        if let Some((_, p)) = g.goal() { if !g.building { let m = Mat::at(p[0], p[1] + 0.3 + (t * 5.).sin().abs() * 0.4, p[2]).ry(YAW).rx(-0.55).su(1.15); self.put(ARROW, &m, W1, 0.) } }
        for c in &g.fun.crows { if c.phase == 0 && c.t < 0. { continue } let fly = c.phase != 1; let peck = if !fly && c.cd < 0.7 { (t * 11. + c.from[0]).sin().max(0.) * 0.7 } else { 0. }; let m = Mat::at(c.x, c.y, c.z).ry(c.yaw).rx(peck).su(1.95); self.put(CROW, &m, W1, 0.); let fl = if fly { (t * 19. + c.from[0]).sin() * 0.8 } else { -1.15 }; for sd in [1f32, -1.] { let w = m.t(sd * 0.1, 0.27, 0.).rz(sd * fl).s(sd, 1., 1.); self.put(CROW_WING, &w, W1, 0.) } }
        if let Some(h) = &g.fun.hen { self.hen(&h.a, t); let m = Mat::at(h.a.x, 1.35 + (t * 6.).sin().abs() * 0.25, h.a.z).ry(YAW).rx(-0.55).su(0.7); self.put(ARROW, &m, W1, 0.) }
        if let Some(r) = &g.fun.run { let n = if r.i == 0 { 1 } else { 3 }; for (k, a) in r.arch.iter().enumerate().skip(r.i).take(n) { let first = k == r.i; let sc = if first { 1.08 + (t * 6.).sin() * 0.05 } else { 0.78 - 0.18 * (k - r.i) as f32 }; self.at(ARCH, a.0, 0., a.1, a.2, sc); if first { let m = Mat::at(a.0, 2.35 + (t * 5.).sin().abs() * 0.3, a.1).ry(YAW).rx(-0.55).su(0.9); self.put(ARROW, &m, W1, 0.) } } }
        // Vorschau im Baumodus
        if !self.ghost.is_empty() { self.ghost_col = Some(if self.ghost_ok { col(0x8ff0a0) } else { col(0xff6a55) }); let p = std::mem::take(&mut self.ghost); if self.ghost_kind == 0 { self.belt(&p, 1., t * 1.7) } else if self.ghost_kind == SCARE { self.scare(p[0].0 as f32, p[0].1 as f32, 1., t, None) } else { self.thing(self.ghost_kind, p[0].0 as f32, p[0].1 as f32, 1., t) } self.ghost = p; self.ghost_col = None }

        self.inst.clear(); self.draws.clear();
        for layer in [0usize, 1, 2] { for m in 0..COUNT { let l = &mut self.lists[m][layer]; if l.is_empty() { continue } self.draws.push([m as u32, self.inst.len() as u32, l.len() as u32, layer as u32]); self.inst.append(l) } }
        self.text(g);
    }
    fn pile(&mut self, (x, z): (f32, f32), w: f32, item: u8, n: u32, k: f32) { let m = Mat::at(x, 0., z).s(0.52 * k * w, k, 0.62 * k); self.put(PALLET, &m, W1, 0.); for i in 0..n.min(12) { let q = i % 4; self.at(ITEM[item as usize].mesh, x + ((q % 2) as f32 - 0.5) * 0.46 * w, 0.17 + (i / 4) as f32 * ITEM[item as usize].h * 0.88, z + (q / 2) as f32 * 0.42 - 0.21, 0., 0.68 * (0.4 + 0.6 * w)) } }

    fn text(&mut self, g: &Game) {
        self.labels.clear(); self.decals.clear(); let mut l = |k: f32, p: (f32, f32), a: f32, b: f32, id: f32, f: f32| self_push(&mut self.labels, [k, p.0, p.1, a, b, id, f, 0.]);
        fn self_push(v: &mut Vec<f32>, a: [f32; 8]) { v.extend(a) }
        let m = self.vp; let (w, h) = (self.w, self.h); let proj = |p: P| { let c = |i: usize| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i]; let q = c(3); ((c(0) / q * 0.5 + 0.5) * w, (0.5 - c(1) / q * 0.5) * h) };
        for c in &g.cust { if c.front && c.n > 0 && !c.gone { l(1., proj([c.a.x, 1.92, c.a.z]), c.item as f32, c.n as f32, c.id as f32, if g.stock[c.item as usize] > 0 { 1. } else { 0. }) } }
        for f in &g.floats { l(2., proj([f.p[0], f.p[1] + f.t * 0.9, f.p[2]]), f.amount as f32, 0., f.id as f32, 1. - (f.t * 2. - 1.).max(0.)) }
        if let Some(o) = g.order.as_ref().filter(|o| o.phase == 1 && !o.want.is_empty() && g.truck_mode == T_SELF) { let n = o.want.len() as f32; for (i, w) in o.want.iter().enumerate() { if w.2 < w.1 { let q = (i as f32 - (n - 1.) / 2.) * 2.2; l(4., proj([o.x - 0.2 + q * YAW.cos(), 2.3, PARK.1 - q * YAW.sin()]), w.0 as f32, (w.1 - w.2) as f32, 900000. + w.0 as f32, n) } }
            l(5., proj([o.x - 0.2, 3.7, PARK.1]), o.pay as f32 * if o.left > 0. { 2. } else { 1. }, 0., g.fame as f32 * 2. + if o.left > 0. { 1. } else { 0. }, 1.) }
        // Inhalt einer Kiste in der Nähe, die vier grössten Posten
        for (i, c) in g.stores.iter().enumerate() { let (cx, cz) = (c.x as f32, c.z as f32); if !g.building && (g.player.x - cx).hypot(g.player.z - cz) < 2.6 { let v = c.top(4); let n = v.len() as f32; for (q, (it, m)) in v.into_iter().enumerate() { let k = (q as f32 - (n - 1.) / 2.) * 2.3; l(4., proj([cx + k * YAW.cos(), 1.5, cz - k * YAW.sin()]), it as f32, m as f32, 700000. + (i * ITEMS + it as usize) as f32, 1.) } } }
        for (k, b) in g.belts.iter().enumerate() { if b.sink == Sink::Open && b.items.first().is_some_and(|q| q.t > b.path.len() as f32 - 0.8) { let e = b.path[b.path.len() - 1]; l(3., proj([e.0 as f32, 1.2, e.1 as f32]), 0., 0., 600000. + k as f32, 1.) } }
        // Reicht das Geld für den Laden, hängt am Stand ein Schild
        if let Some(i) = g.next_stand().filter(|&i| !g.building && g.available(i) && !g.plot(i) && g.money >= UNLOCKS[i].price as f64 - g.paid[i] as f64) { l(7., proj([-g.stand_w() / 2. - 0.6, 2.7, COUNTER_Z]), i as f32, 0., i as f32, 1.) }
        // Was einer Maschine fehlt, zeigt sie, wenn man in der Nähe ist
        for (i, (d, s)) in SITES.iter().zip(&g.sites).enumerate() { if s.open && s.out < 12 && (g.player.x - d.tin.0 as f32).hypot(g.player.z - d.tin.1 as f32) < 7. { let n = d.recipe.len() as f32; for (q, r) in d.recipe.iter().enumerate() { if s.inp[q] < r.1 { l(4., proj([d.tin.0 as f32 + (q as f32 - (n - 1.) / 2.) * 2., 0.9, d.tin.1 as f32]), r.0 as f32, (r.1 - s.inp[q]) as f32, 800000. + (i * 4 + q) as f32, 1.) } } } }
        // Wegweiser am Bildrand für alles, was gerade ruft und nicht zu sehen ist
        if !g.building { let mut far: Vec<(f32, f32, f32)> = vec![]; if let Some(c) = g.fun.crows.iter().find(|c| c.phase == 1) { far.push((0., c.x, c.z)) } if let Some(h) = &g.fun.hen { far.push((1., h.a.x, h.a.z)) } if let Some(r) = &g.fun.run { let a = r.arch[r.i]; far.push((2., a.0, a.1)) }
            if let Some(p) = g.sites.iter().flat_map(|s| s.plants.iter()).filter(|p| p.gold).min_by(|a, b| ((a.x - g.player.x).hypot(a.z - g.player.z)).total_cmp(&(b.x - g.player.x).hypot(b.z - g.player.z))) { far.push((3., p.x, p.z)) }
            for (k, x, z) in far { let (px, py) = proj([x, 0.6, z]); let (x0, x1, y0, y1) = (52., w - 52., 150., h - 150.); if px > 0. && px < w && py > 40. && py < h - 40. { continue } let (cx, cy) = (w / 2., h / 2.); let (dx, dy) = (px - cx, py - cy); let q = ((if dx > 0. { x1 - cx } else { x0 - cx }) / if dx.abs() < 1. { 1. } else { dx }).abs().min(((if dy > 0. { y1 - cy } else { y0 - cy }) / if dy.abs() < 1. { 1. } else { dy }).abs()); l(6., (cx + dx * q, cy + dy * q), k, dy.atan2(dx), k, 1.) } }
        for (i, u) in UNLOCKS.iter().enumerate() { if g.plot(i) && !g.building { let q = g.paid[i] / u.price as f32; self.decals.extend([u.x, u.z, u.w, u.d, i as f32, q, (u.price as f32 - g.paid[i]).ceil(), 0.]) } }
        if g.truck && g.truck_mode == T_SELF && !g.building { self.decals.extend([DOCK.0, DOCK.1, 2.4, 2., TRUCK_PLOT as f32, 0., -1., 0.]) }
    }

    /// Bodenkarte: R Hof, G Weg, B gesperrt fürs Bauen, A Schatten am Fuss von Gebäuden. R und G sind Abstände (128 = Rand).
    pub fn ground(&mut self, g: &Game) {
        let north = NORTH[g.zone as usize]; let rr = |x: f32, z: f32, x0: f32, z0: f32, x1: f32, z1: f32, r: f32| { let (cx, cz) = ((x0 + x1) / 2., (z0 + z1) / 2.); let (qx, qz) = ((x - cx).abs() - (x1 - x0) / 2. + r, (z - cz).abs() - (z1 - z0) / 2. + r); qx.max(0.).hypot(qz.max(0.)) + qx.max(qz).min(0.) - r };
        let mut foot: Vec<(f32, f32, f32, f32)> = vec![(-g.stand_w() / 2., 9.6, g.stand_w() / 2., 10.7), { let c = g.compost(); (c.0 - 0.45, c.1 - 0.4, c.0 + 0.45, c.1 + 0.4) }]; if g.hired { foot.push((-8.9, 8.9, -7.3, 10.3)) }
        for (d, s) in SITES.iter().zip(&g.sites) { if !s.open { continue } match d.kind { Kind::Bed => foot.push((d.x - d.w / 2., d.z - d.d / 2., d.x + d.w / 2., d.z + d.d / 2.)), Kind::Machine if d.item == FLOUR_ => foot.push((d.x - 1.2, d.z - 1.2, d.x + 1.2, d.z + 1.2)), Kind::Machine => foot.push((d.x - d.w / 2., d.z - d.d / 2., d.x + d.w / 2., d.z + d.d / 2.)), _ => if d.item == 11 {} else if d.item == 14 { foot.push((d.x - 2.7, d.z - 1.9, d.x - 0.3, d.z - 0.3)) } else if d.item == 6 { foot.push((d.x - 2.4, d.z - 1.8, d.x - 0.6, d.z - 0.5)) } else { foot.push((d.x - 2.5, d.z - 2.6, d.x + 0.4, d.z - 0.5)) } } }
        for t in &g.things { if t.0.kind == 1 { let (x, z) = (t.0.x as f32, t.0.z as f32); foot.push((x - 0.4, z - 0.4, x + 0.4, z + 0.4)) } }
        if g.side[1] { let d = DECO[1]; foot.push((d.0 - 0.4, d.1 - 0.4, d.0 + 0.4, d.1 + 0.4)) }
        for j in 0..MAP_H { for i in 0..MAP_W {
            let (x, z) = (MAP_X + (i as f32 + 0.5) / 8., MAP_Z + (j as f32 + 0.5) / 8.); let mut farm = rr(x, z, -9.7, north, 9.7, 13., 1.2); for k in 0..2 { if g.side[k] { let q = x * SIDE[k]; farm = farm.min(rr(q, z, 8., SIDE_Z.0, SIDE_X.1, SIDE_Z.1, 1.2)) } }
            let mut path = rr(x, z, -1.45, north + 0.6, 1.45, 10., 0.6).min(rr(x, z, -7., 8.2, 7.4, 13.1, 1.)).min(rr(x, z, -2.6, 12., 2.6, 14., 0.2));
            for k in 0..2 { if g.side[k] { let q = x * SIDE[k]; path = path.min(rr(q, z, 0., LANE - 0.75, 17., LANE + 0.75, 0.6)) } }
            for (d, s) in SITES.iter().zip(&g.sites) { if s.open && d.kind != Kind::Bed { let mach = d.kind == Kind::Machine; if mach { path = path.min(if d.item == FLOUR_ { (d.x - x).hypot(d.z - z) - 2.1 } else { rr(x, z, d.x - d.w / 2. - 0.5, d.z - d.d / 2. - 0.4, d.x + d.w / 2. + 0.5, d.z + d.d / 2. + 0.6, 0.6) }) } let tin = if mach { d.tin.0 } else { 0 }; let mid = if d.x > 9.6 { 14 } else if d.x < -9.6 { -14 } else { 0 }; let tin = if mach { tin } else { mid }; let (lo, hi) = (d.tray.0.min(tin).min(mid) as f32, d.tray.0.max(tin).max(mid) as f32); let aside = mid != 0; path = path.min(rr(x, z, if aside || lo < 0. { lo - 0.9 } else { 0. }, d.tray.1 as f32 - 0.7, if aside || hi > 0. { hi + 0.8 } else { 0. }, d.tray.1 as f32 + 0.8, 0.5)) } }
            let f = foot.iter().map(|r| rr(x, z, r.0, r.1, r.2, r.3, 0.1)).fold(9f32, f32::min); let sh = 1. - (f / 0.75).clamp(0., 1.);
            let (cx, cz) = (x.round() as i32, z.round() as i32); let busy = !g.free_cell(cx, cz) && farm < 0. && z < 9.5; let e = |d: f32| (128. - d * 40.).clamp(0., 255.) as u8;
            let k = (j * MAP_W + i) * 4; self.map[k] = e(farm); self.map[k + 1] = e(path); self.map[k + 2] = if busy { 255 } else { 0 }; self.map[k + 3] = (sh * sh * 255.) as u8;
        } }
    }
}
const MILL_: usize = crate::mesh::MILL;
/// Richtung zur Sonne.
pub const SUN_DIR: P = [-0.47, 0.8, 0.373];
