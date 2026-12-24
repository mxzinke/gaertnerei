//! Helfer: kein Zappeln, kein Ineinanderstehen.
use engine::{farm::*, game::*, world::*, math::Rng};
fn farm(seed: u32, n: usize, open: usize) -> Game { let mut r = Rng(seed * 7919 + 1); let mut g = Game::new(seed); for i in 0..open { g.unlock(i, true) } g.fun.goals.clear();
    for s in 0..SITES.len() { if g.sites[s].open { let l = match SITES[s].kind { Kind::Bed => r.n(4), Kind::Pen => r.n(herd(s).1), Kind::Machine => r.n(3) }; g.set_level(s, l as u32); for q in 0..3 { g.sites[s].inp[q] = r.n(12) as u32 } } }
    for t in g.types() { g.stock[t as usize] = r.n(g.stock_cap() as usize + 3) as u32 }
    for _ in 0..r.n(5) { let c = (0..60).map(|_| (r.n(19) as i32 - 9, 8 - r.n(20) as i32)).find(|c| g.free_cell(c.0, c.1)); if let Some(c) = c { g.things.push((Thing { kind: CRATE_K, x: c.0, z: c.1 }, 1.)); g.sync_stores(); for t in g.types() { g.stores.last_mut().unwrap().have[t as usize] = r.n(31) as u32 } } }
    let jobs: Vec<u8> = (0..SITES.len() as u8).filter(|&s| g.sites[s as usize].open).collect(); for _ in 0..n { g.hire(r.n(5) as u8); let j = jobs[r.n(jobs.len())]; g.helpers.last_mut().unwrap().job = j } g.player.x = 8.5; g.player.z = 7.; g }
#[derive(Default)] struct Sum { zap: std::collections::BTreeMap<String, u32>, lost: std::collections::BTreeMap<String, u32>, near: u64, all: u64, moved: u64, trace: Vec<String> }
fn tag(h: &Helper) -> String { format!("job {} ({:?}) voll {} to {} fetch {} n {}", h.job, SITES[h.job as usize].kind, h.full, match h.to { Drop::None => "-".into(), Drop::Stand => "Stand".into(), Drop::Compost => "Kompost".into(), Drop::Site(m) => format!("S{m}"), Drop::Crate(..) => "Kiste".into() }, h.fetch as i8, h.a.carry.len()) }
/// Zählt je Hof: zap mehr als fünf Kehrtwenden in einer Sekunde, lost die dritte und jede weitere Kehrtwende, ohne dass sich die Ladung ändert.
fn hof(seed: u32, s: &mut Sum) {
    let open = [9, 12, 14, 17, 24, 34][seed as usize % 6]; let mut g = farm(seed, 4 + seed as usize % 10, open); let n = g.helpers.len(); let mut old: Vec<(f32, f32, f32, f32)> = g.helpers.iter().map(|h| (h.a.x, h.a.z, 0., 0.)).collect(); let (mut flips, mut turns, mut carry) = (vec![0u32; n], vec![0u32; n], vec![0usize; n]); let mut log: Vec<Vec<String>> = vec![vec![]; n];
    for f in 0..60 * 240 { g.step(1. / 60.);
        for k in 0..n { let h = &g.helpers[k]; if h.a.carry.len() != carry[k] { s.moved += 1; carry[k] = h.a.carry.len(); turns[k] = 0; log[k].clear() }
            let (dx, dz) = (h.a.x - old[k].0, h.a.z - old[k].1); let l = dx.hypot(dz); let mut dir = (old[k].2, old[k].3);
            if l > 0.01 { let u = (dx / l, dz / l); if u.0 * dir.0 + u.1 * dir.1 < -0.5 { flips[k] += 1; turns[k] += 1; log[k].push(format!("{f} ({:.2},{:.2}) {}", h.a.x, h.a.z, tag(h))); if turns[k] > 2 { *s.lost.entry(tag(h)).or_default() += 1; if turns[k] == 5 && s.trace.len() < 3 { s.trace.push(format!("Hof {seed} Helfer {k}: {:#?}", log[k])) } } } dir = u }
            old[k] = (h.a.x, h.a.z, dir.0, dir.1); if f % 60 == 59 { if flips[k] > 5 { *s.zap.entry(tag(h)).or_default() += 1 } flips[k] = 0 }
            for j in 0..k { s.all += 1; let o = &g.helpers[j]; if (o.a.x - h.a.x).hypot(o.a.z - h.a.z) < 0.35 { s.near += 1 } } } }
}
#[test]
fn helfer_kommen_aneinander_vorbei() {
    let parts: Vec<Sum> = std::thread::scope(|t| { let l: Vec<_> = (0..4u32).map(|w| t.spawn(move || { let mut s = Sum::default(); for seed in (1..61).filter(|q| q % 4 == w) { hof(seed, &mut s) } s })).collect(); l.into_iter().map(|h| h.join().unwrap()).collect() });
    let mut s = Sum::default(); for p in parts { for (k, v) in p.zap { *s.zap.entry(k).or_default() += v } for (k, v) in p.lost { *s.lost.entry(k).or_default() += v } s.near += p.near; s.all += p.all; s.moved += p.moved; s.trace.extend(p.trace) }
    for (t, m) in [("ZAPPELN", &s.zap), ("ZIELLOS", &s.lost)] { let mut v: Vec<_> = m.iter().collect(); v.sort_by_key(|q| std::cmp::Reverse(*q.1)); println!("{t} {}", m.values().sum::<u32>()); for q in v.iter().take(14) { println!("{q:?}") } } for t in s.trace.iter().take(6) { println!("{t}") } let near = s.near as f64 / s.all as f64; println!("ineinander {:.3} %, Ladungswechsel {}", near * 100., s.moved);
    assert!(s.zap.values().sum::<u32>() < 25 && s.lost.values().sum::<u32>() < 400 && near < 0.005 && s.moved > 60000);
}
#[test]
fn viele_helfer_am_selben_beet() {
    // Zehn Helfer mit derselben Aufgabe: Jeder hat seinen Platz, keiner bleibt hängen.
    for job in [0u8, 4, 7] { let mut g = Game::new(5); for i in 0..14 { g.unlock(i, true) } g.fun.goals.clear(); for s in [0, 2] { g.set_level(s, PARTS + 5) } g.set_level(4, 9); g.player.x = 8.5; g.player.z = 7.; for i in 0..10 { g.hire(i % 5); g.helpers.last_mut().unwrap().job = job }
        let (mut run, mut worst) = (vec![0u32; 100], 0); let (mut n, mut work) = (0, 0); for f in 0..60 * 180 { if f % 600 == 0 { g.stock = [4; ITEMS] } g.step(1. / 60.); let c: usize = g.helpers.iter().map(|h| h.a.carry.len()).sum(); work += c.abs_diff(n); n = c; for a in 0..10 { for b in 0..a { let (p, q) = (&g.helpers[a].a, &g.helpers[b].a); let r = &mut run[a * 10 + b]; if (p.x - q.x).hypot(p.z - q.z) < 0.3 { *r += 1; worst = worst.max(*r) } else { *r = 0 } } } }
        assert!(worst < 90, "Aufgabe {job}: {:.1} s ineinander", worst as f32 / 60.); println!("Aufgabe {job}: {work} Griffe"); assert!(work > 200, "Aufgabe {job}: nur {work} Griffe") }
}
#[test]
fn huhn_buext_selten_aus() {
    let mut g = farm(3, 0, 12); let (mut n, mut was) = (0, false); for _ in 0..60 * 3600 { g.step(1. / 60.); if let Some(h) = &g.fun.hen { if !was { n += 1 } was = true; g.player.x = h.a.x; g.player.z = h.a.z } else { was = false } } assert!((5..=12).contains(&n), "{n} in einer Stunde");
}
