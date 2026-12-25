//! Definisi kuas, preset, stabilizer, dan pengubah titik pen menjadi dab.
use crate::textures::Rng;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[repr(C)] #[derive(Clone, Copy, Debug)]
pub struct Dab { pub x: f32, pub y: f32, pub r: f32, pub a: f32, pub angle: f32, pub round: f32, pub seed: f32, pub flip: f32, pub color: [f32; 4] }
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)] pub enum Mix { None, Paint, Smear, Blur }
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)] pub enum Turn { Fixed, Direction, Random }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)] pub enum Group { Pen, Paint, Air, Eraser, Blend, Deco }

#[derive(Clone, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Brush {
    pub name: String, pub group: Group, pub size: f32, pub opacity: f32, pub flow: f32, pub hardness: f32, pub spacing: f32, pub aa: bool, pub tip: i32, pub turn: Turn, pub angle: f32, pub round: f32,
    pub scatter: f32, pub count: u32, pub size_jitter: f32, pub color_jitter: f32, pub grain: f32, pub grain_scale: f32, pub build: bool, pub p_size: bool, pub min_size: f32, pub p_flow: bool, pub min_flow: f32,
    pub stab: f32, pub taper_in: f32, pub taper_out: f32, pub mix: Mix, pub mix_amt: f32, pub stretch: f32, pub density: f32,
}
impl Default for Brush {
    fn default() -> Self { Brush { name: "Kuas".into(), group: Group::Pen, size: 10.0, opacity: 1.0, flow: 1.0, hardness: 1.0, spacing: 0.05, aa: true, tip: -1, turn: Turn::Fixed, angle: 0.0, round: 1.0, scatter: 0.0, count: 1, size_jitter: 0.0, color_jitter: 0.0, grain: 0.0, grain_scale: 1.0, build: false, p_size: true, min_size: 0.05, p_flow: false, min_flow: 0.0, stab: 0.2, taper_in: 0.0, taper_out: 0.0, mix: Mix::None, mix_amt: 0.5, stretch: 0.5, density: 1.0 } }
}
pub fn presets() -> Vec<Brush> {
    use Group::*; let d = Brush::default; let n = |s: &str| s.to_string();
    vec![
        Brush { name: n("Pena garis"), size: 8.0, min_size: 0.08, stab: 0.3, ..d() },
        Brush { name: n("Pena lentur"), size: 14.0, min_size: 0.0, stab: 0.35, taper_in: 0.3, taper_out: 0.4, ..d() },
        Brush { name: n("Pena rata"), size: 6.0, p_size: false, stab: 0.3, ..d() },
        Brush { name: n("Pena kaligrafi"), size: 22.0, round: 0.18, angle: -40.0, min_size: 0.5, ..d() },
        Brush { name: n("Pena piksel"), size: 1.0, aa: false, p_size: false, stab: 0.0, spacing: 0.2, ..d() },
        Brush { name: n("Pensil"), size: 7.0, hardness: 0.75, grain: 0.75, grain_scale: 0.8, build: true, flow: 0.55, spacing: 0.08, p_flow: true, min_flow: 0.05, min_size: 0.6, stab: 0.1, ..d() },
        Brush { name: n("Pensil arsir"), size: 34.0, hardness: 0.35, grain: 0.95, grain_scale: 1.0, build: true, flow: 0.3, spacing: 0.06, p_flow: true, min_size: 0.75, round: 0.55, angle: -35.0, stab: 0.05, ..d() },
        Brush { name: n("Spidol"), group: Paint, size: 36.0, opacity: 0.6, round: 0.45, angle: -30.0, p_size: false, hardness: 0.95, ..d() },
        Brush { name: n("Cat solid"), group: Paint, size: 45.0, hardness: 0.85, min_size: 0.3, p_flow: true, min_flow: 0.35, build: true, flow: 0.7, ..d() },
        Brush { name: n("Cat minyak"), group: Paint, size: 50.0, tip: 1, turn: Turn::Direction, spacing: 0.05, mix: Mix::Paint, mix_amt: 0.45, stretch: 0.8, density: 0.85, min_size: 0.55, ..d() },
        Brush { name: n("Cat air"), group: Paint, size: 60.0, hardness: 0.45, spacing: 0.08, mix: Mix::Paint, mix_amt: 0.55, stretch: 0.6, density: 0.22, grain: 0.25, grain_scale: 1.6, p_flow: true, min_flow: 0.1, min_size: 0.5, ..d() },
        Brush { name: n("Kuas kering"), group: Paint, size: 55.0, tip: 1, turn: Turn::Direction, grain: 0.6, spacing: 0.04, min_size: 0.6, ..d() },
        Brush { name: n("Kapur"), group: Paint, size: 40.0, tip: 0, turn: Turn::Random, grain: 0.7, spacing: 0.1, build: true, flow: 0.6, p_flow: true, min_flow: 0.15, min_size: 0.7, ..d() },
        Brush { name: n("Airbrush lembut"), group: Air, size: 180.0, hardness: 0.0, build: true, flow: 0.12, spacing: 0.07, p_size: false, p_flow: true, stab: 0.05, ..d() },
        Brush { name: n("Airbrush padat"), group: Air, size: 110.0, hardness: 0.4, build: true, flow: 0.3, spacing: 0.07, p_size: false, p_flow: true, stab: 0.05, ..d() },
        Brush { name: n("Semprot titik"), group: Air, size: 90.0, tip: 2, turn: Turn::Random, build: true, flow: 0.8, spacing: 0.35, scatter: 0.5, size_jitter: 0.4, p_size: false, ..d() },
        Brush { name: n("Awan"), group: Air, size: 160.0, tip: 3, turn: Turn::Random, build: true, flow: 0.3, spacing: 0.16, scatter: 0.35, size_jitter: 0.4, p_flow: true, min_flow: 0.1, ..d() },
        Brush { name: n("Penghapus keras"), group: Eraser, size: 30.0, min_size: 0.3, ..d() },
        Brush { name: n("Penghapus lembut"), group: Eraser, size: 90.0, hardness: 0.0, build: true, flow: 0.25, spacing: 0.07, p_size: false, p_flow: true, ..d() },
        Brush { name: n("Penghapus bertekstur"), group: Eraser, size: 45.0, tip: 0, turn: Turn::Random, grain: 0.6, build: true, flow: 0.6, spacing: 0.1, p_flow: true, min_size: 0.6, ..d() },
        Brush { name: n("Baur halus"), group: Blend, size: 60.0, hardness: 0.3, spacing: 0.1, mix: Mix::Blur, flow: 0.8, p_flow: true, min_flow: 0.1, p_size: false, ..d() },
        Brush { name: n("Gosok jari"), group: Blend, size: 50.0, hardness: 0.35, spacing: 0.04, mix: Mix::Smear, flow: 0.85, p_flow: true, min_flow: 0.3, p_size: false, ..d() },
        Brush { name: n("Baur kuas"), group: Blend, size: 55.0, tip: 1, turn: Turn::Direction, spacing: 0.04, mix: Mix::Smear, flow: 0.9, p_flow: true, min_flow: 0.3, min_size: 0.7, ..d() },
        Brush { name: n("Daun"), group: Deco, size: 60.0, tip: 4, turn: Turn::Random, spacing: 0.45, scatter: 0.8, size_jitter: 0.5, color_jitter: 0.25, build: true, min_size: 0.4, ..d() },
        Brush { name: n("Bintang"), group: Deco, size: 45.0, tip: 5, turn: Turn::Random, spacing: 0.8, scatter: 0.9, size_jitter: 0.7, color_jitter: 0.1, build: true, min_size: 0.3, ..d() },
        Brush { name: n("Rumput"), group: Deco, size: 80.0, tip: 6, spacing: 0.22, size_jitter: 0.45, color_jitter: 0.2, build: true, min_size: 0.5, ..d() },
    ]
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)] pub enum SymMode { Off, Vertical, Horizontal, Both, Radial }
#[derive(Clone, Copy, Serialize, Deserialize)] pub struct Symmetry { pub mode: SymMode, pub n: u32, pub cx: f32, pub cy: f32 }
impl Symmetry {
    /// (x, y, sudut, balik) untuk setiap salinan simetri
    fn copies(&self, x: f32, y: f32, a: f32, mut f: impl FnMut(f32, f32, f32, f32)) {
        f(x, y, a, 1.0); let (mx, my) = (2.0 * self.cx - x, 2.0 * self.cy - y);
        match self.mode {
            SymMode::Off => {} SymMode::Vertical => f(mx, y, -a, -1.0), SymMode::Horizontal => f(x, my, PI - a, -1.0),
            SymMode::Both => { f(mx, y, -a, -1.0); f(x, my, PI - a, -1.0); f(mx, my, a + PI, 1.0); }
            SymMode::Radial => for i in 1..self.n.clamp(2, 24) { let t = i as f32 * 2.0 * PI / self.n as f32; let (s, c) = t.sin_cos(); let (dx, dy) = (x - self.cx, y - self.cy); f(self.cx + dx * c - dy * s, self.cy + dx * s + dy * c, a + t, 1.0); },
        }
    }
}

#[derive(Clone, Copy)] struct Pt { x: f32, y: f32, p: f32 }
pub struct StrokeGen {
    b: Brush, color: [f32; 3], sym: Symmetry, tau: f32, raw: Pt, s1: Pt, s2: Pt, hist: Vec<Pt>, last: Option<Pt>, carry: f32, dist: f32, dir: f32, rng: Rng,
    all: Vec<(Dab, f32)>, out: Vec<Dab>, taper_in: f32, taper_out: f32,
}
impl StrokeGen {
    /// taper: panjang runcing (masuk, keluar) dalam piksel dokumen
    pub fn new(b: &Brush, color: [f32; 3], sym: Symmetry, taper: (f32, f32), x: f32, y: f32, p: f32) -> Self {
        let q = Pt { x, y, p };
        StrokeGen { tau: b.stab.powi(2) * 0.18, b: b.clone(), color, sym, raw: q, s1: q, s2: q, hist: vec![q], last: None, carry: 0.0, dist: 0.0, dir: 0.0, rng: Rng(0x9e3779b9 ^ x.to_bits().rotate_left(7) ^ y.to_bits() | 1), all: vec![], out: vec![], taper_in: taper.0, taper_out: taper.1 }
    }
    fn direct(&self) -> bool { self.b.mix != Mix::None }
    /// Posisi pen mentah baru, `dt` detik setelah titik sebelumnya.
    pub fn push(&mut self, x: f32, y: f32, p: f32, dt: f32) {
        let to = Pt { x, y, p }; if self.tau < 0.002 { self.raw = to; self.s2 = to; self.emit_point(to); return; }
        let from = self.raw; let n = (dt / 0.003).ceil().clamp(1.0, 40.0); let h = dt.max(0.0005) / n;
        for i in 1..=n as i32 { let t = i as f32 / n; self.raw = lerp(from, to, t); self.smooth(h); } self.raw = to;
    }
    /// Pen diam: biarkan garis menyusul posisi pen.
    pub fn idle(&mut self, dt: f32) { if self.tau >= 0.002 && (self.s2.x - self.raw.x).hypot(self.s2.y - self.raw.y) > 0.05 { let n = (dt / 0.003).ceil().clamp(1.0, 20.0); for _ in 0..n as i32 { self.smooth(dt / n); } } }
    fn smooth(&mut self, h: f32) { let k = 1.0 - (-h / self.tau).exp(); self.s1 = lerp(self.s1, self.raw, k); self.s2 = lerp(self.s2, self.s1, k); let q = self.s2; if self.hist.last().is_none_or(|l| (l.x - q.x).hypot(l.y - q.y) > 0.15) { self.emit_point(q); } }
    /// Garis lurus tanpa stabilizer (Shift+klik, alat garis).
    pub fn line_to(&mut self, x: f32, y: f32, p: f32) { let q = Pt { x, y, p }; self.raw = q; self.s1 = q; self.s2 = q; self.finish_curve(); self.segment(q); self.hist = vec![q]; }
    fn emit_point(&mut self, q: Pt) {
        self.hist.push(q); let n = self.hist.len(); if n < 3 { return; } let (a, b, c) = (self.hist[n - 3], self.hist[n - 2], self.hist[n - 1]); let (s, e) = (if n == 3 { a } else { lerp(a, b, 0.5) }, lerp(b, c, 0.5));
        let len = (b.x - s.x).hypot(b.y - s.y) + (e.x - b.x).hypot(e.y - b.y); let k = (len / 3.0).ceil().clamp(1.0, 64.0); for i in 1..=k as i32 { let t = i as f32 / k; self.segment(lerp(lerp(s, b, t), lerp(b, e, t), t)); }
        if n > 8 { self.hist.drain(..n - 3); self.hist.insert(0, a); }
    }
    fn finish_curve(&mut self) { if let Some(&l) = self.hist.last() { if self.hist.len() > 1 || self.last.is_none() { self.segment(l); } } }
    fn segment(&mut self, q: Pt) {
        let Some(l) = self.last else { self.last = Some(if self.hist.len() > 1 { self.hist[0] } else { q }); let f = self.last.unwrap(); self.dab(f); if self.hist.len() > 1 { self.segment(q); } return; };
        let (dx, dy) = (q.x - l.x, q.y - l.y); let len = dx.hypot(dy); if len < 1e-4 { return; } if len > 0.3 { self.dir = dy.atan2(dx); }
        let mut at = 0.0; loop { let p = l.p + (q.p - l.p) * at / len; let step = self.step(p); let need = step - self.carry; if at + need > len { self.carry += len - at; break; } at += need; self.carry = 0.0; self.dist += step; self.dab(lerp(l, q, at / len)); } self.last = Some(q);
    }
    fn size(&self, p: f32) -> f32 { self.b.size * if self.b.p_size { self.b.min_size + (1.0 - self.b.min_size) * p } else { 1.0 } }
    fn step(&self, p: f32) -> f32 { let thin = if self.b.tip < 0 && self.b.round < 0.6 { self.b.round.max(0.1) * 1.5 } else { 1.0 }; (self.size(p) * self.b.spacing * thin.min(1.0)).max(if self.b.aa { 0.35 } else { 0.5 }) }
    fn dab(&mut self, q: Pt) {
        let b = self.b.clone(); for _ in 0..b.count.max(1) {
            let mut r = self.size(q.p) * 0.5 * (1.0 - b.size_jitter * self.rng.f()); let mut a = b.flow * if b.p_flow { b.min_flow + (1.0 - b.min_flow) * q.p } else { 1.0 }; if self.taper_in > 0.0 && self.dist < self.taper_in { let t = self.dist / self.taper_in; if b.p_size { r *= 0.12 + 0.88 * t; } else { a *= t; } }
            if r < 0.05 || a <= 0.0 { continue; } let (mut x, mut y) = (q.x, q.y); if b.scatter > 0.0 { x += self.rng.s() * b.scatter * b.size; y += self.rng.s() * b.scatter * b.size; } if !b.aa && b.tip < 0 { let odd = (r * 2.0).round() as i32 % 2 == 1; let s = |v: f32| if odd { v.floor() + 0.5 } else { v.round() }; x = s(x); y = s(y); }
            let ang = b.angle.to_radians() + match b.turn { Turn::Fixed => 0.0, Turn::Direction => self.dir, Turn::Random => self.rng.f() * 2.0 * PI };
            let mut c = self.color; if b.color_jitter > 0.0 { let l = self.rng.s() * b.color_jitter; for v in &mut c { *v = (*v + l * 0.6 + self.rng.s() * b.color_jitter * 0.35).clamp(0.0, 1.0); } }
            let (dist, sym, mut i) = (self.dist, self.sym, 0); let keep = self.taper_out > 0.0 && !self.direct();
            sym.copies(x, y, ang, |x, y, angle, flip| { let d = Dab { x, y, r, a, angle, round: b.round, seed: i as f32, flip, color: [c[0], c[1], c[2], 1.0] }; i += 1; self.out.push(d); if keep { self.all.push((d, dist)); } });
        }
    }
    pub fn take(&mut self) -> Vec<Dab> { std::mem::take(&mut self.out) }
    /// Pen diangkat. Some(dab lengkap) berarti seluruh goresan harus digambar ulang dengan ujung runcing.
    pub fn finish(&mut self) -> Option<Vec<Dab>> {
        if self.tau >= 0.002 { let target = self.raw; for _ in 0..400 { if (self.s2.x - target.x).hypot(self.s2.y - target.y) < 0.4 { break; } self.smooth(self.tau * 0.25); } }
        self.finish_curve(); if self.all.is_empty() || self.dist < 1.0 { return None; }
        let (total, len, sz) = (self.dist, self.taper_out.min(self.dist * 0.6), self.b.p_size); self.out.clear();
        Some(self.all.iter().map(|&(mut d, at)| { let left = total - at; if left < len { let t = left / len; if sz { d.r *= 0.1 + 0.9 * t; } else { d.a *= t; } } d }).collect())
    }
    pub fn pos(&self) -> [f32; 2] { [self.s2.x, self.s2.y] }
}
fn lerp(a: Pt, b: Pt, t: f32) -> Pt { Pt { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, p: a.p + (b.p - a.p) * t } }

#[cfg(test)]
mod tests {
    use super::*;
    const OFF: Symmetry = Symmetry { mode: SymMode::Off, n: 2, cx: 100.0, cy: 100.0 };
    fn run(b: &Brush, sym: Symmetry, taper: (f32, f32)) -> Vec<Dab> { let mut g = StrokeGen::new(b, [0.0; 3], sym, taper, 10.0, 50.0, 1.0); for i in 1..=30 { g.push(10.0 + i as f32 * 5.0, 50.0, 1.0, 0.007); } g.finish().unwrap_or_else(|| g.take()) }
    #[test] fn garis_sampai_ke_ujung() { for stab in [0.0, 0.3, 1.0] { let d = run(&Brush { stab, ..Default::default() }, OFF, (0.0, 0.0)); let (a, z) = (d[0], d[d.len() - 1]); assert!((a.x - 10.0).abs() < 1.0 && (z.x - 160.0).abs() < 1.5, "stab {stab}: {} -> {}", a.x, z.x); assert!(d.windows(2).all(|w| (w[1].x - w[0].x).abs() < 1.2)); } }
    #[test] fn satu_ketukan_jadi_titik() { let mut g = StrokeGen::new(&Brush::default(), [0.0; 3], OFF, (0.0, 0.0), 5.0, 6.0, 0.5); assert!(g.finish().is_none()); let d = g.take(); assert_eq!(d.len(), 1); assert_eq!((d[0].x, d[0].y), (5.0, 6.0)); }
    #[test] fn simetri_vertikal_mencerminkan() { let d = run(&Brush::default(), Symmetry { mode: SymMode::Vertical, ..OFF }, (0.0, 0.0)); assert!(d.chunks(2).all(|c| (c[0].x + c[1].x - 200.0).abs() < 0.01 && c[0].y == c[1].y)); }
    #[test] fn ujung_meruncing() { let d = run(&Brush::default(), OFF, (30.0, 40.0)); let m = d[d.len() / 2].r; assert!(d[0].r < m * 0.3 && d[d.len() - 1].r < m * 0.3); }
    #[test] fn semua_preset_menghasilkan_dab() { for b in presets() { assert!(!run(&b, OFF, (0.0, 0.0)).is_empty(), "{}", b.name); } }
}
