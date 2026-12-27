//! Perintah kanvas untuk add-on dan program luar. Skrip Rhai dan sambungan luar memakai daftar yang sama.
//! Nama perintah dan pesan galatnya berbahasa Inggris karena dibaca pembuat add-on, jadi file ini tidak ikut diterjemahkan.
use crate::app::*;
use crate::brush::{Brush, Group, Mix, StrokeGen, SymMode, Symmetry};
use crate::engine::*;
use crate::gl::M3;
use crate::lang::{tl, to_en};
use crate::shaders::BLEND_MODES;
use crate::{pixels, raster};
use serde_json::{json, Map, Value};

pub type Res<T = Value> = Result<T, String>;
/// Naik hanya bila ada perubahan yang merusak add-on lama.
pub const API: i64 = 1;

/// (nama, pilihan yang dikenal, keterangan). Dipakai untuk pemeriksaan, pendaftaran ke Rhai, dan panduan untuk AI.
pub const CMDS: &[(&str, &str, &str)] = &[
    ("canvas", "", "The picture: width, height, dpi, name, paper, main, sub, layer (the active one), selection, whiteboard, and the app language (en or id). On the whiteboard also page and pages."),
    ("layers", "", "All layers from bottom to top, each with id, name, kind, parent, and settings."),
    ("brushes", "", "Names of the available brushes."),
    ("bounds", "layer", "Box [x, y, w, h] around the painted pixels of a layer, or nothing when it is empty."),
    ("pixel", "x y", "Color of the finished picture at a point, or nothing when it is transparent."),
    ("palette", "count", "The main colors of the finished picture, most used first. count: 1 to 16."),
    ("set_color", "main sub", "Changes the user's main or secondary color."),
    ("add_layer", "name opacity mode clip visible lock_alpha draft reference", "Adds an empty layer above the active one, or inside it when the active one is an open folder. The new layer becomes active. Returns its id."),
    ("add_folder", "name opacity mode clip visible", "Adds a folder and makes it active, so the next layers go inside it. Returns its id."),
    ("select_layer", "layer", "Makes a layer active."),
    ("set_layer", "layer name opacity mode clip visible locked lock_alpha draft reference", "Changes layer settings. opacity: 0 to 1. mode: normal, multiply, screen, overlay, and so on."),
    ("delete_layer", "layer", "Deletes a layer or folder."),
    ("duplicate_layer", "layer", "Copies a layer and makes the copy active. Returns its id."),
    ("move_layer", "layer to place", "Moves a layer next to another one. place: above, below, or inside (for folders)."),
    ("merge_down", "layer", "Merges a layer into the one below it, or flattens a folder."),
    ("clear_layer", "layer", "Erases the layer, or only the selected area."),
    ("stroke", "points brush size color opacity erase smooth taper layer", "Paints with one of the user's brushes. points: [[x, y], ...] or [[x, y, pressure], ...] with pressure 0 to 1. smooth: false keeps sharp corners. taper: thin ends."),
    ("line", "from to width color opacity erase arrow layer", "Straight line from [x, y] to [x, y]."),
    ("rect", "x y w h radius fill line width opacity erase layer", "Rectangle. fill and line are colors; width is the line width. Without either, it is filled with the main color."),
    ("ellipse", "x y w h fill line width opacity erase layer", "Ellipse inside the box x, y, w, h."),
    ("polygon", "points fill line width opacity erase closed layer", "Shape through the given points. closed: false draws an open line."),
    ("fill", "color layer", "Fills the whole layer, or only the selected area."),
    ("bucket", "x y color tolerance expand contiguous source layer", "Fills an area like the bucket tool. source: all (default) or layer."),
    ("gradient", "from to colors radial layer", "Gradient between two points. colors: two colors; the second may be \"transparent\"."),
    ("text", "text x y size font bold italic align spacing color layer", "Adds a text layer with its top left corner at x, y. align: left, center, or right. With layer, changes that text layer. Returns layer, x, y, w, h."),
    ("svg", "code x y w h name", "Draws SVG markup on a new layer. Good for curves and detailed shapes. Returns the layer id."),
    ("select", "shape x y w h points op color tolerance grow feather layer", "Sets the selection. shape: rect, ellipse, polygon, all, none, invert, layer, or color (picked at x, y). op: replace, add, subtract, or intersect. Later drawing only affects the selection."),
    ("filter", "kind hue saturation lightness brightness contrast radius strength levels layer", "Applies a filter. kind: hsl, brightness, blur, sharpen, invert, or posterize."),
    ("transform", "move scale rotate flip layer", "Moves [dx, dy], scales (number or [x, y]), rotates (degrees), or flips (h or v) the layer around its centre."),
    ("resize_canvas", "width height x y scale", "Changes the canvas size. x, y: where the old picture goes. scale: true stretches the picture instead."),
    ("page", "number add delete", "Whiteboard only: shows page number (1 is the first), or add: true for a new page, or delete: true. Returns the current page number."),
    ("message", "text", "Shows a short message at the bottom of the screen."),
    ("progress", "value", "Shows how far a long job is, from 0 to 1."),
];
/// Hanya untuk program luar yang sudah diizinkan pengguna, tidak untuk skrip.
pub const EXT: &[(&str, &str)] = &[("image", "max x y w h"), ("export", "name format scale"), ("new_canvas", "width height dpi"), ("undo", ""), ("redo", ""), ("guide", ""), ("run_script", "code name")];

/// Pembaca pilihan sebuah perintah, dengan pesan yang menyebut nama pilihannya.
struct A<'a>(&'a Map<String, Value>);
impl<'a> A<'a> {
    fn v(&self, k: &str) -> Option<&'a Value> { self.0.get(k).filter(|v| !v.is_null()) }
    fn num(k: &str, v: &Value) -> Res<f32> { v.as_f64().filter(|v| v.abs() <= 1e6).map(|v| v as f32).ok_or_else(|| format!("{k} must be a number.")) }
    fn opt(&self, k: &str) -> Res<Option<f32>> { self.v(k).map(|v| Self::num(k, v)).transpose() }
    fn or(&self, k: &str, d: f32) -> Res<f32> { Ok(self.opt(k)?.unwrap_or(d)) }
    fn need(&self, k: &str) -> Res<f32> { self.opt(k)?.ok_or_else(|| format!("{k} is missing.")) }
    fn range(&self, k: &str, d: f32, lo: f32, hi: f32) -> Res<f32> { let v = self.or(k, d)?; if (lo..=hi).contains(&v) { Ok(v) } else { Err(format!("{k} must be between {lo} and {hi}.")) } }
    fn str(&self, k: &str) -> Res<Option<&'a str>> { self.v(k).map(|v| v.as_str().ok_or_else(|| format!("{k} must be text."))).transpose() }
    fn bool(&self, k: &str) -> Res<Option<bool>> { self.v(k).map(|v| v.as_bool().ok_or_else(|| format!("{k} must be true or false."))).transpose() }
    fn on(&self, k: &str, d: bool) -> Res<bool> { Ok(self.bool(k)?.unwrap_or(d)) }
    fn id(&self, k: &str) -> Res<Option<u32>> { self.v(k).map(|v| v.as_u64().and_then(|v| u32::try_from(v).ok()).ok_or_else(|| format!("{k} must be a layer id."))).transpose() }
    fn pt(k: &str, v: &Value) -> Res<[f32; 3]> { let bad = || format!("{k} must be [x, y]."); let l = v.as_array().filter(|l| l.len() == 2 || l.len() == 3).ok_or_else(bad)?; Ok([Self::num(k, &l[0])?, Self::num(k, &l[1])?, match l.get(2) { Some(p) => Self::num(k, p)?.clamp(0.0, 1.0), None => 1.0 }]) }
    fn point(&self, k: &str) -> Res<[f32; 2]> { let p = Self::pt(k, self.v(k).ok_or_else(|| format!("{k} is missing."))?)?; Ok([p[0], p[1]]) }
    fn points(&self, min: usize) -> Res<Vec<[f32; 3]>> { let l = self.v("points").and_then(|v| v.as_array()).ok_or("points must be a list like [[10, 20], [30, 40]].")?; if l.len() < min { return Err(format!("points needs at least {min} points.")); } if l.len() > 50_000 { return Err("points can hold at most 50000 points.".into()); } l.iter().map(|v| Self::pt("points", v)).collect() }
    fn quad(&self) -> Res<[f32; 4]> { let q = [self.need("x")?, self.need("y")?, self.need("w")?, self.need("h")?]; if q[2] <= 0.0 || q[3] <= 0.0 { return Err("w and h must be greater than 0.".into()); } Ok(q) }
}
fn choice<'a>(k: &str, v: &str, of: &[&'a str]) -> Res<&'a str> { of.iter().find(|o| o.eq_ignore_ascii_case(v)).copied().ok_or_else(|| format!("{k}: \"{v}\" is not one of {}.", of.join(", "))) }
pub fn css(c: [f32; 3]) -> String { format!("#{}", hex(c)) }

/// Panduan ringkas seluruh perintah, untuk AI yang tersambung.
pub fn guide() -> String {
    let mut s = String::from("Scripts are written in Rhai (looks like JavaScript/Rust). Every command takes one map of options: rect(#{x: 10, y: 10, w: 200, h: 80, fill: \"#ffcc00\"}). Commands without options are called like canvas().\nCoordinates are canvas pixels, 0,0 is the top left. Colors are \"#rrggbb\", \"main\", or \"sub\". `layer` is optional and means the active layer. The whole script becomes one undo step, and an error undoes everything it did.\nExtra functions: rand() from 0 to 1, rand(a, b), hsv(h, s, v) with each value 0 to 1, mix(color1, color2, amount), print(x). Dividing whole numbers drops the decimals, so write 1.0 / 3.\n\nCommands:\n");
    for (n, k, h) in CMDS { s += &format!("- {n}({}): {h}\n", if k.is_empty() { String::new() } else { format!("#{{{}}}", k.replace(' ', ", ")) }); }
    s += &format!("\nBlend modes: {}\n", BLEND_MODES.iter().map(|m| m.0).collect::<Vec<_>>().join(", "));
    s + "\nExample:\nlet c = canvas();\nlet sky = add_layer(#{name: \"Sky\"});\ngradient(#{from: [0, 0], to: [0, c.height], colors: [\"#1b2a6b\", \"#ff9a76\"]});\nadd_layer(#{name: \"Stars\", opacity: 0.8});\nfor i in 0..60 {\n    let r = rand(1, 4);\n    ellipse(#{x: rand(0, c.width), y: rand(0, c.height / 2), w: r, h: r, fill: \"#ffffff\"});\n}\n"
}

impl App {
    /// Jalankan satu perintah. Pemanggil sudah membuka rombongan undo lewat `Engine::begin_batch`.
    pub fn api(&mut self, name: &str, args: &Value, who: &str) -> Res {
        let Some(c) = CMDS.iter().find(|c| c.0 == name) else { return Err(format!("There is no command called \"{name}\".")) };
        let none = Map::new(); let m = match args { Value::Null => &none, Value::Object(m) => m, _ => return Err(format!("{name} takes options like #{{...}}.")) };
        if let Some(k) = m.keys().find(|k| !c.1.split(' ').any(|x| x == *k)) { return Err(format!("{name} has no option \"{k}\". It knows: {}.", if c.1.is_empty() { "none".into() } else { c.1.replace(' ', ", ") })); }
        self.api_run(name, &A(m), who).map_err(|e| if e.starts_with(name) { e } else { format!("{name}: {e}") })
    }
    fn api_run(&mut self, name: &str, a: &A, who: &str) -> Res {
        let (w, h) = (self.e.doc.w, self.e.doc.h); let (wf, hf) = (w as f32, h as f32); let board = self.board.is_some(); let ok = Ok(Value::Null);
        if board && ["add_layer", "add_folder", "select_layer", "set_layer", "delete_layer", "duplicate_layer", "move_layer", "merge_down", "resize_canvas"].contains(&name) { return Err("Not available on the whiteboard, where every page is one layer.".into()); }
        match name {
            "canvas" => { let d = &self.e.doc; let mut v = json!({ "width": w, "height": h, "dpi": d.dpi, "name": self.name, "paper": css(d.paper), "main": css(self.p.main), "sub": css(self.p.sub), "layer": d.active, "whiteboard": board, "language": if crate::lang::is_id() { "id" } else { "en" }, "selection": d.sel.as_ref().map(|s| rect(s.bbox)) }); if board { let (i, n) = self.e.page(); v["page"] = json!(i + 1); v["pages"] = json!(n); } Ok(v) }
            "layers" => { fn go(l: &[Layer], parent: Option<u32>, v: &mut Vec<Value>) { for x in l { let mut j = json!({ "id": x.id, "name": x.name, "kind": if x.group { "folder" } else if x.text.is_some() { "text" } else { "paint" }, "parent": parent, "visible": x.visible, "opacity": (x.opacity as f64 * 1000.0).round() / 1000.0, "mode": x.mode, "clip": x.clip, "locked": x.locked, "lock_alpha": x.lock_alpha, "draft": x.draft, "reference": x.reference, "mask": x.mask.is_some() }); if let Some(t) = &x.text { j["text"] = json!(t.text); } v.push(j); go(&x.children, Some(x.id), v); } } let mut v = vec![]; go(&self.e.doc.root, None, &mut v); Ok(Value::Array(v)) }
            "brushes" => Ok(self.p.brushes.iter().map(|b| Value::from(to_en(&b.name))).collect()),
            "bounds" => { let id = a.id("layer")?.unwrap_or(self.e.doc.active); let t = find(&self.e.doc.root, id).ok_or_else(|| missing(id))?.tex.clone().ok_or("This is a folder.")?; let p = self.e.glx.read(&t, t.full()); Ok(json!(pixels::alpha_box(&p, w, h).map(rect))) }
            "pixel" => Ok(json!(self.e.pick(a.need("x")? as f64, a.need("y")? as f64, false).map(css))),
            "palette" => { let n = a.range("count", 6.0, 1.0, 16.0)? as usize; let p = self.e.read_source(Source::All); Ok(palette(&p, n).into_iter().map(|c| Value::from(css(c))).collect()) }
            "set_color" => { for (k, i) in [("main", 0), ("sub", 1)] { if a.v(k).is_some() { let c = self.api_col(a, k)?; let old = std::mem::replace(&mut self.which, i); self.set_color(c); self.which = old; } } self.hsv = crate::widgets::rgb2hsv(self.color(), self.hsv[0]); ok }
            "add_layer" | "add_folder" => { self.room()?; if name == "add_layer" { self.e.add_layer(); } else { self.e.add_group(); } self.api_props(self.e.doc.active, a)?; Ok(json!(self.e.doc.active)) }
            "select_layer" => { let id = a.id("layer")?.ok_or("layer is missing.")?; find(&self.e.doc.root, id).ok_or_else(|| missing(id))?; self.e.doc.active = id; self.scroll_to = Some(id); ok }
            "set_layer" => { let id = a.id("layer")?.unwrap_or(self.e.doc.active); self.api_props(id, a)?; ok }
            "delete_layer" => self.at_layer(a, |s| { let mut lock = false; walk(std::slice::from_ref(s.e.active().ok_or("There is no active layer.")?), &mut |l| lock |= l.locked); if lock { return Err("The layer is locked.".into()); } s.e.remove(); Ok(Value::Null) }),
            "duplicate_layer" => { self.room()?; if let Some(id) = a.id("layer")? { find(&self.e.doc.root, id).ok_or_else(|| missing(id))?; self.e.doc.active = id; } self.e.duplicate(); Ok(json!(self.e.doc.active)) }
            "move_layer" => { let id = a.id("layer")?.unwrap_or(self.e.doc.active); let to = a.id("to")?.ok_or("to is missing.")?; let p = match choice("place", a.str("place")?.unwrap_or("above"), &["above", "below", "inside"])? { "above" => 1, "below" => 0, _ => 2 }; let l = find(&self.e.doc.root, id).ok_or_else(|| missing(id))?; if id == to || find(&l.children, to).is_some() { return Err("A layer cannot be moved into itself.".into()); } let t = find(&self.e.doc.root, to).ok_or_else(|| missing(to))?; if p == 2 && !t.group { return Err("place: inside only works with folders.".into()); } self.e.move_layer(id, to, p); ok }
            "merge_down" => { let id = a.id("layer")?; if let Some(id) = id { find(&self.e.doc.root, id).ok_or_else(|| missing(id))?; self.e.doc.active = id; } self.e.merge_down()?; Ok(json!(self.e.doc.active)) }
            "clear_layer" => self.paint(a, |s| { s.e.clear(); Ok(Value::Null) }),
            "stroke" => self.api_stroke(a),
            "line" => { let (p, q) = (a.point("from")?, a.point("to")?); let lw = a.range("width", 4.0, 0.1, 4000.0)?; let c = self.api_col(a, "color")?; let k = if a.on("arrow", false)? { raster::Shape::Arrow } else { raster::Shape::Line }; let p = raster::shape(k, p, q, lw, 0).ok_or("The line has no length.")?; self.api_shape(a, p, None, Some((c, lw))) }
            "rect" | "ellipse" => { let q = a.quad()?; let k = if name == "rect" { raster::Shape::Rect } else { raster::Shape::Ellipse }; let r = if name == "rect" { a.range("radius", 0.0, 0.0, 1e5)?.min(q[2].min(q[3]) / 2.0) } else { 0.0 }; let p = raster::shape(k, [q[0], q[1]], [q[0] + q[2], q[1] + q[3]], r, 4).ok_or("The shape is empty.")?; self.api_fill_line(a, p, true) }
            "polygon" => { let v: Vec<[f32; 2]> = a.points(2)?.iter().map(|p| [p[0], p[1]]).collect(); let closed = a.on("closed", true)?; let p = raster::polygon(&v, closed).ok_or("The shape is empty.")?; self.api_fill_line(a, p, closed) }
            "fill" => { let c = self.api_col(a, "color")?; self.paint(a, |s| { s.e.fill(c); Ok(Value::Null) }) }
            "bucket" => { let c = self.api_col(a, "color")?; let (x, y) = (a.need("x")?, a.need("y")?); let o = pixels::Flood { tol: a.range("tolerance", 0.12, 0.0, 1.0)?, gap: 0.0, expand: a.range("expand", 1.0, -50.0, 50.0)?, contiguous: a.on("contiguous", true)? }; let src = if choice("source", a.str("source")?.unwrap_or("all"), &["all", "layer"])? == "all" { Source::All } else { Source::Layer }; self.paint(a, |s| { let m = s.e.flood(x as f64, y as f64, src, o).ok_or("The point is outside the canvas.")?; s.e.apply_mask_color(&m, c, false, 1.0, ""); Ok(Value::Null) }) }
            "gradient" => { let (p, q) = (a.point("from")?, a.point("to")?); let l = a.v("colors").and_then(|v| v.as_array()).filter(|l| l.len() == 2).ok_or("colors must be a list of two colors.")?; let mut c = [[0.0; 4]; 2]; for i in 0..2 { let t = l[i].as_str().ok_or("colors must be text like \"#ff8800\".")?; c[i] = if t == "transparent" { [f32::NAN, 0.0, 0.0, 0.0] } else { let k = self.col(t)?; [k[0], k[1], k[2], 1.0] }; } for i in 0..2 { if c[i][0].is_nan() { let o = c[1 - i]; if o[0].is_nan() { return Err("Only one color can be transparent.".into()); } c[i] = [o[0], o[1], o[2], 0.0]; } } let g = raster::gradient(w, h, p, q, c[0], c[1], a.on("radial", false)?); self.paint(a, |s| { s.e.apply_rgba(&g, false, ""); Ok(Value::Null) }) }
            "text" => self.api_text(a),
            "svg" => { self.room()?; let px = svg(a.str("code")?.ok_or("code is missing.")?, [a.or("x", 0.0)?, a.or("y", 0.0)?], a.opt("w")?, a.opt("h")?, w, h)?; let n = short(a.str("name")?.unwrap_or("SVG")); self.on_page("", |s| s.e.add_image(&n, &px, w, h, 0, 0, None)); Ok(json!(self.e.doc.active)) }
            "select" => self.api_select(a),
            "filter" => { let one = |k: &str| a.range(k, 0.0, -1.0, 1.0); let (k, p) = match choice("kind", a.str("kind")?.ok_or("kind is missing.")?, &["hsl", "brightness", "blur", "sharpen", "invert", "posterize"])? { "hsl" => (0, [a.range("hue", 0.0, -360.0, 360.0)? / 360.0, one("saturation")?, one("lightness")?, 0.0]), "brightness" => (1, [one("brightness")?, one("contrast")?.min(0.98), 0.0, 0.0]), "blur" => (2, [a.range("radius", 6.0, 0.3, 80.0)?, 0.0, 0.0, 0.0]), "sharpen" => (3, [a.range("radius", 2.0, 0.5, 20.0)?, a.range("strength", 1.0, 0.0, 3.0)?, 0.0, 0.0]), "invert" => (4, [0.0; 4]), _ => (6, [a.range("levels", 4.0, 2.0, 16.0)?.round(), 0.0, 0.0, 0.0]) }; self.paint(a, |s| { if !s.e.begin_filter() { return Err("This layer cannot be filtered.".into()); } s.e.update_filter(k, p); s.e.end_filter(true, ""); Ok(Value::Null) }) }
            "transform" => { let mv = if a.v("move").is_some() { a.point("move")? } else { [0.0; 2] }; let mut sc = match a.v("scale") { None => [1.0; 2], Some(Value::Array(_)) => a.point("scale")?, Some(v) => [A::num("scale", v)?; 2] }; if sc.iter().any(|v| !(0.001..=1000.0).contains(v)) { return Err("scale must be greater than 0.".into()); } let r = a.or("rotate", 0.0)? as f64; match a.str("flip")? { None => {} Some(f) => if choice("flip", f, &["h", "v"])? == "h" { sc[0] = -sc[0] } else { sc[1] = -sc[1] } }
                self.at_layer(a, |s| { let mut lock = false; walk(std::slice::from_ref(s.e.active().ok_or("There is no active layer.")?), &mut |l| lock |= l.locked); if lock { return Err("The layer is locked.".into()); } if !s.e.begin_transform() { return Err("The layer is empty.".into()); } let b = s.e.tf.as_ref().unwrap().bbox; let (cx, cy) = ((b[0] + b[2]) as f64 / 2.0, (b[1] + b[3]) as f64 / 2.0); let plain = sc == [1.0; 2] && r == 0.0; let mv = [mv[0] as f64, mv[1] as f64]; let m = if plain { M3::t(mv[0].round(), mv[1].round()) } else { M3::t(cx + mv[0], cy + mv[1]) * M3::r(r.to_radians()) * M3::s(sc[0] as f64, sc[1] as f64) * M3::t(-cx, -cy) }; s.e.update_transform(m, plain); s.e.end_transform(true, ""); Ok(Value::Null) }) }
            "resize_canvas" => { let size = |k: &str, d: i32| a.range(k, d as f32, 1.0, 12000.0).map(|v| v.round() as i32); let (nw, nh) = (size("width", w)?, size("height", h)?); let m = if a.on("scale", false)? { M3::s(nw as f64 / wf as f64, nh as f64 / hf as f64) } else { M3::t(a.or("x", ((nw - w) / 2) as f32)?.round() as f64, a.or("y", ((nh - h) / 2) as f32)?.round() as f64) }; self.e.remap(nw, nh, m, ""); self.fit(); ok }
            "page" => { if !board { return Err("Only available on the whiteboard.".into()); } if a.on("add", false)? { self.room()?; self.e.page_add(); } else if a.on("delete", false)? { self.e.page_del(); } else if a.v("number").is_some() { let n = a.range("number", 1.0, 1.0, self.e.page().1 as f32)?; self.e.page_go(n as usize - 1); } Ok(json!(self.e.page().0 + 1)) }
            "message" => { let t = short(a.str("text")?.ok_or("text is missing.")?); self.say(format!("{who}: {t}")); ok }
            _ => { let v = a.range("value", 0.0, 0.0, 1.0)?; if let Some(r) = &mut self.addon.run { r.progress = Some(v); } ok }
        }
    }
    /// Tolak layer baru sebelum memori kartu grafis habis.
    fn room(&self) -> Res<()> { let mut n = 0; walk(&self.e.doc.root, &mut |_| n += 1); let need = (self.e.doc.w * self.e.doc.h * 4) as usize; if n >= 400 || self.e.glx.total.get() + need > 3 << 30 { Err("There are too many layers for this canvas size.".into()) } else { Ok(()) } }
    fn col(&self, t: &str) -> Res<[f32; 3]> { match t { "main" => Ok(self.p.main), "sub" => Ok(self.p.sub), t => { let s = t.trim_start_matches('#'); let long: String = if s.len() == 3 && s.is_ascii() { s.chars().flat_map(|c| [c, c]).collect() } else { s.into() }; parse_hex(&long).ok_or_else(|| format!("\"{t}\" is not a color. Use \"#rrggbb\", \"main\", or \"sub\".")) } } }
    /// Warna dari pilihan `k`; bila kosong, warna utama pengguna.
    fn api_col(&self, a: &A, k: &str) -> Res<[f32; 3]> { self.col(a.str(k)?.unwrap_or("main")) }
    fn at_layer(&mut self, a: &A, f: impl FnOnce(&mut Self) -> Res) -> Res {
        let old = self.e.doc.active; let id = a.id("layer")?; if let Some(i) = id { find(&self.e.doc.root, i).ok_or_else(|| missing(i))?; if self.board.is_some() && i != old { return Err("On the whiteboard, use page to change pages.".into()); } self.e.doc.active = i; }
        let r = f(self); if id.is_some() && find(&self.e.doc.root, old).is_some() { self.e.doc.active = old; } r
    }
    /// Menggambar selalu ke isi layer, walaupun pengguna sedang mengedit mask-nya.
    fn paint(&mut self, a: &A, f: impl FnOnce(&mut Self) -> Res) -> Res {
        self.at_layer(a, |s| { let id = s.e.doc.active; let mask = s.e.active_mut().is_some_and(|l| std::mem::take(&mut l.edit_mask)); let r = match s.e.why_not() { Some(m) => Err(m), None => f(s) }; if mask { if let Some(l) = find_mut(&mut s.e.doc.root, id) { l.edit_mask = true; } } r })
    }
    fn api_props(&mut self, id: u32, a: &A) -> Res<()> {
        let l = find(&self.e.doc.root, id).ok_or_else(|| missing(id))?; let mut p = l.p.clone(); if let Some(n) = a.str("name")? { p.name = short(n); } p.opacity = a.range("opacity", p.opacity, 0.0, 1.0)?;
        if let Some(m) = a.str("mode")? { let m = m.to_lowercase(); if !(BLEND_MODES.iter().any(|b| b.0 == m) || m == "through" && p.group) { return Err(format!("mode: \"{m}\" is not a blend mode.")); } p.mode = m; }
        for (k, v) in [("clip", &mut p.clip), ("visible", &mut p.visible), ("locked", &mut p.locked), ("lock_alpha", &mut p.lock_alpha), ("draft", &mut p.draft), ("reference", &mut p.reference)] { *v = a.on(k, *v)?; } self.e.set(id, "", None, |l| l.p = p); Ok(())
    }
    fn api_fill_line(&mut self, a: &A, p: tiny_skia::Path, closed: bool) -> Res {
        let fill = a.v("fill").map(|_| self.api_col(a, "fill")).transpose()?; let line = a.v("line").map(|_| self.api_col(a, "line")).transpose()?; let lw = a.range("width", 4.0, 0.1, 4000.0)?;
        let (fill, line) = match (fill, line) { (None, None) if closed && a.v("width").is_none() => (Some(self.p.main), None), (None, None) => (None, Some(self.p.main)), x => x }; self.api_shape(a, p, fill, line.map(|c| (c, lw)))
    }
    fn api_shape(&mut self, a: &A, p: tiny_skia::Path, fill: Option<[f32; 3]>, line: Option<([f32; 3], f32)>) -> Res {
        let (w, h) = (self.e.doc.w, self.e.doc.h); let o = a.range("opacity", 1.0, 0.0, 1.0)?; let er = a.on("erase", false)?;
        self.paint(a, |s| { if let Some(c) = fill { if let Some((m, r)) = raster::fill_in(&p, w, h) { s.e.apply_mask_in(&m, r, c, er, o, ""); } } if let Some((c, lw)) = line { if let Some((m, r)) = raster::outline(&p, lw).and_then(|p| raster::fill_in(&p, w, h)) { s.e.apply_mask_in(&m, r, c, er, o, ""); } } Ok(Value::Null) })
    }
    fn api_brush(&self, a: &A) -> Res<Brush> { match a.str("brush")? { None => Ok(self.p.brushes[self.brush_idx(self.group().unwrap_or(Group::Pen))].clone()), Some(n) => self.p.brushes.iter().find(|b| [b.name.as_str(), to_en(&b.name), tl(&b.name)].iter().any(|x| x.eq_ignore_ascii_case(n))).cloned().ok_or_else(|| format!("There is no brush called \"{n}\". Call brushes() for the names.")) } }
    fn api_stroke(&mut self, a: &A) -> Res {
        let mut p = a.points(1)?; let mut b = self.api_brush(a)?; b.size = a.range("size", b.size, 0.7, 1000.0)?; b.opacity = a.range("opacity", b.opacity, 0.0, 1.0)?; b.stab = 0.0; let c = self.api_col(a, "color")?; let smooth = a.on("smooth", true)?; let erase = a.on("erase", b.group == Group::Eraser)?; if erase { b.mix = Mix::None; b.color_jitter = 0.0; }
        // Titik jauh di luar kanvas ditarik mendekat, lalu jumlah cap kuas dibatasi supaya satu goresan tidak menghabiskan memori.
        let (w, h) = (self.e.doc.w as f32, self.e.doc.h as f32); for q in &mut p { q[0] = q[0].clamp(-w, 2.0 * w); q[1] = q[1].clamp(-h, 2.0 * h); } let len: f32 = p.windows(2).map(|q| (q[1][0] - q[0][0]).hypot(q[1][1] - q[0][1])).sum();
        let thin = if b.tip < 0 && b.round < 0.6 { (b.round.max(0.1) * 1.5).min(1.0) } else { 1.0 }; let step = (b.size * if b.p_size { b.min_size.max(0.02) } else { 1.0 } * b.spacing * thin).max(0.35); if len / step * b.count.max(1) as f32 > if b.mix == Mix::None { 1.5e6 } else { 6e4 } { return Err("The stroke is too long for this brush. Split it into shorter strokes.".into()); }
        let t = if a.on("taper", false)? { ((b.taper_in * b.size * 8.0).max(b.size * 2.5), (b.taper_out * b.size * 8.0).max(b.size * 4.0)) } else { (0.0, 0.0) };
        self.paint(a, |s| {
            let tex = s.e.target().ok_or("This layer cannot be painted on.")?; let lock = s.e.active().is_some_and(|l| l.lock_alpha); let sym = Symmetry { mode: SymMode::Off, ..s.sym }; let mix = b.mix != Mix::None; let mut g = StrokeGen::new(&b, c, sym, t, p[0][0], p[0][1], p[0][2]); s.e.begin_stroke(StrokeOpt { tex, erase, lock, opacity: b.opacity, brush: b.clone() });
            for q in &p[1..] { if smooth { g.push(q[0], q[1], q[2], 0.01); } else { g.line_to(q[0], q[1], q[2]); } } match g.finish() { Some(all) if !mix => s.e.add_dabs(&all), _ => { let d = g.take(); s.e.add_dabs(&d); } } s.e.end_stroke(""); Ok(Value::Null)
        })
    }
    fn api_text(&mut self, a: &A) -> Res {
        let id = a.id("layer")?; let old = match id { Some(i) => Some(find(&self.e.doc.root, i).ok_or_else(|| missing(i))?.text.clone().ok_or("That layer is not a text layer.")?), None => None }; if id.is_none() { self.room()?; }
        let base = match old { Some(t) => t, None => TextInfo { text: String::new(), font: "Segoe UI".into(), size: (self.e.doc.h as f32 * 0.035).round().max(16.0), bold: false, italic: false, align: 0, spacing: 1.3, color: self.p.main, x: a.need("x")?, y: a.need("y")? } };
        let mut t = TextInfo { size: a.range("size", base.size, 4.0, 4000.0)?, spacing: a.range("spacing", base.spacing, 0.5, 5.0)?, x: a.or("x", base.x)?, y: a.or("y", base.y)?, bold: a.on("bold", base.bold)?, italic: a.on("italic", base.italic)?, ..base };
        if let Some(s) = a.str("text")? { t.text = s.chars().take(20_000).collect(); } if t.text.trim().is_empty() { return Err("text is missing.".into()); } if let Some(f) = a.str("font")? { t.font = f.into(); } if a.v("color").is_some() { t.color = self.api_col(a, "color")?; } if let Some(s) = a.str("align")? { t.align = match choice("align", s, &["left", "center", "right"])? { "left" => 0, "center" => 1, _ => 2 }; }
        let t0 = std::time::Instant::now(); while self.fonts.get().is_none() && t0.elapsed().as_secs() < 8 { std::thread::sleep(std::time::Duration::from_millis(20)); } let f = self.fonts.clone(); let (db, _) = f.get().ok_or("Fonts are still loading. Try again in a moment.")?;
        let b = raster::text(db, &t, self.e.doc.w, self.e.doc.h).and_then(|m| pixels::mask_box(&m, self.e.doc.w, self.e.doc.h)).ok_or("The text falls outside the canvas.")?; if !self.commit_text(t, id) { return Err("The text could not be drawn.".into()); }
        let r = rect(b); Ok(json!({ "layer": id.unwrap_or(self.e.doc.active), "x": r[0], "y": r[1], "w": r[2], "h": r[3] }))
    }
    fn api_select(&mut self, a: &A) -> Res {
        let (w, h) = (self.e.doc.w, self.e.doc.h); let n = (w * h) as usize; let op = match choice("op", a.str("op")?.unwrap_or("replace"), &["replace", "add", "subtract", "intersect"])? { "replace" => SelOp::Replace, "add" => SelOp::Add, "subtract" => SelOp::Sub, _ => SelOp::And };
        let kind = a.str("shape")?.map(|s| choice("shape", s, &["rect", "ellipse", "polygon", "all", "none", "invert", "layer", "color"])).transpose()?;
        let m = match kind {
            None => None, Some("none") => { self.e.deselect(); return Ok(Value::Null); } Some("invert") => { self.e.invert_sel(); None } Some("all") => Some(vec![255; n]),
            Some("layer") => { let id = a.id("layer")?.unwrap_or(self.e.doc.active); let t = find(&self.e.doc.root, id).ok_or_else(|| missing(id))?.tex.clone().ok_or("This is a folder.")?; Some(self.e.glx.read(&t, t.full()).chunks_exact(4).map(|c| c[3]).collect()) }
            Some("color") => { let o = pixels::Flood { tol: a.range("tolerance", 0.12, 0.0, 1.0)?, gap: 0.0, expand: 0.0, contiguous: false }; Some(self.e.flood(a.need("x")? as f64, a.need("y")? as f64, Source::All, o).ok_or("The point is outside the canvas.")?) }
            Some(k) => { let p = if k == "polygon" { raster::polygon(&a.points(3)?.iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>(), true) } else { let q = a.quad()?; raster::shape(if k == "rect" { raster::Shape::Rect } else { raster::Shape::Ellipse }, [q[0], q[1]], [q[0] + q[2], q[1] + q[3]], 0.0, 4) }; Some(raster::fill(&p.ok_or("The shape is empty.")?, w, h, k != "rect")) }
        };
        if let Some(m) = m { self.e.select(Some(m), op, ""); } let g = a.range("grow", 0.0, -500.0, 500.0)?; if g != 0.0 { self.e.map_sel("", |d, w, h| pixels::grow(d, w, h, g)); } let f = a.range("feather", 0.0, 0.0, 500.0)?; if f > 0.0 { self.e.map_sel("", |d, w, h| pixels::feather(d, w, h, f)); }
        Ok(json!(self.e.doc.sel.as_ref().map(|s| rect(s.bbox))))
    }

    // ================= Khusus program luar =================
    pub fn api_ext(&mut self, name: &str, args: &Value) -> Res {
        let c = EXT.iter().find(|c| c.0 == name).ok_or("Unknown call.")?; let none = Map::new(); let m = args.as_object().unwrap_or(&none); if let Some(k) = m.keys().find(|k| !c.1.split(' ').any(|x| x == *k)) { return Err(format!("{name} has no option \"{k}\".")); } let a = &A(m); let (w, h) = (self.e.doc.w, self.e.doc.h);
        match name {
            "guide" => Ok(json!(guide())),
            "undo" | "redo" => { let e = self.e.edits; self.run(if name == "undo" { Cmd::Undo } else { Cmd::Redo }); if self.e.edits == e { Err(format!("There is nothing to {name}.")) } else { Ok(Value::Null) } }
            "image" => {
                let max = a.range("max", 1024.0, 64.0, 2048.0)?; self.e.update_comp(); let t = self.e.comp().clone(); let part = a.v("x").is_some() || a.v("y").is_some() || a.v("w").is_some() || a.v("h").is_some();
                let r = if part { let q = a.quad()?; crate::gl::clip(crate::gl::rectf(q[0] as f64, q[1] as f64, (q[0] + q[2]) as f64, (q[1] + q[3]) as f64), w, h).ok_or("That area is outside the canvas.")? } else { t.full() }; let (rw, rh) = ((r[2] - r[0]) as f32, (r[3] - r[1]) as f32); let k = (max / rw.max(rh)).min(1.0); let (ow, oh) = (((rw * k).round() as i32).max(1), ((rh * k).round() as i32).max(1));
                let mut px = if part || k >= 1.0 { let mut p = self.e.glx.read(&t, r); pixels::unpremul(&mut p); let i = image::RgbaImage::from_raw(rw as u32, rh as u32, p).unwrap(); if k < 1.0 { image::imageops::resize(&i, ow as u32, oh as u32, image::imageops::FilterType::Triangle).into_raw() } else { i.into_raw() } } else { self.e.thumb(&t, ow, oh, false) };
                if self.e.doc.paper_on { let q = self.e.doc.paper.map(|v| v * 255.0); for c in px.chunks_exact_mut(4) { let f = c[3] as f32 / 255.0; for i in 0..3 { c[i] = (c[i] as f32 * f + q[i] * (1.0 - f)).round() as u8; } c[3] = 255; } }
                let mut out = vec![]; image::RgbaImage::from_raw(ow as u32, oh as u32, px).unwrap().write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).map_err(|e| e.to_string())?; Ok(json!({ "png": base64(&out), "width": ow, "height": oh, "area": rect(r) }))
            }
            "export" => {
                let (kind, ex) = match choice("format", a.str("format")?.unwrap_or("png"), &["png", "jpg", "webp", "psd"])? { "png" => (0, "png"), "jpg" => (1, "jpg"), "webp" => (2, "webp"), _ => (3, "psd") }; let scale = a.range("scale", 100.0, 10.0, 200.0)?;
                let dir = crate::addon::export_dir(); std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?; let base = crate::addon::safe_name(a.str("name")?.unwrap_or(&self.name)); let p = (1..).map(|n| dir.join(if n == 1 { format!("{base}.{ex}") } else { format!("{base} ({n}).{ex}") })).find(|p| !p.exists()).unwrap();
                self.export(kind, 92.0, scale, true, Some(p.clone())); self.finish_jobs(); if p.exists() { Ok(json!({ "path": p.to_string_lossy() })) } else { Err("The picture could not be saved.".into()) }
            }
            _ => {
                if self.board.is_some() { return Err("Leave the whiteboard first (F2).".into()); } if self.e.changed { return Err("The current picture has unsaved changes. Ask the user to save it first.".into()); }
                let size = |k: &str| a.need(k).and_then(|_| a.range(k, 0.0, 1.0, 12000.0)).map(|v| v.round() as i32); let (nw, nh) = (size("width")?, size("height")?); let dpi = a.range("dpi", 300.0, 30.0, 1200.0)? as u32; self.new_doc(nw, nh, dpi); Ok(Value::Null)
            }
        }
    }
    pub fn new_doc(&mut self, w: i32, h: i32, dpi: u32) { self.e.new_doc(w, h, dpi, [1.0; 3], true); self.path = None; self.name = tl("Tanpa judul").into(); self.after_open(); }
}
fn missing(id: u32) -> String { format!("There is no layer with id {id}.") }
fn rect(r: crate::gl::Rect) -> [i32; 4] { [r[0], r[1], r[2] - r[0], r[3] - r[1]] }
pub fn short(s: &str) -> String { s.chars().filter(|c| !c.is_control()).take(120).collect() }
pub fn base64(d: &[u8]) -> String { const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; let mut o = String::with_capacity(d.len().div_ceil(3) * 4); for c in d.chunks(3) { let v = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32; for i in 0..4 { o.push(if i <= c.len() { T[(v >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); } } o }

/// SVG menjadi piksel premultiplied seukuran kanvas. Gambar dari file atau alamat luar sengaja tidak dimuat.
fn svg(code: &str, at: [f32; 2], w: Option<f32>, h: Option<f32>, dw: i32, dh: i32) -> Res<Vec<u8>> {
    use resvg::usvg; if code.len() > 4 << 20 { return Err("The SVG is larger than 4 MB.".into()); } let opt = usvg::Options { resources_dir: None, font_family: "Segoe UI".into(), ..Default::default() };
    let fonts = code.contains("<text").then(usvg::FontdbResolver::system); let mut res = usvg::Resolvers::default(); res.image_href.resolve_string = Box::new(|_, _, _| None); if let Some(f) = &fonts { res.font = f; }
    let t = usvg::Tree::from_str(code, &opt, &res).map_err(|e| format!("The SVG could not be read: {e}"))?; let (sw, sh) = (t.size().width(), t.size().height()); let (kx, ky) = match (w, h) { (Some(w), Some(h)) => (w / sw, h / sh), (Some(w), None) => (w / sw, w / sw), (None, Some(h)) => (h / sh, h / sh), _ => (1.0, 1.0) }; if kx <= 0.0 || ky <= 0.0 { return Err("w and h must be greater than 0.".into()); }
    let mut p = tiny_skia::Pixmap::new(dw as u32, dh as u32).ok_or("The canvas is too large.")?; resvg::render(&t, tiny_skia::Transform::from_row(kx, 0.0, 0.0, ky, at[0], at[1]), &mut p.as_mut()); Ok(p.take())
}
/// Warna utama gambar: k-means pada histogram kasar, diurutkan dari yang paling banyak.
pub fn palette(p: &[u8], n: usize) -> Vec<[f32; 3]> {
    let mut bin: std::collections::BTreeMap<u16, [f32; 4]> = Default::default(); let step = (p.len() / 4 / 60_000).max(1);
    for c in p.chunks_exact(4).step_by(step) { if c[3] < 128 { continue; } let k = (c[0] as u16 >> 4) << 8 | (c[1] as u16 >> 4) << 4 | c[2] as u16 >> 4; let e = bin.entry(k).or_default(); for i in 0..3 { e[i] += (c[i] as f32 / c[3] as f32).min(1.0); } e[3] += 1.0; }
    let v: Vec<([f32; 3], f32)> = bin.values().map(|e| ([e[0] / e[3], e[1] / e[3], e[2] / e[3]], e[3])).collect(); let d2 = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>(); let near = |c: &[[f32; 3]], x| c.iter().map(|&k| d2(k, x)).fold(f32::MAX, f32::min);
    let Some(top) = v.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { return vec![] }; let mut c = vec![top.0]; while c.len() < n { let Some(b) = v.iter().max_by(|a, b| (near(&c, a.0) * a.1.sqrt()).total_cmp(&(near(&c, b.0) * b.1.sqrt()))) else { break }; if near(&c, b.0) < 0.002 { break; } c.push(b.0); }
    let mut size = vec![0.0; c.len()]; for _ in 0..8 { let mut s = vec![[0.0f32; 4]; c.len()]; for (x, m) in &v { let i = (0..c.len()).min_by(|&a, &b| d2(c[a], *x).total_cmp(&d2(c[b], *x))).unwrap(); for k in 0..3 { s[i][k] += x[k] * m; } s[i][3] += m; } for (i, s) in s.iter().enumerate() { if s[3] > 0.0 { c[i] = [s[0] / s[3], s[1] / s[3], s[2] / s[3]]; } size[i] = s[3]; } }
    let mut o: Vec<usize> = (0..c.len()).collect(); o.sort_by(|&a, &b| size[b].total_cmp(&size[a])); o.into_iter().map(|i| c[i]).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn base64_benar() { for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] { assert_eq!(base64(a.as_bytes()), b); } }
    #[test] fn warna_utama() { let mut p = vec![]; for i in 0..1000 { p.extend(if i < 600 { [255, 0, 0, 255] } else if i < 900 { [0, 0, 255, 255] } else { [0, 0, 0, 0] }); } assert_eq!(palette(&p, 6).into_iter().map(css).collect::<Vec<_>>(), ["#FF0000", "#0000FF"]); assert!(palette(&[0; 40], 3).is_empty()); }
    #[test] fn svg_tidak_membuka_file() { let f = std::env::current_dir().unwrap().join("assets/readme/draw-en.webp"); let f = f.to_string_lossy().replace('\\', "/"); let png = std::env::temp_dir().join("canvasstudio-uji.png"); image::RgbaImage::from_pixel(8, 8, image::Rgba([255, 0, 0, 255])).save(&png).unwrap(); let png = png.to_string_lossy().replace('\\', "/");
        for u in [f.clone(), png.clone(), format!("file:///{png}")] { let p = svg(&format!("<svg xmlns='http://www.w3.org/2000/svg' width='20' height='20'><image href='{u}' width='20' height='20'/></svg>"), [0.0; 2], None, None, 20, 20).unwrap(); assert!(p.iter().all(|&v| v == 0), "{u}"); }
        let p = svg("<svg xmlns='http://www.w3.org/2000/svg' width='10' height='10'><rect width='10' height='10' fill='red'/></svg>", [5.0, 0.0], Some(20.0), None, 30, 30).unwrap(); assert_eq!((&p[4 * 4..4 * 4 + 4], &p[20 * 4..20 * 4 + 4]), (&[0, 0, 0, 0][..], &[255, 0, 0, 255][..])); }
    #[test] fn panduan_menyebut_semua() { let docs = [include_str!("../docs/addons.md"), include_str!("../docs/addons.id.md")]; for (n, k, _) in CMDS { assert!(guide().contains(&format!("- {n}("))); for d in docs { assert!(d.contains(&format!("`{n}`")), "{n} belum ada di panduan"); for k in k.split_whitespace() { assert!(d.contains(k), "{n}.{k} belum ada di panduan"); } } } }
}
