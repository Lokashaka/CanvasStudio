//! Gambar untuk halaman toko: CANVASSTUDIO_PERAGA=1 cargo run --features selftest. Ilustrasinya dilukis dengan kuas aplikasi sendiri.
use super::*;
use crate::{raster, textures::Rng};

const W: i32 = 1920; const H: i32 = 1320;
type P = Vec<(f64, f64, f32)>;
/// Satu goresan pen utuh dengan kuas ke-i.
fn gores(b: &mut B, i: usize, size: f32, color: [f32; 3], pts: P) {
    b.go("", move |a| { let g = a.p.brushes[i].group; a.set_tool(Tool::Paint(g)); a.p.cur.insert(g, i); a.p.brushes[i].size = size; a.p.main = color; });
    b.go("", move |a| { let n = pts.len(); for (k, p) in pts.iter().enumerate() { let s = at(a, p.0, p.1).to_vec2() * a.ppp; pen::inject(pen::Sample { x: s.x, y: s.y, pressure: p.2, contact: k + 1 < n, eraser: false, barrel: false, in_range: true, ms: k as u32 * 8 }); } }); b.idle(2);
}
fn garis(x0: f64, y0: f64, x1: f64, y1: f64, ayun: f64, tekan: f32) -> P { (0..=40).map(|k| { let t = k as f64 / 40.; (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t + (t * 6.28).sin() * ayun, (tekan * (0.35 + 0.65 * (t * 3.14).sin() as f32)).max(0.05)) }).collect() }
fn layer_baru(b: &mut B, nama: &'static str, mode: &'static str, opacity: f32, clip: bool) { b.go("", move |a| { a.e.add_layer(); let id = a.e.doc.active; a.e.set(id, "", None, |l| { l.name = nama.into(); l.mode = mode.into(); l.opacity = opacity; l.clip = clip; }); }); }
fn hex(c: u32) -> [f32; 3] { [(c >> 16 & 255) as f32 / 255., (c >> 8 & 255) as f32 / 255., (c & 255) as f32 / 255.] }
fn isi(a: &mut App, p: Option<tiny_skia::Path>, c: u32) { let m = raster::fill(&p.unwrap(), W, H, true); a.e.apply_mask_color(&m, hex(c), false, 1.0, ""); }
/// Punggung gunung: jumlah gelombang segitiga dan sinus.
fn bukit(y: f32, tinggi: f32, f: f32, tajam: f32, r: f32) -> Option<tiny_skia::Path> {
    let mut v = vec![[0., H as f32]]; for x in (0..=W).step_by(6) { let t = x as f32 / W as f32 * f + r; let tri = |t: f32| 1. - (t.rem_euclid(2.) - 1.).abs() * 2.; let k = tajam * (tri(t) * 0.6 + tri(t * 2.3 + 0.7) * 0.28 + tri(t * 6.1) * 0.08 + tri(t * 13.7) * 0.04) + (1. - tajam) * ((t * 2.2).sin() * 0.7 + (t * 5.1).sin() * 0.3); v.push([x as f32, y - k * tinggi]); } v.push([W as f32, H as f32]); raster::polygon(&v, true)
}
fn cemara(a: &mut App, x: f32, y: f32, h: f32, c: u32) {
    let mut v = vec![[x, y - h]]; let n = 7; for i in 1..=n { let t = i as f32 / n as f32; let w = h * 0.2 * t; v.push([x + w, y - h * (1. - t) + h * 0.03]); v.push([x + w * 0.55, y - h * (1. - t)]); } let kiri: Vec<[f32; 2]> = v[1..].iter().rev().map(|p| [2. * x - p[0], p[1]]).collect(); v.extend(kiri); isi(a, raster::polygon(&v, true), c);
    isi(a, raster::shape(raster::Shape::Rect, [x - h * 0.02, y - 4.], [x + h * 0.02, y + h * 0.1], 0., 0), c);
}
/// PNG tembus pandang berisi layer pilihan saja, untuk hiasan gambar toko.
fn lepas(b: &mut B, file: &'static str, layer: &'static [&'static str]) {
    b.go("", move |a| { let mut simpan = vec![]; for l in &mut a.e.doc.root { simpan.push(l.visible); l.visible = layer.is_empty() || layer.contains(&l.name.as_str()); } a.export(0, 90., 100., false, Some(dir().join(file))); for (l, v) in a.e.doc.root.iter_mut().zip(simpan) { l.visible = v; } }); b.go("", |_| WAIT.with(|w| w.set(true))); b.idle(2);
}
fn nama(l: Lang, en: &'static str, id: &'static str) -> &'static str { if l == Lang::En { en } else { id } }

pub(super) fn script() -> std::collections::VecDeque<(String, Step)> {
    let mut b = B(Default::default()); b.idle(20);
    for l in [Lang::En, Lang::Id] {
        let n = |en, id| nama(l, en, id); let shot = |en, id| nama(l, en, id); let mut r = Rng(7);
        b.go("", move |a| { a.dialogs = None; a.p = Prefs { lang: l, ..Default::default() }; lang::set(l); a.sym.mode = SymMode::Off; a.e.new_doc(W, H, 300, [1.0; 3], true); a.after_open(); a.name = nama(l, "Moonlit hill", "Bukit rembulan").into();
            let id = a.e.doc.active; a.e.set(id, "", None, |x| x.name = nama(l, "Sky", "Langit").into());
            let (at, tg, bw) = (hex(0x1d1650), hex(0x7b3fa0), hex(0xff9f7d)); let p: Vec<u8> = (0..H).flat_map(|y| { let t = (y as f32 / (H as f32 * 0.72)).min(1.); let (c, d, k) = if t < 0.55 { (at, tg, t / 0.55) } else { (tg, bw, (t - 0.55) / 0.45) }; let q = [0, 1, 2].map(|i| ((c[i] + (d[i] - c[i]) * k) * 255.) as u8); std::iter::repeat_n([q[0], q[1], q[2], 255], W as usize).flatten() }).collect(); a.e.apply_rgba(&p, false, ""); }); b.idle(4);
        // langit
        layer_baru(&mut b, n("Stars", "Bintang"), "add", 0.9, false);
        b.go("", |a| { let x = &mut a.p.brushes[24]; (x.scatter, x.spacing, x.size_jitter) = (9.0, 5.0, 0.85); });
        for i in 0..4 { let y = 100. + i as f64 * 110.; gores(&mut b, 24, 17. - i as f32 * 2., hex(0xffe9c4), garis(40., y, 1880., y + 30., 60., 0.7)); }
        layer_baru(&mut b, n("Moon", "Bulan"), "normal", 1.0, false);
        b.go("", |a| isi(a, raster::shape(raster::Shape::Ellipse, [1040., 250.], [1440., 650.], 0., 0), 0xfff0cf));
        layer_baru(&mut b, n("Moon texture", "Tekstur bulan"), "multiply", 0.55, true);
        for (x, y, s) in [(1150., 380., 90.), (1290., 340., 60.), (1310., 500., 120.), (1180., 540., 70.)] { gores(&mut b, 12, s, hex(0xf3b58f), garis(x - 30., y, x + 40., y + 14., 10., 0.6)); }
        layer_baru(&mut b, n("Glow", "Cahaya"), "screen", 0.8, false);
        gores(&mut b, 13, 760., hex(0xff9a8a), garis(1200., 450., 1280., 450., 10., 0.45));
        layer_baru(&mut b, n("Clouds", "Awan"), "normal", 0.9, false);
        for (x, y, w, s, c) in [(120., 520., 560., 120., 0xb765b0), (1330., 610., 520., 130., 0xe58bb0), (300., 660., 620., 110., 0xf3a3a8), (900., 700., 700., 100., 0xffc0a0), (60., 330., 330., 80., 0x7f4aa8)] { for k in 0..2 { gores(&mut b, 16, s, hex(c), garis(x, y + k as f64 * 26., x + w, y + k as f64 * 22., 12., 0.6)); } }
        // gunung dan kabut
        for (nm, y, t, f, j, s, c, kabut) in [(n("Far mountains", "Gunung jauh"), 800., 190., 3.1, 1., 0.35, 0x8a55b5, 0xffb3a6), (n("Mountains", "Gunung"), 905., 170., 4.2, 1., 1.1, 0x55389a, 0xe58fc0), (n("Hills", "Bukit"), 1010., 70., 3.0, 0., 0.4, 0x35246f, 0x9a62c0)] {
            layer_baru(&mut b, nm, "normal", 1.0, false); b.go("", move |a| { isi(a, bukit(y, t, f, j, s), c); if j == 0. { let mut r = Rng(31); for i in 0..34 { let x = 20. + i as f32 * 57. + r.s() * 20.; cemara(a, x, 1030. + r.f() * 40., 90. + r.f() * 110., 0x2a1c5e); } } });
            layer_baru(&mut b, n("Mist", "Kabut"), "screen", 0.55, true); for k in 0..2 { let yy = y as f64 + 95. + k as f64 * 30.; gores(&mut b, 13, 210., hex(kabut), garis(20., yy, 1900., yy, 20., 0.9)); }
        }
        // depan
        layer_baru(&mut b, n("Foreground", "Depan"), "normal", 1.0, false); b.go("", |a| { isi(a, bukit(1165., 60., 1.5, 0., 0.5), 0x120c36); for (x, h) in [(150., 560.), (300., 400.), (50., 420.), (1840., 480.), (1730., 330.)] { cemara(a, x, 1190., h, 0x120c36); } });
        layer_baru(&mut b, n("Grass", "Rumput"), "normal", 1.0, false);
        for (y, s, c) in [(1165., 62., 0x1d1450), (1215., 80., 0x2b2070), (1270., 100., 0x3b2f8f), (1312., 120., 0x2a1f6b)] { gores(&mut b, 25, s, hex(c), garis(10., y, 1910., y - 8., 16., 0.9)); }
        layer_baru(&mut b, n("Cat", "Kucing"), "normal", 1.0, false);
        b.go("", |a| { let e = |x: f32, y: f32, rx: f32, ry: f32| raster::shape(raster::Shape::Ellipse, [x - rx, y - ry], [x + rx, y + ry], 0., 0); let c = 0x0b0726; let x = 1235.;
            isi(a, e(x, 1090., 72., 92.), c); isi(a, e(x, 1035., 50., 70.), c); isi(a, e(x, 950., 56., 47.), c); isi(a, e(x, 1150., 84., 40.), c);
            for s in [-1f32, 1.] { isi(a, raster::polygon(&[[x + s * 54., 945.], [x + s * 50., 872.], [x + s * 8., 912.]], true), c); }
            let ekor: Vec<[f32; 2]> = (0..=40).map(|i| { let t = i as f32 / 40.; [x + 60. + (t * 2.6).sin() * 95., 1165. - t * 150. + (t * 5.).sin() * 14.] }).collect(); let m = raster::stroke(&raster::polygon(&ekor, false).unwrap(), 24., W, H); a.e.apply_mask_color(&m, hex(c), false, 1.0, ""); });
        layer_baru(&mut b, n("Rim light", "Cahaya tepi"), "normal", 0.95, false);
        let busur = |cx: f64, cy: f64, rx: f64, ry: f64, a0: f64, a1: f64| (0..=30).map(|k| { let t = k as f64 / 30.; let a = (a0 + (a1 - a0) * t).to_radians(); (cx + rx * a.cos(), cy + ry * a.sin(), (t * 3.14).sin() as f32 * 0.9 + 0.05) }).collect::<P>();
        for p in [busur(1235., 950., 53., 44., -62., 40.), busur(1235., 1085., 69., 90., -50., 20.), busur(1235., 950., 53., 44., 242., 150.), busur(1235., 1085., 69., 90., 230., 165.)] { gores(&mut b, 1, 7., hex(0xffc9a0), p); }
        layer_baru(&mut b, n("Leaves", "Daun"), "normal", 1.0, false);
        for (x0, y0, x1, y1, s, c) in [(60., 90., 700., 250., 58., 0xff8fa8), (20., 40., 420., 60., 74., 0xffb0a0), (700., 260., 1000., 480., 34., 0xffa7b5), (1500., 760., 1860., 900., 38., 0xff9aa8)] { gores(&mut b, 23, s, hex(c), garis(x0, y0, x1, y1, 30., 0.8)); }
        if l == Lang::En { lepas(&mut b, "lukisan.png", &[]); lepas(&mut b, "kucing.png", &["Cat", "Rim light"]); lepas(&mut b, "daun.png", &["Leaves"]); }
        // 1: kuas dan layer
        b.go("", |a| { let p = Prefs::default(); a.p.brushes = p.brushes; a.set_tool(Tool::Paint(Group::Paint)); a.p.cur.insert(Group::Paint, 9); a.p.main = hex(0xff9f7d); a.toast = None; }); b.idle(30); b.shot(shot("1-draw-en", "1-draw-id"));
        // 2: filter langsung terlihat
        b.go("", |a| { let id = a.e.doc.root[0].id; a.e.doc.active = id; a.run(Cmd::FHsl); if let Some(Dialog::Filter { p, .. }) = &mut a.dialogs { p[0] = -0.09; p[1] = 0.1; } let p = if let Some(Dialog::Filter { p, .. }) = &a.dialogs { *p } else { [0.; 4] }; a.e.update_filter(0, p); }); b.idle(20); b.shot(shot("2-filter-en", "2-filter-id")); b.go("", |_| ZOOM.with(|z| z.set(2.2))); b.idle(12); b.shot(shot("dialog-en", "dialog-id")); b.go("", |_| ZOOM.with(|z| z.set(1.0))); b.idle(12); b.go("", |a| { a.e.end_filter(false, ""); a.dialogs = None; });
        // 3: simetri
        b.go("", move |a| { a.e.new_doc(1500, 1500, 300, hex(0x17123f), true); a.after_open(); a.name = nama(l, "Mandala", "Mandala").into(); a.sym.mode = SymMode::Radial; a.sym.n = 12; }); b.idle(2);
        let jari = |x: f64, d: f64, lb: f64, k: f64| (0..=40).map(|i| { let t = i as f64 / 40.; (750. + x + d * t, 750. - (t * 3.14).sin() * lb * k, ((t * 3.14).sin() as f32).max(0.08)) }).collect::<P>();
        for (i, s, c, x, d, lb) in [(8, 46., 0x4538f5, 60., 250., 70.), (8, 34., 0x7b5cff, 230., 260., 95.), (1, 20., 0xff8fa8, 90., 420., 40.), (8, 26., 0xffb36b, 420., 190., 60.), (1, 16., 0xffe9c4, 300., 340., 120.), (0, 9., 0x7fe3e0, 120., 520., 150.), (8, 18., 0xff6f91, 610., 70., 26.)] { for k in [1., -1.] { gores(&mut b, i, s, hex(c), jari(x, d, lb, k)); } }
        if l == Lang::En { lepas(&mut b, "mandala.png", &[]); }
        let _ = r.f(); b.go("", |a| { a.p.brushes = Prefs::default().brushes; a.toast = None; }); b.idle(20); b.shot(shot("3-symmetry-en", "3-symmetry-id")); b.go("", |a| a.sym.mode = SymMode::Off);
        // 4: contoh semua jenis kuas
        b.go("", move |a| { a.e.new_doc(1500, 1050, 300, hex(0xfbf6ee), true); a.after_open(); a.name = nama(l, "Brush test", "Uji kuas").into(); }); b.idle(2);
        for (k, (i, s, c)) in [(1, 26., 0x2b2070), (3, 40., 0x4538f5), (5, 14., 0x3a3a3a), (6, 60., 0x55389a), (7, 46., 0xffa24d), (8, 52., 0xe8456b), (9, 62., 0x2f8fd6), (10, 80., 0x3bb58f), (11, 60., 0xb0522d), (12, 52., 0xd95f9e), (13, 120., 0x7b5cff), (15, 80., 0xe8456b), (23, 60., 0x4aa35a), (24, 50., 0xf0a72b), (25, 90., 0x3f9a52)].into_iter().enumerate() { let (x, y) = (90. + (k % 3) as f64 * 470., 140. + (k / 3) as f64 * 200.); gores(&mut b, i, s, hex(c), (0..=40).map(|j| { let t = j as f64 / 40.; (x + t * 370., y - (t * 6.28).sin() * 42., ((t * 3.14).sin() as f32).max(0.06)) }).collect()); }
        b.go("", |a| { a.p.brushes = Prefs::default().brushes; a.toast = None; }); b.idle(20); b.shot(shot("4-brushes-en", "4-brushes-id"));
    }
    // goresan besar untuk hiasan
    for (f, i, s, c) in [("gores-minyak.png", 9, 210., 0xe8456b), ("gores-kering.png", 11, 190., 0x4538f5), ("gores-air.png", 10, 230., 0x3bb58f), ("gores-tinta.png", 1, 90., 0x1d1650), ("gores-kapur.png", 12, 170., 0xffa24d), ("gores-rumput.png", 25, 230., 0x3f9a52), ("gores-daun.png", 23, 150., 0xff8fa8)] {
        b.go("", |a| { a.e.new_doc(2200, 700, 300, [1.0; 3], false); a.after_open(); }); b.idle(2); gores(&mut b, i, s, hex(c), (0..=60).map(|j| { let t = j as f64 / 60.; (180. + t * 1840., 370. - (t * 6.28).sin() * 150., ((t * 3.14).sin() as f32 * 0.9 + 0.1).min(1.)) }).collect()); lepas(&mut b, f, &[]);
    }
    b.go("", |a| { a.e.changed = false; a.p = files::load_prefs(); }); b.0
}
