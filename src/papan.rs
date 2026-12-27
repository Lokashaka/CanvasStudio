//! Mode papan tulis untuk siaran dan mengajar, ditambah kendali perekam.
//! Papan tulis punya mesin gambar sendiri, jadi gambar yang sedang dikerjakan (beserta riwayat undo-nya) tidak tersentuh.
//! Isinya tersimpan otomatis di folder data. Satu halaman papan = satu layer.
use crate::app::*;
use crate::brush::{Brush, Group, SymMode, Symmetry};
use crate::engine::Engine;
use crate::lang::{tf, tl};
use crate::rekam::{self, News, Recorder};
use crate::widgets::{self as w, bar, icon, icon_btn, ACCENT, DIM, TEXT};
use crate::{files, io, raster};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Alat yang berbeda antara papan tulis dan gambar. Ditukar dengan isi `Prefs` saat berpindah mode.
#[derive(Clone, Serialize, Deserialize)] #[serde(default)]
pub struct Kit { brushes: Vec<Brush>, cur: std::collections::HashMap<Group, usize>, main: [f32; 3], sub: [f32; 3], shape: raster::Shape, shape_w: f32, shape_line: bool, shape_fill: bool, shape_round: f32, stab_extra: f32 }
impl Default for Kit {
    fn default() -> Self {
        let d = Brush::default; let brushes = vec![Brush { name: "Pena".into(), size: 7.0, min_size: 0.45, stab: 0.3, ..d() }, Brush { name: "Stabilo".into(), group: Group::Paint, size: 42.0, opacity: 0.4, p_size: false, stab: 0.3, ..d() }, Brush { name: "Penghapus".into(), group: Group::Eraser, size: 60.0, p_size: false, stab: 0.0, ..d() }];
        Kit { brushes, cur: Default::default(), main: INK[0], sub: [1.0, 0.84, 0.04], shape: raster::Shape::Arrow, shape_w: 7.0, shape_line: true, shape_fill: false, shape_round: 0.0, stab_extra: 0.0 }
    }
}
impl Prefs {
    fn swap_kit(&mut self) { let mut k = std::mem::take(&mut self.kit); macro_rules! s { ($($f:ident)*) => { $(std::mem::swap(&mut self.$f, &mut k.$f);)* } } s!(brushes cur main sub shape shape_w shape_line shape_fill shape_round stab_extra); self.kit = k; }
}

/// Sisi yang sedang tidak tampil: gambar selagi di papan tulis, papan tulis selagi menggambar.
pub struct Side { pub e: Engine, path: Option<std::path::PathBuf>, name: String, sym: Symmetry, tool: Tool, which: u8, auto_rev: usize }
#[derive(Default)] pub struct Board { pub hidden: bool, cover: f64, trail: Vec<([f32; 2], Instant, bool)> }

const FADE: f32 = 0.9;
const INK: [[f32; 3]; 2] = [[0.09, 0.1, 0.12], [1.0; 3]];
/// Putih, hitam, hijau papan kapur, dan hijau layar untuk chroma key.
pub const GROUNDS: [([f32; 3], &str); 4] = [([1.0; 3], "Putih"), ([0.075, 0.082, 0.1], "Hitam"), ([0.11, 0.25, 0.2], "Papan kapur"), ([0.0, 0.694, 0.251], "Layar hijau (chroma key)")];
const PATTERNS: [&str; 4] = ["Polos", "Kotak-kotak", "Titik-titik", "Bergaris"];
const COLORS: [[f32; 3]; 7] = [[0.9, 0.16, 0.2], [0.98, 0.5, 0.09], [1.0, 0.84, 0.04], [0.13, 0.68, 0.36], [0.16, 0.5, 0.98], [0.55, 0.3, 0.86], [0.93, 0.38, 0.66]];
fn tip(c: Cmd) -> String { let (a, b) = label(c); if b.is_empty() { tl(a).into() } else { format!("{}  ({b})", tl(a)) } }
fn sep(ui: &mut Ui, tall: bool) { let (r, _) = ui.allocate_exact_size(if tall { vec2(7.0, 26.0) } else { vec2(36.0, 7.0) }, Sense::hover()); let s = Stroke::new(1.0, Color32::from_gray(70)); if tall { ui.painter().vline(r.center().x, r.y_range(), s); } else { ui.painter().hline(r.shrink2(vec2(6.0, 0.0)).x_range(), r.center().y, s); } }
fn pill<R>(ctx: &Context, id: &'static str, at: Align2, off: Vec2, f: impl FnOnce(&mut Ui) -> R) -> R {
    Area::new(Id::unique(id)).order(Order::Middle).anchor(at, off).constrain(true).show(ctx, |ui| Frame::new().fill(Color32::from_gray(32)).stroke(Stroke::new(1.0, Color32::from_gray(66))).corner_radius(12).inner_margin(6).shadow(Shadow { offset: [0, 3], blur: 14, spread: 0, color: Color32::from_black_alpha(80) }).show(ui, |ui| { ui.spacing_mut().item_spacing = vec2(3.0, 3.0); f(ui) }).inner).inner
}
fn swatch(ui: &mut Ui, c: [f32; 3], on: bool, name: &str) -> Response { let (r, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click()); let p = ui.painter(); p.circle(r.center(), if on || resp.hovered() { 10.5 } else { 9.5 }, w::rgb32(c), Stroke::new(1.0, Color32::from_white_alpha(70))); if on { p.circle_stroke(r.center(), 13.0, Stroke::new(2.0, Color32::WHITE)); } resp.widget_info(|| WidgetInfo::selected(Role::Button, true, on, name)); resp }

impl App {
    /// Pengaturan yang ditulis ke file: selalu dengan alat gambar di tempatnya.
    pub fn prefs_out(&self) -> Prefs { let mut p = self.p.clone(); if self.board.is_some() { p.swap_kit(); } p }
    pub fn board_toggle(&mut self) {
        if self.e.stroking() { self.e.cancel_stroke(); } if self.tf.is_some() { self.finish_tf(true); } if self.e.busy() { return; } let enter = self.board.is_none(); let first = self.other.is_none();
        if enter { if self.p.autosave_min > 0.0 && self.e.changed && self.e.edits != self.auto_rev { self.auto_rev = self.e.edits; self.last_auto = Instant::now(); self.write_doc(files::autosave_path(), true); } } else { self.board_save(); }
        let mut s = match self.other.take() { Some(s) => s, None => match Engine::new(self.e.glx.gl.clone(), 16, 16) { Ok(e) => Box::new(Side { e, path: None, name: String::new(), sym: Symmetry { mode: SymMode::Off, ..self.sym }, tool: Tool::Paint(Group::Pen), which: 0, auto_rev: 0 }), Err(m) => return self.say(m) } };
        macro_rules! s { ($($f:ident)*) => { $(std::mem::swap(&mut self.$f, &mut s.$f);)* } } s!(e path name sym tool which auto_rev); self.other = Some(s); self.p.swap_kit(); self.board = enter.then(Board::default);
        self.drag = Drag::None; self.poly.clear(); self.last_pos = None; self.view_id = None; self.thumbs.clear(); self.nav = None; self.hsv = w::rgb2hsv(self.color(), self.hsv[0]); self.e.need_view = true;
        if enter { if first { self.board_open(); self.say(tl("Tab: sembunyikan bilah alat. F2: kembali ke gambar.")); } self.board_paper(); }
    }
    /// Papan tulis terakhir, atau papan baru selebar jendela.
    fn board_open(&mut self) {
        let p = files::board_path(); let old = std::fs::read(&p).ok().map(|d| io::decode(&d).and_then(|d| if d.layers.is_empty() || d.layers.iter().any(|l| l.p.group || l.tex.is_none()) { Err(String::new()) } else { self.load_raw(d) }));
        match old { Some(Ok(())) => {} o => { if o.is_some() { let _ = std::fs::rename(&p, p.with_file_name("papan-rusak.cstudio")); } let k = (self.screen.x / self.screen.y.max(1.0)).clamp(0.6, 2.5); self.e.new_doc((1440.0 * k / 2.0).round() as i32 * 2, 1440, 96, GROUNDS[0].0, true); self.after_open(); } }
        self.name = tl("Papan tulis").into(); let i = self.e.page().0; self.e.page_go(i);
    }
    pub fn board_save(&mut self) { if self.e.edits != self.auto_rev { self.auto_rev = self.e.edits; self.write_doc(files::board_path(), true); } }
    pub fn finish_jobs(&mut self) { let t = Instant::now(); while self.jobs.running > 0 && t.elapsed().as_secs() < 20 { std::thread::sleep(std::time::Duration::from_millis(5)); self.poll_jobs(); } }
    fn board_paper(&mut self) { self.p.board_bg = self.p.board_bg.min(GROUNDS.len() - 1); let c = GROUNDS[self.p.board_bg].0; self.e.doc.paper = c; self.e.doc.paper_on = true; self.e.board = Some(self.p.board_pattern.min(3)); self.e.invalidate(None); }
    /// Tinta dasar yang terbaca di atas latar sekarang.
    fn ink(&self) -> [f32; 3] { INK[(self.p.board_bg != 0) as usize] }
    pub fn board_ground(&mut self, i: usize) { let old = self.ink(); self.p.board_bg = i; if self.p.main == old { self.p.main = self.ink(); } self.board_paper(); }
    /// Papan selalu memenuhi layar: tidak ada tepi kosong saat digeser atau diperkecil.
    pub fn board_view(&mut self) {
        if !self.canvas.is_finite() { return; } let (vw, vh) = self.vsize(); let (dw, dh) = (self.e.doc.w as f64, self.e.doc.h as f64); let Some(b) = &mut self.board else { return }; let v = &mut self.e.view; let old = (v.cx, v.cy, v.zoom, v.rot, v.flip); if vw < 1.0 || vh < 1.0 { return; }
        let cover = (vw / dw).max(vh / dh); if v.zoom < cover || (v.zoom - b.cover).abs() < 1e-9 { if v.zoom <= 0.0 { v.cx = dw / 2.0; v.cy = dh / 2.0; } v.zoom = cover; } b.cover = cover; v.zoom = v.zoom.min(cover * 12.0); v.rot = 0.0; v.flip = false;
        let hold = |c: f64, half: f64, all: f64| if all - half <= half { all / 2.0 } else { c.clamp(half, all - half) }; v.cx = hold(v.cx, vw / 2.0 / v.zoom, dw); v.cy = hold(v.cy, vh / 2.0 / v.zoom, dh); if old != (v.cx, v.cy, v.zoom, v.rot, v.flip) { self.e.need_view = true; }
    }
    /// Perintah selama di papan tulis. true = sudah ditangani atau memang tidak berlaku di sini.
    pub fn board_run(&mut self, c: Cmd) -> bool {
        use Cmd::*; let (i, n) = self.e.page();
        match c {
            Undo => { self.e.undo(); self.e.page_fix(); self.board_paper(); } Redo | Redo2 => { self.e.redo(); self.e.page_fix(); self.board_paper(); } Panels => { let b = self.board.as_mut().unwrap(); b.hidden ^= true; }
            Copy => self.run_plain(CopyMerged), Paste => self.on_page("Tempel", |a| a.run_plain(Paste)), TLaser => self.set_tool(Tool::Laser), PagePrev => self.e.page_go(i.saturating_sub(1)), PageNext => if i + 1 < n { self.e.page_go(i + 1) },
            CopyMerged | Clear | Prefs | ZoomIn | ZoomOut | Fit | Z100 | Keys | About | TPen | TBrush | TEraser | TShape | TText | THand | Smaller | Bigger | Papan | Rekam | Jeda | Penuh | Quit | Export => return false, _ => {}
        } true
    }
    fn run_plain(&mut self, c: Cmd) { let b = self.board.take(); self.run(c); self.board = b; }
    /// Jalankan sesuatu yang menambah layer. Di papan tulis hasilnya langsung menyatu dengan halaman sebagai satu langkah undo.
    pub fn on_page(&mut self, label: &str, f: impl FnOnce(&mut Self)) { let (page, e0) = (self.e.doc.active, self.e.edits); f(self); if self.board.is_none() { return; } while self.e.edits > e0 && self.e.doc.active != page && self.e.merge_down().is_ok() {} self.e.squash(self.e.edits - e0, label); }

    // ================= Laser =================
    pub fn trail(&mut self, p: [f32; 2], start: bool) { if let Some(b) = &mut self.board { b.trail.push((p, Instant::now(), start)); } }
    pub fn laser_dot(&self, p: &Painter, h: Pos2) { let red = |a| Color32::from_rgba_unmultiplied(255, 30, 60, a); p.circle_filled(h, 11.0, red(45)); p.circle_filled(h, 7.0, red(110)); p.circle_filled(h, 4.5, red(255)); p.circle_filled(h, 2.0, Color32::WHITE); }
    /// Jejak laser yang memudar: pita bergradasi supaya sambungannya tidak terlihat.
    pub fn laser_draw(&mut self, p: &Painter) {
        let Some(b) = &mut self.board else { return }; b.trail.retain(|t| t.1.elapsed().as_secs_f32() < FADE); if b.trail.is_empty() { return; } p.ctx().request_repaint(); let v: Vec<(Pos2, f32, bool)> = self.board.as_ref().unwrap().trail.iter().map(|t| (self.to_screen([t.0[0] as f64, t.0[1] as f64]), 1.0 - t.1.elapsed().as_secs_f32() / FADE, t.2)).collect();
        for (half, mid) in [(13.0, [255, 30, 60, 90]), (5.0, [255, 30, 60, 255]), (2.0, [255, 235, 238, 255])] {
            let mut m = Mesh::default(); for i in 0..v.len() { let (q, k, start) = v[i]; let a = if start { q } else { v[i.saturating_sub(1)].0 }; let z = v.get(i + 1).filter(|n| !n.2).map_or(q, |n| n.0); let d = (z - a).normalized(); let n = vec2(-d.y, d.x) * half * k.sqrt(); let c = |f: f32| Color32::from_rgba_unmultiplied(mid[0], mid[1], mid[2], (mid[3] as f32 * f) as u8); let s = m.vertices.len() as u32;
                for (o, f) in [(-1.0, 0.0), (0.0, 1.0), (1.0, 0.0)] { m.colored_vertex(q + n * o, c(f * k)); } if !start && i > 0 { for j in 0..2 { m.add_triangle(s + j - 3, s + j - 2, s + j); m.add_triangle(s + j - 2, s + j, s + j + 1); } } } p.add(m);
        }
    }

    // ================= Bilah alat =================
    pub fn board_ui(&mut self, ctx: &Context) {
        if self.board.as_ref().is_none_or(|b| b.hidden) { return; } use raster::Shape::*;
        pill(ctx, "papan_alat", Align2::LEFT_CENTER, vec2(12.0, 0.0), |ui| ui.vertical(|ui| {
            for (t, ic, s, n) in [(Tool::Paint(Group::Pen), "pen", None, tip(Cmd::TPen)), (Tool::Paint(Group::Paint), "marker", None, format!("{}  (B)", tl("Stabilo"))), (Tool::Paint(Group::Eraser), "eraser", None, tip(Cmd::TEraser)), (Tool::Shape, "line", Some(Line), tl("Garis").into()), (Tool::Shape, "arrow", Some(Arrow), tl("Panah").into()), (Tool::Shape, "rect", Some(Rect), tl("Kotak").into()), (Tool::Shape, "ellipse", Some(Ellipse), tl("Elips").into()), (Tool::Text, "text", None, tip(Cmd::TText)), (Tool::Laser, "laser", None, tip(Cmd::TLaser)), (Tool::Hand, "hand", None, tip(Cmd::THand))] {
                if matches!(ic, "line" | "text" | "laser") { sep(ui, false); } let on = self.tool == t && s.is_none_or(|s| s == self.p.shape); if icon_btn(ui, ic, &n, on, true, 36.0).clicked() { if let Some(s) = s { self.p.shape = s; } self.set_tool(t); }
            } }));
        pill(ctx, "papan_bawah", Align2::CENTER_BOTTOM, vec2(0.0, -12.0), |ui| ui.horizontal(|ui| {
            let now = self.color(); let mut pick = None; for (i, c) in [self.ink()].into_iter().chain(COLORS).enumerate() { if swatch(ui, c, c == now, &format!("#{} {i}", hex(c))).clicked() { pick = Some(c); } } let mut c = now; if w::color_btn(ui, &mut c).on_hover_text(tl("Warna lain")).changed() { pick = Some(c); } if let Some(c) = pick { self.set_color(c); }
            sep(ui, true); let g = self.group(); let size = if let Some(g) = g { let i = self.brush_idx(g); Some((&mut self.p.brushes[i].size, if g == Group::Pen { 60.0 } else { 300.0 })) } else if self.tool == Tool::Shape { Some((&mut self.p.shape_w, 60.0)) } else { None };
            ui.scope(|ui| { ui.set_width(120.0); ui.spacing_mut().interact_size.y = 24.0; match size { Some((s, hi)) => { bar(ui, tl("Ukuran"), s, 2.0, hi, true, |v| format!("{v:.0}")); } None => { let mut z = 0.0; ui.add_enabled_ui(false, |ui| bar(ui, tl("Ukuran"), &mut z, 0.0, 1.0, false, |_| String::new())); } } });
            sep(ui, true); let (u, r) = (self.e.can_undo(), self.e.can_redo()); if icon_btn(ui, "undo", &tip(Cmd::Undo), false, u, 30.0).clicked() { self.run(Cmd::Undo); } if icon_btn(ui, "redo", &tip(Cmd::Redo), false, r, 30.0).clicked() { self.run(Cmd::Redo); }
            sep(ui, true); let (i, n) = self.e.page(); if icon_btn(ui, "left", &tip(Cmd::PagePrev), false, i > 0, 30.0).clicked() { self.run(Cmd::PagePrev); } let b = ui.add(Button::new(format!("{} / {n}", i + 1)).frame(false)).on_hover_text(tl("Halaman")); if icon_btn(ui, "right", &tip(Cmd::PageNext), false, i + 1 < n, 30.0).clicked() { self.run(Cmd::PageNext); } if icon_btn(ui, "plus", tl("Halaman baru"), false, n < 60, 30.0).clicked() { self.e.page_add(); }
            Popup::menu(&b).show(|ui| { ui.set_min_width(150.0); let mut go = None; ScrollArea::vertical().max_height(260.0).show(ui, |ui| for k in 0..n { if ui.selectable_label(k == i, tf("Halaman {0}", &[&(k + 1)])).clicked() { go = Some(k); } }); ui.separator(); if ui.add_enabled(n > 1, Button::new(tl("Hapus halaman ini"))).clicked() { self.e.page_del(); } if let Some(k) = go { self.e.page_go(k); } });
        }));
        pill(ctx, "papan_atas", Align2::RIGHT_TOP, vec2(-12.0, 12.0), |ui| ui.horizontal(|ui| {
            self.rec_ctl(ui); sep(ui, true); let b = icon_btn(ui, "board", tl("Latar papan"), false, true, 30.0);
            Popup::menu(&b).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| { ui.set_min_width(200.0); ui.label(w::bold(tl("Latar papan"))); for (i, (c, n)) in GROUNDS.iter().enumerate() { ui.horizontal(|ui| { let hit = swatch(ui, *c, self.p.board_bg == i, tl(n)).clicked(); if ui.selectable_label(self.p.board_bg == i, tl(n)).clicked() || hit { self.board_ground(i); } }); } ui.separator(); ui.label(w::bold(tl("Motif"))); for (i, n) in PATTERNS.iter().enumerate() { if ui.radio(self.p.board_pattern == i as u8, tl(n)).clicked() { self.p.board_pattern = i as u8; self.board_paper(); } } });
            if icon_btn(ui, "save", tl("Simpan halaman sebagai gambar"), false, true, 30.0).clicked() { self.run(Cmd::Export); } if icon_btn(ui, "trash", tl("Bersihkan halaman"), false, true, 30.0).clicked() { self.run(Cmd::Clear); } sep(ui, true);
            if icon_btn(ui, "full", &tip(Cmd::Penuh), false, true, 30.0).clicked() { self.run(Cmd::Penuh); } if icon_btn(ui, "eyeoff", &format!("{}  (Tab)", tl("Sembunyikan bilah alat")), false, true, 30.0).clicked() { self.run(Cmd::Panels); } if icon_btn(ui, "close", &format!("{}  (F2)", tl("Kembali ke gambar")), false, true, 30.0).clicked() { self.run(Cmd::Papan); }
        }));
    }

    // ================= Perekam =================
    pub fn rec_toggle(&mut self) { let gl = self.e.glx.gl.clone(); match &mut self.rec { Some(r) => r.stop(&gl), None => { let o = self.p.rec.clone(); self.rec = Some(Recorder::start(&o, rekam::new_path(&o.folder()))); } } }
    pub fn rec_poll(&mut self, ctx: &Context) {
        let Some(r) = &mut self.rec else { return }; let mut end = None; while let Some(n) = r.news() { match n { News::Started { note } => if let Some(n) = note { r.mic = false; end = Some((tf("{0} Rekaman berjalan tanpa suara.", &[&n]), false)); }, News::Saved(p) => end = Some((tf("Rekaman disimpan: {0}", &[&p.file_name().unwrap_or_default().to_string_lossy()]), true)), News::Failed(e) => end = Some((tf("Rekaman gagal: {0}", &[&e]), true)) } }
        let mut wait = 0.1; if let Ok(mut c) = r.cam.lock() { c.pad = if self.board.is_some() { self.e.doc.paper } else { [0.165; 3] }; if let Some(e) = c.err.take() { end = Some((tf("Rekaman gagal: {0}", &[&e]), true)); } if !r.clock.paused() { wait = c.due_in(); } } ctx.request_repaint_after(std::time::Duration::from_secs_f32(wait));
        if let Some((m, done)) = end { if done { r.stop(&self.e.glx.gl); self.rec = None; } self.say(m); }
    }
    pub fn rec_title(&self) -> String { match &self.rec { Some(r) if !r.ending => format!("● REC {}  ", rekam::clock_text(r.clock.now().unwrap_or(0.0))), _ => String::new() } }
    pub fn rec_shoot(&self, p: &Painter, r: Rect) {
        let Some(k) = &self.rec else { return }; let cam = k.cam.clone();
        p.add(PaintCallback { rect: r, callback: std::sync::Arc::new(eframe::egui_glow::CallbackFn::new(move |i, g| { let v = i.viewport_in_pixels(); if let Ok(mut c) = cam.lock() { c.shoot(g.gl(), [v.left_px, v.from_bottom_px, v.width_px, v.height_px]); } })) });
    }
    /// Rekam seluruh jendela: dipasang paling atas, setelah semua panel dan dialog.
    pub fn rec_ui(&self, ctx: &Context) { if self.p.rec.with_ui && self.rec.as_ref().is_some_and(|r| !r.ending) { self.rec_shoot(&ctx.layer_painter(LayerId::new(Order::Debug, Id::unique("rekam"))), ctx.content_rect()); } }
    /// Tombol rekam, jeda, waktu, mikrofon, dan pilihannya. Dipakai di bilah papan tulis dan di menu.
    pub fn rec_ctl(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 3.0;
            let z = if self.board.is_some() { 30.0 } else { 24.0 }; let red = Color32::from_rgb(240, 60, 70); let state = self.rec.as_ref().map(|r| (r.ending, r.clock.paused(), r.clock.now().unwrap_or(0.0), f32::from_bits(r.level.load(std::sync::atomic::Ordering::Relaxed)), r.mic)); let on = state.is_some();
            let (r, resp) = ui.allocate_exact_size(Vec2::splat(z), Sense::click()); let name = format!("{}  (F9)", if on { tl("Selesai merekam") } else { tl("Rekam video") }); if resp.hovered() { ui.painter().rect_filled(r, 5.0, Color32::from_gray(62)); } if on { ui.painter().rect_filled(Rect::from_center_size(r.center(), Vec2::splat(z * 0.4)), 2.0, red); } else { ui.painter().circle_stroke(r.center(), z * 0.33, Stroke::new(1.5, Color32::from_gray(190))); ui.painter().circle_filled(r.center(), z * 0.2, red); } resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name)); if resp.on_hover_text(name).clicked() { self.run(Cmd::Rekam); }
            if let Some((ending, paused, t, level, mic)) = state {
                if ending { ui.spinner(); ui.label(RichText::new(tl("Menyimpan…")).color(DIM)); return; } if icon_btn(ui, if paused { "play" } else { "pause" }, &format!("{}  (Shift+F9)", if paused { tl("Lanjutkan") } else { tl("Jeda") }), false, true, z).clicked() { self.run(Cmd::Jeda); } ui.label(RichText::new(rekam::clock_text(t)).family(FontFamily::Monospace).color(if paused { DIM } else { TEXT }));
                if mic { let (r, resp) = ui.allocate_exact_size(vec2(z * 0.75, z), Sense::hover()); icon(ui.painter(), r.shrink(2.0).translate(vec2(-2.0, 0.0)), "mic", TEXT); let b = Rect::from_min_max(pos2(r.right() - 3.0, r.top() + 5.0), pos2(r.right(), r.bottom() - 5.0)); ui.painter().rect_filled(b, 1.5, Color32::from_gray(60)); let k = (level.sqrt() * b.height()).min(b.height()); ui.painter().rect_filled(Rect::from_min_max(pos2(b.left(), b.bottom() - k), b.max), 1.5, Color32::from_rgb(70, 200, 120)); resp.on_hover_text(tl("Mikrofon ikut direkam")); }
            } else {
                let m = self.p.rec.mic; if icon_btn(ui, if m { "mic" } else { "micoff" }, if m { tl("Mikrofon ikut direkam") } else { tl("Mikrofon mati") }, false, true, z).clicked() { self.p.rec.mic ^= true; }
                let b = icon_btn(ui, "gear", tl("Pilihan rekaman"), false, true, z); Popup::menu(&b).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| self.rec_opts(ui));
            }
        });
    }
    fn rec_opts(&mut self, ui: &mut Ui) {
        ui.set_width(250.0); let o = &mut self.p.rec; ui.label(w::bold(tl("Rekaman"))); ui.horizontal(|ui| { ui.label(tl("Kualitas")); for h in [720, 1080, 1440] { ui.selectable_value(&mut o.height, h, format!("{h}p")); } }); ui.horizontal(|ui| { ui.label(tl("Gambar per detik")); for f in [30, 60] { ui.selectable_value(&mut o.fps, f, f.to_string()); } });
        ui.checkbox(&mut o.mic, tl("Rekam suara mikrofon")); ui.checkbox(&mut o.with_ui, tl("Ikutkan panel dan bilah alat")); ui.separator(); let dir = o.folder(); ui.add(Label::new(RichText::new(dir.to_string_lossy()).color(DIM)).truncate()).on_hover_text(dir.to_string_lossy());
        ui.horizontal(|ui| { if ui.button(tl("Ganti folder…")).clicked() { if let Some(d) = rfd::FileDialog::new().set_directory(&dir).pick_folder() { o.dir = Some(d); } ui.close(); } if ui.add(Button::new(RichText::new(tl("Buka folder")).color(Color32::WHITE)).fill(ACCENT)).clicked() { let _ = std::fs::create_dir_all(&dir); files::open_web(&dir.to_string_lossy()); ui.close(); } });
    }
}
