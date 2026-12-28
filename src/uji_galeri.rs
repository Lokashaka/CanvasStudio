//! Uji semua add-on di folder addons/ lewat jendela sungguhan: setiap pilihan, nilai terkecil dan terbesar, berbagai ukuran kanvas, seleksi, dan papan tulis.
//! CANVASSTUDIO_GALERI=<gambar latar> cargo run --features selftest. Hasil tiap pilihan disimpan sebagai gambar di folder CANVASSTUDIO_SHOTS.
//! Bila isinya file .json, file itu dibaca sebagai langkah-langkah untuk merakit gambar sampul galeri.
use super::*;
use crate::addon::{Pack, Page};
use serde_json::{json, Map, Value};
use std::time::Instant;

type Isi = Map<String, Value>;
struct Kasus { id: String, cmd: usize, n: String, v: Isi, pilihan: bool }
thread_local! { static AWAL: std::cell::Cell<(usize, i32, i32, u32)> = const { std::cell::Cell::new((0, 0, 0, 0)) }; static MULAI: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) }; static LAMA: RefCell<Vec<(u128, String)>> = const { RefCell::new(vec![]) }; }
/// Penolakan yang memang diminta skripnya, dengan pesan yang jelas untuk pengguna. Tidak boleh terjadi pada nilai bawaan.
const TOLAK: &[&str] = &["cells are too small", "tone is too fine", "frame would cover", "The panels do not fit"];
const TOLAK_PAPAN: &[&str] = &["does not work on the whiteboard"];

fn wait() { WAIT.with(|w| w.set(true)); }
fn semua() -> Vec<(String, Value)> {
    let mut v: Vec<_> = std::fs::read_dir("addons").unwrap().flatten().map(|d| d.path()).filter(|p| p.join("addon.json").exists()).map(|p| (p.file_name().unwrap().to_string_lossy().to_string(), serde_json::from_slice(&std::fs::read(p.join("addon.json")).unwrap()).unwrap())).collect(); v.sort_by(|a: &(String, Value), b| a.0.cmp(&b.0)); v
}
fn paket(id: &str) -> Pack { let d = PathBuf::from("addons").join(id); Pack::of(["addon.json", "main.rhai"].map(|n| (n.to_string(), std::fs::read(d.join(n)).unwrap())).into()).unwrap() }
/// Nilai seperti yang dikirim dialog: `ujung` 0 bawaan, 1 terkecil, 2 terbesar.
fn nilai(i: &Value, ujung: u8) -> Value {
    match i["type"].as_str().unwrap_or("number") {
        "number" => { let k = ["default", "min", "max"][ujung as usize]; let n = i[k].as_f64().unwrap_or(if ujung == 2 { 100.0 } else { 0.0 }); if n.fract() == 0.0 { json!(n as i64) } else { json!(n) } }
        "check" => json!(i["default"].as_bool().unwrap_or(false)), "color" => json!(i["default"].as_str().unwrap_or("#D94F2B")), "text" => json!(i["default"].as_str().unwrap_or("")),
        _ => json!(i["default"].as_str().unwrap_or("")),
    }
}
fn kasus(lengkap: bool) -> Vec<Kasus> {
    let mut o = vec![];
    for (id, m) in semua() { for (cmd, c) in m["commands"].as_array().unwrap().iter().enumerate() {
        let kosong = vec![]; let inp = c["inputs"].as_array().unwrap_or(&kosong); let isi = |u: u8| -> Isi { inp.iter().map(|i| (i["key"].as_str().unwrap().to_string(), nilai(i, u))).collect() }; let nama = c["id"].as_str().unwrap();
        let mut add = |n: String, v: Isi, pilihan: bool| o.push(Kasus { id: id.clone(), cmd, n: format!("{id}-{nama}-{n}"), v, pilihan });
        add("bawaan".into(), isi(0), false); if lengkap { add("terkecil".into(), isi(1), false); add("terbesar".into(), isi(2), false); }
        for i in inp { let k = i["key"].as_str().unwrap(); let mut ubah = |n: String, u: u8, x: Value, p: bool| { let mut v = isi(u); v.insert(k.into(), x); add(n, v, p); }; match i["type"].as_str().unwrap_or("number") {
            "choice" => for x in i["options"].as_array().unwrap() { let x = x["value"].as_str().or(x.as_str()).unwrap(); ubah(format!("{k}-{x}"), 0, json!(x), true); if lengkap { ubah(format!("{k}-{x}-terkecil"), 1, json!(x), false); ubah(format!("{k}-{x}-terbesar"), 2, json!(x), false); } },
            "check" => { let x = json!(!i["default"].as_bool().unwrap_or(false)); ubah(format!("{k}-dibalik"), 0, x.clone(), true); if lengkap { ubah(format!("{k}-dibalik-terbesar"), 2, x, false); } }
            "number" if lengkap => for u in [1, 2] { ubah(format!("{k}-{}", ["", "terkecil", "terbesar"][u as usize]), 0, nilai(i, u), false); },
            "text" if lengkap => for (n, t) in [("aneh", "<b>&\"Ünïcode\" 日本 {x} ${1}"), ("panjang", "Ini kalimat yang cukup panjang untuk dibungkus menjadi beberapa baris di dalam balon dialog, supaya ukurannya tetap muat."), ("satu", "I"), ("spasi", "   a  b ")] { ubah(format!("{k}-{n}"), 0, json!(t), n == "panjang"); },
            _ => {}
        } }
    } } o
}
fn jumlah(a: &App) -> usize { fn n(l: &[Layer]) -> usize { l.iter().map(|x| 1 + n(&x.children)).sum() } n(&a.e.doc.root) }
fn simpan(a: &mut App, n: &str) { let (w, h) = (a.e.doc.w as u32, a.e.doc.h as u32); let mut p = img(a); for c in p.chunks_exact_mut(4) { let f = c[3] as u32; for v in &mut c[..3] { *v = (*v as u32 * f / 255 + 255 - f).min(255) as u8; } c[3] = 255; } image::RgbaImage::from_raw(w, h, p).unwrap().save(dir().join(format!("{n}.png"))).unwrap(); }
/// Kanvas baru dengan gambar di tengah layer dan ruang kosong di sekitarnya.
fn kanvas(b: &mut B, w: i32, h: i32, sel: bool) {
    b.go("", move |a| { a.dialogs = None; a.e.new_doc(w, h, 300, [1.0; 3], true); a.after_open(); a.toast = None; let _ = a.addon_start("latar".into(), "Uji".into(), format!("ellipse(#{{x: {w} * 0.3, y: {h} * 0.3, w: {w} * 0.4, h: {h} * 0.4, fill: \"#3FA7A0\"}}); {}", if sel { format!("select(#{{shape: \"rect\", x: {w} / 8, y: {h} / 8, w: {w} / 2, h: {h} / 2}});") } else { String::new() }), None, None); wait(); });
}
/// Jalankan satu kasus: selesai tanpa galat, ada yang berubah, dan satu undo mengembalikan semuanya.
fn jalan(b: &mut B, tempat: &str, k: Kasus, dialog: bool, foto: bool) {
    let n = format!("{tempat}: {}", k.n); let papan = tempat == "papan"; let bawaan = k.n.ends_with("-bawaan"); let berkas = k.n.clone(); let n2 = n.clone();
    b.go(&n, move |a| { ck(a.dialogs.is_none(), "dialog sebelumnya tertutup"); let p = img(a); PARK.with(|x| *x.borrow_mut() = vec![p]); AWAL.with(|x| x.set((jumlah(a), a.e.doc.w, a.e.doc.h, a.e.doc.active))); if dialog { a.addon_pick(&k.id, k.cmd); ck(matches!(a.dialogs, Some(Dialog::Addon(Page::Inputs { .. }))), "dialog isian terbuka"); } else { MULAI.with(|m| m.set(Some(Instant::now()))); a.addon_go(&k.id, k.cmd, k.v); wait(); } });
    if dialog { b.key(Key::Enter, Modifiers::NONE); b.go(&n, |_| wait()); }
    b.go(&n, move |a| {
        if let Some(t) = MULAI.with(|m| m.take()) { LAMA.with(|l| l.borrow_mut().push((t.elapsed().as_millis(), n2.clone()))); } let (l, w, h, act) = AWAL.with(|x| x.get()); let sama = |a: &mut App| { let p = img(a); PARK.with(|x| x.borrow()[0] == p) };
        if let Some(Dialog::Addon(Page::Fail { text, .. })) = &a.dialogs { let t = text.clone(); let boleh = if papan { TOLAK_PAPAN.iter().chain(TOLAK).any(|s| t.contains(s)) } else { (!bawaan || n2.starts_with("kecil") || n2.starts_with("lebar") || n2.starts_with("tinggi")) && TOLAK.iter().any(|s| t.contains(s)) }; ck(boleh, format!("galat: {t}")); if boleh { println!("    ditolak dengan pesan  {n2}"); } a.dialogs = None; ck(sama(a) && jumlah(a) == l, "galat tidak berbekas"); return; }
        ck(a.dialogs.is_none() && a.addon.run.is_none(), "selesai"); ck(!sama(a) || jumlah(a) > l, "menggambar sesuatu"); if foto { simpan(a, &berkas); } let edit = a.e.can_undo(); ck(edit, "tercatat di riwayat"); a.run(Cmd::Undo); ck((a.e.doc.w, a.e.doc.h) == (w, h) && jumlah(a) == l && a.e.doc.active == act && sama(a), "satu undo mengembalikan semuanya"); a.toast = None;
    });
}

/// Rakit gambar sampul galeri dari daftar langkah JSON: open, script, run (id, cmd, v), dan save.
fn sampul(b: &mut B, daftar: PathBuf) {
    let v: Vec<Value> = serde_json::from_slice(&std::fs::read(daftar).unwrap()).unwrap();
    for x in v { let n = x.to_string().chars().take(60).collect::<String>(); let s = |k: &str| x[k].as_str().map(str::to_string);
        if let Some(p) = s("open") { b.go(&n, move |a| { a.e.changed = false; a.open_path(p.into()); wait(); }); b.idle(4); }
        if let Some(c) = s("script") { b.go(&n, move |a| { if let Err(e) = a.addon_start("sampul".into(), "Uji".into(), c, None, None) { ck(false, e); } wait(); }); }
        if let Some(id) = s("run") { let k = kasus(false).into_iter().find(|k| k.id == id && k.cmd as u64 == x["cmd"].as_u64().unwrap_or(0)).unwrap(); let mut isi = k.v; for (a, c) in x["v"].as_object().unwrap() { assert!(isi.insert(a.clone(), c.clone()).is_some(), "{a}"); } b.go(&n, move |a| { a.addon_go(&id, k.cmd, isi); wait(); }); }
        b.go(&n, |a| { if let Some(Dialog::Addon(Page::Fail { text, .. })) = &a.dialogs { ck(false, text.clone()); a.dialogs = None; } });
        if let Some(f) = s("save") { b.go(&n, move |a| simpan(a, &f)); } }
}
pub(super) fn script(b: &mut B, latar: PathBuf) {
    b.go("pasang", |a| { let _ = std::fs::remove_dir_all(files::data_dir().join("addons")); a.p = Prefs::default(); lang::set(Lang::En); a.addon_scan(); let v = semua(); for (id, _) in &v { a.addon_install(&paket(id)); } ck(a.addon.list.len() == v.len() && v.len() >= 15, format!("{} dari {} add-on terpasang", a.addon.list.len(), v.len())); a.p.main = [0.85, 0.31, 0.17]; a.toast = None; });
    if latar.extension().is_some_and(|e| e == "json") { return sampul(b, latar); }
    // CANVASSTUDIO_BAGIAN memilih bagian, supaya beberapa jendela bisa menguji berbarengan.
    let pilih = std::env::var("CANVASSTUDIO_BAGIAN").unwrap_or_default(); let ada = |n: &str| pilih.is_empty() || pilih.split(',').any(|x| x == n);
    // Nilai bawaan lewat dialog, seperti pengguna.
    if ada("dialog") { for l in [Lang::En, Lang::Id] { b.go("", move |a| { a.p.lang = l; lang::set(l); }); kanvas(b, 1000, 700, false); for k in kasus(false).into_iter().filter(|k| k.n.ends_with("-bawaan")) { jalan(b, if l == Lang::En { "dialog" } else { "dialog Indonesia" }, k, true, false); } } }
    b.go("", |a| { a.p.lang = Lang::En; lang::set(Lang::En); });
    // Semua pilihan dan nilai ujung.
    for (i, n) in ["lengkap1", "lengkap2", "lengkap3"].iter().enumerate() { if ada(n) { kanvas(b, 1000, 700, false); for k in kasus(true).into_iter().skip(i).step_by(3) { jalan(b, "lengkap", k, false, false); } } }
    if ada("seleksi") { kanvas(b, 1000, 700, true); for k in kasus(false) { jalan(b, "seleksi", k, false, false); } }
    for (n, w, h) in [("kecil", 64, 64), ("lebar", 3000, 200), ("tinggi", 200, 3000), ("besar", 6000, 4000)] { if !ada(n) { continue; } kanvas(b, w, h, false); for k in kasus(false).into_iter().filter(|k| n != "besar" || k.n.ends_with("-bawaan")) { jalan(b, n, k, false, false); } }
    // Gambar contoh di atas gambar sungguhan.
    if ada("gambar") { b.go("", move |a| { a.e.changed = false; a.open_path(latar); wait(); }); b.idle(6); b.go("", |a| { ck(a.e.doc.w > 600, "gambar latar terbuka"); a.toast = None; }); let (stiker, lain): (Vec<_>, Vec<_>) = kasus(false).into_iter().filter(|k| k.pilihan || k.n.ends_with("-bawaan")).partition(|k| k.id == "sticker-outline"); for k in lain { jalan(b, "gambar", k, false, true); }
        // Garis stiker butuh gambar yang di sekitarnya kosong.
        b.go("", |a| { let _ = a.addon_start("bintang".into(), "Uji".into(), "let p = []; for i in 0..10 { let r = if i % 2 == 0 { 260 } else { 120 }; let t = i * PI() / 5 - PI() / 2; p.push([canvas().width / 2 + cos(t) * r, canvas().height / 2 + sin(t) * r]); } add_layer(#{}); polygon(#{points: p, fill: \"#FFC93C\"});".into(), None, None); wait(); }); for k in stiker { jalan(b, "gambar", k, false, true); } }
    // Papan tulis.
    if ada("papan") { b.go("", |a| { a.e.changed = false; a.board_toggle(); }); b.idle(4); b.go("", |a| { a.e.page_go(0); a.run(Cmd::Clear); let _ = a.addon_start("latar".into(), "Uji".into(), "ellipse(#{x: 300, y: 300, w: 300, h: 200, fill: \"#3FA7A0\"});".into(), None, None); wait(); }); for k in kasus(false) { jalan(b, "papan", k, false, false); } }
    b.go("", |_| LAMA.with(|l| { let mut l = l.borrow_mut(); if l.is_empty() { return; } l.sort(); println!("    {} jalan, median {} ms; paling lama:", l.len(), l[l.len() / 2].0); for (t, n) in l.iter().rev().take(12) { println!("    {t:6} ms  {n}"); } ck(l.last().unwrap().0 < 15_000, "tidak ada yang lebih dari 15 detik"); }));
}
