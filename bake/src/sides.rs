//! Modelle für die Wiesen neben dem Hof und die Vogelscheuche.
use crate::geo::*;
use crate::{md, Model};

pub fn models() -> Vec<Model> {
    let green = hex(0x5fae4a); let red = hex(0xe8384f); let wood = hex(0xa8703f); let wool = hex(0xfffaf0); let violet = hex(0x7a4bb8);
    vec![
        md("SCARECROW", 0.2, true, join(vec![cyl(0.05, 0.05, 1.7, wood), rbox(1.2, 0.08, 0.08, 0.02, wood).at(0., 1.1, 0.), sph(0.2, hex(0xf0d9a0)).at(0., 1.6, 0.)])),
        md("STRAWB", 0.15, true, join(vec![ell(0.22, 0.14, 0.22, green).at(0., 0.14, 0.), sph(0.07, red).at(0.15, 0.1, 0.12)])),
        md("I_STRAW", 0.12, false, ell(0.15, 0.12, 0.15, red).at(0., 0.12, 0.)),
        md("SHEEP_BODY", 0.3, false, ell(0.32, 0.3, 0.42, wool).at(0., 0.62, 0.)),
        md("SHEEP_HEAD", 0.2, false, ell(0.13, 0.16, 0.17, hex(0x4a4048)).at(0., 0., 0.12)),
        md("SHEEP_LEG", 0.1, false, cyl(0.05, 0.05, 0.36, hex(0x4a4048)).at(0., -0.36, 0.)),
        md("I_WOOL", 0.12, false, ell(0.17, 0.13, 0.17, wool).at(0., 0.13, 0.)),
        md("SHED", 0.4, true, rbox(2.4, 1.6, 1.6, 0.05, wood).at(0., 0.8, 0.)),
        md("VINE", 0.25, false, join(vec![cyl(0.05, 0.05, 1.2, wood), ell(0.42, 0.3, 0.22, green).at(0., 1., 0.), ell(0.1, 0.18, 0.1, violet).at(0.1, 0.65, 0.18)])),
        md("I_GRAPE", 0.12, false, ell(0.16, 0.13, 0.16, violet).at(0., 0.13, 0.)),
        md("PRESS", 0.5, true, rbox(3.6, 2.4, 2.8, 0.08, wood).at(0., 1.2, 0.)),
        md("I_JUICE", 0.12, false, cyl(0.09, 0.06, 0.3, violet)),
        md("POND", 0.2, false, ell(1.9, 0.05, 1.9, hex(0x4bb3e0))),
        md("DUCK", 0.15, false, join(vec![ell(0.16, 0.13, 0.24, wool).at(0., 0.1, 0.), sph(0.1, wool).at(0., 0.3, 0.17)])),
        md("OAK", 0.5, true, join(vec![cyl(0.3, 0.2, 1.8, wood), sph(1.3, green).at(0., 2.6, 0.)])),
    ]
}
