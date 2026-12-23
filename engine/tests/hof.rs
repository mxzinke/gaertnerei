//! Ausbau der Standorte und Füttern.
use engine::{farm::*, game::*, world::*};
fn run(g: &mut Game, sec: u32) { for _ in 0..60 * sec { g.step(1. / 60.); g.cust.clear() } }
/// Hof bis zu Hühnern, die Spielfigur steht abseits.
fn farm(n: usize) -> Game { let mut g = Game::new(3); for i in 0..n { g.unlock(i, true) } g.fun.goals.clear(); g.player.x = 8.5; g.player.z = 7.; g }
fn stand_on(g: &mut Game, id: usize) { let p = g.plots().into_iter().find(|p| p.id == id).expect("Feld fehlt"); assert!(!g.solid(p.x, p.z), "Feld {id} ist versperrt"); g.player.x = p.x; g.player.z = p.z; g.money = p.price }

#[test]
fn ein_huhn_und_weizen() {
    let mut g = farm(9); assert_eq!(g.sites[4].animals.len(), 1); run(&mut g, 60); assert_eq!(g.sites[4].out, 0); // ohne Weizen kein Ei
    assert_eq!(g.goal().map(|q| q.0), Some(7)); let t = SITES[4].tin; g.player.x = t.0 as f32; g.player.z = t.1 as f32 + 0.9; for _ in 0..6 { g.player.take(2, [0.; 3]) } run(&mut g, 2); assert_eq!(g.sites[4].inp[0], 6); assert_ne!(g.goal().map(|q| q.0), Some(7)); g.player.x = 8.5; g.player.z = 7.;
    run(&mut g, 40); let one = g.sites[4].out; assert!((1..=3).contains(&one), "{one}"); run(&mut g, 100); assert_eq!((g.sites[4].out, g.sites[4].inp[0]), (6, 0));
    let mut h = farm(9); h.set_level(4, 9); h.sites[4].inp[0] = 20; run(&mut h, 40); assert!(h.sites[4].out >= one * 4, "zehn Hühner legen {}", h.sites[4].out);
}
#[test]
fn tiere_und_beete_kauft_man_auf_dem_hof() {
    for s in [4usize, 6, 13, 15] { let mut g = Game::new(3); for i in 0..UNLOCKS.len() { g.unlock(i, true) } g.fun.goals.clear(); for n in 1..herd(s).1 { assert_eq!(g.sites[s].animals.len(), n); stand_on(&mut g, UNLOCKS.len() + s); for _ in 0..60 * 3 { g.step(1. / 60.); if g.sites[s].animals.len() > n { break } } } assert_eq!(g.sites[s].animals.len(), herd(s).1); assert!(g.site_plot(s).is_none() && !g.in_menu(s)) }
    for s in (0..SITES.len()).filter(|&s| SITES[s].kind == Kind::Bed) { let mut g = Game::new(3); for i in 0..UNLOCKS.len() { g.unlock(i, true) } g.fun.goals.clear(); let (mut n, d) = (g.sites[s].plants.len(), &SITES[s]);
        for l in 0..PARTS { let (x, w) = g.bed_open(s); assert!(g.sites[s].plants.iter().all(|p| (p.x - x).abs() < w / 2.) && (x - w / 2. >= d.x - d.w / 2. - 0.01) && (x + w / 2. <= d.x + d.w / 2. + 0.01)); assert!((x.abs() - w / 2. - (d.x.abs() - d.w / 2.)).abs() < 0.01, "wächst vom Weg her"); stand_on(&mut g, UNLOCKS.len() + s); for _ in 0..60 * 3 { g.step(1. / 60.); if g.sites[s].lvl > l { break } } assert_eq!(g.sites[s].lvl, l + 1); assert!(g.sites[s].plants.len() > n); n = g.sites[s].plants.len() }
        assert!(g.site_plot(s).is_none() && g.in_menu(s)); g.money = 1e15; let r = g.rate(s); assert!(g.buy_level(s) && g.rate(s) > r && g.sites[s].plants.len() == n) }
}
#[test]
fn helfer_und_band_fuettern() {
    let mut g = farm(9); g.set_level(4, 5); g.set_level(2, PARTS); g.hire(3); g.helpers.last_mut().unwrap().job = 4; run(&mut g, 150); assert!(g.stock[6] > 10, "Eier {}", g.stock[6]);
    let mut g = farm(9); g.set_level(4, 5); g.set_level(2, PARTS); g.add_belt(vec![(-7, -3), (-6, -3)], true); assert_eq!((g.belts[0].src, g.belts[0].sink), (Some(2), Sink::Machine(4))); run(&mut g, 60); assert!(g.sites[4].out > 6 && g.sites[4].inp[0] >= 10, "{} {}", g.sites[4].out, g.sites[4].inp[0]);
}
#[test]
fn alter_hof_behaelt_alles() {
    // Stand vor dem Umbau: volle Beete, sechs Hühner, drei Kühe mit Futter, das Haferfeld gibt es dazu.
    let mut g = farm(14); g.fun.goals.clear(); g.level[2] = 12; g.things.push((Thing { kind: CRATE_K, x: -6, z: -4 }, 1.)); g.sync_stores(); let mut b = g.save(); b[2] = 5; b.truncate(b.len() - SITES.len() * 10 - 2); let h = Game::load(&b, 1).unwrap();
    assert_eq!((h.sites[4].animals.len(), h.sites[6].animals.len(), h.sites[4].inp[0], h.sites[6].inp[0]), (6, 3, IN_CAP, IN_CAP)); assert_eq!((h.sites[0].lvl, h.sites[9].open, h.sites[9].lvl, h.level[OAT_ as usize]), (PARTS, true, PARTS, 12)); assert_eq!(h.things.len(), 0); assert!(h.money >= 150.); let k = Game::load(&h.save(), 1).unwrap(); assert_eq!(k.save(), h.save()); assert_eq!(k.sites[4].animals.len(), 6);
}
#[test]
fn korb_waechst_weiter() { let mut last = 0.; for l in 0..BASKET_MAX { let c = gear_cost(0, l); assert!(c > last); last = c } assert_eq!((gear_cost(0, BASKET_MAX), gear_cost(1, 5), gear_cost(2, 5)), (0., 0., 0.)); }
