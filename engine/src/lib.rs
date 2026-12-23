//! Schnittstelle zum Browser: einfache C-Funktionen und Zeiger in den WASM-Speicher, ohne Bindungs-Bibliothek.
pub mod farm; pub mod fun; pub mod game; pub mod math; pub mod mesh; pub mod render; pub mod world;
use farm::*; use fun::*; use game::*; use render::*; use world::*;

struct App { g: Game, v: View, tool: u8, plan: Vec<(i32, i32)>, buf: Vec<u8>, hud: Vec<f32>, ev: Vec<u8>, fun: Vec<f32>, news: [f32; 3] }
static mut APP: Option<App> = None;
#[allow(static_mut_refs)]
fn app() -> &'static mut App { unsafe { APP.as_mut().expect("start() fehlt") } }

macro_rules! api { ($($(#[$m:meta])* fn $n:ident($($a:ident: $t:ty),*) $(-> $r:ty)? $b:block)*) => { $($(#[$m])* #[no_mangle] pub extern "C" fn $n($($a: $t),*) $(-> $r)? $b)* } }

api! {
    fn start(seed: u32) { unsafe { APP = Some(App { g: Game::new(seed), v: View::new(), tool: 0, plan: vec![], buf: vec![], hud: vec![], ev: vec![], fun: vec![], news: [0.; 3] }) } }
    fn buffer(n: usize) -> *mut u8 { let a = app(); a.buf = vec![0; n]; a.buf.as_mut_ptr() }
    /// Lädt den Spielstand aus dem Puffer. 1 bei Erfolg.
    fn load(seed: u32) -> u32 { let a = app(); match Game::load(&a.buf, seed) { Some(g) => { a.g = g; a.v.snap = true; a.g.dirty = true; 1 } None => 0 } }
    fn save() -> usize { let a = app(); a.buf = a.g.save(); a.buf.len() }
    fn buffer_ptr() -> *const u8 { app().buf.as_ptr() }
    fn resize(w: f32, h: f32) { let v = &mut app().v; v.w = w; v.h = h }
    /// Joystick in Bildschirmrichtung, wird in Weltrichtung gedreht.
    fn input(x: f32, y: f32) { let (s, c) = YAW.sin_cos(); app().g.input = [c * x + s * y, -s * x + c * y] }
    fn zoom(z: f32) { app().v.zoom = z.clamp(0.7, 1.7) }
    fn frame(dt: f32) { let a = app(); let mut r = dt.clamp(0., 0.1); while r > 0. { let d = r.min(1. / 60.); a.g.step(d); r -= d } a.v.frame(&a.g, dt) }
    fn instances() -> *const f32 { app().v.inst.as_ptr() as *const f32 }
    fn instance_count() -> usize { app().v.inst.len() }
    fn draws() -> *const u32 { app().v.draws.as_ptr() as *const u32 }
    fn draw_count() -> usize { app().v.draws.len() }
    fn labels() -> *const f32 { app().v.labels.as_ptr() }
    fn label_count() -> usize { app().v.labels.len() / 8 }
    fn decals() -> *const f32 { app().v.decals.as_ptr() }
    fn decal_count() -> usize { app().v.decals.len() / 8 }
    fn view_matrix() -> *const f32 { app().v.vp.as_ptr() }
    fn sun_matrix() -> *const f32 { app().v.sun_vp.as_ptr() }
    fn eye() -> *const f32 { app().v.cam.as_ptr() }
    /// Bodenkarte neu gerechnet? Dann Zeiger, sonst 0.
    fn ground_map() -> *const u8 { let a = app(); if !a.g.dirty { return std::ptr::null() } a.g.dirty = false; a.v.ground(&a.g); a.v.map.as_ptr() }
    fn event() -> u32 { let a = app(); a.ev.append(&mut a.g.events); if a.ev.is_empty() { 0 } else { a.ev.remove(0) as u32 } }
    fn money() -> f64 { app().g.money.floor() }
    fn earned() -> f64 { app().g.earned }
    fn played() -> f64 { app().g.played }
    /// Zustand für die Oberfläche: [getragen, Platz, Hinweis, Lagerplatz, Helferzahl, eingestellt?, Ausrüstung x3, dann je Helfer (18) Aufgabe+Stufe, dann je Standort offen, dann je Ware Bestand, dann je Ware Stufe, zuletzt Ruf]
    fn hud() -> *const f32 { let a = app(); let g = &a.g; let mut h = vec![g.load_n() as f32, g.room() as f32, g.goal().map_or(0., |x| x.0 as f32), g.stock_cap() as f32, g.helpers.len() as f32, g.hired as u8 as f32]; h.extend(g.gear.map(|x| x as f32)); for i in 0..HELPER_COST.len() { let q = g.helpers.get(i); h.push(q.map_or(-1., |x| x.job as f32)); h.push(q.map_or(0., |x| x.level as f32)) } h.extend(g.sites.iter().map(|s| s.open as u8 as f32)); h.extend(g.stock.map(|x| x as f32)); h.extend(g.level.map(|x| x as f32)); h.push(g.fame as f32); a.hud = h; a.hud.as_ptr() }
    /// Sorten veredeln: Preis je Stück bei `up` zusätzlichen Stufen, Kosten und Kauf der nächsten Stufe.
    fn item_price(i: usize, up: u32) -> f64 { let g = &app().g; price(i as u8, g.level[i] + up) * g.bonus() }
    fn level_price(i: usize) -> f64 { let l = app().g.level[i]; if l >= MAX_LEVEL { 0. } else { level_cost(i as u8, l) } }
    fn level_up(i: usize) -> u32 { let c = level_price(i); let g = &mut app().g; if c == 0. || g.money < c { return 0 } g.money -= c; g.level[i] += 1; g.events.push(if g.level[i] % 25 == 0 { EV_UNLOCK } else { EV_BUILD }); 1 }
    fn fame_bonus() -> f64 { app().g.fame_bonus() }
    fn orders() -> f64 { app().g.fame as f64 }
    fn order_reward() -> f64 { app().g.order.as_ref().filter(|o| o.phase == 1).map_or(0., |o| o.pay) }
    fn offer_pay(k: usize) -> f64 { app().g.fun.offers.get(k).map_or(0., |o| o.pay) }
    fn accept(k: usize) -> u32 { app().g.accept(k) as u32 }
    fn give_up() -> u32 { app().g.give_up() as u32 }
    /// Einen der drei Vorteile nehmen.
    fn choose(k: usize) -> u32 { app().g.choose(k) as u32 }
    /// Lieferwagen: 0 noch keiner, sonst 1 selbst, 2 Fahrer, 3 abbestellt.
    fn truck_mode() -> u32 { let g = &app().g; if g.truck { 1 + g.truck_mode as u32 } else { 0 } }
    fn set_truck(m: u32) { app().g.set_truck(m as u8) }
    /// Kosten für den Fahrer, 0 wenn er schon da ist.
    fn driver_cost() -> u32 { if app().g.driver.is_some() { 0 } else { DRIVER_COST } }
    fn driver_load() -> u32 { app().g.driver_load() }
    fn hire_driver() -> u32 { let c = driver_cost(); let g = &mut app().g; if c == 0 || !g.truck || g.money < c as f64 { return 0 } g.money -= c as f64; g.hire_driver(); g.set_truck(T_DRIVER); g.events.push(EV_UNLOCK); 1 }
    /// Laden: Ausbaustufe (0 noch kein Laden), Einrichtungsstufe, Kosten der nächsten, Zuschlag in Prozent.
    fn crate_cap() -> u32 { app().g.crate_cap() }
    fn crate_level() -> u32 { app().g.crate_lvl }
    /// Kosten der nächsten Lagerstufe, 0 am Ende.
    fn crate_price() -> f64 { let l = app().g.crate_lvl; if l >= CRATE_LVL_MAX { 0. } else { crate_cost(l) } }
    fn crate_up() -> u32 { let c = crate_price(); let g = &mut app().g; if c == 0. || g.money < c { return 0 } g.money -= c; g.crate_lvl += 1; g.dirty = true; g.events.push(EV_BUILD); let at: Vec<(i32, i32)> = g.stores.iter().map(|s| (s.x, s.z)).collect(); for (x, z) in at { g.burst(x as f32, z as f32, 1., 8) } 1 }
    fn shop_stage() -> u32 { app().g.stand.saturating_sub(SHOP - 1) as u32 }
    fn shop_level() -> u32 { app().g.shop }
    fn shop_price() -> f64 { let g = &app().g; if g.stand < SHOP || g.shop >= SHOP_MAX { 0. } else { shop_cost(g.shop) } }
    fn shop_bonus() -> f64 { (app().g.shop_bonus() - 1.) * 100. }
    fn shop_up() -> u32 { let c = shop_price(); let g = &mut app().g; if c == 0. || g.money < c { return 0 } g.money -= c; g.shop += 1; g.events.push(EV_BUILD); let w = g.stand_w(); g.burst(0., COUNTER_Z, w, 12); 1 }
    /// Stand ausbauen: Nummer des nächsten Ausbaus (-1 fertig), Restpreis, ob er schon zu haben ist, Kundenplätze je Stufe.
    fn stand_next() -> i32 { app().g.next_stand().map_or(-1, |i| i as i32) }
    fn stand_price() -> f64 { let g = &app().g; g.next_stand().map_or(0., |i| (UNLOCKS[i].price as f64 - g.paid[i] as f64).ceil()) }
    fn stand_ready() -> u32 { let g = &app().g; g.next_stand().is_some_and(|i| g.available(i)) as u32 }
    fn stand_spots(up: u32) -> u32 { SPOTS[(app().g.stand as usize + up as usize).min(SPOTS.len() - 1)].len() as u32 }
    fn buy_stand() -> u32 { app().g.buy_stand() as u32 }
    /// Ausbau eines Standorts: Stufe, Höchstzahl der Tiere, Preis im Menü (0: gibt es dort nicht) und Kauf.
    fn site_level(s: usize) -> u32 { app().g.sites[s].lvl }
    fn site_max(s: usize) -> u32 { herd(s).1 as u32 }
    fn site_menu(s: usize) -> f64 { let g = &app().g; if g.in_menu(s) { g.next_cost(s) } else { 0. } }
    fn site_buy(s: usize) -> u32 { app().g.buy_level(s) as u32 }
    /// Nur für Tests: Stufe eines Standorts setzen.
    fn site_set(s: usize, l: u32) { app().g.set_level(s, l) }
    /// Nächste Meldung [Nummer, a, b] oder 0.
    fn news() -> *const f32 { let a = app(); if a.g.fun.news.is_empty() { return std::ptr::null() } a.news = a.g.fun.news.remove(0); a.news.as_ptr() }
    /// Zustand der Herausforderungen: [Schwungstufe, Restzeit 0..1, Weg zur nächsten Stufe 0..1, Sterne, nötig, Rang, offene Wahl, 3 Vorteile, 12 Vorteilsstufen (10..22), 3 Ziele je [Art, Ware, Stand, Ziel, Sterne] (22..37), Auftrag [aktiv, Rest, Eilzeit, Ruf, Sorten, 4x(Ware, gewünscht, geladen)] (37..54), Angebote (54), je [Ruf, Eilzeit, Sorten, 4x(Ware, Menge)] (55..88)]
    fn fun() -> *const f32 {
        let a = app(); let g = &a.g; let f = &g.fun; let s = f.stage as usize; let mut h = vec![s as f32, (f.hold / g.hold_max()).clamp(0., 1.), ((f.swing - SWING[s]) / (SWING[s + 1] - SWING[s])).clamp(0., 1.), f.stars as f32, g.rank_need() as f32, f.rank as f32, f.picks as f32]; h.extend(f.pick.map(|x| x as f32)); h.extend(f.perks.map(|x| x as f32));
        for i in 0..3 { let q = f.goals.get(i); h.extend(q.map_or([-1.; 5], |q| [q.kind as f32, q.item as f32, q.have as f32, q.need as f32, q.stars as f32])) }
        let o = g.order.as_ref().filter(|o| o.phase == 1 && !o.want.is_empty() && g.truck_mode == T_SELF); h.extend(o.map_or([0.; 5], |o| [1., o.left, o.time, o.fame as f32, o.want.len() as f32])); for i in 0..4 { h.extend(o.and_then(|o| o.want.get(i)).map_or([-1.; 3], |w| [w.0 as f32, w.1 as f32, w.2 as f32])) }
        h.push(f.offers.len() as f32); for k in 0..3 { let o = f.offers.get(k); h.extend(o.map_or([0.; 3], |o| [o.fame as f32, o.time, o.want.len() as f32])); for i in 0..4 { h.extend(o.and_then(|o| o.want.get(i)).map_or([-1.; 2], |w| [w.0 as f32, w.1 as f32])) } } a.fun = h; a.fun.as_ptr()
    }
    fn gear_price(k: usize) -> f64 { gear_cost(k, app().g.gear[k]) }
    fn gear_value(k: usize, l: u32) -> f32 { let l = l as u8; match k { 0 => cap(l) as f32, 1 => reach(l), _ => speed(l) / speed(0) * 100. } }
    fn buy_gear(k: usize) -> u32 { let c = gear_price(k); let g = &mut app().g; if c == 0. || g.money < c { return 0 } g.money -= c; g.gear[k] += 1; g.events.push(EV_BUILD); 1 }
    fn helper_cost() -> u32 { let g = &app().g; HELPER_COST.get(g.helpers.len()).copied().unwrap_or(0) }
    fn hire() -> u32 { let c = helper_cost(); let g = &mut app().g; if c == 0 || g.money < c as f64 { return 0 } g.money -= c as f64; g.hire(0); g.events.push(EV_UNLOCK); 1 }
    fn train_cost(i: usize) -> u32 { let g = &app().g; g.helpers.get(i).and_then(|h| TRAIN_COST.get(h.level as usize)).copied().unwrap_or(0) }
    fn train(i: usize) -> u32 { let c = train_cost(i); let g = &mut app().g; if c == 0 || g.money < c as f64 { return 0 } g.money -= c as f64; g.helpers[i].level += 1; g.events.push(EV_BUILD); 1 }
    /// Aufgabe zuweisen: Standort oder 255 für Pause.
    fn assign(i: usize, job: u32) { if let Some(h) = app().g.helpers.get_mut(i) { h.job = job as u8; h.full = !h.a.carry.is_empty(); h.fetch = 255; h.to = Drop::None } }

    /* Baumodus */
    fn build_mode(on: u32) { let a = app(); a.g.building = on != 0; a.plan.clear(); a.v.pan = [look_x(a.g.player.x), a.g.player.z + 1.5]; sync(a) }
    fn build_tool(t: u32) { let a = app(); a.tool = t as u8; a.plan.clear(); sync(a) }
    fn build_pan(dx: f32, dy: f32) { let a = app(); let k = a.v.width / a.v.w; let (s, c) = YAW.sin_cos(); let (x, y) = (-dx * k, -dy * k / PITCH.sin()); a.v.pan[0] = (a.v.pan[0] + c * x + s * y).clamp(if a.g.side[1] { -19. } else { -8. }, if a.g.side[0] { 19. } else { 8. }); a.v.pan[1] = (a.v.pan[1] - s * x + c * y).clamp(NORTH[a.g.zone as usize] + 2., 11.) }
    fn build_touch(x: f32, y: f32, first: u32) { let a = app(); let (wx, wz) = a.v.pick(x, y, 0.1); touch(a, (wx.round() as i32, wz.round() as i32), first != 0); sync(a) }
    fn build_undo() { let a = app(); a.plan.pop(); sync(a) }
    fn build_len() -> usize { app().plan.len() }
    fn build_cost() -> u32 { let a = app(); if a.tool > SCARE { 0 } else { a.plan.len() as u32 * a.g.tool_cost(a.tool) } }
    /// Preis eines Bauteils, 0 wenn es noch nicht zu haben ist.
    fn tool_cost(k: u32) -> u32 { let g = &app().g; if k as u8 == SCARE && !g.scare_open() { 0 } else { g.tool_cost(k as u8) } }
    /// Nur für Tests: Anzahl Vogelscheuchen und wie viele davon schief hängen.
    fn scares() -> u32 { let g = &app().g; g.straw.len() as u32 * 100 + g.straw.iter().filter(|s| s.left == 0).count() as u32 }
    /// 0 leer, 1 baubar, 2 kein Platz, 3 zu teuer, 4 Strecke zu kurz, 5 abreissbar, 6 nichts da, 7 Höchstzahl erreicht
    fn build_state() -> u32 { state(app()) }
    /// Wohin führt die geplante Strecke? Bit 1: Anfang an einer Quelle, Bit 2: Ende an einem Ziel.
    /// Bei der Kiste: 1, wenn sie an einem Band steht.
    fn build_ends() -> u32 { let a = app(); if a.tool == CRATE_K { return a.plan.first().is_some_and(|c| [(0, 1), (1, 0), (0, -1), (-1, 0)].iter().any(|d| a.g.on_belt(c.0 + d.0, c.1 + d.1))) as u32 | (a.plan.first().is_some_and(|c| (0..ITEMS as u8).any(|it| a.g.feeds(*c, it))) as u32) << 1 } if a.tool != 0 || a.plan.is_empty() { return 0 } let p = a.plan.clone(); a.g.add_belt(p, true); let b = a.g.belts.last().unwrap(); let r = (b.src.is_some() || b.stops.iter().any(|s| s.0 == 0.)) as u32 | ((b.sink != Sink::Open) as u32) << 1; a.g.belts.pop(); a.g.relink(); r }
    fn build_commit() -> u32 {
        let a = app(); let s = state(a); if s == 5 { let c = a.plan[0]; a.g.remove_at(c.0, c.1); a.plan.clear(); sync(a); return 1 } if s != 1 { return 0 }
        a.g.money -= build_cost() as f64; let p = std::mem::take(&mut a.plan); if a.tool == 0 { a.g.add_belt(p, false) } else { a.g.things.push((Thing { kind: a.tool, x: p[0].0, z: p[0].1 }, 0.)); a.g.sync_stores(); a.g.dirty = true; a.g.events.push(EV_BUILD) } sync(a); 1
    }
    /// Nur für Tests und Vorschaubilder.
    fn cheat(money: f64, unlocks: u32) { let g = &mut app().g; g.money += money; for i in 0..UNLOCKS.len() { if i < unlocks as usize && !g.open[i] { g.unlock(i, true); if let Gives::Helper = UNLOCKS[i].gives { g.hire(0) } } } g.fill_queue() }
    /// Nur für Tests: Sterne schenken.
    fn gift(n: u32) { app().g.star(n) }
    /// Nur für Tests: Ort der ersten Krähe (0), des Huhns (1), der nächsten Goldpflanze (3), sonst 99.
    fn spot(k: u32) -> *const f32 { let a = app(); let g = &a.g; let q = match k { 0 => g.fun.crows.iter().find(|c| c.phase == 1).map(|c| (c.x, c.z)), 1 => g.fun.hen.as_ref().map(|h| (h.a.x, h.a.z)), _ => g.sites.iter().flat_map(|s| s.plants.iter()).find(|p| p.gold).map(|p| (p.x, p.z)) }.unwrap_or((99., 99.)); a.news = [q.0, q.1, 0.]; a.news.as_ptr() }
    fn place(x: f32, z: f32) { let a = app(); a.g.player.x = x; a.g.player.z = z; a.v.snap = true }
}
fn state(a: &App) -> u32 {
    if a.plan.is_empty() { return 0 } if a.tool > SCARE { let c = a.plan[0]; return if a.g.on_belt(c.0, c.1) || a.g.things.iter().any(|t| (t.0.x, t.0.z) == c) { 5 } else { 6 } }
    if a.g.tool_max(a.tool) { 7 } else if a.plan.iter().any(|c| !a.g.free_cell(c.0, c.1)) { 2 } else if a.tool == 0 && a.plan.len() < 2 { 4 } else if a.g.money < a.plan.len() as f64 * a.g.tool_cost(a.tool) as f64 { 3 } else { 1 }
}
fn touch(a: &mut App, c: (i32, i32), first: bool) {
    if a.tool != 0 { a.plan = vec![c]; return }
    let near = a.plan.last().is_some_and(|l| (l.0 - c.0).abs() + (l.1 - c.1).abs() <= 1); if first && !near { a.plan = vec![c]; return }
    if let Some(i) = a.plan.iter().position(|&p| p == c) { a.plan.truncate(i + 1); return }
    let Some(&(mut x, mut z)) = a.plan.last() else { a.plan.push(c); return };
    while (x, z) != c { if (c.0 - x).abs() >= (c.1 - z).abs() { x += (c.0 - x).signum() } else { z += (c.1 - z).signum() } if a.plan.contains(&(x, z)) || a.g.on_belt(x, z) || a.plan.len() > 80 { break } a.plan.push((x, z)) }
}
fn sync(a: &mut App) { let s = state(a); a.v.ghost = if a.tool > SCARE { vec![] } else { a.plan.clone() }; a.v.ghost_kind = a.tool; a.v.ghost_ok = matches!(s, 1 | 3 | 4); if a.tool > SCARE && !a.plan.is_empty() { a.v.ghost = a.plan.clone(); a.v.ghost_kind = 1; a.v.ghost_ok = false } }
