//! Bäckerei, Konditorei, Obst, Bienen und Lieferwagen.
use crate::{geo::*, group, md, Model};
const WOOD: Col = hex(0xd69a58); const WOOD2: Col = hex(0xb27941); const WOOD3: Col = hex(0x8d5b32); const LEAF: Col = hex(0x4fa548); const LEAF2: Col = hex(0x2f8246); const LEAF3: Col = hex(0x8ccf57);
const CORAL: Col = hex(0xf25f4c); const TEAL: Col = hex(0x1c9c97); const TEAL2: Col = hex(0x157a78); const SUN: Col = hex(0xffc531); const CREAM: Col = hex(0xfff6e4); const STEEL: Col = hex(0x454d66); const RED: Col = hex(0xe8392f); const DARK: Col = hex(0x3b2f2a);

pub fn models() -> Vec<Model> {
    let _ = (WOOD2, LEAF3, TEAL2, STEEL);
    vec![
        md("BAKERY", 0.5, true, group![rbox(3.6, 2., 2.8, 0.06, CREAM).at(0., 1., 0.), rbox(3.9, 0.3, 3.1, 0.05, CORAL).at(0., 2.1, 0.)]),
        md("PATISSERIE", 0.5, true, group![rbox(3.6, 2., 2.8, 0.06, hex(0xffc9d6)).at(0., 1., 0.), rbox(3.9, 0.3, 3.1, 0.05, TEAL).at(0., 2.1, 0.)]),
        md("APPLE_TREE", 0.3, false, group![cyl(0.07, 0.05, 0.6, WOOD3), sph(0.42, LEAF).at(0., 0.95, 0.), sph(0.08, RED).at(0.2, 0.9, 0.35)]),
        md("HIVE", 0.2, true, group![rbox(0.7, 0.8, 0.6, 0.04, SUN).at(0., 0.5, 0.)]),
        md("BEE", 0., false, group![ell(0.07, 0.07, 0.11, SUN), sph(0.05, DARK).at(0., 0., 0.1)]),
        md("VAN", 0.4, true, group![rbox(3.4, 1.5, 1.6, 0.1, TEAL).at(0., 1.1, 0.)]),
        md("I_BREAD", 0.12, false, ell(0.27, 0.13, 0.16, WOOD).at(0., 0.12, 0.)),
        md("I_APPLE", 0.12, false, sph(0.14, RED).at(0., 0.14, 0.)),
        md("I_HONEY", 0.12, false, group![cyl(0.16, 0.16, 0.24, SUN)]),
        md("I_CAKE", 0.12, false, group![cyl(0.24, 0.24, 0.18, CREAM), sph(0.05, LEAF2).at(0., 0.2, 0.)]),
    ]
}
