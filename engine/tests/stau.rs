//! Bänder und Kisten: Nichts darf sich so stauen, dass der Hof stehen bleibt.
use engine::{farm::*, game::*, world::*};
/// Hof bis zu Kühen und Mühle, die Spielfigur steht abseits.
fn farm() -> Game { let mut g = Game::new(3); for i in 0..14 { g.unlock(i, true) } for s in 0..8 { if SITES[s].kind == Kind::Bed { g.set_level(s, PARTS) } else if SITES[s].kind == Kind::Pen { g.set_level(s, herd(s).0 as u32 - 1); g.sites[s].inp[0] = 5000 } } g.player.x = 8.5; g.player.z = -1.; g }
fn down(x: i32, a: i32, b: i32) -> Vec<(i32, i32)> { (a..=b).map(|z| (x, z)).collect() }
fn crate_at(g: &mut Game, x: i32, z: i32) { assert!(g.free_cell(x, z), "{x} {z}"); g.things.push((Thing { kind: CRATE_K, x, z }, 1.)); g.sync_stores() }
fn run(g: &mut Game, sec: u32, mut f: impl FnMut(&mut Game)) { for _ in 0..60 * sec { g.step(1. / 60.); f(g) } }
/// Alle wollen Milch.
fn milk_only(g: &mut Game) { for c in &mut g.cust { if !c.gone && c.a.carry.is_empty() { c.item = 7 } } }
fn sold_milk(g: &mut Game, sec: u32, only: bool) -> u32 { let (mut n, mut last) = (0, g.stock[7]); run(g, sec, |g| { if only { milk_only(g) } n += last.saturating_sub(g.stock[7]); last = g.stock[7] }); n }

/// Milch, Weizen, Tulpen und Eier auf einem Band, Tulpen schon voll.
fn mixed(seed: u32) -> Game { let mut m = vec![(-3, -12)]; m.extend(down(-2, -12, 9)); let mut g = farm(); g.rng = engine::math::Rng(seed * 77 + 1); for b in [m, vec![(-3, -4)], vec![(-3, 1)], vec![(-3, 4)]] { g.add_belt(b, true) } g.stock[0] = g.stock_cap(); g }

#[test]
fn volle_sorten_halten_die_milch_nicht_auf() {
    let mut g = mixed(1); assert_eq!(g.belts[0].sink, Sink::Counter); assert!((1..4).all(|k| matches!(g.belts[k].sink, Sink::Belt(0, _)))); let n = sold_milk(&mut g, 300, true); assert!(n > 55, "Milch verkauft {n}");
}
#[test]
fn verkauf_steht_nie_lange_still() {
    // Niemand erntet Sonnenblumen, Tomaten und Lavendel. Trotzdem bleiben Plätze für Kunden, die etwas bekommen.
    for seed in 1..25 { let mut g = mixed(seed); let (mut last, mut idle, mut worst) = (0, 0, 0); run(&mut g, 300, |g| { let s: u32 = g.stock.iter().sum(); if s < last { idle = 0 } else { idle += 1; worst = worst.max(idle) } last = s }); assert!(worst < 60 * 40, "Lauf {seed}: {} s ohne Verkauf", worst / 60) }
}
#[test]
fn milch_kommt_auf_ein_volles_sammelband() {
    let mut l = vec![(2, -6)]; l.extend(down(1, -6, 9)); let mut m = vec![(-3, -12)]; m.extend(down(-2, -12, 6)); m.extend([(-1, 6), (0, 6)]);
    let mut g = farm(); for b in [l, vec![(2, 0)], vec![(2, 5)], m] { g.add_belt(b, true) } assert!(matches!(g.belts[3].sink, Sink::Belt(0, _))); let n = sold_milk(&mut g, 300, true); assert!(n > 55, "Milch verkauft {n}");
}
#[test]
fn kiste_am_band_puffert() {
    // Ohne Kundschaft füllt sich erst der Stand, dann die Kiste. Danach hält die Quelle an. Mit Kundschaft kommt der Vorrat zurück.
    let mut m = vec![(-3, -12)]; m.extend(down(-2, -12, 9)); let mut g = farm(); g.add_belt(m, true); crate_at(&mut g, -1, -6); run(&mut g, 420, |g| g.cust.clear());
    assert!(g.stock[7] >= g.stock_cap() && g.stock[7] <= g.stock_cap() + 2, "{}", g.stock[7]); assert_eq!(g.stores[0].have[7], CRATE_CAP); assert_eq!(g.sites[6].out, 12); let run_a = g.belts[0].items.len(); assert_eq!(run_a, 0);
    g.sites[6].open = false; g.sites[6].out = 0; g.belts[0].src = None; g.fill_queue(); let n = sold_milk(&mut g, 300, true); assert!(n >= g.stock_cap() + CRATE_CAP - 2, "verkauft {n}, Kiste {}", g.stores[0].have[7]);
}
#[test]
fn band_von_kiste_zu_kiste_und_theke() {
    let mut g = farm(); let mut a = vec![(-3, -12)]; a.extend(down(-2, -12, -6)); g.add_belt(a, true); crate_at(&mut g, -2, -5); g.add_belt(down(-2, -4, 9), true); assert_eq!(g.belts[0].sink, Sink::Crate(0)); assert_eq!((g.belts[1].src, g.belts[1].stops.len()), (None, 1));
    run(&mut g, 60, |g| g.cust.clear()); assert!(g.stock[7] >= 5, "{}", g.stock[7]);
}
#[test]
fn gemischte_zutaten_verstopfen_die_konditorei_nicht() {
    let mut g = Game::new(3); for i in 0..UNLOCKS.len() { g.unlock(i, true) } g.player.x = 8.5; g.player.z = -1.; g.cust.clear(); let t = SITES[12].tin;
    let p: Vec<(i32, i32)> = (-1..=t.0 - 1).map(|x| (x, t.1)).collect(); g.add_belt(p, true); assert_eq!(g.belts[0].sink, Sink::Machine(12)); g.sites[12].inp = [IN_CAP, 0, 0]; let put = |g: &mut Game, item: u8, t: f32| g.belts[0].items.push(BeltItem { t, item, air: 0., from: [0.; 3] });
    put(&mut g, 8, 3.); put(&mut g, 6, 2.); put(&mut g, 6, 1.); put(&mut g, 7, 0.); run(&mut g, 20, |g| g.cust.clear()); assert!(g.sites[12].out >= 1); assert!(g.belts[0].items.is_empty());
}
#[test]
fn stehendes_band_steht_auch_im_bild() {
    let mut g = farm(); let mut p = vec![(-3, -12)]; p.extend(down(-2, -12, -8)); g.add_belt(p, true); assert_eq!(g.belts[0].sink, Sink::Open); run(&mut g, 3, |_| ()); let a = g.belts[0].run; run(&mut g, 1, |_| ()); assert_ne!(a, g.belts[0].run);
    run(&mut g, 90, |_| ()); let a = g.belts[0].run; run(&mut g, 5, |_| ()); assert_eq!(a, g.belts[0].run); assert!(g.belts[0].items.len() > 5);
}
#[test]
fn helfer_und_spielfigur_nutzen_kisten() {
    // Voller Stand: Der Helfer lagert ein. Leerer Stand und leeres Beet: Er holt es zurück.
    let mut g = farm(); g.hire(4); g.helpers[0].job = 0; crate_at(&mut g, -2, 6); g.stock[0] = g.stock_cap(); run(&mut g, 60, |g| g.cust.clear()); assert!(g.stores[0].have[0] > 10, "{}", g.stores[0].have[0]);
    g.stock[0] = 0; run(&mut g, 25, |g| { g.cust.clear(); for p in &mut g.sites[0].plants { p.g = 0.1 } }); assert!(g.stock[0] >= 6, "{}", g.stock[0]);
    // Spielfigur: Überschuss rein, Fehlendes raus
    let mut g = farm(); crate_at(&mut g, 0, 6); g.player.x = 0.; g.player.z = 7.; g.stock[0] = g.stock_cap(); g.stock[7] = 0; g.stores[0].have[7] = 9; for _ in 0..5 { g.player.take(0, [0.; 3]) } run(&mut g, 3, |g| g.cust.clear());
    assert_eq!((g.stores[0].have[0], g.stores[0].have[7]), (5, 1)); assert!(g.player.carry.iter().all(|c| c.item == 7) && g.player.carry.len() == cap(0), "{}", g.player.carry.len());
}
#[test]
fn inhalt_bleibt_erhalten() {
    let mut g = farm(); crate_at(&mut g, 0, 6); crate_at(&mut g, 0, -6); g.stores[0].have[7] = 21; g.stores[1].have[2] = 300; let s = g.save(); let mut h = Game::load(&s, 1).unwrap(); assert_eq!(h.save(), s); assert_eq!((h.stores[0].have[7], h.stores[1].have[2]), (21, 300));
    for n in 0..s.len() { let _ = Game::load(&s[..n], 1); }
    let m = h.stock[7]; h.remove_at(0, 6); assert_eq!((h.stores.len(), h.stores[0].have[2], h.stock[7]), (1, 300, m + 21)); // Abreissen verliert nichts
}
#[test]
fn stand_wird_an_ort_und_stelle_zum_laden() {
    let mut g = farm(); g.unlock(21, true); let i = g.next_stand().unwrap(); assert!(UNLOCKS[i].gives == Gives::Stand(SHOP)); assert!(g.available(i) && !g.plot(i)); g.paid[i] = 1000.; g.money = UNLOCKS[i].price as f64 - 1001.; assert!(!g.buy_stand()); g.money += 1.; assert!(g.buy_stand()); assert_eq!((g.stand, g.money), (SHOP, 0.));
    assert!(!g.available(g.next_stand().unwrap()) && !g.buy_stand());
}
