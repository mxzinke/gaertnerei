//! Der Hofladen ergänzt STAND_XL. Die Laternenpfosten tragen die vordere Dachkante mit.
use crate::{geo::*, group, md, Model};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const OAK: Col = hex(0xb27941);
const BARK: Col = hex(0x885030);
const HONEY: Col = hex(0xe4a158);
const IVORY: Col = hex(0xfff6e4);
const WHITE: Col = hex(0xf4faf8);
const TEAL: Col = hex(0x1c9c97);
const GREEN: Col = hex(0x268756);
const PETROL: Col = hex(0x105768);
const CORAL: Col = hex(0xf25f4c);
const SUN: Col = hex(0xffc531);
const GOLD: Col = hex(0xf7971c);
const GLASS: Col = hex(0xc9f3ff);

fn board(w: f32, h: f32, d: f32, c: Col) -> Mesh {
    let (x, y) = (w / 2., h / 2.);
    prism(&[(-x, -y), (x, -y), (x, y), (-x, y)], d, c)
}

// Lokale x-Achse entlang des Balkens, mit etwas Überstand für die Gehrung.
fn beam(a: V3, b: V3, w: f32, d: f32, c: Col) -> Mesh {
    let (p, t) = ((a + b) * 0.5, b - a);
    board(t.len() + w * 0.42, w, d, c)
        .rot(0., 0., t.1.atan2(t.0.hypot(t.2)))
        .rot(0., -t.2.atan2(t.0), 0.)
        .at(p.0, p.1, p.2)
}

// Der transparente Durchgang rendert beide Seiten. Nur eine Lage Glas pro Scheibe.
fn pane(a: V3, b: V3, c: V3, d: V3) -> Mesh {
    let n = (c - a).cross(d - b).norm();
    Mesh {
        v: [a, b, c, d].map(|p| Vert { p, n, c: GLASS, ao: 1. }).to_vec(),
        i: vec![0, 1, 2, 0, 2, 3],
    }
}

fn flower(r: f32, c: Col) -> Mesh {
    let mut m = ell_n(0.37, 0.37, 0.23, 6, 3, SUN).at(0., 0., 0.12);
    for j in 0..6 {
        m.add(
            ell_n(0.32, 0.51, 0.17, 5, if r > 0.2 { 4 } else { 2 }, c)
                .at(0., 0.51, 0.)
                .rot(0., 0., TAU * j as f32 / 6.),
        );
    }
    m.scale(r, r, r)
}

fn bouquet() -> Mesh {
    let mut m = ell_n(0.237, 0.17, 0.224, 8, 4, hex(0x30864a));
    for i in 0..8 {
        let a = i as f32 * PI / 4.;
        m.add(leaf_k(0.305, 0.095, 1.26, 0.35, 2, hex(0x247344), hex(0x9bd950)).rot(
            0.63 + 0.52 * (i % 2) as f32,
            a,
            0.,
        ));
    }
    for (x, y, z, c) in [
        (-0.109, 0.112, 0.103, CORAL),
        (0.115, 0.134, 0.085, IVORY),
        (0., 0.177, -0.111, hex(0xff699a)),
    ] {
        m.add(flower(0.138, c).rot(-0.88, x * 3., 0.).at(x, y, z));
    }
    m
}

fn basket() -> Mesh {
    let mut m = group![
        lathe(
            &[(0., 0.), (0.149, 0.01), (0.218, 0.14), (0.234, 0.21), (0., 0.21)],
            12,
            hex(0xd96640)
        ),
        lathe(
            &[(0.227, 0.142), (0.24, 0.172), (0.24, 0.205), (0.228, 0.218)],
            12,
            IVORY
        ),
        bouquet().at(0., 0.232, 0.),
    ];
    for x in [-0.217, 0.217] {
        m.add(beam(v(x, 0.176, 0.), v(0., 0.84, 0.), 0.022, 0.022, BARK));
    }
    m
}

fn sign() -> Mesh {
    let mut m = group![
        rbox(1.87, 0.60, 0.136, 0.065, BARK),
        rbox(1.792, 0.52, 0.076, 0.032, HONEY).at(0., 0., 0.063),
        flower(0.303, IVORY).at(0., 0., 0.117),
    ];
    for s in [-1., 1.] {
        m.add(ell_n(0.052, 0.052, 0.028, 7, 3, BARK).at(s * 0.764, 0., 0.11));
        for (y, r) in [(0.01, 1.08), (-0.05, 1.93)] {
            m.add(
                leaf_k(0.34, 0.093, 0.29, 0.29, 3, GREEN, hex(0x9bd950))
                    .rot(0., 0., -s * r)
                    .at(s * 0.284, y, 0.106),
            );
        }
    }
    m.rot(-1.045, 0., 0.)
}

fn lights() -> Mesh {
    let mut m = Mesh::default();
    let point = |u: f32| {
        v(
            1.68 + 3.46 * u,
            2.98 - 0.61 * u * (1. - u),
            -0.716 + 0.48 * u * (1. - u),
        )
    };
    for j in 0..8 {
        let p = point((j as f32 + 0.5) / 8.);
        m.add(beam(
            point(j as f32 / 8.),
            point((j + 1) as f32 / 8.),
            0.019,
            0.019,
            PETROL,
        ));
        m.add(board(0.066, 0.089, 0.057, GREEN).at(p.0, p.1 - 0.033, p.2));
        m.add(ell_n(0.092, 0.116, 0.092, 7, 4, hex(0xffc42c)).at(p.0, p.1 - 0.115, p.2 + 0.074));
    }
    m.mirror()
}

fn laurel() -> Mesh {
    let mut branch = Mesh::default();
    for j in 0..4 {
        let x = j as f32 * 0.248;
        branch.add(beam(
            v(0.454 + x, 0.024 + x * x * 0.18, 0.),
            v(0.702 + x, 0.024 + (x + 0.248).powi(2) * 0.18, 0.),
            0.042,
            0.044,
            GOLD,
        ));
        for a in [-0.75, -2.14] {
            branch.add(
                leaf_k(0.335, 0.105, 0.24, 0.28, 3, GOLD, SUN)
                    .rot(0., 0., a + x * 0.39)
                    .at(0.463 + x, 0.024 + x * x * 0.18, 0.),
            );
        }
    }
    branch.rot(-0.808, 0., 0.).at(0., 3.837, -0.362)
}

fn clock() -> Mesh {
    let mut m = lathe(
        &[
            (0., 0.),
            (0.497, 0.),
            (0.554, 0.066),
            (0.55, 0.156),
            (0.501, 0.183),
            (0.443, 0.183),
            (0.438, 0.146),
            (0., 0.146),
        ],
        28,
        GOLD,
    )
    .paint(|p, c| {
        if p.1 < 0.07 {
            PETROL
        } else if p.1 > 0.17 {
            SUN
        } else {
            c
        }
    })
    .rot(FRAC_PI_2, 0., 0.);
    m.add(
        lathe(&[(0.44, 0.), (0., 0.)], 28, IVORY)
            .rot(FRAC_PI_2, 0., 0.)
            .at(0., 0., 0.151),
    );
    for i in 0..12 {
        let k = if i % 3 == 0 { 1. } else { 0.6 };
        m.add(
            board(0.048 * k, 0.093 * k, 0.02, PETROL)
                .at(0., 0.36, 0.164)
                .rot(0., 0., i as f32 * PI / 6.),
        );
    }
    for (a, l) in [(1.05, 0.223), (-0.73, 0.31)] {
        m.add(
            rbox(0.062, l, 0.043, 0.017, PETROL)
                .at(0., l * 0.47, 0.184)
                .rot(0., 0., a),
        );
    }
    m.add(ell_n(0.073, 0.073, 0.043, 8, 4, CORAL).at(0., 0., 0.214));
    m.rot(-0.808, 0., 0.)
}

// Blumenranken am Fuß der Kuppeln und eine kurze goldene Lichterkette.
fn garland() -> Mesh {
    let mut m = Mesh::default();
    let point = |u: f32| {
        v(
            2.12 + 2.075 * u,
            3.187 - 0.52 * u * (1. - u),
            -0.759 + 0.57 * u * (1. - u),
        )
    };
    for i in 0..4 {
        let p = point((i as f32 + 0.5) / 4.);
        m.add(beam(
            point(i as f32 / 4.),
            point((i + 1) as f32 / 4.),
            0.028,
            0.028,
            SUN,
        ));
        m.add(ell_n(0.092, 0.104, 0.092, 6, 3, hex(0xffde74)).at(p.0, p.1 - 0.081, p.2 + 0.042));
    }
    for (i, c) in [IVORY, CORAL, hex(0xff699a), IVORY].into_iter().enumerate() {
        let x = 4.267 + i as f32 * 0.266;
        let y = 3.128 + 0.039 * (i % 2) as f32;
        m.add(ell_n(0.219, 0.148, 0.231, 6, 3, GREEN).at(x, y, -0.61));
        for a in [-0.74, 2.52] {
            m.add(
                leaf_k(0.296, 0.105, 0.34, 0.24, 2, GREEN, hex(0x9bd950))
                    .rot(0., 0., a)
                    .rot(-0.75, 0., 0.)
                    .at(x, y, -0.518),
            );
        }
        m.add(flower(0.167, c).rot(-0.79, 0., 0.).at(x, y + 0.12, -0.494));
    }
    m
}

fn tower() -> Mesh {
    let mut m = group![
        lathe(&[(0.24, 2.911), (0.246, 3.407)], 8, IVORY),
        lathe(&[(0.277, 2.92), (0.279, 3.022), (0.25, 3.051)], 8, GOLD),
        lathe(&[(0.24, 3.341), (0.295, 3.394), (0.295, 3.467)], 8, SUN),
        lathe(
            &[
                (0.295, 3.461),
                (0.268, 3.658),
                (0.192, 3.81),
                (0.094, 3.933),
                (0.046, 4.016)
            ],
            8,
            PETROL
        )
        .paint(|p, c| if p.1 > 3.64 { TEAL } else { c }),
        lathe(
            &[(0.103, 3.921), (0.058, 4.037), (0.024, 4.048), (0.024, 4.342)],
            9,
            GOLD
        ),
        ell_n(0.059, 0.059, 0.059, 7, 4, SUN).at(0., 4.34, 0.),
    ];
    for i in 0..8 {
        let a = (i as f32 + 0.5) * PI / 4.;
        let window = prism(
            &[
                (-0.056, 3.089),
                (0.056, 3.089),
                (0.056, 3.258),
                (0., 3.308),
                (-0.056, 3.258),
            ],
            0.025,
            PETROL,
        );
        m.add(window.at(0., 0., 0.225).rot(0., a, 0.));
    }
    // Zweifarbiger Wimpel, leicht nach vorn geneigt.
    m.add(
        group![
            board(0.216, 0.283, 0.033, CORAL).at(-0.112, 0., 0.),
            board(0.092, 0.283, 0.036, IVORY).at(-0.242, 0., 0.),
            prism(&[(-0.74, 0.018), (-0.279, -0.14), (-0.279, 0.14)], 0.033, CORAL)
        ]
        .rot(-0.65, 0.18, 0.04)
        .at(0., 4.152, 0.),
    );
    m.scale(1., 1., 1.26).at(5.4, 0., -0.428)
}

struct Shop {
    frame: Mesh,
    glass: Mesh,
}

fn build(level: usize) -> Shop {
    let (post, trim, edge, back, front, zf) = match level {
        1 => (OAK, HONEY, BARK, 2.87, 2.475, 0.588),
        2 => (WHITE, WHITE, GREEN, 3.002, 2.61, 0.793),
        _ => (IVORY, SUN, PETROL, 3.19, 2.773, 0.976),
    };
    let mut glass = Mesh::default();
    let zb = -0.782;
    // Hintere Stützen, seitliche Ausleger und Anschluss an die vorhandenen Laternen.
    let mut end = group![
        rbox(0.174, back, 0.17, 0.024, post).at(5.4, back / 2., -0.678),
        rbox(0.274, 0.255, 0.276, 0.029, edge).at(5.4, 0.128, -0.678),
        board(0.23, 0.098, 0.229, trim).at(5.4, 0.284, -0.678),
        board(0.235, 0.138, 0.217, edge).at(5.4, back - 0.106, -0.678),
        beam(
            v(5.4, back - 0.728, -0.678),
            v(5.4, back - 0.15, -0.138),
            0.095,
            0.102,
            post
        ),
        beam(v(5.4, back, zb), v(5.4, back - 0.184, 0.063), 0.116, 0.144, post),
        beam(v(5.4, back - 0.184, 0.063), v(5.58, front, zf), 0.106, 0.115, post),
        beam(v(5.58, front, zf), v(5.321, 2.56, 0.45), 0.121, 0.121, edge),
        board(0.534, 0.112, 0.122, edge).at(5.377, front, zf),
    ];
    end.add(basket().at(5.4, front - 0.84, 0.808));
    if level == 1 {
        end.add(beam(v(5.4, front, 0.57), v(5.4, front, 0.89), 0.098, 0.098, OAK));
    } else {
        end.add(group![
            board(0.154, 0.753, 1.135, edge).at(5.42, 0.377, -0.12),
            board(0.18, 0.081, 1.1, trim).at(5.42, 0.702, -0.12),
            board(0.071, 1.88, 0.061, post).at(5.42, 1.661, -0.112),
            board(0.081, 0.063, 1.12, post).at(5.42, 1.99, -0.116),
            rbox(0.52, 0.275, 0.81, 0.036, edge).at(5.4, 0.86, -0.145),
            board(0.558, 0.079, 0.862, trim).at(5.4, 0.96, -0.145),
            bouquet().at(5.4, 1.057, -0.357),
            bouquet().rot(0., 1.57, 0.).at(5.4, 1.046, 0.066)
        ]);
        glass.add(pane(
            v(5.42, 0.74, -0.678),
            v(5.42, back - 0.035, -0.678),
            v(5.42, 2.62, 0.45),
            v(5.42, 0.74, 0.45),
        ));
    }
    if level == 3 {
        end.add(tower());
        end.add(garland());
        end.add(laurel());
        end.add(board(0.078, 0.089, 0.208, GOLD).at(5.4, front, 0.893));
    }

    // Die höhere Silhouette liegt hinten. Vorn läuft der Giebel flach aus,
    // damit das Gesicht der Figur zwischen Traufe und First sichtbar bleibt.
    // Profil der rechten Dachhälfte als (x, Höhe über der hinteren Traufe).
    let mut ribs = match level {
        1 => vec![(0., 0.), (1.71, 0.), (3.42, 0.)],
        2 => vec![(0., 0.51), (1.68, 0.), (2.98, 0.), (3.84, 0.)],
        _ => (0..=8)
            .map(|i| {
                let a = i as f32 * PI / 16.;
                (2.12 * a.sin(), 1.019 * a.cos())
            })
            .collect(),
    };
    if level == 3 {
        ribs.extend([(3.12, 0.), (4.13, 0.)]);
    }
    ribs.push((5.14, 0.));
    let rear = |(x, h)| v(x, back + h, zb);
    let lip = |(x, h)| v(x, front + 0.27 * h, zf);
    for (i, pair) in ribs.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        glass.add(pane(rear(a), lip(a), lip(b), rear(b)));
        end.add(beam(rear(a), rear(b), 0.141, 0.145, edge));
        end.add(beam(
            rear(a) + v(0., 0.049, 0.038),
            rear(b) + v(0., 0.049, 0.038),
            0.067,
            0.115,
            trim,
        ));
        end.add(beam(lip(a), lip(b), 0.063, 0.059, edge));
        if level == 3 {
            end.add(beam(
                lip(a) + v(0., 0.031, 0.013),
                lip(b) + v(0., 0.031, 0.013),
                0.035,
                0.063,
                SUN,
            ));
        }
        // Im Bogen nur jede vierte Glasfuge mit einer Sprosse belegen.
        if level != 3 || i == 3 || i >= 7 {
            let r = if b.0 > 5. { 0.091 } else { 0.043 };
            end.add(beam(rear(b), lip(b), r, r, post));
        }
    }

    end.add(board(0.395, 0.141, 0.145, edge).at(5.315, back, zb));
    let mut frame = end.mirror();
    glass = glass.mirror();
    match level {
        1 => frame.add(sign().at(-2.565, 2.734, -0.61)),
        2 => {
            frame.add(lights());
            let gable = group![
                beam(v(0., 3.55, zb), v(0., 3.035, -0.382), 0.068, 0.077, GREEN),
                beam(v(0., 3.052, -0.405), v(1.68, back, zb), 0.061, 0.074, GREEN).mirror(),
                beam(v(0., 3.052, -0.405), v(0.82, 3.257, zb), 0.048, 0.059, WHITE).mirror(),
                lathe(
                    &[(0., 0.), (0.33, 0.), (0.34, 0.077), (0.314, 0.115), (0., 0.115)],
                    18,
                    GREEN
                )
                .rot(0.81, 0., 0.)
                .at(0., 3.212, -0.649),
            ];
            frame.add(gable);
            frame.add(flower(0.271, IVORY).rot(-0.84, 0., 0.).at(0., 3.342, -0.537));
        }
        _ => frame.add(clock().at(0., 3.90, -0.476)),
    }
    Shop { frame, glass }
}

pub fn models() -> Vec<Model> {
    let [farm, market, deli] = [1, 2, 3].map(build);
    vec![
        md("SHOP_1", 0.3, true, farm.frame),
        md("SHOP_1_GLASS", 0., false, farm.glass),
        md("SHOP_2", 0.3, true, market.frame),
        md("SHOP_2_GLASS", 0., false, market.glass),
        md("SHOP_3", 0.3, true, deli.frame),
        md("SHOP_3_GLASS", 0., false, deli.glass),
    ]
}
