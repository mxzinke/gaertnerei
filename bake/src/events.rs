//! Krähen, Hofrunde, Sterne und Bilder für Vorteile.
use crate::{geo::*, group, md, Model};
const SUN: Col = hex(0xffc531);
const CREAM: Col = hex(0xfff6e4);
const INK: Col = hex(0x2f3350);
const LEAF: Col = hex(0x4fa548);
const CORAL: Col = hex(0xf25f4c);
const TEAL: Col = hex(0x1c9c97);
const WOOD: Col = hex(0xb27941);

use std::f32::consts::{FRAC_PI_2 as HALF_PI, PI, TAU};
const PLUM: Col = hex(0x39365f);
const IRIS: Col = hex(0x585496);
const GOLD: Col = hex(0xf48a15);
const MINT: Col = hex(0x5fe2bc);

fn crow() -> Mesh {
    let eye = group![
        ell_n(0.048, 0.055, 0.024, 8, 4, CREAM),
        ell_n(0.034, 0.041, 0.018, 7, 3, hex(0x19162d)).at(-0.005, 0., 0.015),
        ell_n(0.012, 0.012, 0.007, 5, 2, CREAM).at(-0.014, 0.017, 0.031)
    ]
    .rot(-0.19, 0.77, 0.)
    .at(0.095, 0.031, 0.098);
    let foot = group![
        lathe(&[(0.015, 0.), (0.02, 0.14)], 5, INK),
        ell_n(0.025, 0.017, 0.052, 6, 3, GOLD).at(0., 0., 0.023),
        ell_n(0.013, 0.012, 0.04, 5, 3, GOLD)
            .rot(0., 0.62, 0.)
            .at(0.023, 0., 0.024)
    ]
    .at(0.068, 0.017, 0.025);
    let head = group![
        ell_n(0.148, 0.141, 0.146, 12, 7, PLUM).paint(|p, c| c.mix(IRIS, p.1 * 4.)),
        eye.mirror(),
        lathe(&[(0.064, 0.), (0.068, 0.046), (0.035, 0.105), (0., 0.148)], 8, SUN)
            .scale(1., 1., 0.67)
            .paint(|p, c| c.mix(GOLD, 0.35 + p.2 * 18.))
            .rot(1.69, 0., 0.)
            .at(0., -0.017, 0.107),
        ell_n(0.033, 0.029, 0.088, 6, 3, IRIS)
            .rot(0.49, -0.23, 0.)
            .at(0., 0.125, -0.035)
    ]
    .at(0., 0.391, 0.113);
    group![
        ell_n(0.15, 0.155, 0.211, 11, 6, INK)
            .rot(-0.25, 0., 0.)
            .at(0., 0.233, -0.012),
        ell_n(0.053, 0.023, 0.121, 7, 4, PLUM)
            .rot(0.32, 0.24, 0.)
            .at(-0.036, 0.263, -0.186)
            .mirror(),
        head,
        foot.mirror()
    ]
}

fn wing() -> Mesh {
    // Beim Spiegeln wechselt der Drehsinn. Beide Seiten der gewölbten
    // Federfläche verwenden dieselben Normalen für eine einheitliche Beleuchtung.
    let feather = |x, y, z, c| {
        let mut m = lathe(&[(1., 0.), (0.74, 0.68), (0., 1.)], 8, c);
        for q in &mut m.v {
            q.n = q.p.norm();
        }
        for i in (0..m.i.len()).step_by(3) {
            m.i.extend([m.i[i], m.i[i + 2], m.i[i + 1]]);
        }
        m.scale(x, y, z)
    };
    let mut m = feather(0.173, 0.035, 0.122, PLUM).at(0.173, 0., 0.);
    for i in 0..4 {
        let t = i as f32;
        m.add(
            feather(0.18 - t * 0.012, 0.018, 0.051, INK.mix(IRIS, 0.52 - t * 0.14))
                .rot(0., -0.19 + t * 0.21, 0.)
                .at(0.321 - t * 0.022, -t * 0.004, 0.071 - t * 0.053),
        );
    }
    m
}

// Gewölbte Vorder- und Rückseite, von der Aussenkontur zur Mitte hin aufgebaut.
fn relief(path: &[(f32, f32)], layers: &[(f32, f32, Col)]) -> Mesh {
    let mut m = Mesh::default();
    let n = path.len() as u32;
    for &(scale, z, c) in layers {
        let base = m.v.len() as u32;
        for &(x, y) in path {
            m.v.push(Vert {
                p: v(x * scale, y * scale, z),
                n: V3::default(),
                c,
                ao: 1.,
            });
        }
        if base == 0 {
            continue;
        }
        for i in 0..n {
            let a = base + i;
            let b = base + (i + 1) % n;
            m.i.extend([a - n, b - n, b, a - n, b, a]);
        }
    }
    let base = m.v.len() as u32 - n;
    for i in 0..n {
        let j = (i + 1) % n;
        m.i.extend([base + i, base + j, base + n]);
    }
    m.v.push(Vert {
        p: v(0., 0., layers.last().unwrap().1 + 0.015),
        n: V3::default(),
        c: layers.last().unwrap().2,
        ao: 1.,
    });
    for tri in m.i.chunks_exact(3) {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| m.v[i as usize].p);
        let normal = (b - a).cross(c - a).norm();
        for &i in tri {
            m.v[i as usize].n = m.v[i as usize].n + normal;
        }
    }
    for q in &mut m.v {
        q.n = q.n.norm();
    }
    let back = m.clone().scale(1., 1., -1.);
    m.add(back);
    m
}

fn star() -> Mesh {
    let mut outline = vec![];
    for i in 0..5 {
        let (s, c) = (i as f32 * TAU / 5.).sin_cos();
        for (x, y) in [
            (0.064, 0.515),
            (0.038, 0.55),
            (0., 0.562),
            (-0.038, 0.55),
            (-0.064, 0.515),
            (-0.167, 0.251),
            (-0.194, 0.229),
        ] {
            outline.push((c * x - s * y, s * x + c * y));
        }
    }
    relief(
        &outline,
        &[
            (1., 0., GOLD),
            (0.977, 0.057, SUN),
            (0.87, 0.098, hex(0xffed76)),
            (0.77, 0.11, SUN),
            (0.48, 0.14, hex(0xffd735)),
        ],
    )
    .paint(|p, c| c.mix(hex(0xfff59d), (p.1 - p.0) * 0.84))
    .at(0., -0.045, 0.)
}

fn arch() -> Mesh {
    let mut side = group![
        prism(&[(-0.08, 0.), (0.08, 0.), (0.08, 1.52), (-0.08, 1.52)], 0.16, CREAM),
        lathe(&[(0.16, 0.), (0.16, 0.16), (0.125, 0.21), (0., 0.21)], 8, TEAL),
        lathe(&[(0.14, 0.), (0.14, 0.065), (0., 0.065)], 8, SUN).at(0., 1.4, 0.)
    ];
    let vine: Vec<_> = (0..=14)
        .map(|i| {
            let t = i as f32;
            v(0.107 * (t * 0.9).cos(), 0.19 + t * 0.095, 0.107 * (t * 0.9).sin())
        })
        .collect();
    side.add(tube(&vine, 0.033, 0.024, 4, 1, false, LEAF));
    for (i, p) in vine.iter().step_by(3).enumerate() {
        side.add(
            leaf_k(0.186, 0.084, 0.56, 0.34, 2, hex(0x228245), hex(0x97d34f))
                .rot(-0.42, 0., if i % 2 == 0 { 0.54 } else { -0.94 })
                .at(p.0, p.1, p.2),
        );
    }
    let mut m = side.at(1.03, 0., 0.).mirror();
    let arc: Vec<_> = (0..=16)
        .map(|i| {
            let a = i as f32 * PI / 16.;
            v(1.03 * a.cos(), 1.48 + 0.43 * a.sin(), 0.)
        })
        .collect();
    m.add(tube(&arc, 0.105, 0.105, 6, 1, false, hex(0x328c4a)));
    for (x, y, c) in [
        (1.07, 0.52, CORAL),
        (1., 1.06, hex(0xff85b0)),
        (1.03, 1.55, SUN),
        (0.72, 1.81, CORAL),
    ] {
        let mut flower = Mesh::default();
        for i in 0..5 {
            flower.add(
                ell_n(0.062, 0.083, 0.052, 4, 2, c)
                    .at(0., 0.076, 0.)
                    .rot(0., 0., i as f32 * TAU / 5.),
            );
        }
        flower.add(ell_n(0.056, 0.056, 0.048, 5, 2, if x == 1.03 { CORAL } else { SUN }).at(0., 0., 0.044));
        let pair = flower.rot(-0.51, 0., 0.).at(x, y, 0.113).mirror();
        m.add(pair.clone().scale(1., 1., -1.));
        m.add(pair);
    }
    let points: Vec<_> = (0..10)
        .map(|i| {
            let a = HALF_PI + i as f32 * PI / 5.;
            let r = if i % 2 == 0 { 0.59 } else { 0.3 };
            (a.cos() * r, a.sin() * r)
        })
        .collect();
    m.add(
        relief(&points, &[(1., 0., GOLD), (0.78, 0.14, SUN)])
            .scale(0.44, 0.44, 0.95)
            .at(0., 1.94, 0.),
    );
    m
}

fn swirl() -> Mesh {
    let spiral: Vec<_> = (0..=32)
        .map(|i| {
            let t = i as f32 / 32.;
            let a = 3.55 - t * 8.15;
            let r = 0.055 + 0.423 * t;
            v(r * a.cos(), r * a.sin(), 0.)
        })
        .collect();
    group![
        tube(&spiral, 0.036, 0.078, 7, 1, false, TEAL).paint(|p, c| c.mix(MINT, 0.4 + p.1)),
        tube(
            &[
                v(-0.49, -0.13, 0.),
                v(-0.36, -0.36, 0.),
                v(-0.12, -0.48, 0.),
                v(0.13, -0.48, 0.)
            ],
            0.014,
            0.048,
            6,
            3,
            false,
            SUN
        ),
        leaf(0.34, 0.108, 0.38, 0.42, GOLD, SUN)
            .rot(0., 0., -1.98)
            .at(-0.042, 0.47, 0.019),
        leaf(0.31, 0.099, 0.52, 0.43, TEAL, MINT)
            .rot(0., 0., -0.98)
            .at(0.14, -0.48, 0.)
    ]
}

fn clock() -> Mesh {
    let mut m = group![
        lathe(
            &[
                (0., -0.115),
                (0.41, -0.115),
                (0.477, -0.066),
                (0.48, 0.065),
                (0.445, 0.127),
                (0.394, 0.127),
                (0.378, 0.086)
            ],
            28,
            CORAL
        )
        .rot(HALF_PI, 0., 0.),
        lathe(&[(0.39, 0.096), (0., 0.096)], 28, CREAM).rot(HALF_PI, 0., 0.),
        lathe(
            &[(0.056, 0.), (0.056, 0.058), (0.108, 0.058), (0.108, 0.131), (0., 0.131)],
            10,
            INK
        )
        .at(0., 0.454, 0.),
        tube(
            &[v(-0.148, 0.122, 0.12), v(0., 0., 0.12), v(0.157, 0.229, 0.12)],
            0.041,
            0.027,
            6,
            1,
            false,
            INK
        ),
        ell_n(0.059, 0.059, 0.028, 8, 4, SUN).at(0., 0., 0.155)
    ];
    for i in 0..12 {
        let r = if i % 3 == 0 { 0.029 } else { 0.015 };
        m.add(
            ell_n(r, r * 1.52, 0.012, 5, 2, INK)
                .at(0., 0.323, 0.098)
                .rot(0., 0., i as f32 * PI / 6.),
        );
    }
    m.at(0., -0.066, 0.)
}

fn scare() -> Mesh {
    let straw = hex(0xffcb58);
    let mut half = group![
        ell_n(0.032, 0.044, 0.02, 6, 4, INK).at(0.099, 0.092, 0.209),
        ell_n(0.044, 0.029, 0.014, 6, 3, CORAL)
            .rot(0., 0.6, 0.)
            .at(0.141, 0.027, 0.179),
        lathe(&[(0.103, 0.), (0.093, 0.28), (0., 0.28)], 8, TEAL)
            .rot(0., 0., -1.42)
            .at(0.119, -0.225, 0.)
    ];
    for i in -1..=1 {
        half.add(cone(0.035, 0.146, 5, straw).rot(0., 0., -1.39 + i as f32 * 0.39).at(
            0.363,
            -0.182 + i as f32 * 0.033,
            0.,
        ));
    }
    group![
        half.mirror(),
        lathe(&[(0., 0.), (0.055, 0.), (0.055, 0.41)], 7, WOOD).at(0., -0.56, 0.),
        lathe(
            &[(0., -0.407), (0.204, -0.407), (0.17, -0.199), (0.1, -0.117)],
            10,
            TEAL
        ),
        ell_n(0.19, 0.064, 0.194, 10, 4, CORAL).at(0., -0.145, 0.),
        ell_n(0.25, 0.235, 0.224, 13, 7, hex(0xffda95)).at(0., 0.064, 0.),
        cone(0.044, 0.086, 5, GOLD).rot(HALF_PI, 0., 0.).at(0., 0.044, 0.219),
        tube(
            &[v(-0.078, -0.018, 0.196), v(0., -0.05, 0.2), v(0.078, -0.018, 0.196)],
            0.012,
            0.012,
            4,
            2,
            false,
            INK
        ),
        lathe(
            &[
                (0., 0.),
                (0.387, 0.012),
                (0.4, 0.051),
                (0.254, 0.084),
                (0.196, 0.255),
                (0., 0.264)
            ],
            14,
            straw
        )
        .rot(0., 0., -0.08)
        .at(0., 0.213, 0.),
        lathe(&[(0.26, 0.08), (0.237, 0.151)], 14, CORAL)
            .rot(0., 0., -0.08)
            .at(0., 0.213, 0.)
    ]
}

fn flag() -> Mesh {
    let mut m = group![
        lathe(&[(0., -0.55), (0.046, -0.55), (0.046, 0.51)], 9, WOOD),
        ell_n(0.073, 0.073, 0.073, 9, 5, SUN).at(0., 0.527, 0.)
    ];
    for i in 0..5 {
        for j in 0..3 {
            let c = if (i + j) % 2 == 0 { INK } else { CREAM };
            let mut tile = prism(&[(0., 0.), (0.18, 0.), (0.18, 0.19), (0., 0.19)], 0.04, c).at(
                0.022 + 0.18 * i as f32,
                -0.12 + 0.19 * j as f32,
                0.,
            );
            for q in &mut tile.v {
                let a = q.p.0 * 6.7;
                q.p.1 += a.sin() * 0.052;
                q.p.2 += a.sin() * 0.089;
                q.n.0 -= a.cos() * 6.7 * (q.n.1 * 0.052 + q.n.2 * 0.089);
                q.n = q.n.norm();
            }
            m.add(tile);
        }
    }
    m.at(-0.43, 0., 0.).rot(0., 0., 0.14)
}

fn clover() -> Mesh {
    let mut m = tube(
        &[v(0., 0.04, -0.045), v(-0.026, -0.28, -0.05), v(-0.181, -0.54, -0.027)],
        0.048,
        0.03,
        6,
        4,
        false,
        LEAF,
    );
    let path = [
        (0., -0.249),
        (0.155, -0.091),
        (0.202, 0.032),
        (0.182, 0.121),
        (0.104, 0.167),
        (0.044, 0.153),
        (0., 0.111),
        (-0.044, 0.153),
        (-0.104, 0.167),
        (-0.182, 0.121),
        (-0.202, 0.032),
        (-0.155, -0.091),
    ];
    for i in 0..4 {
        m.add(
            relief(
                &path,
                &[
                    (1., 0., hex(0x169856)),
                    (0.86, 0.055, hex(0x5bcf46)),
                    (0.47, 0.08, hex(0x8ede39)),
                ],
            )
            .paint(|p, c| c.mix(hex(0x00854c), -p.1 * 4.))
            .at(0., 0.272, 0.)
            .rot(0., 0., 0.69 + i as f32 * HALF_PI)
            .at(0., 0.075, 0.),
        );
    }
    m.add(ell_n(0.064, 0.064, 0.044, 7, 4, SUN).at(0., 0.075, 0.047));
    m
}

pub fn models() -> Vec<Model> {
    let icon = |name, m: Mesh| md(name, 0., false, m.rot(-0.31, 0.29, 0.));
    vec![
        md("CROW", 0.1, false, crow()),
        md("CROW_WING", 0., false, wing()),
        md("ARCH", 0.2, true, arch()),
        icon("K_STAR", star()),
        icon("K_SWIRL", swirl()),
        icon("K_CLOCK", clock()),
        icon("K_SCARE", scare()),
        icon("K_FLAG", flag()),
        icon("K_CLOVER", clover()),
    ]
}
