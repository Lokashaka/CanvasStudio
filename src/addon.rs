//! Add-on: pemasangan, menu, jendela pengelola, menjalankan skrip, dan izin untuk program luar.
use crate::api::{self, Res};
use crate::app::*;
use crate::lang::{self, tf, tl};
use crate::sambung::{Ev, Link};
use crate::skrip::{self, Log, Msg};
use crate::widgets::{self as w, bar, icon_btn, ACCENT, ACCENT_HI, DIM};
use crate::files;
use eframe::egui::*;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Contoh yang ikut di dalam aplikasi: (folder, addon.json, main.rhai).
macro_rules! samples { ($($n:literal),*) => { &[$(($n, include_str!(concat!("../addons/", $n, "/addon.json")), include_str!(concat!("../addons/", $n, "/main.rhai")))),*] } }
const SAMPLES: &[(&str, &str, &str)] = samples!("palette-strip", "comic-panels", "focus-lines");

/// Teks satu bahasa, atau `{"en": "…", "id": "…"}`.
#[derive(Clone, Deserialize)] #[serde(untagged)] pub enum Txt { One(String), Many(BTreeMap<String, String>) }
impl Default for Txt { fn default() -> Self { Txt::One(String::new()) } }
impl Txt { pub fn get(&self) -> &str { match self { Txt::One(s) => s, Txt::Many(m) => m.get(if lang::is_id() { "id" } else { "en" }).or_else(|| m.get("en")).or_else(|| m.values().next()).map_or("", |s| s) } } }
#[derive(Clone, Copy, PartialEq, Default, Deserialize)] #[serde(rename_all = "lowercase")] enum Kind { #[default] Number, Color, Text, Check, Choice }
#[derive(Clone, Deserialize)] #[serde(untagged)] enum Opt { Plain(String), Named { value: String, label: Txt } }
impl Opt { fn value(&self) -> &str { match self { Opt::Plain(s) | Opt::Named { value: s, .. } => s } } fn label(&self) -> &str { match self { Opt::Plain(s) => s, Opt::Named { label, .. } => label.get() } } }
#[derive(Clone, Deserialize)] struct Input { key: String, label: Txt, #[serde(default, rename = "type")] kind: Kind, #[serde(default)] default: Value, min: Option<f32>, max: Option<f32>, #[serde(default)] options: Vec<Opt> }
impl Input {
    fn start(&self) -> Value { let lo = self.min.unwrap_or(0.0); match self.kind { Kind::Number => json!(self.default.as_f64().unwrap_or(lo as f64)), Kind::Check => json!(self.default.as_bool().unwrap_or(false)), Kind::Color => json!(self.default.as_str().and_then(parse_hex).map(api::css)), Kind::Text => json!(self.default.as_str().unwrap_or("")), Kind::Choice => json!(self.default.as_str().or(self.options.first().map(|o| o.value())).unwrap_or("")) } }
    fn whole(&self) -> bool { [self.min.map(|v| v as f64), self.max.map(|v| v as f64), self.default.as_f64()].iter().flatten().all(|v| v.fract() == 0.0) && self.max.unwrap_or(100.0) - self.min.unwrap_or(0.0) > 1.0 }
}
#[derive(Clone, Deserialize)] struct Command { id: String, name: Txt, #[serde(default)] about: Txt, #[serde(default)] inputs: Vec<Input> }
#[derive(Clone, Deserialize)] pub struct Manifest { pub id: String, name: Txt, version: String, #[serde(default)] author: String, #[serde(default)] description: Txt, #[serde(default)] homepage: String, #[serde(default = "one")] api: i64, commands: Vec<Command> }
fn one() -> i64 { 1 }
impl Manifest {
    fn read(d: &[u8]) -> Res<Self> {
        let m: Manifest = serde_json::from_slice(d.strip_prefix(b"\xef\xbb\xbf").unwrap_or(d)).map_err(|e| format!("addon.json: {e}"))?;
        if !good_id(&m.id) { return Err("addon.json: id may only use a-z, 0-9, dot, dash, and underscore, and needs at least 3 characters.".into()); } if m.api > api::API { return Err(tl("Add-on ini butuh CanvasStudio yang lebih baru.").into()); }
        if m.commands.is_empty() || m.commands.len() > 50 || m.commands.iter().any(|c| c.id.is_empty() || !c.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) { return Err("addon.json: commands needs 1 to 50 entries, each with an id that matches a function in main.rhai.".into()); }
        if let Some(i) = m.commands.iter().flat_map(|c| &c.inputs).find(|i| i.kind == Kind::Number && i.min.unwrap_or(0.0) >= i.max.unwrap_or(100.0)) { return Err(format!("addon.json: {} needs min to be smaller than max.", i.key)); } Ok(m)
    }
}
fn good_id(s: &str) -> bool { (3..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b)) && s.as_bytes()[0].is_ascii_alphanumeric() && !s.ends_with('.') && !s.contains("..") && !reserved(s) }
/// Nama perangkat Windows tidak bisa dipakai sebagai nama file atau folder.
fn reserved(s: &str) -> bool { let b = s.split('.').next().unwrap_or("").trim().to_ascii_lowercase(); ["con", "prn", "aux", "nul"].contains(&b.as_str()) || b.len() == 4 && (b.starts_with("com") || b.starts_with("lpt")) && b.as_bytes()[3].is_ascii_digit() }
/// Nama file yang aman untuk Windows, tanpa pemisah folder.
pub fn safe_name(s: &str) -> String { let t: String = s.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '-' } else { c }).take(80).collect(); let t = t.trim_matches(|c: char| c == '.' || c.is_whitespace()); if t.is_empty() { "CanvasStudio".into() } else if reserved(t) { format!("_{t}") } else { t.into() } }
pub fn export_dir() -> PathBuf { if std::env::var_os("CANVASSTUDIO_DATA").is_some() { files::data_dir().join("ekspor") } else { crate::rekam::known_dir(&windows_sys::Win32::UI::Shell::FOLDERID_Pictures).join("CanvasStudio") } }
fn root() -> PathBuf { files::data_dir().join("addons") }

pub struct Addon { pub m: Manifest, pub dir: PathBuf }
/// Add-on yang siap dipasang: file `.csaddon` yang sudah dibaca.
#[derive(Clone)] pub struct Pack { pub m: Manifest, files: Vec<(String, Vec<u8>)> }
impl Pack {
    pub fn read(d: &[u8]) -> Res<Self> {
        let all = unzip(d)?; let top = all.iter().map(|f| f.0.as_str()).filter(|n| *n == "addon.json" || n.ends_with("/addon.json")).min_by_key(|n| n.len()).ok_or(tl("Paket ini tidak berisi addon.json."))?.trim_end_matches("addon.json").to_string();
        let files: Vec<_> = all.into_iter().filter_map(|(n, d)| n.strip_prefix(&top).map(|n| (n.to_string(), d))).filter(|(n, _)| good_path(n)).collect(); Self::of(files)
    }
    pub fn of(files: Vec<(String, Vec<u8>)>) -> Res<Self> { let get = |n: &str| files.iter().find(|f| f.0 == n).map(|f| f.1.as_slice()); let m = Manifest::read(get("addon.json").ok_or(tl("Paket ini tidak berisi addon.json."))?)?; std::str::from_utf8(get("main.rhai").ok_or(tl("Paket ini tidak berisi main.rhai."))?).map_err(|_| "main.rhai must be UTF-8 text.")?; Ok(Pack { m, files }) }
    /// Tulis ke folder sementara dulu, baru menggantikan versi lama.
    pub fn install(&self) -> Result<(), String> {
        let es = |e: std::io::Error| e.to_string(); let (to, tmp) = (root().join(&self.m.id), root().join(format!(".baru-{}", self.m.id))); let _ = std::fs::remove_dir_all(&tmp);
        for (n, d) in &self.files { let p = tmp.join(n); std::fs::create_dir_all(p.parent().unwrap()).map_err(es)?; std::fs::write(p, d).map_err(es)?; } if to.exists() { std::fs::remove_dir_all(&to).map_err(es)?; } std::fs::rename(&tmp, &to).map_err(es)
    }
}
/// Hanya jalur relatif biasa dengan jenis file yang dikenal; sisanya (termasuk .exe) tidak ikut dipasang.
fn good_path(n: &str) -> bool { n.len() < 120 && n.split('/').all(|p| !p.is_empty() && !p.starts_with('.') && !p.ends_with('.') && !reserved(p) && p.chars().all(|c| c.is_ascii_alphanumeric() || " ._-()".contains(c))) && n.rsplit_once('.').is_some_and(|(_, e)| ["json", "rhai", "md", "txt", "png"].contains(&e.to_ascii_lowercase().as_str())) }
/// Pembaca ZIP secukupnya: tersimpan atau deflate, ukuran dibatasi, CRC diperiksa.
fn unzip(d: &[u8]) -> Res<Vec<(String, Vec<u8>)>> {
    use std::io::Read; let bad = || tl("File ini bukan paket add-on yang benar.").to_string(); let u16 = |i: usize| d.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or_else(bad); let u32 = |i: usize| d.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or_else(bad);
    let end = (d.len().saturating_sub(66_000)..d.len().saturating_sub(21)).rev().find(|&i| d[i..].starts_with(b"PK\x05\x06")).ok_or_else(bad)?; let n = u16(end + 10)?; let mut i = u32(end + 16)?; if n > 300 { return Err(tl("Isi paket terlalu banyak.").into()); } let mut out = vec![]; let mut total = 0;
    for _ in 0..n {
        if u32(i)? != 0x02014b50 { return Err(bad()); } let (how, crc, packed, size, nl, xl, cl, at) = (u16(i + 10)?, u32(i + 16)?, u32(i + 20)?, u32(i + 24)?, u16(i + 28)?, u16(i + 30)?, u16(i + 32)?, u32(i + 42)?); let name = String::from_utf8_lossy(d.get(i + 46..i + 46 + nl).ok_or_else(bad)?).replace('\\', "/"); i += 46 + nl + xl + cl; if name.ends_with('/') { continue; }
        total += size; if total > 16 << 20 { return Err(tl("Paket lebih besar dari 16 MB.").into()); } let s = at + 30 + u16(at + 26)? + u16(at + 28)?; let raw = d.get(s..s.checked_add(packed).ok_or_else(bad)?).ok_or_else(bad)?;
        let data = match how { 0 => raw.to_vec(), 8 => { let mut o = vec![]; flate2::read::DeflateDecoder::new(raw).take(size as u64 + 1).read_to_end(&mut o).map_err(|_| bad())?; o } _ => return Err(bad()) }; let mut c = flate2::Crc::new(); c.update(&data); if data.len() != size || c.sum() as usize != crc { return Err(bad()); } out.push((name, data));
    }
    Ok(out)
}

/// Skrip yang sedang berjalan. `back` terisi bila yang meminta program luar.
pub struct Run { title: String, who: String, rx: Receiver<Msg>, stop: Arc<AtomicBool>, t0: Instant, pub progress: Option<f32>, back: Option<SyncSender<Res>>, log: Log, from: Option<u32> }
impl Drop for Run { fn drop(&mut self) { self.stop.store(true, Relaxed); } }
pub struct Client { id: u32, pub name: String, exe: String, pub ok: bool, cut: Arc<AtomicBool>, reply: Option<SyncSender<Res>>, asked: bool }
struct Wait { id: u32, name: String, args: Value, reply: SyncSender<Res>, t: Instant }
#[derive(Default)]
pub struct Addons { pub list: Vec<Addon>, broken: Vec<(String, String)>, pub run: Option<Run>, pub link: Option<Link>, pub apps: Vec<Client>, queue: VecDeque<Wait>, log: Vec<String>, last: HashMap<String, Map<String, Value>>, ctx: Option<Context> }
impl Addons { fn ctx(&self) -> Option<Context> { self.ctx.clone() } }
#[derive(Clone)] pub enum Page { List, Inputs { id: String, cmd: usize, v: Map<String, Value> }, Install(Box<Pack>), Remove(String), Allow(u32), Fail { title: String, text: String } }
impl Page { pub fn title(&self) -> &'static str { match self { Page::List => "Add-on", Page::Inputs { .. } => "Jalankan add-on", Page::Install(_) => "Pasang add-on", Page::Remove(_) => "Hapus add-on?", Page::Allow(_) => "Izinkan program ini?", Page::Fail { .. } => "Add-on berhenti" } } }
fn page(p: Page) -> Option<Dialog> { Some(Dialog::Addon(p)) }

impl App {
    /// Baca ulang folder add-on.
    pub fn addon_scan(&mut self) {
        let a = &mut self.addon; a.list.clear(); a.broken.clear(); let Ok(d) = std::fs::read_dir(root()) else { return };
        for e in d.flatten() { let (dir, n) = (e.path(), e.file_name().to_string_lossy().into_owned()); if n.starts_with('.') || !dir.is_dir() { continue; } match std::fs::read(dir.join("addon.json")).map_err(|e| format!("addon.json: {e}")).and_then(|d| Manifest::read(&d)).and_then(|m| if m.id == n { Ok(m) } else { Err(format!("The folder must be called {}.", m.id)) }) { Ok(m) => a.list.push(Addon { m, dir }), Err(e) => a.broken.push((n, e)) } }
        a.list.sort_by_key(|a| a.m.name.get().to_lowercase());
    }
    pub fn addon_open(&mut self, p: &Path) {
        if std::fs::metadata(p).is_ok_and(|m| m.len() > 16 << 20) { return self.say(tf("Add-on tidak bisa dipasang: {0}", &[&tl("Paket lebih besar dari 16 MB.")])); }
        match std::fs::read(p).map_err(|e| e.to_string()).and_then(|d| Pack::read(&d)) { Ok(k) => self.dialogs = page(Page::Install(Box::new(k))), Err(e) => self.say(tf("Add-on tidak bisa dipasang: {0}", &[&e])) }
    }
    pub fn addon_install(&mut self, k: &Pack) { match k.install() { Ok(()) => { self.p.addons_off.retain(|x| *x != k.m.id); self.addon_scan(); self.say(tf("{0} terpasang.", &[&k.m.name.get()])); } Err(e) => self.say(tf("Add-on tidak bisa dipasang: {0}", &[&e])) } }
    pub fn addon_samples(&mut self) { for (_, m, s) in SAMPLES { match Pack::of(vec![("addon.json".into(), m.as_bytes().to_vec()), ("main.rhai".into(), s.as_bytes().to_vec())]).and_then(|p| p.install()) { Ok(()) => {} Err(e) => self.say(tf("Add-on tidak bisa dipasang: {0}", &[&e])) } } self.addon_scan(); }
    /// Dipilih dari menu: tanyakan isiannya dulu bila ada.
    pub fn addon_pick(&mut self, id: &str, cmd: usize) {
        let Some(c) = self.addon.list.iter().find(|a| a.m.id == id).and_then(|a| a.m.commands.get(cmd)) else { return }; if c.inputs.is_empty() { return self.addon_go(id, cmd, Map::new()); }
        let old = self.addon.last.get(&format!("{id}/{}", c.id)); let main = api::css(self.p.main); let v = c.inputs.iter().map(|i| { let s = i.start(); let s = if s.is_null() { json!(main) } else { s }; (i.key.clone(), old.and_then(|o| o.get(&i.key)).cloned().unwrap_or(s)) }).collect(); self.dialogs = page(Page::Inputs { id: id.into(), cmd, v });
    }
    pub fn addon_go(&mut self, id: &str, cmd: usize, v: Map<String, Value>) {
        if self.tf.is_some() { self.finish_tf(true); } let Some(a) = self.addon.list.iter().find(|a| a.m.id == id) else { return }; let Some(c) = a.m.commands.get(cmd) else { return }; let (who, title, f) = (a.m.name.get().to_string(), c.name.get().to_string(), c.id.clone());
        let key = format!("{id}/{f}"); match std::fs::read_to_string(a.dir.join("main.rhai")) { Ok(s) => { self.addon.last.insert(key, v.clone()); if let Err(e) = self.addon_start(title, who, s, Some((f, Value::Object(v))), None) { self.say(e); } } Err(e) => self.say(format!("main.rhai: {e}")) }
    }
    pub fn addon_start(&mut self, title: String, who: String, code: String, call: Option<(String, Value)>, back: Option<(u32, SyncSender<Res>)>) -> Result<(), String> {
        if self.addon.run.is_some() || !matches!(self.drag, Drag::None) || !self.e.begin_batch() { let e = tl("CanvasStudio sedang sibuk. Coba lagi sebentar.").to_string(); if let Some(b) = back { let _ = b.1.send(Err(e.clone())); } return Err(e); }
        let (stop, log) = (Arc::new(AtomicBool::new(false)), Log::default()); let c = self.addon.ctx(); let rx = skrip::start(code, call, stop.clone(), log.clone(), move || if let Some(c) = &c { c.request_repaint() }); self.addon.run = Some(Run { title, who, rx, stop, t0: Instant::now(), progress: None, from: back.as_ref().map(|b| b.0), back: back.map(|b| b.1), log }); Ok(())
    }
    /// Selesai atau dihentikan. Galat mengembalikan kanvas seperti sebelum skrip berjalan.
    fn addon_end(&mut self, r: Res, quiet: bool) {
        let Some(mut run) = self.addon.run.take() else { return }; let size = (self.e.doc.w, self.e.doc.h); let label = if run.back.is_some() { format!("{}: {}", run.who, run.title) } else { run.title.clone() }; let did = self.e.end_batch(r.is_ok(), &label); if size != (self.e.doc.w, self.e.doc.h) { self.fit(); }
        self.addon.log = run.log.lock().unwrap().clone(); match run.back.take() { Some(b) => { let lines = self.addon.log.clone(); let _ = b.send(r.map(|v| json!({ "value": v, "print": lines }))); if did { self.say(label); } } None => match r { Err(e) if !quiet => self.dialogs = page(Page::Fail { title: label, text: e }), Err(_) => self.say(tl("Dihentikan. Kanvas tidak berubah.")), Ok(_) => {} } }
    }
    pub fn addon_stop(&mut self) { self.addon_end(Err("Stopped by the user.".into()), true); }
    /// Dipanggil tiap frame: layani skrip yang berjalan dan program luar, paling lama sekitar 24 ms supaya jendela tetap lancar. Jendela yang diminimalkan hanya dibangunkan tiap 100 ms, jadi jatahnya lebih besar.
    pub fn addon_poll(&mut self, ctx: &Context, hidden: bool) {
        if self.addon.ctx.is_none() { self.addon.ctx = Some(ctx.clone()); self.addon_scan(); if self.p.link { self.link_set(true); } } let t = Instant::now(); let slice = Duration::from_millis(if hidden { 80 } else { 24 }); self.link_poll(ctx);
        while let Some(r) = &self.addon.run {
            if r.back.is_some() && r.t0.elapsed().as_secs() > 90 { self.addon_end(Err("The script ran for more than 90 seconds and was stopped. Split the work into smaller scripts.".into()), true); break; } let left = slice.saturating_sub(t.elapsed()); if left.is_zero() { break; }
            match r.rx.recv_timeout(left) { Ok(Msg::Call(n, a, tx)) => { let who = r.who.clone(); let _ = tx.send(self.api(n, &a, &who)); } Ok(Msg::Done(r)) => self.addon_end(r, false), Err(RecvTimeoutError::Timeout) => break, Err(_) => self.addon_end(Err("The script stopped unexpectedly.".into()), false) }
        }
        if self.addon.run.is_some() { ctx.request_repaint(); }
    }
    /// Lapisan yang menahan klik selama skrip berjalan, dengan tombol berhenti.
    pub fn addon_cover(&mut self, ctx: &Context) {
        let Some(r) = &self.addon.run else { return }; let late = r.t0.elapsed().as_millis() > 350; let full = ctx.content_rect(); let (title, p) = (r.title.clone(), r.progress); let mut stop = ctx.input(|i| i.key_pressed(Key::Escape));
        Area::new(Id::unique("addon_latar")).order(Order::Foreground).fixed_pos(full.min).show(ctx, |ui| { ui.allocate_rect(full, Sense::click_and_drag()); if late { ui.painter().rect_filled(full, 0.0, Color32::from_black_alpha(70)); } });
        if late { Area::new(Id::unique("addon_jalan")).order(Order::Tooltip).anchor(Align2::CENTER_BOTTOM, vec2(0.0, -48.0)).show(ctx, |ui| Frame::window(ui.style()).show(ui, |ui| ui.horizontal(|ui| { ui.spinner(); ui.label(title); if let Some(p) = p { ui.add(ProgressBar::new(p).desired_width(140.0).fill(ACCENT)); } if ui.button(tl("Hentikan")).clicked() { stop = true; } }))); }
        if stop { self.addon_stop(); }
    }

    // ================= Program luar =================
    pub fn link_set(&mut self, on: bool) {
        self.p.link = on; if !on { if self.addon.run.as_ref().is_some_and(|r| r.from.is_some()) { self.addon_stop(); } for a in &mut self.addon.apps { a.cut.store(true, Relaxed); } self.addon.apps.clear(); self.addon.queue.clear(); self.addon.link = None; return; } if self.addon.link.is_some() { return; }
        let c = self.addon.ctx(); match Link::start(move || if let Some(c) = &c { c.request_repaint() }) { Ok(l) => self.addon.link = Some(l), Err(e) => { self.p.link = false; self.say(e); } }
    }
    pub fn link_answer(&mut self, id: u32, yes: bool, keep: bool) {
        let Some(c) = self.addon.apps.iter_mut().find(|a| a.id == id) else { return }; if let Some(r) = c.reply.take() { c.ok = yes; let _ = r.send(if yes { Ok(Value::Null) } else { Err("The user did not allow this program to connect.".into()) }); if yes && keep && !c.exe.is_empty() && !self.p.link_ok.contains(&c.exe) { self.p.link_ok.push(c.exe.clone()); } } if !yes { self.addon.apps.retain(|a| a.id != id); }
    }
    fn link_poll(&mut self, ctx: &Context) {
        while let Some(ev) = self.addon.link.as_ref().and_then(|l| l.rx.try_recv().ok()) { match ev {
            Ev::Hello { id, name, exe, cut, reply } => { let name = if name.trim().is_empty() { "?".into() } else { name }; let known = !exe.is_empty() && self.p.link_ok.contains(&exe); self.addon.apps.push(Client { id, name, exe, ok: false, cut, reply: Some(reply), asked: false }); if known { self.link_answer(id, true, false); } else { ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Informational)); } }
            Ev::Call { id, name, args, reply } => self.addon.queue.push_back(Wait { id, name, args, reply, t: Instant::now() }), Ev::Bye(id) => { if self.addon.run.as_ref().is_some_and(|r| r.from == Some(id)) { self.addon_stop(); } self.addon.apps.retain(|a| a.id != id); self.addon.queue.retain(|q| q.id != id); if matches!(self.dialogs, Some(Dialog::Addon(Page::Allow(i))) if i == id) { self.dialogs = None; } }
        } }
        let idle = matches!(self.drag, Drag::None) && !self.e.busy() && self.addon.run.is_none(); let open = match &self.dialogs { Some(Dialog::Addon(Page::Allow(i))) => Some(*i), _ => None };
        // Dialog izin ditutup tanpa jawaban dianggap menolak.
        if let Some(id) = self.addon.apps.iter().find(|a| a.asked && a.reply.is_some() && Some(a.id) != open).map(|a| a.id) { self.link_answer(id, false, false); } if idle && self.dialogs.is_none() { if let Some(a) = self.addon.apps.iter_mut().find(|a| a.reply.is_some() && !a.asked) { a.asked = true; self.dialogs = page(Page::Allow(a.id)); } }
        let ready = idle && self.dialogs.is_none(); while ready && self.addon.run.is_none() { let Some(q) = self.addon.queue.pop_front() else { break }; self.link_call(q); }
        while self.addon.queue.front().is_some_and(|q| q.t.elapsed().as_secs() > 25) { let q = self.addon.queue.pop_front().unwrap(); let _ = q.reply.send(Err("CanvasStudio is busy: the user is drawing or a window is open. Try again in a moment.".into())); } if !self.addon.queue.is_empty() { ctx.request_repaint_after_secs(0.1); }
    }
    fn link_call(&mut self, q: Wait) {
        let Some(who) = self.addon.apps.iter().find(|a| a.id == q.id && a.ok).map(|a| a.name.clone()) else { return };
        if q.name == "run_script" { let s = |k: &str| q.args.get(k).and_then(|v| v.as_str()); let Some(code) = s("code") else { let _ = q.reply.send(Err("code is missing.".into())); return }; let name = s("name").map(api::short).filter(|n| !n.is_empty()).unwrap_or_else(|| "script".into()); let _ = self.addon_start(name, who, code.into(), None, Some((q.id, q.reply))); return; }
        let r = if api::EXT.iter().any(|e| e.0 == q.name) { self.api_ext(&q.name, &q.args) } else if self.e.begin_batch() { let r = self.api(&q.name, &q.args, &who); let l = format!("{who}: {}", q.name); if self.e.end_batch(r.is_ok(), &l) && r.is_ok() { self.say(l); } r } else { Err("CanvasStudio is busy.".into()) }; let _ = q.reply.send(r);
    }

    // ================= Tampilan =================
    pub fn addon_menu(&mut self, ui: &mut Ui) {
        ui.set_min_width(230.0); let mut go = None; for a in self.addon.list.iter().filter(|a| !self.p.addons_off.contains(&a.m.id)) { let c = &a.m.commands; let tip = a.m.description.get(); if let [c] = &c[..] { let mut r = ui.button(c.name.get()); if !tip.is_empty() { r = r.on_hover_text(tip); } if r.clicked() { go = Some((a.m.id.clone(), 0)); } } else { ui.menu_button(a.m.name.get(), |ui| for (i, c) in c.iter().enumerate() { if ui.button(c.name.get()).clicked() { go = Some((a.m.id.clone(), i)); } }); } }
        if self.addon.list.iter().all(|a| self.p.addons_off.contains(&a.m.id)) { ui.label(RichText::new(tl("Belum ada add-on.")).color(DIM)); } ui.separator(); if ui.button(tl("Kelola add-on…")).clicked() { ui.close(); self.addon_scan(); self.dialogs = page(Page::List); } if ui.button(tl("Cari add-on di web")).clicked() { ui.close(); files::open_site("/addons"); } if let Some((id, i)) = go { ui.close(); self.addon_pick(&id, i); }
    }
    /// Tanda di bilah menu selama ada program luar yang tersambung.
    pub fn link_badge(&mut self, ui: &mut Ui) { let n: Vec<&str> = self.addon.apps.iter().filter(|a| a.ok).map(|a| a.name.as_str()).collect(); if n.is_empty() { return; } if icon_btn(ui, "plug", &tf("Tersambung: {0}", &[&n.join(", ")]), true, true, 24.0).clicked() { self.dialogs = page(Page::List); } }
    pub fn addon_page(&mut self, ui: &mut Ui, p: &mut Page, close: &mut bool, next: &mut Option<Dialog>) {
        let dim = |t: &str| RichText::new(t).color(DIM); let main = |t: &str| Button::new(RichText::new(t).color(Color32::WHITE)).fill(ACCENT); let foot = |ui: &mut Ui, f: &mut dyn FnMut(&mut Ui)| { ui.add_space(8.0); ui.horizontal(|ui| ui.with_layout(Layout::right_to_left(Align::Center), |ui| f(ui))); };
        match p {
            Page::List => {
                ui.set_width(470.0); let mut act: Option<Box<dyn FnOnce(&mut App)>> = None; let room = (ui.ctx().content_rect().height() - 330.0).max(160.0);
                ScrollArea::vertical().max_height(room).show(ui, |ui| {
                    if self.addon.list.is_empty() && self.addon.broken.is_empty() { ui.label(tl("Add-on menambah alat baru ke CanvasStudio. Kamu bisa memasang buatan orang lain atau membuatnya sendiri.")); ui.add_space(4.0); if ui.button(tl("Pasang tiga contoh")).clicked() { act = Some(Box::new(|a| a.addon_samples())); } }
                    for a in &self.addon.list { let id = a.m.id.clone(); ui.horizontal(|ui| { let mut on = !self.p.addons_off.contains(&id); if ui.checkbox(&mut on, w::bold(a.m.name.get())).changed() { let id = id.clone(); act = Some(Box::new(move |a| if on { a.p.addons_off.retain(|x| *x != id) } else { a.p.addons_off.push(id) })); }
                            ui.label(dim(&format!("{}{}", a.m.version, if a.m.author.is_empty() { String::new() } else { format!("  {}", a.m.author) }))); ui.with_layout(Layout::right_to_left(Align::Center), |ui| { if icon_btn(ui, "trash", tl("Hapus add-on"), false, true, 24.0).clicked() { *next = page(Page::Remove(id.clone())); *close = true; } if a.m.homepage.starts_with("https://") && ui.link(tl("Situs")).on_hover_text(&a.m.homepage).clicked() { files::open_web(&a.m.homepage); } }); });
                        if !a.m.description.get().is_empty() { ui.label(dim(a.m.description.get())); } ui.add_space(6.0); }
                    for (n, e) in &self.addon.broken { ui.label(w::bold(n)); ui.label(RichText::new(e).color(Color32::from_rgb(240, 130, 120))); ui.add_space(6.0); }
                });
                ui.horizontal(|ui| { if ui.button(tl("Pasang dari file…")).clicked() { act = Some(Box::new(|a| if let Some(p) = rfd::FileDialog::new().set_title(tl("Pasang add-on")).add_filter("Add-on", &["csaddon", "zip"]).pick_file() { a.addon_open(&p); })); } if ui.button(tl("Buka folder")).clicked() { let _ = std::fs::create_dir_all(root()); files::open_web(&root().to_string_lossy()); } if ui.button(tl("Muat ulang")).clicked() { act = Some(Box::new(|a| a.addon_scan())); } if ui.link(tl("Cara membuat add-on")).clicked() { files::open_web(&format!("{}/blob/main/docs/addons{}.md", env!("CARGO_PKG_REPOSITORY"), if lang::is_id() { ".id" } else { "" })); } });
                if !self.addon.log.is_empty() { CollapsingHeader::new(tl("Catatan skrip terakhir")).show(ui, |ui| ScrollArea::vertical().id_salt("catatan").max_height(90.0).show(ui, |ui| for l in &self.addon.log { ui.label(RichText::new(l).monospace().size(11.0)); })); }
                ui.separator(); ui.label(w::bold(tl("Program luar"))); let mut on = self.p.link; if ui.checkbox(&mut on, tl("Izinkan program di komputer ini tersambung")).changed() { act = Some(Box::new(move |a| a.link_set(on))); } ui.label(dim(tl("Dipakai add-on yang berupa program, misalnya MCP untuk asisten AI. Setiap program tetap meminta izin dulu.")));
                for c in self.addon.apps.iter().filter(|a| a.ok) { let id = c.id; ui.horizontal(|ui| { ui.label(RichText::new("●").color(ACCENT_HI)); ui.label(&c.name).on_hover_text(&c.exe); if ui.button(tl("Putuskan")).clicked() { act = Some(Box::new(move |a| { if let Some(c) = a.addon.apps.iter().find(|c| c.id == id) { c.cut.store(true, Relaxed); } a.addon.apps.retain(|c| c.id != id); })); } }); }
                if on && !self.p.link_ok.is_empty() { ui.label(tl("Selalu diizinkan")); for (i, p) in self.p.link_ok.iter().enumerate() { ui.horizontal(|ui| { if icon_btn(ui, "close", tl("Cabut izin"), false, true, 20.0).clicked() { act = Some(Box::new(move |a| { a.p.link_ok.remove(i); })); } ui.add(Label::new(dim(p)).truncate()).on_hover_text(p); }); } }
                foot(ui, &mut |ui| if ui.button(tl("Tutup")).clicked() { *close = true; }); if let Some(f) = act { f(self); if let Some(d) = self.dialogs.take() { *next = Some(d); *close = true; } }
            }
            Page::Inputs { id, cmd, v } => {
                let Some(c) = self.addon.list.iter().find(|a| a.m.id == *id).and_then(|a| a.m.commands.get(*cmd)).cloned() else { *close = true; return }; ui.set_width(320.0); ui.label(w::bold(c.name.get())); if !c.about.get().is_empty() { ui.label(dim(c.about.get())); } ui.add_space(4.0);
                for i in &c.inputs { let x = v.entry(i.key.clone()).or_insert(Value::Null); let l = i.label.get(); match i.kind {
                    Kind::Number => { let whole = i.whole(); let mut n = x.as_f64().unwrap_or(0.0) as f32; if bar(ui, l, &mut n, i.min.unwrap_or(0.0), i.max.unwrap_or(100.0), false, |v| if whole { format!("{v:.0}") } else { format!("{v:.2}") }).changed() { *x = if whole { json!(n.round() as i64) } else { json!(n) }; } else if whole { *x = json!(n.round() as i64); } }
                    Kind::Color => { ui.horizontal(|ui| { let mut k = x.as_str().and_then(parse_hex).unwrap_or(self.p.main); if w::color_btn(ui, &mut k).changed() { *x = json!(api::css(k)); } ui.label(l); }); }
                    Kind::Text => { let mut s = x.as_str().unwrap_or("").to_string(); ui.label(l); if ui.text_edit_singleline(&mut s).changed() { *x = json!(s); } }
                    Kind::Check => { let mut b = x.as_bool().unwrap_or(false); if ui.checkbox(&mut b, l).changed() { *x = json!(b); } }
                    Kind::Choice => { ui.horizontal(|ui| { ui.label(l); let cur = x.as_str().unwrap_or("").to_string(); ComboBox::from_id_salt(&i.key).selected_text(i.options.iter().find(|o| o.value() == cur).map_or(cur.as_str(), |o| o.label())).show_ui(ui, |ui| for o in &i.options { if ui.selectable_label(o.value() == cur, o.label()).clicked() { *x = json!(o.value()); } }); }); }
                } }
                let mut go = ui.input(|i| i.key_pressed(Key::Enter)); foot(ui, &mut |ui| { if ui.add(main(tl("Jalankan"))).clicked() { go = true; } if ui.button(tl("Batal")).clicked() { *close = true; } }); if go { *close = true; let (id, cmd, v) = (id.clone(), *cmd, v.clone()); self.addon_go(&id, cmd, v); *next = self.dialogs.take(); }
            }
            Page::Install(k) => {
                ui.set_width(380.0); ui.label(w::bold(k.m.name.get()).size(16.0)); ui.label(dim(&format!("{}  {}", k.m.version, k.m.author))); if !k.m.description.get().is_empty() { ui.label(k.m.description.get()); } ui.add_space(6.0); if let Some(a) = self.addon.list.iter().find(|a| a.m.id == k.m.id) { ui.label(tf("Versi {0} yang terpasang akan diganti.", &[&a.m.version])); }
                ui.label(tl("Add-on ini hanya bisa mengubah kanvas, dan hasilnya bisa diurungkan. Add-on tidak bisa membuka file atau internet.")); let mut go = false; foot(ui, &mut |ui| { if ui.add(main(tl("Pasang"))).clicked() { go = true; } if ui.button(tl("Batal")).clicked() { *close = true; } }); if go { *close = true; self.addon_install(k); *next = page(Page::List); }
            }
            Page::Remove(id) => {
                let n = self.addon.list.iter().find(|a| a.m.id == *id).map_or(id.as_str(), |a| a.m.name.get()).to_string(); ui.label(tf("\"{0}\" dihapus dari komputer ini. Gambarmu tidak berubah.", &[&n])); let mut go = false; foot(ui, &mut |ui| { if ui.add(main(tl("Hapus"))).clicked() { go = true; } if ui.button(tl("Batal")).clicked() { *close = true; *next = page(Page::List); } });
                if go { *close = true; if good_id(id) { if let Err(e) = std::fs::remove_dir_all(root().join(&*id)) { self.say(e.to_string()); } } self.addon_scan(); *next = page(Page::List); }
            }
            Page::Allow(id) => {
                let Some(c) = self.addon.apps.iter().find(|a| a.id == *id) else { *close = true; return }; ui.set_width(400.0); ui.label(tf("\"{0}\" ingin tersambung ke CanvasStudio.", &[&c.name])); ui.add(Label::new(dim(if c.exe.is_empty() { tl("Lokasi program tidak diketahui.") } else { &c.exe })).wrap()); ui.add_space(6.0); ui.label(tl("Program ini akan bisa melihat dan mengubah kanvasmu, dan mengekspor gambar ke folder Pictures\\CanvasStudio. Izinkan hanya bila kamu yang membukanya."));
                let (id, known) = (*id, !c.exe.is_empty()); let mut r = None; foot(ui, &mut |ui| { if ui.add(main(tl("Izinkan"))).clicked() { r = Some((true, false)); } if known && ui.button(tl("Selalu izinkan")).clicked() { r = Some((true, true)); } if ui.button(tl("Tolak")).clicked() { r = Some((false, false)); } }); if let Some((y, k)) = r { *close = true; self.link_answer(id, y, k); }
            }
            Page::Fail { title, text } => { ui.set_width(380.0); ui.label(w::bold(title)); ui.add(Label::new(RichText::new(&*text).monospace().size(11.5)).wrap()); ui.add_space(4.0); ui.label(dim(tl("Kanvas dikembalikan seperti sebelum add-on dijalankan."))); foot(ui, &mut |ui| if ui.button(tl("Tutup")).clicked() { *close = true; }); }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// ZIP kecil untuk uji: (nama, isi, dipadatkan).
    fn zip(f: &[(&str, &[u8], bool)]) -> Vec<u8> {
        use std::io::Write; let (mut o, mut c) = (vec![], vec![]);
        for (n, d, pack) in f { let raw = if *pack { let mut e = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::default()); e.write_all(d).unwrap(); e.finish().unwrap() } else { d.to_vec() }; let mut k = flate2::Crc::new(); k.update(d); let at = o.len() as u32;
            let mut h = vec![]; h.extend(20u16.to_le_bytes()); h.extend(0u16.to_le_bytes()); h.extend(if *pack { 8u16 } else { 0 }.to_le_bytes()); h.extend([0; 4]); h.extend(k.sum().to_le_bytes()); h.extend((raw.len() as u32).to_le_bytes()); h.extend((d.len() as u32).to_le_bytes()); h.extend((n.len() as u16).to_le_bytes()); h.extend(0u16.to_le_bytes());
            o.extend(b"PK\x03\x04"); o.extend(&h); o.extend(n.as_bytes()); o.extend(&raw); c.extend(b"PK\x01\x02\x14\x00"); c.extend(&h); c.extend([0; 10]); c.extend(at.to_le_bytes()); c.extend(n.as_bytes()); }
        let at = o.len() as u32; o.extend(&c); o.extend(b"PK\x05\x06\0\0\0\0"); o.extend((f.len() as u16).to_le_bytes()); o.extend((f.len() as u16).to_le_bytes()); o.extend((c.len() as u32).to_le_bytes()); o.extend(at.to_le_bytes()); o.extend([0; 2]); o
    }
    const M: &[u8] = br#"{"id":"uji.satu","name":{"en":"One","id":"Satu"},"version":"1","commands":[{"id":"a","name":"A"}]}"#;
    #[test] fn paket_dibaca() {
        for (top, pack) in [("", true), ("folder/", false)] { let n: Vec<String> = ["addon.json", "main.rhai", "docs/a.md", "../jahat.txt", "x.exe", "a/../../b.txt", "C:/b.txt", ".git/a.txt", "con.txt"].iter().map(|n| format!("{top}{n}")).collect(); let mut f: Vec<(&str, &[u8], bool)> = n.iter().map(|n| (n.as_str(), &b"fn a() {}"[..], pack)).collect(); f[0].1 = M; let p = Pack::read(&zip(&f)).unwrap(); assert_eq!(p.m.id, "uji.satu"); assert_eq!(p.files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["addon.json", "main.rhai", "docs/a.md"]); }
    }
    #[test] fn paket_rusak_ditolak() {
        let z = zip(&[("addon.json", M, true), ("main.rhai", b"fn a() {}", false)]); assert!(Pack::read(&z).is_ok()); for i in 0..z.len() { let _ = Pack::read(&z[..i]); let mut k = z.clone(); k[i] ^= 0xff; let _ = Pack::read(&k); } let mut k = z.clone(); let i = k.windows(9).position(|w| w == b"fn a() {}").unwrap(); k[i] = b'x'; assert!(Pack::read(&k).is_err());
        assert!(Pack::read(b"").is_err()); assert!(Pack::read(&zip(&[("main.rhai", b"", false)])).is_err()); assert!(Pack::read(&zip(&[("addon.json", M, false)])).is_err()); let big = vec![0u8; 17 << 20]; assert!(Pack::read(&zip(&[("addon.json", M, true), ("main.rhai", b"", true), ("a.txt", &big, true)])).is_err());
        let mut z = zip(&[("addon.json", M, true), ("main.rhai", b"", true), ("a.txt", &vec![0u8; 4 << 20], true)]); let i = z.windows(4).rposition(|w| w == (4u32 << 20).to_le_bytes()).unwrap(); z[i..i + 4].copy_from_slice(&10u32.to_le_bytes()); assert!(Pack::read(&z).is_err());
    }
    #[test] fn id_dan_nama_file() {
        for s in ["abc", "lokashaka.dots", "a-b_c.1"] { assert!(good_id(s), "{s}"); } for s in ["", "ab", "Abc", "..", "a..b", ".abc", "abc.", "a/b", "a\\b", "con", "nul.x", "com1", "a b c", "é23"] { assert!(!good_id(s), "{s}"); }
        for (a, b) in [("a/b\\c:d", "a-b-c-d"), ("..", "CanvasStudio"), ("  ", "CanvasStudio"), ("con", "_con"), ("Gambar 1.", "Gambar 1"), ("é", "é"), ("..\\..\\x", "-..-x")] { assert_eq!(safe_name(a), b); }
    }
    #[test] fn manifest_diperiksa() { for s in [r#"{"id":"abc","name":"a","version":"1","commands":[]}"#, r#"{"id":"abc","name":"a","version":"1","commands":[{"id":"a b","name":"A"}]}"#, r#"{"id":"abc","name":"a","version":"1","api":99,"commands":[{"id":"a","name":"A"}]}"#, r#"{"id":"abc","name":"a","version":"1","commands":[{"id":"a","name":"A","inputs":[{"key":"k","label":"K","min":5,"max":1}]}]}"#, "{", "[]"] { assert!(Manifest::read(s.as_bytes()).is_err(), "{s}"); } let m = Manifest::read(M).unwrap(); assert_eq!(m.name.get(), "One"); assert!(Manifest::read(&[b"\xef\xbb\xbf", M].concat()).is_ok()); }
    #[test] fn contoh_dan_panduan_sah() { let mut e = rhai::Engine::new(); e.set_max_expr_depths(64, 48); for (n, m, s) in SAMPLES { let m = Manifest::read(m.as_bytes()).unwrap(); assert_eq!(&m.id, n); let a = e.compile(s).unwrap(); for c in &m.commands { assert!(a.iter_functions().any(|f| f.name == c.id), "{n}: {}", c.id); } } for d in [include_str!("../docs/addons.md"), include_str!("../docs/addons.id.md")] { let part = |l: &str| d.split(&format!("```{l}\n")).nth(1).unwrap().split("```").next().unwrap().replace('\r', ""); let m = Manifest::read(part("json").as_bytes()).unwrap(); assert!(part("rust").contains(&format!("fn {}(input)", m.commands[0].id))); e.compile(part("rust")).unwrap(); } }
}
