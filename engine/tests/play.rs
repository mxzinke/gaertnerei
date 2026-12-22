use engine::{game::*, world::*};

/// Einfacher Bot: erntet, liefert, kassiert und kauft den günstigsten Ausbau. Steuert wie ein Mensch nur die Laufrichtung.
struct Bot { full: bool, buys: Vec<f32>, orders: u32 }
impl Bot {
    fn step(&mut self, g: &mut Game) {
        let (x, z) = (g.player.x, g.player.z); let room = cap(g.gear[0]);
        for k in 0..3 { let c = GEAR_COST[k].get(g.gear[k] as usize).copied().unwrap_or(0) as f64; if c > 0. && g.money > c * 2.5 { g.money -= c; g.gear[k] += 1; self.buys.push(g.played as f32 / 60.) } }
        if g.hired { let c = HELPER_COST.get(g.helpers.len()).copied().unwrap_or(0) as f64; if c > 0. && g.money > c * 1.6 { g.money -= c; g.hire(0); self.buys.push(g.played as f32 / 60.) } }
        if g.hired { for k in 0..g.helpers.len() { let c = TRAIN_COST.get(g.helpers[k].level as usize).copied().unwrap_or(0) as f64; if c > 0. && g.money > c * 4. { g.money -= c; g.helpers[k].level += 1; self.buys.push(g.played as f32 / 60.) } } }
        let next = (0..UNLOCKS.len()).filter(|&i| g.available(i)).min_by_key(|&i| UNLOCKS[i].price);
        if g.open[3] { let i = g.types().into_iter().min_by(|&a, &b| level_cost(a, g.level[a as usize]).total_cmp(&level_cost(b, g.level[b as usize]))).unwrap(); let c = level_cost(i, g.level[i as usize]); if g.money > c * 1.3 && next.map_or(true, |n| c < UNLOCKS[n].price as f64 * 0.12) { g.money -= c; g.level[i as usize] += 1; self.buys.push(g.played as f32 / 60.) } }
        self.orders = g.fame;
        if let Some(s) = (0..SITES.len()).find(|&s| g.sites[s].open && !g.helpers.iter().any(|h| h.job as usize == s)) { let n: Vec<u8> = g.helpers.iter().map(|h| h.job).collect(); if let Some(h) = g.helpers.iter_mut().find(|h| n.iter().filter(|&&j| j == h.job).count() > 1) { h.job = s as u8; h.full = !h.a.carry.is_empty(); h.to = Drop::None; h.fetch = 255 } }
        let mut target = None; let need: u32 = g.order.as_ref().filter(|o| o.phase == 1).map_or(0, |o| o.want.iter().map(|w| w.1 - w.2).sum()); let has = g.player.carry.iter().filter(|c| g.truck_need(c.item) > 0).count() as u32;
        if has > 0 && (has >= need || g.player.carry.len() >= room || self.full) { target = Some(DOCK) }
        if g.cash > 25. || (g.cash > 0. && g.money + g.cash >= next.map_or(1e9, |i| (UNLOCKS[i].price as f32 - g.paid[i]) as f64)) { target = Some((g.pallet_x(), 9.0)) }
        if let Some(i) = next { if g.money >= (UNLOCKS[i].price as f32 - g.paid[i]) as f64 { target = Some((UNLOCKS[i].x, UNLOCKS[i].z)) } }
        if g.player.carry.len() >= room { self.full = true } if g.player.carry.is_empty() { self.full = false }
        let mill = g.sites[MILL].open && g.sites[MILL].inp[0] < 12 && g.stock[2] >= 10;
        if target.is_none() && mill { if g.player.carry.iter().any(|c| c.item == 2) && (self.full || g.player.carry.len() > 9) { target = Some((SITES[MILL].tin.0 as f32, SITES[MILL].tin.1 as f32 + 1.)) } else if !self.full { target = g.ripe(2, x, z).map(|p| (g.sites[2].plants[p].x, g.sites[2].plants[p].z)) } }
        if target.is_none() && self.full { target = Some(match g.player.carry.iter().rev().find(|c| !g.stand_full(c.item)) { Some(c) => (g.slot(c.item), 9.0), None => (g.compost().0, 9.2) }) }
        if target.is_none() {
            let want: Vec<u8> = g.cust.iter().filter(|c| c.front && c.n > 0).map(|c| c.item).collect();
            let s = (0..SITES.len()).filter(|&i| g.sites[i].open && (SITES[i].kind == Kind::Bed || g.sites[i].out > 0)).min_by_key(|&i| g.stock[SITES[i].item as usize] as i32 - if want.contains(&SITES[i].item) { 30 } else { 0 } - if g.truck_need(SITES[i].item) > g.player.carry.iter().filter(|c| c.item == SITES[i].item).count() as u32 { 45 } else { 0 }).unwrap();
            target = if SITES[s].kind == Kind::Bed { g.ripe(s, x, z).map(|p| (g.sites[s].plants[p].x, g.sites[s].plants[p].z)) } else { Some((SITES[s].tray.0 as f32, SITES[s].tray.1 as f32 + 1.)) };
            if target.is_none() && !g.player.carry.is_empty() { self.full = true }
        }
        let Some((tx, tz)) = target else { g.input = [0.; 2]; return };
        // Umwege: weite Strecken über den Mittelweg, nie durch die Theke
        let (mut tx, mut tz) = (tx, tz);
        if (tz > 11.) != (z > 11.) && z > 7.5 { let e = if g.stand < 3 && (if z > 11. { x } else { tx }) < 0. { -6.58 } else { 6.9 }; if (x - e).abs() > 0.27 { tx = e; if z < 9. { tz = 8. } else { tz = z } } else { tx = e } }
        else if z > 9.3 && z < 11.1 && (tz - z).abs() > 1.5 { tx = x; tz = 8. }
        else if (tz - z).abs() > 2.5 { if tz > 11. { tz = 8. } if x.abs() > 1.3 { tz = z; tx = 0. } else { tx = x } }
        let (dx, dz) = (tx - x, tz - z); let l = dx.hypot(dz); g.input = if l < 0.25 { [0.; 2] } else { [dx / l, dz / l] };
    }
}

#[test]
fn bot_spielt_durch() {
    let mut g = Game::new(7); let mut b = Bot { full: false, buys: vec![0.], orders: 0 }; let mut done = g.open; let mut last = 0.;
    for f in 0..60 * 60 * 60 * 6 { b.step(&mut g); g.step(1. / 60.); g.events.clear(); let t = f as f64 / 3600.;
        for i in 0..UNLOCKS.len() { if g.open[i] && !done[i] { done[i] = true; println!("{t:6.1} min  Ausbau {i:2} ({}), +{:.1}, Helfer {}, Ausrüstung {:?}, Stufen {}, Lieferungen {}", UNLOCKS[i].price, t - last, g.helpers.len(), g.gear, g.level.iter().sum::<u32>(), b.orders); assert!(t - last < 25., "zu lange Pause vor {i}"); last = t } }
        if done.iter().all(|d| *d) { let gap = b.buys.windows(2).map(|w| w[1] - w[0]).fold(0., f32::max); println!("fertig nach {t:.0} min, {} Käufe, längste Pause ohne Kauf {gap:.1} min", b.buys.len()); assert!(gap < 8.); endlos(g, b); return } }
    panic!("nicht fertig: {:?} Geld {} Lager {:?} Ort {:?} Korb {:?} will {:?} Bestellung {:?} Kasse {}", done, g.money, g.stock, (g.player.x, g.player.z, g.input), g.player.carry.iter().map(|c| c.item).collect::<Vec<_>>(), g.cust.iter().filter(|c| c.front).map(|c| (c.item, c.n)).collect::<Vec<_>>(), g.order.as_ref().map(|o| (&o.want, o.phase, o.x)), g.cash);
}

/// Nach dem letzten Ausbau geht es weiter: Es gibt auch nach vielen Stunden noch alle paar Minuten etwas zu kaufen.
fn endlos(mut g: Game, mut b: Bot) {
    let hours = std::env::var("STUNDEN").ok().and_then(|x| x.parse().ok()).unwrap_or(4); let mut e = g.earned;
    for h in 1..=hours { let n = b.buys.len(); for _ in 0..60 * 60 * 60 { b.step(&mut g); g.step(1. / 60.); g.events.clear() }
        println!("Stunde +{h}: {} Käufe, Stufen {:?}, Ruf {}, verdient {:.3e}, Helfer {}, Lager {:?}", b.buys.len() - n, g.level, g.fame, g.earned - e, g.helpers.len(), g.stock); assert!(b.buys.len() - n > 6 && g.earned.is_finite() && g.earned > e); e = g.earned }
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
    let mut g = big(); g.sites[7].inp[0] = 10; for _ in 0..60 * 20 { g.step(1. / 60.) } assert_eq!(g.sites[7].out, 5); assert_eq!(g.sites[7].inp[0], 0);
    g.hire(4); g.helpers[0].job = 7; g.stock[8] = 0; let before = g.earned; for _ in 0..60 * 240 { g.step(1. / 60.); g.cash = 0. } let _ = before; assert!(g.sites[7].out > 0 || g.stock[8] > 0, "Mühlenhelfer bringt nichts");
}

#[test]
fn spielstand_bleibt_erhalten() {
    let mut g = big(); g.money = 1234.; g.gear = [2, 1, 3]; g.hire(0); g.helpers[0].level = 2; g.add_belt(vec![(2, 0), (2, 1), (2, 2)], true); g.things.push((Thing { kind: 1, x: 3, z: 8 }, 1.)); g.stock[4] = 9; g.paid[5] = 12.; g.level[9] = 31; g.fame = 7; g.sites[12].inp = [3, 4, 5]; g.order = Some(Order { want: vec![(1, 6, 2), (12, 3, 0)], x: PARK.0, phase: 1, t: 0. });
    let s = g.save(); let h = Game::load(&s, 9).expect("lädt"); assert_eq!(h.save(), s); assert_eq!((h.money, h.gear, h.helpers[0].level, h.belts.len(), h.stock[4]), (1234., [2, 1, 3], 2, 1, 9)); assert_eq!((h.level[9], h.fame, h.sites[12].inp, h.truck_need(1)), (31, 7, [3, 4, 5], 4));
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
    let mut g = big(); g.hire(0); g.stock = [0; ITEMS]; g.stock[2] = g.stock_cap(); g.sites[MILL].inp[0] = 20; g.sites[MILL].out = 12; g.helpers[0].job = MILL as u8; g.helpers[0].full = true; for _ in 0..4 { g.helpers[0].a.take(2, [0.; 3]) }
    for _ in 0..60 * 90 { g.step(1. / 60.); g.cust.clear() } assert!(g.stock[8] > 0, "{:?}", g.stock);
}

#[test]
fn lieferwagen_zahlt_und_faehrt() {
    let mut g = big(); g.cust.clear(); g.money = 0.; g.order = Some(Order { want: vec![(0, 3, 0), (9, 2, 0)], x: PARK.0, phase: 1, t: 0. }); let pay = g.reward(g.order.as_ref().unwrap()); assert_eq!(pay, (3. * 4. + 2. * 75.) * 3.);
    // Der Stand ist versorgt: Bestellte Ware bleibt an der Theke im Korb.
    g.stock = [5; ITEMS]; for t in [0, 0, 0, 9, 9, 1] { g.player.take(t, [0.; 3]) } g.player.x = 0.; g.player.z = 9.; for _ in 0..90 { g.step(1. / 60.); g.cust.clear() } assert_eq!(g.player.carry.len(), 5);
    g.player.x = DOCK.0; g.player.z = DOCK.1; for _ in 0..60 * 12 { g.step(1. / 60.); g.cust.clear() } assert_eq!((g.fame, g.money, g.player.carry.len()), (1, pay, 0)); assert!(g.order.as_ref().map_or(true, |o| o.phase != 1));
}

#[test]
fn konditorei_mit_helfern() {
    let mut g = big(); g.stock = [0; ITEMS]; for j in [2u8, 7, 4, 6, 12] { g.hire(4); g.helpers.last_mut().unwrap().job = j }
    for _ in 0..60 * 60 * 6 { g.step(1. / 60.); g.cust.clear() } assert!(g.stock[12] > 5, "{:?} {:?}", g.stock, g.sites[12].inp);
}

#[test]
fn alter_spielstand_laedt() {
    let mut g = Game::new(4); g.money = 77.; g.stock[1] = 5; let mut s = g.save(); s[2] = 1; let end = s.len() - (SITES.len() * 2 + ITEMS * 4 + 4 + 1); s.truncate(end); let h = Game::load(&s, 1).expect("Version 1"); assert_eq!((h.money, h.stock[1], h.fame), (77., 5, 0));
}
