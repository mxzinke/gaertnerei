//! Backt alle 3D-Modelle in eine Binärdatei und erzeugt die Modellnummern für Engine und Oberfläche.
mod geo;
mod figures;
mod props;
mod extra;
mod events;
mod sides;
mod shop;
use geo::*;
use std::fmt::Write;

pub struct Model { pub name: &'static str, pub mesh: Mesh, pub ao: f32, pub floor: bool }
pub fn md(name: &'static str, ao: f32, floor: bool, mesh: Mesh) -> Model { Model { name, mesh, ao, floor } }

fn main() {
    let mut all = figures::models(); all.extend(props::models()); all.extend(extra::models()); all.extend(events::models()); all.extend(sides::models()); all.extend(shop::models());
    let (mut heads, mut verts, mut idx) = (vec![], vec![], vec![]);
    let (mut ids, mut js) = (String::from("// Erzeugt von `cargo run -p bake`. Nicht von Hand ändern.\n#![allow(dead_code)]\n"), String::from("// Erzeugt von `cargo run -p bake`. Nicht von Hand ändern.\nexport const MESH = {\n"));
    let mut radii = String::new(); let (mut vo, mut io) = (0u32, 0u32);
    for (k, m) in all.iter_mut().enumerate() {
        if m.ao > 0. { bake_ao(&mut m.mesh, m.ao, m.floor) }
        assert!(m.mesh.v.len() < 65536, "{} zu gross", m.name);
        let r = m.mesh.v.iter().map(|q| q.p.len()).fold(0., f32::max);
        let (nv, ni) = (m.mesh.v.len() as u32, m.mesh.i.len() as u32);
        for x in [vo, nv, io, ni] { heads.extend(x.to_le_bytes()) }
        for q in &m.mesh.v {
            assert!(q.p.0.is_finite() && q.n.0.is_finite(), "{}", m.name);
            for x in [q.p.0, q.p.1, q.p.2] { verts.extend(x.to_le_bytes()) }
            for x in [q.n.0, q.n.1, q.n.2] { verts.push((x.clamp(-1., 1.) * 127.) as i8 as u8) }
            verts.push(if q.c.3 { 127 } else { 0 }); verts.extend([q.c.0, q.c.1, q.c.2, (q.ao * 255.) as u8]);
        }
        for i in &m.mesh.i { idx.extend((*i as u16).to_le_bytes()) }
        writeln!(ids, "pub const {}: usize = {k};", m.name).unwrap(); writeln!(js, "  {}: {k},", m.name).unwrap(); write!(radii, "{r:.3}, ").unwrap();
        println!("{:18} {:6} Dreiecke", m.name, ni / 3); vo += nv; io += ni;
    }
    writeln!(ids, "pub const COUNT: usize = {};\npub const RADIUS: [f32; COUNT] = [{radii}];", all.len()).unwrap(); js.push_str("};\n");
    let mut out = vec![]; for x in [0x31424147u32, all.len() as u32, vo, io] { out.extend(x.to_le_bytes()) }
    out.extend(heads); out.extend(&verts); out.extend(&idx);
    std::fs::write("web/models.bin", &out).unwrap(); std::fs::write("engine/src/mesh.rs", ids).unwrap(); std::fs::write("web/mesh.js", js).unwrap();
    println!("{} Modelle, {} Dreiecke, {} KB", all.len(), io / 3, out.len() / 1024);
}
