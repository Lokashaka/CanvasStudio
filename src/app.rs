//! Keadaan aplikasi, perintah, dan input kanvas.
use crate::brush::{self, Brush, Group, Mix, StrokeGen, SymMode, Symmetry};
use crate::engine::*;
use crate::gl::M3;
use crate::lang::{tf, tl, Lang};
use crate::papan::{Board, Kit, Side};
use crate::rekam::{RecOpt, Recorder};
use crate::{files, pen, pixels, raster, widgets as w};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Tool { Paint(Group), LassoFill, Fill, Gradient, Shape, Text, Select, Wand, Move, Pick, Hand, Rotate, Zoom, Laser }
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)] pub enum SelKind { Rect, Ellipse, Lasso, Poly }

/// Pengaturan yang disimpan antar sesi.
#[derive(Clone, Serialize, Deserialize)] #[serde(default)]
pub struct Prefs {
    pub lang: Lang,
    pub brushes: Vec<Brush>, pub cur: HashMap<Group, usize>, pub palette: Vec<[f32; 3]>, pub recent: Vec<PathBuf>, pub gamma: f32, pub mouse_taper: bool, pub finger_draw: bool, pub autosave_min: f32, pub stab_extra: f32, pub main: [f32; 3], pub sub: [f32; 3],
    pub fill_src: Source, pub fill_tol: f32, pub fill_gap: f32, pub fill_expand: f32, pub fill_contig: bool, pub sel_kind: SelKind, pub shape: raster::Shape, pub shape_w: f32, pub shape_line: bool, pub shape_fill: bool, pub shape_round: f32, pub shape_sides: u32, pub grad_radial: bool, pub grad_alpha: bool, pub wand_expand: f32, pub pick_layer: bool, pub nearest: bool, pub new_size: [i32; 3], pub show_nav: bool, pub show_color: bool,
    pub kit: Kit, pub board_bg: usize, pub board_pattern: u8, pub rec: RecOpt,
    /// Add-on yang dimatikan, sambungan program luar, dan lokasi program yang selalu diizinkan.
    pub addons_off: Vec<String>, pub link: bool, pub link_ok: Vec<String>,
}
impl Default for Prefs { fn default() -> Self { Prefs { lang: Lang::En, brushes: brush::presets(), cur: Default::default(), palette: ["1a1a1a", "ffffff", "7d7d7d", "f2c9a8", "d99a74", "8a4b38", "e5484d", "f5a524", "f7dd72", "46a758", "2a9d8f", "3b82c4", "4538f5", "9d6bd8", "e86fa5", "5b3a29"].iter().map(|h| parse_hex(h).unwrap()).collect(), recent: vec![], gamma: 1.0, mouse_taper: true, finger_draw: false, autosave_min: 3.0, stab_extra: 0.0, main: [0.1; 3], sub: [1.0; 3], fill_src: Source::All, fill_tol: 0.12, fill_gap: 0.0, fill_expand: 1.0, fill_contig: true, sel_kind: SelKind::Rect, shape: raster::Shape::Line, shape_w: 6.0, shape_line: true, shape_fill: false, shape_round: 0.0, shape_sides: 5, grad_radial: false, grad_alpha: true, wand_expand: 0.0, pick_layer: false, nearest: false, new_size: [2480, 3508, 300], show_nav: true, show_color: true, kit: Kit::default(), board_bg: 0, board_pattern: 0, rec: RecOpt::default(), addons_off: vec![], link: false, link_ok: vec![] } } }
pub fn parse_hex(s: &str) -> Option<[f32; 3]> { let s = s.trim().trim_start_matches('#'); if s.len() != 6 || !s.is_ascii() { return None; } let v = u32::from_str_radix(s, 16).ok()?; Some([(v >> 16) & 255, (v >> 8) & 255, v & 255].map(|c| c as f32 / 255.0)) }
pub fn hex(c: [f32; 3]) -> String { let c = w::rgb32(c); format!("{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()) }

pub enum Drag {
    None, Stroke { gen: StrokeGen, last: f64, mix: bool }, Pan(Pos2), ZoomD(Pos2, f64, [f64; 2]), RotD(f64, f64), Sel(SelKind, Vec<[f32; 2]>, SelOp), LassoFill(Vec<[f32; 2]>), Line([f32; 2], [f32; 2]), Move([f64; 2]), Tf(Grab), Pick, Size(Pos2, f32), Laser,
}
#[derive(Clone, Copy)] pub enum Grab { Move([f64; 2]), Corner(usize), Edge(usize), Rot([f64; 2], f64) }
pub struct TfUi { pub base: [[f64; 2]; 4], pub q: [[f64; 2]; 4], pub q0: [[f64; 2]; 4] }
#[derive(Clone)] pub enum Dialog { New, Canvas { w: i32, h: i32, ax: i32, ay: i32 }, Image { w: i32, h: i32, lock: bool }, Filter { kind: i32, p: [f32; 4] }, Export { kind: usize, quality: f32, scale: f32, paper: bool }, Text { t: TextInfo, id: Option<u32>, filter: String }, Prefs, Keys, About, Unsaved(Next), Recover, SelNum { what: usize, px: f32 }, Rename { id: u32, name: String }, Addon(crate::addon::Page) }
#[derive(Clone, PartialEq)] pub enum Next { Quit, New, Open(Option<PathBuf>) }

pub struct Thumb { pub rev: (u64, u64), pub tex: TextureHandle }
pub struct App {
    pub e: Engine, pub p: Prefs, pub tool: Tool, pub which: u8, pub hsv: [f32; 3], pub hist_colors: Vec<[f32; 3]>, pub sym: Symmetry, pub drag: Drag, pub poly: Vec<[f32; 2]>, pub poly_op: SelOp, pub tf: Option<TfUi>, pub dialogs: Option<Dialog>,
    pub path: Option<PathBuf>, pub name: String, pub title: String, pub toast: Option<(String, Instant)>, pub thumbs: HashMap<(u32, bool), Thumb>, pub nav: Option<Thumb>, pub nav_t: f64, pub previews: HashMap<u64, TextureHandle>, pub view_id: Option<TextureId>, pub ppp: f32, pub canvas: Rect, pub last_pos: Option<[f32; 2]>, pub hover: Option<Pos2>, pub pressure: f32,
    pub panels: bool, pub pen_seen: bool, pub pen_down: bool, pub gesture: bool, pub fonts: std::sync::Arc<std::sync::OnceLock<(fontdb::Database, Vec<String>)>>, pub jobs: files::Jobs, pub allow_close: bool, pub last_auto: Instant, pub auto_rev: usize, pub fitted: bool, pub clip: Option<(Vec<u8>, i32, i32, i32, i32)>, pub pen_ms: u32, pub hex_edit: Option<String>, pub drop_line: Option<(u32, u8)>, pub scroll_to: Option<u32>,
    /// Terisi selama mode papan tulis. `other` menyimpan sisi yang sedang tidak dipakai: gambar, atau papan tulis.
    pub board: Option<Board>, pub other: Option<Box<Side>>, pub rec: Option<Recorder>, pub screen: Vec2, pub flip_full: bool, pub addon: crate::addon::Addons,
}

macro_rules! cmds { ($($id:ident $label:literal $key:literal),* $(,)?) => { #[derive(Clone, Copy, PartialEq, Debug)] pub enum Cmd { $($id),* } pub const CMDS: &[(Cmd, &str, &str)] = &[$((Cmd::$id, $label, $key)),*]; } }
cmds! {
    New "Kanvas baru…" "Ctrl+N", Open "Buka…" "Ctrl+O", Save "Simpan" "Ctrl+S", SaveAs "Simpan sebagai…" "Ctrl+Shift+S", Import "Impor gambar sebagai layer…" "", Export "Ekspor PNG / JPG / WebP / PSD…" "Ctrl+Shift+E", Quit "Keluar" "Ctrl+Q",
    Undo "Urungkan" "Ctrl+Z", Redo "Ulangi" "Ctrl+Y", Redo2 "Ulangi" "Ctrl+Shift+Z", Cut "Potong" "Ctrl+X", Copy "Salin" "Ctrl+C", CopyMerged "Salin gabungan" "Ctrl+Shift+C", Paste "Tempel" "Ctrl+V", Clear "Hapus isi" "Delete", FillC "Isi dengan warna aktif" "Alt+Delete", Transform "Transformasi bebas" "Ctrl+T", FlipLayerH "Balik layer horizontal" "", FlipLayerV "Balik layer vertikal" "", Prefs "Pengaturan…" "Ctrl+K",
    CanvasSize "Ukuran kanvas…" "", ImageSize "Ukuran gambar…" "", Crop "Potong ke seleksi" "", RotCw "Putar gambar 90° kanan" "", RotCcw "Putar gambar 90° kiri" "", FlipH "Balik gambar horizontal" "", FlipV "Balik gambar vertikal" "",
    AddLayer "Layer baru" "Ctrl+Shift+N", AddFolder "Folder baru" "Ctrl+G", Dup "Duplikat" "Ctrl+J", Del "Hapus layer" "", Merge "Gabung ke bawah" "Ctrl+E", Stamp "Salinan gabungan di atas" "Ctrl+Shift+Alt+E", Flatten "Ratakan semua layer" "", AddMask "Tambah mask" "", ApplyMask "Terapkan mask" "", DelMask "Hapus mask" "", Clip "Clipping ke layer bawah" "Ctrl+Alt+G", LockAlpha "Kunci piksel transparan" "", Raster "Rasterkan teks" "", Up "Naikkan layer" "Ctrl+]", Down "Turunkan layer" "Ctrl+[", SelUp "Pilih layer atas" "Alt+]", SelDown "Pilih layer bawah" "Alt+[",
    All "Pilih semua" "Ctrl+A", Desel "Batalkan seleksi" "Ctrl+D", Invert "Balik seleksi" "Ctrl+Shift+I", Grow "Perluas…" "", Shrink "Persempit…" "", Feather "Haluskan tepi…" "", FromLayer "Seleksi dari isi layer" "",
    FHsl "Rona / saturasi / terang…" "Ctrl+U", FBc "Kecerahan / kontras…" "", FBlur "Blur…" "", FSharp "Pertajam…" "", FInv "Balik warna" "Ctrl+I", FLine "Ekstrak garis dari scan…" "", FPost "Posterisasi…" "",
    ZoomIn "Perbesar" "Ctrl+=", ZoomOut "Perkecil" "Ctrl+-", Fit "Pas layar" "Ctrl+0", Z100 "Ukuran asli 100%" "Ctrl+1", FlipView "Cermin tampilan" "F", RotL "Putar tampilan kiri" ",", RotR "Putar tampilan kanan" ".", RotReset "Reset putaran" "Shift+R", Grid "Grid" "Ctrl+'", Panels "Sembunyikan panel" "Tab", Papan "Papan tulis" "F2", Penuh "Layar penuh" "F11", Rekam "Rekam video" "F9", Jeda "Jeda rekaman" "Shift+F9", PagePrev "Halaman sebelumnya" "PageUp", PageNext "Halaman berikutnya" "PageDown", Keys "Daftar shortcut" "F1", About "Tentang CanvasStudio" "",
    TPen "Pena" "P", TBrush "Kuas" "B", TAir "Airbrush" "A", TEraser "Penghapus" "E", TBlend "Baur" "J", TDeco "Dekorasi" "D", TFill "Ember" "G", TLassoFill "Isi laso" "L", TGrad "Gradasi" "N", TShape "Bentuk" "U", TText "Teks" "T", TSelect "Seleksi" "M", TWand "Tongkat ajaib" "W", TMove "Pindah" "K", TPick "Pipet" "I", THand "Geser" "H", TRotate "Putar" "R", TZoom "Zoom" "Z", TLaser "Penunjuk laser" "Q",
    Smaller "Kuas lebih kecil" "[", Bigger "Kuas lebih besar" "]", Swap "Tukar warna" "X", Transp "Warna transparan" "C",
}
pub fn label(c: Cmd) -> (&'static str, &'static str) { let x = CMDS.iter().find(|x| x.0 == c).unwrap(); (x.1, x.2) }
fn parse_key(s: &str) -> Option<(Modifiers, Key)> { if s.is_empty() { return None; } let mut m = Modifiers::NONE; let mut rest = s; while let Some((a, b)) = rest.split_once('+') { if b.is_empty() { break; } match a { "Ctrl" => m = m | Modifiers::COMMAND, "Shift" => m = m | Modifiers::SHIFT, _ => m = m | Modifiers::ALT } rest = b; }
    Some((m, match rest { "=" => Key::Equals, "-" => Key::Minus, "[" => Key::OpenBracket, "]" => Key::CloseBracket, "," => Key::Comma, "." => Key::Period, "'" => Key::Quote, k => Key::from_name(k)? })) }

pub const TOOLS: &[(Tool, &str, Cmd)] = &[(Tool::Paint(Group::Pen), "pen", Cmd::TPen), (Tool::Paint(Group::Paint), "brush", Cmd::TBrush), (Tool::Paint(Group::Air), "air", Cmd::TAir), (Tool::Paint(Group::Deco), "deco", Cmd::TDeco), (Tool::Paint(Group::Eraser), "eraser", Cmd::TEraser), (Tool::Paint(Group::Blend), "blend", Cmd::TBlend), (Tool::Fill, "fill", Cmd::TFill), (Tool::LassoFill, "lassofill", Cmd::TLassoFill), (Tool::Gradient, "grad", Cmd::TGrad), (Tool::Shape, "shape", Cmd::TShape), (Tool::Text, "text", Cmd::TText), (Tool::Select, "select", Cmd::TSelect), (Tool::Wand, "wand", Cmd::TWand), (Tool::Move, "move", Cmd::TMove), (Tool::Pick, "pick", Cmd::TPick), (Tool::Hand, "hand", Cmd::THand), (Tool::Rotate, "rotate", Cmd::TRotate), (Tool::Zoom, "zoom", Cmd::TZoom)];

#[derive(Clone, Copy, PartialEq, Debug)] enum K { Down, Move, Up }
#[derive(Clone, Copy)] struct Ev { k: K, pos: Pos2, p: f32, btn: PointerButton, pen: bool, eraser: bool, dt: f32 }

impl App {
    pub fn new(cc: &eframe::CreationContext) -> Result<Self, String> {
        w::theme(&cc.egui_ctx); let gl = cc.gl.clone().ok_or(tl("OpenGL tidak tersedia."))?;
        if let Ok(h) = raw_window_handle::HasWindowHandle::window_handle(cc) { if let raw_window_handle::RawWindowHandle::Win32(h) = h.as_raw() { pen::install(h.hwnd.get()); } }
        let mut p: Prefs = files::load_prefs(); if p.brushes.is_empty() { p.brushes = brush::presets(); } let n = p.brushes.len(); p.cur.retain(|_, i| *i < n);
        let e = Engine::new(gl, 2000, 2000)?; let fonts = std::sync::Arc::new(std::sync::OnceLock::new()); { let f = fonts.clone(); std::thread::spawn(move || { let mut db = fontdb::Database::new(); db.load_system_fonts(); let n = raster::families(&db); let _ = f.set((db, n)); }); }
        let mut a = App { hsv: w::rgb2hsv(p.main, 0.0), e, p, tool: Tool::Paint(Group::Pen), which: 0, hist_colors: vec![], sym: Symmetry { mode: SymMode::Off, n: 6, cx: 1000.0, cy: 1000.0 }, drag: Drag::None, poly: vec![], poly_op: SelOp::Replace, tf: None, dialogs: None, path: None, name: tl("Tanpa judul").into(), title: String::new(), toast: None, thumbs: Default::default(), nav: None, nav_t: 0.0, previews: Default::default(), view_id: None, ppp: 1.0, canvas: Rect::NOTHING, last_pos: None, hover: None, pressure: 1.0, panels: true, pen_seen: false, pen_down: false, gesture: false, fonts, jobs: Default::default(), allow_close: false, last_auto: Instant::now(), auto_rev: 0, fitted: false, clip: None, pen_ms: 0, hex_edit: None, drop_line: None, scroll_to: None, board: None, other: None, rec: None, screen: vec2(16.0, 9.0), flip_full: false, addon: Default::default() };
        a.e.glx.restore(); if files::autosave_path().exists() { a.dialogs = Some(Dialog::Recover); } else if let Some(f) = std::env::args().nth(1).filter(|s| !s.starts_with("--")) { a.open_path(f.into()); } Ok(a)
    }
    pub fn say(&mut self, s: impl Into<String>) { self.toast = Some((s.into(), Instant::now())); }
    pub fn color(&self) -> [f32; 3] { if self.which == 1 { self.p.sub } else { self.p.main } }
    pub fn set_color(&mut self, c: [f32; 3]) { if self.which == 1 { self.p.sub = c } else { self.p.main = c; self.which = 0; } self.hsv = w::rgb2hsv(c, self.hsv[0]); }
    fn used_color(&mut self) { let c = self.color(); if self.hist_colors.first() != Some(&c) { self.hist_colors.retain(|x| *x != c); self.hist_colors.insert(0, c); self.hist_colors.truncate(12); } }
    pub fn group(&self) -> Option<Group> { if let Tool::Paint(g) = self.tool { Some(g) } else { None } }
    pub fn brush_idx(&self, g: Group) -> usize { self.p.cur.get(&g).copied().filter(|&i| self.p.brushes.get(i).is_some_and(|b| b.group == g)).or_else(|| self.p.brushes.iter().position(|b| b.group == g)).unwrap_or(0) }
    pub fn brush(&self) -> &Brush { &self.p.brushes[self.brush_idx(self.group().unwrap_or(Group::Pen))] }
    pub fn set_tool(&mut self, t: Tool) { if self.tf.is_some() { self.finish_tf(true); } self.poly.clear(); self.tool = t; self.last_pos = None; if self.board.is_some() { self.which = (t == Tool::Paint(Group::Paint)) as u8; } }
    pub fn vsize(&self) -> (f64, f64) { ((self.canvas.width() * self.ppp).round() as f64, (self.canvas.height() * self.ppp).round() as f64) }
    pub fn mat(&self) -> M3 { let (a, b) = self.vsize(); self.e.doc_to_view(a, b) }
    pub fn to_doc(&self, p: Pos2) -> [f64; 2] { let q = (p - self.canvas.min) * self.ppp; self.mat().inv().ap([q.x as f64, q.y as f64]) }
    pub fn to_screen(&self, d: [f64; 2]) -> Pos2 { let q = self.mat().ap(d); self.canvas.min + vec2(q[0] as f32, q[1] as f32) / self.ppp }
    pub fn fit(&mut self) { let (a, b) = self.vsize(); let v = &mut self.e.view; if self.board.is_some() { v.zoom = 0.0; return self.board_view(); } v.cx = self.e.doc.w as f64 / 2.0; v.cy = self.e.doc.h as f64 / 2.0; v.rot = 0.0; v.zoom = ((a - 48.0) / self.e.doc.w as f64).min((b - 48.0) / self.e.doc.h as f64).clamp(0.02, 32.0); self.e.need_view = true; }
    pub fn zoom_at(&mut self, p: Pos2, k: f64) { let d = self.to_doc(p); self.e.view.zoom = (self.e.view.zoom * k).clamp(0.02, 64.0); self.keep(d, p); }
    fn keep(&mut self, d: [f64; 2], p: Pos2) { let n = self.to_doc(p); self.e.view.cx += d[0] - n[0]; self.e.view.cy += d[1] - n[1]; self.e.need_view = true; }
    fn rotate_view(&mut self, a: f64) { let c = self.canvas.center(); let d = self.to_doc(c); self.e.view.rot = (self.e.view.rot + a).rem_euclid(std::f64::consts::TAU); self.keep(d, c); }
    pub fn after_open(&mut self) { self.thumbs.clear(); self.nav = None; self.tf = None; self.drag = Drag::None; self.poly.clear(); self.sym.cx = self.e.doc.w as f32 / 2.0; self.sym.cy = self.e.doc.h as f32 / 2.0; self.auto_rev = self.e.edits; self.fit(); }
    pub fn guard(&mut self, n: Next) { if self.board.is_some() { self.board_toggle(); } if self.e.changed { self.dialogs = Some(Dialog::Unsaved(n)); } else { self.proceed(n); } }
    pub fn proceed(&mut self, n: Next) { match n { Next::Quit => self.allow_close = true, Next::New => self.dialogs = Some(Dialog::New), Next::Open(Some(p)) => self.open_path(p), Next::Open(None) => self.open_dialog() } }

    // ================= Perintah =================
    pub fn run(&mut self, c: Cmd) {
        use Cmd::*; if self.e.stroking() { return; } let mid = matches!(self.dialogs, Some(Dialog::Filter { .. })); if mid || self.addon.run.is_some() || self.board.is_some() && self.board_run(c) { return; }
        if self.tf.is_some() { match c { Undo => return self.finish_tf(false), ZoomIn | ZoomOut | Fit | Z100 | FlipView | RotL | RotR | RotReset | Panels | Grid => {} _ => self.finish_tf(true) } }
        let (w0, h0) = (self.e.doc.w, self.e.doc.h); let (wf, hf) = (w0 as f64, h0 as f64); let act = self.e.doc.active; let col = self.color(); let ok = |s: &mut Self| match s.e.why_not() { Some(m) => { s.say(m); false } None => true };
        match c {
            New => self.guard(Next::New), Open => self.guard(Next::Open(None)), Save => self.save(false), SaveAs => self.save(true), Import => self.import_dialog(), Export => self.dialogs = Some(Dialog::Export { kind: 0, quality: 92.0, scale: 100.0, paper: true }), Quit => self.guard(Next::Quit),
            Undo => match self.e.undo() { Some(l) => self.say(tf("Urungkan: {0}", &[&tl(&l)])), None => self.say(tl("Tidak ada yang bisa diurungkan.")) }, Redo | Redo2 => match self.e.redo() { Some(l) => self.say(tf("Ulangi: {0}", &[&tl(&l)])), None => self.say(tl("Tidak ada yang bisa diulangi.")) },
            Cut => if ok(self) && self.copy(false) { self.e.clear(); }, Copy => { self.copy(false); } CopyMerged => { self.copy(true); } Paste => self.paste(), Clear => if ok(self) { self.e.clear() }, FillC => if ok(self) { self.e.fill(col); self.used_color(); },
            Transform => self.start_tf(), FlipLayerH | FlipLayerV => { if self.lockmsg() { return; } if self.e.begin_transform() { let b = self.e.tf.as_ref().unwrap().bbox; let (cx, cy) = ((b[0] + b[2]) as f64, (b[1] + b[3]) as f64); let h = c == FlipLayerH; self.e.update_transform(if h { M3::t(cx, 0.) * M3::s(-1., 1.) } else { M3::t(0., cy) * M3::s(1., -1.) }, true); self.e.end_transform(true, label(c).0); } }
            Prefs => self.dialogs = Some(Dialog::Prefs), CanvasSize => self.dialogs = Some(Dialog::Canvas { w: w0, h: h0, ax: 1, ay: 1 }), ImageSize => self.dialogs = Some(Dialog::Image { w: w0, h: h0, lock: true }),
            Crop => match self.e.doc.sel.as_ref().map(|s| s.bbox) { Some(b) => { self.e.remap(b[2] - b[0], b[3] - b[1], M3::t(-b[0] as f64, -b[1] as f64), label(c).0); self.fit(); } None => self.say(tl("Buat seleksi dulu.")) },
            RotCw => { self.e.remap(h0, w0, M3([0., 1., 0., -1., 0., 0., hf, 0., 1.]), label(c).0); self.fit(); } RotCcw => { self.e.remap(h0, w0, M3([0., -1., 0., 1., 0., 0., 0., wf, 1.]), label(c).0); self.fit(); } FlipH => self.e.remap(w0, h0, M3([-1., 0., 0., 0., 1., 0., wf, 0., 1.]), label(c).0), FlipV => self.e.remap(w0, h0, M3([1., 0., 0., 0., -1., 0., 0., hf, 1.]), label(c).0),
            AddLayer => self.e.add_layer(), AddFolder => self.e.add_group(), Dup => self.e.duplicate(), Del => if self.e.active().is_some_and(|l| l.locked) { self.say(tl("Layer terkunci.")) } else if self.e.active().is_some() { self.e.remove() }, Merge => if let Err(m) = self.e.merge_down() { self.say(m) }, Stamp => self.e.flatten(true), Flatten => self.e.flatten(false),
            AddMask => self.e.add_mask(), ApplyMask => self.e.apply_mask(), DelMask => self.e.set(act, "Hapus mask", None, |l| { l.mask = None; l.edit_mask = false; }), Clip => self.e.set(act, "Clipping", None, |l| l.clip = !l.clip), LockAlpha => self.e.set(act, "Kunci alpha", None, |l| l.lock_alpha = !l.lock_alpha), Raster => self.e.set(act, "Rasterkan teks", None, |l| l.text = None),
            Up => self.e.nudge_layer(true), Down => self.e.nudge_layer(false), SelUp | SelDown => { let mut v = vec![]; fn f(l: &[Layer], v: &mut Vec<u32>) { for x in l { if x.group && x.open { f(&x.children, v); } v.push(x.id); } } f(&self.e.doc.root, &mut v); if let Some(i) = v.iter().position(|&i| i == act) { let j = if c == SelUp { i + 1 } else { i.wrapping_sub(1) }; if let Some(&n) = v.get(j) { self.e.doc.active = n; self.scroll_to = Some(n); } } }
            All => self.e.select_all(), Desel => self.e.deselect(), Invert => self.e.invert_sel(), Grow | Shrink | Feather => if self.e.doc.sel.is_some() { self.dialogs = Some(Dialog::SelNum { what: match c { Grow => 0, Shrink => 1, _ => 2 }, px: 5.0 }) } else { self.say(tl("Buat seleksi dulu.")) }, FromLayer => self.e.sel_from_layer(),
            FHsl | FBc | FBlur | FSharp | FInv | FLine | FPost => { if !ok(self) || !self.e.begin_filter() { return; } let (k, p) = match c { FHsl => (0, [0.; 4]), FBc => (1, [0.; 4]), FBlur => (2, [6., 0., 0., 0.]), FSharp => (3, [2., 1., 0., 0.]), FInv => (4, [0.; 4]), FLine => (5, [0.85, 0.35, 0., 0.]), _ => (6, [4., 0., 0., 0.]) }; self.e.update_filter(k, p); if k == 4 { self.e.end_filter(true, "Balik warna"); } else { self.dialogs = Some(Dialog::Filter { kind: k, p }); } }
            ZoomIn => self.zoom_at(self.canvas.center(), 1.25), ZoomOut => self.zoom_at(self.canvas.center(), 0.8), Fit => self.fit(), Z100 => { let c = self.canvas.center(); let k = 1.0 / self.e.view.zoom; self.zoom_at(c, k); } FlipView => { let c = self.canvas.center(); let d = self.to_doc(c); self.e.view.flip ^= true; self.keep(d, c); } RotL => self.rotate_view(-15f64.to_radians()), RotR => self.rotate_view(15f64.to_radians()), RotReset => { let r = self.e.view.rot; self.rotate_view(-r); }
            Grid => { self.e.grid = if self.e.grid > 0.0 { 0.0 } else { 100.0 }; self.e.need_view = true; } Panels => self.panels ^= true, Papan => self.board_toggle(), Penuh => self.flip_full = true, Rekam => self.rec_toggle(), Jeda => if let Some(r) = &self.rec { r.clock.pause(!r.clock.paused()); }, PagePrev | PageNext | TLaser => {} Keys => self.dialogs = Some(Dialog::Keys), About => self.dialogs = Some(Dialog::About),
            Smaller | Bigger => { let k = if c == Bigger { 1.15 } else { 1.0 / 1.15 }; if self.tool == Tool::Shape { self.p.shape_w = (self.p.shape_w * k).clamp(1.0, 200.0); } else if let Some(g) = self.group() { let i = self.brush_idx(g); let b = &mut self.p.brushes[i]; let n = (b.size * k).clamp(0.7, 1000.0); b.size = if n < 10.0 { (n * 10.0).round() / 10.0 } else { n.round() }; if (b.size - n / k).abs() < 0.05 { b.size += if c == Bigger { 0.2 } else { -0.2 }; } } }
            Swap => { std::mem::swap(&mut self.p.main, &mut self.p.sub); self.hsv = w::rgb2hsv(self.color(), self.hsv[0]); } Transp => self.which = if self.which == 2 { 0 } else { 2 },
            t => if let Some(x) = TOOLS.iter().find(|x| x.2 == t) { self.set_tool(x.0) },
        }
    }
    pub fn lockmsg(&mut self) -> bool { let mut m = None; match self.e.active() { None => m = Some(tl("Pilih layer dulu.").to_string()), Some(l) => walk(std::slice::from_ref(l), &mut |x| if x.locked { m = Some(tf("\"{0}\" terkunci.", &[&x.name])) }) } if let Some(m) = m { self.say(m); true } else { false } }
    fn copy(&mut self, merged: bool) -> bool { match self.e.grab(merged) { Some((px, b)) => { let (cw, ch) = (b[2] - b[0], b[3] - b[1]); if let Ok(mut c) = arboard::Clipboard::new() { let _ = c.set_image(arboard::ImageData { width: cw as usize, height: ch as usize, bytes: px.clone().into() }); } self.clip = Some((px, cw, ch, b[0], b[1])); self.say(tl("Disalin.")); true } None => { self.say(tl("Tidak ada piksel untuk disalin.")); false } } }
    fn paste(&mut self) {
        let sys = arboard::Clipboard::new().ok().and_then(|mut c| c.get_image().ok()).map(|i| (i.bytes.into_owned(), i.width as i32, i.height as i32));
        let own = self.clip.clone().filter(|c| sys.as_ref().is_none_or(|s| (s.1, s.2) == (c.1, c.2))); let (dw, dh) = (self.e.doc.w, self.e.doc.h);
        let (mut p, iw, ih, x, y) = match (own, sys) { (Some(c), _) => c, (_, Some((p, a, b))) => (p, a, b, (dw - a) / 2, (dh - b) / 2), _ => return self.say(tl("Tidak ada gambar di clipboard.")) }; pixels::premul(&mut p); self.e.add_image(tl("Tempelan"), &p, iw, ih, x, y, None);
    }

    // ================= Transformasi =================
    pub fn start_tf(&mut self) { if self.lockmsg() { return; } if !self.e.begin_transform() { return self.say(tl("Layer kosong, tidak ada yang bisa ditransformasi.")); } let b = self.e.tf.as_ref().unwrap().bbox.map(|v| v as f64); let q = [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]]; self.tf = Some(TfUi { base: q, q, q0: q }); }
    pub fn apply_tf(&mut self) { let Some(t) = &self.tf else { return }; let (dx, dy) = (t.q[0][0] - t.base[0][0], t.q[0][1] - t.base[0][1]); let shift = (0..4).all(|i| (t.q[i][0] - t.base[i][0] - dx).abs() < 1e-6 && (t.q[i][1] - t.base[i][1] - dy).abs() < 1e-6); let m = if shift { M3::t(dx.round(), dy.round()) } else { M3::quad(t.q) * M3::quad(t.base).inv() }; if m.0.iter().all(|v| v.is_finite()) { self.e.update_transform(m, shift || self.p.nearest); } }
    pub fn finish_tf(&mut self, ok: bool) { self.tf = None; self.drag = Drag::None; self.e.end_transform(ok, "Transformasi"); }
    fn grab_at(&self, p: Pos2) -> Grab {
        let t = self.tf.as_ref().unwrap(); let s = t.q.map(|q| self.to_screen(q)); for i in 0..4 { if s[i].distance(p) < 11.0 { return Grab::Corner(i); } } for i in 0..4 { if (s[i] + (s[(i + 1) % 4] - s[i]) * 0.5).distance(p) < 10.0 { return Grab::Edge(i); } }
        let d = self.to_doc(p); let (mut pos, mut neg) = (false, false); for i in 0..4 { let (a, b) = (t.q[i], t.q[(i + 1) % 4]); let c = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]); pos |= c > 0.0; neg |= c < 0.0; } if !(pos && neg) { Grab::Move(d) } else { let c = center(&t.q); Grab::Rot(c, (d[1] - c[1]).atan2(d[0] - c[0])) }
    }
    fn drag_tf(&mut self, g: Grab, p: Pos2, m: Modifiers) {
        let d = self.to_doc(p); let t = self.tf.as_mut().unwrap(); let q0 = t.q0; let map = |f: &dyn Fn([f64; 2]) -> [f64; 2]| q0.map(f);
        t.q = match g {
            Grab::Move(s) => { let (mut dx, mut dy) = ((d[0] - s[0]).round(), (d[1] - s[1]).round()); if m.shift { if dx.abs() > dy.abs() { dy = 0.0 } else { dx = 0.0 } } map(&|q| [q[0] + dx, q[1] + dy]) }
            Grab::Rot(c, a0) => { let mut a = (d[1] - c[1]).atan2(d[0] - c[0]) - a0; if m.shift { let s = 15f64.to_radians(); a = (a / s).round() * s; } let (s, k) = a.sin_cos(); map(&|q| { let (x, y) = (q[0] - c[0], q[1] - c[1]); [c[0] + x * k - y * s, c[1] + x * s + y * k] }) }
            Grab::Corner(i) if m.command => { let mut q = q0; q[i] = d; q }
            Grab::Corner(_) | Grab::Edge(_) => {   // skala dalam kerangka kotak itu sendiri
                let f = M3::quad(q0); let inv = f.inv(); let u = inv.ap(d); let (sx, sy, px, py) = match g { Grab::Corner(i) => { let c = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]][i]; let o = [1.0 - c[0], 1.0 - c[1]]; let (a, b) = ((u[0] - o[0]) / (c[0] - o[0]), (u[1] - o[1]) / (c[1] - o[1])); if m.shift { (a, b, o[0], o[1]) } else { let k = if a.abs() > b.abs() { a } else { b }; (k, k, o[0], o[1]) } } Grab::Edge(i) => match i { 0 => (1., 1. - u[1], 0., 1.), 1 => (u[0], 1., 0., 0.), 2 => (1., u[1], 0., 0.), _ => (1. - u[0], 1., 1., 0.) }, _ => unreachable!() };
                let z = |v: f64| if v.abs() < 0.01 { 0.01 } else { v }; let s = M3::t(px, py) * M3::s(z(sx), z(sy)) * M3::t(-px, -py); [[0., 0.], [1., 0.], [1., 1.], [0., 1.]].map(|c| f.ap(s.ap(c)))
            }
        }; self.apply_tf();
    }

    // ================= Input kanvas =================
    pub fn keys(&mut self, ctx: &Context) {
        if self.dialogs.is_none() && !ctx.text_edit_focused() && ctx.input(|i| i.key_pressed(Key::Tab)) { ctx.memory_mut(|m| { m.move_focus(FocusDirection::None); if let Some(f) = m.focused() { m.surrender_focus(f); } }); } // Tab milik kita: jangan pindahkan fokus ke tombol, nanti shortcut lain mati
        if ctx.egui_wants_keyboard_input() || self.dialogs.is_some() || self.addon.run.is_some() { return; }
        let (esc, enter, arrows, m) = ctx.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter), [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown].map(|k| i.key_pressed(k)), i.modifiers));
        if esc { if self.e.stroking() { self.e.cancel_stroke(); self.drag = Drag::None; } else if self.tf.is_some() { self.finish_tf(false); } else if !self.poly.is_empty() { self.poly.clear(); } else if !matches!(self.drag, Drag::None) { self.drag = Drag::None; } }
        if enter { if self.tf.is_some() { self.finish_tf(true); } else if self.poly.len() > 2 { self.close_poly(); } }
        for (i, on) in arrows.into_iter().enumerate() { if !on || self.e.stroking() { continue; } let k = if m.shift { 10.0 } else { 1.0 }; let (dx, dy) = [(-k, 0.), (k, 0.), (0., -k), (0., k)][i]; if let Some(t) = &mut self.tf { t.q = t.q.map(|q| [q[0] + dx, q[1] + dy]); self.apply_tf(); } else if self.tool == Tool::Move && !self.lockmsg() && self.e.begin_transform() { self.e.update_transform(M3::t(dx, dy), true); self.e.end_transform(true, "Pindah"); } }
        // Salin/tempel datang sebagai event khusus dari egui
        let clip = ctx.input(|i| i.events.iter().find_map(|e| match e { Event::Copy => Some(if i.modifiers.shift { Cmd::CopyMerged } else { Cmd::Copy }), Event::Cut => Some(Cmd::Cut), Event::Paste(_) => Some(Cmd::Paste), Event::Key { key: Key::V, pressed: true, repeat: false, modifiers, .. } if modifiers.command => Some(Cmd::Paste), _ => None }));
        if let Some(c) = clip { self.run(c); }
        let mut hit = None; ctx.input(|i| for e in &i.events { if let Event::Key { key, pressed: true, modifiers: m, repeat, .. } = e { let mut best: Option<Cmd> = None; for (c, _, s) in CMDS { if matches!(c, Cmd::Copy | Cmd::Cut | Cmd::Paste | Cmd::CopyMerged) { continue; } if let Some((x, k)) = parse_key(s) { if k == *key && m.command == x.command && m.shift == x.shift && m.alt == x.alt { best = Some(*c); break; } } } if let Some(c) = best { if !repeat || matches!(c, Cmd::Undo | Cmd::Redo | Cmd::Redo2 | Cmd::Bigger | Cmd::Smaller | Cmd::ZoomIn | Cmd::ZoomOut | Cmd::RotL | Cmd::RotR) { hit = Some(c); } } } });
        if let Some(c) = hit { self.run(c); }
    }
    fn events(&mut self, ctx: &Context) -> Vec<Ev> {
        let pens = pen::drain(); let ppp = self.ppp; let dt = ctx.input(|i| i.stable_dt).min(0.05); let mut v = vec![];
        if !pens.is_empty() {
            self.pen_seen = true; for s in pens { let pos = pos2(s.x, s.y) / ppp; let pos = pos2(pos.x, pos.y); let d = s.ms.wrapping_sub(self.pen_ms).min(60) as f32 / 1000.0; self.pen_ms = s.ms; self.hover = s.in_range.then_some(pos); let btn = if s.barrel { PointerButton::Secondary } else { PointerButton::Primary }; let k = match (self.pen_down, s.contact) { (false, true) => K::Down, (true, false) => K::Up, _ => K::Move }; self.pen_down = s.contact; v.push(Ev { k, pos, p: s.pressure, btn, pen: true, eraser: s.eraser, dt: d.max(0.001) }); } return v;
        }
        if self.pen_down { return v; }
        ctx.input(|i| { let finger = i.events.iter().any(|e| matches!(e, Event::Touch { .. })); let n = i.events.iter().filter(|e| matches!(e, Event::PointerMoved(_))).count().max(1) as f32; let btn = if finger && !self.p.finger_draw { PointerButton::Middle } else { PointerButton::Primary };
            for e in &i.events { match e { Event::PointerMoved(p) => { self.hover = Some(*p); v.push(Ev { k: K::Move, pos: *p, p: 1.0, btn, pen: false, eraser: false, dt: dt / n }); } Event::PointerButton { pos, button, pressed, .. } => v.push(Ev { k: if *pressed { K::Down } else { K::Up }, pos: *pos, p: 1.0, btn: if *button == PointerButton::Primary { btn } else { *button }, pen: false, eraser: false, dt: 0.001 }), Event::PointerGone => self.hover = None, _ => {} } } }); v
    }
    pub fn canvas_input(&mut self, ui: &Ui, resp: &Response) {
        let ctx = ui.ctx().clone(); let blocked = self.dialogs.is_some() || self.addon.run.is_some() || Popup::is_any_open(&ctx); let evs = self.events(&ctx); let m = ctx.input(|i| i.modifiers); let space = !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_down(Key::Space));
        if let Some(t) = ctx.multi_touch() { if !blocked && resp.rect.contains(t.center_pos) { if self.e.stroking() { self.e.cancel_stroke(); } self.drag = Drag::None; self.gesture = true; let d = self.to_doc(t.center_pos - t.translation_delta); self.e.view.zoom = (self.e.view.zoom * t.zoom_delta as f64).clamp(0.02, 64.0); self.e.view.rot += t.rotation_delta as f64 * if self.e.view.flip { -1.0 } else { 1.0 }; self.keep(d, t.center_pos); return; } }
        if self.gesture { if evs.iter().any(|e| e.k == K::Up) { self.gesture = false; } return; }
        for e in &evs { match e.k {
            K::Down => { if !blocked && matches!(self.drag, Drag::None) && resp.rect.contains(e.pos) && ctx.layer_id_at(e.pos).is_none_or(|l| l == ui.layer_id()) { ctx.memory_mut(|m| if let Some(f) = m.focused() { m.surrender_focus(f) }); self.down(*e, m, space); } }
            K::Move => self.moved(*e, m), K::Up => self.up(*e, m),
        } }
        if let Drag::Stroke { gen, last, .. } = &mut self.drag { let now = ctx.input(|i| i.time); if evs.is_empty() { gen.idle((now - *last).min(0.05) as f32); } *last = now; let d = gen.take(); self.e.add_dabs(&d); self.e.flush_stroke(); }
        if resp.double_clicked() && self.poly.len() > 2 { self.close_poly(); }
        if resp.contains_pointer() && !blocked && !self.e.stroking() { let (s, z) = ctx.input(|i| (i.smooth_scroll_delta(), i.zoom_delta())); let p = self.hover.unwrap_or(resp.rect.center()); if z != 1.0 { self.zoom_at(p, z as f64); } else if s.y != 0.0 { if m.alt { self.rotate_view(s.y as f64 * 0.004); } else { self.zoom_at(p, (s.y as f64 * 0.0035).exp()); } } }
        if !matches!(self.drag, Drag::None) { ctx.request_repaint(); }
    }
    fn down(&mut self, ev: Ev, m: Modifiers, space: bool) {
        let d = self.to_doc(ev.pos); let f = [d[0] as f32, d[1] as f32]; let c = self.canvas.center(); let ang = |p: Pos2| ((p.y - c.y) as f64).atan2((p.x - c.x) as f64); let paint = self.group().is_some();
        if ev.btn == PointerButton::Middle || (space && !m.any()) || (self.tool == Tool::Hand && ev.btn == PointerButton::Primary) { self.drag = Drag::Pan(ev.pos); return; }
        if space && m.command || self.tool == Tool::Zoom && ev.btn == PointerButton::Primary { self.drag = Drag::ZoomD(ev.pos, self.e.view.zoom, d); return; } if space && m.shift || self.tool == Tool::Rotate && ev.btn == PointerButton::Primary { self.drag = Drag::RotD(ang(ev.pos), self.e.view.rot); return; }
        if self.tf.is_some() { if ev.btn == PointerButton::Primary { let g = self.grab_at(ev.pos); let t = self.tf.as_mut().unwrap(); t.q0 = t.q; self.drag = Drag::Tf(g); } return; }
        if paint && m.command && m.alt { self.drag = Drag::Size(ev.pos, self.brush().size); return; }
        if ev.btn != PointerButton::Primary || self.tool == Tool::Pick || (m.alt && !matches!(self.tool, Tool::Select | Tool::Wand)) { self.drag = Drag::Pick; self.pick_at(d); return; }
        let op = match (m.shift, m.alt) { (true, true) => SelOp::And, (true, _) => SelOp::Add, (_, true) => SelOp::Sub, _ => SelOp::Replace }; let writes = !matches!(self.tool, Tool::Select | Tool::Wand | Tool::Move | Tool::Text | Tool::Laser); if writes { if let Some(msg) = self.e.why_not() { return self.say(msg); } }
        match self.tool {
            Tool::Paint(g) => self.start_stroke(if ev.eraser { Group::Eraser } else { g }, f, ev, m.shift),
            Tool::LassoFill => self.drag = Drag::LassoFill(vec![f]), Tool::Gradient | Tool::Shape => self.drag = Drag::Line(f, f), Tool::Laser => { self.drag = Drag::Laser; self.trail(f, true); }
            Tool::Fill => { let p = &self.p; let o = pixels::Flood { tol: p.fill_tol, gap: p.fill_gap, expand: p.fill_expand, contiguous: p.fill_contig }; if let Some(mk) = self.e.flood(d[0], d[1], p.fill_src, o) { let c = self.color(); self.e.apply_mask_color(&mk, c, self.which == 2, 1.0, "Ember"); self.used_color(); } }
            Tool::Wand => { let p = &self.p; let o = pixels::Flood { tol: p.fill_tol, gap: p.fill_gap, expand: p.wand_expand, contiguous: p.fill_contig }; if let Some(mk) = self.e.flood(d[0], d[1], p.fill_src, o) { self.e.select(Some(mk), op, "Tongkat ajaib"); } }
            Tool::Select => if self.p.sel_kind == SelKind::Poly { if self.poly.is_empty() { self.poly_op = op; } let near = self.poly.first().is_some_and(|a| self.to_screen([a[0] as f64, a[1] as f64]).distance(ev.pos) < 9.0); if near && self.poly.len() > 2 { self.close_poly(); } else { self.poly.push(f); } } else { self.drag = Drag::Sel(self.p.sel_kind, vec![f, f], op); },
            Tool::Move => if !self.lockmsg() { if self.e.begin_transform() { self.drag = Drag::Move(d); } else { self.say(tl("Layer kosong.")); } },
            Tool::Text => { let hit = self.e.active().filter(|l| l.text.is_some()).map(|l| (l.id, l.text.clone().unwrap())); let t = hit.filter(|(_, t)| f[1] > t.y - t.size && f[1] < t.y + t.size * t.spacing * (t.text.lines().count() as f32 + 0.5) && f[0] > t.x - t.size); let color = self.color(); self.dialogs = Some(match t { Some((id, t)) => Dialog::Text { t, id: Some(id), filter: String::new() }, None => Dialog::Text { t: TextInfo { text: String::new(), font: "Segoe UI".into(), size: (self.e.doc.h as f32 * 0.035).round().max(16.0), bold: false, italic: false, align: 0, spacing: 1.3, color, x: f[0], y: f[1] }, id: None, filter: String::new() } }); }
            _ => {}
        }
    }
    fn start_stroke(&mut self, g: Group, f: [f32; 2], ev: Ev, line: bool) {
        let mut b = self.p.brushes[self.brush_idx(g)].clone(); let erase = g == Group::Eraser || self.which == 2 && b.mix == Mix::None || self.which == 2 && b.mix == Mix::Paint; if erase { b.mix = Mix::None; b.color_jitter = 0.0; }
        let t = self.e.target().unwrap(); let l = self.e.active().unwrap(); let lock = l.lock_alpha && !(l.edit_mask && l.mask.is_some()); let mut taper = (b.taper_in * b.size * 8.0, b.taper_out * b.size * 8.0); if !ev.pen && self.p.mouse_taper && self.board.is_none() && b.p_size && !line && g != Group::Eraser { taper = (taper.0.max(b.size * 2.5), taper.1.max(b.size * 4.0)); }
        b.stab = (b.stab + self.p.stab_extra).min(1.0); let p = self.curve(ev.p); let color = self.color(); let opacity = b.opacity; let mix = b.mix != Mix::None;
        let mut gen = if let (true, Some(a)) = (line, self.last_pos) { let mut g = StrokeGen::new(&b, color, self.sym, (0.0, 0.0), a[0], a[1], p); g.line_to(f[0], f[1], p); g } else { StrokeGen::new(&b, color, self.sym, taper, f[0], f[1], p) };
        self.e.begin_stroke(StrokeOpt { tex: t, erase, lock, opacity, brush: b }); let d = gen.take(); self.e.add_dabs(&d); self.drag = Drag::Stroke { gen, last: 0.0, mix }; if !erase { self.used_color(); }
    }
    fn curve(&self, p: f32) -> f32 { p.clamp(0.0, 1.0).powf(self.p.gamma) }
    fn pick_at(&mut self, d: [f64; 2]) { if let Some(c) = self.e.pick(d[0], d[1], self.p.pick_layer) { if self.which == 2 { self.which = 0; } self.set_color(c); } }
    fn moved(&mut self, ev: Ev, m: Modifiers) {
        let d = self.to_doc(ev.pos); let f = [d[0] as f32, d[1] as f32]; let p = self.curve(ev.p); if ev.pen { self.pressure = ev.p; } let mut drag = std::mem::replace(&mut self.drag, Drag::None);
        match &mut drag {
            Drag::Stroke { gen, .. } => gen.push(f[0], f[1], p, ev.dt),
            Drag::Pan(l) => { let a = self.to_doc(*l); self.keep(a, ev.pos); *l = ev.pos; }
            Drag::ZoomD(s, z, at) => { self.e.view.zoom = (*z * ((ev.pos.x - s.x) as f64 * 0.008).exp()).clamp(0.02, 64.0); let (at, s) = (*at, *s); self.keep(at, s); }
            Drag::RotD(a0, r0) => { let c = self.canvas.center(); let a = ((ev.pos.y - c.y) as f64).atan2((ev.pos.x - c.x) as f64); let dd = self.to_doc(c); let mut r = *r0 + (a - *a0) * if self.e.view.flip { -1.0 } else { 1.0 }; if m.shift { let s = 15f64.to_radians(); r = (r / s).round() * s; } self.e.view.rot = r; self.keep(dd, c); }
            Drag::Sel(SelKind::Lasso, v, _) | Drag::LassoFill(v) => v.push(f), Drag::Sel(_, v, op) => { let a = v[0]; v[1] = if m.shift && *op == SelOp::Replace { square(a, f) } else { f }; }
            Drag::Line(a, b) => *b = if m.shift { if self.tool == Tool::Shape && !self.p.shape.open() { square(*a, f) } else { snap(*a, f) } } else { f },
            Drag::Move(s) => { let (mut dx, mut dy) = ((d[0] - s[0]).round(), (d[1] - s[1]).round()); if m.shift { if dx.abs() > dy.abs() { dy = 0.0 } else { dx = 0.0 } } self.e.update_transform(M3::t(dx, dy), true); }
            Drag::Tf(g) => self.drag_tf(*g, ev.pos, m), Drag::Pick => self.pick_at(d), Drag::Size(s, z) => { let i = self.brush_idx(self.group().unwrap_or(Group::Pen)); self.p.brushes[i].size = (*z * ((ev.pos.x - s.x) * 0.01).exp()).clamp(0.7, 1000.0).round().max(1.0); } Drag::Laser => self.trail(f, false), Drag::None => {}
        } self.drag = drag;
    }
    fn up(&mut self, ev: Ev, m: Modifiers) {
        let (dw, dh) = (self.e.doc.w, self.e.doc.h); let col = self.color(); let er = self.which == 2;
        match std::mem::replace(&mut self.drag, Drag::None) {
            Drag::Stroke { mut gen, mix, .. } => { let redo = gen.finish(); if let (Some(all), false) = (redo, mix) { self.e.restart_dabs(); self.e.add_dabs(&all); } else { let d = gen.take(); self.e.add_dabs(&d); } self.last_pos = Some(gen.pos()); self.e.end_stroke("Goresan"); }
            Drag::ZoomD(s, _, _) => if s.distance(ev.pos) < 3.0 { self.zoom_at(ev.pos, if m.alt { 0.667 } else { 1.5 }); },
            Drag::Sel(k, v, op) => { let tiny = k != SelKind::Lasso && (v[0][0] - v[1][0]).abs() < 1.0 && (v[0][1] - v[1][1]).abs() < 1.0; if tiny || v.len() < 2 { if op == SelOp::Replace { self.e.deselect(); } return; }
                let (path, aa) = match k { SelKind::Rect => (raster::shape(raster::Shape::Rect, v[0].map(f32::round), v[1].map(f32::round), 0.0, 4), false), SelKind::Ellipse => (raster::shape(raster::Shape::Ellipse, v[0], v[1], 0.0, 4), true), _ => (raster::polygon(&v, true), true) }; if let Some(p) = path { self.e.select(Some(raster::fill(&p, dw, dh, aa)), op, "Seleksi"); } }
            Drag::LassoFill(v) => if v.len() > 2 { if let Some(p) = raster::polygon(&v, true) { self.e.apply_mask_color(&raster::fill(&p, dw, dh, true), col, er, 1.0, "Isi laso"); self.used_color(); } },
            Drag::Line(a, b) => { if (a[0] - b[0]).hypot(a[1] - b[1]) < 1.0 { return; }
                if self.tool == Tool::Gradient { let c0 = [col[0], col[1], col[2], 1.0]; let o = if self.which == 1 { self.p.main } else { self.p.sub }; let c1 = if self.p.grad_alpha { [col[0], col[1], col[2], 0.0] } else { [o[0], o[1], o[2], 1.0] }; let g = raster::gradient(dw, dh, a, b, c0, c1, self.p.grad_radial); self.e.apply_rgba(&g, er, "Gradasi"); }
                else if let Some(p) = raster::shape(self.p.shape, a, b, if self.p.shape == raster::Shape::Arrow { self.p.shape_w } else { self.p.shape_round }, self.p.shape_sides) { let line = self.p.shape_line || self.p.shape.open(); let fill = self.p.shape_fill && !self.p.shape.open(); if fill { let mut k = raster::fill(&p, dw, dh, true); let c = if line { self.p.sub } else { col }; if line && !er { self.e.apply_mask_color(&k, c, false, 1.0, "Isi bentuk"); } else { if line { for (a, b) in k.iter_mut().zip(raster::stroke(&p, self.p.shape_w, dw, dh)) { *a = (*a).max(b); } } return self.e.apply_mask_color(&k, c, er, 1.0, "Bentuk"); } } if line || !fill { self.e.apply_mask_color(&raster::stroke(&p, self.p.shape_w, dw, dh), col, er, 1.0, "Bentuk"); } } self.used_color(); }
            Drag::Move(_) => self.e.end_transform(true, "Pindah"), Drag::Pick => self.used_color(), _ => {}
        }
    }
    fn close_poly(&mut self) { let v = std::mem::take(&mut self.poly); if let Some(p) = raster::polygon(&v, true) { self.e.select(Some(raster::fill(&p, self.e.doc.w, self.e.doc.h, true)), self.poly_op, "Seleksi poligon"); } }
    /// Buat atau perbarui layer teks.
    pub fn commit_text(&mut self, t: TextInfo, id: Option<u32>) -> bool {
        let Some((db, _)) = self.fonts.get() else { self.say(tl("Font masih dimuat, coba lagi sebentar.")); return false }; let (dw, dh) = (self.e.doc.w, self.e.doc.h); let Some(m) = raster::text(db, &t, dw, dh) else { self.say(tl("Teks masih kosong.")); return false }; let c = w::rgb32(t.color);
        let px: Vec<u8> = m.iter().flat_map(|&a| { let k = |v: u8| ((v as u32 * a as u32 + 127) / 255) as u8; [k(c.r()), k(c.g()), k(c.b()), a] }).collect(); let name: String = t.text.lines().next().unwrap_or(tl("Teks")).chars().take(24).collect();
        match id { Some(id) => { let tex = self.e.layer_tex(); self.e.glx.write(&tex, &px, tex.full()); self.e.set(id, "Ubah teks", None, |l| { l.tex = Some(tex); l.name = name; l.text = Some(t); }); } None => self.on_page("Teks", |a| a.e.add_image(&name, &px, dw, dh, 0, 0, Some(t))) } true
    }
}
fn center(q: &[[f64; 2]; 4]) -> [f64; 2] { [q.iter().map(|p| p[0]).sum::<f64>() / 4.0, q.iter().map(|p| p[1]).sum::<f64>() / 4.0] }
fn square(a: [f32; 2], b: [f32; 2]) -> [f32; 2] { let (x, y) = (b[0] - a[0], b[1] - a[1]); let s = x.abs().max(y.abs()); [a[0] + s * x.signum(), a[1] + s * y.signum()] }
fn snap(a: [f32; 2], b: [f32; 2]) -> [f32; 2] { let (x, y) = (b[0] - a[0], b[1] - a[1]); let s = std::f32::consts::PI / 12.0; let t = (y.atan2(x) / s).round() * s; let l = x.hypot(y); [a[0] + t.cos() * l, a[1] + t.sin() * l] }
#[cfg(test)] mod tests { use super::*; #[test] fn shortcut_valid_dan_unik() { let mut s = std::collections::HashSet::new(); for (c, _, k) in CMDS { if !k.is_empty() { assert!(parse_key(k).is_some(), "{c:?} {k}"); assert!(s.insert(*k), "ganda: {k}"); } } } #[test] fn hex_ok() { assert_eq!(hex(parse_hex("#4538F5").unwrap()), "4538F5"); assert!(parse_hex("zz").is_none()); } }
