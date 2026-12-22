//! Figuren und Tiere. Blickrichtung +z, Drehpunkt jedes Teils im Ursprung.
use crate::{geo::*, group, md, Model};
const DENIM: Col = hex(0x3b6cc9); const DENIM2: Col = hex(0x2f57a8); const GOLD: Col = hex(0xffc83d); const DARK: Col = hex(0x2c211e);

fn torso_r(y: f32) -> f32 { let p = [(-0.08, 0.17), (0., 0.232), (0.1, 0.25), (0.24, 0.232), (0.38, 0.19), (0.46, 0.13), (0.52, 0.075)]; for w in p.windows(2) { if y <= w[1].0 { let t = ((y - w[0].0) / (w[1].0 - w[0].0)).clamp(0., 1.); let t = t * t * (3. - 2. * t) * 0.35 + t * 0.65; return w[0].1 + (w[1].1 - w[0].1) * t } } 0.07 }
const FLAT: f32 = 0.84;
fn shell(o: f32, y0: f32, y1: f32, c: Col) -> Mesh { let n = if y1 - y0 < 0.1 { 1 } else { 8 }; let mut p = vec![(torso_r(y0) - 0.02, y0)]; for i in 0..=n { let y = y0 + (y1 - y0) * i as f32 / n as f32; p.push((torso_r(y) + o, y)) } p.push((torso_r(y1) - 0.02, y1 + 0.004)); lathe(&p, 16, c).scale(1., 1., FLAT) }
/// Aufgenähtes Stück Stoff auf dem Oberkörper mit runden Ecken.
fn patch(o: f32, a: f32, y0: f32, y1: f32, at: f32, c: Col) -> Mesh {
    let n = 4; let mut m = Mesh::default();
    for i in 0..n { let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let w = |t: f32| a * (1. - (t * 2. - 1.).abs().powi(6) * 0.22); let (ya, yb) = (y0 + (y1 - y0) * t0, y0 + (y1 - y0) * t1); let am = (w(t0) + w(t1)) / 2.;
        m.add(lathe_arc(&[(torso_r(ya) + o, ya), (torso_r(yb) + o, yb)], 7, at - am, at + am, c)); }
    let k = 14; let e: Vec<V3> = (0..k).map(|i| { let q = i as f32 / k as f32 * 6.2832; let (s, cs) = q.sin_cos(); let f = |x: f32| x.signum() * x.abs().powf(0.45); let y = (y0 + y1) / 2. + f(cs) * (y1 - y0) / 2.; let an = at - f(s) * a * 0.95; let r = torso_r(y) + o - 0.002; v(r * an.sin(), y, r * an.cos()) }).collect();
    m.add(tube(&e, 0.009, 0.009, 5, 1, true, c)); m.scale(1., 1., FLAT)
}
fn strap(x: f32, c: Col, o: f32) -> Mesh { let f = |x: f32, y: f32, s: f32| { let r = torso_r(y) + o; let z = (r * r - x * x).max(0.0004).sqrt() * FLAT * s; v(x, y, z) };
    tube(&[f(x * 1.05, 0.3, 1.), f(x, 0.38, 1.), v(x, 0.462, 0.06), v(x, 0.475, 0.), v(x * 0.95, 0.46, -0.07), f(x * 0.7, 0.36, -1.), f(x * 0.3, 0.2, -1.)], 0.024, 0.024, 7, 3, false, c) }

fn skull(p: V3) -> f32 { let a = s_ell(p, v(0., 0.285, -0.01), v(0.285, 0.275, 0.268)); let b = s_ell(p, v(0., 0.17, 0.035), v(0.235, 0.165, 0.215)); smin(a, b, 0.12) }
fn head() -> Mesh {
    let z = |x: f32, y: f32| front(&skull, x, y);
    let mut m = blob(&skull, v(-0.34, -0.03, -0.34), v(0.34, 0.62, 0.34), 0.061, TINT);
    m.add(lathe(&[(0.077, -0.07), (0.075, 0.08)], 10, TINT));
    m.add(ell_n(0.037, 0.029, 0.035, 12, 7, Col(248, 204, 184, true)).at(0., 0.2, z(0., 0.2) + 0.012));
    let white = hex(0xfffdf6);
    let eye = group![
        ell_n(0.055, 0.072, 0.023, 16, 8, white),
        ell_n(0.044, 0.059, 0.022, 16, 8, DARK).at(-0.004, 0.002, 0.013),
        ell_n(0.027, 0.017, 0.009, 10, 6, hex(0x97522d)).at(-0.005, -0.031, 0.025),
    ].rot(-0.06, 0.39, 0.).at(0.109, 0.253, z(0.109, 0.253));
    let q = |x: f32, y: f32| v(x, y, z(x, y) + 0.004);
    m.add(group![
        ell_n(0.05, 0.068, 0.051, 8, 5, TINT).at(0.28, 0.23, 0.),
        ell(0.023, 0.037, 0.031, Col(245, 180, 161, true)).at(0.303, 0.23, 0.02),
        eye,
        tube(&[q(0.067, 0.348), q(0.108, 0.36), q(0.153, 0.344)], 0.013, 0.007, 5, 4, false, hex(0x533023)),
        ell_n(0.049, 0.029, 0.012, 12, 6, Col(255, 158, 168, true)).rot(0.36, 0.7, 0.).at(0.167, 0.166, z(0.167, 0.166)),
    ].mirror());
    for x in [-0.108, 0.108] {
        m.add(ell_n(0.016, 0.016, 0.016, 10, 6, white).at(x - 0.012, 0.279, z(x - 0.012, 0.279) + 0.031));
    }
    m.add(tube(&[q(-0.065, 0.141), q(-0.038, 0.114), q(0., 0.106), q(0.038, 0.114), q(0.065, 0.141)], 0.012, 0.012, 6, 3, false, hex(0x762e30)));
    m
}
/// Haare: Schale um den Kopf, Gesicht ausgespart.
fn hair(f: impl Fn(V3, f32) -> f32, lo: V3, face_y: f32) -> Mesh {
    let g = move |p: V3| { let s = skull(p) - 0.034 - 0.012 * (p.0 * 34. + p.1 * 9. + p.2 * 6.).sin(); let cut = s_ell(p, v(0., face_y, 0.27), v(0.235, 0.235, 0.24)); let low = 0.2 - p.1 - (p.2 * -0.9).max(-0.05) * 0.9; let s = smax(smax(s, -cut, 0.05), low, 0.05); f(p, s) };
    blob(&g, lo, v(0.42, 0.8, 0.4), 0.058, TINT)
        .paint(|p, _| TINT_DARK.mix(TINT, 0.46 + p.1 * 0.65 + 0.27 * (p.0 * 34. + p.1 * 9. + p.2 * 6.).cos()))
}
fn hairs() -> Vec<Model> { let lo = v(-0.42, -0.2, -0.52); vec![
    md("HAIR_SHORT", 0.2, false, hair(|p, s| { let q = s_ell(p, v(0.07, 0.56, 0.12), v(0.21, 0.09, 0.16)); smin(s, q, 0.09) }, lo, 0.21)),
    md("HAIR_BOB", 0.2, false, hair(|p, s| { let side = smax(s_ell(p, v(0., 0.2, -0.05), v(0.355, 0.31, 0.31)), -s_ell(p, v(0., 0.12, 0.24), v(0.25, 0.42, 0.31)), 0.05); smin(s, smax(side, 0.03 - p.1, 0.04), 0.06) }, lo, 0.2)),
    md("HAIR_UNDER", 0.2, false, group![hair(|p, s| { let side = smax(s_ell(p, v(0., 0.2, -0.05), v(0.32, 0.3, 0.3)), -s_ell(p, v(0., 0.12, 0.24), v(0.25, 0.42, 0.31)), 0.05); smax(smin(s, smax(side, 0.07 - p.1, 0.04), 0.06), p.1 - 0.375 - p.2 * 0.1, 0.02) }, lo, 0.2),
        ell_n(0.132, 0.056, 0.065, 12, 6, TINT).rot(-0.15, -0.3, 0.25).at(-0.075, 0.424, 0.198),
        ell_n(0.102, 0.052, 0.057, 12, 6, TINT).rot(-0.15, 0.45, -0.44).at(0.113, 0.417, 0.18),
        ell_n(0.046, 0.095, 0.065, 9, 6, TINT).rot(0.23, 0.6, 0.39).at(0.222, 0.332, 0.145).mirror()
    ]),
    md("HAIR_BUN", 0.2, false, group![hair(|p, s| smin(s, (p - v(0., 0.64, -0.15)).len() - 0.151, 0.04), lo, 0.2), ring(0.14, 0.026, hex(0xef4963)).rot(-0.25, 0., 0.).at(0., 0.563, -0.122)]),
    md("HAIR_TAIL", 0.2, false, group![hair(|p, s| { let t = s_cap(p, v(0., 0.4, -0.34), v(0.075, 0.065, -0.39), 0.129, 0.081); smin(s, t, 0.03) }, lo, 0.2), ring(0.116, 0.023, hex(0xffc83d)).rot(1.2, 0., 0.).at(0., 0.42, -0.31)]),
    md("HAIR_CURL", 0.2, false, hair(|p, s| { let mut d = s; for i in 0..15 { let a = i as f32 * 2.4; let y = 0.62 - i as f32 * 0.026; let r = (0.33f32.powi(2) - ((y - 0.3) * 1.02).powi(2)).max(0.).sqrt(); let c = v(a.sin() * r, y, a.cos() * r - 0.03); if c.2 > 0.1 && c.1 < 0.45 { continue } d = smin(d, (p - c).len() - 0.095, 0.03) } d }, lo, 0.2)),
] }
fn hats() -> Vec<Model> {
    let (a, b) = (hex(0xffdb77), hex(0xe4a246));
    let red = hex(0xe33048);
    let mut straw = group![
        lathe(&[(0.27, 0.012), (0.36, -0.021), (0.45, 0.022), (0.47, 0.044),
            (0.47, 0.062), (0.46, 0.075), (0.446, 0.075), (0.361, 0.02), (0.27, 0.05)], 40, a)
            .paint(|p,c| c.mix(b, (p.0.hypot(p.2) - 0.439) * 40.)),
        lathe(&[(0.29, 0.), (0.311, 0.08), (0.29, 0.17), (0.254, 0.222),
            (0.184, 0.25), (0.11, 0.231), (0., 0.216)], 28, a),
        lathe(&[(0.31, 0.028), (0.32, 0.055), (0.31, 0.135), (0.298, 0.147)], 28, red),
        lathe(&[(0.296, 0.149), (0.294, 0.16)], 28, b),
    ];
    // Margerite und Blätter am Hutband, auch aus der Vogelperspektive sichtbar.
    let mut pin = group![
        ell(0.062, 0.062, 0.043, hex(0xffa31b)).at(0., 0., 0.029),
        ell(0.048, 0.115, 0.023, hex(0x27865c)).rot(0., 0., 0.9).at(-0.107, 0.047, -0.012),
        ell(0.042, 0.1, 0.023, hex(0x63ad43)).rot(0., 0., -0.68).at(0.083, 0.084, -0.017)
    ];
    for i in 0..8 {
        pin.add(ell_n(0.039, 0.064, 0.029, 7, 4, hex(0xfff9ee)).at(0., 0.085, 0.).rot(0., 0., i as f32 * 0.7854));
    }
    straw.add(pin.rot(-0.48, 0., 0.).at(0., 0.133, 0.331).rot(0., 1.24, 0.));
    let bow = group![
        ell_n(0.106, 0.069, 0.049, 8, 5, red).rot(0., 0., 0.38).at(0.099, 0., 0.016).mirror(),
        ell(0.053, 0.055, 0.048, hex(0xff6859)).at(0., 0., 0.039)
    ];
    straw.add(bow.clone().rot(-0.42, 3.14, 0.).at(0., 0.11, -0.31));
    let cap = |dome: Col, brim: Col, badge: Col| group![
        lathe(&[(0.312, -0.03), (0.318, 0.), (0.312, 0.08), (0.282, 0.16), (0.21, 0.235), (0.1, 0.275), (0., 0.28)], 24, dome).scale(1., 1., 0.96),
        blob(&|p: V3| smax(smax(s_ell(p, v(0., 0.02, 0.24), v(0.23, 0.2, 0.25)), (p.1 - 0.02 - p.0 * p.0 * -0.7 + (p.2 - 0.2) * 0.25).abs() - 0.014, 0.012), 0.2 - p.2, 0.02), v(-0.3, -0.16, 0.12), v(0.3, 0.12, 0.54), 0.03, brim),
        sph(0.04, brim).at(0., 0.28, 0.), ell(0.08, 0.062, 0.018, badge).rot(-0.32, 0., 0.).at(0., 0.115, 0.293),
        lathe_arc(&[(0.317, 0.002), (0.312, 0.042)], 10, 2.45, 3.83, badge),
        sph(0.022, brim).at(0., 0.02, -0.313)];
    vec![md("HAT_STRAW", 0.2, false, straw), md("HAT_CAP", 0.2, false, cap(TINT, TINT_DARK, hex(0xffffff))),
        md("HAT_SUN", 0.2, false, group![lathe(&[(0.27, 0.03), (0.38, 0.02), (0.47, -0.03), (0.475, -0.045), (0.46, -0.045), (0.36, 0.), (0.26, 0.01)], 26, TINT), lathe(&[(0.285, 0.01), (0.28, 0.1), (0.24, 0.19), (0.14, 0.23), (0., 0.235)], 22, TINT), lathe(&[(0.288, 0.02), (0.3, 0.03), (0.293, 0.085), (0.28, 0.09)], 22, hex(0xffffff)), bow.rot(-0.5, 3.14, 0.).at(0., 0.08, -0.295)])]
}
fn limbs() -> Vec<Model> {
    let hand = |c: Col| group![ell(0.058, 0.066, 0.052, c).at(0., -0.2, 0.), ell(0.02, 0.036, 0.022, c).rot(0.5, 0., 0.3).at(0.028, -0.175, 0.042)];
    let shoe = |c: Col, sole: Col| group![
        ell_n(0.093, 0.081, 0.145, 10, 6, c).at(0., -0.177, 0.055),
        lathe(&[(0., -0.247), (0.085, -0.247), (0.096, -0.237), (0.096, -0.207), (0., -0.2)], 10, sole)
            .scale(1., 1., 1.55).at(0., 0., 0.055)
    ];
    let cuff = |y: f32| lathe(&[(0.069, -0.016), (0.092, -0.011), (0.093, 0.01), (0.073, 0.019)], 10, TINT_DARK).at(0., y, 0.);
    vec![
        md("ARM_UP", 0.12, false, group![
            lathe(&[(0.074, -0.165), (0.094, -0.07), (0.1, 0.008), (0.075, 0.062), (0., 0.085)], 10, TINT),
            cuff(-0.15)]),
        md("ARM_LOW", 0.12, false, group![tube(&[v(0., 0.02, 0.), v(0., -0.15, 0.)], 0.052, 0.046, 10, 1, false, TINT), hand(TINT)]),
        md("ARM_GLOVE", 0.12, false, group![tube(&[v(0., 0.02, 0.), v(0., -0.13, 0.)], 0.052, 0.047, 10, 1, false, TINT), hand(hex(0xffd166)), lathe(&[(0.052, -0.165), (0.064, -0.15), (0.068, -0.11), (0.056, -0.108)], 12, hex(0xf4b63f))]),
        md("LEG_UP", 0.12, false, tube(&[v(0., 0.02, 0.), v(0., -0.2, 0.)], 0.108, 0.088, 12, 1, false, TINT)),
        md("LEG_LOW", 0.12, false, group![tube(&[v(0., 0.01, 0.), v(0., -0.1, 0.)], 0.086, 0.076, 12, 1, false, TINT), cuff(-0.12), shoe(hex(0x6b4632), hex(0xf4ead6))]),
        md("LEG_SNEAK", 0.12, false, group![tube(&[v(0., 0.01, 0.), v(0., -0.09, 0.)], 0.085, 0.074, 12, 1, false, TINT), cuff(-0.11), shoe(hex(0xf7f7f2), hex(0xf25f4c))]),
        md("LEG_BOOT", 0.12, false, group![tube(&[v(0., 0.01, 0.), v(0., -0.07, 0.)], 0.085, 0.074, 12, 1, false, DENIM), lathe(&[(0.07, -0.19), (0.082, -0.15), (0.092, -0.06), (0.1, -0.045), (0.104, -0.025), (0.09, -0.02)], 14, TINT), shoe(TINT, hex(0x2f3a45))]),
    ]
}
pub fn models() -> Vec<Model> {
    let torso = || shell(0., -0.08, 0.52, TINT);
    let overall = |a: Col, b: Col| group![shell(0.017, -0.085, 0.2, a), patch(0.02, 0.62, 0.15, 0.36, 0., a), patch(0.031, 0.35, 0.185, 0.29, 0., b), strap(0.12, b, 0.026), strap(-0.12, b, 0.026), ring(torso_r(0.2) + 0.016, 0.012, b).scale(1., 1., FLAT).at(0., 0.2, 0.),
        ell(0.036, 0.036, 0.018, GOLD).at(0.122, 0.325, 0.19), ell(0.036, 0.036, 0.018, GOLD).at(-0.122, 0.325, 0.19), patch(0.025, 0.3, 0.02, 0.12, 0.85, b), patch(0.025, 0.3, 0.02, 0.12, -0.85, b)];
    let mut l = vec![
        md("TORSO", 0.15, false, group![torso(), ring(0.092, 0.026, TINT_DARK).at(0., 0.478, 0.01), ell(0.045, 0.02, 0.06, TINT_DARK).rot(0.9, 0.5, 0.).at(0.055, 0.45, 0.095), ell(0.045, 0.02, 0.06, TINT_DARK).rot(0.9, -0.5, 0.).at(-0.055, 0.45, 0.095)]),
        md("TORSO_STRIPE", 0.15, false, group![torso(), shell(0.006, 0.164, 0.223, hex(0xfff7e5)), shell(0.006, 0.289, 0.348, hex(0xfff7e5)), ring(0.09, 0.024, TINT).at(0., 0.48, 0.01)]),
        md("HIPS", 0.15, false, group![shell(0.012, -0.085, 0.075, TINT), ring(torso_r(0.07) + 0.012, 0.014, TINT_DARK).scale(1., 1., FLAT).at(0., 0.07, 0.)]),
        md("SKIRT", 0.2, false, group![lathe(&[(0.2, -0.17), (0.335, -0.18), (0.345, -0.165), (0.3, -0.05), (0.262, 0.05), (0.25, 0.13), (0.23, 0.14)], 24, TINT).scale(1., 1., 0.9), ring(0.254, 0.018, TINT_DARK).scale(1., 1., 0.86).at(0., 0.125, 0.)]),
        md("OVERALL", 0.15, false, overall(DENIM, DENIM2)),
        md("APRON", 0.15, false, group![patch(0.022, 1.15, -0.1, 0.17, 0., TINT), patch(0.026, 0.56, 0.12, 0.38, 0., TINT), patch(0.034, 0.34, 0.03, 0.12, 0., TINT_DARK), ring(torso_r(0.15) + 0.018, 0.015, TINT_DARK).scale(1., 1., FLAT).at(0., 0.15, 0.), strap(0.1, TINT_DARK, 0.026), strap(-0.1, TINT_DARK, 0.026)]),
        md("HEAD", 0.15, false, head()),
        md("BAG", 0.15, false, group![rbox(0.26, 0.21, 0.1, 0.04, TINT), rbox(0.27, 0.11, 0.115, 0.04, TINT_DARK).at(0., 0.06, 0.), sph(0.029, GOLD).at(0., 0.02, 0.062), tube(&[v(-0.1, 0.1, 0.), v(-0.08, 0.27, 0.), v(0.08, 0.27, 0.), v(0.1, 0.1, 0.)], 0.013, 0.013, 6, 4, false, TINT_DARK)]),
        md("BASKET", 0.25, false, basket()),
    ];
    l.extend(hairs()); l.extend(hats()); l.extend(limbs()); l.extend(animals()); l
}
pub fn basket() -> Mesh {
    let (a, b) = (hex(0xd79a55), hex(0xb87a3c)); let mut m = Mesh::default(); let n = 7;
    for i in 0..n { let t = i as f32 / n as f32; m.add(tube(&(0..10).map(|k| { let a = -k as f32 * 0.62832; let r = 0.2 + t * 0.06; v(a.cos() * r, 0.03 + t * 0.32, a.sin() * r * 0.8) }).collect::<Vec<_>>(), 0.028, 0.028, 6, 2, true, if i % 2 == 0 { a } else { b })) }
    for k in 0..10 { let q = k as f32 * 0.62832 + 0.3; m.add(line(v(q.cos() * 0.215, 0.02, q.sin() * 0.172), v(q.cos() * 0.275, 0.36, q.sin() * 0.22), 0.015, 0.015, b)) }
    m.add(ring(0.268, 0.032, b).scale(1., 1., 0.8).at(0., 0.36, 0.)); m.add(cyl(0.2, 0.2, 0.03, b).scale(1., 1., 0.8)); m.add(cyl(0.24, 0.24, 0.012, hex(0x5f3d20)).scale(1., 1., 0.8).at(0., 0.3, 0.)); m
}
fn animals() -> Vec<Model> {
    let wh = hex(0xfffaf0); let cr = hex(0xf0dcc0); let red = hex(0xe8392f); let bk = hex(0xffad2f);
    let hen = |p: V3| { let b = s_ell(p, v(0., 0.33, -0.02), v(0.2, 0.19, 0.25)); let t = s_cap(p, v(0., 0.4, -0.2), v(0., 0.58, -0.33), 0.09, 0.035); let n = s_cap(p, v(0., 0.4, 0.13), v(0., 0.56, 0.17), 0.12, 0.085); smin(smin(b, t, 0.12), n, 0.1) };
    let wing = |s: f32| blob(&move |p: V3| smin(s_ell(p, v(0., 0., 0.), v(0.045, 0.11, 0.15)), s_ell(p, v(0., -0.03, -0.13), v(0.03, 0.05, 0.08)), 0.04), v(-0.1, -0.16, -0.26), v(0.1, 0.16, 0.2), 0.036, cr).rot(0.2, 0., s * 0.12).at(s * 0.195, 0.35, -0.03);
    let hhead = group![blob(&|p: V3| s_ell(p, v(0., 0.07, 0.), v(0.105, 0.11, 0.108)), v(-0.15, -0.08, -0.15), v(0.15, 0.22, 0.15), 0.036, wh), cone(0.04, 0.1, 8, bk).rot(1.65, 0., 0.).at(0., 0.065, 0.09), ell(0.018, 0.045, 0.045, red).at(0., 0.17, 0.05), ell(0.018, 0.055, 0.045, red).at(0., 0.185, 0.), ell(0.018, 0.04, 0.045, red).at(0., 0.165, -0.05), ell(0.024, 0.04, 0.02, red).at(0., 0., 0.1),
        group![ell(0.012, 0.024, 0.022, DARK).at(0.093, 0.09, 0.045), sph(0.007, hex(0xffffff)).at(0.104, 0.1, 0.05)].mirror()];
    let patchy = |p: V3, c: Col| { let n = noise(p * 2.3 + v(1.3, 0.4, 2.1)); if n > 0.16 { hex(0x7b4a33) } else { c } };
    let cow = |p: V3| { let b = s_ell(p, v(0., 0.86, -0.05), v(0.4, 0.37, 0.66)); let h = s_ell(p, v(0., 0.95, -0.42), v(0.35, 0.29, 0.3)); let n = s_cap(p, v(0., 1., 0.4), v(0., 1.18, 0.72), 0.27, 0.19); smin(smin(b, h, 0.15), n, 0.2) };
    let ch = |p: V3| { let a = s_ell(p, v(0., 0.1, 0.), v(0.2, 0.2, 0.2)); let b = s_ell(p, v(0., 0., 0.2), v(0.155, 0.13, 0.17)); smin(a, b, 0.12) };
    let mut cb = blob(&cow, v(-0.55, 0.4, -0.85), v(0.55, 1.5, 1.), 0.085, wh).paint(patchy);
    cb.add(ell(0.17, 0.11, 0.17, hex(0xf6b0a4)).at(0., 0.52, -0.3)); for (x, z) in [(-0.07, -0.24), (0.07, -0.24), (-0.07, -0.37), (0.07, -0.37)] { cb.add(line(v(x, 0.47, z), v(x, 0.38, z), 0.028, 0.02, hex(0xef9488))) }
    cb.add(ring(0.225, 0.03, hex(0xf25f4c)).rot(0.62, 0., 0.).at(0., 1.1, 0.6)); cb.add(sph(0.06, GOLD).at(0., 0.9, 0.8));
    let chd = group![blob(&ch, v(-0.3, -0.2, -0.3), v(0.3, 0.4, 0.45), 0.06, wh).paint(|p, c| if p.2 > 0.2 && p.1 < 0.1 { hex(0xf6b0a4) } else if p.0 > 0.055 && p.1 > 0.02 { hex(0x7b4a33) } else { c }),
        tube(&[v(-0.08, -0.05, 0.33), v(0., -0.075, 0.35), v(0.08, -0.05, 0.33)], 0.01, 0.01, 5, 3, false, hex(0xa85a52)),
        group![ell(0.024, 0.02, 0.012, hex(0xb9665c)).at(0.06, 0.03, 0.355), ell_n(0.032, 0.046, 0.022, 10, 7, hex(0xffffff)).rot(0., 0.6, 0.).at(0.108, 0.155, 0.165), ell_n(0.026, 0.037, 0.02, 10, 7, DARK).rot(0., 0.55, 0.).at(0.106, 0.152, 0.177), sph(0.01, hex(0xffffff)).at(0.108, 0.168, 0.195),
            tube(&[v(0.1, 0.25, 0.), v(0.17, 0.31, 0.), v(0.18, 0.4, 0.02)], 0.042, 0.016, 8, 3, false, hex(0xf0e2c4)), leaf(0.2, 0.065, 0.4, 0.5, wh, hex(0xf6b0a4)).rot(0., 0., -1.75).at(0.17, 0.2, -0.02)].mirror()];
    vec![
        md("HEN_BODY", 0.2, false, group![blob(&hen, v(-0.3, 0.05, -0.45), v(0.3, 0.72, 0.36), 0.05, wh), wing(1.), wing(-1.)]),
        md("HEN_HEAD", 0.1, false, hhead),
        md("HEN_LEG", 0., false, group![line(v(0., 0., 0.), v(0., -0.15, 0.), 0.018, 0.016, bk), tube(&[v(0., -0.155, 0.), v(0., -0.16, 0.08)], 0.014, 0.01, 4, 1, false, bk), tube(&[v(0., -0.155, 0.), v(0.045, -0.16, 0.06)], 0.012, 0.009, 4, 1, false, bk), tube(&[v(0., -0.155, 0.), v(-0.045, -0.16, 0.06)], 0.012, 0.009, 4, 1, false, bk)]),
        md("COW_BODY", 0.35, false, cb), md("COW_HEAD", 0.2, false, chd),
        md("COW_LEG", 0.15, false, group![tube(&[v(0., 0.04, 0.), v(0., -0.25, 0.), v(0., -0.48, 0.)], 0.125, 0.08, 10, 2, false, wh), lathe(&[(0., -0.6), (0.095, -0.6), (0.1, -0.57), (0.088, -0.47), (0., -0.46)], 12, hex(0x4a3630))]),
        md("COW_TAIL", 0., false, group![tube(&[v(0., 0., 0.), v(0., -0.2, -0.09), v(0., -0.42, -0.08)], 0.03, 0.02, 7, 3, false, wh), ell(0.05, 0.1, 0.05, hex(0x7b4a33)).at(0., -0.5, -0.08)]),
    ]
}
