//! Gambar untuk panduan add-on di situs: CANVASSTUDIO_PERAGA=1 CANVASSTUDIO_PANDUAN=<gambar latar> cargo run --features selftest.
//! Letak tombolnya ikut ditulis ke kotak-<bahasa>.json, supaya penanda langkah bisa dipasang tanpa mengira-ngira.
use super::*;
use crate::addon::{Pack, Page};
use serde_json::json;

thread_local! { static CATAT: RefCell<serde_json::Map<String, serde_json::Value>> = RefCell::default(); }
fn cari(teks: &str) -> Option<Rect> { KOTAK.with(|k| k.borrow().iter().rev().find(|x| x.0 == teks).map(|x| x.1)) }
fn baca(b: &mut B) { b.go("", |_| { KOTAK.with(|k| k.borrow_mut().clear()); SCAN.with(|s| s.set(true)); }); b.idle(3); b.go("", |_| SCAN.with(|s| s.set(false))); }
/// Tangkap jendela, lalu catat letak teks yang disebut.
fn foto(b: &mut B, l: Lang, nama: &'static str, teks: &'static [&'static str]) {
    b.idle(12); baca(b); let kode = if l == Lang::En { "en" } else { "id" }; let file: &'static str = Box::leak(format!("{nama}-{kode}").into_boxed_str());
    b.go(nama, move |a| { let k: serde_json::Map<_, _> = teks.iter().map(|t| { let r = cari(lang::tl(t)).or_else(|| cari(t)); ck(r.is_some(), format!("{file}: \"{t}\" terlihat")); let r = r.unwrap_or(Rect::ZERO); let p = a.ppp; (t.to_string(), json!([r.min.x * p, r.min.y * p, r.max.x * p, r.max.y * p])) }).collect(); CATAT.with(|c| c.borrow_mut().insert(file.into(), k.into())); }); b.shot(file);
}
fn klik(b: &mut B, teks: &'static str) { baca(b); b.ev(teks, move |_, e| { let r = cari(lang::tl(teks)).or_else(|| cari(teks)); ck(r.is_some(), format!("\"{teks}\" bisa diklik")); if let Some(r) = r { let p = r.center(); e.push(Event::PointerMoved(p)); e.push(btn(p, true, Modifiers::NONE)); e.push(btn(p, false, Modifiers::NONE)); } }); b.idle(6); }
fn diam(b: &mut B) { b.ev("", |_, e| e.push(Event::PointerMoved(pos2(640.0, 700.0)))); b.go("", |a| a.toast = None); }
fn paket(id: &str) -> Pack { let d = PathBuf::from("addons").join(id); Pack::of(["addon.json", "main.rhai"].map(|n| (n.to_string(), std::fs::read(d.join(n)).unwrap())).into()).unwrap() }

pub(super) fn script(latar: PathBuf) -> std::collections::VecDeque<(String, Step)> {
    let mut b = B(Default::default()); b.idle(20); b.go("", |_| ZOOM.with(|z| z.set(1.5))); b.idle(6);
    for l in [Lang::En, Lang::Id] {
        let g = latar.clone(); b.go("", move |a| { let _ = std::fs::remove_dir_all(files::data_dir().join("addons")); a.dialogs = None; a.p = Prefs { lang: l, ..Default::default() }; lang::set(l); a.addon_scan(); a.open_path(g); }); b.go("", |_| wait()); b.idle(10); diam(&mut b);
        // memasang
        klik(&mut b, "Add-on"); foto(&mut b, l, "menu", &["Add-on", "Kelola add-on…"]);
        klik(&mut b, "Kelola add-on…"); diam(&mut b); foto(&mut b, l, "kelola", &["Pasang dari file…", "Buka folder", "Muat ulang"]);
        b.go("", |a| a.dialogs = Some(Dialog::Addon(Page::Install(Box::new(paket("palette-strip")))))); foto(&mut b, l, "pasang", &["Pasang"]);
        klik(&mut b, "Pasang"); diam(&mut b); foto(&mut b, l, "terpasang", &["Tutup"]);
        // memakai
        b.go("", |a| a.dialogs = None); b.idle(4); klik(&mut b, "Add-on"); foto(&mut b, l, "perintah", &["Add-on"]);
        b.key(Key::Escape, Modifiers::NONE); b.go("", |a| { a.dialogs = None; a.addon_pick("palette-strip", 0); }); foto(&mut b, l, "isian", &["Jalankan"]);
        klik(&mut b, "Jalankan"); b.go("", |_| wait()); b.idle(4); diam(&mut b); foto(&mut b, l, "hasil", &[]);
        // membuat sendiri
        b.go("", move |a| { let d = files::data_dir().join("addons"); let _ = std::fs::remove_dir_all(&d); let d = d.join("my-dots"); std::fs::create_dir_all(&d).unwrap(); let (n, k, t, j, w) = if l == Lang::En { ("Scatter dots", "Your name", "Scatters dots over the page.", "How many", "Color") } else { ("Tebar titik", "Namamu", "Menebar titik di halaman.", "Jumlah", "Warna") };
            std::fs::write(d.join("addon.json"), json!({ "id": "my-dots", "name": "My dots", "version": "1.0.0", "author": k, "description": t, "api": 1, "commands": [{ "id": "dots", "name": n, "inputs": [{ "key": "count", "label": j, "type": "number", "min": 1, "max": 200, "default": 40 }, { "key": "color", "label": w, "type": "color", "default": "#ff8800" }] }] }).to_string()).unwrap();
            std::fs::write(d.join("main.rhai"), "fn dots(input) { let c = canvas(); add_layer(#{ name: \"Dots\" }); for i in 0..input.count { let size = rand(10, 60); ellipse(#{ x: rand(0, c.width), y: rand(0, c.height), w: size, h: size, fill: input.color }); } }").unwrap();
            a.dialogs = None; a.e.new_doc(1200, 800, 300, [1.0; 3], true); a.after_open(); a.addon_scan(); a.dialogs = Some(Dialog::Addon(Page::List)); });
        diam(&mut b); foto(&mut b, l, "buatan", &["Buka folder", "Muat ulang"]);
        b.go("", |a| a.dialogs = None); b.idle(4); klik(&mut b, "Add-on"); foto(&mut b, l, "buatan-menu", &["Add-on"]);
        b.key(Key::Escape, Modifiers::NONE); b.go("", |a| { a.dialogs = None; a.addon_pick("my-dots", 0); }); foto(&mut b, l, "buatan-isian", &["Jalankan"]);
        klik(&mut b, "Jalankan"); b.go("", |_| wait()); b.idle(4); diam(&mut b); foto(&mut b, l, "buatan-hasil", &[]);
        b.go("", move |_| { let t = serde_json::to_string_pretty(&CATAT.with(|c| std::mem::take(&mut *c.borrow_mut()))).unwrap(); std::fs::write(dir().join(if l == Lang::En { "kotak-en.json" } else { "kotak-id.json" }), t).unwrap(); });
    }
    b.0
}
fn wait() { WAIT.with(|w| w.set(true)); }
