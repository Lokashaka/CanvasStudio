//! Pembungkus tipis OpenGL: tekstur dengan FBO, program, pass layar penuh, dan matriks 3x3.
use crate::shaders;
use eframe::glow::{self, HasContext};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

pub type Gl = Arc<glow::Context>;
/// Persegi piksel [x0, y0, x1, y1)
pub type Rect = [i32; 4];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fmt { Rgba8, R8, Rgba16f }

thread_local! { static REV: Cell<u64> = const { Cell::new(1) }; }
pub fn next_rev() -> u64 { REV.with(|r| { r.set(r.get() + 1); r.get() }) }

pub struct Tex {
    gl: Gl, pub t: glow::Texture, pub f: glow::Framebuffer,
    pub w: i32, pub h: i32, pub fmt: Fmt, pub rev: Cell<u64>, pub bytes: usize, total: Rc<Cell<usize>>,
}
pub type T = Rc<Tex>;
impl Drop for Tex {
    fn drop(&mut self) {
        unsafe { self.gl.delete_framebuffer(self.f); self.gl.delete_texture(self.t); }
        self.total.set(self.total.get() - self.bytes);
    }
}
impl Tex { pub fn full(&self) -> Rect { [0, 0, self.w, self.h] } pub fn touch(&self) { self.rev.set(next_rev()); } }

pub enum U<'a> { T(&'a Tex), Arr(glow::Texture), No, F(f32), I(i32), B(bool), V2([f32; 2]), V3([f32; 3]), V4([f32; 4]), M(M3) }

struct Prog { p: glow::Program, loc: RefCell<HashMap<&'static str, Option<glow::UniformLocation>>> }

pub struct Glx {
    pub gl: Gl, progs: RefCell<HashMap<&'static str, Rc<Prog>>>, pub vao: glow::VertexArray,
    pub total: Rc<Cell<usize>>, blank: Option<T>, pub max_tex: i32,
}

impl Glx {
    pub fn new(gl: Gl) -> Result<Self, String> {
        unsafe {
            let v = gl.version();
            if (v.major, v.minor) < (3, 3) || v.is_embedded { return Err(crate::lang::tf("Butuh OpenGL 3.3, yang tersedia {0}.{1}", &[&v.major, &v.minor])); }
            let vao = gl.create_vertex_array()?;
            let max_tex = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE);
            let mut g = Glx { gl, progs: Default::default(), vao, total: Default::default(), blank: None, max_tex };
            let b = g.tex(1, 1, Fmt::Rgba8); g.clear(&b, [0.0; 4], None); g.blank = Some(b);
            Ok(g)
        }
    }
    fn prog(&self, name: &'static str) -> Rc<Prog> {
        if let Some(p) = self.progs.borrow().get(name) { return p.clone(); }
        let (vs, fs) = shaders::source(name);
        let gl = &self.gl;
        let p = unsafe {
            let p = gl.create_program().unwrap();
            for (kind, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
                let s = gl.create_shader(kind).unwrap();
                gl.shader_source(s, src); gl.compile_shader(s);
                if !gl.get_shader_compile_status(s) { panic!("shader {name}: {}", gl.get_shader_info_log(s)); }
                gl.attach_shader(p, s); gl.delete_shader(s);
            }
            gl.link_program(p);
            if !gl.get_program_link_status(p) { panic!("link {name}: {}", gl.get_program_info_log(p)); }
            p
        };
        let p = Rc::new(Prog { p, loc: Default::default() });
        self.progs.borrow_mut().insert(name, p.clone());
        p
    }
    pub fn use_prog(&self, name: &'static str, uni: &[(&'static str, U)]) {
        let gl = &self.gl; let p = self.prog(name);
        unsafe {
            gl.use_program(Some(p.p));
            let mut unit = 0;
            for (k, v) in uni {
                let loc = p.loc.borrow_mut().entry(k).or_insert_with(|| gl.get_uniform_location(p.p, k)).clone();
                if loc.is_none() { continue; }
                let l = loc.as_ref();
                match v {
                    U::T(_) | U::No | U::Arr(_) => {
                        gl.active_texture(glow::TEXTURE0 + unit);
                        match v {
                            U::T(t) => gl.bind_texture(glow::TEXTURE_2D, Some(t.t)),
                            U::Arr(a) => gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(*a)),
                            _ => gl.bind_texture(glow::TEXTURE_2D, self.blank.as_ref().map(|b| b.t)),
                        }
                        gl.uniform_1_i32(l, unit as i32); unit += 1;
                    }
                    U::F(x) => gl.uniform_1_f32(l, *x), U::I(x) => gl.uniform_1_i32(l, *x), U::B(x) => gl.uniform_1_i32(l, *x as i32),
                    U::V2(x) => gl.uniform_2_f32_slice(l, x), U::V3(x) => gl.uniform_3_f32_slice(l, x), U::V4(x) => gl.uniform_4_f32_slice(l, x),
                    U::M(m) => gl.uniform_matrix_3_f32_slice(l, false, &m.f32()),
                }
            }
            gl.active_texture(glow::TEXTURE0);
        }
    }
    pub fn tex(&self, w: i32, h: i32, fmt: Fmt) -> T { self.tex_ex(w, h, fmt, false, false) }
    pub fn tex_mips(&self, w: i32, h: i32) -> T { self.tex_ex(w, h, Fmt::Rgba8, true, false) }
    pub fn tex_ex(&self, w: i32, h: i32, fmt: Fmt, mips: bool, repeat: bool) -> T {
        let (inner, bpp) = match fmt { Fmt::Rgba8 => (glow::RGBA8, 4), Fmt::R8 => (glow::R8, 1), Fmt::Rgba16f => (glow::RGBA16F, 8) };
        let gl = &self.gl;
        unsafe {
            let t = gl.create_texture().unwrap(); gl.bind_texture(glow::TEXTURE_2D, Some(t));
            let levels = if mips { (w.max(h) as f32).log2().floor() as i32 + 1 } else { 1 };
            gl.tex_storage_2d(glow::TEXTURE_2D, levels, inner, w, h);
            let wrap = if repeat { glow::REPEAT } else { glow::CLAMP_TO_EDGE } as i32;
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, if mips { glow::LINEAR_MIPMAP_LINEAR } else { glow::LINEAR } as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, wrap); gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, wrap);
            let f = gl.create_framebuffer().unwrap(); gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0);
            let bytes = w as usize * h as usize * bpp * if mips { 4 } else { 3 } / 3;
            self.total.set(self.total.get() + bytes);
            let x = Rc::new(Tex { gl: gl.clone(), t, f, w, h, fmt, rev: Cell::new(next_rev()), bytes, total: self.total.clone() });
            self.clear(&x, [0.0; 4], None);
            x
        }
    }
    pub fn bind(&self, t: &Tex, r: Option<Rect>) {
        let gl = &self.gl;
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.f)); gl.viewport(0, 0, t.w, t.h);
            match r { Some(r) => { gl.enable(glow::SCISSOR_TEST); gl.scissor(r[0], r[1], (r[2] - r[0]).max(0), (r[3] - r[1]).max(0)); } None => gl.disable(glow::SCISSOR_TEST) }
        }
    }
    pub fn clear(&self, t: &Tex, c: [f32; 4], r: Option<Rect>) { self.bind(t, r); unsafe { self.gl.clear_color(c[0], c[1], c[2], c[3]); self.gl.clear(glow::COLOR_BUFFER_BIT); } }
    /// Jalankan shader ke seluruh target (atau hanya di dalam rect), tanpa blending.
    pub fn pass(&self, target: &Tex, name: &'static str, uni: &[(&'static str, U)], r: Option<Rect>) {
        self.use_prog(name, uni); self.bind(target, r);
        unsafe { self.gl.disable(glow::BLEND); self.tri(); }
    }
    pub unsafe fn tri(&self) { self.gl.bind_vertex_array(Some(self.vao)); self.gl.draw_arrays(glow::TRIANGLES, 0, 3); }
    #[allow(clippy::too_many_arguments)]
    pub fn copy(&self, s: &Tex, d: &Tex, sx: i32, sy: i32, w: i32, h: i32, dx: i32, dy: i32) {
        if w <= 0 || h <= 0 { return; }
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(s.f)); self.gl.active_texture(glow::TEXTURE0); self.gl.bind_texture(glow::TEXTURE_2D, Some(d.t));
            self.gl.copy_tex_sub_image_2d(glow::TEXTURE_2D, 0, dx, dy, sx, sy, w, h);
        }
    }
    pub fn clone_tex(&self, s: &Tex) -> T { let d = self.tex(s.w, s.h, s.fmt); self.copy(s, &d, 0, 0, s.w, s.h, 0, 0); d }
    pub fn mips(&self, t: &Tex) { unsafe { self.gl.active_texture(glow::TEXTURE0); self.gl.bind_texture(glow::TEXTURE_2D, Some(t.t)); self.gl.generate_mipmap(glow::TEXTURE_2D); } }
    pub fn read(&self, t: &Tex, r: Rect) -> Vec<u8> {
        let (w, h) = (r[2] - r[0], r[3] - r[1]); let mut b = vec![0u8; (w * h * 4) as usize];
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.f)); self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(r[0], r[1], w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut b)));
        }
        b
    }
    /// Data premultiplied (RGBA) atau satu kanal (R8).
    pub fn write(&self, t: &Tex, d: &[u8], r: Rect) {
        let fmt = if t.fmt == Fmt::R8 { glow::RED } else { glow::RGBA };
        unsafe {
            self.gl.active_texture(glow::TEXTURE0); self.gl.bind_texture(glow::TEXTURE_2D, Some(t.t)); self.gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            self.gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, r[0], r[1], r[2] - r[0], r[3] - r[1], fmt, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(d)));
        }
        t.touch();
    }
    /// Kembalikan state yang dipakai egui.
    pub fn restore(&self) {
        unsafe {
            let gl = &self.gl; gl.bind_framebuffer(glow::FRAMEBUFFER, None); gl.bind_vertex_array(None); gl.use_program(None);
            gl.disable(glow::SCISSOR_TEST); gl.blend_equation(glow::FUNC_ADD); gl.active_texture(glow::TEXTURE0); gl.bind_texture(glow::TEXTURE_2D, None);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4); gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4);
        }
    }
}

// ---------- persegi ----------
pub fn union(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) { (Some(a), Some(b)) => Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]), (a, b) => a.or(b) }
}
pub fn clip(r: Rect, w: i32, h: i32) -> Option<Rect> {
    let q = [r[0].max(0), r[1].max(0), r[2].min(w), r[3].min(h)]; (q[2] > q[0] && q[3] > q[1]).then_some(q)
}
pub fn rectf(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect { [x0.floor() as i32, y0.floor() as i32, x1.ceil() as i32, y1.ceil() as i32] }

// ---------- matriks 3x3 column-major ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct M3(pub [f64; 9]);
impl std::ops::Mul for M3 {
    type Output = M3;
    fn mul(self, b: M3) -> M3 { let a = self.0; let b = b.0; let mut r = [0.0; 9]; for c in 0..3 { for i in 0..3 { r[c * 3 + i] = a[i] * b[c * 3] + a[3 + i] * b[c * 3 + 1] + a[6 + i] * b[c * 3 + 2]; } } M3(r) }
}
impl M3 {
    pub const ID: M3 = M3([1., 0., 0., 0., 1., 0., 0., 0., 1.]);
    pub fn t(x: f64, y: f64) -> M3 { M3([1., 0., 0., 0., 1., 0., x, y, 1.]) }
    pub fn s(x: f64, y: f64) -> M3 { M3([x, 0., 0., 0., y, 0., 0., 0., 1.]) }
    pub fn r(a: f64) -> M3 { let (s, c) = a.sin_cos(); M3([c, s, 0., -s, c, 0., 0., 0., 1.]) }
    pub fn inv(self) -> M3 {
        let [a, b, c, d, e, f, g, h, i] = self.0; let (p, q, r) = (e * i - f * h, c * h - b * i, b * f - c * e);
        let k = 1.0 / (a * p + d * q + g * r);
        M3([p * k, q * k, r * k, (f * g - d * i) * k, (a * i - c * g) * k, (c * d - a * f) * k, (d * h - e * g) * k, (b * g - a * h) * k, (a * e - b * d) * k])
    }
    pub fn ap(self, p: [f64; 2]) -> [f64; 2] { let m = self.0; let w = m[2] * p[0] + m[5] * p[1] + m[8]; [(m[0] * p[0] + m[3] * p[1] + m[6]) / w, (m[1] * p[0] + m[4] * p[1] + m[7]) / w] }
    /// Persegi satuan -> empat titik (kiri-atas, kanan-atas, kanan-bawah, kiri-bawah)
    pub fn quad(p: [[f64; 2]; 4]) -> M3 {
        let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = p;
        let (dx1, dx2, dx3) = (x1 - x2, x3 - x2, x0 - x1 + x2 - x3); let (dy1, dy2, dy3) = (y1 - y2, y3 - y2, y0 - y1 + y2 - y3);
        let den = dx1 * dy2 - dx2 * dy1; let g = (dx3 * dy2 - dx2 * dy3) / den; let h = (dx1 * dy3 - dx3 * dy1) / den;
        M3([x1 - x0 + g * x1, y1 - y0 + g * y1, g, x3 - x0 + h * x3, y3 - y0 + h * y3, h, x0, y0, 1.0])
    }
    pub fn is_translation(self) -> bool { let m = self.0; m[0] == 1. && m[4] == 1. && m[8] == 1. && [1, 2, 3, 5].iter().all(|&i| m[i] == 0.) }
    pub fn f32(self) -> [f32; 9] { self.0.map(|v| v as f32) }
}
