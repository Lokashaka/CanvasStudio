//! Bentuk, gradasi, dan teks menjadi piksel di CPU.
use crate::engine::TextInfo;
use tiny_skia::{FillRule, Mask, Path, PathBuilder, Rect, Stroke, Transform};

#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)] pub enum Shape { Line, Rect, Ellipse, Polygon, Arrow }
impl Shape { /// Bentuk terbuka: hanya punya garis, tidak bisa diisi.
    pub fn open(self) -> bool { matches!(self, Shape::Line | Shape::Arrow) } }
/// Dua sirip kepala panah yang ujungnya di `b`, untuk garis setebal `w`.
pub fn fins(a: [f32; 2], b: [f32; 2], w: f32) -> [[f32; 2]; 2] { let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l = dx.hypot(dy).max(1e-3); let k = (w * 4.0).max(16.0).min(l * 0.6); let t = dy.atan2(dx); [2.62f32, -2.62].map(|d| [b[0] + (t + d).cos() * k, b[1] + (t + d).sin() * k]) }
pub fn polygon(p: &[[f32; 2]], close: bool) -> Option<Path> { let mut b = PathBuilder::new(); b.move_to(p.first()?[0], p[0][1]); for q in &p[1..] { b.line_to(q[0], q[1]); } if close { b.close(); } b.finish() }
pub fn shape(s: Shape, a: [f32; 2], b: [f32; 2], round: f32, sides: u32) -> Option<Path> {
    let (x0, y0, x1, y1) = (a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1]));
    match s {
        Shape::Line => polygon(&[a, b], false),
        Shape::Arrow => { let [l, r] = fins(a, b, round); let mut p = PathBuilder::new(); p.move_to(a[0], a[1]); p.line_to(b[0], b[1]); p.move_to(l[0], l[1]); p.line_to(b[0], b[1]); p.line_to(r[0], r[1]); p.finish() } // `round` = tebal garis
        Shape::Ellipse => PathBuilder::from_oval(Rect::from_ltrb(x0, y0, x1, y1)?),
        Shape::Rect => { let r = round.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0); let rc = Rect::from_ltrb(x0, y0, x1, y1)?; if r < 0.5 { return Some(PathBuilder::from_rect(rc)); }
            let k = r * 0.5523; let mut p = PathBuilder::new(); p.move_to(x0 + r, y0); p.line_to(x1 - r, y0); p.cubic_to(x1 - r + k, y0, x1, y0 + r - k, x1, y0 + r); p.line_to(x1, y1 - r); p.cubic_to(x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1); p.line_to(x0 + r, y1); p.cubic_to(x0 + r - k, y1, x0, y1 - r + k, x0, y1 - r); p.line_to(x0, y0 + r); p.cubic_to(x0, y0 + r - k, x0 + r - k, y0, x0 + r, y0); p.close(); p.finish() }
        Shape::Polygon => { let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0); let n = sides.max(3); let v: Vec<_> = (0..n).map(|i| { let t = i as f32 / n as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2; [cx + t.cos() * rx, cy + t.sin() * ry] }).collect(); polygon(&v, true) }
    }
}
pub fn fill(p: &Path, w: i32, h: i32, aa: bool) -> Vec<u8> { let mut m = Mask::new(w as u32, h as u32).unwrap(); m.fill_path(p, FillRule::Winding, aa, Transform::identity()); m.take() }
/// Seperti `fill`, tetapi hasilnya hanya seluas kotak bentuknya di dalam dokumen.
pub fn fill_in(p: &Path, w: i32, h: i32) -> Option<(Vec<u8>, crate::gl::Rect)> { let b = p.bounds(); let q = crate::gl::clip(crate::gl::rectf(b.left() as f64 - 1.0, b.top() as f64 - 1.0, b.right() as f64 + 1.0, b.bottom() as f64 + 1.0), w, h)?; let mut m = Mask::new((q[2] - q[0]) as u32, (q[3] - q[1]) as u32)?; m.fill_path(p, FillRule::Winding, true, Transform::from_translate(-q[0] as f32, -q[1] as f32)); Some((m.take(), q)) }
pub fn outline(p: &Path, width: f32) -> Option<Path> { p.stroke(&Stroke { width, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() }, 1.0) }
pub fn stroke(p: &Path, width: f32, w: i32, h: i32) -> Vec<u8> { let s = Stroke { width, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Miter, ..Default::default() }; p.stroke(&s, 1.0).map_or_else(|| vec![0; (w * h) as usize], |p| fill(&p, w, h, true)) }

/// Gradasi dari c0 ke c1 (rgba lurus), hasil premultiplied dengan dither supaya tidak bergaris.
pub fn gradient(w: i32, h: i32, a: [f32; 2], b: [f32; 2], c0: [f32; 4], c1: [f32; 4], radial: bool) -> Vec<u8> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let l2 = (dx * dx + dy * dy).max(1e-3); let len = l2.sqrt(); let mut o = Vec::with_capacity((w * h * 4) as usize); let pm = |c: [f32; 4]| [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]]; let (p, q) = (pm(c0), pm(c1));
    for y in 0..h { for x in 0..w { let (ex, ey) = (x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]); let t = if radial { ex.hypot(ey) / len } else { (ex * dx + ey * dy) / l2 }.clamp(0.0, 1.0);
        let d = ((52.982_918 * (0.06711056 * x as f32 + 0.00583715 * y as f32).fract()).fract() - 0.5) / 255.0; let al = ((p[3] + (q[3] - p[3]) * t + if c0[3] == c1[3] { 0.0 } else { d }).clamp(0.0, 1.0) * 255.0).round() as u8; for k in 0..3 { o.push((((p[k] + (q[k] - p[k]) * t + d).clamp(0.0, 1.0) * 255.0).round() as u8).min(al)); } o.push(al); } }
    o
}

struct Out<'a> { b: &'a mut PathBuilder, x: f32, y: f32, s: f32 }
impl ttf_parser::OutlineBuilder for Out<'_> {
    fn move_to(&mut self, x: f32, y: f32) { self.b.move_to(self.x + x * self.s, self.y - y * self.s) } fn line_to(&mut self, x: f32, y: f32) { self.b.line_to(self.x + x * self.s, self.y - y * self.s) }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) { self.b.quad_to(self.x + a * self.s, self.y - b * self.s, self.x + x * self.s, self.y - y * self.s) }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) { self.b.cubic_to(self.x + a * self.s, self.y - b * self.s, self.x + c * self.s, self.y - d * self.s, self.x + x * self.s, self.y - y * self.s) }
    fn close(&mut self) { self.b.close() }
}
pub fn families(db: &fontdb::Database) -> Vec<String> { let mut v: Vec<String> = db.faces().filter_map(|f| f.families.first().map(|x| x.0.clone())).filter(|n| !n.starts_with('@')).collect(); v.sort_by_key(|s| s.to_lowercase()); v.dedup(); v }
/// Hasil: mask seukuran dokumen, dimulai di (t.x, t.y) sebagai pojok kiri-atas baris pertama.
pub fn text(db: &fontdb::Database, t: &TextInfo, w: i32, h: i32) -> Option<Vec<u8>> {
    let q = fontdb::Query { families: &[fontdb::Family::Name(&t.font), fontdb::Family::Name("Segoe UI"), fontdb::Family::Name("Arial")], weight: if t.bold { fontdb::Weight::BOLD } else { fontdb::Weight::NORMAL }, stretch: fontdb::Stretch::Normal, style: if t.italic { fontdb::Style::Italic } else { fontdb::Style::Normal } };
    let id = db.query(&q)?;
    db.with_face_data(id, |data, idx| {
        let f = ttf_parser::Face::parse(data, idx).ok()?; let s = t.size / f.units_per_em() as f32; let lh = t.size * t.spacing; let gid = |c| f.glyph_index(c).unwrap_or(ttf_parser::GlyphId(0)); let adv = |g| f.glyph_hor_advance(g).unwrap_or(0) as f32 * s;
        let lines: Vec<Vec<_>> = t.text.lines().map(|l| l.chars().map(gid).collect()).collect(); let widths: Vec<f32> = lines.iter().map(|l| l.iter().map(|&g| adv(g)).sum()).collect(); let max = widths.iter().cloned().fold(0.0, f32::max); let mut b = PathBuilder::new();
        for (i, l) in lines.iter().enumerate() { let mut x = t.x + match t.align { 1 => (max - widths[i]) / 2.0, 2 => max - widths[i], _ => 0.0 }; let y = t.y + f.ascender() as f32 * s + i as f32 * lh; for &g in l { f.outline_glyph(g, &mut Out { b: &mut b, x, y, s }); x += adv(g); } }
        Some(fill(&b.finish()?, w, h, true))
    })?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bentuk_terisi() { let p = shape(Shape::Rect, [2.0, 2.0], [8.0, 6.0], 0.0, 0).unwrap(); let m = fill(&p, 10, 10, true); assert_eq!(m.iter().filter(|&&v| v == 255).count(), 24); }
    #[test] fn gradasi_premultiplied() { let g = gradient(64, 4, [0.0, 0.0], [64.0, 0.0], [1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 0.0], false); assert!(g.chunks(4).all(|c| c[0] <= c[3])); assert!(g[3] > 245 && g[63 * 4 + 3] < 10); }
    #[test] fn teks_tergambar() { let mut db = fontdb::Database::new(); db.load_system_fonts(); let t = TextInfo { text: "Halo\nDunia".into(), font: "Arial".into(), size: 40.0, bold: false, italic: false, align: 1, spacing: 1.2, color: [0.0; 3], x: 10.0, y: 10.0 }; let m = text(&db, &t, 200, 120).unwrap(); let b = crate::pixels::mask_box(&m, 200, 120).unwrap(); assert!(b[0] >= 9 && b[1] >= 10 && b[3] > 70, "{b:?}"); }
}
