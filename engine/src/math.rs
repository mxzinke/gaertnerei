//! 3x4-Matrizen (zeilenweise), Zufall und kleine Helfer.
#[derive(Clone, Copy)]
pub struct Mat(pub [f32; 12]);
pub const ID: Mat = Mat([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.]);
impl Mat {
    pub fn mul(&self, o: &Mat) -> Mat {
        let (a, b) = (&self.0, &o.0); let mut r = [0f32; 12];
        for i in 0..3 { for j in 0..4 { r[i * 4 + j] = a[i * 4] * b[j] + a[i * 4 + 1] * b[4 + j] + a[i * 4 + 2] * b[8 + j] + if j == 3 { a[i * 4 + 3] } else { 0. } } }
        Mat(r)
    }
    pub fn at(x: f32, y: f32, z: f32) -> Mat { let mut m = ID; m.0[3] = x; m.0[7] = y; m.0[11] = z; m }
    pub fn t(&self, x: f32, y: f32, z: f32) -> Mat { let a = &self.0; let mut r = *self; for i in 0..3 { r.0[i * 4 + 3] = a[i * 4] * x + a[i * 4 + 1] * y + a[i * 4 + 2] * z + a[i * 4 + 3] } r }
    fn rot(&self, i: usize, j: usize, a: f32) -> Mat { let (s, c) = a.sin_cos(); let mut r = *self; for k in 0..3 { let (p, q) = (self.0[k * 4 + i], self.0[k * 4 + j]); r.0[k * 4 + i] = p * c + q * s; r.0[k * 4 + j] = q * c - p * s } r }
    pub fn rx(&self, a: f32) -> Mat { self.rot(1, 2, a) }
    pub fn ry(&self, a: f32) -> Mat { self.rot(2, 0, a) }
    pub fn rz(&self, a: f32) -> Mat { self.rot(0, 1, a) }
    pub fn s(&self, x: f32, y: f32, z: f32) -> Mat { let mut r = *self; for k in 0..3 { r.0[k * 4] *= x; r.0[k * 4 + 1] *= y; r.0[k * 4 + 2] *= z } r }
    pub fn su(&self, k: f32) -> Mat { self.s(k, k, k) }
    pub fn pos(&self) -> P { [self.0[3], self.0[7], self.0[11]] }
}
pub type P = [f32; 3];
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn angle(a: f32, b: f32) -> f32 { let mut d = (b - a) % std::f32::consts::TAU; if d > std::f32::consts::PI { d -= std::f32::consts::TAU } if d < -std::f32::consts::PI { d += std::f32::consts::TAU } d }
/// Federndes Aufploppen, t von 0 bis 1.
pub fn pop(t: f32) -> f32 { if t >= 1. { 1. } else { (1. + 2f32.powf(-9. * t) * ((t * 9. - 0.75) * 2.1).sin()).max(0.01) } }
pub struct Rng(pub u32);
impl Rng {
    pub fn u(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x }
    pub fn f(&mut self) -> f32 { (self.u() >> 8) as f32 / 16777216. }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn n(&mut self, n: usize) -> usize { (self.f() * n as f32) as usize % n.max(1) }
}
pub fn hash(i: u32) -> f32 { let mut r = Rng(i.wrapping_mul(2654435761) ^ 0x9e3779b9 | 1); r.u(); r.u(); r.f() }
/// sRGB-Hexfarbe als linearer Farbton.
pub fn col(h: u32) -> [f32; 3] { [16, 8, 0].map(|s| (((h >> s) & 255) as f32 / 255.).powf(2.2)) }
