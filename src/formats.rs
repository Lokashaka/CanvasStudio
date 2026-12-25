//! Pembaca format file luar: raster, vektor (dirender ke piksel), dan dokumen berhalaman.
//! Jenis file dikenali dari isinya; ekstensi hanya dipakai untuk TGA yang tidak punya penanda.
use crate::engine::Props;
use crate::io::{self, Blob, Data, RawDoc, RawLayer};
use crate::lang::{tf, tl};
use crate::pixels;
use image::{DynamicImage, ImageDecoder, ImageFormat};
use std::io::Cursor;
use std::path::Path;

type Res<X> = Result<X, String>;
fn es<E: std::fmt::Display>(e: E) -> String { e.to_string() }

/// (nama grup, ekstensi) untuk dialog file.
pub const GROUPS: [(&str, &[&str]); 5] = [
    ("CanvasStudio", &["cstudio"]),
    ("Photoshop", &["psd"]),
    ("Gambar", &["png", "jpg", "jpeg", "jfif", "webp", "gif", "tif", "tiff", "bmp", "tga", "ico", "jxl", "qoi", "ppm", "pgm", "pbm", "pam"]),
    ("Gambar HDR", &["exr", "hdr"]),
    ("Vektor dan PDF", &["svg", "svgz", "pdf", "ai", "wmf", "emf"]),
];
pub fn all_exts() -> Vec<&'static str> { GROUPS.iter().flat_map(|g| g.1).copied().collect() }

/// Batas total piksel semua halaman supaya memori GPU tidak habis (sekitar 600 MB).
const PAGE_BUDGET: u64 = 150_000_000;
const VECTOR_MIN: f64 = 2000.0;
const VECTOR_MAX: f64 = 8192.0;

/// Satu gambar atau halaman, piksel premultiplied.
struct Page { name: String, px: Vec<u8>, w: i32, h: i32 }
pub struct Loaded { pub doc: RawDoc, pub note: Option<String> }

/// `fit`: ukuran kanvas tujuan saat mengimpor, supaya vektor dirender setajam mungkin.
pub fn decode(d: &[u8], path: &Path, fit: Option<(i32, i32)>) -> Res<Loaded> {
    // Pustaka pembaca bisa panik pada file rusak. Jangan sampai gambar yang sedang dikerjakan ikut hilang.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sniff(d, path, fit))).unwrap_or_else(|_| Err(tl("File rusak atau tidak lengkap.").into()))
}

fn sniff(d: &[u8], path: &Path, fit: Option<(i32, i32)>) -> Res<Loaded> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| tl("Gambar").into());
    let plain = |doc| Ok(Loaded { doc, note: None });
    let head = &d[..d.len().min(1024)];
    let has = |s: &[u8]| head.windows(s.len()).any(|w| w == s);
    let no = |what: &str, how: &str| Err(tf("{0} belum didukung. Ekspor dulu sebagai {1}.", &[&what, &how]));
    if d.starts_with(b"CSTU1\n") { return plain(io::decode(d)?); }
    if d.starts_with(b"8BPS") { let doc = io::read_psd(d)?; let flat = io::psd_is_flat(d); return Ok(Loaded { doc, note: flat.then(|| tl("PSD ini bukan RGB 8-bit, jadi dibuka sebagai satu layer gabungan.").into()) }); }
    if has(b"%PDF-") { return pdf(d, &name, fit); }
    if d.starts_with(b"%!PS") || d.starts_with(&[0xc5, 0xd0, 0xd3, 0xc6]) { return no("EPS", tl("PDF atau SVG")); }
    if d.starts_with(b"AC10") || ext == "dwg" || ext == "dxf" { return no(tl("File CAD (DWG/DXF)"), tl("PDF atau SVG")); }
    if ext == "epub" { return no("EPUB", "PDF"); }
    if d.starts_with(&[0xff, 0x0a]) || d.starts_with(&[0, 0, 0, 0x0c, b'J', b'X', b'L', b' ']) { return single(jxl(d, &name)?, 300); }
    let emf = d.starts_with(&[1, 0, 0, 0]) && d.get(40..44) == Some(b" EMF");
    if emf || d.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) || (ext == "wmf" && d.len() > 18) { return single(metafile(d, emf, &name, fit)?, 300); }
    if has(b"<svg") || ext == "svg" || (ext == "svgz" && d.starts_with(&[0x1f, 0x8b])) || (has(b"<?xml") && d.windows(4).take(65536).any(|w| w == b"<svg")) { return single(svg(d, path, &name, fit)?, 300); }
    if d.starts_with(b"GIF8") { return gif(d, &name); }
    single(raster(d, &ext, &name)?, 300)
}

fn layer(id: u32, p: Page, dw: i32, dh: i32, visible: bool) -> RawLayer {
    let r = [(dw - p.w) / 2, (dh - p.h) / 2, (dw - p.w) / 2 + p.w, (dh - p.h) / 2 + p.h];
    RawLayer { p: Props { id, name: p.name, visible, ..Default::default() }, tex: Some(io::crop(p.px, r, dw, dh).unwrap_or(Blob { rect: [0; 4], data: Data::Raw(vec![]) })), ..Default::default() }
}
fn single(p: Page, dpi: u32) -> Res<Loaded> {
    let (w, h) = (p.w, p.h);
    Ok(Loaded { doc: RawDoc { w, h, dpi, paper: [1.0; 3], paper_on: false, active: 1, layers: vec![layer(1, p, w, h, true)] }, note: None })
}
/// Tiap halaman jadi satu layer. Yang tampil hanya halaman pertama, di urutan paling atas.
fn pages(v: Vec<Page>, total: usize, what: &str, paper_on: bool) -> Res<Loaded> {
    let n = v.len(); let first = v.first().ok_or(tl("File ini tidak berisi gambar."))?; let (w, h) = (first.w, first.h);
    let layers = v.into_iter().enumerate().rev().map(|(i, p)| layer(i as u32 + 1, p, w, h, i == 0)).collect();
    let note = if n < total { Some(tf("{0} dari {1} {2} dimuat, sisanya melebihi batas memori. Yang tampil {2} pertama.", &[&n, &total, &what])) } else if n > 1 { Some(tf("{0} {1} jadi {0} layer. Yang tampil {1} pertama.", &[&n, &what])) } else { None };
    Ok(Loaded { doc: RawDoc { w, h, dpi: 300, paper: [1.0; 3], paper_on, active: 1, layers }, note })
}
fn check(w: u32, h: u32) -> Res<()> { if w == 0 || h == 0 { Err(tl("Gambar kosong.").into()) } else if w.max(h) > io::MAX_SIDE as u32 { Err(tf("Gambar terlalu besar ({0} × {1} px).", &[&w, &h])) } else { Ok(()) } }

// ================= Raster =================
fn raster(d: &[u8], ext: &str, name: &str) -> Res<Page> {
    let fmt = image::guess_format(d).ok().or(if ext == "tga" { Some(ImageFormat::Tga) } else { None }).ok_or(tl("Format file ini tidak dikenali."))?;
    let mut dec = image::ImageReader::with_format(Cursor::new(d), fmt).into_decoder().map_err(es)?; let (w, h) = dec.dimensions(); check(w, h)?;
    let icc = dec.icc_profile().ok().flatten(); let turn = dec.orientation().ok(); let mut i = DynamicImage::from_decoder(dec).map_err(es)?; if let Some(t) = turn { i.apply_orientation(t); }
    let (w, h) = (i.width() as i32, i.height() as i32);
    // EXR menurut standarnya premultiplied; TIFF menandainya lewat tag ExtraSamples.
    let premul = fmt == ImageFormat::OpenExr || fmt == ImageFormat::Tiff && tiff_premultiplied(d);
    let px = if matches!(i, DynamicImage::ImageRgb32F(_) | DynamicImage::ImageRgba32F(_)) { linear(&i.into_rgba32f().into_raw(), premul) } else {
        let mut p = i.into_rgba8().into_raw(); if premul { pixels::unpremul(&mut p); } if let Some(c) = icc { to_srgb(&mut p, &c); } pixels::premul(&mut p); p };
    Ok(Page { name: name.into(), px, w, h })
}
/// Cahaya linear ke sRGB 8-bit premultiplied. Nilai di atas 1 dipotong.
fn linear(v: &[f32], premul: bool) -> Vec<u8> {
    let enc = |c: f32| { let c = c.clamp(0.0, 1.0); if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 } };
    v.chunks_exact(4).flat_map(|p| { let a = p[3].clamp(0.0, 1.0); let k = if premul && a > 0.0 { 1.0 / a } else { 1.0 }; let f = |c: f32| (enc(c * k) * a * 255.0).round() as u8; [f(p[0]), f(p[1]), f(p[2]), (a * 255.0).round() as u8] }).collect()
}
/// Ubah RGBA lurus dari profil warna file ke sRGB. Profil yang aneh diabaikan.
fn to_srgb(p: &mut Vec<u8>, icc: &[u8]) {
    let Ok(src) = moxcms::ColorProfile::new_from_slice(icc) else { return }; if src.color_space != moxcms::DataColorSpace::Rgb { return; }
    let Ok(t) = src.create_transform_8bit(moxcms::Layout::Rgba, &moxcms::ColorProfile::new_srgb(), moxcms::Layout::Rgba, Default::default()) else { return };
    let mut o = vec![0; p.len()]; if t.transform(p, &mut o).is_ok() { *p = o; }
}
fn tiff_premultiplied(d: &[u8]) -> bool {
    let le = d.starts_with(b"II"); let u16_ = |i: usize| d.get(i..i + 2).map(|b| if le { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) }); let u32_ = |i: usize| d.get(i..i + 4).map(|b| { let b = [b[0], b[1], b[2], b[3]]; if le { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) } });
    let f = || { let at = u32_(4)? as usize; (0..u16_(at)? as usize).map(|i| at + 2 + i * 12).find(|&e| u16_(e) == Some(338)).and_then(|e| u16_(e + 8)) }; f() == Some(1)
}
fn gif(d: &[u8], name: &str) -> Res<Loaded> {
    use image::AnimationDecoder; let dec = image::codecs::gif::GifDecoder::new(Cursor::new(d)).map_err(es)?; let (w, h) = dec.dimensions(); check(w, h)?; let max = (PAGE_BUDGET / (w as u64 * h as u64)).clamp(1, 200) as usize;
    let mut v = vec![]; let mut total = 0; for f in dec.into_frames() { let f = match f { Ok(f) => f, Err(e) if v.is_empty() => return Err(es(e)), Err(_) => break }; total += 1; if v.len() < max { let mut px = f.into_buffer().into_raw(); pixels::premul(&mut px); v.push(Page { name: format!("Frame {total}"), px, w: w as i32, h: h as i32 }); } }
    if total == 1 { v[0].name = name.into(); } pages(v, total, "frame", false)
}
fn jxl(d: &[u8], name: &str) -> Res<Page> {
    use jxl_oxide::*; let mut i = JxlImage::builder().read(Cursor::new(d)).map_err(es)?; check(i.width(), i.height())?; i.set_cms(Moxcms); i.request_color_encoding(EnumColourEncoding::srgb(RenderingIntent::Relative));
    let premul = i.image_header().metadata.ec_info.iter().any(|e| e.is_alpha() && matches!(e.ty, ExtraChannelType::Alpha { alpha_associated: true })); let r = i.render_frame(0).map_err(es)?; let mut s = r.stream(); let (w, h, c) = (s.width() as usize, s.height() as usize, s.channels() as usize);
    let mut b = vec![0u8; w * h * c]; s.write_to_buffer(&mut b); let mut px = Vec::with_capacity(w * h * 4); for p in b.chunks_exact(c) { px.extend(match c { 1 => [p[0], p[0], p[0], 255], 2 => [p[0], p[0], p[0], p[1]], 3 => [p[0], p[1], p[2], 255], _ => [p[0], p[1], p[2], p[c - 1]] }); }
    if !premul { pixels::premul(&mut px); } Ok(Page { name: name.into(), px, w: w as i32, h: h as i32 })
}

// ================= Vektor =================
/// Skala render: pas dengan kanvas tujuan, atau cukup besar untuk digambari saat dibuka sendiri.
fn scale(w: f64, h: f64, fit: Option<(i32, i32)>) -> Res<f64> {
    if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) { return Err(tl("Ukuran gambar tidak valid.").into()); }
    Ok(match fit { Some((fw, fh)) => (fw as f64 / w).min(fh as f64 / h), None => w.max(h).clamp(VECTOR_MIN, VECTOR_MAX) / w.max(h) })
}
fn dim(v: f64) -> i32 { (v.round() as i32).max(1) }

fn svg(d: &[u8], path: &Path, name: &str, fit: Option<(i32, i32)>) -> Res<Page> {
    use resvg::{tiny_skia, usvg}; let opt = usvg::Options { resources_dir: path.parent().map(|p| p.to_path_buf()), font_family: "Segoe UI".into(), ..Default::default() };
    // Memuat daftar font sistem agak lama, jadi hanya bila ada teksnya. SVGZ selalu dianggap ada.
    let text = d.starts_with(&[0x1f, 0x8b]) || d.windows(5).any(|w| w == b"<text" || w == b":text"); let fonts = text.then(usvg::FontdbResolver::system); let mut res = usvg::Resolvers::default(); if let Some(f) = &fonts { res.font = f; }
    let tree = usvg::Tree::from_data(d, &opt, &res).map_err(|e| tf("SVG tidak terbaca: {0}", &[&e]))?; let (sw, sh) = (tree.size().width() as f64, tree.size().height() as f64); let k = scale(sw, sh, fit)?; let (w, h) = (dim(sw * k), dim(sh * k));
    let mut p = tiny_skia::Pixmap::new(w as u32, h as u32).ok_or(tl("SVG terlalu besar."))?; resvg::render(&tree, tiny_skia::Transform::from_scale((w as f64 / sw) as f32, (h as f64 / sh) as f32), &mut p.as_mut()); Ok(Page { name: name.into(), px: p.take(), w, h })
}
fn pdf(d: &[u8], name: &str, fit: Option<(i32, i32)>) -> Res<Loaded> {
    use hayro::{hayro_interpret::InterpreterSettings, hayro_syntax::{LoadPdfError, Pdf}, PixmapSettings, RenderCache, RenderSettings};
    let f = Pdf::new(d.to_vec()).map_err(|e| match e { LoadPdfError::Decryption(_) => tl("PDF ini dikunci kata sandi."), _ => tl("PDF rusak atau tidak terbaca.") })?;
    let (cache, set) = (RenderCache::new(), InterpreterSettings::default()); let total = f.pages().len(); let mut v: Vec<Page> = vec![]; let mut used = 0; let mut first = None;
    for (i, p) in f.pages().iter().enumerate() {
        let (pw, ph) = p.render_dimensions(); let (pw, ph) = (pw as f64, ph as f64); let k = match fit.or(first) { Some(s) => scale(pw, ph, Some(s))?, None => { let k = 300.0 / 72.0; k * scale(pw * k, ph * k, None)? } };
        let (w, h) = (dim(pw * k), dim(ph * k)); used += w as u64 * h as u64; if i > 0 && used > PAGE_BUDGET { break; } first.get_or_insert((w, h));
        // Pustakanya memotong pecahan piksel ke bawah, jadi beri sedikit kelebihan.
        let m = hayro::render(p, &cache, &set, &RenderSettings { hinting: false, ..Default::default() }, &PixmapSettings { x_scale: (w as f64 + 0.01) as f32 / pw as f32, y_scale: (h as f64 + 0.01) as f32 / ph as f32, ..Default::default() });
        v.push(Page { name: if total == 1 { name.into() } else { tf("Halaman {0}", &[&(i + 1)]) }, px: m.data_as_u8_slice().to_vec(), w: m.width() as i32, h: m.height() as i32 });
    }
    pages(v, total, tl("halaman"), true)
}
/// WMF/EMF digambar oleh Windows di atas putih lalu hitam; selisihnya memberi transparansi.
fn metafile(d: &[u8], emf: bool, name: &str, fit: Option<(i32, i32)>) -> Res<Page> {
    use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*, System::DataExchange::*}; let bad = || tl("File WMF/EMF rusak.").to_string();
    struct Dc(HDC, HENHMETAFILE); impl Drop for Dc { fn drop(&mut self) { unsafe { if !self.1.is_null() { DeleteEnhMetaFile(self.1); } DeleteDC(self.0); } } }
    unsafe {
        let mut g = Dc(CreateCompatibleDC(std::ptr::null_mut()), std::ptr::null_mut()); if g.0.is_null() { return Err(bad()); }
        if emf { g.1 = SetEnhMetaFileBits(d.len() as u32, d.as_ptr()); } else if d.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) {
            let v = |i: usize| d.get(i..i + 2).map(|b| i16::from_le_bytes([b[0], b[1]]) as i32).ok_or_else(bad); let inch = (v(14)? as u16 as i32).max(1); let (w, h) = ((v(10)? - v(6)?).abs(), (v(12)? - v(8)?).abs()); let b = d.get(22..).ok_or_else(bad)?;
            g.1 = SetWinMetaFileBits(b.len() as u32, b.as_ptr(), g.0, &METAFILEPICT { mm: MM_ANISOTROPIC, xExt: w * 2540 / inch, yExt: h * 2540 / inch, hMF: std::ptr::null_mut() });
        } else { g.1 = SetWinMetaFileBits(d.len() as u32, d.as_ptr(), g.0, std::ptr::null()); }
        let mut hd: ENHMETAHEADER = std::mem::zeroed(); if g.1.is_null() || GetEnhMetaFileHeader(g.1, std::mem::size_of::<ENHMETAHEADER>() as u32, &mut hd) == 0 { return Err(bad()); }
        let k = 300.0 / 2540.0; let (nw, nh) = ((hd.rclFrame.right - hd.rclFrame.left) as f64 * k, (hd.rclFrame.bottom - hd.rclFrame.top) as f64 * k); let k = scale(nw, nh, fit)?; let (w, h) = (dim(nw * k), dim(nh * k));
        let ss = match w.max(h) { 0..=1500 => 4, 1501..=4200 => 2, _ => 1 }; let (bw, bh) = (w * ss, h * ss); // GDI tidak menghaluskan tepi, jadi gambar lebih besar lalu kecilkan
        let draw = |bg: u8| -> Res<Vec<u8>> {
            let mut bi: BITMAPINFO = std::mem::zeroed(); bi.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: bw, biHeight: -bh, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..std::mem::zeroed() };
            let mut bits = std::ptr::null_mut(); let bm = CreateDIBSection(g.0, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0); if bm.is_null() || bits.is_null() { return Err(tl("Memori tidak cukup untuk WMF/EMF ini.").into()); }
            let old = SelectObject(g.0, bm); let n = bw as usize * bh as usize * 4; std::ptr::write_bytes(bits as *mut u8, bg, n); PlayEnhMetaFile(g.0, g.1, &RECT { left: 0, top: 0, right: bw, bottom: bh }); GdiFlush(); let o = std::slice::from_raw_parts(bits as *const u8, n).to_vec(); SelectObject(g.0, old); DeleteObject(bm); Ok(o) };
        let (white, mut px) = (draw(255)?, draw(0)?); for (b, wh) in px.chunks_exact_mut(4).zip(white.chunks_exact(4)) { let a = 255 - (0..3).map(|i| wh[i].saturating_sub(b[i])).max().unwrap(); *<&mut [u8; 4]>::try_from(b).unwrap() = [b[2].min(a), b[1].min(a), b[0].min(a), a]; }
        if ss > 1 { px = image::imageops::thumbnail(&image::RgbaImage::from_raw(bw as u32, bh as u32, px).unwrap(), w as u32, h as u32).into_raw(); }
        if px.iter().all(|v| *v == 0) { return Err(tl("File WMF/EMF ini kosong atau memakai fitur yang tidak bisa digambar Windows.").into()); } Ok(Page { name: name.into(), px, w, h })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn load(n: &str, fit: Option<(i32, i32)>) -> Res<Loaded> { let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contoh").join(n); decode(&std::fs::read(&p).unwrap(), &p, fit) }
    fn at(l: &RawLayer, d: &RawDoc, fx: f64, fy: f64) -> [u8; 4] { let (x, y) = ((d.w as f64 * fx) as i32, (d.h as f64 * fy) as i32); let b = l.tex.as_ref().unwrap(); let r = b.rect; if x < r[0] || y < r[1] || x >= r[2] || y >= r[3] { return [0; 4]; } let Data::Raw(p) = &b.data else { panic!() }; let i = (((y - r[1]) * (r[2] - r[0]) + x - r[0]) * 4) as usize; p[i..i + 4].try_into().unwrap() }
    fn near(a: [u8; 4], b: [u8; 4], tol: u8) -> bool { a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= tol) }
    const RED: [u8; 4] = [200, 30, 40, 255]; const BLUE: [u8; 4] = [20, 60, 220, 255]; const HALF: [u8; 4] = [10, 30, 110, 128];
    /// Hasil konversi LittleCMS untuk piksel yang sama.
    const ADOBE: ([u8; 4], [u8; 4]) = ([233, 24, 36, 255], [0, 57, 225, 255]);

    /// Semua contoh dibuat program lain. Kiri merah, kanan biru.
    #[test] fn contoh_dari_program_lain() {
        let mut bad = vec![]; for (n, right, tol) in [("rgba.png", HALF, 1), ("rgba.webp", HALF, 1), ("rgba.tga", HALF, 1), ("rgba_lzw.tif", HALF, 1), ("ikon.ico", HALF, 1), ("premul.tif", HALF, 2), ("rgba.jxl", HALF, 1), ("rgba.exr", HALF, 2),
            ("rgb.bmp", BLUE, 0), ("rgb.ppm", BLUE, 0), ("rgb.jpg", BLUE, 3), ("rgb.jxl", BLUE, 3), ("rgb16.tif", BLUE, 0), ("rgb.hdr", BLUE, 8), ("cmyk.jpg", BLUE, 4), ("cmyk.tif", BLUE, 2), ("cmyk.psd", BLUE, 2), ("rgb_datar.psd", BLUE, 0), ("rgb16.psd", BLUE, 0)] {
            match load(n, None) { Err(e) => bad.push(format!("{n}: {e}")), Ok(l) => { let d = &l.doc; let g = (at(&d.layers[0], d, 0.25, 0.5), at(&d.layers[0], d, 0.75, 0.5)); if (d.w, d.h) != (40, 20) || !near(g.0, RED, tol) || !near(g.1, right, tol) { bad.push(format!("{n}: {}x{} {g:?}", d.w, d.h)); } } }
        } assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test] fn profil_warna_dan_orientasi() {
        let l = load("adobe.png", None).unwrap(); let d = &l.doc; let g = (at(&d.layers[0], d, 0.25, 0.5), at(&d.layers[0], d, 0.75, 0.5)); assert!(near(g.0, ADOBE.0, 2) && near(g.1, ADOBE.1, 2), "{g:?}");
        let l = load("putar.jpg", None).unwrap(); let d = &l.doc; assert_eq!((d.w, d.h), (20, 40)); assert!(near(at(&d.layers[0], d, 0.5, 0.25), RED, 3) && near(at(&d.layers[0], d, 0.5, 0.75), BLUE, 3));
    }
    #[test] fn vektor() {
        for n in ["rgba.svg", "rgba.svgz"] { let l = load(n, None).unwrap(); let d = &l.doc; assert_eq!((d.w, d.h), (2000, 1000)); assert!(near(at(&d.layers[0], d, 0.25, 0.1), RED, 0) && near(at(&d.layers[0], d, 0.75, 0.5), HALF, 1)); let b = d.layers[0].tex.as_ref().unwrap(); let Data::Raw(p) = &b.data else { panic!() }; assert!(p.chunks(4).filter(|c| **c == [255; 4]).count() > 5000, "{n}: teks hilang"); }
        let l = load("rgba.svg", Some((400, 400))).unwrap(); assert_eq!((l.doc.w, l.doc.h), (400, 200));
        for n in ["EmfOnly.emf", "EmfPlusDual.emf", "kotak.wmf"] { let l = load(n, None).unwrap(); let d = &l.doc; let k = d.w as f64 / d.h as f64; assert!((k - 2.0).abs() < 0.03 && d.w >= 1990, "{n}: {}x{}", d.w, d.h); assert!(near(at(&d.layers[0], d, 0.25, 0.5), RED, 0), "{n}"); assert_eq!(at(&d.layers[0], d, 0.98, 0.03)[3], 0, "{n}: latar harus transparan"); if n != "kotak.wmf" { assert!(near(at(&d.layers[0], d, 0.75, 0.5), BLUE, 0), "{n}"); } }
    }
    #[test] fn berhalaman() {
        let l = load("dua.pdf", None).unwrap(); let d = &l.doc; assert_eq!((d.w, d.h, d.layers.len()), (2000, 1333, 2)); let (one, two) = (&d.layers[1], &d.layers[0]); assert!(one.p.visible && !two.p.visible && one.p.name == "Page 1" && d.active == 1); assert!(near(at(one, d, 0.25, 0.5), RED, 1)); assert_eq!(at(one, d, 0.75, 0.1), [0; 4]); assert!(near(at(two, d, 0.5, 0.5), [0, 0, 255, 255], 1)); let Data::Raw(p) = &one.tex.as_ref().unwrap().data else { panic!() }; assert!(p.chunks(4).filter(|c| **c == [0, 0, 0, 255]).count() > 3000, "teks PDF hilang");
        let l = load("anim.gif", None).unwrap(); let d = &l.doc; assert_eq!(d.layers.len(), 3); for (i, c) in [[0, 0, 255, 255], [0, 255, 0, 255], [255, 0, 0, 255]].into_iter().enumerate() { assert_eq!(at(&d.layers[i], d, 0.5, 0.5), c); } assert!(d.layers[2].p.visible && !d.layers[0].p.visible && l.note.is_some());
        let l = load("satu.gif", None).unwrap(); assert!(l.doc.layers.len() == 1 && l.note.is_none() && l.doc.layers[0].p.name == "satu");
        let l = load("abu.psd", None).unwrap(); let c = at(&l.doc.layers[0], &l.doc, 0.25, 0.5); assert!(c[0] == c[1] && c[1] == c[2] && c[3] == 255 && c[0].abs_diff(82) <= 1, "{c:?}"); assert!(l.note.is_some());
    }
    #[test] fn pesan_untuk_yang_tidak_bisa() { for (n, m) in [("kunci.pdf", "password"), ("contoh.eps", "PDF or SVG"), ("gambar.dxf", "PDF or SVG")] { let e = load(n, None).err().unwrap(); assert!(e.contains(m), "{n}: {e}"); } assert!(decode(b"halo dunia", Path::new("x.png"), None).is_err()); }
    #[test] fn dikenali_dari_isi() { let d = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contoh/rgba.jxl")).unwrap(); assert_eq!(decode(&d, Path::new("salah.png"), None).unwrap().doc.w, 40); }
    /// Potong dan rusak tiap contoh: boleh gagal, tidak boleh panik keluar atau macet.
    #[test] fn file_rusak_aman() {
        std::thread::scope(|s| for f in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/contoh")).unwrap() { let p = f.unwrap().path(); s.spawn(move || { let d = std::fs::read(&p).unwrap(); let step = (d.len() / 12).max(1); for i in (0..d.len()).step_by(step) { let _ = decode(&d[..i], &p, Some((64, 64))); let mut q = d.clone(); q[i] ^= 0x5a; let _ = decode(&q, &p, Some((64, 64))); } }); });
    }
}
