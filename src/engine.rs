//! Dokumen, komposit layer, riwayat undo, goresan, seleksi, transformasi, dan filter.
use crate::brush::{Brush, Dab, Mix};
use crate::gl::*;
use crate::lang::{tf, tl};
use crate::{pixels, shaders, textures};
use eframe::glow::{self, HasContext};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

const TILE: i32 = 256;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tone { pub size: f32, pub angle: f32, pub density: f32 }
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct TextInfo { pub text: String, pub font: String, pub size: f32, pub bold: bool, pub italic: bool, pub align: u8, pub spacing: f32, pub color: [f32; 3], pub x: f32, pub y: f32 }

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Props { // disimpan ke file, jadi nama field jangan diubah
    pub id: u32, pub group: bool, pub name: String, pub visible: bool, pub opacity: f32, pub mode: String, pub clip: bool, pub lock_alpha: bool, pub locked: bool,
    pub reference: bool, pub draft: bool, pub mask_on: bool, pub edit_mask: bool, pub open: bool, pub tint: Option<[f32; 3]>, pub tone: Option<Tone>, pub text: Option<TextInfo>,
}
impl Default for Props {
    fn default() -> Self { Props { id: 0, group: false, name: "Layer".into(), visible: true, opacity: 1.0, mode: "normal".into(), clip: false, lock_alpha: false, locked: false, reference: false, draft: false, mask_on: true, edit_mask: false, open: true, tint: None, tone: None, text: None } }
}
#[derive(Clone, Default)]
pub struct Layer { pub p: Props, pub tex: Option<T>, pub mask: Option<T>, pub children: Vec<Layer> }
impl Deref for Layer { type Target = Props; fn deref(&self) -> &Props { &self.p } }
impl DerefMut for Layer { fn deref_mut(&mut self) -> &mut Props { &mut self.p } }

pub struct Sel { pub data: Vec<u8>, pub bbox: Rect, pub tex: T }
#[derive(Clone)]
pub struct Doc { pub w: i32, pub h: i32, pub dpi: u32, pub paper: [f32; 3], pub paper_on: bool, pub root: Vec<Layer>, pub active: u32, pub sel: Option<Rc<Sel>> }

struct Patch { tex: T, tiles: Vec<(i32, i32)>, cols: i32, atlas: T }
enum Act { Patch(Patch), Doc(Box<(Doc, Doc)>) }
/// Rombongan perubahan dari add-on: jadi satu langkah undo, atau dibatalkan utuh. `shared` = tekstur milik dokumen lama yang tidak boleh ditimpa.
struct Batch { before: Doc, shared: std::collections::HashSet<*const Tex>, changed: bool, edits: usize }
struct Step { label: String, act: Act, key: Option<String>, time: std::time::Instant }

pub struct StrokeOpt { pub tex: T, pub erase: bool, pub lock: bool, pub opacity: f32, pub brush: Brush }
struct Stroke { o: StrokeOpt, rect: Option<Rect>, frame: Option<Rect>, tiles: BTreeSet<(i32, i32)>, prev: HashMap<usize, [f32; 2]> }
struct TfItem { layer: u32, mask: bool, src: T, fl: T, base: Option<T>, out: T }
pub struct Transform { items: Vec<TfItem>, pub bbox: Rect, pub m: M3 }
struct FilterState { layer: u32, mask: bool, src: T, out: T, tmp: T }

#[derive(Clone, Copy, PartialEq)] pub enum SelOp { Replace, Add, Sub, And }
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)] pub enum Source { All, Layer, Reference }

#[derive(Clone, Copy)]
pub struct View { pub cx: f64, pub cy: f64, pub zoom: f64, pub rot: f64, pub flip: bool }

struct Bufs { comp: T, scratch: T, stroke: T, work: T, temps: Vec<T> }
#[derive(Clone, Copy, Default)] struct Opt { export: bool }

pub struct Engine {
    pub glx: Glx, pub doc: Doc, pub view: View, pub changed: bool, pub edits: usize, pub grid: f32,
    /// Papan tulis: kertas dan motifnya digambar saat ditampilkan (0 polos, 1 kotak, 2 titik, 3 garis).
    pub board: Option<u8>, touched: Option<*const Tex>,
    b: Bufs, over: HashMap<*const Tex, T>, hist: VecDeque<Step>, idx: usize, pub budget: usize, next_id: u32,
    dirty: Option<Rect>, pub need_view: bool, mips_stale: bool, tips: glow::Texture, grain: T, dab_buf: glow::Buffer, dab_vao: glow::VertexArray, one_vao: glow::VertexArray,
    carry: T, mix_src: Option<T>, stroke: Option<Stroke>, pub tf: Option<Transform>, ft: Option<FilterState>, batch: Option<Batch>, r8: Option<T>, thumb: Option<T>, pub view_tex: Option<T>, last_ants: f64,
}

struct Look<'a> { opacity: f32, mode: &'a str, mask: Option<T>, clip: bool, tint: Option<[f32; 3]>, tone: Option<Tone> }

pub fn find<'a>(list: &'a [Layer], id: u32) -> Option<&'a Layer> { for l in list { if l.id == id { return Some(l); } if let Some(x) = find(&l.children, id) { return Some(x); } } None }
pub fn find_mut<'a>(list: &'a mut [Layer], id: u32) -> Option<&'a mut Layer> { for l in list { if l.id == id { return Some(l); } if let Some(x) = find_mut(&mut l.children, id) { return Some(x); } } None }
/// Daftar yang memuat layer beserta indeksnya.
fn siblings(list: &mut Vec<Layer>, id: u32) -> Option<(&mut Vec<Layer>, usize)> {
    if let Some(i) = list.iter().position(|l| l.id == id) { return Some((list, i)); }
    for l in list.iter_mut() { if find(&l.children, id).is_some() { return siblings(&mut l.children, id); } } None
}
pub fn walk<'a>(list: &'a [Layer], f: &mut dyn FnMut(&'a Layer)) { for l in list { f(l); walk(&l.children, f); } }
fn walk_mut(list: &mut [Layer], f: &mut dyn FnMut(&mut Layer)) { for l in list { f(l); walk_mut(&mut l.children, f); } }

impl Engine {
    pub fn new(gl: Gl, w: i32, h: i32) -> Result<Self, String> {
        let glx = Glx::new(gl.clone())?; let tips = textures::tips(&gl); let grain = textures::grain(&glx);
        let (dab_buf, dab_vao, one_vao) = unsafe {
            let (b, v, o) = (gl.create_buffer()?, gl.create_vertex_array()?, gl.create_vertex_array()?);
            gl.bind_vertex_array(Some(v)); gl.bind_buffer(glow::ARRAY_BUFFER, Some(b));
            for i in 0..3 { gl.enable_vertex_attrib_array(i); gl.vertex_attrib_pointer_f32(i, 4, glow::FLOAT, false, 48, i as i32 * 16); gl.vertex_attrib_divisor(i, 1); }
            gl.bind_vertex_array(None); (b, v, o)
        };
        let carry = glx.tex(32, 1, Fmt::Rgba16f); let b = Self::alloc(&glx, w, h);
        let mut e = Engine { glx, doc: Doc { w, h, dpi: 300, paper: [1.0; 3], paper_on: true, root: vec![], active: 0, sel: None }, view: View { cx: 0., cy: 0., zoom: 1., rot: 0., flip: false }, changed: false, edits: 0, grid: 0.0, board: None, touched: None,
            b, over: Default::default(), hist: Default::default(), idx: 0, budget: 700 << 20, next_id: 1, dirty: None, need_view: true, mips_stale: true, tips, grain, dab_buf, dab_vao, one_vao, carry, mix_src: None, stroke: None, tf: None, ft: None, batch: None, r8: None, thumb: None, view_tex: None, last_ants: 0.0 };
        e.new_doc(w, h, 300, [1.0; 3], true); Ok(e)
    }
    fn alloc(g: &Glx, w: i32, h: i32) -> Bufs { Bufs { comp: g.tex_mips(w, h), scratch: g.tex(w, h, Fmt::Rgba8), stroke: g.tex(w, h, Fmt::Rgba16f), work: g.tex(w, h, Fmt::Rgba16f), temps: vec![] } }
    fn realloc(&mut self) { let one = self.glx.tex(1, 1, Fmt::Rgba8); self.b = Bufs { comp: one.clone(), scratch: one.clone(), stroke: one.clone(), work: one, temps: vec![] }; self.b = Self::alloc(&self.glx, self.doc.w, self.doc.h); self.over.clear(); }

    // ================= Dokumen =================
    pub fn new_doc(&mut self, w: i32, h: i32, dpi: u32, paper: [f32; 3], paper_on: bool) {
        self.open_doc(Doc { w, h, dpi, paper, paper_on, root: vec![], active: 0, sel: None });
        let l = self.make("Layer 1"); self.doc.active = l.id; self.doc.root.push(l);
    }
    pub fn open_doc(&mut self, d: Doc) {
        self.hist.clear(); self.idx = 0; self.doc = d; let mut m = 0; walk(&self.doc.root, &mut |l| m = m.max(l.id)); self.next_id = self.next_id.max(m + 1);
        self.realloc(); self.changed = false; self.invalidate(None);
    }
    pub fn id(&mut self) -> u32 { self.next_id += 1; self.next_id - 1 }
    pub fn layer_tex(&self) -> T { self.glx.tex(self.doc.w, self.doc.h, Fmt::Rgba8) }
    pub fn make(&mut self, name: &str) -> Layer { let id = self.id(); Layer { p: Props { id, name: name.into(), ..Default::default() }, tex: Some(self.layer_tex()), ..Default::default() } }
    pub fn active(&self) -> Option<&Layer> { find(&self.doc.root, self.doc.active) }
    pub fn active_mut(&mut self) -> Option<&mut Layer> { let a = self.doc.active; find_mut(&mut self.doc.root, a) }
    fn unique(&self, base: &str) -> String { let mut names = std::collections::HashSet::new(); walk(&self.doc.root, &mut |l| { names.insert(l.name.clone()); }); (1..).map(|n| format!("{base} {n}")).find(|n| !names.contains(n)).unwrap() }
    pub fn visible(&self, id: u32) -> bool { fn f(l: &[Layer], id: u32) -> bool { l.iter().any(|x| x.visible && (x.id == id || f(&x.children, id))) } f(&self.doc.root, id) }
    pub fn target(&self) -> Option<T> { let l = self.active()?; if l.edit_mask && l.mask.is_some() { l.mask.clone() } else { l.tex.clone() } }
    fn lock_of(&self) -> bool { self.active().is_some_and(|l| l.lock_alpha && !(l.edit_mask && l.mask.is_some())) }
    /// Alasan layer aktif tidak bisa digambar, kalau ada.
    pub fn why_not(&self) -> Option<String> {
        let Some(l) = self.active() else { return Some(tl("Pilih layer dulu.").into()) };
        if l.locked { return Some(tf("\"{0}\" terkunci.", &[&l.name])); }
        if !self.visible(l.id) { return Some(tf("\"{0}\" sedang disembunyikan.", &[&l.name])); }
        if l.edit_mask && l.mask.is_some() { return None; }
        if l.group { return Some(tl("Yang aktif adalah folder. Pilih layer di dalamnya.").into()); }
        if l.text.is_some() { return Some(tl("Ini layer teks. Rasterkan dulu lewat menu Layer untuk menggambar di atasnya.").into()); }
        None
    }

    // ================= Riwayat =================
    pub fn mutate(&mut self, label: &str, key: Option<String>, f: impl FnOnce(&mut Self)) {
        if self.batch.is_some() { f(self); self.changed = true; self.edits += 1; return self.invalidate(None); }
        let before = self.doc.clone(); f(self); let after = self.doc.clone();
        if key.is_some() && self.idx == self.hist.len() { if let Some(s) = self.hist.back_mut() { if s.key == key && s.time.elapsed().as_millis() < 1200 { if let Act::Doc(d) = &mut s.act { d.1 = after; s.time = std::time::Instant::now(); self.changed = true; self.edits += 1; self.invalidate(None); return; } } } }
        self.push(label, Act::Doc(Box::new((before, after))), key); self.invalidate(None);
    }
    fn push(&mut self, label: &str, act: Act, key: Option<String>) {
        if self.batch.is_some() { self.changed = true; self.edits += 1; return; }
        self.hist.truncate(self.idx); self.hist.push_back(Step { label: label.into(), act, key, time: std::time::Instant::now() }); self.idx = self.hist.len(); self.changed = true; self.edits += 1;
        let mut live = 0; let mut add = |t: &Option<T>| if let Some(t) = t { live += t.bytes }; walk(&self.doc.root, &mut |l| { add(&l.tex); add(&l.mask); });
        live += [&self.b.comp, &self.b.scratch, &self.b.stroke, &self.b.work].iter().map(|t| t.bytes).sum::<usize>() + self.b.temps.iter().map(|t| t.bytes).sum::<usize>();
        while self.hist.len() > 1 && (self.hist.len() > 200 || self.glx.total.get().saturating_sub(live) > self.budget) { self.hist.pop_front(); self.idx -= 1; }
    }
    fn capture(&self, tex: &T, tiles: Vec<(i32, i32)>) -> Patch {
        let n = tiles.len() as i32; let cols = (n as f32).sqrt().ceil() as i32; let atlas = self.glx.tex(cols * TILE, ((n + cols - 1) / cols) * TILE, Fmt::Rgba8);
        for (i, &(x, y)) in tiles.iter().enumerate() { let i = i as i32; let (px, py) = (x * TILE, y * TILE); self.glx.copy(tex, &atlas, px, py, TILE.min(tex.w - px), TILE.min(tex.h - py), (i % cols) * TILE, (i / cols) * TILE); }
        Patch { tex: tex.clone(), tiles, cols, atlas }
    }
    fn step(&mut self, back: bool) -> Option<String> {
        if self.busy() { return None; }
        let i = if back { self.idx.checked_sub(1)? } else if self.idx < self.hist.len() { self.idx } else { return None };
        self.touched = None; self.idx = if back { i } else { i + 1 }; let label = self.hist[i].label.clone();
        let mut s = std::mem::replace(&mut self.hist[i].act, Act::Patch(Patch { tex: self.carry.clone(), tiles: vec![], cols: 1, atlas: self.carry.clone() }));
        match &mut s {
            Act::Patch(p) => {
                let cur = self.capture(&p.tex, p.tiles.clone());
                for (i, &(x, y)) in p.tiles.iter().enumerate() { let i = i as i32; let (px, py) = (x * TILE, y * TILE); self.glx.copy(&p.atlas, &p.tex, (i % p.cols) * TILE, (i / p.cols) * TILE, TILE.min(p.tex.w - px), TILE.min(p.tex.h - py), px, py); }
                p.tex.touch(); self.touched = Some(Rc::as_ptr(&p.tex)); *p = cur;
            }
            Act::Doc(d) => { let size = (self.doc.w, self.doc.h); self.doc = if back { d.0.clone() } else { d.1.clone() }; if size != (self.doc.w, self.doc.h) { self.realloc(); } }
        }
        self.hist[i].act = s; self.changed = true; self.edits += 1; self.invalidate(None); Some(label)
    }
    pub fn undo(&mut self) -> Option<String> { self.step(true) }
    pub fn redo(&mut self) -> Option<String> { self.step(false) }
    pub fn can_undo(&self) -> bool { self.idx > 0 } pub fn can_redo(&self) -> bool { self.idx < self.hist.len() }
    pub fn busy(&self) -> bool { self.stroke.is_some() || self.tf.is_some() || self.ft.is_some() }
    pub fn stroking(&self) -> bool { self.stroke.is_some() }

    /// Jadikan `n` langkah terakhir satu langkah undo. Hanya untuk langkah yang mengubah susunan layer.
    pub fn squash(&mut self, n: usize, label: &str) {
        if n < 2 || self.batch.is_some() || self.idx != self.hist.len() || self.idx < n || self.hist.iter().skip(self.idx - n).any(|s| !matches!(s.act, Act::Doc(_))) { return; }
        let mut v = self.hist.split_off(self.idx - n); let (Some(Act::Doc(z)), Some(Act::Doc(a))) = (v.pop_back().map(|s| s.act), v.pop_front().map(|s| s.act)) else { return }; self.hist.push_back(Step { label: label.into(), act: Act::Doc(Box::new((a.0, z.1))), key: None, time: std::time::Instant::now() }); self.idx = self.hist.len();
    }

    // ================= Rombongan perubahan =================
    /// Mulai rombongan. false bila goresan, transformasi, filter, atau rombongan lain sedang berjalan.
    pub fn begin_batch(&mut self) -> bool {
        if self.busy() || self.batch.is_some() { return false; } let before = self.doc.clone(); let mut shared = std::collections::HashSet::new();
        walk(&before.root, &mut |l| for t in [&l.tex, &l.mask].into_iter().flatten() { shared.insert(Rc::as_ptr(t)); }); self.batch = Some(Batch { before, shared, changed: self.changed, edits: self.edits }); true
    }
    /// Selesai: catat sebagai satu langkah undo, atau kembalikan dokumen seperti semula. Hasil: apakah ada yang berubah.
    pub fn end_batch(&mut self, keep: bool, label: &str) -> bool {
        self.cancel_stroke(); if self.tf.is_some() { self.end_transform(false, ""); } if self.ft.is_some() { self.end_filter(false, ""); } let Some(b) = self.batch.take() else { return false }; if self.edits == b.edits { if !keep { self.doc = b.before; self.invalidate(None); } return false; }
        if keep { let after = self.doc.clone(); self.push(label, Act::Doc(Box::new((b.before, after))), None); } else { let size = (self.doc.w, self.doc.h); self.doc = b.before; self.changed = b.changed; self.edits += 1; if size != (self.doc.w, self.doc.h) { self.realloc(); } } self.invalidate(None); true
    }
    /// Selama rombongan berjalan, tekstur lama disalin dulu sebelum digambari supaya undo cukup menyimpan dua susunan dokumen.
    fn detach(&mut self, t: T) -> T {
        if !self.batch.as_ref().is_some_and(|b| b.shared.contains(&Rc::as_ptr(&t))) { return t; } let n = self.glx.clone_tex(&t); let p = Rc::as_ptr(&t);
        walk_mut(&mut self.doc.root, &mut |l| for x in [&mut l.tex, &mut l.mask].into_iter().flatten() { if Rc::as_ptr(x) == p { *x = n.clone(); } }); n
    }

    // ================= Halaman papan tulis: satu layer = satu halaman =================
    /// (halaman aktif, jumlah halaman)
    pub fn page(&self) -> (usize, usize) { (self.doc.root.iter().position(|l| l.id == self.doc.active).unwrap_or(0), self.doc.root.len()) }
    pub fn page_go(&mut self, i: usize) { if self.busy() { return; } let i = i.min(self.doc.root.len().saturating_sub(1)); for (k, l) in self.doc.root.iter_mut().enumerate() { l.visible = k == i; } if let Some(l) = self.doc.root.get(i) { self.doc.active = l.id; } self.invalidate(None); }
    pub fn page_add(&mut self) { let (i, n) = self.page(); let l = self.make(&tf("Halaman {0}", &[&(n + 1)])); self.mutate("Halaman baru", None, |e| { let id = l.id; for x in &mut e.doc.root { x.visible = false; } e.doc.root.insert((i + 1).min(n), l); e.doc.active = id; }); }
    pub fn page_del(&mut self) { let (i, n) = self.page(); if n < 2 { return self.clear(); } self.mutate("Hapus halaman", None, |e| { e.doc.root.remove(i); let k = i.min(n - 2); e.doc.root[k].visible = true; e.doc.active = e.doc.root[k].id; }); }
    /// Setelah undo/redo: tampilkan halaman yang baru saja berubah.
    pub fn page_fix(&mut self) { let t = self.touched.take(); let i = t.and_then(|t| self.doc.root.iter().position(|l| l.tex.as_ref().is_some_and(|x| Rc::as_ptr(x) == t))).unwrap_or(self.page().0); self.page_go(i); }

    // ================= Komposit =================
    pub fn invalidate(&mut self, r: Option<Rect>) { let r = r.unwrap_or([0, 0, self.doc.w, self.doc.h]); self.dirty = union(self.dirty, Some(r)); self.need_view = true; }
    fn temp(&mut self, d: usize) -> T { while self.b.temps.len() <= d { let t = self.layer_tex(); self.b.temps.push(t); } self.b.temps[d].clone() }
    fn ov(&self, t: &T) -> T { self.over.get(&Rc::as_ptr(t)).unwrap_or(t).clone() }
    fn draw_layer(&self, target: &Tex, src: &Tex, r: Rect, k: Look) {
        let g = &self.glx; let m = shaders::blend_index(k.mode); let fast = m == 0 && !k.clip;
        if !fast { g.copy(target, &self.b.scratch, r[0], r[1], r[2] - r[0], r[3] - r[1], r[0], r[1]); }
        let t = k.tint.map_or([0.0; 4], |c| [c[0], c[1], c[2], 1.0]); let tone = k.tone.map_or([0.0, 8.0, 0.0, 0.0], |t| [1.0, t.size.max(2.0), t.angle.to_radians(), t.density]);
        g.use_prog("LAYER", &[("uTex", U::T(src)), ("uBack", if fast { U::No } else { U::T(&self.b.scratch) }), ("uMask", k.mask.as_deref().map_or(U::No, U::T)), ("uOpacity", U::F(k.opacity)), ("uMode", U::I(m)), ("uUseMask", U::B(k.mask.is_some())), ("uClip", U::B(k.clip)), ("uTint", U::V4(t)), ("uTone", U::V4(tone))]);
        g.bind(target, Some(r));
        unsafe { if fast { g.gl.enable(glow::BLEND); g.gl.blend_equation(glow::FUNC_ADD); g.gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA); } else { g.gl.disable(glow::BLEND); } g.tri(); g.gl.disable(glow::BLEND); }
    }
    fn mask_of(&self, l: &Layer) -> Option<T> { if l.mask_on { l.mask.as_ref().map(|m| self.ov(m)) } else { None } }
    fn source(&mut self, l: &Layer, d: &mut usize, r: Rect, o: Opt) -> T {
        if !l.group { return self.ov(l.tex.as_ref().unwrap()); }
        let t = self.temp(*d); *d += 1; self.glx.clear(&t, [0.0; 4], Some(r)); self.render_list(&l.children, &t, *d, r, o); t
    }
    fn render_list(&mut self, list: &[Layer], target: &Tex, d: usize, r: Rect, o: Opt) {
        fn md(l: &Layer) -> &str { if l.mode == "through" { "normal" } else { &l.mode } }
        let mut i = 0;
        while i < list.len() {
            let l = &list[i]; let mut j = i + 1; while j < list.len() && list[j].clip { j += 1; }
            let clips: Vec<&Layer> = list[i + 1..j].iter().filter(|c| c.visible && !(o.export && c.draft)).collect(); i = j;
            if !l.visible || l.opacity <= 0.0 || (o.export && l.draft) { continue; }
            let mask = self.mask_of(l);
            if l.group && l.mode == "through" && l.opacity >= 1.0 && mask.is_none() && clips.is_empty() { self.render_list(&l.children, target, d, r, o); continue; }
            let mut dd = d; let src = self.source(l, &mut dd, r, o);
            if clips.is_empty() { self.draw_layer(target, &src, r, Look { opacity: l.opacity, mode: md(l), mask, clip: false, tint: l.tint, tone: l.tone }); continue; }
            let t = self.temp(dd); dd += 1; self.glx.clear(&t, [0.0; 4], Some(r));
            self.draw_layer(&t, &src, r, Look { opacity: 1.0, mode: "normal", mask, clip: false, tint: l.tint, tone: l.tone });
            for c in clips { let mut d2 = dd; let s = self.source(c, &mut d2, r, o); let mask = self.mask_of(c); self.draw_layer(&t, &s, r, Look { opacity: c.opacity, mode: md(c), mask, clip: true, tint: c.tint, tone: c.tone }); }
            self.draw_layer(target, &t, r, Look { opacity: l.opacity, mode: md(l), mask: None, clip: false, tint: None, tone: None });
        }
    }
    fn composite(&mut self, target: &Tex, r: Rect, paper: bool, o: Opt) {
        let p = self.doc.paper; self.glx.clear(target, if paper && self.doc.paper_on { [p[0], p[1], p[2], 1.0] } else { [0.0; 4] }, Some(r));
        let root = std::mem::take(&mut self.doc.root); self.render_list(&root, target, 0, r, o); self.doc.root = root;
    }
    fn bake(&mut self, list: &[Layer]) -> T { let t = self.layer_tex(); self.render_list(list, &t, 0, t.full(), Opt::default()); t }
    pub fn update_comp(&mut self) { if let Some(r) = self.dirty.take().and_then(|r| clip(r, self.doc.w, self.doc.h)) { let c = self.b.comp.clone(); self.composite(&c, r, self.board.is_none(), Opt::default()); c.touch(); self.mips_stale = true; self.need_view = true; } }
    pub fn comp(&self) -> &T { &self.b.comp }

    // ================= Tampilan =================
    pub fn doc_to_view(&self, vw: f64, vh: f64) -> M3 { let v = self.view; M3::t(vw / 2., vh / 2.) * M3::s(if v.flip { -1. } else { 1. }, 1.) * M3::r(v.rot) * M3::s(v.zoom, v.zoom) * M3::t(-v.cx, -v.cy) }
    /// Render kanvas ke tekstur seukuran panel. Mengembalikan true jika tekstur baru dibuat.
    pub fn render_view(&mut self, vw: i32, vh: i32, time: f64, bg: [f32; 3]) -> bool {
        let (vw, vh) = (vw.max(1), vh.max(1)); let fresh = self.view_tex.as_ref().is_none_or(|t| (t.w, t.h) != (vw, vh));
        if fresh { self.view_tex = Some(self.glx.tex(vw, vh, Fmt::Rgba8)); }
        self.update_comp(); let ants = self.doc.sel.is_some() && time - self.last_ants > 0.09; if !(fresh || self.need_view || ants) { return false; }
        self.last_ants = time; self.need_view = false; let small = self.view.zoom < 1.0; let c = &self.b.comp;
        if small && self.mips_stale { self.glx.mips(c); self.mips_stale = false; }
        unsafe { let gl = &self.glx.gl; gl.active_texture(glow::TEXTURE0); gl.bind_texture(glow::TEXTURE_2D, Some(c.t)); gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, if small { glow::LINEAR_MIPMAP_LINEAR } else { glow::LINEAR } as i32); }
        let z = self.view.zoom as f32; let sel = self.doc.sel.as_ref();
        self.glx.pass(self.view_tex.as_ref().unwrap(), "VIEW", &[("uComp", U::T(c)), ("uSel", sel.map_or(U::No, |s| U::T(&s.tex))), ("uInv", U::M(self.doc_to_view(vw as f64, vh as f64).inv())), ("uDoc", U::V2([self.doc.w as f32, self.doc.h as f32])), ("uBg", U::V3(bg)), ("uUseSel", U::B(sel.is_some())), ("uNearest", U::B(z >= 2.5)), ("uTime", U::F((time % 1000.0) as f32)), ("uGrid", U::F(if self.grid * z > 5.0 { self.grid } else { 0.0 })), ("uPx", U::F(1.0 / z)), ("uBoard", U::I(self.board.map_or(-1, |k| k as i32))), ("uPaper", U::V3(self.doc.paper)), ("uCheckA", U::V3([0.78; 3])), ("uCheckB", U::V3([0.92; 3]))], None);
        fresh
    }
    pub fn pick(&mut self, x: f64, y: f64, layer_only: bool) -> Option<[f32; 3]> {
        let (x, y) = (x.floor() as i32, y.floor() as i32); if x < 0 || y < 0 || x >= self.doc.w || y >= self.doc.h { return None; }
        self.update_comp(); let t = if layer_only { self.active()?.tex.clone()? } else { self.b.comp.clone() }; let p = self.glx.read(&t, [x, y, x + 1, y + 1]);
        (p[3] > 0).then(|| [0, 1, 2].map(|i| (p[i] as f32 / p[3] as f32).min(1.0)))
    }
    /// Gambar kecil RGBA lurus.
    pub fn thumb(&mut self, t: &Tex, w: i32, h: i32, mask: bool) -> Vec<u8> {
        if self.thumb.as_ref().is_none_or(|t| (t.w, t.h) != (w, h)) { self.thumb = Some(self.glx.tex(w, h, Fmt::Rgba8)); } let o = self.thumb.as_ref().unwrap();
        self.glx.pass(o, "THUMB", &[("uTex", U::T(t)), ("uRect", U::V4([0.0, 0.0, t.w as f32, t.h as f32])), ("uOut", U::V2([w as f32, h as f32])), ("uKind", U::I(mask as i32))], None);
        let mut p = self.glx.read(o, o.full()); pixels::unpremul(&mut p); p
    }

    // ================= Goresan =================
    pub fn begin_stroke(&mut self, mut o: StrokeOpt) {
        o.tex = self.detach(o.tex);
        self.glx.clear(&self.b.stroke, [0.0; 4], None); self.glx.pass(&self.b.work, "COPY", &[("uTex", U::T(&o.tex))], None); self.glx.clear(&self.carry, [0.0; 4], None);
        self.over.insert(Rc::as_ptr(&o.tex), self.b.work.clone()); self.stroke = Some(Stroke { o, rect: None, frame: None, tiles: Default::default(), prev: Default::default() });
    }
    fn dab_uni<'a>(&'a self, b: &Brush, w: i32, h: i32) -> Vec<(&'static str, U<'a>)> {
        vec![("uTips", U::Arr(self.tips)), ("uGrain", U::T(&self.grain)), ("uSize", U::V2([w as f32, h as f32])), ("uHard", U::F(b.hardness)), ("uGrainAmt", U::F(b.grain)), ("uGrainScale", U::F(b.grain_scale)), ("uTip", U::I(b.tip)), ("uAA", U::B(b.aa))]
    }
    pub fn draw_dabs(&self, target: &Tex, d: &[Dab], b: &Brush) {
        if d.is_empty() { return; } let g = &self.glx; let gl = &g.gl; g.use_prog("DAB", &self.dab_uni(b, target.w, target.h)); g.bind(target, None);
        unsafe {
            gl.bind_vertex_array(Some(self.dab_vao)); gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.dab_buf));
            let raw = std::slice::from_raw_parts(d.as_ptr() as *const u8, std::mem::size_of_val(d)); gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, raw, glow::STREAM_DRAW);
            gl.enable(glow::BLEND); gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA); gl.blend_equation(if b.build { glow::FUNC_ADD } else { glow::MAX });
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, d.len() as i32); gl.blend_equation(glow::FUNC_ADD); gl.disable(glow::BLEND);
        }
    }
    fn mark(&mut self, r: Rect) { let (w, h) = (self.doc.w, self.doc.h); if let (Some(st), Some(c)) = (&mut self.stroke, clip(r, w, h)) { st.rect = union(st.rect, Some(c)); st.frame = union(st.frame, Some(c)); for y in c[1] / TILE..=(c[3] - 1) / TILE { for x in c[0] / TILE..=(c[2] - 1) / TILE { st.tiles.insert((x, y)); } } } }
    pub fn add_dabs(&mut self, d: &[Dab]) {
        for c in d.chunks(16) { let mut r: Option<Rect> = None; for k in c { let q = k.r * 1.42 + 3.0; r = union(r, Some(rectf((k.x - q) as f64, (k.y - q) as f64, (k.x + q) as f64, (k.y + q) as f64))); } if let Some(r) = r { self.mark(r); } }
        let Some(st) = &self.stroke else { return }; if st.o.brush.mix == Mix::None { let b = st.o.brush.clone(); self.draw_dabs(&self.b.stroke, d, &b); } else { self.mix_dabs(d); }
    }
    /// Kosongkan buffer goresan supaya bisa digambar ulang (dipakai untuk ujung runcing).
    pub fn restart_dabs(&mut self) { self.glx.clear(&self.b.stroke, [0.0; 4], None); if let Some(s) = &mut self.stroke { s.frame = s.rect; } }
    pub fn flush_stroke(&mut self) {
        let Some(st) = &mut self.stroke else { return }; let Some(r) = st.frame.take() else { return }; let sel = self.doc.sel.as_ref();
        if st.o.brush.mix == Mix::None { self.glx.pass(&self.b.work, "MERGE", &[("uLayer", U::T(&st.o.tex)), ("uStroke", U::T(&self.b.stroke)), ("uSel", sel.map_or(U::No, |s| U::T(&s.tex))), ("uOpacity", U::F(st.o.opacity)), ("uMode", U::I(st.o.erase as i32)), ("uUseSel", U::B(sel.is_some())), ("uLock", U::B(st.o.lock))], Some(r)); }
        self.invalidate(Some(r));
    }
    fn mix_dabs(&mut self, d: &[Dab]) {
        let (w, h) = (self.doc.w, self.doc.h); let mut st = self.stroke.take().unwrap(); let b = st.o.brush.clone();
        for k in d {
            let slot = k.seed as usize; let pr = st.prev.insert(slot, [k.x, k.y]); let (dx, dy) = pr.map_or((0.0, 0.0), |p| (k.x - p[0], k.y - p[1])); if b.mix == Mix::Smear && pr.is_none() { continue; }
            let pad = k.r * 1.42 + 4.0 + match b.mix { Mix::Smear => dx.hypot(dy), Mix::Blur => k.r * 0.25, _ => 0.0 };
            let Some(q) = clip(rectf((k.x - pad) as f64, (k.y - pad) as f64, (k.x + pad) as f64, (k.y + pad) as f64), w, h) else { continue }; let (qw, qh) = (q[2] - q[0], q[3] - q[1]);
            if self.mix_src.as_ref().is_none_or(|t| t.w < qw || t.h < qh) { let s = qw.max(qh).max(64) * 5 / 4; self.mix_src = Some(self.glx.tex(s, s, Fmt::Rgba16f)); }
            let g = &self.glx; let gl = &g.gl; let src = self.mix_src.as_ref().unwrap();
            if b.mix == Mix::Paint {
                g.use_prog("PICKUP", &[("uWork", U::T(&self.b.work)), ("uC", U::V2([k.x, k.y])), ("uSize", U::V2([w as f32, h as f32])), ("uR", U::F(k.r))]); g.bind(&self.carry, Some([slot as i32, 0, slot as i32 + 1, 1]));
                unsafe { gl.enable(glow::BLEND); gl.blend_equation(glow::FUNC_ADD); gl.blend_color(0., 0., 0., if pr.is_some() { (1.0 - b.stretch).max(0.03) } else { 1.0 }); gl.blend_func(glow::CONSTANT_ALPHA, glow::ONE_MINUS_CONSTANT_ALPHA); g.tri(); gl.disable(glow::BLEND); }
            }
            g.copy(&self.b.work, src, q[0], q[1], qw, qh, 0, 0); let sel = self.doc.sel.as_ref(); let mut u = self.dab_uni(&b, w, h);
            u.extend([("uSrc", U::T(src)), ("uCarry", U::T(&self.carry)), ("uSel", sel.map_or(U::No, |s| U::T(&s.tex))), ("uOrg", U::V2([q[0] as f32, q[1] as f32])), ("uDelta", U::V2([dx, dy])), ("uMode", U::I(match b.mix { Mix::Smear => 1, Mix::Blur => 2, _ => 0 })), ("uSlot", U::I(slot as i32)), ("uMix", U::F(b.mix_amt)), ("uDensity", U::F(b.density)), ("uUseSel", U::B(sel.is_some())), ("uLock", U::B(st.o.lock))]);
            g.use_prog("MIXDAB", &u); g.bind(&self.b.work, Some(q));
            unsafe { gl.bind_vertex_array(Some(self.one_vao)); gl.vertex_attrib_4_f32(0, k.x, k.y, k.r, k.a); gl.vertex_attrib_4_f32(1, k.angle, k.round, k.seed, k.flip); gl.vertex_attrib_4_f32(2, k.color[0], k.color[1], k.color[2], 1.0); gl.disable(glow::BLEND); gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4); }
        }
        self.stroke = Some(st);
    }
    pub fn end_stroke(&mut self, label: &str) {
        self.flush_stroke(); let Some(st) = self.stroke.take() else { return }; self.over.remove(&Rc::as_ptr(&st.o.tex)); let Some(r) = st.rect else { return };
        let p = if self.batch.is_some() { Patch { tex: self.carry.clone(), tiles: vec![], cols: 1, atlas: self.carry.clone() } } else { self.capture(&st.o.tex, st.tiles.into_iter().collect()) }; self.glx.pass(&st.o.tex, "COPY", &[("uTex", U::T(&self.b.work))], Some(r)); st.o.tex.touch(); self.invalidate(Some(r)); self.push(label, Act::Patch(p), None);
    }
    pub fn cancel_stroke(&mut self) { if let Some(st) = self.stroke.take() { self.over.remove(&Rc::as_ptr(&st.o.tex)); if st.rect.is_some() { self.invalidate(st.rect); } } }

    fn begin_plain(&mut self, erase: bool, opacity: f32) -> bool { let Some(tex) = self.target() else { return false }; let lock = self.lock_of(); self.begin_stroke(StrokeOpt { tex, erase, lock, opacity, brush: Brush::default() }); true }
    /// Terapkan mask berwarna (w*h) ke layer aktif, mengikuti seleksi dan kunci alpha.
    pub fn apply_mask_color(&mut self, m: &[u8], c: [f32; 3], erase: bool, opacity: f32, label: &str) {
        let Some(bb) = pixels::mask_box(m, self.doc.w, self.doc.h) else { return }; if !self.begin_plain(erase, opacity) { return; }
        let t = self.glx.tex(self.doc.w, self.doc.h, Fmt::R8); self.glx.write(&t, m, t.full()); self.glx.pass(&self.b.stroke, "TINTMASK", &[("uTex", U::T(&t)), ("uColor", U::V4([c[0], c[1], c[2], 1.0]))], None); self.mark(bb); self.end_stroke(label);
    }
    /// Seperti `apply_mask_color`, tetapi mask hanya seluas `r` (harus di dalam dokumen).
    pub fn apply_mask_in(&mut self, m: &[u8], r: Rect, c: [f32; 3], erase: bool, opacity: f32, label: &str) {
        if !self.begin_plain(erase, opacity) { return; } let (w, h) = (self.doc.w, self.doc.h); let t = match &self.r8 { Some(t) if (t.w, t.h) == (w, h) => t.clone(), _ => { let t = self.glx.tex(w, h, Fmt::R8); self.r8 = Some(t.clone()); t } };
        self.glx.write(&t, m, r); self.glx.pass(&self.b.stroke, "TINTMASK", &[("uTex", U::T(&t)), ("uColor", U::V4([c[0], c[1], c[2], 1.0]))], Some(r)); self.mark(r); self.end_stroke(label);
    }
    /// Terapkan gambar premultiplied seukuran dokumen ke layer aktif.
    pub fn apply_rgba(&mut self, p: &[u8], erase: bool, label: &str) { if !self.begin_plain(erase, 1.0) { return; } let t = self.layer_tex(); self.glx.write(&t, p, t.full()); self.glx.pass(&self.b.stroke, "COPY", &[("uTex", U::T(&t))], None); self.mark(t.full()); self.end_stroke(label); }
    fn full_mask(&self) -> Vec<u8> { self.doc.sel.as_ref().map_or_else(|| vec![255; (self.doc.w * self.doc.h) as usize], |s| s.data.iter().map(|&v| if v > 0 { 255 } else { 0 }).collect()) }
    pub fn fill(&mut self, c: [f32; 3]) { let m = self.full_mask(); self.apply_mask_color(&m, c, false, 1.0, "Isi warna"); }
    pub fn clear(&mut self) { let m = self.full_mask(); self.apply_mask_color(&m, [0.0; 3], true, 1.0, "Hapus isi"); }

    // ================= Seleksi =================
    pub fn make_sel(&self, data: Vec<u8>) -> Option<Rc<Sel>> { let bbox = pixels::mask_box(&data, self.doc.w, self.doc.h)?; let tex = self.glx.tex(self.doc.w, self.doc.h, Fmt::R8); self.glx.write(&tex, &data, tex.full()); Some(Rc::new(Sel { data, bbox, tex })) }
    pub fn select(&mut self, data: Option<Vec<u8>>, op: SelOp, label: &str) {
        let old = self.doc.sel.clone();
        let out = match (data, &old, op) {
            (Some(d), Some(o), SelOp::Add) => Some(d.iter().zip(&o.data).map(|(&a, &b)| a.max(b)).collect()), (Some(d), Some(o), SelOp::Sub) => Some(d.iter().zip(&o.data).map(|(&a, &b)| b.min(255 - a)).collect()),
            (Some(d), Some(o), SelOp::And) => Some(d.iter().zip(&o.data).map(|(&a, &b)| a.min(b)).collect::<Vec<u8>>()), (_, None, SelOp::Sub | SelOp::And) => None, (d, _, _) => d,
        };
        let s = out.and_then(|d| self.make_sel(d)); if s.is_none() && old.is_none() { return; } self.mutate(label, None, |e| e.doc.sel = s);
    }
    pub fn select_all(&mut self) { let n = (self.doc.w * self.doc.h) as usize; self.select(Some(vec![255; n]), SelOp::Replace, "Pilih semua"); }
    pub fn deselect(&mut self) { self.select(None, SelOp::Replace, "Batalkan seleksi"); }
    pub fn map_sel(&mut self, label: &str, f: impl FnOnce(&[u8], i32, i32) -> Vec<u8>) { if let Some(s) = self.doc.sel.clone() { let d = f(&s.data, self.doc.w, self.doc.h); self.select(Some(d), SelOp::Replace, label); } }
    pub fn invert_sel(&mut self) { if self.doc.sel.is_none() { return self.select_all(); } self.map_sel("Balik seleksi", |d, _, _| d.iter().map(|v| 255 - v).collect()); }
    pub fn sel_from_layer(&mut self) { if let Some(t) = self.active().and_then(|l| l.tex.clone()) { let p = self.glx.read(&t, t.full()); self.select(Some(p.chunks_exact(4).map(|c| c[3]).collect()), SelOp::Replace, "Seleksi dari layer"); } }
    pub fn read_source(&mut self, s: Source) -> Vec<u8> {
        if s == Source::Layer { if let Some(t) = self.active().and_then(|l| l.tex.clone()) { return self.glx.read(&t, t.full()); } }
        if s == Source::Reference { let mut v = vec![]; walk(&self.doc.root, &mut |l| if l.reference && !l.group && self.visible(l.id) { let mut c = l.clone(); c.clip = false; v.push(c); }); if !v.is_empty() { let t = self.bake(&v); return self.glx.read(&t, t.full()); } }
        self.update_comp(); let c = self.b.comp.clone(); self.glx.read(&c, c.full())
    }
    pub fn flood(&mut self, x: f64, y: f64, s: Source, o: pixels::Flood) -> Option<Vec<u8>> { let (x, y) = (x.floor() as i32, y.floor() as i32); if x < 0 || y < 0 || x >= self.doc.w || y >= self.doc.h { return None; } let p = self.read_source(s); Some(pixels::flood(&p, self.doc.w, self.doc.h, x, y, o)) }

    // ================= Operasi layer =================
    fn insert(&mut self, l: Layer) {
        let (id, a) = (l.id, self.doc.active); let into = self.active().is_some_and(|x| x.group && x.open);
        if into { self.active_mut().unwrap().children.push(l); } else if let Some((v, i)) = siblings(&mut self.doc.root, a) { v.insert(i + 1, l); } else { self.doc.root.push(l); } self.doc.active = id;
    }
    pub fn add_tree(&mut self, l: Layer, label: &str) { self.mutate(label, None, |e| e.insert(l)); }
    pub fn add_layer(&mut self) { let n = self.unique("Layer"); let l = self.make(&n); self.mutate("Layer baru", None, |e| e.insert(l)); }
    pub fn add_group(&mut self) { let n = self.unique("Folder"); let mut l = self.make(&n); l.tex = None; l.group = true; l.mode = "through".into(); self.mutate("Folder baru", None, |e| e.insert(l)); }
    /// Layer baru dari piksel premultiplied, diletakkan di (x, y).
    pub fn add_image(&mut self, name: &str, p: &[u8], w: i32, h: i32, x: i32, y: i32, text: Option<TextInfo>) {
        let mut l = self.make(name); l.text = text; let t = l.tex.clone().unwrap();
        if let Some(q) = clip([x, y, x + w, y + h], t.w, t.h) { let mut o = Vec::with_capacity(((q[2] - q[0]) * (q[3] - q[1]) * 4) as usize); for r in q[1]..q[3] { let s = (((r - y) * w + q[0] - x) * 4) as usize; o.extend_from_slice(&p[s..s + ((q[2] - q[0]) * 4) as usize]); } self.glx.write(&t, &o, q); }
        self.mutate("Tambah gambar", None, |e| e.insert(l));
    }
    pub fn set(&mut self, id: u32, label: &str, key: Option<&str>, f: impl FnOnce(&mut Layer)) { self.mutate(label, key.map(|k| format!("{k}{id}")), |e| if let Some(l) = find_mut(&mut e.doc.root, id) { f(l) }); }
    pub fn remove(&mut self) { let a = self.doc.active; self.mutate("Hapus layer", None, |e| if let Some((v, i)) = siblings(&mut e.doc.root, a) { v.remove(i); let n = v.get(i.saturating_sub(1)).map(|l| l.id); let any = n.or_else(|| e.doc.root.last().map(|l| l.id)); e.doc.active = any.unwrap_or(0); }); }
    pub fn duplicate(&mut self) {
        let Some(mut c) = self.active().cloned() else { return }; let a = self.doc.active; c.name += tl(" salinan"); let mut v = vec![c];
        let mut next = self.next_id; walk_mut(&mut v, &mut |l| { l.p.id = next; next += 1; for t in [&mut l.tex, &mut l.mask].into_iter().flatten() { *t = self.glx.clone_tex(t); } }); self.next_id = next; let c = v.pop().unwrap();
        self.mutate("Duplikat layer", None, |e| { let id = c.id; let (v, i) = siblings(&mut e.doc.root, a).unwrap(); v.insert(i + 1, c); e.doc.active = id; });
    }
    /// place: 0 = di bawah target, 1 = di atas target, 2 = ke dalam folder
    pub fn move_layer(&mut self, id: u32, to: u32, place: u8) {
        if id == to || find(&self.doc.root, id).is_none_or(|l| find(&l.children, to).is_some()) || find(&self.doc.root, to).is_none() { return; }
        self.mutate("Pindah urutan layer", None, |e| { let (v, i) = siblings(&mut e.doc.root, id).unwrap(); let l = v.remove(i); if place == 2 { find_mut(&mut e.doc.root, to).unwrap().children.push(l); } else { let (v, i) = siblings(&mut e.doc.root, to).unwrap(); v.insert(i + place as usize, l); } });
    }
    pub fn nudge_layer(&mut self, up: bool) { let a = self.doc.active; let Some((v, i)) = siblings(&mut self.doc.root, a) else { return }; let j = if up { i + 1 } else { i.wrapping_sub(1) }; if let Some(t) = v.get(j).map(|l| l.id) { self.move_layer(a, t, up as u8); } }
    pub fn merge_down(&mut self) -> Result<(), &'static str> {
        let a = self.doc.active; let (v, i) = siblings(&mut self.doc.root, a).ok_or(tl("Pilih layer dulu."))?; let l = v[i].clone(); let below = i.checked_sub(1).map(|k| v[k].clone());
        if l.group { let mut s = l.clone(); s.clip = false; s.opacity = 1.0; s.mode = "normal".into(); s.visible = true; let t = self.bake(&[s]); self.mutate("Gabung folder", None, |e| { let (v, i) = siblings(&mut e.doc.root, a).unwrap(); let x = &mut v[i]; x.group = false; x.children.clear(); x.tex = Some(t); x.mask = None; x.tint = None; x.tone = None; if x.mode == "through" { x.mode = "normal".into(); } }); return Ok(()); }
        let b = below.ok_or(tl("Tidak ada layer di bawahnya."))?; if b.group { return Err(tl("Layer di bawahnya adalah folder.")); } if b.locked || l.locked { return Err(tl("Salah satu layer terkunci.")); }
        let mut base = b.clone(); base.clip = false; base.mode = "normal".into(); base.visible = true; let t = self.bake(&[base, l]);
        self.mutate("Gabung ke bawah", None, |e| { let (v, i) = siblings(&mut e.doc.root, a).unwrap(); v.remove(i); let x = &mut v[i - 1]; x.tex = Some(t); x.mask = None; x.opacity = 1.0; x.tint = None; x.tone = None; x.text = None; x.edit_mask = false; e.doc.active = b.id; }); Ok(())
    }
    pub fn flatten(&mut self, copy: bool) { let root = self.doc.root.clone(); let t = self.bake(&root); let mut l = self.make(if copy { tl("Gabungan") } else { tl("Gambar") }); l.tex = Some(t); self.mutate(if copy { "Salinan gabungan" } else { "Ratakan layer" }, None, |e| { e.doc.active = l.id; if !copy { e.doc.root.clear(); } e.doc.root.push(l); }); }
    pub fn add_mask(&mut self) { let Some(l) = self.active() else { return }; if l.mask.is_some() { return; } let id = l.id; let t = self.layer_tex(); if let Some(s) = &self.doc.sel { self.glx.pass(&t, "TINTMASK", &[("uTex", U::T(&s.tex)), ("uColor", U::V4([0., 0., 0., 1.]))], None); } else { self.glx.clear(&t, [0., 0., 0., 1.], None); } self.set(id, "Tambah mask", None, |l| { l.mask = Some(t); l.mask_on = true; l.edit_mask = true; }); }
    pub fn apply_mask(&mut self) { let Some(l) = self.active() else { return }; let (Some(s), Some(m)) = (l.tex.clone(), l.mask.clone()) else { return }; let id = l.id; let t = self.layer_tex(); self.draw_layer(&t, &s, t.full(), Look { opacity: 1.0, mode: "normal", mask: Some(m), clip: false, tint: None, tone: None }); self.set(id, "Terapkan mask", None, |l| { l.tex = Some(t); l.mask = None; l.edit_mask = false; }); }
    /// Piksel terseleksi dari layer aktif (atau gabungan): RGBA lurus + kotaknya.
    pub fn grab(&mut self, merged: bool) -> Option<(Vec<u8>, Rect)> {
        let mut p = if merged { let t = self.layer_tex(); self.composite(&t, t.full(), true, Opt::default()); self.glx.read(&t, t.full()) } else { let t = self.active()?.tex.clone()?; self.glx.read(&t, t.full()) };
        if let Some(s) = &self.doc.sel { for (c, &m) in p.chunks_exact_mut(4).zip(&s.data) { if m < 255 { for v in c { *v = (*v as u32 * m as u32 / 255) as u8; } } } }
        let b = pixels::alpha_box(&p, self.doc.w, self.doc.h)?; let mut o = vec![]; for y in b[1]..b[3] { let s = ((y * self.doc.w + b[0]) * 4) as usize; o.extend_from_slice(&p[s..s + ((b[2] - b[0]) * 4) as usize]); } pixels::unpremul(&mut o); Some((o, b))
    }

    // ================= Transformasi =================
    pub fn begin_transform(&mut self) -> bool {
        let Some(l) = self.active().cloned() else { return false }; let (w, h) = (self.doc.w, self.doc.h); let sel = self.doc.sel.clone(); let mut todo = vec![];
        if l.edit_mask && l.mask.is_some() { todo.push((l.id, true, l.mask.clone().unwrap())); } else { walk(std::slice::from_ref(&l), &mut |n| { if let Some(t) = &n.tex { todo.push((n.id, false, t.clone())); } if let (Some(m), None) = (&n.mask, &sel) { todo.push((n.id, true, m.clone())); } }); }
        let only_mask = l.edit_mask && l.mask.is_some(); let mut items = vec![]; let mut bbox = None;
        for (id, mask, src) in todo {
            let g = &self.glx; let fl = g.tex_mips(w, h);
            let base = if let Some(s) = &sel { let b = g.tex(w, h, Fmt::Rgba8); for (t, inv) in [(&fl, false), (&b, true)] { g.pass(t, "SELMUL", &[("uTex", U::T(&src)), ("uSel", U::T(&s.tex)), ("uInvert", U::B(inv))], None); } Some(b) } else { g.copy(&src, &fl, 0, 0, w, h, 0, 0); None };
            if !mask || only_mask { bbox = union(bbox, pixels::alpha_box(&g.read(&fl, fl.full()), w, h)); } g.mips(&fl); items.push(TfItem { layer: id, mask, src, fl, base, out: g.tex(w, h, Fmt::Rgba8) });
        }
        let Some(bbox) = bbox else { return false }; for i in &items { self.over.insert(Rc::as_ptr(&i.src), i.out.clone()); }
        self.tf = Some(Transform { items, bbox, m: M3::ID }); self.update_transform(M3::ID, false); true
    }
    pub fn update_transform(&mut self, m: M3, nearest: bool) {
        let tmp = self.temp(0); let Some(tf) = &mut self.tf else { return }; tf.m = m; let g = &self.glx; let inv = m.inv();
        for i in &tf.items { let sz = [i.fl.w as f32, i.fl.h as f32]; let dst = if i.base.is_some() { &tmp } else { &i.out }; g.pass(dst, "WARP", &[("uTex", U::T(&i.fl)), ("uInv", U::M(inv)), ("uSrcSize", U::V2(sz)), ("uNearest", U::B(nearest))], None); if let Some(b) = &i.base { g.pass(&i.out, "OVER", &[("uBase", U::T(b)), ("uTop", U::T(&tmp))], None); } }
        self.invalidate(None);
    }
    pub fn end_transform(&mut self, commit: bool, label: &str) {
        let Some(tf) = self.tf.take() else { return }; for i in &tf.items { self.over.remove(&Rc::as_ptr(&i.src)); } self.invalidate(None); if !commit || tf.m == M3::ID { return; }
        let sel = self.doc.sel.clone().and_then(|s| { let g = &self.glx; let (a, b) = (self.layer_tex(), self.layer_tex()); g.pass(&a, "TINTMASK", &[("uTex", U::T(&s.tex)), ("uColor", U::V4([0., 0., 0., 1.]))], None); g.pass(&b, "WARP", &[("uTex", U::T(&a)), ("uInv", U::M(tf.m.inv())), ("uSrcSize", U::V2([a.w as f32, a.h as f32])), ("uNearest", U::B(false))], None); let p = g.read(&b, b.full()); self.make_sel(p.chunks_exact(4).map(|c| c[3]).collect()) });
        let pure = tf.m.is_translation(); let d = [tf.m.0[6] as f32, tf.m.0[7] as f32];
        self.mutate(label, None, |e| { for i in tf.items { i.out.touch(); if let Some(l) = find_mut(&mut e.doc.root, i.layer) { if i.mask { l.mask = Some(i.out); } else { l.tex = Some(i.out); } l.text = l.text.take().filter(|_| pure && !i.mask || i.mask).map(|mut t| { if !i.mask { t.x += d[0]; t.y += d[1]; } t }); } } e.doc.sel = sel; });
    }
    /// Ubah ukuran, putar, atau potong seluruh dokumen. m: koordinat lama -> baru.
    pub fn remap(&mut self, w: i32, h: i32, m: M3, label: &str) {
        let (ow, oh) = (self.doc.w, self.doc.h); let (w, h) = (w.max(1), h.max(1)); let inv = m.inv();
        self.mutate(label, None, |e| {
            let g = &e.glx; let conv = |t: &T| { let s = g.tex_mips(ow, oh); g.copy(t, &s, 0, 0, ow, oh, 0, 0); g.mips(&s); let n = g.tex(w, h, Fmt::Rgba8); g.pass(&n, "WARP", &[("uTex", U::T(&s)), ("uInv", U::M(inv)), ("uSrcSize", U::V2([ow as f32, oh as f32])), ("uNearest", U::B(m.is_translation()))], None); n };
            walk_mut(&mut e.doc.root, &mut |l| { for t in [&mut l.tex, &mut l.mask].into_iter().flatten() { *t = conv(t); } l.text = l.text.take().filter(|_| m.is_translation()).map(|mut t| { t.x += m.0[6] as f32; t.y += m.0[7] as f32; t }); });
            e.doc.sel = None; e.doc.w = w; e.doc.h = h; e.realloc();
        });
    }

    // ================= Filter =================
    pub fn begin_filter(&mut self) -> bool { let (Some(l), Some(src)) = (self.active(), self.target()) else { return false }; let (layer, mask) = (l.id, l.edit_mask && l.mask.is_some()); let out = self.glx.clone_tex(&src); let tmp = self.glx.tex(src.w, src.h, Fmt::Rgba16f); self.over.insert(Rc::as_ptr(&src), out.clone()); self.ft = Some(FilterState { layer, mask, src, out, tmp }); true }
    /// kind: 0 HSL, 1 terang/kontras, 2 blur, 3 tajamkan, 4 balik warna, 5 ekstrak garis, 6 posterisasi
    pub fn update_filter(&mut self, kind: i32, p: [f32; 4]) {
        let Some(f) = &self.ft else { return }; let g = &self.glx; let sel = self.doc.sel.as_ref();
        let run = |dst: &Tex, src: &Tex, k: i32, dir: [f32; 2], s: bool| g.pass(dst, "FILTER", &[("uTex", U::T(src)), ("uOrig", U::T(&f.src)), ("uSel", sel.map_or(U::No, |s| U::T(&s.tex))), ("uKind", U::I(k)), ("uP", U::V4(p)), ("uDir", U::V2(dir)), ("uUseSel", U::B(s && sel.is_some()))], None);
        match kind { 2 => { run(&f.tmp, &f.src, 2, [1., 0.], false); run(&f.out, &f.tmp, 2, [0., 1.], true); } 3 => { let b = g.tex(f.src.w, f.src.h, Fmt::Rgba16f); run(&f.tmp, &f.src, 2, [1., 0.], false); run(&b, &f.tmp, 2, [0., 1.], false); run(&f.out, &b, 3, [0., 0.], true); } k => run(&f.out, &f.src, k, [0., 0.], true) }
        self.invalidate(None);
    }
    pub fn end_filter(&mut self, commit: bool, label: &str) { let Some(f) = self.ft.take() else { return }; self.over.remove(&Rc::as_ptr(&f.src)); self.invalidate(None); if commit { f.out.touch(); self.set(f.layer, label, None, |l| if f.mask { l.mask = Some(f.out) } else { l.tex = Some(f.out) }); } }
    /// Hasil akhir RGBA lurus, tanpa layer sketsa.
    pub fn export(&mut self, paper: bool) -> Vec<u8> { let t = self.layer_tex(); self.composite(&t, t.full(), paper, Opt { export: true }); let mut p = self.glx.read(&t, t.full()); pixels::unpremul(&mut p); p }
}
