//! Der Hofladen: drei Ausbaustufen, die über dem grossen Verkaufsstand stehen. Glas liegt in eigenen Modellen.
use crate::geo::*;
use crate::{md, Model};

fn frame(h: f32, c: Col) -> Mesh { let mut l = vec![]; for x in [-5.4, 5.4] { for z in [9.5, 11.1] { l.push(cyl(0.09, 0.09, h, c).at(x, 0., z - 10.1)) } } l.push(rbox(11., 0.5, 0.12, 0.04, c).at(0., h, 1.)); join(l) }
fn glass(h: f32) -> Mesh { rbox(11., 0.04, 1.8, 0.01, hex(0xcfeef0)).at(0., h, 0.2) }

pub fn models() -> Vec<Model> {
    vec![
        md("SHOP_1", 0.3, true, frame(2.6, hex(0xb57a45))), md("SHOP_1_GLASS", 0., false, glass(2.6)),
        md("SHOP_2", 0.3, true, frame(2.9, hex(0x2f8f55))), md("SHOP_2_GLASS", 0., false, glass(2.9)),
        md("SHOP_3", 0.3, true, frame(3.2, hex(0xc8503f))), md("SHOP_3_GLASS", 0., false, glass(3.2)),
    ]
}
