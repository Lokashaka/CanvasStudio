//! Simbol CanvasStudio dari file Figma (viewBox 152), digambar langsung sebagai vektor.
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, Pixmap, Transform};
pub const BRAND: [u8; 3] = [0x45, 0x38, 0xF5];
/// Bingkai dan ubin sebagai poligon (koordinat 152), dipakai juga oleh UI.
pub const FRAME: [[f32; 2]; 12] = [[37.56, 36.64], [89.4, 36.64], [89.4, 55.84], [54.84, 55.84], [54.84, 96.16], [95.16, 96.16], [95.16, 81.76], [114.36, 81.76], [114.36, 112.48], [111.48, 115.36], [37.56, 115.36], [34.68, 112.48]];
pub const TILE: [[f32; 2]; 4] = [[104.76, 39.52], [117.24, 52.0], [104.76, 64.48], [92.28, 52.0]];
fn symbol() -> Path {
    let mut b = PathBuilder::new(); b.move_to(37.56, 36.64); b.line_to(89.4, 36.64); b.line_to(89.4, 55.84); b.line_to(54.84, 55.84); b.line_to(54.84, 96.16); b.line_to(95.16, 96.16); b.line_to(95.16, 81.76); b.line_to(114.36, 81.76); b.line_to(114.36, 112.48);
    b.cubic_to(114.36, 114.4, 113.4, 115.36, 111.48, 115.36); b.line_to(37.56, 115.36); b.cubic_to(35.64, 115.36, 34.68, 114.4, 34.68, 112.48); b.line_to(34.68, 39.52); b.cubic_to(34.68, 37.6, 35.64, 36.64, 37.56, 36.64); b.close();
    b.move_to(TILE[0][0], TILE[0][1]); for p in &TILE[1..] { b.line_to(p[0], p[1]); } b.close(); b.finish().unwrap()
}
/// Ikon aplikasi RGBA lurus, sisi `n` piksel.
pub fn icon(n: u32) -> Vec<u8> {
    let mut m = Pixmap::new(n, n).unwrap(); let t = Transform::from_scale(n as f32 / 152.0, n as f32 / 152.0); let mut p = Paint { anti_alias: true, ..Default::default() }; p.set_color(Color::from_rgba8(BRAND[0], BRAND[1], BRAND[2], 255));
    let (r, k) = (38.0, 38.0 * 0.5523); let mut b = PathBuilder::new(); b.move_to(r, 0.); b.line_to(152. - r, 0.); b.cubic_to(152. - r + k, 0., 152., r - k, 152., r); b.line_to(152., 152. - r); b.cubic_to(152., 152. - r + k, 152. - r + k, 152., 152. - r, 152.); b.line_to(r, 152.); b.cubic_to(r - k, 152., 0., 152. - r + k, 0., 152. - r); b.line_to(0., r); b.cubic_to(0., r - k, r - k, 0., r, 0.); b.close();
    m.fill_path(&b.finish().unwrap(), &p, FillRule::Winding, t, None); p.set_color(Color::WHITE); m.fill_path(&symbol(), &p, FillRule::Winding, t, None);
    m.pixels().iter().flat_map(|c| { let c = c.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect()
}
