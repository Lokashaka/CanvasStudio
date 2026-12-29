//! Buka, simpan, impor, ekspor, autosave, dan pengaturan. Pekerjaan berat berjalan di thread terpisah.
use crate::app::{App, Next, Prefs};
use crate::engine::{Doc, Layer};
use crate::gl::T;
use crate::io::{self, Blob, Data, RawDoc, RawLayer};
use crate::lang::{tf, tl};
use crate::{formats, pixels};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc};

type Packed = (crate::gl::Rect, Arc<Vec<u8>>);
pub enum Done { Saved { path: PathBuf, auto: bool, edits: usize, res: Result<(), String>, cache: Vec<(u64, Packed)> }, Exported(PathBuf, Result<(), String>) }
pub struct Jobs { tx: mpsc::Sender<Done>, rx: mpsc::Receiver<Done>, pub running: usize, cache: HashMap<u64, Packed>, pub after: Option<Next> }
impl Default for Jobs { fn default() -> Self { let (tx, rx) = mpsc::channel(); Jobs { tx, rx, running: 0, cache: Default::default(), after: None } } }

pub fn data_dir() -> PathBuf { let d = std::env::var_os("CANVASSTUDIO_DATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("CanvasStudio")); let _ = std::fs::create_dir_all(&d); d }
pub fn autosave_path() -> PathBuf { data_dir().join("autosave.cstudio") }
pub fn board_path() -> PathBuf { data_dir().join("papan.cstudio") }
/// Halaman canvasstudio.art dalam bahasa yang sedang dipakai.
pub fn open_site(path: &str) { open_web(&format!("https://canvasstudio.art{}{path}", if crate::lang::is_id() { "/id" } else { "" })); }
/// Buka halaman web di browser bawaan. Di selftest alamatnya hanya dicatat.
#[cfg(not(feature = "selftest"))] pub fn open_web(url: &str) { let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>(); unsafe { windows_sys::Win32::UI::Shell::ShellExecuteW(std::ptr::null_mut(), w("open").as_ptr(), w(url).as_ptr(), std::ptr::null(), std::ptr::null(), 1); } }
#[cfg(feature = "selftest")] pub fn open_web(url: &str) { WEB.with(|w| *w.borrow_mut() = url.into()); }
#[cfg(feature = "selftest")] thread_local! { pub static WEB: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
pub fn load_prefs() -> Prefs { std::fs::read(data_dir().join("pengaturan.json")).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default() }
pub fn save_prefs(p: &Prefs) { if let Ok(d) = serde_json::to_vec_pretty(p) { let _ = io::write_atomic(&data_dir().join("pengaturan.json"), &d); } }
fn ext(p: &Path) -> String { p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default() }

impl App {
    fn blob(&self, t: &T, revs: &mut Vec<u64>) -> Blob {
        revs.push(t.rev.get()); if let Some((rect, d)) = self.jobs.cache.get(&t.rev.get()) { return Blob { rect: *rect, data: Data::Packed(d.clone()) }; }
        let p = self.e.glx.read(t, t.full()); let r = pixels::alpha_box(&p, t.w, t.h).unwrap_or([0; 4]); if r == t.full() { return Blob { rect: r, data: Data::Raw(p) }; } let mut o = Vec::with_capacity(((r[2] - r[0]) * (r[3] - r[1]) * 4) as usize); for y in r[1]..r[3] { let s = ((y * t.w + r[0]) * 4) as usize; o.extend_from_slice(&p[s..s + ((r[2] - r[0]) * 4) as usize]); } Blob { rect: r, data: Data::Raw(o) }
    }
    fn raw(&self) -> (RawDoc, Vec<u64>) {
        let mut revs = vec![]; fn conv(a: &App, l: &[Layer], r: &mut Vec<u64>) -> Vec<RawLayer> { l.iter().map(|l| RawLayer { p: l.p.clone(), tex: l.tex.as_ref().map(|t| a.blob(t, r)), mask: l.mask.as_ref().map(|t| a.blob(t, r)), children: conv(a, &l.children, r) }).collect() }
        let d = &self.e.doc; let layers = conv(self, &d.root, &mut revs); (RawDoc { w: d.w, h: d.h, dpi: d.dpi, paper: d.paper, paper_on: d.paper_on, active: d.active, layers }, revs)
    }
    pub fn write_doc(&mut self, path: PathBuf, auto: bool) {
        let (mut d, revs) = self.raw(); self.e.glx.restore(); let tx = self.jobs.tx.clone(); self.jobs.running += 1; let edits = self.e.edits;
        std::thread::spawn(move || { let mut cache = vec![]; let mut it = revs.into_iter(); fn f(l: &mut [RawLayer], it: &mut dyn Iterator<Item = u64>, c: &mut Vec<(u64, Packed)>) { for l in l { for b in [&mut l.tex, &mut l.mask].into_iter().flatten() { let rev = it.next().unwrap(); if let Data::Raw(r) = &b.data { b.data = Data::Packed(Arc::new(io::pack(r))); } if let Data::Packed(p) = &b.data { c.push((rev, (b.rect, p.clone()))); } } f(&mut l.children, it, c); } } f(&mut d.layers, &mut it, &mut cache);
            let res = io::encode(&d).and_then(|b| io::write_atomic(&path, &b)); let _ = tx.send(Done::Saved { path, auto, edits, res, cache }); });
    }
    pub fn save(&mut self, ask: bool) {
        let p = match (&self.path, ask) { (Some(p), false) if ext(p) == "cstudio" => p.clone(), _ => match rfd::FileDialog::new().set_title(tl("Simpan gambar")).add_filter(tl("Dokumen CanvasStudio"), &["cstudio"]).set_file_name(format!("{}.cstudio", self.name)).save_file() { Some(p) => if ext(&p) == "cstudio" { p } else { p.with_extension("cstudio") }, None => { self.jobs.after = None; return } } }; self.write_doc(p, false);
    }
    pub fn autosave(&mut self) { if self.board.is_some() { if self.last_auto.elapsed().as_secs() > 60 && self.jobs.running == 0 && !self.e.busy() { self.last_auto = std::time::Instant::now(); self.board_save(); } return; } if self.p.autosave_min > 0.0 && self.e.edits != self.auto_rev && self.e.changed && !self.e.busy() && self.jobs.running == 0 && self.last_auto.elapsed().as_secs_f32() > self.p.autosave_min * 60.0 { self.auto_rev = self.e.edits; self.last_auto = std::time::Instant::now(); self.write_doc(autosave_path(), true); } }
    pub fn poll_jobs(&mut self) {
        while let Ok(d) = self.jobs.rx.try_recv() { self.jobs.running -= 1; match d {
            Done::Saved { path, auto, edits, res, cache } => { self.jobs.cache = cache.into_iter().collect(); match res { Err(m) => { self.jobs.after = None; self.say(tf("Gagal menyimpan: {0}", &[&m])); } Ok(()) if auto => {} Ok(()) => { if edits == self.e.edits { self.e.changed = false; } self.set_path(path); let _ = std::fs::remove_file(autosave_path()); self.say(tl("Tersimpan.")); if let Some(n) = self.jobs.after.take() { self.proceed(n); } } } }
            Done::Exported(p, r) => match r { Ok(()) => self.say(tf("Diekspor ke {0}", &[&p.file_name().unwrap_or_default().to_string_lossy()])), Err(m) => self.say(tf("Gagal mengekspor: {0}", &[&m])) },
        } }
    }
    pub fn set_path(&mut self, p: PathBuf) { self.name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| tl("Tanpa judul").into()); self.p.recent.retain(|x| *x != p); self.p.recent.insert(0, p.clone()); self.p.recent.truncate(8); self.path = Some(p); save_prefs(&self.prefs_out()); }
    pub fn open_dialog(&mut self) { if let Some(p) = picker(tl("Buka gambar")).pick_file() { self.open_path(p); } }
    pub fn import_dialog(&mut self) { if let Some(v) = picker(tl("Impor sebagai layer")).pick_files() { for p in v { self.import(&p); } } }
    pub fn load_raw(&mut self, d: RawDoc) -> Result<(), String> {
        if d.w.max(d.h) > self.e.glx.max_tex { return Err(tl("Ukuran gambar melebihi kemampuan kartu grafis.").into()); }
        let root = conv(self, d.layers, d.w, d.h); self.e.open_doc(Doc { w: d.w, h: d.h, dpi: d.dpi, paper: d.paper, paper_on: d.paper_on, root, active: d.active, sel: None }); self.jobs.cache.clear(); self.after_open(); Ok(())
    }
    pub fn open_path(&mut self, p: PathBuf) {
        match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|d| formats::decode(&d, &p, None)).and_then(|l| self.load_raw(l.doc).map(|_| l.note)) { Ok(note) => { self.set_path(p); if let Some(n) = note { self.say(n); } } Err(m) => { self.p.recent.retain(|x| *x != p); self.say(tf("Gagal membuka: {0}", &[&m])); } }
    }
    pub fn recover(&mut self) { match std::fs::read(autosave_path()).map_err(|e| e.to_string()).and_then(|d| io::decode(&d)).and_then(|d| self.load_raw(d)) { Ok(()) => { self.path = None; self.name = tl("Pemulihan").into(); self.e.changed = true; } Err(m) => self.say(tf("Pemulihan gagal: {0}", &[&m])) } }
    /// Masukkan file ke kanvas ini: satu gambar jadi satu layer, dokumen berlayer atau berhalaman jadi satu folder.
    pub fn import(&mut self, p: &Path) {
        let (dw, dh) = (self.e.doc.w, self.e.doc.h); let l = match std::fs::read(p).map_err(|e| e.to_string()).and_then(|d| formats::decode(&d, p, Some((dw, dh)))) { Ok(l) => l, Err(m) => return self.say(tf("Gagal mengimpor: {0}", &[&m])) };
        let d = l.doc; let k = (dw as f32 / d.w as f32).min(dh as f32 / d.h as f32).min(1.0); let (ox, oy) = (((dw as f32 - d.w as f32 * k) / 2.0).round() as i32, ((dh as f32 - d.h as f32 * k) / 2.0).round() as i32);
        fn place(b: Option<Blob>, k: f32, ox: i32, oy: i32, dw: i32, dh: i32) -> Option<Blob> {
            let b = b?; let none = Some(Blob { rect: [0; 4], data: Data::Raw(vec![]) }); let Data::Raw(mut px) = b.data else { return none }; let r = b.rect; let (w, h) = (r[2] - r[0], r[3] - r[1]); if w < 1 || h < 1 { return none; } let at = |v: i32, o: i32| (v as f32 * k).round() as i32 + o; let (x, y) = (at(r[0], ox), at(r[1], oy)); let (mut nw, mut nh) = (w, h);
            if k < 1.0 { nw = (at(r[2], ox) - x).max(1); nh = (at(r[3], oy) - y).max(1); px = image::imageops::resize(&image::RgbaImage::from_raw(w as u32, h as u32, px)?, nw as u32, nh as u32, image::imageops::FilterType::Triangle).into_raw(); } io::crop(px, [x, y, x + nw, y + nh], dw, dh).or(none)
        }
        fn fix(a: &mut App, l: Vec<RawLayer>, q: (f32, i32, i32, i32, i32)) -> Vec<RawLayer> { l.into_iter().map(|mut l| { l.p.id = a.e.id(); l.p.text = None; l.p.edit_mask = false; let (k, ox, oy, dw, dh) = q; RawLayer { tex: place(l.tex, k, ox, oy, dw, dh), mask: place(l.mask, k, ox, oy, dw, dh), children: fix(a, l.children, q), p: l.p } }).collect() }
        let raw = fix(self, d.layers, (k, ox, oy, dw, dh)); let mut v = conv(self, raw, dw, dh); let name = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let top = if v.len() == 1 && !v[0].group { let mut l = v.pop().unwrap(); l.name = name; l } else { let id = self.e.id(); Layer { p: crate::engine::Props { id, name, group: true, open: false, mode: "through".into(), ..Default::default() } /* tertutup, supaya impor berikutnya tidak masuk ke dalamnya */, children: v, ..Default::default() } };
        self.e.add_tree(top, "Impor"); if let Some(n) = l.note { self.say(n); }
    }
    pub fn export(&mut self, kind: usize, quality: f32, scale: f32, paper: bool, path: Option<PathBuf>) {
        let (name, ex) = [(tl("Gambar PNG"), "png"), (tl("Gambar JPG"), "jpg"), (tl("Gambar WebP"), "webp"), ("Photoshop PSD", "psd")][kind]; let Some(p) = path.or_else(|| rfd::FileDialog::new().set_title(tl("Ekspor")).add_filter(name, &[ex]).set_file_name(format!("{}.{ex}", self.name)).save_file()) else { return }; let p = if ext(&p) == ex { p } else { p.with_extension(ex) };
        let px = self.e.export(paper || kind == 1); let (w, h) = (self.e.doc.w as u32, self.e.doc.h as u32); let raw = (kind == 3).then(|| self.raw().0); let pc = self.e.doc.paper; let tx = self.jobs.tx.clone(); self.jobs.running += 1;
        std::thread::spawn(move || { let r = (|| { let es = |e: image::ImageError| e.to_string(); let mut out = vec![]; if let Some(d) = raw { out = io::write_psd(&d, &px)?; } else {
            let mut i = image::RgbaImage::from_raw(w, h, px).unwrap(); if (scale - 100.0).abs() > 0.5 { let k = scale / 100.0; i = image::imageops::resize(&i, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1), image::imageops::FilterType::Lanczos3); }
            match kind { 1 => { let mut rgb = image::RgbImage::new(i.width(), i.height()); for (d, s) in rgb.pixels_mut().zip(i.pixels()) { let a = s[3] as f32 / 255.0; for k in 0..3 { d[k] = (s[k] as f32 * a + pc[k] * 255.0 * (1.0 - a)).round() as u8; } } image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality as u8).encode_image(&rgb).map_err(es)?; } k => i.write_to(&mut std::io::Cursor::new(&mut out), if k == 2 { image::ImageFormat::WebP } else { image::ImageFormat::Png }).map_err(es)? } } io::write_atomic(&p, &out) })(); let _ = tx.send(Done::Exported(p, r)); });
    }
}
fn tex(a: &App, b: Option<Blob>, w: i32, h: i32) -> Option<T> { let b = b?; let t = a.e.glx.tex(w, h, crate::gl::Fmt::Rgba8); if let Data::Raw(p) = b.data { if !p.is_empty() { a.e.glx.write(&t, &p, b.rect); } } Some(t) }
fn conv(a: &App, l: Vec<RawLayer>, w: i32, h: i32) -> Vec<Layer> { l.into_iter().map(|l| Layer { tex: if l.p.group { None } else { tex(a, l.tex, w, h).or_else(|| Some(a.e.glx.tex(w, h, crate::gl::Fmt::Rgba8))) }, mask: tex(a, l.mask, w, h), children: conv(a, l.children, w, h), p: l.p }).collect() }
fn picker(title: &str) -> rfd::FileDialog { let mut d = rfd::FileDialog::new().set_title(title).add_filter(tl("Semua yang didukung"), &formats::all_exts()); for (n, e) in formats::GROUPS { d = d.add_filter(tl(n), e); } d }
