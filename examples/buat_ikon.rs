//! `cargo run --example buat_ikon` menulis ulang assets/icon.ico dan assets/icon.png dari vektor logo.
#[path = "../src/logo.rs"] #[allow(dead_code)] mod logo;
use image::ImageEncoder;
fn png(n: u32) -> Vec<u8> { let mut o = vec![]; image::codecs::png::PngEncoder::new(&mut o).write_image(&logo::icon(n), n, n, image::ExtendedColorType::Rgba8).unwrap(); o }
fn main() {
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 256]; let imgs: Vec<_> = sizes.iter().map(|&n| png(n)).collect(); let mut o = vec![0, 0, 1, 0, sizes.len() as u8, 0]; let mut off = 6 + 16 * sizes.len();
    for (n, d) in sizes.iter().zip(&imgs) { let b = (*n % 256) as u8; o.extend([b, b, 0, 0, 1, 0, 32, 0]); o.extend((d.len() as u32).to_le_bytes()); o.extend((off as u32).to_le_bytes()); off += d.len(); } for d in imgs { o.extend(d); }
    std::fs::write("assets/icon.ico", o).unwrap(); std::fs::write("assets/icon.png", png(512)).unwrap();
}
