use engine::{farm::*, fun::*, game::*, world::*};

/// Testspieler: sucht sich Wege wie ein Mensch und steuert nur die Laufrichtung. `aktiv` nimmt alle Herausforderungen an, sonst steht er nur herum und kauft.
struct Bot { since: f32, full: bool, buys: Vec<f32>, path: Vec<(f32, f32)>, think: u32, aktiv: bool, done: [u32; 2], crows: [u32; 2], hens: u32, goals: u32, slow: f32, wait: u32 }
impl Bot {
    fn new(aktiv: bool) -> Bot { Bot { since: 0., full: false, buys: vec![0.], path: vec![], think: 0, aktiv, done: [0; 2], crows: [0; 2], hens: 0, goals: 0, slow: 1., wait: 12 } }
    fn buy(&mut self, g: &mut Game) {
        let now = g.played as f32 / 60.; let mut n = 0;
        for k in 0..3 { let c = gear_cost(k, g.gear[k]); if c > 0. && g.money > c * if g.gear[k] < 5 { 2. } else { 20. } { g.money -= c; g.gear[k] += 1; n += 1 } }
        if g.hired { let c = HELPER_COST.get(g.helpers.len()).copied().unwrap_or(0) as f64; if c > 0. && g.money > c * 1.6 { g.money -= c; g.hire(0); n += 1 } }
        if g.hired { for k in 0..g.helpers.len() { let c = TRAIN_COST.get(g.helpers[k].level as usize).copied().unwrap_or(0) as f64; if c > 0. && g.money > c * 4. { g.money -= c; g.helpers[k].level += 1; n += 1 } } }
        let next = (0..UNLOCKS.len()).filter(|&i| g.available(i)).map(|i| UNLOCKS[i].price).min();
        if g.open[3] { let i = g.types().into_iter().min_by(|&a, &b| level_cost(a, g.level[a as usize]).total_cmp(&level_cost(b, g.level[b as usize]))).unwrap(); let c = level_cost(i, g.level[i as usize]); if g.money > c * 1.3 && next.map_or(true, |n| c < n as f64 * 0.12) { g.money -= c; g.level[i as usize] += 1; n += 1 } }
        // Vogelscheuche an ein Beet, das noch keine in der Nähe hat
        if self.aktiv && g.scare_open() && g.scares() < SCARE_MAX && g.money > g.tool_cost(SCARE) as f64 * 3. { if let Some(c) = scare_spot(g) { g.money -= g.tool_cost(SCARE) as f64; g.things.push((Thing { kind: SCARE, x: c.0, z: c.1 }, 1.)); n += 1 } }
        // Neuer Standort ohne Helfer: Wer doppelt eingeteilt ist oder am wenigsten Wertvolles erntet, wechselt
        if let Some(s) = (0..SITES.len()).filter(|&s| g.sites[s].open && !g.helpers.iter().any(|h| h.job as usize == s)).max_by_key(|&s| ITEM[SITES[s].item as usize].price) { let jobs: Vec<u8> = g.helpers.iter().map(|h| h.job).collect(); if let Some(h) = g.helpers.iter_mut().find(|h| jobs.iter().filter(|j| **j == h.job).count() > 1) { h.job = s as u8; h.fetch = 255 } }
        // Dünger und schnellere Maschinen
        if let Some(s) = (0..SITES.len()).filter(|&s| g.in_menu(s)).min_by(|&a, &b| g.next_cost(a).total_cmp(&g.next_cost(b))) { if g.money > g.next_cost(s) * 5. && g.buy_level(s) { n += 1 } }
        // Lagerkisten und Laden
        if g.open[5] && !g.tool_max(CRATE_K) && g.money > g.tool_cost(CRATE_K) as f64 * 6. { let c = (0..40).map(|i| (3 + i % 6, 8 - i / 6 * 3)).find(|c| g.free_cell(c.0, c.1) && !g.on_belt(c.0, c.1)); if let Some(c) = c { g.money -= g.tool_cost(CRATE_K) as f64; g.things.push((Thing { kind: CRATE_K, x: c.0, z: c.1 }, 1.)); n += 1 } }
        if g.stand + 1 >= SHOP && g.buy_stand() { n += 1 }
        if g.stand >= SHOP && g.money > shop_cost(g.shop) * 2. { g.money -= shop_cost(g.shop); g.shop += 1; n += 1 }
        for _ in 0..n { self.buys.push(now) } while g.fun.picks > 0 { let k = g.rng.n(3); g.choose(k); }
        if let Some(s) = (0..SITES.len()).find(|&s| g.sites[s].open && !g.helpers.iter().any(|h| h.job as usize == s)) { let n: Vec<u8> = g.helpers.iter().map(|h| h.job).collect(); if let Some(h) = g.helpers.iter_mut().find(|h| n.iter().filter(|&&j| j == h.job).count() > 1) { h.job = s as u8; h.full = !h.a.carry.is_empty(); h.to = Drop::None; h.fetch = 255 } }
        for m in g.fun.news.drain(..) { match m[0] as u8 { N_ORDER => self.done[0] += 1, N_EXPRESS => self.done[1] += 1, N_CROWS_DONE => self.crows[1] += 1, N_CROWS_GONE => self.crows[0] += 1, N_HEN_DONE => self.hens += 1, N_GOAL => self.goals += 1, _ => {} } }
    }
    /// Ziel und Abstand, der genügt.
    fn aim(&mut self, g: &mut Game) -> Option<(f32, f32, f32)> {
        let (x, z) = (g.player.x, g.player.z); let near = |a: f32, b: f32| (a - x).hypot(b - z); let stand = g.stand_w() / 2.;
        if self.aktiv {
            if let Some(c) = g.fun.crows.iter().filter(|c| c.phase == 1).min_by(|a, b| near(a.x, a.z).total_cmp(&near(b.x, b.z))) { return Some((c.x, c.z, 0.3)) }
            if let Some(s) = g.straw.iter().filter(|s| s.left == 0).min_by(|a, b| near(a.x, a.z).total_cmp(&near(b.x, b.z))) { return Some((s.x, s.z, 0.5)) }
            if let Some(h) = &g.fun.hen { return Some((h.a.x, h.a.z, 0.2)) }
        }
        if g.cashier.is_none() && g.cash > 14. { return Some((g.pallet_x(), 9.0, 0.4)) }
        if let Some(p) = g.plots().into_iter().min_by(|a, b| a.price.total_cmp(&b.price)) { if g.money >= p.price - p.paid { return Some((p.x, p.z, 0.25)) } }
        if !self.aktiv { return None }
        if !g.fun.offers.is_empty() { let k = (0..g.fun.offers.len()).max_by(|&a, &b| (g.fun.offers[a].pay / g.fun.offers[a].time as f64).total_cmp(&(g.fun.offers[b].pay / g.fun.offers[b].time as f64))).unwrap(); g.accept(k); self.since = g.t; }
        if g.order.as_ref().is_some_and(|o| o.phase == 1 && !o.want.is_empty() && g.t > self.since + o.time + 90.) { g.give_up(); }
        let have = |g: &Game, i: u8| g.player.carry.iter().filter(|c| c.item == i).count() as u32; let open: Vec<(u8, u32)> = g.order.as_ref().filter(|o| o.phase == 1).map_or(vec![], |o| o.want.iter().map(|w| (w.0, w.1 - w.2)).filter(|w| w.1 > 0).collect());
        if g.load_n() >= g.room() { self.full = true } if g.player.carry.is_empty() { self.full = false }
        if !open.is_empty() {
            let mine: u32 = open.iter().map(|w| have(g, w.0).min(w.1)).sum(); if mine > 0 && open.iter().all(|w| have(g, w.0) >= w.1) { return Some((DOCK.0, 12.6, 1.)) }
            let mut l: Vec<(f32, f32, f32)> = vec![]; for w in &open { if have(g, w.0) >= w.1 { continue } for s in 0..SITES.len() { if g.sites[s].open && SITES[s].item == w.0 { if SITES[s].kind == Kind::Bed { if let Some(p) = g.ripe(s, x, z) { let p = &g.sites[s].plants[p]; l.push((p.x, p.z, 0.4)) } } else { l.push((SITES[s].tray.0 as f32, SITES[s].tray.1 as f32 + 1., 0.5)) } } } }
            if let Some(q) = l.into_iter().min_by(|a, b| near(a.0, a.1).total_cmp(&near(b.0, b.1))) { return Some(q) }
        }
        if let Some(p) = g.sites.iter().flat_map(|s| s.plants.iter()).filter(|p| p.gold).min_by(|a, b| near(a.x, a.z).total_cmp(&near(b.x, b.z))) { return Some((p.x, p.z, 0.4)) }
        // Hungrige Tiere füttern, dafür notfalls Futter ernten
        let hungry = (0..SITES.len()).filter(|&s| g.sites[s].open && SITES[s].kind == Kind::Pen && !g.fed(s) && g.sites[s].out < 6 && !open.iter().any(|w| w.0 == SITES[s].recipe[0].0)).min_by(|&a, &b| near(SITES[a].x, SITES[a].z).total_cmp(&near(SITES[b].x, SITES[b].z)));
        if let Some(s) = hungry { let it = SITES[s].recipe[0].0; let n = g.player.carry.iter().filter(|c| c.item == it && !c.gold).count(); let src = (0..SITES.len()).find(|&b| SITES[b].item == it && g.sites[b].open).and_then(|b| g.ripe(b, x, z).map(|p| (g.sites[b].plants[p].x, g.sites[b].plants[p].z)));
            if n > 5 || n > 0 && (self.full || src.is_none()) { return Some((SITES[s].tin.0 as f32, SITES[s].tin.1 as f32 + 0.9, 0.3)) } if let (Some(p), false) = (src, self.full) { return Some((p.0, p.1, 0.4)) } }
        if self.full { return Some((x.clamp(-stand, stand), 9.0, 0.5)) }
        let s = (0..SITES.len()).filter(|&i| g.sites[i].open && (SITES[i].kind == Kind::Bed && g.ripe(i, x, z).is_some() || g.sites[i].out > 1)).min_by_key(|&i| g.stock[SITES[i].item as usize] as i32 * 2 + near(SITES[i].x, SITES[i].z) as i32); let Some(s) = s else { self.full = !g.player.carry.is_empty(); return None };
        if SITES[s].kind == Kind::Bed { g.ripe(s, x, z).map(|p| (g.sites[s].plants[p].x, g.sites[s].plants[p].z, 0.4)) } else { Some((SITES[s].tray.0 as f32, SITES[s].tray.1 as f32 + 1., 0.5)) }
    }
    fn step(&mut self, g: &mut Game) {
        if self.think == 0 { self.think = self.wait; self.buy(g); let t = self.aim(g); self.path = t.map_or(vec![], |t| if (t.0 - g.player.x).hypot(t.1 - g.player.z) < t.2 { vec![] } else { way(g, t) }) } self.think -= 1;
        while self.path.len() > 1 && (self.path[0].0 - g.player.x).hypot(self.path[0].1 - g.player.z) < 0.3 { self.path.remove(0); }
        g.input = self.path.first().map_or([0.; 2], |p| { let w = if self.slow < 1. { (g.t * 2.3).sin() * 0.35 } else { 0. }; let (dx, dz) = (p.0 - g.player.x, p.1 - g.player.z); let l = dx.hypot(dz); if l < 0.08 { [0.; 2] } else { let k = (l * 6.).min(1.) * self.slow; let (s, c) = w.sin_cos(); [(dx * c - dz * s) / l * k, (dx * s + dz * c) / l * k] } });
    }
}
fn scare_spot(g: &Game) -> Option<(i32, i32)> { (0..SITES.len()).filter(|&i| g.sites[i].open && SITES[i].kind == Kind::Bed && !g.things.iter().any(|t| t.0.kind == SCARE && (t.0.x as f32 - SITES[i].x).hypot(t.0.z as f32 - SITES[i].z) < 4.)).find_map(|i| { let d = &SITES[i]; let s = if d.x > 9.6 || d.x < 0. && d.x > -9.6 { 1. } else { -1. }; let c = ((d.x + s * 3.6).round() as i32, d.z.round() as i32); g.free_cell(c.0, c.1).then_some(c) }) }
/// Kürzester Weg auf einem Gitter von halben Metern.
fn way(g: &Game, t: (f32, f32, f32)) -> Vec<(f32, f32)> {
    const W: usize = 87; const H: usize = 111; let pos = |i: usize| ((i % W) as f32 / 2. - 21.5, (i / W) as f32 / 2. - 41.5); let cell = |x: f32, z: f32| (((x + 21.5) * 2.).round().clamp(0., W as f32 - 1.) as usize) + (((z + 41.5) * 2.).round().clamp(0., H as f32 - 1.) as usize) * W;
    let (a, b) = (cell(t.0, t.1), cell(g.player.x, g.player.z)); let mut dist = vec![u32::MAX; W * H]; let mut from = vec![usize::MAX; W * H]; let mut q = std::collections::VecDeque::from([a]); dist[a] = 0;
    while let Some(i) = q.pop_front() { if i == b { break } let (cx, cz) = ((i % W) as i32, (i / W) as i32); for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (nx, nz) = (cx + dx, cz + dz); if nx < 0 || nz < 0 || nx >= W as i32 || nz >= H as i32 { continue } let j = nz as usize * W + nx as usize; if dist[j] != u32::MAX { continue } let p = pos(j); if j != b && g.solid(p.0, p.1) { continue } if dx != 0 && dz != 0 { let (p, r) = (pos(cz as usize * W + nx as usize), pos(nz as usize * W + cx as usize)); if g.solid(p.0, p.1) || g.solid(r.0, r.1) { continue } } dist[j] = dist[i] + 1; from[j] = i; q.push_back(j) } }
    let mut l = vec![]; let mut i = b; while i != a && from[i] != usize::MAX { i = from[i]; l.push(pos(i)) } if l.is_empty() || (t.0 - g.player.x).hypot(t.1 - g.player.z) < 1. { l = vec![(t.0, t.1)] } else { *l.last_mut().unwrap() = (t.0, t.1) } l
}

#[test]
fn bot_spielt_durch() {
    let mut g = Game::new(7); let mut b = Bot::new(true); let mut done = g.open; let mut last = 0.; let mut e = 0.; let mut seen = 0;
    for f in 0..60 * 60 * 60 * 7 { b.step(&mut g); g.step(1. / 60.); g.events.clear(); let t = f as f64 / 3600.;
        for i in 0..UNLOCKS.len() { if g.open[i] && !done[i] { done[i] = true; println!("{t:6.1} min  Ausbau {i:2} ({}), +{:.1}, Helfer {}, Ausrüstung {:?}, Stufen {}, Rang {}, Ruf {}", UNLOCKS[i].price, t - last, g.helpers.len(), g.gear, g.level.iter().sum::<u32>(), g.fun.rank, g.fame); assert!(t - last < 25., "zu lange Pause vor {i}"); last = t } }
        if t - last > 30. { break }
        // Lohnt sich Mitspielen? Ab und zu dieselbe Lage zehn Minuten lang nur zuschauen.
        if f % (60 * 60 * 20) == 60 * 60 * 15 && std::env::var("VERGLEICH").is_ok() { let s = g.save(); let run = |aktiv: bool| { let mut h = Game::load(&s, 5).unwrap(); let mut q = Bot::new(aktiv); let e = h.earned; for _ in 0..60 * 60 * 10 { q.step(&mut h); h.step(1. / 60.); h.events.clear() } h.earned - e }; let (x, y) = (run(true), run(false)); println!("        Minute {t:.0}: aktiv {x:.3e}, zuschauen {y:.3e}, Faktor {:.1}", x / y) }
        if f % (60 * 60 * 10) == 60 * 60 * 10 - 1 { println!("        {t:.0} min: verdient {:.2e}, Aufträge normal/eilig {:?}, Krähen entwischt/alle {:?}, Hühner {}, Ziele {}, Rang {}", g.earned - e, b.done, b.crows, b.hens, b.goals, g.fun.rank); e = g.earned; seen += 1; let all: f64 = g.fun.book.iter().sum(); println!("        Anteile min %: {:?}", g.fun.book.map(|x| (x / all * 100.).round())); g.fun.book = [0.; 8] }
        if done.iter().all(|d| *d) { let gap = b.buys.windows(2).map(|w| w[1] - w[0]).fold(0., f32::max); println!("fertig nach {t:.0} min, {} Käufe, längste Pause ohne Kauf {gap:.1} min", b.buys.len()); assert!(gap < 8. && b.done[1] > 0 && b.crows[1] > 0 && b.hens > 0); let _ = seen; endlos(g, b); return } }
    panic!("nicht fertig: {:?} Geld {} Lager {:?} Ort {:?} Korb {:?} Bestellung {:?} Kasse {}", done, g.money, g.stock, (g.player.x, g.player.z, g.input), g.player.carry.iter().map(|c| c.item).collect::<Vec<_>>(), g.order.as_ref().map(|o| (&o.want, o.phase, o.x)), g.cash);
}

/// Wer langsamer reagiert und unsauber lenkt, schafft die Aufgaben auch, aber seltener mit Bestnote.
#[test]
fn ungeschickt_macht_es_schwerer() {
    let mut g = Game::new(11); let mut b = Bot::new(true); b.slow = 0.88; b.wait = 27; let mut n = 0;
    for f in 0..60 * 60 * 60 { b.step(&mut g); g.step(1. / 60.); g.events.clear(); n = f } println!("ungeschickt nach {} min: Ausbauten {}, Helfer {}, Rang {}, Aufträge normal/eilig {:?}, Krähen entwischt/alle {:?}, Hühner {}, Ziele {}", n / 3600, g.open.iter().filter(|o| **o).count(), g.helpers.len(), g.fun.rank, b.done, b.crows, b.hens, b.goals);
    assert!(b.done[0] + b.done[1] > 5 && b.hens > 2);
}

/// Nach dem letzten Ausbau geht es weiter: Es gibt auch nach vielen Stunden noch alle paar Minuten etwas zu kaufen.
fn endlos(mut g: Game, mut b: Bot) {
    let hours = std::env::var("STUNDEN").ok().and_then(|x| x.parse().ok()).unwrap_or(2); let mut e = g.earned;
    for h in 1..=hours { let n = b.buys.len(); for _ in 0..60 * 60 * 60 { b.step(&mut g); g.step(1. / 60.); g.events.clear() }
        println!("Stunde +{h}: {} Käufe, Stufen {:?}, Ruf {}, Rang {}, verdient {:.3e}, Aufträge {:?}, Krähen {:?}, Hühner {}, Ziele {}", b.buys.len() - n, g.level, g.fame, g.fun.rank, g.earned - e, b.done, b.crows, b.hens, b.goals); assert!(b.buys.len() - n > 6 && g.earned.is_finite() && g.earned > e); e = g.earned }
}

/// Alles offen, voll ausgebaut und gefüttert.
fn big() -> Game { let mut g = Game::new(3); for i in 0..UNLOCKS.len() { g.unlock(i, true) } for s in 0..SITES.len() { if SITES[s].kind != Kind::Machine { g.set_level(s, if SITES[s].kind == Kind::Bed { PARTS } else { herd(s).0 as u32 - 1 }) } if SITES[s].kind == Kind::Pen { g.sites[s].inp[0] = 200 } } g.player.x = 0.; g.player.z = -1.; g }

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
    let mut g = big(); g.money = 1234.; g.gear = [2, 1, 3]; g.hire(0); g.helpers[0].level = 2; g.add_belt(vec![(2, 0), (2, 1), (2, 2)], true); g.things.push((Thing { kind: 1, x: 3, z: 8 }, 1.)); g.things.push((Thing { kind: SCARE, x: 2, z: 5 }, 1.)); g.sync_stores(); g.stock[4] = 9; g.paid[5] = 12.; g.level[9] = 31; g.fame = 7; g.sites[12].inp = [3, 4, 5]; g.order = Some(Order { want: vec![(1, 6, 2), (12, 3, 0)], x: PARK.0, phase: 1, t: 0., pay: 900., fame: 2, time: 50., left: 20. }); g.fun.stars = 2; g.fun.rank = 5; g.fun.perks[3] = 2; g.shop = 6; g.hire_driver(); g.fun.rate = 12.5; g.fun.goals = vec![Goal { kind: G_PICK, item: 2, need: 20, have: 7, stars: 1 }];
    let s = g.save(); let h = Game::load(&s, 9).expect("lädt"); assert_eq!(h.save(), s); assert_eq!((h.money, h.gear, h.helpers[0].level, h.belts.len(), h.stock[4]), (1234., [2, 1, 3], 2, 1, 9)); assert_eq!((h.scares(), h.side, h.shop, h.driver.is_some()), (1, [true; 2], 6, true)); assert_eq!((h.level[9], h.fame, h.sites[12].inp, h.truck_need(1)), (31, 7, [3, 4, 5], 4)); assert_eq!((h.fun.stars, h.fun.rank, h.fun.perks[3], h.fun.goals[0].have, h.order.as_ref().unwrap().pay), (2, 5, 2, 7, 900.));
    for n in 0..s.len() { let _ = Game::load(&s[..n], 1); } // abgeschnittene Daten dürfen nie abstürzen
}

#[test]
fn voller_stand_blockiert_nicht() {
    // Korb und Stand voll Tulpen, die einzige Kundin will Sonnenblumen: Der Überschuss geht zum halben Preis weg.
    let mut g = Game::new(5); g.unlock(1, true); g.stock = [0; ITEMS]; g.stock[0] = g.stock_cap(); for c in &mut g.cust { c.item = 1; c.n = 2; c.want = 2 }
    for _ in 0..cap(0) { g.player.take(0, [0.; 3]) } g.player.x = 0.; g.player.z = 9.;
    for _ in 0..180 { g.step(1. / 60.) } assert!(g.player.carry.is_empty()); assert_eq!(g.stock[0], g.stock_cap()); assert!(g.money >= 8. * 2., "{}", g.money);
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
fn auftrag_zahlt_und_eilt() {
    for (left, factor, fame) in [(60f32, 2., 3), (0., 1., 2)] {
        let mut g = big(); g.fun.goals = vec![Goal { kind: G_HEN, item: 0, need: 9, have: 0, stars: 1 }; 3]; g.cust.clear(); g.money = 0.; g.order = Some(Order { want: vec![(0, 3, 0), (9, 2, 0)], x: PARK.0, phase: 1, t: 0., pay: 500., fame: 2, time: 60., left });
        // Auftragsware bleibt an der Theke im Korb, der Rest wird verkauft.
        g.stock = [5; ITEMS]; for t in [0, 0, 0, 9, 9, 1] { g.player.take(t, [0.; 3]) } g.player.x = 0.; g.player.z = 9.; for _ in 0..90 { g.step(1. / 60.); g.cust.clear() } assert_eq!((g.player.carry.len(), g.load_n()), (5, 0)); g.money = 0.;
        g.player.x = DOCK.0; g.player.z = DOCK.1; for _ in 0..60 * 3 { g.step(1. / 60.); g.cust.clear() } assert_eq!((g.fame, g.money, g.player.carry.len()), (fame, 500. * factor, 0)); assert!(g.order.as_ref().map_or(true, |o| o.phase != 1));
    }
}

#[test]
fn angebote_sind_erfuellbar() {
    let mut g = big(); g.fame = 1; g.fun.rank = 9; g.order = Some(Order { want: vec![], x: PARK.0, phase: 1, t: 0., pay: 0., fame: 0, time: 0., left: 0. });
    for _ in 0..300 { g.new_offers(); assert_eq!(g.fun.offers.len(), 3); for o in &g.fun.offers { assert!(o.pay > 0. && o.time > 8. && (1..=4).contains(&o.want.len())); let mut i: Vec<u8> = o.want.iter().map(|w| w.0).collect(); i.dedup(); assert_eq!(i.len(), o.want.len()) } }
    assert!(g.accept(1)); assert!(g.fun.offers.is_empty() && !g.accept(0)); assert!(g.give_up()); assert_eq!(g.fun.offers.len(), 3);
}

#[test]
fn hofrunde_aus_altem_stand_verschwindet() {
    // Das Ziel wird getauscht, die Stufen des Vorteils darf man neu vergeben.
    let mut g = big(); g.fun.goals = [G_PICK, G_RUN, G_GOLD].map(|kind| Goal { kind, item: 2, need: 20, have: 7, stars: 1 }).to_vec(); g.fun.perks[P_RUN] = 3; g.fun.picks = 1; let mut h = Game::load(&g.save(), 1).unwrap();
    assert_eq!((h.fun.perks[P_RUN], h.fun.picks, h.fun.goals.len(), h.fun.goals[0], h.fun.goals[2]), (0, 4, 3, g.fun.goals[0], g.fun.goals[2])); assert!(h.fun.goals[1].kind != G_RUN); for _ in 0..4 { assert!(h.fun.pick.iter().all(|&p| p as usize != P_RUN)); assert!(h.choose(0)) } assert_eq!(h.fun.perks[P_RUN], 0);
}

#[test]
fn kraehen_fressen_und_fliehen() {
    let mut g = big(); g.player.x = 0.; g.player.z = 8.; let mut t = 0; while !g.fun.crows.iter().any(|c| c.phase == 1) { g.step(1. / 60.); t += 1; assert!(t < 60 * 90) }
    let before = g.earned; while let Some(c) = g.fun.crows.iter().find(|c| c.phase == 1) { g.player.x = c.x; g.player.z = c.z; g.step(1. / 60.); t += 1; assert!(t < 60 * 200) } for _ in 0..120 { g.step(1. / 60.) } assert!(g.earned > before); assert!(g.fun.stage > 0 || g.fun.swing >= 0.);
}

#[test]
fn konditorei_mit_helfern() {
    let mut g = big(); g.stock = [0; ITEMS]; for j in [2u8, 7, 4, 6, 12] { g.hire(4); g.helpers.last_mut().unwrap().job = j }
    for _ in 0..60 * 60 * 6 { g.step(1. / 60.); g.cust.clear() } assert!(g.stock[12] > 5, "{:?} {:?}", g.stock, g.sites[12].inp);
}

#[test]
fn alte_spielstaende_laden() {
    let mut g = Game::new(4); g.money = 77.; g.stock[1] = 5; g.fame = 3; let s = g.save(); let v6 = SITES.len() * 10 + 1; let mut a = s.clone(); a[2] = 5; a.truncate(s.len() - v6); let h = Game::load(&a, 1).expect("Version 5"); assert_eq!((h.money, h.sites[0].lvl), (77., PARTS)); let v5 = v6 + 2; let mut a = s.clone(); a[2] = 4; a.truncate(s.len() - v5); let h = Game::load(&a, 1).expect("Version 4"); assert_eq!((h.money, h.fame), (77., 3)); let v4 = v5 + 2 + 4; let mut a = s.clone(); a[2] = 3; a.truncate(s.len() - v4); let h = Game::load(&a, 1).expect("Version 3"); assert_eq!((h.money, h.fame, h.shop, h.truck_mode), (77., 3, 0, T_SELF)); let v3 = v4 + 8 + 4 + 4 + 4 + 8 + 12 + 1 + PERKS * 2 + 1; let v2 = SITES.len() * 2 + ITEMS * 4 + 4 + 1;
    let mut a = s.clone(); a[2] = 2; a.truncate(s.len() - v3); let h = Game::load(&a, 1).expect("Version 2"); assert_eq!((h.money, h.stock[1], h.fame, h.fun.rank), (77., 5, 3, 0));
    let mut a = s.clone(); a[2] = 1; a.truncate(s.len() - v3 - v2); let h = Game::load(&a, 1).expect("Version 1"); assert_eq!((h.money, h.stock[1], h.fame), (77., 5, 0));
}

/// Vogelscheuche: erschreckt drei Krähen, hängt dann schief und wird im Vorbeigehen wieder aufgerichtet. Freche Krähen lässt sie kalt.
#[test]
fn vogelscheuche_wehrt_etwas_ab() {
    let crow = |brave| Crow { x: 5., y: 0.4, z: 5., yaw: 0., phase: 1, t: 1., cd: 1., from: [0.; 3], to: [5., 5.], site: 1, plant: 0, brave };
    let mut g = Game::new(3); g.unlock(1, true); assert!(!g.scare_open()); g.player.x = -8.; g.player.z = 7.; g.things.push((Thing { kind: SCARE, x: 2, z: 5 }, 1.)); let before = g.earned;
    for _ in 0..SCARE_N + 1 { g.fun.crows.push(crow(false)) } g.fun.crows.push(crow(true)); for _ in 0..20 { g.step(1. / 60.) }
    assert_eq!(g.fun.crows.iter().filter(|c| c.phase == 1).count(), 2); assert_eq!((g.straw[0].left, g.earned), (0, before)); assert!(g.fun.news.iter().any(|n| n[0] == N_STRAW as f32));
    g.player.x = 2.; g.player.z = 6.; for _ in 0..30 { g.step(1. / 60.) } assert_eq!(g.straw[0].left, SCARE_N); assert!(g.straw[0].tilt < 0.1);
    // Ohne Hilfe steht sie nach der Ruhepause von selbst wieder
    g.player.x = -8.; g.straw[0].left = 0; for _ in 0..60 * 46 { g.fun.crows.clear(); g.step(1. / 60.) } assert_eq!(g.straw[0].left, SCARE_N);
    // Preis steigt, Abreissen gibt den letzten Preis zurück
    assert_eq!(g.tool_cost(SCARE), 2400); g.money = 0.; assert_eq!(g.remove_at(2, 5), 800); g.step(1. / 60.); assert!(g.straw.is_empty());
}

#[test]
fn seitenwiesen_sind_erreichbar() {
    // Ohne Kauf steht die Hecke, danach führt der Querweg hinüber.
    let mut g = Game::new(3); assert!(g.solid(12., LANE) && !g.free_cell(12, 2)); g.unlock(25, true); assert!(!g.solid(12., LANE) && g.free_cell(12, 2) && g.solid(-12., LANE) && g.solid(DECO[0].0, DECO[0].1));
    let mut g = big(); for s in 14..18 { let d = &SITES[s]; let t = if d.kind == Kind::Bed { (d.x, d.z, 0.4) } else { (d.tray.0 as f32, d.tray.1 as f32 + 1., 0.5) }; g.player.x = 0.; g.player.z = 8.; for _ in 0..60 * 20 { let p = way(&g, t); let (dx, dz) = (p[0].0 - g.player.x, p[0].1 - g.player.z); let l = dx.hypot(dz).max(0.01); g.input = [dx / l, dz / l]; g.step(1. / 60.); if (g.player.x - t.0).hypot(g.player.z - t.1) < 0.7 { break } } assert!((g.player.x - t.0).hypot(g.player.z - t.1) < 0.7, "Standort {s}: {:?}", (g.player.x, g.player.z)) }
    // Helfer bringen alle vier Waren an den Stand
    g.stock = [0; ITEMS]; g.cust.clear(); g.belts.clear(); g.helpers.clear(); for j in 14..18 { g.hire(4); g.helpers.last_mut().unwrap().job = j }
    for _ in 0..60 * 60 * 5 { g.step(1. / 60.); g.cust.clear() } assert!(g.stock[13] > 5 && g.stock[14] > 5 && g.stock[15] > 2 && g.stock[16] > 2, "{:?} Zutaten {:?} fertig {:?}", g.stock, g.sites.iter().map(|s| s.inp[0]).collect::<Vec<_>>(), g.sites.iter().map(|s| s.out).collect::<Vec<_>>());
    // Ein Band von der Ostwiese erreicht die Theke
    let mut p: Vec<(i32, i32)> = (3..=11).rev().map(|x| (x, 2)).collect(); p.extend((3..=9).map(|z| (2, z)).collect::<Vec<_>>()); p.insert(9, (2, 2)); assert!(p.iter().all(|c| g.free_cell(c.0, c.1)), "{p:?}"); g.add_belt(p, true); assert_eq!((g.belts[0].src, g.belts[0].sink), (Some(14), Sink::Counter));
}

#[test]
fn lieferwagen_mit_fahrer_oder_abbestellt() {
    // Der Fahrer räumt den vollen Stand leer, ohne dass die Spielfigur etwas tut.
    let mut g = big(); g.stock = [30; ITEMS]; g.cust.clear(); g.player.x = -5.; g.player.z = 0.; g.fun.goals = vec![Goal { kind: G_ORDER, item: 0, need: 2, have: 0, stars: 1 }]; g.set_truck(T_DRIVER); assert_eq!(g.truck_mode, T_SELF);
    g.hire_driver(); g.set_truck(T_DRIVER); assert_eq!(g.truck_mode, T_DRIVER); assert!(g.fun.goals.iter().all(|q| q.kind != G_ORDER && q.kind != G_EXPRESS));
    let (all, fame) = (g.stock.iter().sum::<u32>(), g.fame); let mut saved = 0; for f in 0..60 * 90 { g.step(1. / 60.); g.cust.clear(); if f % 200 == 0 { saved = saved.max(g.driver.as_ref().unwrap().carry.len()); let h = Game::load(&g.save(), 1).unwrap(); let own = g.stock.iter().sum::<u32>() + g.driver.as_ref().unwrap().carry.len() as u32 + g.player.carry.len() as u32 + g.order.as_ref().filter(|o| o.phase == 1).map_or(0, |o| o.want.iter().map(|w| w.2).sum()); assert_eq!(h.stock.iter().sum::<u32>(), own); assert_eq!(h.truck_mode, T_DRIVER) } }
    assert!(g.fame >= fame + 2 && g.cash + g.money > 100. && saved > 0, "Ruf {} Kasse {}", g.fame, g.cash); assert!(g.stock.iter().sum::<u32>() < all && g.stock.iter().all(|n| *n >= 6)); assert_eq!(g.fun.offers.len(), 0);
    // Abbestellt: Der Wagen fährt weg und kommt nicht wieder, danach lässt er sich zurückholen.
    g.set_truck(T_OFF); assert!(g.driver.as_ref().unwrap().carry.is_empty()); for _ in 0..60 * 60 { g.step(1. / 60.) } assert!(g.order.is_none()); g.set_truck(T_SELF); for _ in 0..60 * 30 { g.step(1. / 60.) } assert!(!g.fun.offers.is_empty());
    // Angenommener Auftrag: Abbestellen bezahlt, was schon geladen ist.
    g.accept(0); g.order.as_mut().unwrap().want[0].2 = 1; let m = g.earned; g.set_truck(T_OFF); for _ in 0..60 * 3 { g.step(1. / 60.) } assert!(g.earned > m); assert_eq!(g.truck_need(0), 0);
}

#[test]
fn kisten_und_laden_verkaufen_mehr() {
    // Voller Stand, zwei Minuten Verkauf: mehr Kisten und ein Laden bringen spürbar mehr.
    let run = |crates: i32, stand: u8| { let mut g = Game::new(9); g.unlock(1, true); g.unlock(3, true); g.stand = stand; for i in 0..crates { g.things.push((Thing { kind: CRATE_K, x: i % 5, z: -i / 5 }, 1.)) } g.fill_queue(); g.player.x = -8.; g.player.z = 7.; for _ in 0..60 * 120 { for i in 0..3 { g.stock[i] = g.stock_cap() } g.step(1. / 60.) } g.fun.book[0] };
    let (a, b, c) = (run(0, 2), run(5, 2), run(5, 4)); println!("Verkauf ohne Kisten {a}, mit fünf {b}, dazu Hofladen {c}"); assert!(b > a * 1.2 && b < a * 2. && c > b * 1.15);
}
