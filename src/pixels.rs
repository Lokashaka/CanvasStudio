//! Operasi piksel di CPU: seleksi, isi banjir, perluasan mask, kotak batas.
use crate::gl::Rect;

pub fn unpremul(p: &mut [u8]) {
    for c in p.chunks_exact_mut(4) { let a = c[3] as u32; if a > 0 && a < 255 { for v in &mut c[..3] { *v = ((*v as u32 * 255 + a / 2) / a).min(255) as u8; } } }
}
pub fn premul(p: &mut [u8]) {
    for c in p.chunks_exact_mut(4) { let a = c[3] as u32; if a < 255 { for v in &mut c[..3] { *v = ((*v as u32 * a + 127) / 255) as u8; } } }
}
fn bbox(w: usize, h: usize, hit: impl Fn(usize) -> bool) -> Option<Rect> {
    let (mut x0, mut x1, mut y0, mut y1) = (w, 0, usize::MAX, 0);
    for y in 0..h {
        let s = y * w; let Some(a) = (0..w).find(|x| hit(s + x)) else { continue };
        let b = (0..w).rev().find(|x| hit(s + x)).unwrap();
        if y0 == usize::MAX { y0 = y; } y1 = y; x0 = x0.min(a); x1 = x1.max(b);
    }
    (y0 != usize::MAX).then(|| [x0 as i32, y0 as i32, x1 as i32 + 1, y1 as i32 + 1])
}
pub fn mask_box(m: &[u8], w: i32, h: i32) -> Option<Rect> { bbox(w as usize, h as usize, |i| m[i] > 0) }
pub fn alpha_box(p: &[u8], w: i32, h: i32) -> Option<Rect> { bbox(w as usize, h as usize, |i| p[i * 4 + 3] > 0) }

/// Perluas (px > 0) atau persempit (px < 0) mask dengan jarak chamfer.
pub fn grow(m: &[u8], w: i32, h: i32, px: f32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize); let inv = px < 0.0; let r = px.abs(); const D: f32 = std::f32::consts::SQRT_2;
    let mut d: Vec<f32> = m.iter().map(|&v| if (if inv { 255 - v } else { v }) >= 128 { 0.0 } else { 1e6 }).collect();
    for y in 0..h { for x in 0..w {
        let i = y * w + x; let mut v = d[i]; if v == 0.0 { continue; }
        if x > 0 { v = v.min(d[i - 1] + 1.0); }
        if y > 0 { v = v.min(d[i - w] + 1.0); if x > 0 { v = v.min(d[i - w - 1] + D); } if x + 1 < w { v = v.min(d[i - w + 1] + D); } }
        d[i] = v;
    } }
    let mut o = vec![0u8; w * h];
    for y in (0..h).rev() { for x in (0..w).rev() {
        let i = y * w + x; let mut v = d[i];
        if v > 0.0 {
            if x + 1 < w { v = v.min(d[i + 1] + 1.0); }
            if y + 1 < h { v = v.min(d[i + w] + 1.0); if x + 1 < w { v = v.min(d[i + w + 1] + D); } if x > 0 { v = v.min(d[i + w - 1] + D); } }
            d[i] = v;
        }
        let c = ((r + 1.0 - v).clamp(0.0, 1.0) * 255.0) as u8;
        o[i] = if inv { m[i].min(255 - c) } else { m[i].max(c) };
    } }
    o
}
pub fn feather(m: &[u8], w: i32, h: i32, px: f32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize); let r = ((px / 1.7).round() as usize).max(1); let n = (2 * r + 1) as f32;
    let mut a: Vec<f32> = m.iter().map(|&v| v as f32).collect(); let mut t = vec![0f32; w * h];
    for _ in 0..3 {
        for y in 0..h {
            let q = y * w; let mut s: f32 = a[q..q + (r + 1).min(w)].iter().sum();
            for x in 0..w { t[q + x] = s / n; if x + r + 1 < w { s += a[q + x + r + 1]; } if x >= r { s -= a[q + x - r]; } }
        }
        let mut s = vec![0f32; w]; for y in 0..(r + 1).min(h) { for x in 0..w { s[x] += t[y * w + x]; } }
        for y in 0..h { for x in 0..w { a[y * w + x] = s[x] / n; if y + r + 1 < h { s[x] += t[(y + r + 1) * w + x]; } if y >= r { s[x] -= t[(y - r) * w + x]; } } }
    }
    a.iter().map(|v| v.round().clamp(0.0, 255.0) as u8).collect()
}

#[derive(Clone, Copy)]
pub struct Flood { pub tol: f32, pub gap: f32, pub expand: f32, pub contiguous: bool }
/// Isi banjir dengan toleransi warna, penutup celah garis, dan perluasan area.
pub fn flood(p: &[u8], w: i32, h: i32, sx: i32, sy: i32, o: Flood) -> Vec<u8> {
    let s = ((sy * w + sx) * 4) as usize; let c = [p[s] as i32, p[s + 1] as i32, p[s + 2] as i32, p[s + 3] as i32]; let tol = (o.tol * 255.0) as i32;
    let ok: Vec<u8> = p.chunks_exact(4).map(|q| if (0..4).all(|k| (q[k] as i32 - c[k]).abs() <= tol) { 255 } else { 0 }).collect();
    let fin = |m: Vec<u8>| if o.expand != 0.0 { grow(&m, w, h, o.expand) } else { m };
    if !o.contiguous { return fin(ok); }
    if o.gap > 0.0 {
        let open: Vec<u8> = grow(&ok, w, h, -o.gap).iter().map(|&v| if v >= 128 { 255 } else { 0 }).collect();
        if open[(sy * w + sx) as usize] > 0 {
            let g = grow(&fill4(&open, w, h, sx, sy), w, h, o.gap + 1.0);
            return fin(g.iter().zip(&ok).map(|(&a, &b)| if a >= 128 && b > 0 { 255 } else { 0 }).collect());
        }
    }
    fin(fill4(&ok, w, h, sx, sy))
}
fn fill4(ok: &[u8], w: i32, h: i32, sx: i32, sy: i32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize); let mut out = vec![0u8; w * h]; let mut st = vec![(sx as usize, sy as usize)];
    while let Some((mut x, y)) = st.pop() {
        let q = y * w; if out[q + x] > 0 || ok[q + x] == 0 { continue; }
        while x > 0 && ok[q + x - 1] > 0 && out[q + x - 1] == 0 { x -= 1; }
        let (mut up, mut dn) = (false, false);
        while x < w && ok[q + x] > 0 && out[q + x] == 0 {
            out[q + x] = 255;
            if y > 0 { let f = ok[q + x - w] > 0 && out[q + x - w] == 0; if f && !up { st.push((x, y - 1)); } up = f; }
            if y + 1 < h { let f = ok[q + x + w] > 0 && out[q + x + w] == 0; if f && !dn { st.push((x, y + 1)); } dn = f; }
            x += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn img(w: i32, h: i32, f: impl Fn(i32, i32) -> bool) -> Vec<u8> { (0..w * h).flat_map(|i| if f(i % w, i / w) { [0, 0, 0, 255] } else { [0; 4] }).collect() }
    #[test] fn flood_berhenti_di_garis() {
        let p = img(20, 20, |x, _| x == 10); let m = flood(&p, 20, 20, 2, 2, Flood { tol: 0.1, gap: 0.0, expand: 0.0, contiguous: true });
        assert_eq!(m.iter().filter(|&&v| v > 0).count(), 200);
    }
    #[test] fn celah_kecil_tertutup() {
        let p = img(60, 60, |x, y| x == 30 && y != 30); let f = |gap| flood(&p, 60, 60, 5, 5, Flood { tol: 0.1, gap, expand: 0.0, contiguous: true });
        assert!(f(0.0)[30 * 60 + 50] > 0, "tanpa penutup celah harus bocor"); assert!(f(3.0)[30 * 60 + 50] == 0, "dengan penutup celah tidak boleh bocor"); assert!(f(3.0)[10 * 60 + 28] > 0);
    }
    #[test] fn grow_dan_shrink() {
        let mut m = vec![0u8; 400]; m[10 * 20 + 10] = 255; let g = grow(&m, 20, 20, 3.0); assert!(g[10 * 20 + 13] == 255 && g[10 * 20 + 15] == 0);
        let s = grow(&g, 20, 20, -2.0); assert!(s[10 * 20 + 10] == 255 && s[10 * 20 + 13] == 0);
    }
    #[test] fn kotak_batas() { let p = img(9, 7, |x, y| (x, y) == (3, 2) || (x, y) == (5, 4)); assert_eq!(alpha_box(&p, 9, 7), Some([3, 2, 6, 5])); assert_eq!(mask_box(&[0; 4], 2, 2), None); }
    #[test] fn feather_menjaga_rata() { let m = vec![255u8; 900]; assert!(feather(&m, 30, 30, 4.0)[15 * 30 + 15] == 255); }
}
