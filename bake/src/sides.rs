//! Modelle für die Wiesen neben dem Hof und die Vogelscheuche.
use crate::{geo::*, group, md, Model};
use std::f32::consts::{FRAC_PI_2 as HALF_PI, PI, TAU};

const WOOD: Col = hex(0xd69a58);
const OAK: Col = hex(0xb27941);
const BARK: Col = hex(0x885030);
const HAY: Col = hex(0xffcb58);
const GOLD: Col = hex(0xf49718);
const LEAF: Col = hex(0x4fa548);
const FERN: Col = hex(0x2f8246);
const LIME: Col = hex(0x9bd950);
const TEAL: Col = hex(0x1c9c97);
const CORAL: Col = hex(0xf25f4c);
const CREAM: Col = hex(0xfff6e4);
const WOOL: Col = hex(0xfffaf0);
const INK: Col = hex(0x292439);
const SLATE: Col = hex(0x514657);
const PLUM: Col = hex(0x6837ab);

pub fn models() -> Vec<Model> {
    vec![
        md("SCARECROW", 0.2, true, scarecrow()),
        md("STRAWB", 0.15, true, strawberry()),
        md("I_STRAW", 0.12, false, bowl()),
        md("SHEEP_BODY", 0.3, false, fleece()),
        md("SHEEP_HEAD", 0.2, false, sheep_head()),
        md("SHEEP_LEG", 0.1, false, sheep_leg()),
        md("I_WOOL", 0.12, false, yarn()),
        md("SHED", 0.4, true, shed()),
        md("VINE", 0.25, false, vine()),
        md("I_GRAPE", 0.12, false, grapes()),
        md("PRESS", 0.5, true, press()),
        md("I_JUICE", 0.12, false, juice()),
        md("POND", 0.2, false, pond()),
        md("DUCK", 0.15, false, duck()),
        md("OAK", 0.5, true, oak()),
    ]
}

fn board(w: f32, h: f32, d: f32, c: Col) -> Mesh {
    let (x, y) = (w / 2., h / 2.);
    prism(&[(-x, -y), (x, -y), (x, y), (-x, y)], d, c)
}

fn disk(r: f32, h: f32, n: usize, c: Col) -> Mesh {
    lathe(&[(0., 0.), (r, 0.), (r, h), (0., h)], n, c)
}

fn daisy(r: f32) -> Mesh {
    let mut m = ell_n(0.38, 0.27, 0.38, 7, 3, GOLD).at(0., 0.11, 0.);
    for i in 0..5 {
        m.add(ell_n(0.35, 0.15, 0.51, 5, 3, WOOL).at(0., 0., 0.51).rot(0., i as f32 * TAU / 5., 0.));
    }
    m.scale(r, r, r)
}

fn eye() -> Mesh {
    group![ell_n(0.032, 0.042, 0.019, 8, 5, INK), ell_n(0.011, 0.012, 0.007, 6, 3, WOOL).at(-0.008, 0.014, 0.017)]
}

fn scarecrow() -> Mesh {
    // Der Hut kippt mit dem Kopf nach hinten, damit die Krempe das Lächeln frei lässt.
    let hat = group![
        lathe(
            &[
                (0., 0.),
                (0.335, -0.015),
                (0.375, 0.006),
                (0.371, 0.034),
                (0.23, 0.067),
                (0.198, 0.202),
                (0.162, 0.221),
                (0., 0.215)
            ],
            18,
            HAY
        )
        .paint(|p, c| c.mix(GOLD, 0.3 - p.1 * 2. + p.0.hypot(p.2) * 0.24)),
        lathe(&[(0.235, 0.064), (0.221, 0.13)], 18, CORAL),
        daisy(0.083).rot(1.13, -0.53, 0.).at(-0.12, 0.1, 0.2)
    ]
    .rot(-0.09, 0., -0.1)
    .at(0., 0.126, -0.02);
    let mut head = group![
        ell_n(0.237, 0.213, 0.206, 16, 10, hex(0xffda95)),
        eye().rot(0., 0.42, 0.).at(0.093, 0.029, 0.188).mirror(),
        ell_n(0.045, 0.027, 0.014, 7, 4, hex(0xfc8961)).rot(0.18, 0.66, 0.).at(0.137, -0.024, 0.164).mirror(),
        cone(0.039, 0.086, 7, GOLD).rot(1.7, 0., 0.).at(0., -0.01, 0.198),
        tube(&[v(-0.085, -0.052, 0.184), v(0., -0.087, 0.19), v(0.085, -0.052, 0.184)], 0.011, 0.011, 5, 3, false, INK),
        hat
    ];
    let mut arm = group![
        lathe(&[(0.085, 0.), (0.117, 0.065), (0.094, 0.295), (0.082, 0.34), (0., 0.34)], 10, TEAL),
        lathe(&[(0.1, 0.254), (0.102, 0.27), (0.097, 0.321), (0.087, 0.332)], 10, hex(0x62d3bb)),
        board(0.074, 0.086, 0.016, HAY).rot(0., 0., 0.27).at(0., 0.15, 0.106)
    ];
    let mut m = group![
        lathe(&[(0.064, 0.), (0.057, 0.84), (0.043, 1.35)], 9, OAK),
        lathe(
            &[(0., 0.58), (0.214, 0.568), (0.226, 0.59), (0.19, 0.788), (0.213, 0.964), (0.118, 1.089), (0., 1.1)],
            14,
            TEAL
        )
        .scale(1., 1., 0.84)
        .paint(|p, c| c.mix(hex(0x136e72), (1. - p.1) * 1.3)),
        lathe_arc(&[(0.227, 0.616), (0.204, 0.739)], 4, -0.721, -0.134, hex(0x467dde)).scale(1., 1., 0.84),
        lathe_arc(&[(0.211, 0.706), (0.197, 0.787)], 3, 0.377, 0.834, HAY).scale(1., 1., 0.84),
        ell_n(0.021, 0.022, 0.012, 6, 3, HAY).at(0., 0.787, 0.161),
        ell_n(0.021, 0.022, 0.012, 6, 3, HAY).at(0., 0.908, 0.176),
        ell_n(0.202, 0.068, 0.186, 14, 5, CORAL).at(0., 1.069, 0.),
        prism(&[(-0.107, 0.), (0., -0.14), (0.112, 0.), (0., 0.035)], 0.034, CORAL).at(0., 1.065, 0.177),
        leaf(0.31, 0.075, 0.94, 0.18, CORAL, hex(0xe53548)).rot(1., 0., -1.72).at(0.13, 1.081, 0.054)
    ];
    for a in [-0.619, -0.414, -0.209] {
        for (r, y) in [(0.227, 0.636), (0.212, 0.721)] {
            m.add(
                lathe_arc(&[(r, y - 0.004), (r - 0.002, y + 0.004)], 2, a - 0.051, a + 0.051, CREAM)
                    .scale(1., 1., 0.84),
            );
        }
    }
    for i in -2..=2 {
        let t = i as f32;
        let straw = if i % 2 == 0 { HAY } else { GOLD };
        arm.add(cone(0.026, 0.1525 - t.abs() * 0.01, 5, straw).rot(0.17 * t, 0., 0.187 * t).at(
            -0.029 * t,
            0.302,
            0.015,
        ));
        head.add(cone(0.033, 0.152, 5, straw).rot(0.3, 0., -2.67 + t * 0.22).at(0.167, 0.121, 0.046 * t).mirror());
    }
    for i in 0..13 {
        let a = i as f32 * TAU / 13.;
        m.add(cone(0.032, 0.159, 5, HAY).rot(0.78, 0., 0.).at(0., 1.053, 0.104).rot(0., a, 0.));
        m.add(
            cone(0.029, 0.115, 5, hex(0xf5b340))
                .rot(2.94, 0., 0.)
                .at(0., 0.61, 0.156)
                .rot(0., a, 0.)
                .scale(1., 1., 0.82),
        );
    }
    m.add(arm.rot(0., 0., -1.43).at(0.15, 0.954, 0.).mirror());
    m.add(head.rot(-0.55, 0.12, 0.).at(0., 1.324, 0.05));
    m
}

// Die gleiche spitze Frucht in zwei Detailstufen für Beet und Schälchen.
fn berry(r: f32, detail: bool) -> Mesh {
    let mut m = lathe(
        &[(0., -1.22), (0.43, -0.93), (0.9, -0.15), (1., 0.42), (0.74, 0.82), (0., 0.85)],
        if detail { 10 } else { 7 },
        hex(0xf63042),
    )
    .paint(|p, c| c.mix(hex(0xb60e41), -0.56 * p.1).mix(hex(0xff6441), 0.68 * p.1));
    for i in 0..4 {
        m.add(leaf_k(0.97, 0.33, 0.81, 0.16, 2, FERN, LIME).rot(1.23, i as f32 * HALF_PI, 0.).at(0., 0.891, 0.));
    }
    if detail {
        for (n, y, z) in [(7, 0.29, 0.962), (6, -0.24, 0.839), (4, -0.66, 0.594)] {
            for i in 0..n {
                m.add(ell_n(0.069, 0.103, 0.063, 5, 3, HAY).rot(0.4, 0., 0.).at(0., y, z).rot(
                    0.,
                    i as f32 * TAU / n as f32 + y,
                    0.,
                ));
            }
        }
    }
    m.scale(r, r, r)
}

fn strawberry() -> Mesh {
    let mut m = stem(0.24, 0.021, -0.025, FERN);
    for i in 0..12 {
        let a = 2.4 * i as f32;
        let (h, p, c) = if i < 7 { (0.285, 0.54, LEAF) } else { (0.336, -0.38, LIME) };
        m.add(leaf_k(h, 0.103, 1.53, 0.24, 3, FERN, c).rot(p, a, 0.).at(0., 0.028, 0.));
    }
    for (a, y) in [(0., 0.178), (2.12, 0.218), (4.28, 0.197)] {
        m.add(stem(y + 0.025, 0.01, 0.127, FERN).at(0., 0.04, 0.).rot(0., a, 0.));
        m.add(berry(0.077, false).rot(-0.35, 0., 0.16).at(0., y, 0.155).rot(0., a, 0.));
    }
    m.add(stem(0.198, 0.009, 0.047, LEAF).rot(0., HALF_PI, 0.).at(0., 0.129, -0.008));
    m.add(daisy(0.061).rot(0.51, 0.32, 0.).at(0.047, 0.326, -0.007));
    m
}

fn bowl() -> Mesh {
    let mut m = group![
        lathe(
            &[(0., 0.), (0.102, 0.), (0.146, 0.051), (0.168, 0.103), (0.151, 0.105), (0.131, 0.061), (0., 0.022)],
            16,
            TEAL
        ),
        lathe(&[(0.163, 0.086), (0.17, 0.095), (0.169, 0.11), (0.146, 0.111), (0.146, 0.094)], 16, CREAM),
        berry(0.061, true).rot(-0.24, 0.8, 0.14).at(0., 0.174, 0.)
    ];
    for i in 0..5 {
        m.add(berry(0.055, true).rot(-0.34, 0.13, 0.21).at(0., 0.129, 0.097).rot(0., i as f32 * TAU / 5., 0.));
    }
    m
}

// Überlappende Locken zu einem Fell verschmelzen. Die Hüften bleiben frei beweglich.
fn fleece() -> Mesh {
    let mut curls = vec![];
    for (z, r, n) in [(-0.274, 0.171, 6), (-0.097, 0.213, 8), (0.101, 0.207, 8), (0.264, 0.164, 6)] {
        for i in 0..n {
            let a = i as f32 * TAU / n as f32 + z * 4.;
            curls.push(v(r * a.sin(), r * a.cos() * 0.92, z));
        }
    }
    let body = blob(
        &|p| {
            let mut d = s_ell(p, v(0., 0., 0.), v(0.318, 0.292, 0.399));
            for &c in &curls {
                d = smin(d, (p - c).len() - 0.142, 0.037);
            }
            d + 0.009 * noise(p * 19.)
        },
        v(-0.43, -0.41, -0.49),
        v(0.43, 0.41, 0.49),
        0.042,
        WOOL,
    )
    .paint(|p, c| c.mix(hex(0xefcca1), 0.124 - p.1 * 0.52));
    group![body.scale(1., 1., 0.983), ell_n(0.091, 0.109, 0.081, 9, 5, CREAM).rot(-0.35, 0., 0.).at(0., 0.019, -0.369)]
        .at(0., 0.624, 0.023)
}

fn sheep_head() -> Mesh {
    let face = blob(
        &|p| {
            smin(
                s_ell(p, v(0., 0.022, 0.119), v(0.183, 0.174, 0.165)),
                s_ell(p, v(0., -0.073, 0.222), v(0.127, 0.099, 0.113)),
                0.072,
            )
        },
        v(-0.24, -0.24, -0.12),
        v(0.24, 0.26, 0.409),
        0.036,
        SLATE,
    );
    let half = group![
        ell_n(0.123, 0.057, 0.058, 9, 5, SLATE).rot(0., 0.26, -0.32).at(0.206, 0.053, 0.08),
        ell_n(0.083, 0.033, 0.026, 8, 4, hex(0xf29390)).rot(-0.41, 0.26, -0.32).at(0.221, 0.064, 0.114),
        group![ell_n(0.041, 0.052, 0.022, 9, 5, WOOL), eye().at(-0.003, 0., 0.014)]
            .rot(-0.18, 0.54, 0.)
            .at(0.097, 0.024, 0.251),
        ell_n(0.086, 0.08, 0.096, 9, 5, WOOL).at(0.093, 0.156, 0.118),
        ell_n(0.063, 0.06, 0.073, 8, 5, CREAM).at(0.066, 0.14, 0.196),
        ell_n(0.016, 0.01, 0.009, 6, 3, INK).rot(0., 0.25, 0.25).at(0.041, -0.052, 0.326),
        tube(&[v(0., -0.102, 0.332), v(0.026, -0.111, 0.323), v(0.056, -0.096, 0.32)], 0.006, 0.006, 4, 2, false, INK)
    ];
    group![face, half.mirror(), ell_n(0.096, 0.094, 0.1, 10, 6, WOOL).at(0., 0.183, 0.147)].rot(-0.24, 0., 0.)
}

fn sheep_leg() -> Mesh {
    group![
        lathe(&[(0., -0.38), (0.059, -0.38), (0.068, -0.366), (0.061, -0.297), (0.049, -0.292)], 9, INK)
            .scale(1., 1., 1.16),
        lathe(&[(0.058, -0.304), (0.051, -0.191), (0.071, 0.), (0., 0.)], 9, SLATE),
        ell_n(0.092, 0.119, 0.099, 9, 5, CREAM).at(0., -0.041, 0.)
    ]
}

// Ein breites, mit Banderole zusammengehaltenes Wollknäuel.
fn yarn() -> Mesh {
    let mut m = ell_n(0.151, 0.11, 0.11, 16, 10, hex(0xe4cbaa));
    for i in -6..=6 {
        let t = (i as f32 * 0.225).sin();
        let r = 0.117 * (1. - t * t).sqrt();
        let profile: Vec<_> = (0..=8)
            .map(|j| {
                let a = j as f32 * TAU / 8.;
                (r + 0.018 * a.cos(), 0.15 * t + 0.018 * a.sin())
            })
            .collect();
        let c = if i % 2 == 0 { WOOL } else { CREAM };
        m.add(lathe(&profile, 16, c).rot(0., 0., HALF_PI).rot(0., 0.14, 0.12));
    }
    m.add(group![
        lathe(&[(0.134, -0.049), (0.14, -0.034), (0.14, 0.034), (0.134, 0.049)], 18, TEAL).rot(0., 0., HALF_PI),
        disk(0.043, 0.008, 8, HAY).rot(1., 0., 0.).at(0., 0.074, 0.116),
        ell_n(0.013, 0.024, 0.008, 8, 4, CORAL)
            .rot(0., 0., -0.64)
            .at(0.01, 0., 0.)
            .mirror()
            .rot(-0.57, 0., 0.)
            .at(0., 0.08, 0.125)
    ]);
    m.scale(1.028, 0.943, 1.).at(0., 0.13, 0.)
}

fn shed() -> Mesh {
    let mut m = group![
        rbox(2.16, 0.104, 1.42, 0.041, BARK).at(0., 0.052, 0.),
        board(2.04, 0.04, 1.35, hex(0xf3b24d)).at(0., 0.113, 0.),
        prism(&[(-1.07, 1.28), (1.07, 1.28), (0., 1.814)], 0.132, TEAL).at(0., 0., 0.575),
        rbox(2.112, 0.124, 0.143, 0.034, CREAM).at(0., 1.287, 0.61),
        rbox(0.19, 0.132, 1.6, 0.044, BARK).at(0., 1.833, 0.)
    ];
    for i in 0..5 {
        let c = if i % 2 == 0 { WOOD } else { hex(0xe9aa61) };
        m.add(board(2.02, 0.224, 0.088, c).at(0., 0.25 + 0.23 * i as f32, -0.621));
    }
    let mut side = Mesh::default();
    for z in [-0.594, 0.589] {
        side.add(rbox(0.146, 1.31, 0.153, 0.025, OAK).at(0.993, 0.655, z));
        side.add(board(0.175, 0.18, 0.18, BARK).at(0.993, 0.114, z));
    }
    for y in [0.331, 0.65] {
        side.add(board(0.08, 0.171, 1.12, WOOD).at(0.982, y, 0.));
    }
    side.add(board(0.107, 0.59, 0.117, BARK).rot(0., 0., -0.81).at(0.793, 1.073, 0.58));
    for j in 0..4 {
        let t = (j as f32 + 0.5) * 0.323;
        let c = [hex(0xff9943), hex(0xf57937), hex(0xf76337), CORAL][j];
        side.add(
            rbox(0.365, 0.106, 1.448, 0.032, c).rot(0., 0., -0.078).at(t, 0., 0.).rot(0., 0., -0.461).at(0., 1.822, 0.),
        );
    }
    side.add(rbox(1.338, 0.116, 0.093, 0.027, CREAM).rot(0., 0., -0.46).at(0.586, 1.53, 0.75));
    m.add(side.mirror());
    // Schafsgesicht am offenen Giebel.
    m.add(
        group![
            ell_n(0.18, 0.169, 0.065, 12, 6, CREAM),
            ell_n(0.107, 0.118, 0.049, 9, 5, SLATE).at(0., -0.023, 0.051),
            ell_n(0.068, 0.036, 0.035, 6, 4, SLATE).rot(0., 0., 0.36).at(0.11, 0.028, 0.056).mirror(),
            ell_n(0.019, 0.024, 0.011, 6, 3, WOOL).at(0.045, -0.012, 0.094).mirror(),
            ell_n(0.089, 0.043, 0.039, 8, 4, WOOL).at(0., 0.074, 0.083)
        ]
        .rot(-0.35, 0., 0.)
        .at(0., 1.495, 0.68),
    );
    for (x, y) in [(-0.683, 0.315), (-0.664, 0.657), (-0.155, 0.315)] {
        m.add(rbox(0.492, 0.345, 0.57, 0.062, HAY).at(x, y, -0.263));
        for dx in [-0.137, 0.137] {
            m.add(board(0.039, 0.35, 0.577, OAK).at(x + dx, y, -0.263));
        }
    }
    m
}

// Trauben hängen vom Ursprung abwärts. Im Beet genügen fünf Segmente pro Beere.
fn bunch(r: f32, seg: usize) -> Mesh {
    let mut m = Mesh::default();
    for (i, (x, y, z)) in [
        (-0.52, -0.58, -0.26),
        (0.51, -0.55, -0.26),
        (0., -1.42, -0.33),
        (-0.94, -0.77, 0.27),
        (0.94, -0.77, 0.27),
        (0., -0.7, 0.75),
        (-0.49, -1.62, 0.61),
        (0.49, -1.62, 0.61),
        (0., -2.43, 0.37),
    ]
    .into_iter()
    .enumerate()
    {
        let c = [PLUM, hex(0x8142c1), hex(0x9752ce)][i % 3];
        m.add(
            ell_n(0.589, 0.609, 0.589, seg, if seg == 5 { 4 } else { 6 }, c)
                .paint(|p, c| c.mix(hex(0xcc8eff), p.1 * 0.65).mix(hex(0x472382), -p.1 * 0.63))
                .at(x, y, z),
        );
    }
    m.scale(r, r, r)
}

fn vine() -> Mesh {
    let mut m = group![
        disk(0.047, 1.23, 7, OAK).at(0.369, 0., -0.041).mirror(),
        disk(0.051, 0.062, 7, WOOD).at(0.369, 1.184, -0.041).mirror(),
        board(0.894, 0.067, 0.053, WOOD).at(0., 0.525, -0.008),
        board(0.894, 0.067, 0.053, WOOD).at(0., 1.112, -0.008),
        tube(
            &[v(0., 0.049, 0.026), v(-0.055, 0.33, 0.023), v(0.028, 0.6, 0.06), v(-0.102, 0.96, 0.035)],
            0.049,
            0.029,
            5,
            2,
            false,
            BARK
        ),
        stem(0.816, 0.031, 0.087, FERN).rot(0., 0., -1.45).at(-0.409, 0.925, 0.036)
    ];
    for i in 0..7 {
        let x = (i as f32 - 3.) * 0.092;
        let y = 0.986 + 0.047 * (i as f32 * 2.).sin();
        for (a, t) in [(0.21, 1.), (1.84, -1.)] {
            m.add(
                leaf_k(0.339, 0.144, 1.18, 0.24, 3, FERN, if i % 2 == 0 { LIME } else { hex(0x79c33f) })
                    .rot(a, t * 0.54 * (i as f32 * 2.).cos(), 0.)
                    .at(x, y, 0.066),
            );
        }
    }
    for (x, y, a) in [(-0.274, 0.97, -0.16), (0.013, 0.86, 0.1), (0.272, 1.015, 0.12)] {
        m.add(stem(0.189, 0.014, -0.157, FERN).at(x, y - 0.071, 0.195));
        m.add(bunch(0.09, 5).rot(-0.39, 0., a).at(x, y, 0.193));
    }
    m
}

fn grapes() -> Mesh {
    group![
        bunch(0.102, 10),
        tube(&[v(0., -0.044, 0.), v(0.012, 0.065, 0.016), v(0.065, 0.11, 0.016)], 0.017, 0.012, 6, 2, false, OAK),
        leaf(0.19, 0.084, 0.9, 0.29, FERN, LIME).rot(0.34, 0.1, 1.05).at(0.014, 0.023, 0.013),
        leaf(0.148, 0.07, 0.63, 0.24, FERN, LEAF).rot(0.47, 0., -1.11).at(0.012, 0.037, 0.019)
    ]
    .rot(-1.19, 0., 0.18)
    .scale(1.11, 0.854, 0.93)
    .at(0., 0.122, -0.092)
}

fn juice() -> Mesh {
    group![
        lathe(
            &[
                (0., 0.),
                (0.079, 0.),
                (0.096, 0.018),
                (0.097, 0.181),
                (0.089, 0.206),
                (0.049, 0.24),
                (0.042, 0.265),
                (0.042, 0.313),
                (0., 0.314)
            ],
            16,
            hex(0x97215c)
        )
        .paint(|p, c| hex(0x4c213f).mix(c, p.1 * 6.).mix(PLUM, (p.1 - 0.18) * 9.)),
        lathe(&[(0.097, 0.046), (0.1, 0.05), (0.1, 0.156), (0.097, 0.16)], 16, CREAM),
        bunch(0.03, 7).scale(1., 1., 0.51).at(0., 0.144, 0.098),
        leaf_k(0.056, 0.026, 0.81, 0.2, 3, FERN, LEAF).rot(0., 0., -1.17).at(0., 0.14, 0.104),
        cyl_n(0.054, 0.054, 0.043, 12, GOLD).at(0., 0.282, 0.),
        disk(0.035, 0.024, 10, WOOD).at(0., 0.316, 0.),
        ell_n(0.009, 0.027, 0.005, 6, 4, WOOL).rot(-0.44, -0.54, -0.22).at(-0.05, 0.195, 0.078)
    ]
}

fn barrel() -> Mesh {
    let iron = hex(0x49405b);
    let mut m = lathe(&[(0., 0.), (0.248, 0.), (0.292, 0.29), (0.249, 0.596), (0., 0.596)], 12, OAK)
        .paint(|p, c| c.mix(WOOD, 0.55 + 0.45 * (6. * p.0.atan2(p.2)).cos()));
    for (r, y) in [(0.267, 0.043), (0.3, 0.26), (0.268, 0.503)] {
        m.add(lathe(&[(r - 0.02, 0.), (r, 0.), (r, 0.056), (r - 0.02, 0.056)], 12, iron).at(0., y, 0.));
    }
    m.add(lathe(&[(0.25, 0.573), (0.252, 0.618), (0.218, 0.618), (0.216, 0.59)], 12, WOOD));
    m.add(disk(0.051, 0.017, 7, BARK).at(0.122, 0.592, 0.));
    m
}

fn screw_press() -> Mesh {
    let mut m = group![
        rbox(1.201, 0.153, 0.928, 0.04, BARK).at(0., 0.105, 0.),
        board(0.123, 1.42, 0.156, OAK).at(0.509, 0.803, 0.).mirror(),
        rbox(1.31, 0.182, 0.234, 0.032, WOOD).at(0., 1.324, 0.),
        disk(0.073, 1.11, 9, SLATE).at(0., 0.81, 0.),
        disk(0.137, 0.131, 10, GOLD).at(0., 1.423, 0.),
        disk(0.112, 0.182, 9, BARK).at(0., 1.714, 0.),
        cyl_n(0.048, 0.048, 1.018, 8, WOOD).rot(0., 0., HALF_PI).at(0.509, 1.793, 0.),
        ell_n(0.073, 0.073, 0.073, 7, 4, CORAL).at(0.51, 1.793, 0.).mirror(),
        disk(0.421, 0.114, 12, OAK).at(0., 0.17, 0.),
        disk(0.361, 0.09, 12, BARK).at(0., 0.757, 0.),
        disk(0.368, 0.045, 12, hex(0x932768)).at(0., 0.687, 0.),
        board(0.206, 0.095, 0.205, WOOD).at(0., 0.239, 0.462),
        board(0.125, 0.024, 0.185, hex(0x97215c)).at(0., 0.285, 0.47)
    ];
    for j in 0..14 {
        m.add(board(0.166, 0.479, 0.054, if j % 2 == 0 { WOOD } else { OAK }).at(0., 0.492, 0.375).rot(
            0.,
            j as f32 * TAU / 14.,
            0.,
        ));
    }
    for y in [0.315, 0.593] {
        m.add(lathe(&[(0.369, 0.), (0.415, 0.), (0.415, 0.074), (0.369, 0.074)], 14, SLATE).at(0., y, 0.));
    }
    for j in 0..5 {
        m.add(disk(0.092, 0.044, 9, hex(0x9789a0)).rot(0., 0., 0.24).at(0., 0.897 + j as f32 * 0.071, 0.));
    }
    m
}

fn press() -> Mesh {
    let wall = hex(0xffdfac);
    let wine = hex(0x8e3859);
    // Die Bodenplatte legt das exakte Außenmaß fest. Vor dem Haus bleibt Platz für die Kelter.
    let mut m = group![
        rbox(3.6, 0.126, 2.8, 0.047, hex(0xc8916f)).at(0., 0.063, 0.),
        rbox(3.271, 1.644, 1.53, 0.057, wall).at(0., 0.934, -0.489),
        board(3.303, 0.177, 1.586, wine).at(0., 0.201, -0.49),
        board(3.383, 0.143, 1.621, BARK).at(0., 1.706, -0.488),
        board(0.148, 1.63, 0.163, OAK).at(1.555, 0.92, 0.249).mirror(),
        board(0.141, 1.63, 0.153, OAK).at(1.555, 0.92, -1.198).mirror(),
        screw_press().at(0.948, 0.126, 0.802),
        barrel().at(-1.394, 0.126, 0.649),
        barrel().scale(0.89, 0.89, 0.89).at(-1.173, 0.126, 1.131),
        rbox(0.98, 0.089, 0.51, 0.029, WOOD).at(-0.354, 0.17, 0.586),
        disk(0.064, 0.061, 9, GOLD).rot(HALF_PI, 0., 0.).at(-0.097, 0.831, 0.393)
    ];
    for (r, d, z, c) in [(0.548, 0.11, 0.312, BARK), (0.462, 0.079, 0.361, TEAL)] {
        let mut arch = vec![(-r, 0.206), (r, 0.206)];
        for j in 0..=12 {
            let a = j as f32 * PI / 12.;
            arch.push((r * a.cos(), 1.114 + r * a.sin()));
        }
        m.add(prism(&arch, d, c).at(-0.354, 0., z));
    }
    for x in [-0.578, -0.134] {
        for y in [0.437, 1.03] {
            m.add(board(0.42, 0.075, 0.033, hex(0x136e72)).at(x, y, 0.407));
        }
    }
    m.add(board(0.029, 1.359, 0.03, BARK).at(-0.354, 0.883, 0.403));
    // Gewölbtes Dach aus breiten, überlappenden Bahnen. Die Traube sitzt auf der vorderen Dachhälfte.
    let profile = |a: f32| (1.72 * a.cos(), 1.72 + 1.085 * a.sin());
    let mut arch = vec![];
    for i in 0..=10 {
        arch.push(profile(i as f32 * PI / 10.));
    }
    m.add(prism(&arch, 1.553, wine).at(0., 0., -0.483));
    for i in 0..10 {
        let a = i as f32 * PI / 10.;
        let (x, y) = profile(a);
        let (u, w) = profile(a + PI / 10.);
        let len = (u - x).hypot(w - y);
        let slope = (w - y).atan2(u - x);
        let c = if i % 2 == 0 { hex(0x784c98) } else { hex(0x9159aa) };
        m.add(rbox(len + 0.074, 0.13, 1.874, 0.035, c).rot(0., 0., slope).at((x + u) * 0.5, (y + w) * 0.5, -0.443));
        m.add(board(len + 0.039, 0.129, 0.072, HAY).rot(0., 0., slope).at((x + u) * 0.5, (y + w) * 0.5, 0.51));
    }
    m.add(rbox(0.208, 0.147, 1.901, 0.049, WOOD).at(0., 2.851, -0.441));
    m.add(board(0.157, 0.495, 0.589, BARK).at(-0.153, 2.281, 0.515));
    let window = group![
        disk(0.437, 0.096, 16, OAK).rot(HALF_PI, 0., 0.),
        disk(0.366, 0.044, 16, hex(0x67c4d2)).rot(HALF_PI, 0., 0.).at(0., 0., 0.058),
        board(0.751, 0.056, 0.046, CREAM).at(0., 0., 0.109),
        board(0.056, 0.751, 0.046, CREAM).at(0., 0., 0.109),
        board(0.917, 0.1, 0.176, WOOD).at(0., -0.432, 0.066)
    ];
    m.add(window.rot(0., HALF_PI, 0.).at(1.611, 1.012, -0.472).mirror());
    m.add(
        group![
            disk(0.635, 0.133, 16, BARK).rot(HALF_PI, 0., 0.),
            disk(0.569, 0.112, 16, CREAM).rot(HALF_PI, 0., 0.).at(0., 0., 0.041),
            bunch(0.234, 7).at(0., 0.236, 0.207),
            leaf(0.563, 0.215, 0.82, 0.22, FERN, LIME).rot(0.16, 0., 1.07).at(0., 0.19, 0.202),
            leaf(0.47, 0.19, 0.61, 0.22, FERN, LEAF).rot(0.36, 0., -1.26).at(0., 0.19, 0.202)
        ]
        .rot(-0.48, 0., 0.)
        .at(-0.153, 2.375, 0.799),
    );
    m
}

fn lily() -> Mesh {
    let mut m = group![
        lathe_arc(&[(0.237, 0.), (0.241, 0.019), (0., 0.023)], 16, 0.2, TAU - 0.29, FERN)
            .paint(|p, c| c.mix(hex(0x84cd56), p.0 * 1.6 + 0.41)),
        ell_n(0.052, 0.043, 0.052, 7, 4, HAY).at(0., 0.095, 0.)
    ];
    for i in 0..10 {
        let pitch = if i % 2 == 0 { 0.33 } else { 0.93 };
        m.add(
            leaf_k(0.161, 0.052, 0.47, 0.29, 3, hex(0xf2628c), hex(0xffe6ee))
                .rot(pitch, i as f32 * TAU / 10., 0.)
                .at(0., 0.026, 0.),
        );
    }
    m
}

fn pond() -> Mesh {
    // Gemeinsame, leicht wellige Kontur für Wasser, Sand und Steine.
    let shore = |a: f32| 0.961 + 0.023 * (a * 5.).sin() + 0.016 * (a * 3. + 0.54).cos();
    let mut m = group![
        lathe(&[(1.9, 0.), (1.86, 0.066), (1.749, 0.105), (1.591, 0.063), (1.553, 0.03)], 48, hex(0xe9bb79)),
        lathe(
            &[
                (1.681, 0.05),
                (1.419, 0.05),
                (1.279, 0.05),
                (1.06, 0.05),
                (0.83, 0.05),
                (0.62, 0.05),
                (0.411, 0.05),
                (0., 0.05)
            ],
            48,
            hex(0x369ed1)
        )
        .paint(|p, c| c.mix(hex(0x63e2d3), (p.0.hypot(p.2) - 0.96) * 1.62))
    ];
    for q in &mut m.v {
        let k = shore(q.p.0.atan2(q.p.2));
        q.p.0 *= k;
        q.p.2 *= k;
    }
    for i in 0..30 {
        let a = i as f32 * TAU / 30.;
        let t = (a * 7.).sin();
        if t < -0.71 {
            continue;
        }
        let c = [hex(0xada0a1), hex(0x938993), hex(0xdac6af), hex(0xb6b8bf)][i % 4];
        m.add(
            ell_n(0.17 + t * 0.048, 0.089 + t * 0.01, 0.151, 8, 4, c)
                .rot(0., t * 0.38, 0.)
                .at(0., 0.1, 1.719 * shore(a))
                .rot(0., a, 0.),
        );
    }
    for (a, h) in [(-2.33, 0.68), (-1.99, 0.53), (2.14, 0.54), (2.39, 0.65), (-0.91, 0.37)] {
        let mut reeds = Mesh::default();
        for j in 0..6 {
            reeds.add(leaf_k(h, 0.066, 0.83, 0.21, 3, FERN, LIME).rot(-0.11 + j as f32 * 0.066, j as f32 * 2.4, 0.));
        }
        reeds.add(stem(h, 0.019, 0.058, LEAF));
        reeds.add(cyl_n(0.05, 0.042, 0.198, 7, BARK).rot(0.17, 0., 0.).at(0., h - 0.036, 0.05));
        m.add(reeds.at(0., 0.04, 1.453).rot(0., a, 0.));
    }
    for (x, z, k) in [(-1.02, 0.185, 1.), (-0.756, 0.576, 0.74), (0.951, -0.577, 0.896)] {
        m.add(lily().scale(k, k, k).rot(0., x * 3., 0.).at(x, 0.052, z));
    }
    for (x, z, r) in [(0.77, 0.886, 0.173), (1.067, 0.703, 0.117), (-0.95, -0.32, 0.148)] {
        m.add(
            lathe_arc(&[(r, 0.), (r, 0.017), (0., 0.023)], 12, 0.23, TAU - 0.29, LEAF)
                .rot(0., z * 3., 0.)
                .at(x, 0.051, z),
        );
    }
    // Kleine helle Reflexe am Ufer. Die Mitte bleibt frei.
    for (a, len, r) in [
        (0.12, 0.48, 1.28),
        (0.35, 0.17, 1.16),
        (1.07, 0.31, 1.32),
        (-1.69, 0.33, 1.232),
        (2.815, 0.49, 1.21),
        (2.77, 0.172, 1.08),
    ] {
        m.add(lathe_arc(&[(r + 0.021, 0.055), (r - 0.021, 0.055)], 8, a, a + len, hex(0xbbf2ee)));
    }
    m
}

fn duck() -> Mesh {
    let emerald = hex(0x087e70);
    let mut body = blob(
        &|p| {
            let belly = s_ell(p, v(0., 0.044, -0.026), v(0.127, 0.109, 0.186));
            let tail = s_cap(p, v(0., 0.07, -0.123), v(0., 0.136, -0.233), 0.066, 0.022);
            smin(belly, tail, 0.037)
        },
        v(-0.18, -0.115, -0.306),
        v(0.18, 0.217, 0.227),
        0.028,
        CREAM,
    )
    .paint(|p, c| c.mix(hex(0xad552e), (p.2 - 0.022) * 16.).mix(INK, (-p.2 - 0.162) * 22.));
    body.add(group![
        ell_n(0.046, 0.066, 0.132, 10, 6, hex(0xb0977d)).rot(0.12, 0., 0.).at(0.102, 0.078, -0.056).mirror(),
        ell_n(0.021, 0.036, 0.085, 8, 4, hex(0x435da6)).rot(0.18, 0., 0.41).at(0.132, 0.093, -0.092).mirror(),
        ell_n(0.077, 0.071, 0.081, 10, 6, CREAM).at(0., 0.134, 0.082),
        ell_n(0.099, 0.102, 0.101, 13, 8, emerald).paint(|p, c| c.mix(TEAL, p.1 * 8.)).at(0., 0.218, 0.095),
        group![
            eye().scale(0.53, 0.49, 0.56).rot(-0.16, 0.85, 0.).at(0.074, 0.014, 0.066).mirror(),
            ell_n(0.056, 0.019, 0.062, 10, 5, GOLD).at(0., -0.032, 0.121),
            ell_n(0.051, 0.022, 0.064, 10, 5, hex(0xffc531)).at(0., -0.019, 0.121),
            ell_n(0.005, 0.004, 0.009, 5, 3, BARK).at(0.018, 0.001, 0.131).mirror()
        ]
        .rot(-0.19, 0., 0.)
        .at(0., 0.218, 0.095)
    ]);
    body.scale(1., 1., 0.94)
}

fn oak() -> Mesh {
    let crown = blob(
        &|p| {
            let mut d = s_ell(p, v(-0.22, 3.21, -0.19), v(0.923, 0.78, 0.853));
            for (x, y, z, r) in [
                (-0.823, 2.77, -0.32, 0.784),
                (-0.483, 2.64, 0.518, 0.787),
                (0.272, 2.818, 0.688, 0.617),
                (0.93, 2.63, 0.133, 0.66),
                (0.593, 2.87, -0.727, 0.751),
                (-0.182, 2.66, -0.81, 0.77),
                (0.515, 3.376, -0.029, 0.555),
                (-0.892, 3.298, 0.313, 0.483),
            ] {
                d = smin(d, (p - v(x, y, z)).len() - r, 0.183);
            }
            d + 0.064 * noise(p * 4.12)
        },
        v(-1.856, 1.578, -1.815),
        v(1.79, 4.35, 1.654),
        0.201,
        LEAF,
    )
    .paint(|p, _| FERN.mix(hex(0x97d34f), (p.1 - 1.955) * 0.51 + noise(p * 3.47) * 0.113));
    let mut m = group![
        crown.scale(0.939, 1.001, 0.944),
        lathe(&[(0.475, 0.), (0.344, 0.201), (0.248, 0.747), (0.263, 1.221), (0.191, 1.976), (0.098, 2.674)], 11, BARK)
            .bend(2.674, -0.289)
            .paint(|p, c| c.mix(OAK, 0.42 + noise(p * 2.))),
        tube(&[v(0.03, 1.11, 0.), v(-0.607, 1.72, 0.16), v(-0.887, 2.331, 0.256)], 0.201, 0.092, 8, 3, false, BARK),
        tube(
            &[v(0., 1.21, -0.03), v(0.323, 1.765, 0.38), v(0.672, 1.885, 0.744), v(1.347, 1.96, 0.795)],
            0.192,
            0.076,
            9,
            3,
            false,
            OAK
        ),
        tube(&[v(0.692, 1.88, 0.736), v(0.961, 2.12, 0.403), v(1.05, 2.413, 0.194)], 0.119, 0.079, 7, 2, false, BARK),
        rbox(0.87, 0.098, 0.349, 0.036, CORAL).at(0.944, 0.458, 0.868),
        rbox(0.849, 0.049, 0.336, 0.021, WOOD).at(0.944, 0.519, 0.868)
    ];
    for x in [0.609, 1.26] {
        let y = 1.896 + (x - 0.8) * 0.119;
        m.add(tube(&[v(x, 0.414, 0.873), v(x, 0.53, 0.868), v(x, y, 0.779)], 0.025, 0.021, 6, 1, false, HAY));
        m.add(ring(0.107, 0.022, HAY).rot(0., 0., HALF_PI).at(x, y, 0.758));
    }
    for i in 0..6 {
        let a = i as f32 * TAU / 6.;
        let mut root = lathe(&[(0.167, 0.), (0.147, 0.123), (0.095, 0.298), (0.069, 0.589)], 8, BARK);
        for q in &mut root.v {
            q.p.2 += 0.472 - 0.554 * q.p.1.sqrt();
            q.n = (q.n + v(0., 0.61 * q.n.2, 0.)).norm();
        }
        m.add(root.rot(0., a, 0.));
    }
    for (x, y, z, a) in [
        (-0.96, 3.465, 0.6, -0.7),
        (0.417, 3.289, 1.028, 0.821),
        (1.336, 2.86, 0.32, 1.61),
        (-0.183, 3.784, -0.613, -2.),
        (-1.197, 2.937, -0.617, -1.),
    ] {
        for t in [-0.63, 0.63] {
            m.add(leaf_k(0.312, 0.131, 1.2, 0.23, 4, LEAF, hex(0xc5e95b)).rot(0.477, a + t, 0.).at(
                x * 0.96,
                y,
                z * 0.95,
            ));
        }
    }
    m
}
