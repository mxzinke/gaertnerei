//! Feste Daten: Waren, Standorte, Bauplätze, Zonen.
use crate::mesh::*;

pub const ITEMS: usize = 18;
pub const TULIP_: u8 = 0; pub const WHEAT_: u8 = 2; pub const FLOUR_: u8 = 8; pub const OAT_: u8 = 17;
pub struct Item { pub price: u32, pub mesh: usize, pub h: f32 }
pub const ITEM: [Item; ITEMS] = [
    Item { price: 4, mesh: I_TULIP, h: 0.22 }, Item { price: 6, mesh: I_SUN, h: 0.15 }, Item { price: 5, mesh: I_WHEAT, h: 0.21 },
    Item { price: 9, mesh: I_TOMATO, h: 0.25 }, Item { price: 8, mesh: I_LAV, h: 0.22 }, Item { price: 18, mesh: I_PUMPKIN, h: 0.33 },
    Item { price: 11, mesh: I_EGG, h: 0.22 }, Item { price: 20, mesh: I_MILK, h: 0.3 }, Item { price: 24, mesh: I_FLOUR, h: 0.28 },
    Item { price: 75, mesh: I_BREAD, h: 0.24 }, Item { price: 40, mesh: I_APPLE, h: 0.25 }, Item { price: 60, mesh: I_HONEY, h: 0.3 }, Item { price: 210, mesh: I_CAKE, h: 0.28 },
    Item { price: 28, mesh: I_STRAW, h: 0.24 }, Item { price: 36, mesh: I_WOOL, h: 0.26 }, Item { price: 95, mesh: I_GRAPE, h: 0.26 }, Item { price: 420, mesh: I_JUICE, h: 0.34 }, Item { price: 7, mesh: I_OAT, h: 0.21 },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Bed, Pen, Machine }
pub struct Site { pub kind: Kind, pub item: u8, pub x: f32, pub z: f32, pub w: f32, pub d: f32, pub mesh: usize, pub sp: f32, pub rows: usize, pub grow: f32, pub tray: (i32, i32), pub recipe: &'static [(u8, u32)], pub tin: (i32, i32) }
const fn bed(item: u8, x: f32, z: f32, mesh: usize, sp: f32, rows: usize, grow: f32) -> Site { Site { kind: Kind::Bed, item, x, z, w: 5.2, d: 3.8, mesh, sp, rows, grow, tray: (99, 99), recipe: &[], tin: (99, 99) } }
const fn pen(item: u8, x: f32, z: f32, w: f32, d: f32, mesh: usize, grow: f32, tray: (i32, i32), recipe: &'static [(u8, u32)], tin: (i32, i32)) -> Site { Site { kind: Kind::Pen, item, x, z, w, d, mesh, sp: 0., rows: 0, grow, tray, recipe, tin } }
const fn machine(item: u8, x: f32, z: f32, w: f32, d: f32, mesh: usize, grow: f32, tray: (i32, i32), recipe: &'static [(u8, u32)], tin: (i32, i32)) -> Site { Site { kind: Kind::Machine, item, x, z, w, d, mesh, sp: 0., rows: 0, grow, tray, recipe, tin } }
pub const SITES: [Site; 18] = [
    bed(0, -5.6, 5., TULIP, 0.7, 6, 11.), bed(1, 5.6, 5., SUNFLOWER, 0.92, 3, 13.),
    bed(2, -5.6, -0.4, WHEAT, 0.56, 6, 18.), bed(3, 5.6, -0.4, TOMATO, 0.96, 3, 14.),
    pen(6, -5.9, -7.2, 6., 4.8, COOP, 2.6, (-4, -4), &[(WHEAT_, 1)], (-6, -4)),
    bed(4, 5.6, -6.4, LAVENDER, 0.62, 6, 16.),
    pen(7, -5.9, -15.7, 6., 6., BARN, 4.2, (-4, -12), &[(OAT_, 2)], (-6, -12)),
    machine(8, 6., -15., 3., 3., crate::mesh::MILL, 1.8, (7, -13), &[(2, 2)], (5, -13)),
    bed(5, 5.6, -23.2, PUMPKIN, 1.18, 3, 24.), bed(OAT_, -5.6, -23.2, OAT, 0.56, 6, 18.),
    machine(9, -6., -30.9, 3.6, 2.8, BAKERY, 3.4, (-5, -28), &[(8, 2)], (-7, -28)), bed(10, 5.6, -30., APPLE_TREE, 1.18, 2, 15.),
    machine(12, 6., -38.4, 3.6, 2.8, PATISSERIE, 5., (7, -35), &[(8, 2), (6, 2), (7, 1)], (5, -35)), pen(11, -5.9, -37.9, 6., 4.8, HIVE, 3.4, (-4, -34), &[], (99, 99)),
    // Ostwiese und Weinhang
    bed(13, 14., 5., STRAWB, 0.7, 6, 13.), pen(14, 14., -1.8, 6., 4.4, SHED, 3., (15, 1), &[(OAT_, 1)], (13, 1)),
    bed(15, -14., 5., VINE, 0.96, 3, 21.), machine(16, -14., -1.9, 3.6, 2.8, PRESS, 4.6, (-13, 1), &[(15, 3)], (-15, 1)),
];
/// So viel nimmt eine Maschine je Zutat an.
pub const IN_CAP: u32 = 20;
/// Zutat Nummer k einer Maschine für diese Ware.
pub fn slot_of(s: usize, item: u8) -> Option<usize> { SITES[s].recipe.iter().position(|r| r.0 == item) }
pub const MILL: usize = 7;

/// Was ein Bauplatz freischaltet.
#[derive(Clone, Copy, PartialEq)]
pub enum Gives { Site(usize), Helper, Cashier, Stand(u8), Zone(u8), Truck, Side(usize) }
pub struct Unlock { pub price: u32, pub x: f32, pub z: f32, pub w: f32, pub d: f32, pub gives: Gives, pub needs: &'static [usize] }
pub const UNLOCKS: [Unlock; 34] = [
    Unlock { price: 0, x: -5.6, z: 5., w: 5.2, d: 3.8, gives: Gives::Site(0), needs: &[] },
    Unlock { price: 40, x: 5.6, z: 5., w: 5.2, d: 3.8, gives: Gives::Site(1), needs: &[] },
    Unlock { price: 110, x: -8., z: 9.6, w: 2.2, d: 2.2, gives: Gives::Helper, needs: &[1] },
    Unlock { price: 200, x: -5.6, z: -0.4, w: 5.2, d: 3.8, gives: Gives::Site(2), needs: &[1] },
    Unlock { price: 320, x: 8., z: 8.9, w: 2.2, d: 2.2, gives: Gives::Cashier, needs: &[2] },
    Unlock { price: 840, x: -7.9, z: 12.2, w: 2.2, d: 2.2, gives: Gives::Stand(1), needs: &[3] },
    Unlock { price: 1100, x: 5.6, z: -0.4, w: 5.2, d: 3.8, gives: Gives::Site(3), needs: &[3] },
    Unlock { price: 1700, x: 0., z: -3.4, w: 3.6, d: 1.9, gives: Gives::Zone(1), needs: &[6] },
    Unlock { price: 2400, x: -5.9, z: -7.2, w: 6., d: 4.8, gives: Gives::Site(4), needs: &[7] },
    Unlock { price: 3100, x: 5.6, z: -6.4, w: 5.2, d: 3.8, gives: Gives::Site(5), needs: &[7] },
    Unlock { price: 6300, x: -7.9, z: 12.2, w: 2.2, d: 2.2, gives: Gives::Stand(2), needs: &[5, 7] },
    Unlock { price: 7700, x: 0., z: -10., w: 3.6, d: 1.9, gives: Gives::Zone(2), needs: &[8, 9] },
    Unlock { price: 100000, x: -5.9, z: -15.7, w: 6., d: 5.6, gives: Gives::Site(6), needs: &[16] },
    Unlock { price: 34000, x: 6., z: -14.8, w: 4.4, d: 4.4, gives: Gives::Site(7), needs: &[11] },
    Unlock { price: 68000, x: 0., z: -18.6, w: 3.6, d: 1.9, gives: Gives::Zone(3), needs: &[13] },
    Unlock { price: 360000, x: 5.6, z: -23.2, w: 5.2, d: 3.8, gives: Gives::Site(8), needs: &[14] },
    Unlock { price: 51000, x: -5.6, z: -23.2, w: 5.2, d: 3.8, gives: Gives::Site(9), needs: &[14] },
    Unlock { price: 450, x: 7.3, z: 12.4, w: 2.4, d: 2., gives: Gives::Truck, needs: &[3] },
    Unlock { price: 800000, x: 0., z: -25., w: 3.6, d: 1.9, gives: Gives::Zone(4), needs: &[15, 12] },
    Unlock { price: 2000000, x: -6., z: -30.4, w: 5., d: 4., gives: Gives::Site(10), needs: &[18] },
    Unlock { price: 5000000, x: 5.6, z: -30., w: 5.2, d: 3.8, gives: Gives::Site(11), needs: &[18] },
    Unlock { price: 68000, x: -7.9, z: 12.2, w: 2.2, d: 2.2, gives: Gives::Stand(3), needs: &[10, 11] },
    Unlock { price: 28000000, x: 0., z: -32.4, w: 3.6, d: 1.9, gives: Gives::Zone(5), needs: &[19, 20] },
    Unlock { price: 160000000, x: 6., z: -37.9, w: 5., d: 4., gives: Gives::Site(12), needs: &[22] },
    Unlock { price: 70000000, x: -5.9, z: -37.9, w: 6., d: 4.8, gives: Gives::Site(13), needs: &[22] },
    Unlock { price: 15000, x: 1.5, z: LANE, w: 2.8, d: 1.9, gives: Gives::Side(0), needs: &[11] },
    Unlock { price: 44000, x: 14., z: 5., w: 5.2, d: 3.8, gives: Gives::Site(14), needs: &[25] },
    Unlock { price: 120000, x: 14., z: -1.8, w: 6., d: 4.4, gives: Gives::Site(15), needs: &[26, 16] },
    Unlock { price: 240000000, x: -1.5, z: LANE, w: 2.8, d: 1.9, gives: Gives::Side(1), needs: &[22] },
    Unlock { price: 500000000, x: -14., z: 5., w: 5.2, d: 3.8, gives: Gives::Site(16), needs: &[28] },
    Unlock { price: 1200000000, x: -14., z: -1.9, w: 5., d: 4., gives: Gives::Site(17), needs: &[29] },
    // Hofladen, Markthalle, Feinkosthaus
    Unlock { price: 500000, x: -7.9, z: 12.2, w: 2.2, d: 2.2, gives: Gives::Stand(4), needs: &[21] },
    Unlock { price: 24000000, x: -7.9, z: 12.2, w: 2.2, d: 2.2, gives: Gives::Stand(5), needs: &[31, 18] },
    Unlock { price: 1800000000, x: -7.9, z: 12.2, w: 2.2, d: 2.2, gives: Gives::Stand(6), needs: &[32, 22] },
];
/// Nördliche Grenze des Hofs je Zone.
pub const NORTH: [f32; 6] = [-4.6, -11.4, -20., -26.4, -33.8, -41.6];
/// Querweg zu den Seitenwiesen und deren Ränder: x von innen nach aussen, z von hinten nach vorn.
pub const LANE: f32 = 2.3; pub const SIDE_X: (f32, f32) = (9.7, 21.7); pub const SIDE_Z: (f32, f32) = (-4.8, 8.2);
/// Vorzeichen je Seite: Osten, Westen.
pub const SIDE: [f32; 2] = [1., -1.];
/// Mitte von Teich und Eiche, Abstand für die Spielfigur.
pub const DECO: [(f32, f32, f32); 2] = [(19., 1.8, 1.9), (-19., 1.2, 0.75)];
pub const STAND_W: [f32; 7] = [5., 6.6, 8.4, 10., 10., 10., 10.];
pub const STAND_MESH: [usize; 7] = [STAND_S, STAND_M, STAND_L, STAND_XL, STAND_XL, STAND_XL, STAND_XL];
/// Ab Stufe 4 ist der Stand ein Laden: Gebäude und Glas.
pub const SHOP: u8 = 4; pub const SHOP_MESH: [(usize, usize); 3] = [(SHOP_1, SHOP_1_GLASS), (SHOP_2, SHOP_2_GLASS), (SHOP_3, SHOP_3_GLASS)];
/// Laden einrichten: endlose Stufen, jede bringt 5 % auf alles.
pub fn shop_cost(l: u32) -> f64 { let c = 100000. * 1.9f64.powi(l as i32); let r = 10f64.powf(c.log10().floor() - 1.); (c / r).round() * r }
pub const SHOP_MAX: u32 = 400;
pub const SPOTS: [&[f32]; 7] = [&[0.], &[-1.6, 1.6], &[-3., -1., 1., 3.], &[-4., -2., 0., 2., 4.], &[-4.25, -2.55, -0.85, 0.85, 2.55, 4.25], &[-4.35, -2.9, -1.45, 0., 1.45, 2.9, 4.35], &[-4.4, -3.15, -1.9, -0.63, 0.63, 1.9, 3.15, 4.4]];
pub const COUNTER_Z: f32 = 10.1;

pub const GEAR_COST: [[u32; 5]; 3] = [[30, 140, 600, 2600, 12000], [45, 220, 900, 4000, 18000], [40, 190, 800, 3500, 15000]];
/// Der Korb wächst nach der Tabelle weiter, die anderen beiden sind dann fertig.
pub const BASKET_MAX: u8 = 40;
pub fn gear_cost(k: usize, l: u8) -> f64 { GEAR_COST[k].get(l as usize).map_or(if k == 0 && l < BASKET_MAX { let c = 12000. * 3f64.powi(l as i32 - 4); let r = 10f64.powf(c.log10().floor() - 1.); (c / r).round() * r } else { 0. }, |c| *c as f64) }
/// Beete brauchen so viel länger als in SITES angegeben.
pub const SLOW: f32 = 1.5;
pub const TOOL_COST: [u32; 3] = [15, 150, 90]; // Fliessband je Feld, Lagerkiste, Regner
/// Vogelscheuche: so weit wirkt sie, so viele Krähen erschreckt sie, bevor sie schief hängt, so lange ruht sie dann.
pub const SCARE: u8 = 3; pub const SCARE_R: f32 = 4.5; pub const SCARE_N: u8 = 8; pub const SCARE_REST: f32 = 45.; pub const SCARE_MAX: usize = 10;
/// Lagerkiste: fasst so viel von jeder Ware, und Kunden kaufen je Kiste 10 % mehr.
pub const CRATE_K: u8 = 1; pub const CRATE_MAX: usize = 20; pub const CRATE_CAP: u32 = 30; pub const CRATE_STEP: u32 = 15; pub const CRATE_LVL_MAX: u32 = 20;
/// Kosten der nächsten Lagerstufe, sie gilt für alle Kisten.
pub fn crate_cost(l: u32) -> f64 { let c = 400. * 2.6f64.powi(l as i32); let r = 10f64.powf(c.log10().floor() - 1.); (c / r).round() * r }
/// Reichweite eines Regners.
pub const WET_R: f32 = 3.75;
pub const HELPER_COST: [u32; 18] = [90, 350, 1200, 3500, 9000, 22000, 50000, 120000, 280000, 600000, 1300000, 2000000, 5000000, 12000000, 40000000, 120000000, 300000000, 700000000];
pub const TRAIN_COST: [u32; 4] = [150, 900, 6000, 45000];

/* ---- Endlos: Sorten veredeln, Lieferwagen, Ruf ---- */
/// Preis je Stück ohne Ruf. Jede Stufe bringt 15 %, jede 25. Stufe verdoppelt.
pub fn price(item: u8, level: u32) -> f64 { let b = ITEM[item as usize].price as f64; (b * 1.15f64.powi(level as i32)).round().max(b + level as f64) * 2f64.powi((level / 25) as i32) }
/// Kosten der nächsten Stufe.
pub fn level_cost(item: u8, level: u32) -> f64 { let c = 120. * (ITEM[item as usize].price as f64).powf(1.1) * 1.197f64.powi(level as i32); let r = 10f64.powf((c.log10() - 1.5).floor().max(0.)); (c / r).round() * r }
pub const MAX_LEVEL: u32 = 3000;
/// Lieferwagen: Halteplatz auf der Strasse und Ladeplatz davor.
pub const PARK: (f32, f32) = (6.4, 16.95); pub const DOCK: (f32, f32) = (7.3, 12.4);
pub const TRUCK_PLOT: usize = 17;
/// Wer den Lieferwagen belädt: die Spielfigur, ein Fahrer oder niemand.
pub const T_SELF: u8 = 0; pub const T_DRIVER: u8 = 1; pub const T_OFF: u8 = 2; pub const DRIVER_COST: u32 = 4000;
