//! Kleiner Geometrie-Baukasten: Grundformen, weiche SDF-Formen, gebackene Umgebungsverdeckung.
use std::f32::consts::PI;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3(pub f32, pub f32, pub f32);
pub fn v(x: f32, y: f32, z: f32) -> V3 { V3(x, y, z) }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { V3(self.0 + o.0, self.1 + o.1, self.2 + o.2) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { V3(self.0 - o.0, self.1 - o.1, self.2 - o.2) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, s: f32) -> V3 { V3(self.0 * s, self.1 * s, self.2 * s) } }
impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.0 * o.0 + self.1 * o.1 + self.2 * o.2 }
    pub fn cross(self, o: V3) -> V3 { V3(self.1 * o.2 - self.2 * o.1, self.2 * o.0 - self.0 * o.2, self.0 * o.1 - self.1 * o.0) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn norm(self) -> V3 { let l = self.len(); if l < 1e-9 { V3(0., 1., 0.) } else { self * (1. / l) } }
    fn rot(self, r: V3) -> V3 {
        let (s, c) = r.0.sin_cos(); let p = V3(self.0, self.1 * c - self.2 * s, self.1 * s + self.2 * c);
        let (s, c) = r.1.sin_cos(); let p = V3(p.0 * c + p.2 * s, p.1, -p.0 * s + p.2 * c);
        let (s, c) = r.2.sin_cos(); V3(p.0 * c - p.1 * s, p.0 * s + p.1 * c, p.2)
    }
}

/// Farbe; `tint` heisst: wird pro Instanz eingefärbt.
#[derive(Clone, Copy, Debug)]
pub struct Col(pub u8, pub u8, pub u8, pub bool);
pub const fn hex(h: u32) -> Col { Col((h >> 16) as u8, (h >> 8) as u8, h as u8, false) }
pub const TINT: Col = Col(255, 255, 255, true);
pub const TINT_DARK: Col = Col(214, 214, 214, true);
impl Col { pub fn mix(self, o: Col, t: f32) -> Col { let t = t.clamp(0., 1.); let f = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8; Col(f(self.0, o.0), f(self.1, o.1), f(self.2, o.2), self.3) } }

#[derive(Clone, Copy)]
pub struct Vert { pub p: V3, pub n: V3, pub c: Col, pub ao: f32 }
#[derive(Clone, Default)]
pub struct Mesh { pub v: Vec<Vert>, pub i: Vec<u32> }
impl Mesh {
    fn put(&mut self, p: V3, n: V3, c: Col) -> u32 { self.v.push(Vert { p, n, c, ao: 1. }); self.v.len() as u32 - 1 }
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) { self.i.extend([a, b, c, a, c, d]) }
    pub fn at(mut self, x: f32, y: f32, z: f32) -> Mesh { for q in &mut self.v { q.p = q.p + V3(x, y, z) } self }
    pub fn rot(mut self, x: f32, y: f32, z: f32) -> Mesh { for q in &mut self.v { q.p = q.p.rot(V3(x, y, z)); q.n = q.n.rot(V3(x, y, z)) } self }
    pub fn scale(mut self, x: f32, y: f32, z: f32) -> Mesh {
        for q in &mut self.v { q.p = V3(q.p.0 * x, q.p.1 * y, q.p.2 * z); q.n = V3(q.n.0 / x, q.n.1 / y, q.n.2 / z).norm() }
        if x * y * z < 0. { for t in self.i.chunks_mut(3) { t.swap(1, 2) } } self
    }
    pub fn paint(mut self, f: impl Fn(V3, Col) -> Col) -> Mesh { for q in &mut self.v { q.c = f(q.p, q.c) } self }
    pub fn add(&mut self, o: Mesh) { let b = self.v.len() as u32; self.v.extend(o.v); self.i.extend(o.i.iter().map(|i| i + b)) }
    pub fn bend(mut self, h: f32, b: f32) -> Mesh { for q in &mut self.v { let t = q.p.1 / h; q.p.2 += b * t * t } self }
    pub fn mirror(&self) -> Mesh { let mut m = self.clone(); m.add(self.clone().scale(-1., 1., 1.)); m }
}
pub fn join(l: Vec<Mesh>) -> Mesh { let mut m = Mesh::default(); for x in l { m.add(x) } m }
#[macro_export]
macro_rules! group { ($($e:expr),* $(,)?) => { $crate::geo::join(vec![$($e),*]) } }

/// Drehkörper aus einem Profil (Radius, Höhe) von unten nach oben, über den Winkel a0..a1.
pub fn lathe_arc(p: &[(f32, f32)], seg: usize, a0: f32, a1: f32, c: Col) -> Mesh {
    let mut m = Mesh::default();
    let nrm = |i: usize| { let (a, b) = (p[i], p[i + 1]); let (dr, dy) = (b.0 - a.0, b.1 - a.1); let l = (dr * dr + dy * dy).sqrt().max(1e-6); (dy / l, -dr / l) };
    for i in 0..p.len() - 1 {
        if (p[i].0 - p[i + 1].0).abs() + (p[i].1 - p[i + 1].1).abs() < 1e-6 { continue }
        let n = nrm(i);
        let blend = |j: Option<usize>| match j { Some(j) => { let o = nrm(j); if o.0 * n.0 + o.1 * n.1 > 0.55 { let (x, y) = (o.0 + n.0, o.1 + n.1); let l = (x * x + y * y).sqrt(); (x / l, y / l) } else { n } } None => n };
        let n0 = blend(i.checked_sub(1)); let n1 = blend(if i + 2 < p.len() { Some(i + 1) } else { None });
        let b = m.v.len() as u32;
        for s in 0..=seg {
            let a = a0 + (a1 - a0) * s as f32 / seg as f32; let (sn, cs) = a.sin_cos();
            m.put(V3(p[i].0 * sn, p[i].1, p[i].0 * cs), V3(n0.0 * sn, n0.1, n0.0 * cs), c);
            m.put(V3(p[i + 1].0 * sn, p[i + 1].1, p[i + 1].0 * cs), V3(n1.0 * sn, n1.1, n1.0 * cs), c);
        }
        for s in 0..seg as u32 { let k = b + s * 2; if p[i].0 > 1e-5 { m.i.extend([k, k + 2, k + 1]) } if p[i + 1].0 > 1e-5 { m.i.extend([k + 1, k + 2, k + 3]) } }
    }
    m
}
pub fn lathe(p: &[(f32, f32)], seg: usize, c: Col) -> Mesh { lathe_arc(p, seg, 0., 2. * PI, c) }
/// Zylinder/Kegelstumpf mit gerundeten Kanten, Boden bei y=0.
pub fn cyl(r0: f32, r1: f32, h: f32, c: Col) -> Mesh { cyl_n(r0, r1, h, 14, c) }
pub fn cyl_n(r0: f32, r1: f32, h: f32, seg: usize, c: Col) -> Mesh {
    let b = (r0.min(r1) * 0.35).min(h * 0.25).min(0.04).max(0.002);
    lathe(&[(0., 0.), (r0 - b, 0.), (r0 - b * 0.3, b * 0.3), (r0, b), (r1, h - b), (r1 - b * 0.3, h - b * 0.3), (r1 - b, h), (0., h)], seg, c)
}
pub fn cone(r: f32, h: f32, seg: usize, c: Col) -> Mesh { lathe(&[(0., 0.), (r * 0.9, 0.), (r, h * 0.05), (r * 0.12, h * 0.96), (0., h)], seg, c) }
pub fn ell_n(rx: f32, ry: f32, rz: f32, su: usize, sv: usize, c: Col) -> Mesh {
    let p: Vec<_> = (0..=sv).map(|i| { let a = PI * i as f32 / sv as f32; (a.sin().max(0.), -a.cos()) }).collect();
    let mut m = lathe(&p, su, c); for q in &mut m.v { q.n = q.p.norm() } m.scale(rx, ry, rz)
}
pub fn ell(rx: f32, ry: f32, rz: f32, c: Col) -> Mesh { let r = rx.max(ry).max(rz); let k = if r < 0.06 { 7 } else if r < 0.15 { 10 } else { 16 }; ell_n(rx, ry, rz, k, k * 2 / 3, c) }
pub fn sph(r: f32, c: Col) -> Mesh { ell(r, r, r, c) }

/// Gerundeter Quader, Mitte im Ursprung.
pub fn rbox_k(w: f32, h: f32, d: f32, r: f32, k: usize, c: Col) -> Mesh {
    let r = r.min(w / 2.01).min(h / 2.01).min(d / 2.01); let mut m = Mesh::default();
    let l: Vec<(f32, f32)> = (0..=k).map(|j| (-1., -1. + j as f32 / k as f32)).chain((0..=k).map(|j| (1., j as f32 / k as f32))).collect();
    let half = V3(w / 2. - r, h / 2. - r, d / 2. - r);
    for f in 0..6 {
        let s = if f % 2 == 0 { 1. } else { -1. }; let b = m.v.len() as u32; let n = l.len() as u32;
        for &(su, u) in &l { for &(sv, t) in &l {
            let (dir, sg) = match f / 2 { 0 => (V3(s, u * s, t), V3(s, su * s, sv)), 1 => (V3(t, s, u * s), V3(sv, s, su * s)), _ => (V3(u * s, t, s), V3(su * s, sv, s)) };
            let q = dir.norm(); m.put(V3(sg.0 * half.0, sg.1 * half.1, sg.2 * half.2) + q * r, q, c);
        } }
        for i in 0..n - 1 { for j in 0..n - 1 { let a = b + i * n + j; m.quad(a, a + n, a + n + 1, a + 1) } }
    }
    m
}
pub fn rbox(w: f32, h: f32, d: f32, r: f32, c: Col) -> Mesh { rbox_k(w, h, d, r, if r > 0.07 { 2 } else { 1 }, c) }

/// Rohr entlang einer geglätteten Punktfolge, mit runden Enden.
pub fn tube(pts: &[V3], r0: f32, r1: f32, seg: usize, sub: usize, closed: bool, c: Col) -> Mesh {
    let n = pts.len(); let get = |i: isize| if closed { pts[i.rem_euclid(n as isize) as usize] } else { pts[i.clamp(0, n as isize - 1) as usize] };
    let mut q = vec![]; let spans = if closed { n } else { n - 1 };
    for i in 0..spans { for s in 0..sub { let t = s as f32 / sub as f32; let (a, b, d, e) = (get(i as isize - 1), get(i as isize), get(i as isize + 1), get(i as isize + 2));
        q.push((b * 2. + (d - a) * t + (a * 2. - b * 5. + d * 4. - e) * (t * t) + (b * 3. - a - d * 3. + e) * (t * t * t)) * 0.5) } }
    q.push(if closed { q[0] } else { pts[n - 1] });
    let mut m = Mesh::default(); let k = q.len(); let mut up = V3(0.13, 0.97, 0.21).norm();
    for i in 0..k {
        let d = if closed && (i == 0 || i == k - 1) { q[1] - q[k - 2] } else { q[(i + 1).min(k - 1)] - q[i.saturating_sub(1)] }.norm();
        let x = up.cross(d).norm(); up = d.cross(x).norm(); let r = r0 + (r1 - r0) * i as f32 / (k - 1) as f32;
        for s in 0..=seg { let a = 2. * PI * s as f32 / seg as f32; let nn = x * a.cos() + up * a.sin(); m.put(q[i] + nn * r, nn, c); }
    }
    let w = seg as u32 + 1;
    for i in 0..k as u32 - 1 { for s in 0..seg as u32 { let a = i * w + s; m.quad(a, a + 1, a + w + 1, a + w) } }
    if !closed { m.add(ell_n(r0, r0, r0, seg, 4, c).at(q[0].0, q[0].1, q[0].2)); m.add(ell_n(r1, r1, r1, seg, 4, c).at(q[k - 1].0, q[k - 1].1, q[k - 1].2)) }
    m
}
pub fn line(a: V3, b: V3, r0: f32, r1: f32, c: Col) -> Mesh { tube(&[a, b], r0, r1, 10, 1, false, c) }
pub fn ring(r: f32, t: f32, c: Col) -> Mesh { let p: Vec<_> = (0..10).map(|i| { let a = -PI * i as f32 / 5.; V3(a.cos() * r, 0., a.sin() * r) }).collect(); tube(&p, t, t, 6, 2, true, c) }

/// Einfacher Stängel ohne Endkappen.
pub fn stem(h: f32, r: f32, bend: f32, c: Col) -> Mesh { lathe(&[(r, 0.), (r * 0.9, h * 0.6), (r * 0.7, h)], 5, c).paint(|_, c| c).bend(h, bend) }
/// Extrudiertes Polygon (konvex, gegen den Uhrzeigersinn) in z-Richtung, Mitte bei z=0.
pub fn prism(p: &[(f32, f32)], d: f32, c: Col) -> Mesh {
    let mut m = Mesh::default();
    for s in [1f32, -1.] { let b = m.v.len() as u32; for q in p { m.put(V3(q.0, q.1, s * d / 2.), V3(0., 0., s), c); } for i in 1..p.len() as u32 - 1 { if s > 0. { m.i.extend([b, b + i, b + i + 1]) } else { m.i.extend([b, b + i + 1, b + i]) } } }
    for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); let n = V3(b.1 - a.1, a.0 - b.0, 0.).norm(); let k = m.put(V3(a.0, a.1, d / 2.), n, c); m.put(V3(a.0, a.1, -d / 2.), n, c); m.put(V3(b.0, b.1, -d / 2.), n, c); m.put(V3(b.0, b.1, d / 2.), n, c); m.quad(k, k + 1, k + 2, k + 3) }
    m
}
/// Verbindet Querschnitte (gleich viele Punkte, je mit Farbe) zu einem Körper mit harten Kanten.
pub fn loft(rows: &[Vec<(V3, Col)>]) -> Mesh {
    let mut m = Mesh::default();
    for w in rows.windows(2) { let n = w[0].len(); let mid = w.iter().flatten().fold(V3::default(), |a, q| a + q.0) * (0.5 / n as f32);
        for i in 0..n { let j = (i + 1) % n; let q = [w[0][i], w[0][j], w[1][j], w[1][i]]; let mut nn = (q[2].0 - q[0].0).cross(q[3].0 - q[1].0).norm(); let c = (q[0].0 + q[1].0 + q[2].0 + q[3].0) * 0.25; let out = nn.dot(c - mid) > 0.; if !out { nn = nn * -1. }
            let k = q.map(|x| m.put(x.0, nn, x.1)); if out { m.quad(k[0], k[1], k[2], k[3]) } else { m.quad(k[0], k[3], k[2], k[1]) } } }
    m
}
/// Blatt oder Blütenblatt: wächst vom Ursprung nach +y, biegt sich nach +z. Beidseitig.
pub fn leaf(len: f32, w: f32, bend: f32, cup: f32, c0: Col, c1: Col) -> Mesh { leaf_k(len, w, bend, cup, 5, c0, c1) }
pub fn leaf_k(len: f32, w: f32, bend: f32, cup: f32, k: usize, c0: Col, c1: Col) -> Mesh {
    let mut m = Mesh::default();
    for side in [1f32, -1.] { let b = m.v.len() as u32;
        for i in 0..=k { let t = i as f32 / k as f32; let a = bend * t; let (y, z) = if bend.abs() < 1e-3 { (len * t, 0.) } else { (len * a.sin() / bend, len * (1. - a.cos()) / bend) };
            let hw = w * (PI * (t * 0.88 + 0.1).powf(0.8)).sin().max(0.02);
            for s in [-1f32, 0., 1.] { let n = V3(s * -cup * 1.6, -a.sin(), a.cos()).norm(); m.put(V3(s * hw, y, z + cup * s.abs() * hw), n * side, c0.mix(c1, t)); } }
        for i in 0..k as u32 { for s in 0..2 { let a = b + i * 3 + s; if side > 0. { m.quad(a, a + 1, a + 4, a + 3) } else { m.quad(a, a + 3, a + 4, a + 1) } } } }
    m
}

/* ---- SDF ---- */
pub fn smin(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.) / k; a.min(b) - h * h * k * 0.25 }
pub fn smax(a: f32, b: f32, k: f32) -> f32 { -smin(-a, -b, k) }
pub fn s_ell(p: V3, c: V3, r: V3) -> f32 { let q = p - c; let a = V3(q.0 / r.0, q.1 / r.1, q.2 / r.2); let b = V3(a.0 / r.0, a.1 / r.1, a.2 / r.2); let k = a.len(); if k < 1e-4 { -r.0.min(r.1).min(r.2) } else { k * (k - 1.) / b.len() } }
pub fn s_cap(p: V3, a: V3, b: V3, ra: f32, rb: f32) -> f32 { let (pa, ba) = (p - a, b - a); let h = (pa.dot(ba) / ba.dot(ba)).clamp(0., 1.); (pa - ba * h).len() - (ra + (rb - ra) * h) }
pub fn noise(p: V3) -> f32 { ((p.0 * 1.7 + p.1 * 0.6).sin() * (p.1 * 1.9 - p.2 * 0.7).sin() + (p.2 * 2.1 + p.0 * 0.9).sin() * 0.6 + (p.0 * 3.3 - p.1 * 2.7 + p.2 * 3.1).sin() * 0.35) / 1.95 }
fn grad(f: &dyn Fn(V3) -> f32, p: V3) -> V3 { let e = 0.004; V3(f(p + V3(e, 0., 0.)) - f(p - V3(e, 0., 0.)), f(p + V3(0., e, 0.)) - f(p - V3(0., e, 0.)), f(p + V3(0., 0., e)) - f(p - V3(0., 0., e))) }
/// Oberfläche einer SDF (Surface Nets), Punkte danach exakt auf die Fläche gezogen.
pub fn blob(f: &dyn Fn(V3) -> f32, lo: V3, hi: V3, cell: f32, c: Col) -> Mesh {
    let n = [((hi.0 - lo.0) / cell) as usize + 2, ((hi.1 - lo.1) / cell) as usize + 2, ((hi.2 - lo.2) / cell) as usize + 2];
    let id = |x: usize, y: usize, z: usize| x + n[0] * (y + n[1] * z); let pos = |x: usize, y: usize, z: usize| lo + V3(x as f32, y as f32, z as f32) * cell;
    let mut g = vec![0f32; n[0] * n[1] * n[2]]; for z in 0..n[2] { for y in 0..n[1] { for x in 0..n[0] { g[id(x, y, z)] = f(pos(x, y, z)) } } }
    let mut m = Mesh::default(); let mut vi = vec![u32::MAX; g.len()];
    for z in 0..n[2] - 1 { for y in 0..n[1] - 1 { for x in 0..n[0] - 1 {
        let cr: Vec<(V3, f32)> = (0..8).map(|i| { let (a, b, d) = (x + (i & 1), y + (i >> 1 & 1), z + (i >> 2)); (pos(a, b, d), g[id(a, b, d)]) }).collect();
        let (mut s, mut k) = (V3::default(), 0.);
        for i in 0..8 { for b in [1, 2, 4] { if i & b == 0 { let (p, q) = (cr[i], cr[i | b]); if (p.1 < 0.) != (q.1 < 0.) { s = s + p.0 + (q.0 - p.0) * (p.1 / (p.1 - q.1)); k += 1. } } } }
        if k == 0. { continue } let mut p = s * (1. / k);
        for _ in 0..4 { let gr = grad(f, p); let l = gr.dot(gr); if l > 1e-10 { let st = gr * (f(p) * 0.008 / l); p = p - if st.len() > cell * 0.5 { st.norm() * (cell * 0.5) } else { st } } }
        vi[id(x, y, z)] = m.put(p, grad(f, p).norm(), c);
    } } }
    for z in 1..n[2] - 1 { for y in 1..n[1] - 1 { for x in 1..n[0] - 1 { let a = g[id(x, y, z)] < 0.;
        let mut face = |b: bool, q: [usize; 4]| if a != b { let q = q.map(|i| vi[i]); if q.contains(&u32::MAX) { return } if a { m.quad(q[0], q[1], q[2], q[3]) } else { m.quad(q[0], q[3], q[2], q[1]) } };
        face(g[id(x + 1, y, z)] < 0., [id(x, y - 1, z - 1), id(x, y, z - 1), id(x, y, z), id(x, y - 1, z)]);
        face(g[id(x, y + 1, z)] < 0., [id(x - 1, y, z - 1), id(x - 1, y, z), id(x, y, z), id(x, y, z - 1)]);
        face(g[id(x, y, z + 1)] < 0., [id(x - 1, y - 1, z), id(x, y - 1, z), id(x, y, z), id(x - 1, y, z)]);
    } } }
    m
}
/// Trefferpunkt der SDF von vorne (+z) an Position x,y.
pub fn front(f: &dyn Fn(V3) -> f32, x: f32, y: f32) -> f32 { let mut z = 1.5; for _ in 0..200 { let d = f(V3(x, y, z)); if d < 0.0005 { break } z -= d * 0.7 } z }

/// Umgebungsverdeckung pro Punkt per Strahltest. `floor`: Boden bei y=0 verdeckt mit.
pub fn bake_ao(m: &mut Mesh, dist: f32, floor: bool) {
    let tri: Vec<[V3; 3]> = m.i.chunks(3).map(|t| [m.v[t[0] as usize].p, m.v[t[1] as usize].p, m.v[t[2] as usize].p]).collect();
    let sph: Vec<(V3, f32)> = tri.iter().map(|t| { let c = (t[0] + t[1] + t[2]) * (1. / 3.); (c, t.iter().map(|q| (*q - c).len()).fold(0., f32::max)) }).collect();
    const N: usize = 40; let vs = m.v.clone(); let th = 8; let step = vs.len().div_ceil(th).max(1);
    let out: Vec<Vec<f32>> = std::thread::scope(|sc| { let hs: Vec<_> = vs.chunks(step).map(|ch| { let (tri, sph) = (&tri, &sph); sc.spawn(move || ch.iter().map(|q| {
        let o = q.p + q.n * 0.012; let near: Vec<usize> = (0..tri.len()).filter(|&i| (sph[i].0 - o).len() < sph[i].1 + dist).collect(); let mut occ = 0.; let mut tot = 0.;
        let t = if q.n.1.abs() < 0.9 { V3(0., 1., 0.) } else { V3(1., 0., 0.) }.cross(q.n).norm(); let b = q.n.cross(t);
        for i in 0..N { let u = (i as f32 + 0.5) / N as f32; let a = i as f32 * 2.39996; let r = u.sqrt() * 0.98; let d = t * (r * a.cos()) + b * (r * a.sin()) + q.n * (1. - r * r).sqrt(); tot += 1.; let mut best = dist;
            if floor && d.1 < -0.01 { best = best.min((o.1.max(0.) / -d.1).max(0.)) }
            for &k in &near { let (e1, e2) = (tri[k][1] - tri[k][0], tri[k][2] - tri[k][0]); let pv = d.cross(e2); let det = e1.dot(pv); if det.abs() < 1e-9 { continue } let inv = 1. / det; let tv = o - tri[k][0]; let uu = tv.dot(pv) * inv; if !(0. ..=1.).contains(&uu) { continue } let qv = tv.cross(e1); let vv = d.dot(qv) * inv; if vv < 0. || uu + vv > 1. { continue } let tt = e2.dot(qv) * inv; if tt > 0.001 && tt < best { best = tt } }
            occ += 1. - best / dist }
        (1. - occ / tot * 0.95).clamp(0.3, 1.) }).collect::<Vec<f32>>()) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
    for (q, a) in m.v.iter_mut().zip(out.into_iter().flatten()) { q.ao = a }
}
