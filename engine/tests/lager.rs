//! Futterkisten und Lagerstufen.
use engine::{farm::*, game::*, world::*};
fn farm() -> Game { let mut g = Game::new(3); for i in 0..14 { g.unlock(i, true) } g.fun.goals.clear(); g.set_level(2, PARTS); g.set_level(4, 9); g.player.x = 8.5; g.player.z = 7.; g }
fn crate_at(g: &mut Game, x: i32, z: i32) { assert!(g.free_cell(x, z), "{x} {z}"); g.things.push((Thing { kind: CRATE_K, x, z }, 1.)); g.sync_stores() }
fn run(g: &mut Game, sec: f32) { for _ in 0..(60. * sec) as u32 { g.step(1. / 60.); g.cust.clear() } }
fn bring(g: &mut Game, it: u8, n: usize) { g.player.carry.clear(); for _ in 0..n { g.player.take(it, [0.; 3]) } }
fn go(g: &mut Game, x: f32, z: f32) { g.player.x = 8.5; g.player.z = 7.; run(g, 0.1); g.player.x = x; g.player.z = z }

#[test]
fn neben_jeder_futterpalette_ist_platz() {
    for s in [4usize, 6, 15] { let mut g = Game::new(3); for i in 0..UNLOCKS.len() { g.unlock(i, true) } let t = SITES[s].tin; let n = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (t.0 + a, t.1 + b))).filter(|c| g.free_cell(c.0, c.1)).count(); assert!(n >= 2, "Stall {s}: {n}") }
}
#[test]
fn futterkiste_versorgt_die_huehner() {
    let mut g = farm(); crate_at(&mut g, -5, -4); g.stores[0].have[2] = 30; run(&mut g, 20.); assert!(g.sites[4].out > 0); assert_eq!(g.stores[0].have[2] + g.sites[4].inp[0] + g.sites[4].out, 30, "{:?} {} {}", g.stores[0].have[2], g.sites[4].inp[0], g.sites[4].out); assert!(g.sites[4].inp[0] >= IN_CAP - 3);
    // andere Kisten geben von selbst nichts ab
    let mut g = farm(); crate_at(&mut g, -2, -4); g.stores[0].have[2] = 30; run(&mut g, 20.); assert_eq!((g.stores[0].have[2], g.sites[4].inp[0]), (30, 0));
}
#[test]
fn einlagern_im_stehen_und_futter_holen() {
    // Stehen bleiben lagert ein, auch wenn der Stand leer ist, und es bleibt drin
    let mut g = farm(); crate_at(&mut g, 0, 0); g.stock[2] = 0; g.sites[4].inp[0] = 20; go(&mut g, 0., 1.); bring(&mut g, 2, 8); run(&mut g, 3.); assert_eq!((g.stores[0].have[2], g.player.carry.len()), (8, 0));
    // ebenso bei hungrigen Tieren: kein Hin und Her
    let mut g = farm(); crate_at(&mut g, 0, 0); go(&mut g, 0., 1.); bring(&mut g, 2, 8); run(&mut g, 3.); assert_eq!((g.stores[0].have[2], g.player.carry.len()), (8, 0));
    // Im Vorbeigehen bleibt das Futter im Korb
    let mut g = farm(); crate_at(&mut g, 0, 0); g.stock[2] = g.stock_cap(); go(&mut g, 1.2, 3.); bring(&mut g, 2, 8); g.input = [0., -1.]; let mut near = false; for _ in 0..150 { g.step(1. / 60.); g.cust.clear(); near |= g.player.x.hypot(g.player.z) < 1.4 } assert!(near, "{} {}", g.player.x, g.player.z); assert!(g.player.carry.iter().filter(|c| c.item == 2).count() >= 8);
    // Wer ohne Futter kommt, bekommt es trotz vollem Stand für hungrige Tiere heraus, satt nicht
    for (inp, want) in [(0, cap(0)), (20, 0)] { let mut g = farm(); crate_at(&mut g, 0, 0); g.stores[0].have[2] = 20; g.stock[2] = g.stock_cap(); g.sites[4].inp[0] = inp; go(&mut g, 0., 1.); run(&mut g, 2.); assert_eq!((g.player.carry.len(), g.stores[0].have[2]), (want, 20 - want as u32)) }
}
#[test]
fn helfer_fuellt_die_futterkiste() {
    for (job, lv) in [(4u8, 4u8), (2, 4)] { let mut g = farm(); if job == 4 { g.sites[4].animals.clear(); g.set_level(4, 2) } crate_at(&mut g, -5, -4); g.hire(lv); g.helpers.last_mut().unwrap().job = job; g.stock[2] = 8; g.sites[4].inp[0] = 20; run(&mut g, 200.); assert!(g.stores[0].have[2] >= 10 && g.sites[4].inp[0] >= 14, "Aufgabe {job}: Kiste {} Palette {}", g.stores[0].have[2], g.sites[4].inp[0]); assert!(job != 4 || g.stock[6] > 10, "Eier {}", g.stock[6]) }
}
#[test]
fn lager_ausbauen() {
    let mut g = farm(); crate_at(&mut g, -2, 6); g.hire(4); g.helpers.last_mut().unwrap().job = 0; g.crate_lvl = 3; assert_eq!(g.crate_cap(), 75); g.stock[0] = g.stock_cap(); g.set_level(0, PARTS); g.stores[0].have[0] = 40; run(&mut g, 60.); assert!(g.stores[0].have[0] > 50, "{}", g.stores[0].have[0]);
    let s = g.save(); let h = Game::load(&s, 1).unwrap(); assert_eq!((h.save(), h.crate_lvl), (s.clone(), 3)); let mut a = s; a[2] = 6; a.pop(); assert_eq!(Game::load(&a, 1).unwrap().crate_lvl, 0);
    for l in 1..CRATE_LVL_MAX { assert!(crate_cost(l) > crate_cost(l - 1)) }
}
