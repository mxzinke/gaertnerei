//! Pflanzen, Waren, Gebäude, Fliessbänder und Umgebung.
use crate::{figures::basket, geo::*, group, md, Model};
const WOOD: Col = hex(0xd69a58); const WOOD2: Col = hex(0xb27941); const WOOD3: Col = hex(0x8d5b32); const LEAF: Col = hex(0x4fa548); const LEAF2: Col = hex(0x2f8246); const LEAF3: Col = hex(0x8ccf57);
const CORAL: Col = hex(0xf25f4c); const TEAL: Col = hex(0x1c9c97); const TEAL2: Col = hex(0x157a78); const SUN: Col = hex(0xffc531); const CREAM: Col = hex(0xfff6e4); const STEEL: Col = hex(0x454d66); const STEEL2: Col = hex(0x636d8c); const RED: Col = hex(0xe8392f); const DARK: Col = hex(0x3b2f2a);
const PI: f32 = std::f32::consts::PI;

/// Drei überlappende Spitzen und ein schattiger Kelch, auch für die kleinen Sträusse.
fn tulip_soft(c: Col) -> Mesh {
    let mut m = lathe(&[(0., -0.02), (0.067, 0.), (0.108, 0.065), (0.115, 0.147),
        (0.10, 0.218), (0.083, 0.208), (0.069, 0.127), (0., 0.089)], 18, c);
    for q in &mut m.v {
        let p = q.p;
        let lobe = (3. * p.0.atan2(p.2) + p.1 * 4.).cos();
        let k = ((p.1 - 0.125) * 11.).clamp(0., 1.);
        q.p.1 += lobe * 0.047 * k;
        q.p.0 *= 1. + k * 0.11 * lobe;
        q.p.2 *= 1. + k * 0.11 * lobe;
        let shade = (0.93 - p.1 * 4.5).max(0.);
        q.c = c.mix(Col(c.0 / 2, c.1 / 3, c.2 / 2, c.3), shade);
    }
    m
}
fn sun_head(r: f32) -> Mesh {
    let mut m = Mesh::default();
    for k in 0..2 { for i in 0..13 { let a = (i as f32 + k as f32 * 0.5) * 2. * PI / 13.; m.add(leaf_k(r * 1.02, r * 0.2, 0.35 + k as f32 * 0.2, 0.3, 3, hex(0xffab1f), if k == 0 { hex(0xffcf3a) } else { hex(0xffdc5c) }).at(0., r * 0.5, 0.012 * k as f32).rot(0., 0., a)) } }
    m.add(ell_n(r * 0.62, r * 0.62, r * 0.24, 12, 6, hex(0x7a4a24)).paint(|p, c| c.mix(hex(0x4a2a16), 1. - (p.0.hypot(p.1) / (r * 0.6)).powi(2))));
    for i in 0..14 { let a = i as f32 * 2.39996; let q = r * 0.55 * (i as f32 / 14.).sqrt(); m.add(ell_n(r * 0.055, r * 0.055, r * 0.06, 4, 2, if i % 3 == 0 { hex(0xd99a3c) } else { hex(0x9a6430) }).at(q * a.cos(), q * a.sin(), r * 0.24 * (1. - (q / (r * 0.62)).powi(2)).sqrt())) }
    m.add(lathe(&[(0., -r * 0.22), (r * 0.4, -r * 0.12), (r * 0.62, 0.)], 14, LEAF).rot(PI / 2., 0., 0.)); m
}
/// Ähre oder Rispe: knubbeliger Drehkörper, unten c0, oben c1.
fn ear(r: f32, h: f32, n: usize, seg: usize, c0: Col, c1: Col) -> Mesh { let mut p = vec![(0., 0.)]; for i in 0..n { let t = i as f32 / n as f32; let k = r * (1. - t * t * 0.65); p.push((k * 0.62, h * (t + 0.02))); p.push((k, h * (t + 0.55 / n as f32))) } p.push((0., h * 1.04)); lathe(&p, seg, c0).paint(move |q, _| c0.mix(c1, q.1 / h)) }
fn wheat_ear(h: f32, bend: f32) -> Mesh { group![stem(h * 0.9, 0.015, bend * 0.4, hex(0xd8b046)), ear(0.066, 0.3, 3, 5, hex(0xe8991f), hex(0xffe58a)).rot(0.35, 0., 0.).at(0., h * 0.84, bend * 0.35)] }
fn oat(h: f32) -> Mesh { let mut m = stem(h, 0.014, 0.07, hex(0xb9c77a)); for i in 0..7 { let a = i as f32 * 2.4; let y = h * (0.62 + 0.065 * i as f32); let r = 0.12 - 0.012 * i as f32; m.add(ell_n(0.03, 0.068, 0.03, 5, 4, hex(0xf6ecc4)).paint(|p, c| c.mix(hex(0xcdb878), 0.5 - p.1 * 7.)).at(a.sin() * r, y, a.cos() * r + 0.04)) } m }
fn tomato_s(r: f32) -> Mesh { let mut m = ell_n(r, r * 0.88, r, 8, 5, RED); for i in 0..4 { m.add(leaf_k(r * 0.75, r * 0.2, -0.5, 0.1, 2, LEAF2, LEAF).rot(1.35, i as f32 * 1.57, 0.).at(0., r * 0.84, 0.)) } m }
fn pumpkin(r: f32) -> Mesh { group![blob(&|p: V3| s_ell(p, v(0., 0., 0.), v(r, r * 0.76, r)) + r * 0.075 * (1. + (p.0.atan2(p.2) * 8.).cos()) - r * 0.08 + r * 0.2 * (1. - (p.0.hypot(p.2) / (r * 0.35)).min(1.)), v(-r * 1.3, -r, -r * 1.3), v(r * 1.3, r, r * 1.3), r * 0.15, hex(0xff8f2b)).paint(|p, c| c.mix(hex(0xe0661a), 0.5 + 0.5 * (p.0.atan2(p.2) * 8.).cos())), tube(&[v(0., r * 0.5, 0.), v(0., r * 0.85, 0.), v(r * 0.18, r * 1.08, 0.)], r * 0.13, r * 0.1, 7, 3, false, hex(0x6f8f3c))] }
fn wrap(heads: Mesh, paper: Col, band: Col) -> Mesh { group![lathe(&[(0., 0.), (0.055, 0.), (0.075, 0.04), (0.06, 0.13), (0.12, 0.26), (0.19, 0.38), (0.18, 0.375), (0.1, 0.26), (0., 0.2)], 14, paper), ring(0.066, 0.02, band).at(0., 0.13, 0.), heads.at(0., 0.3, 0.)].rot(0., 0., -PI / 2.).scale(1., 0.86, 1.).at(-0.3, 0.15, 0.) }
fn tray(inner: Mesh) -> Mesh { let mut m = group![rbox(0.6, 0.04, 0.44, 0.012, WOOD2).at(0., 0.03, 0.), inner]; for s in [-1f32, 1.] { for y in [0.075, 0.15] { m.add(rbox(0.64, 0.06, 0.03, 0.012, WOOD).at(0., y, s * 0.22)); m.add(rbox(0.03, 0.06, 0.44, 0.012, WOOD).at(s * 0.31, y, 0.)) } for z in [-1f32, 1.] { m.add(rbox(0.045, 0.17, 0.045, 0.012, WOOD3).at(s * 0.29, 0.105, z * 0.2)) } } m }

fn crops() -> Vec<Model> {
    let g = |h: f32, r: f32| stem(h, r, 0., LEAF);
    let mut bush = blob(&|p: V3| { let mut d = s_ell(p, v(0., 0.36, 0.), v(0.26, 0.3, 0.26)); for (x, y, z, r) in [(0.14, 0.55, 0.05, 0.17), (-0.13, 0.6, -0.03, 0.17), (0.02, 0.82, 0.02, 0.17), (0.16, 0.3, -0.12, 0.17), (-0.18, 0.28, 0.1, 0.16)] { d = smin(d, (p - v(x, y, z)).len() - r, 0.04) } d + noise(p * 9.) * 0.022 }, v(-0.45, 0.02, -0.45), v(0.45, 1.1, 0.45), 0.105, LEAF).paint(|p, _| LEAF2.mix(LEAF3, (p.1 - 0.15) * 0.85 + noise(p * 6.) * 0.15));
    for (a, y, r) in [(0.3f32, 0.35, 0.29), (1.5, 0.52, 0.29), (2.7, 0.32, 0.3), (3.9, 0.55, 0.28), (5.2, 0.38, 0.3), (0.7, 0.74, 0.2), (2.4, 0.8, 0.19), (4.6, 0.77, 0.19)] { bush.add(tomato_s(0.113).at(a.sin() * r, y, a.cos() * r)) }
    let mut lav = Mesh::default(); for i in 0..7 { let a = i as f32 * 2.4; let r = 0.05 + 0.03 * (i as f32).sqrt(); let tilt = 0.18 + 0.05 * i as f32; let mut s = stem(0.34, 0.013, 0., hex(0x7fb069)); s.add(ear(0.061, 0.32, 3, 5, hex(0x6931c6), hex(0xe5bcff)).at(0., 0.3, 0.)); lav.add(s.rot(tilt, 0., 0.).at(0., 0., r).rot(0., a, 0.)) } for i in 0..6 { lav.add(leaf_k(0.24, 0.022, 0.7, 0.1, 2, LEAF2, hex(0x9ccf86)).rot(0.35, i as f32 * 1.05 + 0.4, 0.)) }
    let mut wh = Mesh::default(); for i in 0..6 { let a = i as f32 * 2.4; let r = 0.055 * (i as f32).sqrt(); wh.add(wheat_ear(0.62 + 0.06 * (a * 3.).sin(), 0.14).rot(0.08, 0., 0.).at(0., 0., r).rot(0., a, 0.)) } for i in 0..3 { wh.add(leaf_k(0.4, 0.022, 0.9, 0.1, 3, hex(0xb9a040), hex(0xe5c95e)).rot(0.2, i as f32 * 2.1, 0.)) }
    let mut pk = pumpkin(0.3).at(0.02, 0.24, 0.04); for (a, l) in [(0.8f32, 0.34), (2.6, 0.36), (4.3, 0.33), (5.6, 0.3)] { pk.add(leaf(l, 0.16, 0.9, 0.25, LEAF2, LEAF3).rot(0.75, 0., 0.).at(0., 0.03, 0.12).rot(0., a, 0.)) }
    vec![
        md("TULIP", 0.1, false, group![g(0.42, 0.024), leaf(0.43, 0.072, 0.6, 0.35, LEAF2, LEAF3).rot(0.22, 0.4, 0.), leaf(0.38, 0.071, 0.7, 0.35, LEAF2, LEAF3).rot(0.25, 2.6, 0.), leaf(0.3, 0.045, 0.7, 0.35, LEAF2, LEAF3).rot(0.3, 4.4, 0.), tulip_soft(TINT).scale(1.39, 1.28, 1.39).at(0., 0.4, 0.)]),
        md("SUNFLOWER", 0.2, false, group![g(0.98, 0.034), leaf(0.36, 0.13, 0.9, 0.2, LEAF2, LEAF3).rot(1., 1.4, 0.).at(0.02, 0.36, 0.), leaf(0.34, 0.12, 0.9, 0.2, LEAF2, LEAF3).rot(1., 4.5, 0.).at(-0.02, 0.52, 0.), leaf(0.24, 0.09, 0.9, 0.2, LEAF2, LEAF3).rot(0.9, 3., 0.).at(0., 0.68, 0.), sun_head(0.27).rot(-0.62, 0., 0.).at(0., 1.04, 0.07)]),
        md("OAT", 0.25, false, { let mut m = Mesh::default(); for i in 0..5 { let a = i as f32 * 2.4; let r = 0.07 * (i as f32).sqrt(); m.add(oat(0.68 + 0.07 * (a * 3.).sin()).rot(0.1, 0., 0.).at(0., 0., r).rot(0., a, 0.)) } for i in 0..3 { m.add(leaf_k(0.42, 0.03, 0.9, 0.1, 3, hex(0x86a855), hex(0xc4d48a)).rot(0.25, i as f32 * 2.1, 0.)) } m }),
        md("WHEAT", 0.25, false, wh), md("TOMATO", 0.2, false, bush), md("LAVENDER", 0.15, false, lav), md("PUMPKIN", 0.25, true, pk),
        md("SPROUT", 0.1, false, group![g(0.13, 0.018), leaf(0.17, 0.055, 0.8, 0.3, LEAF, LEAF3).rot(0.75, 0.3, 0.).at(0., 0.11, 0.), leaf(0.17, 0.055, 0.8, 0.3, LEAF, LEAF3).rot(0.75, 3.4, 0.).at(0., 0.11, 0.)]),
    ]
}
fn items() -> Vec<Model> {
    let six = |f: &dyn Fn() -> Mesh| { let mut m = Mesh::default(); for i in 0..6 { m.add(f().rot(0., i as f32 * 1.9, 0.).at((i % 3) as f32 * 0.185 - 0.185, 0., (i / 3) as f32 * 0.2 - 0.1)) } m };
    let mut tu = Mesh::default(); for (i, c) in [0xf2466a, 0xffb62e, 0xff8fb4, 0xf2466a, 0xffb62e].iter().enumerate() { let a = i as f32 * 1.2566; tu.add(tulip_soft(hex(*c)).scale(0.85, 0.85, 0.85).rot(0.3, a, 0.).at(a.sin() * 0.075, 0.02, a.cos() * 0.075)) }
    let mut la = Mesh::default(); for i in 0..11 { let a = i as f32 * 2.4; let r = 0.035 * (i as f32).sqrt(); la.add(ell_n(0.032, 0.1, 0.032, 6, 6, if i % 2 == 0 { hex(0x7f5bd8) } else { hex(0xb296fa) }).rot(r * 2., a, 0.).at(a.sin() * r, 0.13, a.cos() * r)) }
    let mut wh = Mesh::default(); for i in 0..8 { let a = i as f32 * 2.4; let r = 0.038 * (i as f32).sqrt(); wh.add(wheat_ear(0.36, 0.04).rot(r * 1.6, a, 0.).at(a.sin() * r * 0.7, 0., a.cos() * r * 0.7)) }
    let sack = blob(&|p: V3| { let b = s_ell(p, v(0., 0.14, 0.), v(0.3, 0.155, 0.2)); let c = s_ell(p, v(0.33, 0.15, 0.), v(0.075, 0.1, 0.12)); smax(smin(b, c, 0.05), 0.005 - p.1, 0.03) }, v(-0.42, -0.06, -0.3), v(0.5, 0.4, 0.3), 0.05, hex(0xf3e6cb));
    vec![
        md("I_TULIP", 0.15, false, wrap(tu, hex(0xfffaf0), CORAL)),
        md("I_SUN", 0.15, false, sun_head(0.25).rot(-PI / 2., 0., 0.).scale(1., 1.2, 1.).at(0., 0.08, 0.)),
        md("I_OAT", 0.15, false, group![{ let mut m = Mesh::default(); for i in 0..6 { let a = i as f32 * 2.4; let r = 0.04 * (i as f32).sqrt(); m.add(oat(0.42).rot(r * 1.6, a, 0.).at(a.sin() * r * 0.7, 0., a.cos() * r * 0.7)) } m }, ring(0.075, 0.03, CORAL).at(0., 0.18, 0.)].rot(0., 0., -PI / 2.).at(-0.26, 0.13, 0.)),
        md("I_WHEAT", 0.15, false, group![wh, ring(0.075, 0.03, TEAL).at(0., 0.18, 0.)].rot(0., 0., -PI / 2.).at(-0.26, 0.13, 0.)),
        md("I_TOMATO", 0.15, false, tray(six(&|| tomato_s(0.095).at(0., 0.17, 0.)))),
        md("I_LAV", 0.15, false, wrap(la, hex(0xe8f3d6), hex(0x7f5bd8))),
        md("I_PUMPKIN", 0.2, false, pumpkin(0.25).at(0., 0.17, 0.)),
        md("I_EGG", 0.12, false, group![rbox(0.6, 0.12, 0.42, 0.04, hex(0x9aa7bd)).at(0., 0.07, 0.), six(&|| ell(0.078, 0.1, 0.078, hex(0xffe9cf)).at(0., 0.17, 0.)).paint(|p, c| if p.0 < -0.09 { hex(0xe8b489) } else { c })]),
        md("I_MILK", 0.15, false, group![lathe(&[(0., 0.), (0.15, 0.), (0.165, 0.02), (0.165, 0.2), (0.15, 0.25), (0.09, 0.3), (0.085, 0.34), (0.1, 0.35), (0.1, 0.375), (0., 0.38)], 16, hex(0xdfe7f0)), ring(0.166, 0.014, hex(0x5aa9e6)).at(0., 0.08, 0.), ring(0.166, 0.014, hex(0x5aa9e6)).at(0., 0.18, 0.), tube(&[v(-0.1, 0.34, 0.), v(-0.09, 0.45, 0.), v(0.09, 0.45, 0.), v(0.1, 0.34, 0.)], 0.015, 0.015, 6, 3, false, hex(0x9aa7bd))].scale(1.05, 0.72, 1.05)),
        md("I_FLOUR", 0.15, false, group![sack, ring(0.075, 0.025, CORAL).rot(0., 0., PI / 2.).scale(1., 1., 1.25).at(0.285, 0.15, 0.), rbox(0.2, 0.012, 0.16, 0.005, hex(0xf6c33c)).at(-0.02, 0.295, 0.)]),
    ]
}
fn plank_roof(w: f32, run: f32, ang: f32, n: usize, a: Col, b: Col) -> Mesh { let mut m = Mesh::default(); for i in 0..n { let t = (i as f32 + 0.5) / n as f32; m.add(rbox(w, 0.09, run / n as f32 + 0.06, 0.03, if i % 2 == 0 { a } else { b }).rot(0.07, 0., 0.).at(0., 0.02, t * run)) } m.rot(ang, 0., 0.) }
fn buildings() -> Vec<Model> {
    // Beet 5.2 x 3.8
    let (w, d) = (5.2f32, 3.8f32); let soil = hex(0x84503a);
    let mut bed = rbox(w - 0.1, 0.22, d - 0.1, 0.04, hex(0x6b3d2c)).at(0., 0.06, 0.); for i in 0..6 { let z = (i as f32 - 2.5) * 0.58; bed.add(blob(&move |p: V3| s_cap(p, v(-w / 2. + 0.3, 0., 0.), v(w / 2. - 0.3, 0., 0.), 0.2, 0.2) + noise(p * 5. + v(z, 0., z)) * 0.022, v(-w / 2., 0.02, -0.3), v(w / 2., 0.3, 0.3), 0.13, soil).scale(1., 0.72, 1.1).at(0., 0.13, z)) }
    for s in [-1f32, 1.] { for y in [0.09, 0.24] { bed.add(rbox(w + 0.1, 0.14, 0.09, 0.03, if y > 0.2 { WOOD } else { WOOD2 }).at(0., y, s * d / 2.)); bed.add(rbox(0.09, 0.14, d, 0.03, if y > 0.2 { WOOD } else { WOOD2 }).at(s * w / 2., y, 0.)) } for z in [-1f32, 1.] { bed.add(rbox(0.17, 0.42, 0.17, 0.04, WOOD3).at(s * w / 2., 0.19, z * d / 2.)) } }
    // Gewächshaus
    let (gw, gd, gh) = (5.7f32, 4.3f32, 1.75f32); let fr = hex(0xf4faf8); let pk = 0.95f32; let slope = (pk / (gd / 2.)).atan(); let run = (gd / 2.).hypot(pk); let (mut gf, mut gg) = (Mesh::default(), Mesh::default()); let gl = hex(0xe2f8ff);
    for s in [-1f32, 1.] {
        for i in 0..=5 { let x = -gw / 2. + gw * i as f32 / 5.; gf.add(rbox(0.08, gh, 0.08, 0.02, fr).at(x, gh / 2., s * gd / 2.)); gf.add(rbox(0.065, 0.065, run, 0.02, fr).rot(s * slope, 0., 0.).at(x, gh + pk / 2., s * gd / 4.)) }
        gf.add(rbox(gw + 0.1, 0.1, 0.12, 0.03, fr).at(0., gh, s * gd / 2.)); gf.add(rbox(gw + 0.1, 0.34, 0.14, 0.04, hex(0xc9dcd9)).at(0., 0.17, s * gd / 2.)); gf.add(rbox(0.09, 0.09, gd, 0.02, fr).at(s * gw / 2., gh, 0.)); gf.add(rbox(0.09, pk, 0.08, 0.02, fr).at(s * gw / 2., gh + pk / 2., 0.));
        gg.add(rbox_k(gw, gh, 0.02, 0.005, 1, gl).at(0., gh / 2., s * gd / 2.)); gg.add(rbox_k(gw, 0.02, run, 0.005, 1, gl).rot(s * slope, 0., 0.).at(0., gh + pk / 2., s * gd / 4.));
    }
    gf.add(rbox(gw + 0.2, 0.12, 0.16, 0.05, TEAL).at(0., gh + pk + 0.02, 0.)); for s in [-1f32, 1.] { gf.add(sph(0.1, SUN).at(s * (gw / 2. + 0.08), gh + pk + 0.1, 0.)) }
    // Hühnerhaus
    let ang = 0.66f32; let mut coop = group![rbox(1.9, 1.1, 1.5, 0.05, CORAL).at(0., 0.95, 0.), prism(&[(-0.75, 0.), (0.75, 0.), (0., 0.6)], 1.88, CORAL).rot(0., PI / 2., 0.).at(0., 1.48, 0.)];
    for i in 0..6 { coop.add(rbox(0.02, 1.08, 1.52, 0.005, hex(0xd94f3e)).at(-0.8 + i as f32 * 0.32, 0.95, 0.)) }
    for s in [-1f32, 1.] { coop.add(plank_roof(2.25, 1.12, ang, 4, TEAL, TEAL2).rot(0., if s > 0. { 0. } else { PI }, 0.).at(0., 2.14, 0.)); for x in [-1f32, 1.] { coop.add(cyl(0.08, 0.08, 0.45, WOOD3).at(x * 0.8, 0., s * 0.6)); coop.add(rbox(0.1, 1.15, 0.1, 0.03, CREAM).at(x * 0.94, 0.95, s * 0.74)) } }
    coop.add(group![rbox(2.3, 0.12, 0.14, 0.05, CREAM).at(0., 2.17, 0.), rbox(0.6, 0.72, 0.06, 0.03, CREAM).at(-0.42, 0.86, 0.75), rbox(0.46, 0.6, 0.06, 0.03, hex(0x5a2c25)).at(-0.42, 0.84, 0.765), rbox(0.52, 0.46, 0.06, 0.03, CREAM).at(0.45, 1.1, 0.75), rbox(0.4, 0.34, 0.06, 0.03, hex(0x8fdcf2)).at(0.45, 1.1, 0.765), rbox(0.05, 0.36, 0.07, 0.01, CREAM).at(0.45, 1.1, 0.77), rbox(0.46, 0.05, 0.9, 0.02, WOOD).rot(0.5, 0., 0.).at(-0.42, 0.25, 1.15)]); for i in 0..5 { let t = i as f32 / 4.; coop.add(rbox(0.46, 0.04, 0.05, 0.015, WOOD2).rot(0.5, 0., 0.).at(-0.42, 0.44 - t * 0.36, 0.84 + t * 0.66)) }
    // Kuhstall
    let mut barn = group![rbox(3., 1.9, 2.1, 0.06, hex(0xd9493b)).at(0., 0.95, 0.), prism(&[(-1.05, 0.), (1.05, 0.), (0., 0.85)], 2.96, hex(0xd9493b)).rot(0., PI / 2., 0.).at(0., 1.88, 0.)];
    for i in 0..9 { barn.add(rbox(0.025, 1.86, 2.13, 0.005, hex(0xc13d31)).at(-1.32 + i as f32 * 0.33, 0.95, 0.)) }
    for s in [-1f32, 1.] { barn.add(plank_roof(3.4, 1.62, 0.68, 5, hex(0x5b6785), hex(0x4c5773)).rot(0., if s > 0. { 0. } else { PI }, 0.).at(0., 2.82, 0.)); for x in [-1f32, 1.] { barn.add(rbox(0.13, 1.95, 0.13, 0.03, CREAM).at(x * 1.48, 0.96, s * 1.04)); } }
    barn.add(group![rbox(3.45, 0.14, 0.18, 0.05, CREAM).at(0., 2.86, 0.), rbox(1.5, 1.45, 0.08, 0.02, CREAM).at(0., 0.74, 1.05), rbox(1.3, 1.32, 0.08, 0.02, hex(0x8f2f27)).at(0., 0.68, 1.07), rbox(1.75, 0.1, 0.05, 0.02, CREAM).rot(0., 0., 0.8).at(0., 0.68, 1.12), rbox(1.75, 0.1, 0.05, 0.02, CREAM).rot(0., 0., -0.8).at(0., 0.68, 1.12), rbox(0.08, 1.32, 0.06, 0.02, CREAM).at(0., 0.68, 1.12)]);
    // Mühle
    let stone = lathe(&[(1.35, 0.), (1.32, 0.45), (1.25, 0.62), (0., 0.62)], 18, hex(0xc3c5c9)).paint(|p, c| if ((p.0.atan2(p.2) * 6.).floor() as i32 + (p.1 / 0.2) as i32) % 2 == 0 { hex(0xb3b6bd) } else { c });
    let mut mill = group![stone, lathe(&[(1.18, 0.6), (1.12, 1.2), (0.98, 2.2), (0.86, 3.1), (0.9, 3.16), (0.9, 3.26), (0., 3.28)], 22, CREAM), ring(1.16, 0.06, WOOD2).at(0., 0.68, 0.), ring(0.9, 0.06, WOOD2).at(0., 3.18, 0.), lathe(&[(0.98, 3.24), (0.98, 3.32), (0.8, 3.62), (0.48, 3.92), (0.12, 4.08), (0., 4.1)], 20, CORAL), sph(0.11, SUN).at(0., 4.16, 0.),
        rbox(0.74, 1.25, 0.12, 0.05, WOOD3).at(0., 0.66, 1.21), rbox(0.58, 1.12, 0.12, 0.05, WOOD).at(0., 0.62, 1.25), sph(0.04, SUN).at(0.18, 0.62, 1.33), rbox(0.5, 0.56, 0.1, 0.04, WOOD2).rot(-0.1, 0., 0.).at(0., 2.05, 0.99), rbox(0.36, 0.42, 0.1, 0.04, hex(0x8fdcf2)).rot(-0.1, 0., 0.).at(0., 2.05, 1.01), rbox(0.05, 0.44, 0.11, 0.01, WOOD2).rot(-0.1, 0., 0.).at(0., 2.05, 1.02), cyl(0.13, 0.13, 0.5, WOOD3).rot(PI / 2., 0., 0.).at(0., 3.38, 0.75)];
    mill.add(ring(1.27, 0.03, hex(0x9da1aa)).at(0., 0.3, 0.));
    let mut sails = group![sph(0.17, SUN).at(0., 0., 0.05)]; for i in 0..4 { let mut b = group![rbox(0.09, 2.1, 0.08, 0.03, WOOD3).at(0., 1.05, 0.), rbox(0.5, 1.45, 0.025, 0.01, hex(0xfffaf0)).at(0.28, 1.3, 0.)]; for k in 0..6 { b.add(rbox(0.56, 0.045, 0.05, 0.015, WOOD2).at(0.28, 0.6 + k as f32 * 0.285, 0.012)) } b.add(rbox(0.045, 1.5, 0.05, 0.015, WOOD2).at(0.54, 1.3, 0.012)); sails.add(b.rot(0., 0., i as f32 * PI / 2.)) }
    // Helferhütte
    let mut hut = group![rbox(1.5, 1.35, 1.4, 0.05, CREAM).at(0., 0.68, 0.), prism(&[(-0.7, 0.), (0.7, 0.), (0., 0.58)], 1.48, CREAM).rot(0., PI / 2., 0.).at(0., 1.33, 0.), rbox(0.6, 1.02, 0.08, 0.03, WOOD3).at(-0.3, 0.52, 0.7), rbox(0.48, 0.92, 0.08, 0.03, LEAF).at(-0.3, 0.48, 0.72), sph(0.035, SUN).at(-0.14, 0.48, 0.78), rbox(0.46, 0.44, 0.08, 0.03, WOOD2).at(0.4, 0.82, 0.7), rbox(0.34, 0.32, 0.08, 0.03, hex(0x8fdcf2)).at(0.4, 0.82, 0.72), rbox(0.5, 0.14, 0.18, 0.04, WOOD).at(0.4, 0.54, 0.78), rbox(1.6, 0.14, 1.5, 0.04, hex(0xb9bcc4)).at(0., 0.07, 0.)];
    for s in [-1f32, 1.] { hut.add(plank_roof(1.85, 1.08, 0.7, 4, SUN, hex(0xf0ae1f)).rot(0., if s > 0. { 0. } else { PI }, 0.).at(0., 1.98, 0.)) } for (i, c) in [0xf2466a, 0xffb62e, 0xff8fb4].iter().enumerate() { hut.add(sph(0.06, hex(*c)).at(0.26 + i as f32 * 0.14, 0.66, 0.8)) } hut.add(rbox(1.9, 0.1, 0.13, 0.04, CREAM).at(0., 2.01, 0.));
    vec![md("BED", 0.3, false, bed), md("GH_FRAME", 0.2, false, gf), md("GH_GLASS", 0., false, gg), md("COOP", 0.5, true, coop), md("BARN", 0.5, true, barn), md("MILL", 0.5, true, mill), md("SAILS", 0., false, sails), md("HUT", 0.5, true, hut),
        md("STAND_S", 0.4, true, stand(5.)), md("STAND_M", 0.4, true, stand(6.6)), md("STAND_L", 0.4, true, stand(8.4)), md("STAND_XL", 0.4, true, stand(10.))]
}
fn planter() -> Mesh {
    let mut m = group![
        lathe(&[(0.22, 0.), (0.25, 0.04), (0.31, 0.38), (0.34, 0.39), (0.34, 0.465),
            (0.33, 0.48), (0.29, 0.48), (0.28, 0.43)], 14, hex(0xc95d3f)),
        lathe(&[(0.305, 0.29), (0.313, 0.34)], 14, CREAM),
        lathe(&[(0.29, 0.43), (0., 0.43)], 14, WOOD3)
    ];
    for i in 0..11 {
        let a = i as f32 * 2.4;
        m.add(leaf_k(0.39, 0.115, 0.65, 0.4, 3, LEAF2, if i % 2 == 0 { LEAF3 } else { LEAF })
            .rot(0.46 + a.sin() * 0.45, a, 0.).at(0.09 * a.sin(), 0.44, 0.09 * a.cos()));
    }
    for (x, y, z, c) in [(-0.15, 0.74, 0.12, CREAM), (0.04, 0.83, -0.1, TINT), (0.18, 0.69, 0.14, TINT)] {
        let mut flower = ell_n(0.063, 0.063, 0.04, 6, 3, SUN);
        for i in 0..7 {
            flower.add(ell_n(0.049, 0.08, 0.028, 5, 3, c).at(0., 0.084, -0.018).rot(0., 0., i as f32 * 0.898));
        }
        m.add(flower.rot(-0.78, x * 2.8, 0.).at(x, y, z));
    }
    m
}
fn stand(w: f32) -> Mesh {
    let mut m = group![
        rbox(w, 0.86, 0.95, 0.04, TEAL2).at(0., 0.45, 0.),
        rbox(w + 0.3, 0.1, 1.35, 0.045, WOOD2).at(0., 0.885, 0.),
        rbox(w + 0.1, 0.14, 1.05, 0.03, WOOD3).at(0., 0.07, 0.)
    ];
    // Bretter und karierte Tischläufer teilen sich die Auflagehöhe der Waren.
    for i in 0..4 {
        let c = if i % 2 == 0 { hex(0xe4a158) } else { hex(0xecaf69) };
        m.add(rbox(w + 0.26, 0.064, 0.317, 0.017, c).at(0., 0.943, (i as f32 - 1.5) * 0.326));
    }
    let n = (w / 0.42) as usize | 1;
    let s = (w + 0.16) / n as f32;
    for i in 0..n {
        let x = -w / 2. - 0.08 + (i as f32 + 0.5) * s;
        let c = if i % 2 == 0 { CORAL } else { CREAM };
        let mut points = vec![(s * 0.5, 0.44), (-s * 0.5, 0.44)];
        for j in 0..=8 {
            let a = j as f32 * PI / 8.;
            points.push((-a.cos() * s * 0.5, -a.sin() * 0.17));
        }
        m.add(prism(&points, 0.05, c).rot(-0.1, 0., 0.).at(x, 0.52, 0.68));
        m.add(rbox(s, 0.037, 0.166, 0.012, c).at(x, 0.963, 0.597));
    }
    for side in [-1f32, 1.] {
        for i in 0..5 {
            for j in 0..7 {
                let c = [CREAM, hex(0xffafa0), hex(0xf3544b)][i % 2 + j % 2];
                let x = side * (w * 0.5 - 0.24 - i as f32 * 0.16);
                let z = -0.52 + j as f32 * 0.16;
                m.add(prism(&[(-0.08,-0.08),(0.08,-0.08),(0.08,0.08),(-0.08,0.08)], 0.012, c)
                    .rot(-PI / 2., 0., 0.).at(x, 0.974, z));
            }
        }
        let x = side * (w / 2. + 0.32);
        m.add(cyl(0.095, 0.071, 2.75, WOOD2).at(x, 0., 0.45));
        m.add(cyl(0.16, 0.13, 0.14, WOOD3).at(x, 0., 0.45));
        m.add(ell(0.158, 0.195, 0.158, hex(0xffde74)).at(x, 2.82, 0.45));
        m.add(lathe(&[(0.18, 0.), (0.18, 0.035), (0.06, 0.12), (0., 0.145)], 10, TEAL).at(x, 2.95, 0.45));
        for y in [0.85, 2.64] { m.add(cyl_n(0.11, 0.11, 0.12, 10, TEAL).at(x, y, 0.45)) }
        m.add(planter().paint(|_, c| if c.3 { CORAL } else { c }).at(x, 0., 0.86));
    }
    let hw = w / 2. + 0.32;
    let sag = |u: f32| 2.32 + u * u * 0.42;
    let pts: Vec<V3> = (0..=8).map(|i| { let u = i as f32 / 4. - 1.; v(u * hw, sag(u), 0.45) }).collect();
    m.add(tube(&pts, 0.021, 0.021, 5, 2, false, WOOD3));
    let k = (w * 1.9) as usize;
    for i in 0..k {
        let u = (i as f32 + 0.5) / k as f32 * 2. - 1.;
        m.add(prism(&[(0., -0.35), (0.203, 0.), (-0.203, 0.)], 0.018, [CORAL, SUN, TEAL, CREAM][i % 4])
            .rot(-0.32, 0., u * 0.18).at(u * hw, sag(u), 0.45));
    }
    m
}
fn belts() -> Vec<Model> {
    let roll = |x: f32, z: f32| cyl_n(0.055, 0.055, 0.05, 8, hex(0x9aa6c4)).rot(0., 0., PI / 2.).at(x, 0.2, z);
    let mut st = group![rbox(0.8, 0.12, 1., 0.012, STEEL).at(0., 0.29, 0.), rbox(0.72, 0.03, 1., 0.004, STEEL2).at(0., 0.362, 0.)]; for s in [-1f32, 1.] { st.add(rbox(0.11, 0.2, 1., 0.03, SUN).at(s * 0.43, 0.32, 0.)); st.add(rbox(0.09, 0.24, 0.12, 0.03, STEEL).at(s * 0.4, 0.12, 0.)); st.add(roll(s * 0.5 - 0.025, 0.)); }
    // Kurve: kommt von -z, geht nach +x. Mittelpunkt (0.5, -0.5).
    let arc = |p: &[(f32, f32)], c: Col| lathe_arc(p, 10, -PI / 2., 0., c).at(0.5, 0., -0.5);
    let cu = group![arc(&[(0.1, 0.23), (0.9, 0.23)], STEEL), arc(&[(0.14, 0.378), (0.86, 0.378)].map(|q| (1.0 - q.0, q.1)), STEEL2),
        arc(&[(0.86, 0.22), (0.985, 0.22), (0.985, 0.40), (0.965, 0.42), (0.88, 0.42), (0.86, 0.40), (0.86, 0.36)], SUN), arc(&[(0.015, 0.22), (0.125, 0.22), (0.14, 0.24), (0.14, 0.40), (0.12, 0.42), (0.03, 0.42), (0.015, 0.4)], SUN), rbox(0.12, 0.24, 0.12, 0.03, STEEL).at(-0.1, 0.12, 0.1), rbox(0.1, 0.24, 0.1, 0.03, STEEL).at(0.36, 0.12, -0.36)];
    let cr = cu.clone().scale(-1., 1., 1.);
    let mut start = group![rbox(1.02, 0.3, 0.3, 0.05, SUN).at(0., 0.34, -0.36)]; for i in 0..4 { start.add(rbox(0.13, 0.31, 0.012, 0.004, DARK).rot(0., 0., 0.5).at(-0.36 + i as f32 * 0.24, 0.34, -0.212)) } start.add(cyl(0.05, 0.05, 0.25, STEEL2).at(0.38, 0.45, -0.38)); start.add(sph(0.075, CORAL).at(0.38, 0.74, -0.38));
    let arm = group![cyl(0.2, 0.16, 0.16, STEEL), sph(0.13, SUN).at(0., 0.2, 0.), line(v(0., 0.2, 0.), v(0., 0.95, 0.12), 0.07, 0.055, SUN), sph(0.09, STEEL).at(0., 0.95, 0.12)];
    let fore = group![line(v(0., 0., 0.), v(0., -0.1, 0.6), 0.05, 0.04, SUN), sph(0.065, STEEL).at(0., -0.1, 0.6), group![tube(&[v(0., -0.12, 0.6), v(0.11, -0.2, 0.64), v(0.05, -0.33, 0.62)], 0.022, 0.016, 6, 3, false, STEEL2)].mirror()];
    let mut spr = group![cyl(0.3, 0.2, 0.12, STEEL), cyl(0.05, 0.045, 0.62, hex(0x9aa6c4)).at(0., 0.1, 0.), ring(0.06, 0.02, CORAL).at(0., 0.4, 0.)]; spr.add(tube(&[v(0.12, 0.06, 0.), v(0.34, 0.03, 0.1), v(0.42, 0.03, 0.3)], 0.03, 0.03, 7, 3, false, TEAL));
    let mut crate_ = rbox(0.8, 0.62, 0.8, 0.03, hex(0xc98f50)).at(0., 0.36, 0.); for s in [-1f32, 1.] { for y in [0.1, 0.62] { crate_.add(rbox(0.94, 0.13, 0.08, 0.025, WOOD).at(0., y, s * 0.42)); crate_.add(rbox(0.08, 0.13, 0.94, 0.025, WOOD).at(s * 0.42, y, 0.)) } for z in [-1f32, 1.] { crate_.add(rbox(0.13, 0.7, 0.13, 0.03, WOOD3).at(s * 0.4, 0.36, z * 0.4)) } crate_.add(rbox(0.8, 0.1, 0.05, 0.02, WOOD).rot(0., 0., 0.6 * s).at(0., 0.36, s * 0.41)) } for i in [-1f32, 1.] { crate_.add(rbox(0.14, 0.07, 0.94, 0.02, hex(0xe0aa6a)).at(i * 0.4, 0.71, 0.)); crate_.add(rbox(0.94, 0.07, 0.14, 0.02, WOOD).at(0., 0.715, i * 0.4)) } crate_.add(rbox(0.68, 0.03, 0.68, 0.01, hex(0x6b4526)).at(0., 0.67, 0.)); crate_.add(rbox(0.3, 0.2, 0.03, 0.02, CREAM).at(0., 0.38, 0.44));
    vec![md("BELT", 0.12, false, st), md("BELT_R", 0.1, false, cu), md("BELT_L", 0.1, false, cr), md("BELT_START", 0.1, false, start),
        md("CHEVRON", 0., false, group![rbox(0.3, 0.012, 0.075, 0.005, hex(0xaab6d6)).rot(0., 0.72, 0.).at(0.095, 0., 0.), rbox(0.3, 0.012, 0.075, 0.005, hex(0xaab6d6)).rot(0., -0.72, 0.).at(-0.095, 0., 0.)]),
        md("ARM_BASE", 0.15, false, arm), md("ARM_FORE", 0.1, false, fore), md("SPRINKLER", 0.2, true, spr), md("SPR_HEAD", 0.1, false, group![rbox(0.56, 0.08, 0.1, 0.03, TEAL), sph(0.085, SUN).at(0., 0.04, 0.), cyl(0.035, 0.05, 0.08, SUN).rot(0., 0., -1.2).at(0.26, 0.02, 0.), cyl(0.035, 0.05, 0.08, SUN).rot(0., 0., 1.2).at(-0.26, 0.02, 0.)]), md("DROP", 0., false, ell_n(0.032, 0.045, 0.032, 6, 5, hex(0x9fe6ff))), md("CRATE", 0.25, true, crate_)]
}
fn nature() -> Vec<Model> {
    let tree = |bl: Vec<(f32, f32, f32, f32)>, a: Col, b: Col| { let lo = bl.iter().map(|q| q.1 - q.3).fold(9., f32::min); let hi = bl.iter().map(|q| q.1 + q.3).fold(0., f32::max); let bl2 = bl.clone();
        group![tube(&[v(0., -0.05, 0.), v(0.05, 0.5, 0.02), v(0., 1.1, 0.), v(0.04, 1.6, 0.)], 0.21, 0.12, 9, 3, false, hex(0x99653c)), line(v(0.02, 0.9, 0.), v(0.42, 1.35, 0.1), 0.085, 0.06, hex(0x99653c)), lathe(&[(0.36, 0.), (0.26, 0.06), (0.19, 0.2)], 9, hex(0x99653c)),
        blob(&move |p: V3| { let mut d = 9f32; for q in &bl2 { d = smin(d, (p - v(q.0, q.1, q.2)).len() - q.3, 0.16) } d + noise(p * 5.2) * 0.055 + noise(p * 11.) * 0.02 }, v(-1.7, lo - 0.2, -1.7), v(1.7, hi + 0.2, 1.7), 0.202, a).paint(move |p, _| a.mix(b, (p.1 - lo) / (hi - lo) * 1.05 - 0.05 + noise(p * 4.) * 0.12))] };
    let shape1 = vec![(0., 1.9, 0., 0.85), (0.6, 1.75, 0.25, 0.55), (-0.6, 1.8, -0.1, 0.58), (0.15, 2.5, -0.1, 0.62), (-0.15, 1.75, 0.6, 0.5), (0.1, 1.8, -0.62, 0.5)]; let shape2 = vec![(0., 1.75, 0., 0.78), (0.05, 2.35, 0., 0.68), (0., 2.9, 0.03, 0.46), (0.4, 1.7, 0.3, 0.45), (-0.42, 1.75, 0.2, 0.45)];
    let bush = |s: f32, a: Col, b: Col| blob(&move |p: V3| { let mut d = s_ell(p, v(0., 0.3, 0.), v(0.5, 0.42, 0.42)); for (x, y, z, r) in [(0.32, 0.3, 0.12, 0.3), (-0.3, 0.34, 0.05, 0.32), (0.05, 0.52, -0.05, 0.3), (0., 0.28, 0.3, 0.27)] { d = smin(d, (p - v(x, y, z)).len() - r, 0.08) } smax(d + noise(p * 8. + v(s, s, 0.)) * 0.03, -0.02 - p.1, 0.02) }, v(-0.8, -0.1, -0.7), v(0.8, 1., 0.7), 0.12, a).paint(move |p, _| a.mix(b, p.1 * 1.15 + noise(p * 6.) * 0.12));
    let mut hedge = blob(&|p: V3| { let q = v((p.0.abs() - 0.62).max(0.), (p.1 - 0.42).abs() - 0.3, p.2.abs() - 0.18); let b = v(q.0, q.1.max(0.), q.2.max(0.)).len() - 0.12; b + noise(p * 9.) * 0.025 }, v(-0.95, -0.02, -0.5), v(0.95, 1., 0.5), 0.153, LEAF).paint(|p, _| hex(0x186c4b).mix(hex(0x81bf4e), p.1 * 1.0 + noise(p * 6.) * 0.12 - 0.05)); for i in 0..5 { hedge.add(sph(0.045, if i % 2 == 0 { hex(0xffffff) } else { hex(0xffb3c9) }).at(-0.55 + i as f32 * 0.27, 0.55 + 0.12 * (i as f32 * 2.).sin(), 0.32)) }
    let mut tuft = Mesh::default(); for i in 0..6 { tuft.add(leaf_k(0.2 + 0.06 * (i as f32 * 1.7).sin(), 0.022, 0.8, 0.15, 2, hex(0x7fbf45), hex(0xb6e36a)).rot(0.28, i as f32 * 1.05, 0.).at(0.03 * (i as f32).sin(), 0., 0.03 * (i as f32).cos())) }
    let mut fl = stem(0.17, 0.012, 0., LEAF); for i in 0..6 { fl.add(leaf_k(0.075, 0.03, 0.4, 0.2, 2, TINT, TINT).rot(1.25, i as f32 * 1.047, 0.).at(0., 0.17, 0.)) } fl.add(sph(0.026, SUN).at(0., 0.18, 0.));
    let rock = |s: f32| blob(&move |p: V3| s_ell(p, v(0., 0.1, 0.), v(0.42, 0.28, 0.34)) + noise(p * 3.1 + v(s, 0., s)) * 0.06, v(-0.6, -0.15, -0.6), v(0.6, 0.6, 0.6), 0.13, hex(0xc6cbd2)).paint(|p, c| c.mix(hex(0x9ea6b3), 0.6 - p.1 * 1.6));
    let post = |h: f32| group![rbox(0.13, h, 0.13, 0.03, CREAM).at(0., h / 2., 0.), rbox(0.17, 0.05, 0.17, 0.02, CREAM).at(0., h, 0.)];
    let mut barrow = group![blob(&|p: V3| { let o = smax(s_ell(p, v(0., 0.45, 0.), v(0.4, 0.3, 0.55)), p.1 - 0.52, 0.03); smax(o, -s_ell(p, v(0., 0.52, 0.), v(0.33, 0.24, 0.47)), 0.03) }, v(-0.5, 0.05, -0.65), v(0.5, 0.7, 0.65), 0.075, TEAL), ring(0.17, 0.055, DARK).rot(0., 0., PI / 2.).at(0., 0.2, 0.62), cyl(0.05, 0.05, 0.12, SUN).rot(0., 0., PI / 2.).at(0.06, 0.2, 0.62), ell(0.31, 0.16, 0.44, hex(0x7a4b36)).at(0., 0.44, 0.)];
    for s in [-1f32, 1.] { barrow.add(tube(&[v(s * 0.08, 0.2, 0.62), v(s * 0.24, 0.27, 0.1), v(s * 0.28, 0.45, -0.75), v(s * 0.28, 0.5, -0.95)], 0.032, 0.032, 7, 3, false, WOOD2)); barrow.add(line(v(s * 0.26, 0.32, -0.3), v(s * 0.28, 0., -0.4), 0.03, 0.03, STEEL)) } for (i, c) in [0xf2466a, 0xffb62e, 0xff8fb4, 0x9d7bf0].iter().enumerate() { let a = i as f32 * 1.6; barrow.add(group![line(v(0., 0., 0.), v(0., 0.2, 0.), 0.015, 0.015, LEAF), tulip_soft(hex(*c)).at(0., 0.19, 0.)].at(a.sin() * 0.14, 0.54, a.cos() * 0.24)) }
    vec![md("TREE_A", 0.7, false, tree(shape1.clone(), hex(0x3f8f47), hex(0x9bd75c))), md("TREE_B", 0.7, false, tree(shape2, hex(0x2f7f55), hex(0x7ccb6a))), md("TREE_C", 0.7, false, tree(shape1, hex(0xe57ba0), hex(0xffd3df))), md("BUSH", 0.3, true, bush(0., hex(0x3f8f47), hex(0x9ad65c))), md("HEDGE", 0.3, true, hedge), md("ROCK", 0.3, true, rock(0.4)), md("TUFT", 0., false, tuft), md("FLOWER", 0., false, fl),
        md("FENCE", 0.25, true, group![post(0.78).at(-0.6, 0., 0.), rbox(1.2, 0.1, 0.055, 0.025, CREAM).at(0., 0.6, 0.), rbox(1.2, 0.1, 0.055, 0.025, CREAM).at(0., 0.32, 0.)]), md("BARROW", 0.25, true, barrow)]
}
fn coin() -> Mesh {
    let edge = hex(0xbe5c0c);
    let gold = hex(0xffbf18);
    let mut m = group![
        lathe(&[(0., -0.07), (0.28, -0.07), (0.32, -0.042), (0.32, 0.045), (0.294, 0.071),
            (0.258, 0.071), (0.244, 0.045)], 36, gold).paint(|p,c| c.mix(edge, (0.04 - p.1) * 9.)),
        lathe(&[(0.244, 0.045), (0.227, 0.022), (0., 0.022)], 36, hex(0xe47a09)),
        lathe_arc(&[(0.305, 0.066), (0.266, 0.075)], 10, -1.43, -0.1, hex(0xfff9a4))
    ].rot(PI / 2., 0., 0.);
    for i in 0..5 {
        let a = i as f32 * 2. * PI / 5.;
        let ray = |r: f32, c: Col| prism(&[(0., -0.023), (r * 0.38, r * 0.5), (0., r), (-r * 0.38, r * 0.5)], 0.028, c).rot(0., 0., a);
        m.add(ray(0.221, edge).at(0., -0.016, 0.045));
        m.add(ray(0.204, hex(0xffe44b)).at(0., 0.008, 0.072));
    }
    m
}
/// Sichel: breite Klinge mit dickem Rücken und hellem Schliff, runder Holzgriff.
fn sickle() -> Mesh {
    let (rim, steel, shine) = (hex(0x47608a), hex(0x93b6da), hex(0xdff2ff));
    let rows: Vec<_> = (0..=30).map(|j| {
        let f = j as f32 / 30.; let a = -0.42 + f * 3.25; let r = 0.4 + 0.03 * f; let w = 0.012 + 0.27 * ((0.14 + 0.86 * f) * PI).sin().max(0.).powf(0.8);
        let p = |t: f32, z: f32| v(a.cos() * (r - w * t), a.sin() * (r - w * t), z * (1. - f * 0.45));
        vec![(p(0., 0.06), rim), (p(0.15, 0.06), rim), (p(0.18, 0.052), steel), (p(0.72, 0.026), steel), (p(0.75, 0.024), shine), (p(1., 0.), shine), (p(0.75, -0.024), shine), (p(0.18, -0.052), steel), (p(0., -0.06), rim)]
    }).collect();
    let grip = group![
        lathe(&[(0., -0.02), (0.07, -0.015), (0.108, 0.03), (0.112, 0.08), (0.084, 0.19), (0.092, 0.33), (0.078, 0.42), (0., 0.43)], 18, hex(0xd58a43)).paint(|p, c| c.mix(hex(0xa65a28), (0.12 - p.1) * 5.)),
        cyl(0.089, 0.083, 0.085, CORAL).at(0., 0.375, 0.), cyl(0.05, 0.036, 0.1, rim).at(0., 0.45, 0.)
    ].at(0., -0.5, 0.).scale(1.3, 1.08, 1.3).rot(0., 0., -0.42);
    group![loft(&rows), grip.at(0.335, -0.14, 0.)].rot(0., 0., 0.75)
}
/// Komposthaufen in einem offenen Lattenkasten.
fn compost() -> Mesh {
    let mut m = Mesh::default(); let soil = hex(0x6b4428);
    for x in [-1f32, 1.] { for z in [-1f32, 1.] { m.add(rbox(0.12, 0.72, 0.12, 0.03, WOOD3).at(x * 0.46, 0.36, z * 0.4)) } }
    for (k, y) in [0.14, 0.34, 0.54].into_iter().enumerate() { let c = if k % 2 == 0 { WOOD } else { WOOD2 }; for q in [-1f32, 1.] { if k < 2 || q < 0. { m.add(rbox(1., 0.14, 0.06, 0.02, c).at(0., y, q * 0.42)) } m.add(rbox(0.06, 0.14, 0.86, 0.02, c).at(q * 0.48, y, 0.)) } }
    m.add(blob(&|p: V3| s_ell(p, v(0., 0.3, -0.02), v(0.47, 0.42, 0.42)) + noise(p * 7.) * 0.02, v(-0.6, 0.05, -0.6), v(0.6, 0.9, 0.6), 0.05, soil).paint(|p, c| c.mix(hex(0x8f6238), (p.1 - 0.45) * 3.)));
    for i in 0..7 { let a = i as f32 * 2.4; let r = 0.12 + 0.03 * i as f32; m.add(leaf_k(0.2, 0.07, 0.6, 0.15, 3, if i % 3 == 0 { hex(0xe8b13c) } else { LEAF }, LEAF2).rot(0.9, a, 0.).at(a.sin() * r, 0.7 - r * r * 1.6, a.cos() * r)) }
    m.add(rbox(0.34, 0.26, 0.04, 0.03, CREAM).at(0., 0.3, 0.475)); for q in [-1f32, 1.] { m.add(leaf_k(0.17, 0.06, 0., 0., 3, LEAF2, LEAF).rot(0., 0., q * 0.7).at(0., 0.23, 0.505)) }
    m
}
fn misc() -> Vec<Model> {
    let hay = group![cyl(0.42, 0.42, 0.72, hex(0xf0c95a)).rot(0., 0., PI / 2.).at(0.36, 0.42, 0.), ring(0.425, 0.022, CORAL).rot(0., 0., PI / 2.).at(0.17, 0.42, 0.), ring(0.425, 0.022, CORAL).rot(0., 0., PI / 2.).at(-0.17, 0.42, 0.), ring(0.27, 0.02, hex(0xd3a63c)).rot(0., 0., PI / 2.).at(0.36, 0.42, 0.), ring(0.13, 0.02, hex(0xd3a63c)).rot(0., 0., PI / 2.).at(0.36, 0.42, 0.)];
    let mut trough = group![rbox(1.5, 0.1, 0.5, 0.03, WOOD3).at(0., 0.1, 0.), rbox(1.36, 0.05, 0.38, 0.01, hex(0x74d0ee)).at(0., 0.3, 0.)]; for s in [-1f32, 1.] { trough.add(rbox(1.5, 0.3, 0.08, 0.03, WOOD).at(0., 0.22, s * 0.23)); trough.add(rbox(0.08, 0.3, 0.5, 0.03, WOOD2).at(s * 0.72, 0.22, 0.)) }
    let mut pallet = Mesh::default(); for i in 0..5 { pallet.add(rbox(1.9, 0.06, 0.24, 0.02, if i % 2 == 0 { WOOD } else { WOOD2 }).at(0., 0.13, (i as f32 - 2.) * 0.29)) } for x in [-0.8, 0., 0.8] { pallet.add(rbox(0.14, 0.1, 1.4, 0.02, WOOD3).at(x, 0.05, 0.)) }
    let mut contact = lathe(&[(0.5, 0.), (0.28, 0.), (0., 0.)], 12, DARK);
    for q in &mut contact.v {
        let r = q.p.len() * 2.;
        q.ao = (1. - r).max(0.).powf(1.5);
    }
    vec![md("CONTACT", 0., false, contact), md("PLANTER", 0.33, true, planter()), md("HAY", 0.25, true, hay), md("TROUGH", 0.2, true, trough), md("PALLET", 0.15, true, pallet),
        md("BILL", 0.05, false, group![rbox(0.46, 0.085, 0.25, 0.015, hex(0x57b86a)).at(0., 0.045, 0.), rbox(0.11, 0.092, 0.258, 0.012, hex(0xe4f7cf)).at(0., 0.045, 0.), cyl_n(0.045, 0.045, 0.006, 10, hex(0xbfe8ac)).at(0.14, 0.088, 0.), cyl_n(0.045, 0.045, 0.006, 10, hex(0xbfe8ac)).at(-0.14, 0.088, 0.)]),
        md("COIN", 0.025, false, coin()),
        md("REGISTER", 0.2, false, group![rbox(0.62, 0.2, 0.5, 0.05, TEAL).at(0., 0.1, 0.), rbox(0.56, 0.24, 0.2, 0.05, TEAL2).at(0., 0.3, 0.12), rbox(0.4, 0.12, 0.03, 0.02, hex(0xd8f7c4)).at(0., 0.34, 0.225), rbox(0.44, 0.03, 0.2, 0.01, CREAM).rot(0.2, 0., 0.).at(0., 0.215, -0.1), sph(0.04, CORAL).at(0.22, 0.44, 0.12)]),
        md("WING", 0., false, group![leaf(0.17, 0.085, 0.2, 0.1, TINT, TINT).rot(0., 0., -1.1), leaf(0.12, 0.065, 0.2, 0.1, TINT_DARK, TINT).rot(0., 0., -2.1)].rot(-PI / 2., 0., 0.)),
        md("ARROW", 0., false, group![prism(&[(0., 0.), (0.36, 0.38), (-0.36, 0.38)], 0.16, SUN), rbox(0.32, 0.42, 0.16, 0.03, SUN).at(0., 0.54, 0.), prism(&[(0., -0.1), (0.5, 0.44), (-0.5, 0.44)], 0.1, CREAM).at(0., 0., -0.05), rbox(0.46, 0.5, 0.1, 0.03, CREAM).at(0., 0.6, -0.05)]),
        md("STAR", 0., false, { let mut m = Mesh::default(); for i in 0..5 { m.add(prism(&[(0., 0.), (0.05, 0.07), (0., 0.19), (-0.05, 0.07)], 0.05, hex(0xffe066)).rot(0., 0., i as f32 * 1.2566)) } m }),
        md("PUFF", 0., false, ell_n(0.12, 0.12, 0.12, 9, 6, hex(0xfffaf0))),
        md("K_BOOTS", 0.2, false, { let b = group![lathe(&[(0.115, 0.1), (0.125, 0.2), (0.14, 0.42), (0.155, 0.5), (0.13, 0.5), (0., 0.44)], 16, TEAL), ring(0.145, 0.024, CREAM).at(0., 0.49, 0.), blob(&|p: V3| smax(smin(s_ell(p, v(0., 0.12, 0.11), v(0.135, 0.11, 0.21)), s_ell(p, v(0., 0.16, 0.), v(0.125, 0.16, 0.13)), 0.05), 0.045 - p.1, 0.02), v(-0.2, 0., -0.2), v(0.2, 0.4, 0.4), 0.05, TEAL), rbox(0.27, 0.055, 0.46, 0.025, DARK).at(0., 0.03, 0.08)]; group![b.clone().rot(0., -0.15, 0.).at(0.17, 0., 0.05), b.rot(0., 0.12, 0.).at(-0.17, 0., -0.05)] }),
        md("COMPOST", 0.2, true, compost()),
        md("K_SICKLE", 0.04, false, sickle()),
        md("K_HAMMER", 0.1, false, group![line(v(0., 0., 0.), v(0., 0.72, 0.), 0.05, 0.045, WOOD), rbox(0.5, 0.22, 0.22, 0.05, STEEL2).at(0., 0.78, 0.), rbox(0.08, 0.26, 0.26, 0.04, STEEL).at(0.24, 0.78, 0.), rbox(0.08, 0.26, 0.26, 0.04, STEEL).at(-0.24, 0.78, 0.)].rot(0., 0., 0.5)),
        md("K_BASKET", 0.2, false, group![basket(), tube(&[v(-0.26, 0.36, 0.), v(-0.18, 0.62, 0.), v(0.18, 0.62, 0.), v(0.26, 0.36, 0.)], 0.024, 0.024, 8, 5, false, WOOD2)]),
        md("K_TRASH", 0.1, false, group![rbox(0.8, 0.2, 0.3, 0.05, CORAL).rot(0., 0., 0.78), rbox(0.8, 0.2, 0.3, 0.05, CORAL).rot(0., 0., -0.78)]),
        md("K_FIELD", 0.2, false, group![rbox(1.1, 0.16, 0.9, 0.06, hex(0x9fd95a)), rbox(0.09, 0.5, 0.09, 0.03, CREAM).at(-0.4, 0.25, -0.3), rbox(0.09, 0.5, 0.09, 0.03, CREAM).at(0.4, 0.25, -0.3), rbox(0.9, 0.08, 0.05, 0.02, CREAM).at(0., 0.36, -0.3), line(v(0.05, 0.05, 0.12), v(0.05, 0.6, 0.12), 0.03, 0.03, WOOD3), prism(&[(0., 0.), (0.32, 0.12), (0., 0.24)], 0.03, CORAL).at(0.05, 0.36, 0.12)])]
}
pub fn models() -> Vec<Model> { let mut l = crops(); l.extend(items()); l.extend(buildings()); l.extend(belts()); l.extend(nature()); l.extend(misc()); l }
