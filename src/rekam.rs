//! Perekam layar kanvas ke MP4 (H.264 + AAC) memakai Media Foundation bawaan Windows.
//! Gambar diambil di kartu grafis dan dibaca tanpa menunggu, lalu dikodekan di thread terpisah supaya menggambar tetap lancar.
//! Media Foundation dimuat saat dibutuhkan saja: Windows edisi N tidak punya, dan aplikasi harus tetap bisa dibuka di sana.
use crate::lang::{tf, tl};
use eframe::glow::{self, HasContext};
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{Interface, Result as Hr, GUID, HRESULT};
use windows::Win32::Media::{Audio::*, MediaFoundation::*};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

/// Pilihan perekam yang disimpan antar sesi.
#[derive(Clone, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct RecOpt { pub mic: bool, pub height: i32, pub fps: u32, pub with_ui: bool, pub dir: Option<PathBuf> }
impl Default for RecOpt { fn default() -> Self { RecOpt { mic: false, height: 1080, fps: 30, with_ui: false, dir: None } } }
impl RecOpt { pub fn size(&self) -> (i32, i32) { let h = self.height.clamp(360, 2160) / 4 * 4; (h * 16 / 9 / 4 * 4, h) } pub fn folder(&self) -> PathBuf { self.dir.clone().unwrap_or_else(|| videos_dir().join("CanvasStudio")) } }

const RATE: i64 = 48000;
const SEC: i64 = 10_000_000;
fn wide(s: &std::ffi::OsStr) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; s.encode_wide().chain([0]).collect() }
fn videos_dir() -> PathBuf { known_dir(&windows_sys::Win32::UI::Shell::FOLDERID_Videos) }
pub fn known_dir(id: &windows_sys::core::GUID) -> PathBuf {
    use windows_sys::Win32::{System::Com::CoTaskMemFree, UI::Shell::SHGetKnownFolderPath}; let mut p = std::ptr::null_mut();
    unsafe { let ok = SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut p) == 0 && !p.is_null(); let d = if ok { let n = (0..).take_while(|&i| *p.add(i) != 0).count(); use std::os::windows::ffi::OsStringExt; PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n))) } else { crate::files::data_dir() }; CoTaskMemFree(p as _); d }
}
/// Nama file berikutnya di folder itu, misalnya `CanvasStudio 2026-12-27 14.30.05.mp4`.
pub fn new_path(dir: &Path) -> PathBuf {
    let t = unsafe { let mut t = std::mem::zeroed(); windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t); t };
    let base = format!("CanvasStudio {:04}-{:02}-{:02} {:02}.{:02}.{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    (1..).map(|n| dir.join(if n == 1 { format!("{base}.mp4") } else { format!("{base} ({n}).mp4") })).find(|p| !p.exists()).unwrap()
}
pub fn clock_text(t: f64) -> String { let s = t.max(0.0) as u64; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) } }

/// Jam rekaman: mulai saat perekam siap, berhenti selama dijeda.
#[derive(Default)] pub struct Clock(Mutex<(Option<Instant>, Duration, Option<Instant>)>);
impl Clock {
    fn start(&self) { self.0.lock().unwrap().0 = Some(Instant::now()); }
    pub fn now(&self) -> Option<f64> { let g = self.0.lock().unwrap(); let end = g.2.unwrap_or_else(Instant::now); g.0.map(|s| end.saturating_duration_since(s).saturating_sub(g.1).as_secs_f64()) }
    pub fn paused(&self) -> bool { self.0.lock().unwrap().2.is_some() }
    pub fn pause(&self, on: bool) { let mut g = self.0.lock().unwrap(); match (on, g.2) { (true, None) if g.0.is_some() => g.2 = Some(Instant::now()), (false, Some(p)) => { g.1 += p.elapsed(); g.2 = None; } _ => {} } }
}

enum Msg { Frame(i64, Vec<u8>), Audio(f64, Vec<i16>), Stop }
pub enum News { Started { note: Option<String> }, Saved(PathBuf), Failed(String) }

pub struct Recorder { pub clock: Arc<Clock>, pub level: Arc<AtomicU32>, pub mic: bool, pub cam: Arc<Mutex<Camera>>, pub ending: bool, tx: mpsc::Sender<Msg>, news: mpsc::Receiver<News>, th: Option<std::thread::JoinHandle<()>> }
impl Recorder {
    pub fn start(o: &RecOpt, path: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel(); let (ntx, news) = mpsc::channel(); let clock = Arc::new(Clock::default()); let level = Arc::new(AtomicU32::new(0)); let queue = Arc::new(AtomicUsize::new(0)); let (w, h) = o.size(); let fps = o.fps.clamp(10, 60) as i64;
        let cam = Arc::new(Mutex::new(Camera { w, h, fps, pad: [0.0; 3], last: -1, gl: None, tx: tx.clone(), queue: queue.clone(), clock: clock.clone(), sent: 0, err: None }));
        let th = { let (mic, c, l, t) = (o.mic, clock.clone(), level.clone(), tx.clone()); std::thread::spawn(move || {
            let job = Job { w: w as u32, h: h as u32, fps, path: path.clone() }; let r = run(&job, mic, rx, t, &c, l, &queue, &ntx);
            let _ = ntx.send(match r { Ok(()) => News::Saved(path), Err(e) => News::Failed(e) });
        }) };
        Recorder { clock, level, mic: o.mic, cam, ending: false, tx, news, th: Some(th) }
    }
    pub fn news(&self) -> Option<News> { self.news.try_recv().ok() }
    /// Minta berhenti; file selesai ditulis di belakang layar dan kabarnya datang lewat `news`.
    pub fn stop(&mut self, gl: &glow::Context) { if !std::mem::replace(&mut self.ending, true) { self.clock.pause(true); if let Ok(mut c) = self.cam.lock() { c.close(gl); } let _ = self.tx.send(Msg::Stop); } }
    pub fn wait(&mut self) { if let Some(t) = self.th.take() { let _ = t.join(); } }
}

// ================= Kamera: gambar layar -> NV12 di kartu grafis =================
use crate::shaders::{FS_NV12, VS_NV12};
/// Hanya disentuh dari thread antarmuka, tempat konteks OpenGL berada.
unsafe impl Send for GlRes {}
struct Slot { buf: glow::Buffer, busy: Option<(glow::Fence, i64)> }
struct GlRes { prog: glow::Program, vao: glow::VertexArray, tex: [glow::Texture; 2], fbo: [glow::Framebuffer; 2], ring: Vec<Slot> }
pub struct Camera { w: i32, h: i32, fps: i64, pub pad: [f32; 3], last: i64, gl: Option<GlRes>, tx: mpsc::Sender<Msg>, queue: Arc<AtomicUsize>, clock: Arc<Clock>, pub sent: usize, pub err: Option<String> }
impl Camera {
    fn setup(&self, gl: &glow::Context) -> Result<GlRes, String> { unsafe {
        let prog = gl.create_program()?; for (k, s) in [(glow::VERTEX_SHADER, VS_NV12), (glow::FRAGMENT_SHADER, FS_NV12)] { let x = gl.create_shader(k)?; gl.shader_source(x, s); gl.compile_shader(x); if !gl.get_shader_compile_status(x) { return Err(gl.get_shader_info_log(x)); } gl.attach_shader(prog, x); gl.delete_shader(x); } gl.link_program(prog); if !gl.get_program_link_status(prog) { return Err(gl.get_program_info_log(prog)); }
        let (hn, bytes) = (self.h * 3 / 2, self.w * self.h * 3 / 2); let make = |f: u32, h: i32| -> Result<_, String> { let t = gl.create_texture()?; gl.bind_texture(glow::TEXTURE_2D, Some(t)); gl.tex_storage_2d(glow::TEXTURE_2D, 1, f, self.w, h); for k in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, glow::NEAREST as i32); } let b = gl.create_framebuffer()?; gl.bind_framebuffer(glow::FRAMEBUFFER, Some(b)); gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0); Ok((t, b)) };
        let (a, b) = (make(glow::RGBA8, self.h)?, make(glow::R8, hn)?); let mut ring = vec![]; for _ in 0..4 { let buf = gl.create_buffer()?; gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(buf)); gl.buffer_data_size(glow::PIXEL_PACK_BUFFER, bytes, glow::STREAM_READ); ring.push(Slot { buf, busy: None }); } gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
        Ok(GlRes { prog, vao: gl.create_vertex_array()?, tex: [a.0, b.0], fbo: [a.1, b.1], ring })
    } }
    /// Detik sampai gambar berikutnya perlu diambil.
    pub fn due_in(&self) -> f32 { self.clock.now().map_or(0.05, |t| ((self.last + 1) as f64 / self.fps as f64 - t).max(0.0) as f32) }
    /// Dipanggil saat egui sedang menggambar. `r` = [kiri, bawah, lebar, tinggi] piksel di layar.
    pub fn shoot(&mut self, gl: &glow::Context, r: [i32; 4]) {
        if self.err.is_some() { return; } if self.gl.is_none() { match self.setup(gl) { Ok(g) => self.gl = Some(g), Err(e) => { self.err = Some(e); return; } } }
        self.collect(gl, false); let Some(t) = self.clock.now() else { return }; let slot = (t * self.fps as f64) as i64; if slot <= self.last || self.clock.paused() || r[2] < 2 || r[3] < 2 || self.queue.load(Relaxed) > 6 { return; }
        let (w, h) = (self.w, self.h); let k = (w as f32 / r[2] as f32).min(h as f32 / r[3] as f32); let (dw, dh) = ((r[2] as f32 * k).round() as i32, (r[3] as f32 * k).round() as i32); let (dx, dy) = ((w - dw) / 2, (h - dh) / 2); let g = self.gl.as_mut().unwrap(); let Some(s) = g.ring.iter_mut().find(|s| s.busy.is_none()) else { return }; self.last = slot;
        unsafe {
            let screen = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING); gl.disable(glow::SCISSOR_TEST); gl.disable(glow::BLEND);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(g.fbo[0])); gl.clear_color(self.pad[0], self.pad[1], self.pad[2], 1.0); gl.clear(glow::COLOR_BUFFER_BIT);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, screen); gl.blit_framebuffer(r[0], r[1], r[0] + r[2], r[1] + r[3], dx, dy, dx + dw, dy + dh, glow::COLOR_BUFFER_BIT, glow::LINEAR);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(g.fbo[1])); gl.viewport(0, 0, w, h * 3 / 2); gl.use_program(Some(g.prog)); gl.active_texture(glow::TEXTURE0); gl.bind_texture(glow::TEXTURE_2D, Some(g.tex[0])); gl.uniform_1_i32(gl.get_uniform_location(g.prog, "uRgb").as_ref(), 0); gl.uniform_2_i32(gl.get_uniform_location(g.prog, "uSize").as_ref(), w, h); gl.bind_vertex_array(Some(g.vao)); gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(s.buf)); gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1); gl.read_pixels(0, 0, w, h * 3 / 2, glow::RED, glow::UNSIGNED_BYTE, glow::PixelPackData::BufferOffset(0)); gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4); gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
            s.busy = gl.fence_sync(glow::SYNC_GPU_COMMANDS_COMPLETE, 0).ok().map(|f| (f, slot)); gl.flush(); gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
        }
    }
    /// Kirim gambar yang sudah selesai dibaca, berurutan. `all`: tunggu semuanya.
    fn collect(&mut self, gl: &glow::Context, all: bool) {
        let bytes = self.w * self.h * 3 / 2; let Some(g) = &mut self.gl else { return };
        while let Some(s) = g.ring.iter_mut().filter(|s| s.busy.is_some()).min_by_key(|s| s.busy.unwrap().1) { unsafe {
            let (f, slot) = s.busy.unwrap(); if gl.client_wait_sync(f, glow::SYNC_FLUSH_COMMANDS_BIT, if all { 500_000_000 } else { 0 }) == glow::TIMEOUT_EXPIRED { break; } gl.delete_sync(f); s.busy = None;
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(s.buf)); let p = gl.map_buffer_range(glow::PIXEL_PACK_BUFFER, 0, bytes, glow::MAP_READ_BIT); if !p.is_null() { let v = std::slice::from_raw_parts(p, bytes as usize).to_vec(); gl.unmap_buffer(glow::PIXEL_PACK_BUFFER); self.queue.fetch_add(1, Relaxed); self.sent += 1; let _ = self.tx.send(Msg::Frame(slot, v)); } gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
        } }
    }
    fn close(&mut self, gl: &glow::Context) { self.collect(gl, true); if let Some(g) = self.gl.take() { unsafe { for s in g.ring { if let Some((f, _)) = s.busy { gl.delete_sync(f); } gl.delete_buffer(s.buf); } for f in g.fbo { gl.delete_framebuffer(f); } for t in g.tex { gl.delete_texture(t); } gl.delete_vertex_array(g.vao); gl.delete_program(g.prog); } } }
}

// ================= Media Foundation =================
type Make = unsafe extern "system" fn(*mut *mut c_void) -> HRESULT;
type MakeN = unsafe extern "system" fn(*mut *mut c_void, u32) -> HRESULT;
type Buffer = unsafe extern "system" fn(u32, *mut *mut c_void) -> HRESULT;
type Writer = unsafe extern "system" fn(*const u16, *mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;
struct Mf { attrs: MakeN, mtype: Make, sample: Make, buffer: Buffer, writer: Writer, shutdown: unsafe extern "system" fn() -> HRESULT }
impl Drop for Mf { fn drop(&mut self) { unsafe { let _ = (self.shutdown)(); } } }
unsafe fn take<T: Interface>(h: HRESULT, p: *mut c_void) -> Hr<T> { h.ok()?; Ok(T::from_raw(p)) }
impl Mf {
    fn load() -> Result<Self, String> { unsafe {
        let none = || tl("Perekam butuh Media Feature Pack. Pasang lewat Pengaturan Windows > Aplikasi > Fitur opsional.").to_string(); let lib = |n: &str| LoadLibraryExW(wide(n.as_ref()).as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32); let (a, b) = (lib("mfplat.dll"), lib("mfreadwrite.dll")); if a.is_null() || b.is_null() { return Err(none()); }
        macro_rules! f { ($l:expr, $n:ident) => { std::mem::transmute(GetProcAddress($l, concat!(stringify!($n), "\0").as_ptr()).ok_or_else(none)?) } }
        let start: unsafe extern "system" fn(u32, u32) -> HRESULT = f!(a, MFStartup); let m = (f!(a, MFCreateAttributes), f!(a, MFCreateMediaType), f!(a, MFCreateSample), f!(a, MFCreateMemoryBuffer), f!(b, MFCreateSinkWriterFromURL), f!(a, MFShutdown));
        start(MF_VERSION, MFSTARTUP_LITE).ok().map_err(|e| e.message())?; Ok(Mf { attrs: m.0, mtype: m.1, sample: m.2, buffer: m.3, writer: m.4, shutdown: m.5 })
    } }
    unsafe fn media(&self, major: GUID, sub: GUID, v: &[(GUID, u32)]) -> Hr<IMFMediaType> { let mut p = std::ptr::null_mut(); let t: IMFMediaType = take((self.mtype)(&mut p), p)?; t.SetGUID(&MF_MT_MAJOR_TYPE, &major)?; t.SetGUID(&MF_MT_SUBTYPE, &sub)?; for (k, n) in v { t.SetUINT32(k, *n)?; } Ok(t) }
    unsafe fn data(&self, d: &[u8]) -> Hr<IMFMediaBuffer> { let mut p = std::ptr::null_mut(); let b: IMFMediaBuffer = take((self.buffer)(d.len() as u32, &mut p), p)?; let mut to = std::ptr::null_mut(); b.Lock(&mut to, None, None)?; std::ptr::copy_nonoverlapping(d.as_ptr(), to, d.len()); b.Unlock()?; b.SetCurrentLength(d.len() as u32)?; Ok(b) }
    unsafe fn write(&self, w: &IMFSinkWriter, stream: u32, b: &IMFMediaBuffer, at: i64, len: i64) -> Hr<()> { let mut p = std::ptr::null_mut(); let s: IMFSample = take((self.sample)(&mut p), p)?; s.AddBuffer(b)?; s.SetSampleTime(at)?; s.SetSampleDuration(len)?; w.WriteSample(stream, &s) }
    /// Penulis MP4 siap pakai: aliran 0 video, aliran 1 suara (bila ada).
    unsafe fn open(&self, j: &Job, audio: bool, hw: bool) -> Hr<IMFSinkWriter> {
        let mut p = std::ptr::null_mut(); let a: IMFAttributes = take((self.attrs)(&mut p, 2), p)?; a.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, hw as u32)?; let mut p = std::ptr::null_mut(); let w: IMFSinkWriter = take((self.writer)(wide(j.path.as_os_str()).as_ptr(), std::ptr::null_mut(), a.as_raw(), &mut p), p)?;
        let rate = (j.w as f64 * j.h as f64 * j.fps as f64 * 0.13) as u32; let common = [(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32), (MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32), (MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32), (MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32), (MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)];
        let shape = |t: &IMFMediaType| -> Hr<()> { t.SetUINT64(&MF_MT_FRAME_SIZE, (j.w as u64) << 32 | j.h as u64)?; t.SetUINT64(&MF_MT_FRAME_RATE, (j.fps as u64) << 32 | 1)?; t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, 1 << 32 | 1) };
        let out = self.media(MFMediaType_Video, MFVideoFormat_H264, &common)?; shape(&out)?; out.SetUINT32(&MF_MT_AVG_BITRATE, rate)?; out.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?; let v = w.AddStream(&out)?;
        let inp = self.media(MFMediaType_Video, MFVideoFormat_NV12, &common)?; shape(&inp)?; inp.SetUINT32(&MF_MT_DEFAULT_STRIDE, j.w)?; w.SetInputMediaType(v, &inp, None)?;
        if audio { let base = [(MF_MT_AUDIO_NUM_CHANNELS, 2), (MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE as u32), (MF_MT_AUDIO_BITS_PER_SAMPLE, 16)]; let o = self.media(MFMediaType_Audio, MFAudioFormat_AAC, &base)?; o.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 20000)?; let s = w.AddStream(&o)?; let i = self.media(MFMediaType_Audio, MFAudioFormat_PCM, &base)?; i.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 4)?; i.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, RATE as u32 * 4)?; w.SetInputMediaType(s, &i, None)?; }
        w.BeginWriting()?; Ok(w)
    }
}

struct Job { w: u32, h: u32, fps: i64, path: PathBuf }
struct Track<'a> { mf: &'a Mf, w: IMFSinkWriter, fps: i64, next: i64, last: Option<IMFMediaBuffer>, pos: i64 }
impl Track<'_> {
    /// Ulangi gambar terakhir sampai tepat sebelum `slot`, supaya kecepatan gambar tetap.
    fn hold(&mut self, slot: i64) -> Hr<()> {
        let Some(b) = self.last.clone() else { return Ok(()) }; let at = |s: i64| s * SEC / self.fps; let late = slot - self.next > self.fps * 2; // pengode tertinggal: lebih baik satu gambar panjang
        while self.next < slot { let to = if late { slot } else { self.next + 1 }; unsafe { self.mf.write(&self.w, 0, &b, at(self.next), at(to) - at(self.next))?; } self.next = to; } Ok(())
    }
    fn frame(&mut self, slot: i64, d: &[u8]) -> Hr<()> { self.hold(slot)?; self.last = Some(unsafe { self.mf.data(d)? }); self.hold(slot + 1) }
    fn sound(&mut self, d: &[i16]) -> Hr<()> { let n = d.len() as i64 / 2; if n == 0 { return Ok(()); } unsafe { let b = self.mf.data(std::slice::from_raw_parts(d.as_ptr() as *const u8, d.len() * 2))?; self.mf.write(&self.w, 1, &b, self.pos * SEC / RATE, n * SEC / RATE)?; } self.pos += n; Ok(()) }
    fn silence(&mut self, to: i64) -> Hr<()> { while self.pos < to { let n = (to - self.pos).min(RATE / 10); self.sound(&vec![0; n as usize * 2])?; } Ok(()) }
}

#[allow(clippy::too_many_arguments)]
fn run(j: &Job, mic: bool, rx: mpsc::Receiver<Msg>, tx: mpsc::Sender<Msg>, clock: &Arc<Clock>, level: Arc<AtomicU32>, queue: &AtomicUsize, news: &mpsc::Sender<News>) -> Result<(), String> {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } let es = |e: windows::core::Error| e.message(); let mf = Mf::load()?; if let Some(d) = j.path.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    let stop = Arc::new(AtomicBool::new(false)); let mut note = None; let mut ear = None;
    if mic { let (s, r) = mpsc::channel(); let (c, q) = (clock.clone(), stop.clone()); let h = std::thread::spawn(move || listen(tx, &c, &level, &q, s)); match r.recv_timeout(Duration::from_secs(4)).unwrap_or_else(|_| Err(tl("Mikrofon tidak merespons.").into())) { Ok(()) => ear = Some(h), Err(e) => { stop.store(true, Relaxed); note = Some(e); } } } else { drop(tx); }
    let audio = ear.is_some(); let w = unsafe { mf.open(j, audio, true).or_else(|_| mf.open(j, audio, false)) }.map_err(es)?; let mut t = Track { mf: &mf, w, fps: j.fps, next: 0, last: None, pos: 0 }; clock.start(); let _ = news.send(News::Started { note });
    let r = (|| { loop {
        let m = rx.recv_timeout(Duration::from_millis(100)); let now = clock.now().unwrap_or(0.0);
        match m {
            Ok(Msg::Frame(s, d)) => { queue.fetch_sub(1, Relaxed); if s >= t.next { t.frame(s, &d)?; } else { t.last = Some(unsafe { mf.data(&d)? }); } }
            Ok(Msg::Audio(end, d)) => if audio { let from = (end * RATE as f64) as i64 - d.len() as i64 / 2; if from > t.pos + RATE / 10 { t.silence(from)?; } if from > t.pos - RATE / 2 { t.sound(&d)?; } },
            Ok(Msg::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => { t.hold((now * j.fps as f64).ceil() as i64)?; if audio { t.silence((now * RATE as f64) as i64)?; } break; }
            Err(_) => {}
        }
        t.hold((now * j.fps as f64) as i64 - j.fps / 2)?; if audio { let lag = (now * RATE as f64) as i64 - RATE / 2; if lag > t.pos { t.silence(lag)?; } } // jendela diam atau mikrofon dicabut: rekaman tetap jalan
    } Hr::Ok(()) })();
    stop.store(true, Relaxed); if let Some(h) = ear { let _ = h.join(); }
    if t.next == 0 { drop(t); let _ = std::fs::remove_file(&j.path); return Err(tl("Rekaman kosong, jadi tidak disimpan.").into()); } let f = unsafe { t.w.Finalize() }; r.and(f).map_err(es)
}

/// Thread mikrofon: Windows yang mengubah format apa pun menjadi 48 kHz stereo 16-bit.
fn listen(tx: mpsc::Sender<Msg>, clock: &Clock, level: &AtomicU32, stop: &AtomicBool, ready: mpsc::Sender<Result<(), String>>) {
    let open = || -> Hr<(IAudioClient, IAudioCaptureClient)> { unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?; let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?; let c: IAudioClient = e.GetDefaultAudioEndpoint(eCapture, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 2, nSamplesPerSec: RATE as u32, nAvgBytesPerSec: RATE as u32 * 4, nBlockAlign: 4, wBitsPerSample: 16, cbSize: 0 }; c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, SEC, 0, &f, None)?; let g = c.GetService()?; c.Start()?; Ok((c, g))
    } };
    let (c, g) = match open() { Ok(x) => x, Err(e) => { let _ = ready.send(Err(match e.code().0 as u32 { 0x8007_0005 => tl("Windows memblokir mikrofon. Izinkan di Pengaturan Windows > Privasi & keamanan > Mikrofon.").into(), 0x8007_0490 => tl("Mikrofon tidak ditemukan.").into(), _ => tf("Mikrofon tidak bisa dipakai: {0}", &[&e.message()]) })); return; } }; let _ = ready.send(Ok(()));
    let read = || -> Hr<Vec<i16>> { let mut v = vec![]; unsafe { while g.GetNextPacketSize()? > 0 { let (mut p, mut n, mut fl) = (std::ptr::null_mut(), 0, 0); g.GetBuffer(&mut p, &mut n, &mut fl, None, None)?; let k = n as usize * 2; if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null() { v.resize(v.len() + k, 0); } else { v.extend_from_slice(std::slice::from_raw_parts(p as *const i16, k)); } g.ReleaseBuffer(n)?; } } Ok(v) };
    while !stop.load(Relaxed) { std::thread::sleep(Duration::from_millis(10)); let Ok(v) = read() else { break }; if v.is_empty() { continue; } let peak = v.iter().map(|x| x.unsigned_abs()).max().unwrap() as f32 / 32768.0; let old = f32::from_bits(level.load(Relaxed)); level.store(peak.max(old * 0.93).to_bits(), Relaxed); if let (Some(t), false) = (clock.now(), clock.paused()) { if tx.send(Msg::Audio(t, v)).is_err() { break; } } }
    level.store(0, Relaxed); unsafe { let _ = c.Stop(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn nv12(w: usize, h: usize, y: u8, u: u8, v: u8) -> Vec<u8> { let mut d = vec![y; w * h]; for _ in 0..w * h / 4 { d.extend([u, v]); } d }
    #[test] fn jam_berhenti_saat_jeda() { let c = Clock::default(); assert!(c.now().is_none()); c.pause(true); assert!(!c.paused()); c.start(); c.pause(true); let a = c.now().unwrap(); std::thread::sleep(Duration::from_millis(60)); assert_eq!(c.now().unwrap(), a); c.pause(false); std::thread::sleep(Duration::from_millis(20)); let b = c.now().unwrap() - a; assert!((0.015..0.055).contains(&b), "{b}"); }
    #[test] fn teks_waktu() { assert_eq!(clock_text(65.9), "01:05"); assert_eq!(clock_text(3725.0), "1:02:05"); }
    #[test] fn ukuran_video() { for (h, w) in [(720, 1280), (1080, 1920), (1440, 2560)] { assert_eq!(RecOpt { height: h, ..Default::default() }.size(), (w, h)); } }
    /// Rekam tanpa jendela: tiga warna, satu di antaranya terlambat datang, lalu baca lagi hasilnya dengan pembaca bawaan Windows.
    #[test] fn mp4_utuh_dan_warnanya_benar() {
        let p = std::env::temp_dir().join(format!("canvasstudio-uji-{}.mp4", std::process::id())); let o = RecOpt { height: 360, ..Default::default() }; let (w, h) = o.size(); let (wu, hu) = (w as usize, h as usize); let mut r = Recorder::start(&o, p.clone()); while r.clock.now().is_none() { match r.news() { Some(News::Failed(e)) => panic!("{e}"), _ => std::thread::sleep(Duration::from_millis(5)) } }
        for (s, c) in [(0, (235, 128, 128)), (10, (63, 102, 240)), (20, (32, 240, 118))] { while r.clock.now().unwrap() * 30.0 < s as f64 { std::thread::sleep(Duration::from_millis(2)); } r.tx.send(Msg::Frame(s, nv12(wu, hu, c.0, c.1, c.2))).unwrap(); }
        std::thread::sleep(Duration::from_millis(1200)); r.clock.pause(true); let len = r.clock.now().unwrap(); r.tx.send(Msg::Stop).unwrap(); r.wait(); let mut done = false; while let Some(n) = r.news() { match n { News::Saved(_) => done = true, News::Failed(e) => panic!("{e}"), _ => {} } } assert!(done);
        let v = read(&p); let _ = std::fs::remove_file(&p); assert!((v.len() as f64 - len * 30.0).abs() <= 2.0, "{} gambar untuk {len} dtk", v.len()); assert!(v.windows(2).all(|x| (x[1].0 - x[0].0 - SEC / 30).abs() < 2000), "jarak gambar tidak rata");
        for (i, c) in [(5, [235, 128, 128]), (15, [63, 102, 240]), (30, [32, 240, 118])] { assert!((0..3).all(|k| (v[i].1[k] as i32 - c[k]).abs() <= 3), "gambar {i}: {:?} harusnya {c:?}", v[i].1); }
    }
    fn read(p: &Path) -> Vec<(i64, [u8; 3])> { unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let mf = Mf::load().unwrap(); let lib = LoadLibraryExW(wide("mfreadwrite.dll".as_ref()).as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32); let f: unsafe extern "system" fn(*const u16, *mut c_void, *mut *mut c_void) -> HRESULT = std::mem::transmute(GetProcAddress(lib, c"MFCreateSourceReaderFromURL".as_ptr() as _).unwrap()); let mut q = std::ptr::null_mut(); let r: IMFSourceReader = take(f(wide(p.as_os_str()).as_ptr(), std::ptr::null_mut(), &mut q), q).unwrap();
        r.SetCurrentMediaType(0, None, &mf.media(MFMediaType_Video, MFVideoFormat_NV12, &[]).unwrap()).unwrap(); let size = r.GetCurrentMediaType(0).unwrap().GetUINT64(&MF_MT_FRAME_SIZE).unwrap(); let (w, mut out) = ((size >> 32) as usize, vec![]);
        loop { let (mut fl, mut t, mut s) = (0, 0, None); r.ReadSample(0, 0, None, Some(&mut fl), Some(&mut t), Some(&mut s)).unwrap(); if let Some(s) = s { let b = s.ConvertToContiguousBuffer().unwrap(); let (mut d, mut n) = (std::ptr::null_mut(), 0); b.Lock(&mut d, None, Some(&mut n)).unwrap(); let x = std::slice::from_raw_parts(d, n as usize); let rows = n as usize / w * 2 / 3; let c = w * rows + rows / 4 * w + w / 2; out.push((t, [x[w * 100 + 100], x[c], x[c + 1]])); b.Unlock().unwrap(); } if fl & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 { break; } } out
    } }
}
