//! Bäckerei, Konditorei, Obst, Bienen und Lieferwagen.
use crate::{geo::*, group, md, Model};
use std::f32::consts::{FRAC_PI_2 as HALF_PI, PI, TAU};
const WOOD: Col = hex(0xd69a58);
const WOOD2: Col = hex(0xb27941);
const WOOD3: Col = hex(0x8d5b32);
const LEAF: Col = hex(0x4fa548);
const LEAF2: Col = hex(0x2f8246);
const LEAF3: Col = hex(0x8ccf57);
const CORAL: Col = hex(0xf25f4c);
const TEAL: Col = hex(0x1c9c97);
const TEAL2: Col = hex(0x157a78);
const SUN: Col = hex(0xffc531);
const CREAM: Col = hex(0xfff6e4);
const STEEL: Col = hex(0x454d66);
const RED: Col = hex(0xe8392f);
const DARK: Col = hex(0x3b2f2a);

const PINK: Col = hex(0xf66b91);
const JAM: Col = hex(0xc22546);
const MINT: Col = hex(0x77dfc1);
const GOLD: Col = hex(0xf49718);
const SKY: Col = hex(0x86daf4);

fn board(w: f32, h: f32, d: f32, c: Col) -> Mesh {
    let (x, y) = (w / 2., h / 2.);
    prism(&[(-x, -y), (x, -y), (x, y), (-x, y)], d, c)
}

fn disk(r: f32, h: f32, n: usize, c: Col) -> Mesh {
    lathe(&[(0., 0.), (r, 0.), (r, h), (0., h)], n, c)
}

// Drei schräge Schnitte. Zum Bauch hin laufen die hellen Kerben spitz aus.
fn bread() -> Mesh {
    let mut profile = vec![(0., -0.295), (0.51, -0.272), (0.78, -0.226)];
    for x in [-0.135, 0., 0.135] {
        let r = 1. - x * x * 5.;
        profile.extend([(r - 0.02, x - 0.043), (r, x - 0.029), (r, x), (r, x + 0.029), (r - 0.02, x + 0.043)]);
    }
    profile.extend([(0.78, 0.226), (0.51, 0.272), (0., 0.295)]);
    let mut m = lathe(&profile, 16, hex(0xcd5b15)).rot(0., 0., -HALF_PI);
    for q in &mut m.v {
        let V3(x, y, z) = q.p;
        let t = ((y - 0.09) * 1.32).clamp(0., 1.);
        let dx = (x - (x / 0.135).round() * 0.135).abs();
        let cut = if x.abs() < 0.18 { (1. - dx / 0.037).max(0.) * t } else { 0. };
        q.p = v(x - z * 0.054 * (1. - (x / 0.295).powi(2)), (0.093 + y * 0.154 - cut * 0.026).max(0.), z * 0.175);
        q.c = q.c.mix(hex(0xffaf35), 0.63 - y * 0.47).mix(hex(0xffe6a1), cut * 1.7);
        q.n = if q.p.1 == 0. { v(0., -1., 0.) } else { v((x / 0.295).powi(3), y, z).norm() };
    }
    m
}

fn apple(r: f32, angle: f32) -> Mesh {
    group![
        lathe(&[(0., -0.84), (0.63, -0.83), (0.97, -0.15), (1., 0.43), (0.63, 0.9), (0., 0.64)], 8, RED)
            .paint(|p, c| c.mix(JAM, 0.32 - p.1 * 0.56).mix(hex(0xff6743), p.1 * 0.72)),
        disk(0.084, 0.59, 4, WOOD3).rot(0., 0., -0.22).at(0., 0.61, 0.),
        leaf_k(1.13, 0.39, 0.66, 0.23, 3, LEAF2, LEAF3).rot(0.96, angle, 0.).at(0.07, 0.96, 0.)
    ]
    .scale(r, r, r)
}

fn apple_tray() -> Mesh {
    let mut m = board(0.56, 0.04, 0.405, WOOD3).at(0., 0.02, 0.);
    for s in [-1., 1.] {
        for y in [0.042, 0.108] {
            m.add(board(0.60, 0.056, 0.025, WOOD).at(0., y, s * 0.211));
            m.add(board(0.025, 0.056, 0.41, WOOD2).at(s * 0.286, y, 0.));
        }
        for z in [-0.185, 0.185] {
            m.add(board(0.043, 0.144, 0.043, WOOD3).at(0.258 * s, 0.072, z))
        }
    }
    for (x, z, a) in [(-0.139, 0.092, -1.7), (0.114, 0.087, 1.6), (-0.109, -0.096, 2.4), (0.132, -0.099, -1.2)] {
        m.add(apple(0.113, a).scale(1., 0.94, 1.).at(x, 0.129, z))
    }
    m
}

fn honey() -> Mesh {
    let mut cloth = lathe(&[(0.166, 0.211), (0.127, 0.265), (0.135, 0.302), (0.116, 0.318), (0., 0.318)], 24, CORAL);
    for q in &mut cloth.v {
        let a = q.p.0.atan2(q.p.2);
        if q.p.1 < 0.22 {
            let f = (a * 8.).cos();
            q.p.1 += 0.014 * f;
            q.p.0 *= 1. - 0.09 * f;
            q.p.2 *= 1. - 0.09 * f;
        }
    }
    let mut m = group![
        lathe(
            &[
                (0., 0.),
                (0.122, 0.),
                (0.158, 0.024),
                (0.171, 0.066),
                (0.171, 0.177),
                (0.152, 0.218),
                (0.12, 0.25),
                (0., 0.25)
            ],
            16,
            GOLD
        )
        .paint(|p, c| hex(0xb24b08).mix(c, p.1 * 9.).mix(SUN, p.1 * 4.)),
        cloth,
        lathe(&[(0.132, 0.25), (0.142, 0.259), (0.139, 0.27), (0.126, 0.275)], 20, hex(0xffedb5)),
        group![
            disk(0.082, 0.019, 6, WOOD3).rot(HALF_PI, 0., 0.).at(0., 0.119, 0.155),
            disk(0.071, 0.018, 6, CREAM).rot(HALF_PI, 0., 0.).at(0., 0.119, 0.16),
            lathe(&[(0., 0.), (0.029, 0.008), (0.035, 0.035), (0., 0.095)], 8, GOLD)
                .rot(-0.02, 0., 0.)
                .at(0., 0.08, 0.175)
        ]
        .rot(0., 0.214, 0.),
        ell_n(0.013, 0.046, 0.008, 6, 3, hex(0xffec94)).rot(0., -0.81, 0.).at(-0.123, 0.133, 0.119)
    ];
    for i in 0..8 {
        m.add(lathe(&[(0.015, 0.), (0., 0.)], 6, CREAM).at(0., 0.319, 0.086).rot(0., i as f32 * TAU / 8., 0.))
    }
    m
}

// Der gewellte Guss folgt dem Tortenrand.
fn cake() -> Mesh {
    let mut icing = lathe(&[(0.193, 0.153), (0.203, 0.159), (0.204, 0.201), (0.19, 0.217), (0., 0.217)], 24, CREAM);
    for q in &mut icing.v {
        if q.p.1 < 0.17 {
            q.p.1 += 0.013 * (q.p.0.atan2(q.p.2) * 12.).cos()
        }
    }
    let mut m = group![
        lathe(&[(0., 0.), (0.191, 0.), (0.228, 0.022), (0.223, 0.033), (0., 0.033)], 16, MINT),
        disk(0.194, 0.127, 14, hex(0xffb069)).at(0., 0.032, 0.),
        lathe(&[(0.196, 0.074), (0.196, 0.104)], 14, JAM),
        lathe(&[(0.197, 0.104), (0.197, 0.12)], 14, CREAM),
        icing
    ];
    for a in [-1.17, 1.98] {
        m.add(leaf_k(0.088, 0.037, 0.79, 0.21, 3, LEAF2, LEAF3).rot(0.62, a, 0.).at(0., 0.217, 0.))
    }
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        m.add(
            lathe(&[(0.034, 0.), (0.049, 0.033), (0.031, 0.073), (0., 0.088)], 7, RED)
                .paint(|p, c| c.mix(hex(0xff6952), p.1 * 10.))
                .rot(-0.23, 0., 0.)
                .at(0., 0.211, 0.135)
                .rot(0., a, 0.),
        );
        m.add(lathe(&[(0.044, 0.), (0.042, 0.025), (0., 0.058)], 6, CREAM).at(0., 0.215, 0.137).rot(0., a + 0.628, 0.));
    }
    m
}

fn apple_tree() -> Mesh {
    let crown = blob(
        &|p| {
            let mut d = s_ell(p, v(-0.04, 1.12, -0.055), v(0.344, 0.335, 0.35));
            for (x, y, z, r) in [
                (-0.236, 0.904, 0.019, 0.286),
                (0.216, 0.96, 0.08, 0.28),
                (0.06, 0.912, -0.235, 0.262),
                (-0.045, 0.889, 0.239, 0.253),
                (0.225, 1.2, -0.12, 0.207),
            ] {
                d = smin(d, (p - v(x, y, z)).len() - r, 0.088);
            }
            d + 0.032 * noise(p * 10.)
        },
        v(-0.64, 0.45, -0.64),
        v(0.64, 1.6, 0.64),
        0.106,
        LEAF,
    )
    .paint(|p, _| LEAF2.mix(hex(0xa6d952), (p.1 - 0.62) * 1.12 + noise(p * 8.) * 0.14));
    let mut m =
        group![lathe(&[(0.155, 0.), (0.094, 0.094), (0.073, 0.44), (0.047, 0.79)], 9, WOOD3).bend(0.79, -0.063), crown];
    for (x, y, z, a) in [
        (-0.299, 1.142, 0.193, -1.5),
        (0.209, 1.244, 0.181, 0.57),
        (-0.09, 1.376, -0.133, -2.14),
        (0.23, 1.299, -0.181, 2.4),
    ] {
        for turn in [-0.65, 0.65] {
            m.add(leaf_k(0.175, 0.064, 0.94, 0.22, 3, LEAF, hex(0xbde966)).rot(0.16, a + turn, 0.).at(x, y, z))
        }
    }
    for a in [-1.25, 1.52, 0.] {
        m.add(lathe(&[(0.052, 0.), (0.036, 0.4)], 7, WOOD2).rot(0.65, a, 0.).at(0., 0.397, -0.02))
    }
    m
}

// Gleicher Ursprung wie der Baum. Nur bei reifem Obst einblenden.
fn apples() -> Mesh {
    let mut fruit =
        lathe(&[(0., -0.094), (0.079, -0.067), (0.111, 0.027), (0.077, 0.097), (0., 0.07)], 8, hex(0xe41927))
            .paint(|p, c| c.mix(JAM, -p.1 * 6.).mix(hex(0xff483a), p.1 * 6.));
    let mut m = Mesh::default();
    for q in &mut fruit.v {
        q.n = q.p.norm()
    }
    for (x, y, z) in [
        (-0.31, 1.01, 0.285),
        (0.119, 1.006, 0.411),
        (0.402, 1.114, 0.144),
        (-0.425, 1.04, -0.09),
        (0.299, 1.205, -0.297),
        (-0.207, 1.221, -0.327),
        (-0.123, 1.305, 0.199),
        (0.111, 1.395, -0.045),
    ] {
        m.add(fruit.clone().at(x, y, z))
    }
    m
}

fn hive() -> Mesh {
    let mut m = group![
        rbox(0.727, 0.081, 0.71, 0.033, TEAL2).at(0., 0.167, 0.),
        rbox(0.745, 0.06, 0.747, 0.023, WOOD).at(0., 0.22, 0.),
        rbox(0.39, 0.051, 0.23, 0.022, TEAL).at(0., 0.253, 0.356)
    ];
    for z in [-0.25, 0.25] {
        m.add(rbox(0.109, 0.16, 0.109, 0.021, WOOD3).at(0.26, 0.08, z).mirror())
    }
    for (i, r) in [0.34, 0.345, 0.34, 0.324, 0.292, 0.239, 0.139].into_iter().enumerate() {
        let y = 0.239 + i as f32 * 0.094;
        m.add(
            lathe(
                &[(r - 0.059, 0.), (r - 0.017, 0.015), (r, 0.048), (r - 0.006, 0.088), (r - 0.041, 0.108), (0., 0.11)],
                18,
                SUN,
            )
            .paint(|p, c| hex(0xd7801b).mix(c, p.1 * 12.).mix(hex(0xffe890), p.1 * 4.))
            .at(0., y, 0.),
        )
    }
    m.add(group![
        ell_n(0.108, 0.105, 0.025, 14, 6, WOOD3).at(0., 0.353, 0.333),
        ell_n(0.082, 0.084, 0.017, 14, 6, DARK).at(0., 0.349, 0.351),
        disk(0.109, 0.035, 6, WOOD3).rot(HALF_PI, 0., 0.).at(0., 0.632, 0.286),
        disk(0.088, 0.037, 6, CREAM).rot(HALF_PI, 0., 0.).at(0., 0.632, 0.291),
        disk(0.059, 0.025, 6, GOLD).rot(HALF_PI, 0., 0.).at(0., 0.632, 0.311),
        ring(0.082, 0.026, WOOD2).rot(HALF_PI, 0., 0.).at(0., 0.947, 0.)
    ]);
    m
}

fn bee() -> Mesh {
    let mut m = Mesh::default();
    for (r, y, s, z, c) in [
        (0., -0.128, 0.048, -0.086, DARK),
        (0.048, -0.086, 0.072, -0.046, SUN),
        (0.072, -0.046, 0.077, -0.012, DARK),
        (0.077, -0.012, 0.077, 0.022, SUN),
        (0.077, 0.022, 0.069, 0.046, DARK),
        (0.069, 0.046, 0.054, 0.091, SUN),
        (0.054, 0.091, 0.031, 0.111, SUN),
        (0.031, 0.111, 0., 0.119, SUN),
    ] {
        let mut band = lathe(&[(r, y), (s, z)], 10, c);
        for q in &mut band.v {
            q.n = v(q.p.0, (q.p.1 * 0.57) * (1. + (q.p.1 / 0.119).powi(4)), q.p.2).norm()
        }
        m.add(band.rot(HALF_PI, 0., 0.))
    }
    m.add(
        group![
            ell_n(0.015, 0.021, 0.014, 6, 3, DARK).at(0.033, 0.019, 0.103),
            ell_n(0.005, 0.006, 0.005, 4, 2, CREAM).at(0.032, 0.027, 0.115),
            ell_n(0.078, 0.017, 0.041, 8, 4, hex(0xe4faff))
                .rot(0., 0.48, 0.5)
                .at(0.081, 0.077, -0.042)
                .paint(|p, c| c.mix(SKY, (0.097 - p.1) * 7.)),
            ell_n(0.006, 0.027, 0.006, 4, 2, DARK).rot(0.45, 0., -0.39).at(0.036, 0.069, 0.077),
            ell_n(0.01, 0.01, 0.01, 4, 2, DARK).at(0.045, 0.091, 0.088)
        ]
        .mirror(),
    );
    m
}

// Gänseblümchen am Lieferwagen und an der Konditorei.
fn daisy(r: f32) -> Mesh {
    let mut m = ell_n(0.39, 0.39, 0.2, 8, 4, SUN).at(0., 0., 0.1);
    for i in 0..6 {
        m.add(ell_n(0.283, 0.476, 0.112, 6, 3, CREAM).at(0., 0.552, 0.).rot(0., 0., i as f32 * PI / 3.))
    }
    m.scale(r, r, r)
}

fn parcel() -> Mesh {
    let mut m = board(0.664, 0.386, 0.582, WOOD3).at(0., 0.193, 0.);
    for i in 0..4 {
        m.add(board(0.16, 0.039, 0.573, if i % 2 == 0 { WOOD } else { hex(0xe4ac67) }).at(
            (i as f32 - 1.5) * 0.165,
            0.398,
            0.,
        ))
    }
    for s in [-1., 1.] {
        m.add(board(0.71, 0.443, 0.036, WOOD2).at(0., 0.222, 0.309 * s));
        m.add(board(0.037, 0.443, 0.582, WOOD).at(0.35 * s, 0.222, 0.))
    }
    m.add(board(0.793, 0.039, 0.088, hex(0xffcc88)).rot(0., 0.66, 0.).at(0., 0.427, 0.));
    m
}

fn van() -> Mesh {
    let glass = hex(0x33799a);
    let pane = |p: V3, c: Col| c.mix(SKY, (p.1 - 1.09) * 1.51);
    let mut m = group![
        rbox(3.21, 0.26, 1.21, 0.064, STEEL).at(0., 0.382, 0.),
        rbox(3.405, 0.398, 1.463, 0.098, TEAL).at(0., 0.545, 0.),
        rbox(1.686, 0.644, 1.47, 0.14, TEAL).at(0.858, 0.758, 0.),
        rbox(1.67, 0.106, 1.49, 0.051, SUN).at(0.855, 1.024, 0.),
        prism(&[(0.066, 1.05), (1.602, 1.05), (1.234, 1.828), (0.066, 1.828)], 1.438, CREAM),
        rbox(1.448, 0.175, 1.542, 0.087, CREAM).at(0.697, 1.816, 0.),
        rbox(0.068, 0.688, 1.26, 0.033, glass).rot(0., 0., 0.442).at(1.436, 1.418, 0.).paint(pane),
        rbox(0.04, 0.69, 0.052, 0.016, CREAM).rot(0., 0., 0.442).at(1.462, 1.429, 0.),
        rbox(0.046, 0.45, 1.19, 0.022, glass).at(0.058, 1.443, 0.).paint(pane),
        rbox(0.168, 0.155, 1.575, 0.066, CREAM).at(1.715, 0.435, 0.),
        rbox(0.146, 0.131, 1.567, 0.045, TEAL2).at(-1.716, 0.421, 0.),
        rbox(0.069, 0.15, 0.607, 0.034, TEAL2).at(1.696, 0.711, 0.),
        board(0.044, 0.034, 0.459, CREAM).at(1.723, 0.724, 0.),
        board(1.702, 0.064, 1.408, WOOD3).at(-0.833, 0.757, 0.),
        rbox(0.115, 0.574, 1.48, 0.041, TEAL).at(-1.64, 0.886, 0.),
        rbox(0.147, 0.073, 1.565, 0.032, CREAM).at(-1.64, 1.146, 0.)
    ];
    m.add(disk(0.447, 0.012, 16, TEAL).at(0.697, 1.899, 0.));
    m.add(daisy(0.357).scale(1., 1., 0.21).rot(-HALF_PI, 0., 0.).at(0.697, 1.913, 0.));
    let mut side = group![
        board(0.094, 0.559, 0.012, hex(0xb7e6f4)).rot(0., 0., -0.387).at(0.448, 1.43, 0.739),
        board(0.037, 0.559, 0.012, hex(0xb7e6f4)).rot(0., 0., -0.387).at(0.554, 1.43, 0.739),
        prism(&[(0.206, 1.168), (1.376, 1.168), (1.126, 1.694), (0.206, 1.694)], 0.035, glass)
            .at(0., 0., 0.721)
            .paint(pane),
        board(0.065, 0.542, 0.04, CREAM).at(0.942, 1.424, 0.735),
        board(0.17, 0.05, 0.052, TEAL2).at(0.29, 0.903, 0.751),
        board(0.066, 0.06, 0.129, STEEL).at(1.295, 1.217, 0.769),
        rbox(0.129, 0.177, 0.09, 0.04, TEAL2).at(1.289, 1.263, 0.818),
        rbox(1.717, 0.571, 0.093, 0.042, TEAL).at(-0.83, 0.889, 0.702),
        rbox(1.744, 0.078, 0.115, 0.034, CREAM).at(-0.821, 1.149, 0.707),
        board(1.64, 0.075, 0.033, SUN).at(-0.827, 0.977, 0.752),
        disk(0.295, 0.045, 16, TEAL2).rot(HALF_PI, 0., 0.).at(-0.534, 0.866, 0.743),
        daisy(0.241).at(-0.534, 0.866, 0.802),
        disk(0.155, 0.072, 14, CREAM).rot(0., 0., -HALF_PI).at(1.654, 0.762, 0.499),
        ell_n(0.052, 0.113, 0.113, 10, 5, hex(0xffda67)).at(1.725, 0.762, 0.499),
        board(0.058, 0.136, 0.125, CORAL).at(-1.701, 0.678, 0.615)
    ];
    for x in [-1.109, 1.096] {
        let wheel = group![
            lathe(
                &[(0., -0.13), (0.294, -0.13), (0.352, -0.086), (0.352, 0.086), (0.313, 0.127), (0., 0.127)],
                16,
                hex(0x363643)
            ),
            disk(0.211, 0.045, 14, CREAM).at(0., 0.12, 0.),
            ell_n(0.132, 0.043, 0.132, 10, 4, TEAL2).at(0., 0.166, 0.),
            lathe_arc(
                &[(0.39, -0.08), (0.426, -0.05), (0.426, 0.119), (0.396, 0.153), (0.358, 0.153), (0.358, 0.048)],
                16,
                HALF_PI,
                PI + HALF_PI,
                TEAL2
            )
        ]
        .rot(HALF_PI, 0., 0.);
        side.add(wheel.at(x, 0.352, 0.676))
    }
    m.add(side.clone());
    m.add(side.scale(1., 1., -1.));
    for x in [-1.204, -0.435] {
        for z in [-0.332, 0.332] {
            m.add(parcel().at(x, 0.789, z))
        }
    }
    m.scale(1., 1., 0.94)
}

// Gemeinsame Ladenfront. Die Auslage ragt bis knapp vor die Markise.
fn storefront(wall: Col, frame: Col, stripe: Col, door: Col) -> Mesh {
    let mut m = group![
        rbox(3.12, 1.91, 1.99, 0.062, wall).at(0., 0.955, -0.215),
        rbox(3.21, 0.185, 2.1, 0.05, frame).at(0., 0.093, -0.215),
        rbox(3.27, 0.138, 2.147, 0.047, frame).at(0., 1.838, -0.215),
        rbox(0.87, 1.577, 0.096, 0.046, frame).at(-0.958, 0.871, 0.833),
        rbox(0.697, 1.48, 0.078, 0.035, door).at(-0.958, 0.858, 0.865),
        rbox(0.509, 0.564, 0.049, 0.021, CREAM).at(-0.958, 1.127, 0.906),
        rbox(0.425, 0.487, 0.034, 0.016, SKY).at(-0.958, 1.127, 0.923),
        board(0.044, 0.52, 0.028, CREAM).at(-0.958, 1.127, 0.94),
        sph(0.059, SUN).at(-0.729, 0.731, 0.931),
        rbox(0.935, 0.154, 0.426, 0.04, WOOD).at(-0.958, 0.078, 1.058),
        rbox(1.824, 1.078, 0.102, 0.049, frame).at(0.514, 0.99, 0.818),
        rbox(1.656, 0.929, 0.058, 0.024, hex(0x5badc2))
            .at(0.514, 0.99, 0.857)
            .paint(|p, c| c.mix(hex(0x35526b), (1.4 - p.1) * 1.24)),
        board(1.672, 0.046, 0.048, frame).at(0.514, 1.242, 0.887),
        rbox(1.928, 0.143, 0.544, 0.037, frame).at(0.514, 0.515, 1.072),
        rbox(1.975, 0.081, 0.55, 0.033, WOOD).at(0.514, 0.607, 1.09),
    ];
    for x in [0.22, 0.81] {
        m.add(board(0.048, 0.924, 0.052, frame).at(x, 0.99, 0.885))
    }
    for z in [-1.17, 0.77] {
        m.add(rbox(0.134, 1.75, 0.132, 0.029, frame).at(1.53, 0.967, z).mirror())
    }
    for i in 0..9 {
        let c = if i % 2 == 0 { stripe } else { CREAM };
        let x = (i as f32 - 4.) * 0.36;
        m.add(rbox(0.36, 0.086, 0.636, 0.021, c).rot(0.45, 0., 0.).at(x, 1.687, 1.063));
        let mut p = vec![(0.18, 0.082), (-0.18, 0.082)];
        for j in 0..=8 {
            let a = PI * j as f32 / 8.;
            p.push((-0.18 * a.cos(), -0.146 * a.sin()));
        }
        m.add(prism(&p, 0.068, c).at(x, 1.509, 1.338))
    }
    m
}

fn bakery() -> Mesh {
    let mut m = storefront(hex(0xffe6ad), WOOD3, CORAL, TEAL);
    // Der First liegt weiter hinten, damit der Laib zur Kamera geneigt ist.
    let gable = prism(&[(-0.785, 1.87), (1.24, 1.87), (0.538, 2.755)], 3.116, hex(0xffda92));
    m.add(gable.rot(0., HALF_PI, 0.));
    for (a, len, n) in [(0.497f32, 1.68, 5), (2.32, 1.165, 4)] {
        for j in 0..n {
            let t = (j as f32 + 0.5) * len / n as f32;
            let c = if j % 2 == 0 { TEAL } else { TEAL2 };
            m.add(
                rbox(3.51, 0.113, len / n as f32 + 0.047, 0.037, c)
                    .rot(0.077, 0., 0.)
                    .at(0., 0., t)
                    .rot(a, 0., 0.)
                    .at(0., 2.755, -0.53),
            )
        }
    }
    m.add(group![
        board(3.445, 0.088, 1.645, WOOD3).rot(0.497, 0., 0.).at(0., 2.278, 0.16),
        board(3.445, 0.088, 1.105, WOOD3).rot(2.32, 0., 0.).at(0., 2.292, -0.845),
        rbox(3.574, 0.17, 0.192, 0.062, WOOD2).at(0., 2.797, -0.53),
        bread()
            .scale(3.62, 2.42, 3.01)
            .rot(0., 0.12, 0.)
            .at(0., 0.033, 0.834)
            .rot(0.497, 0., 0.)
            .at(0.188, 2.755, -0.53),
        rbox(0.489, 0.959, 0.497, 0.033, hex(0xbb4933)).at(-1.152, 2.828, -0.602),
        rbox(0.581, 0.112, 0.581, 0.031, hex(0xffb378)).at(-1.152, 3.183, -0.602),
        rbox(0.624, 0.166, 0.624, 0.042, CORAL).at(-1.152, 3.306, -0.602),
        rbox(0.431, 0.022, 0.431, 0.011, DARK).at(-1.152, 3.387, -0.602)
    ]);
    for (x, y) in [(-1.254, 2.952), (-1.012, 3.078), (-1.211, 2.741)] {
        m.add(board(0.186, 0.093, 0.028, hex(0xe47149)).at(x, y, -0.352))
    }
    for i in 0..3 {
        m.add(bread().scale(0.985, 1.11, 1.065).rot(0., -0.233, 0.).at(-0.09 + i as f32 * 0.6, 0.648, 1.131))
    }
    // Backofen in der Seitenwand.
    let mut oven = group![
        rbox(1.08, 0.67, 0.118, 0.043, hex(0x9c3d2c)).at(0., 0.711, 0.),
        disk(0.534, 0.123, 20, hex(0x9c3d2c)).rot(HALF_PI, 0., 0.).at(0., 1.02, -0.061),
        disk(0.377, 0.074, 18, DARK).rot(HALF_PI, 0., 0.).at(0., 1.02, 0.024),
        board(0.754, 0.398, 0.062, DARK).at(0., 0.824, 0.068),
        rbox(1.266, 0.138, 0.23, 0.055, WOOD3).at(0., 0.55, 0.069),
        ell_n(0.35, 0.185, 0.049, 12, 5, hex(0xff6a14)).at(0., 0.748, 0.102),
    ];
    for i in 0..9 {
        let a = i as f32 * PI / 8.;
        oven.add(
            rbox(0.166, 0.173, 0.088, 0.022, if i % 2 == 0 { CORAL } else { hex(0xda5435) })
                .at(0.459, 0., 0.)
                .rot(0., 0., a)
                .at(0., 1.02, 0.071),
        )
    }
    for (x, h) in [(-0.174, 0.339), (0.0, 0.522), (0.167, 0.276)] {
        oven.add(
            lathe(&[(0., 0.), (0.108, 0.083), (0.079, h * 0.596), (0., h)], 8, SUN)
                .paint(|p, c| c.mix(hex(0xff6b13), p.1 / h))
                .bend(h, 0.036)
                .at(x, 0.654, 0.136),
        )
    }
    m.add(oven.rot(0., HALF_PI, 0.).at(1.547, 0., -0.198));
    m
}

fn patisserie() -> Mesh {
    let mut m = storefront(hex(0xffb7c8), CREAM, PINK, TEAL);
    // Flaches Walmdach mit Zuckerguss und einem Rand aus Sahnetupfen.
    let row = |x: f32, y: f32, z: f32, c: Col| {
        let b = 0.192;
        [(x - b, z), (x, z - b), (x, b - z), (x - b, -z), (b - x, -z), (-x, b - z), (-x, z - b), (b - x, z)]
            .map(|(x, z)| (v(x, y, z - 0.19), c))
            .to_vec()
    };
    m.add(loft(&[
        row(1.742, 1.862, 1.147, TEAL),
        row(1.746, 1.958, 1.15, MINT),
        row(1.465, 2.38, 0.925, MINT),
        row(1.417, 2.429, 0.884, CREAM),
    ]));
    m.add(group![
        rbox_k(2.85, 0.161, 1.793, 0.08, 1, CREAM).at(0., 2.403, -0.19),
        rbox_k(2.703, 0.094, 1.662, 0.046, 1, PINK).at(0., 2.475, -0.19),
        cake().scale(3.88, 2.985, 3.88).at(0.108, 2.508, -0.162),
        lathe(
            &[(0.202, 2.28), (0.165, 2.942), (0.219, 2.971), (0.221, 3.087), (0.149, 3.087), (0.149, 2.986)],
            14,
            PINK
        )
        .paint(|p, c| if p.1 > 2.95 { CREAM } else { c })
        .at(-1.093, 0., -0.637),
        disk(0.151, 0.021, 14, WOOD3).at(-1.093, 2.98, -0.637),
        disk(0.186, 0.093, 14, TEAL).at(-1.093, 2.785, -0.637)
    ]);
    for (n, z, a) in [(9, 1.115, 0.), (9, 1.115, PI), (6, 1.706, HALF_PI), (6, 1.706, -HALF_PI)] {
        for i in 0..n {
            let x = (i as f32 - (n - 1) as f32 * 0.5) * 0.352;
            m.add(ell_n(0.198, 0.165, 0.092, 8, 4, CREAM).at(x, 1.962, z).rot(0., a, 0.).at(0., 0., -0.19))
        }
    }
    for i in 0..3 {
        m.add(cake().scale(1.177, 1.38, 1.177).at(-0.079 + i as f32 * 0.586, 0.648, 1.092))
    }
    let window = group![
        disk(0.512, 0.092, 18, CREAM).rot(HALF_PI, 0., 0.),
        disk(0.435, 0.077, 18, TEAL).rot(HALF_PI, 0., 0.).at(0., 0., 0.04),
        daisy(0.334).at(0., 0., 0.136),
        rbox(1.112, 0.166, 0.212, 0.04, TEAL).at(0., -0.517, 0.085)
    ];
    m.add(window.rot(0., HALF_PI, 0.).at(1.545, 1.112, -0.232));
    m
}

pub fn models() -> Vec<Model> {
    vec![
        md("BAKERY", 0.5, true, bakery()),
        md("PATISSERIE", 0.5, true, patisserie()),
        md("APPLE_TREE", 0.3, false, apple_tree()),
        md("HIVE", 0.2, true, hive()),
        md("BEE", 0., false, bee()),
        md("VAN", 0.4, true, van()),
        md("I_BREAD", 0.12, false, bread()),
        md("I_APPLE", 0.12, false, apple_tray()),
        md("I_HONEY", 0.12, false, honey()),
        md("I_CAKE", 0.12, false, cake()),
        md("APPLES", 0., false, apples()),
    ]
}
