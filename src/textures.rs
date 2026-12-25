//! Ujung kuas dan tekstur kertas, semuanya dibuat prosedural.
use crate::gl::{Fmt, Gl, Glx, T};
use eframe::glow::{self, HasContext};

pub struct Rng(pub u32);
impl Rng { pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16777216.0 } pub fn s(&mut self) -> f32 { self.f() * 2.0 - 1.0 } }
fn hash(x: i32, y: i32, s: i32) -> f32 { let mut h = (x.wrapping_mul(374761393)).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(1274126177)) as u32; h = (h ^ (h >> 13)).wrapping_mul(1274126177); ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0 }
/// Value noise yang bisa diulang tiap `per` sel
fn noise(x: f32, y: f32, per: i32, s: i32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32); let sm = |t: f32| t * t * (3.0 - 2.0 * t); let (fx, fy) = (sm(x - ix as f32), sm(y - iy as f32));
    let h = |a: i32, b: i32| hash((ix + a).rem_euclid(per), (iy + b).rem_euclid(per), s); let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(h(0, 0), h(1, 0), fx), l(h(0, 1), h(1, 1), fx), fy)
}
pub const TIP_NAMES: [&str; 8] = ["Bulat", "Kapur", "Bulu kuas", "Percik", "Awan", "Daun", "Bintang", "Rumput"];
const N: usize = 128;
fn tip(k: usize) -> Vec<u8> {
    let mut r = Rng(9157 + k as u32 * 77); let dots: Vec<[f32; 3]> = (0..60).map(|_| { let a = r.f() * std::f32::consts::TAU; let d = r.f().sqrt(); [a.cos() * d, a.sin() * d, r.f()] }).collect();
    let mut o = vec![0u8; N * N];
    for py in 0..N { for px in 0..N {
        let (x, y) = ((px as f32 + 0.5) / N as f32 * 2.0 - 1.0, (py as f32 + 0.5) / N as f32 * 2.0 - 1.0); let l = x.hypot(y); let ss = |a: f32, b: f32, v: f32| { let t = ((v - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
        let edge = 1.0 - ss(0.85, 0.98, l); let n = |f: f32, s| noise((x + 1.0) * f, (y + 1.0) * f, 999, s);
        let v = match k {
            0 => { let q = l + (n(5.0, 1) - 0.5) * 0.35; (1.0 - ss(0.7, 0.9, q)) * ss(0.25, 0.62, n(22.0, 2) * 0.65 + n(9.0, 3) * 0.45) }
            1 => dots.iter().map(|d| (1.0 - ss(0.03, 0.09 + d[2] * 0.06, (x - d[0] * 0.85).hypot(y - d[1] * 0.85))) * (0.45 + d[2] * 0.55)).fold(0.0, f32::max),
            2 => dots.iter().take(26).map(|d| { let s = 0.02 + d[2] * d[2] * 0.11; 1.0 - ss(s * 0.7, s + 0.015, (x - d[0] * 0.84).hypot(y - d[1] * 0.84)) }).fold(0.0, f32::max),
            3 => edge * (1.0 - l).max(0.0).powf(0.7) * ss(0.2, 0.8, n(3.0, 5) * 0.6 + n(7.0, 6) * 0.45),
            4 => { let t = (x + 0.9) / 1.8; if !(0.0..=1.0).contains(&t) { 0.0 } else { let w = 0.42 * (t * std::f32::consts::PI).sin().powf(0.8) * (1.15 - t * 0.5); let b = 1.0 - ss(w - 0.03, w + 0.01, y.abs()); b * (0.55 + 0.45 * ss(0.012, 0.035, y.abs())) } }
            5 => { let a = y.atan2(x) + std::f32::consts::FRAC_PI_2; let s = std::f32::consts::TAU / 5.0; let m = (a.rem_euclid(s) - s / 2.0).abs() / (s / 2.0); let rr = 0.4 + 0.52 * (1.0 - m).abs().mul_add(-1.0, 1.0).powf(1.3); 1.0 - ss(rr - 0.03, rr + 0.01, l) }
            _ => (0..5).map(|i| { let b = (i as f32 - 2.0) * 0.2; let t = (0.95 - y) / (1.5 + 0.35 * (i % 2) as f32); if !(0.0..=1.0).contains(&t) { return 0.0; } let c = b + (i as f32 - 2.0) * 0.2 * t * t; let w = 0.06 * (1.0 - t); 1.0 - ss(w, w + 0.02, (x - c).abs()) }).fold(0.0, f32::max),
        };
        o[py * N + px] = (v.clamp(0.0, 1.0) * 255.0) as u8;
    } }
    o
}
pub fn tips(gl: &Gl) -> glow::Texture {
    let n = TIP_NAMES.len() - 1; let data: Vec<u8> = (0..n).flat_map(tip).collect();
    unsafe {
        let t = gl.create_texture().unwrap(); gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t)); gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_storage_3d(glow::TEXTURE_2D_ARRAY, 8, glow::R8, N as i32, N as i32, n as i32);
        gl.tex_sub_image_3d(glow::TEXTURE_2D_ARRAY, 0, 0, 0, 0, N as i32, N as i32, n as i32, glow::RED, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&data))); gl.generate_mipmap(glow::TEXTURE_2D_ARRAY);
        for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, k, v as i32); }
        t
    }
}
pub fn grain(g: &Glx) -> T {
    const S: usize = 512; let mut v: Vec<f32> = (0..S * S).map(|i| { let (x, y) = ((i % S) as f32 / S as f32, (i / S) as f32 / S as f32); [(48, 0.25), (110, 0.4), (220, 0.35)].iter().map(|&(p, a)| noise(x * p as f32, y * p as f32, p, p) * a).sum() }).collect();
    let (lo, hi) = v.iter().fold((1f32, 0f32), |(a, b), &x| (a.min(x), b.max(x))); v.iter_mut().for_each(|x| *x = (*x - lo) / (hi - lo));
    let t = g.tex_ex(S as i32, S as i32, Fmt::R8, true, true); g.write(&t, &v.iter().map(|x| (x * 255.0) as u8).collect::<Vec<_>>(), t.full()); g.mips(&t); t
}
