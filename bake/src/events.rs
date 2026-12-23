//! Krähen, Hofrunde, Sterne und Bilder für Vorteile.
use crate::{geo::*, group, md, Model};
const SUN: Col = hex(0xffc531);
const CREAM: Col = hex(0xfff6e4);
const INK: Col = hex(0x2f3350);
const LEAF: Col = hex(0x4fa548);
const CORAL: Col = hex(0xf25f4c);
const TEAL: Col = hex(0x1c9c97);
const WOOD: Col = hex(0xb27941);

pub fn models() -> Vec<Model> {
    vec![
        md("CROW", 0.1, false, group![ell(0.15, 0.14, 0.24, INK).at(0., 0.2, 0.), sph(0.12, INK).at(0., 0.38, 0.17), cone(0.045, 0.17, 6, SUN).rot(1.57, 0., 0.).at(0., 0.37, 0.27)]),
        md("CROW_WING", 0., false, group![ell(0.22, 0.02, 0.13, INK).at(0.22, 0., 0.)]),
        md("ARCH", 0.2, true, group![rbox(0.12, 1.7, 0.12, 0.03, CREAM).at(-0.85, 0.85, 0.), rbox(0.12, 1.7, 0.12, 0.03, CREAM).at(0.85, 0.85, 0.), rbox(1.9, 0.16, 0.16, 0.04, CORAL).at(0., 1.72, 0.)]),
        md("K_STAR", 0., false, { let mut m = Mesh::default(); for i in 0..5 { m.add(prism(&[(0., 0.), (0.18, 0.25), (0., 0.6), (-0.18, 0.25)], 0.16, SUN).rot(0., 0., i as f32 * 1.2566)) } m }),
        md("K_SWIRL", 0., false, group![ring(0.4, 0.09, TEAL).rot(1.57, 0., 0.)]),
        md("K_CLOCK", 0., false, group![cyl(0.45, 0.45, 0.14, CREAM).rot(1.57, 0., 0.)]),
        md("K_SCARE", 0., false, group![rbox(0.1, 1.1, 0.1, 0.03, WOOD).at(0., 0.55, 0.), rbox(0.9, 0.1, 0.1, 0.03, WOOD).at(0., 0.7, 0.)]),
        md("K_FLAG", 0., false, group![rbox(0.07, 1.1, 0.07, 0.02, CREAM).at(0., 0.55, 0.), rbox(0.55, 0.36, 0.05, 0.02, CORAL).at(0.3, 0.88, 0.)]),
        md("K_CLOVER", 0., false, group![sph(0.2, LEAF).at(0.17, 0.17, 0.), sph(0.2, LEAF).at(-0.17, 0.17, 0.), sph(0.2, LEAF).at(0.17, -0.17, 0.), sph(0.2, LEAF).at(-0.17, -0.17, 0.)]),
    ]
}
