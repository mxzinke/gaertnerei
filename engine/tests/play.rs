use engine::{game::*, world::*};

/// Einfacher Bot: erntet, liefert, kassiert und kauft den günstigsten Ausbau. Steuert wie ein Mensch nur die Laufrichtung.
struct Bot { full: bool }
impl Bot {
    fn step(&mut self, g: &mut Game) {
        let (x, z) = (g.player.x, g.player.z); let room = cap(g.gear[0]);
        for k in 0..3 { let c = GEAR_COST[k].get(g.gear[k] as usize).copied().unwrap_or(0) as f64; if c > 0. && g.money > c * 2.5 { g.money -= c; g.gear[k] += 1 } }
        if g.hired { let c = HELPER_COST.get(g.helpers.len()).copied().unwrap_or(0) as f64; if c > 0. && g.money > c * 1.6 { g.money -= c; g.hire(0) } }
        let next = (0..UNLOCKS.len()).filter(|&i| g.available(i)).min_by_key(|&i| UNLOCKS[i].price);
        let mut target = None;
        if g.cash > 25. || (g.cash > 0. && g.money + g.cash >= next.map_or(1e9, |i| (UNLOCKS[i].price as f32 - g.paid[i]) as f64)) { target = Some((g.pallet_x(), 9.0)) }
        if let Some(i) = next { if g.money >= (UNLOCKS[i].price as f32 - g.paid[i]) as f64 { target = Some((UNLOCKS[i].x, UNLOCKS[i].z)) } }
        if g.player.carry.len() >= room { self.full = true } if g.player.carry.is_empty() { self.full = false }
        let mill = g.sites[MILL].open && g.sites[MILL].inp < 12 && g.stock[2] >= 10;
        if target.is_none() && mill { if g.player.carry.iter().any(|c| c.item == 2) && (self.full || g.player.carry.len() > 9) { target = Some((MILL_IN.0 as f32, MILL_IN.1 as f32 + 1.)) } else if !self.full { target = g.ripe(2, x, z).map(|p| (g.sites[2].plants[p].x, g.sites[2].plants[p].z)) } }
        if target.is_none() && self.full { target = Some(match g.player.carry.iter().rev().find(|c| !g.stand_full(c.item)) { Some(c) => (g.slot(c.item), 9.0), None => (g.compost().0, 9.2) }) }
        if target.is_none() {
            let want: Vec<u8> = g.cust.iter().filter(|c| c.front && c.n > 0).map(|c| c.item).collect();
            let s = (0..SITES.len()).filter(|&i| g.sites[i].open && (SITES[i].kind == Kind::Bed || g.sites[i].out > 0)).min_by_key(|&i| g.stock[SITES[i].item as usize] as i32 - if want.contains(&SITES[i].item) { 30 } else { 0 }).unwrap();
            target = if SITES[s].kind == Kind::Bed { g.ripe(s, x, z).map(|p| (g.sites[s].plants[p].x, g.sites[s].plants[p].z)) } else { Some((SITES[s].tray.0 as f32, SITES[s].tray.1 as f32 + 1.)) };
            if target.is_none() && !g.player.carry.is_empty() { self.full = true }
        }
        let Some((tx, tz)) = target else { g.input = [0.; 2]; return };
        // Umwege: weite Strecken über den Mittelweg, nie durch die Theke
        let (mut tx, mut tz) = (tx, tz);
        if (tz > 11.) != (z > 11.) && z > 7.5 { let e = if tx < 0. { -6.2 } else { 6.2 }; if (x - e).abs() > 0.3 { tx = e; if z < 9. { tz = 8. } else { tz = z } } else { tx = e } }
        else if z > 9.3 && z < 11.1 && (tz - z).abs() > 1.5 { tx = x; tz = 8. }
        else if (tz - z).abs() > 2.5 { if tz > 11. { tz = 8. } if x.abs() > 1.3 { tz = z; tx = 0. } else { tx = x } }
        let (dx, dz) = (tx - x, tz - z); let l = dx.hypot(dz); g.input = if l < 0.25 { [0.; 2] } else { [dx / l, dz / l] };
    }
}

#[test]
fn bot_spielt_durch() {
    let mut g = Game::new(7); let mut b = Bot { full: false }; let mut done = g.open; let mut last = 0.;
    for f in 0..60 * 60 * 60 * 3 { b.step(&mut g); g.step(1. / 60.); g.events.clear(); let t = f as f64 / 3600.;
        for i in 0..UNLOCKS.len() { if g.open[i] && !done[i] { done[i] = true; println!("{t:6.1} min  Ausbau {i:2} ({}), Helfer {}, Ausrüstung {:?}", UNLOCKS[i].price, g.helpers.len(), g.gear); assert!(t - last < 45., "zu lange Pause vor {i}"); last = t } }
        if done.iter().all(|d| *d) { println!("fertig nach {t:.0} min"); return } }
    panic!("nicht fertig: {:?} Geld {} Lager {:?}", done, g.money, g.stock);
}

fn big() -> Game { let mut g = Game::new(3); for i in 0..UNLOCKS.len() { g.unlock(i, true) } g.player.x = 0.; g.player.z = -1.; g }

#[test]
fn band_liefert_an_die_theke_und_muendet_ein() {
    let mut g = big(); g.stock = [0; ITEMS]; g.cust.clear();
    g.add_belt((-3..=9).map(|z| (-2, z)).collect(), true); g.add_belt(vec![(-7, 2), (-6, 2), (-5, 2), (-4, 2), (-3, 2)], true);
    assert_eq!(g.belts[0].sink, Sink::Counter); assert!(matches!(g.belts[1].sink, Sink::Belt(0, _))); assert_eq!(g.belts[1].src, Some(2));
    for _ in 0..60 * 40 { g.step(1. / 60.); g.cust.clear() } assert!(g.stock[2] > 8, "Weizen {:?}", g.stock);
}

#[test]
fn muehle_mahlt() {
    let mut g = big(); g.sites[7].inp = 10; for _ in 0..60 * 20 { g.step(1. / 60.) } assert_eq!(g.sites[7].out, 5); assert_eq!(g.sites[7].inp, 0);
    g.hire(4); g.helpers[0].job = 7; g.stock[8] = 0; let before = g.earned; for _ in 0..60 * 240 { g.step(1. / 60.); g.cash = 0. } let _ = before; assert!(g.sites[7].out > 0 || g.stock[8] > 0, "Mühlenhelfer bringt nichts");
}

#[test]
fn spielstand_bleibt_erhalten() {
    let mut g = big(); g.money = 1234.; g.gear = [2, 1, 3]; g.hire(0); g.helpers[0].level = 2; g.add_belt(vec![(2, 0), (2, 1), (2, 2)], true); g.things.push((Thing { kind: 1, x: 3, z: 8 }, 1.)); g.stock[4] = 9; g.paid[5] = 12.;
    let s = g.save(); let h = Game::load(&s, 9).expect("lädt"); assert_eq!(h.save(), s); assert_eq!((h.money, h.gear, h.helpers[0].level, h.belts.len(), h.stock[4]), (1234., [2, 1, 3], 2, 1, 9));
    for n in 0..s.len() { let _ = Game::load(&s[..n], 1); } // abgeschnittene Daten dürfen nie abstürzen
}

#[test]
fn voller_stand_blockiert_nicht() {
    // Korb und Stand voll Tulpen, die einzige Kundin will Sonnenblumen: Der Kompost muss den Korb frei machen.
    let mut g = Game::new(5); g.unlock(1, true); g.stock = [0; ITEMS]; g.stock[0] = g.stock_cap(); for c in &mut g.cust { c.item = 1; c.n = 2; c.want = 2 }
    for _ in 0..cap(0) { g.player.take(0, [0.; 3]) } g.player.x = 0.; g.player.z = 9.;
    for _ in 0..120 { g.step(1. / 60.) } assert_eq!(g.player.carry.len(), cap(0)); assert_eq!(g.goal().map(|x| x.0), Some(5));
    g.player.x = g.compost().0; g.player.z = 9.2; for _ in 0..120 { g.step(1. / 60.) } assert!(g.player.carry.is_empty()); assert_eq!(g.stock[0], g.stock_cap());
    // Volle Ware bleibt danach stehen, andere lässt sich ernten.
    g.player.x = SITES[0].x; g.player.z = SITES[0].z; for _ in 0..60 { g.step(1. / 60.) } assert!(g.player.carry.is_empty());
    g.player.x = SITES[1].x; g.player.z = SITES[1].z; for _ in 0..120 { g.step(1. / 60.) } assert!(g.player.carry.iter().any(|c| c.item == 1));
}

#[test]
fn helfer_bleibt_nicht_auf_alter_ware_sitzen() {
    let mut g = big(); g.hire(0); g.cust.clear(); g.stock = [0; ITEMS]; g.stock[0] = g.stock_cap(); g.helpers[0].job = 1; g.helpers[0].full = true; for _ in 0..4 { g.helpers[0].a.take(0, [0.; 3]) }
    for _ in 0..60 * 60 { g.step(1. / 60.); g.cust.clear() } assert!(g.stock[1] > 0, "{:?}", g.stock);
    // Mühle voll, Mehlablage voll, Weizen im Arm
    let mut g = big(); g.hire(0); g.stock = [0; ITEMS]; g.stock[2] = g.stock_cap(); g.sites[MILL].inp = 20; g.sites[MILL].out = 12; g.helpers[0].job = MILL as u8; g.helpers[0].full = true; for _ in 0..4 { g.helpers[0].a.take(2, [0.; 3]) }
    for _ in 0..60 * 90 { g.step(1. / 60.); g.cust.clear() } assert!(g.stock[8] > 0, "{:?}", g.stock);
}
