//! Feste Daten: Waren, Standorte, Bauplätze, Zonen.
use crate::mesh::*;

pub const ITEMS: usize = 9;
pub const TULIP_: u8 = 0; pub const WHEAT_: u8 = 2; pub const FLOUR_: u8 = 8;
pub struct Item { pub price: u32, pub mesh: usize, pub h: f32 }
pub const ITEM: [Item; ITEMS] = [
    Item { price: 4, mesh: I_TULIP, h: 0.22 }, Item { price: 6, mesh: I_SUN, h: 0.15 }, Item { price: 5, mesh: I_WHEAT, h: 0.21 },
    Item { price: 9, mesh: I_TOMATO, h: 0.25 }, Item { price: 8, mesh: I_LAV, h: 0.22 }, Item { price: 18, mesh: I_PUMPKIN, h: 0.33 },
    Item { price: 11, mesh: I_EGG, h: 0.22 }, Item { price: 20, mesh: I_MILK, h: 0.3 }, Item { price: 24, mesh: I_FLOUR, h: 0.28 },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Bed, Pen, Mill }
pub struct Site { pub kind: Kind, pub item: u8, pub x: f32, pub z: f32, pub w: f32, pub d: f32, pub mesh: usize, pub sp: f32, pub rows: usize, pub grow: f32, pub tray: (i32, i32) }
const fn bed(item: u8, x: f32, z: f32, mesh: usize, sp: f32, rows: usize, grow: f32) -> Site { Site { kind: Kind::Bed, item, x, z, w: 5.2, d: 3.8, mesh, sp, rows, grow, tray: (99, 99) } }
pub const SITES: [Site; 10] = [
    bed(0, -5.6, 5., TULIP, 0.7, 6, 11.), bed(1, 5.6, 5., SUNFLOWER, 0.92, 3, 13.),
    bed(2, -5.6, -0.4, WHEAT, 0.56, 6, 18.), bed(3, 5.6, -0.4, TOMATO, 0.96, 3, 14.),
    Site { kind: Kind::Pen, item: 6, x: -5.9, z: -7.2, w: 6., d: 4.8, mesh: COOP, sp: 0., rows: 0, grow: 2.6, tray: (-4, -4) },
    bed(4, 5.6, -6.4, LAVENDER, 0.62, 6, 16.),
    Site { kind: Kind::Pen, item: 7, x: -5.9, z: -15.7, w: 6., d: 6., mesh: BARN, sp: 0., rows: 0, grow: 4.2, tray: (-4, -12) },
    Site { kind: Kind::Mill, item: 8, x: 6., z: -15., w: 3., d: 3., mesh: MILL, sp: 0., rows: 0, grow: 3., tray: (7, -13) },
    bed(5, 5.6, -23.2, PUMPKIN, 1.18, 3, 24.), bed(2, -5.6, -23.2, WHEAT, 0.56, 6, 18.),
];
pub const MILL_IN: (i32, i32) = (5, -13);
pub const MILL: usize = 7;

/// Was ein Bauplatz freischaltet.
#[derive(Clone, Copy, PartialEq)]
pub enum Gives { Site(usize), Helper, Cashier, Stand(u8), Zone(u8) }
pub struct Unlock { pub price: u32, pub x: f32, pub z: f32, pub w: f32, pub d: f32, pub gives: Gives, pub needs: &'static [usize] }
pub const UNLOCKS: [Unlock; 17] = [
    Unlock { price: 0, x: -5.6, z: 5., w: 5.2, d: 3.8, gives: Gives::Site(0), needs: &[] },
    Unlock { price: 40, x: 5.6, z: 5., w: 5.2, d: 3.8, gives: Gives::Site(1), needs: &[] },
    Unlock { price: 90, x: -8., z: 9.6, w: 2.2, d: 2.2, gives: Gives::Helper, needs: &[1] },
    Unlock { price: 140, x: -5.6, z: -0.4, w: 5.2, d: 3.8, gives: Gives::Site(2), needs: &[1] },
    Unlock { price: 220, x: 8., z: 8.9, w: 2.2, d: 2.2, gives: Gives::Cashier, needs: &[2] },
    Unlock { price: 300, x: -7.9, z: 12.2, w: 2.2, d: 2.2, gives: Gives::Stand(1), needs: &[3] },
    Unlock { price: 380, x: 5.6, z: -0.4, w: 5.2, d: 3.8, gives: Gives::Site(3), needs: &[3] },
    Unlock { price: 500, x: 0., z: -3.4, w: 3.6, d: 1.9, gives: Gives::Zone(1), needs: &[6] },
    Unlock { price: 650, x: -5.9, z: -7.2, w: 6., d: 4.8, gives: Gives::Site(4), needs: &[7] },
    Unlock { price: 800, x: 5.6, z: -6.4, w: 5.2, d: 3.8, gives: Gives::Site(5), needs: &[7] },
    Unlock { price: 1500, x: -7.9, z: 12.2, w: 2.2, d: 2.2, gives: Gives::Stand(2), needs: &[5, 7] },
    Unlock { price: 1800, x: 0., z: -10., w: 3.6, d: 1.9, gives: Gives::Zone(2), needs: &[8, 9] },
    Unlock { price: 2800, x: -5.9, z: -15.7, w: 6., d: 5.6, gives: Gives::Site(6), needs: &[11] },
    Unlock { price: 4000, x: 6., z: -14.8, w: 4.4, d: 4.4, gives: Gives::Site(7), needs: &[11] },
    Unlock { price: 7500, x: 0., z: -18.6, w: 3.6, d: 1.9, gives: Gives::Zone(3), needs: &[12, 13] },
    Unlock { price: 9000, x: 5.6, z: -23.2, w: 5.2, d: 3.8, gives: Gives::Site(8), needs: &[14] },
    Unlock { price: 6000, x: -5.6, z: -23.2, w: 5.2, d: 3.8, gives: Gives::Site(9), needs: &[14] },
];
/// Nördliche Grenze des Hofs je Zone.
pub const NORTH: [f32; 4] = [-4.6, -11.4, -20., -26.4];
pub const STAND_W: [f32; 3] = [5., 6.6, 8.4];
pub const STAND_MESH: [usize; 3] = [STAND_S, STAND_M, STAND_L];
pub const SPOTS: [&[f32]; 3] = [&[0.], &[-1.6, 1.6], &[-3., -1., 1., 3.]];
pub const COUNTER_Z: f32 = 10.1;

pub const GEAR_COST: [[u32; 5]; 3] = [[30, 120, 400, 1400, 5000], [45, 180, 600, 2200, 8000], [40, 160, 550, 1900, 6500]];
pub const TOOL_COST: [u32; 3] = [15, 150, 90]; // Fliessband je Feld, Lagerkiste, Regner
pub const HELPER_COST: [u32; 8] = [90, 250, 600, 1300, 2600, 5000, 9000, 15000];
pub const TRAIN_COST: [u32; 4] = [120, 450, 1600, 6000];
