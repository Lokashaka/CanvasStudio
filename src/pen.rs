//! Membaca pen langsung dari Windows Ink (WM_POINTER): tekanan, penghapus, tombol samping, hover, dan riwayat titik.
use std::sync::Mutex;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
use windows_sys::Win32::UI::Input::Pointer::*;
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug)]
pub struct Sample { pub x: f32, pub y: f32, pub pressure: f32, pub contact: bool, pub eraser: bool, pub barrel: bool, pub in_range: bool, pub ms: u32 }
static QUEUE: Mutex<Vec<Sample>> = Mutex::new(Vec::new());
pub fn drain() -> Vec<Sample> { std::mem::take(&mut QUEUE.lock().unwrap()) }

pub fn install(hwnd: isize) { #[cfg(feature = "selftest")] uji::HWND_APP.store(hwnd, std::sync::atomic::Ordering::Relaxed); unsafe { SetWindowSubclass(hwnd as HWND, Some(hook), 0xD5, 0); } }

unsafe extern "system" fn hook(h: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    if matches!(msg, WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP) { read(h, (w & 0xffff) as u32); }
    DefSubclassProc(h, msg, w, l)
}
unsafe fn read(h: HWND, id: u32) {
    let mut kind = 0; if GetPointerType(id, &mut kind) == 0 || kind != PT_PEN { return; }
    let mut n = 0u32; if GetPointerPenInfoHistory(id, &mut n, std::ptr::null_mut()) == 0 || n == 0 { return; }
    let mut v: Vec<POINTER_PEN_INFO> = vec![std::mem::zeroed(); n as usize]; if GetPointerPenInfoHistory(id, &mut n, v.as_mut_ptr()) == 0 { return; } v.truncate(n as usize);
    let (mut dev, mut dis): (RECT, RECT) = (std::mem::zeroed(), std::mem::zeroed()); let precise = GetPointerDeviceRects(v[0].pointerInfo.sourceDevice, &mut dev, &mut dis) != 0 && dev.right > dev.left && dev.bottom > dev.top;
    let mut org = POINT { x: 0, y: 0 }; ScreenToClient(h, &mut org);
    let mut q = QUEUE.lock().unwrap();
    for p in v.iter().rev() {   // riwayat datang dari yang terbaru
        let i = &p.pointerInfo; let raw = i.ptHimetricLocationRaw;
        let (x, y) = if precise { (dis.left as f64 + (raw.x - dev.left) as f64 * (dis.right - dis.left) as f64 / (dev.right - dev.left) as f64, dis.top as f64 + (raw.y - dev.top) as f64 * (dis.bottom - dis.top) as f64 / (dev.bottom - dev.top) as f64) } else { (i.ptPixelLocationRaw.x as f64, i.ptPixelLocationRaw.y as f64) };
        let has = p.penMask & PEN_MASK_PRESSURE != 0;
        q.push(Sample { x: (x + org.x as f64) as f32, y: (y + org.y as f64) as f32, pressure: if has { p.pressure as f32 / 1024.0 } else { 1.0 }, contact: i.pointerFlags & POINTER_FLAG_INCONTACT != 0, eraser: p.penFlags & (PEN_FLAG_ERASER | PEN_FLAG_INVERTED) != 0, barrel: p.penFlags & PEN_FLAG_BARREL != 0, in_range: i.pointerFlags & POINTER_FLAG_INRANGE != 0, ms: i.dwTime });
    }
}
#[cfg(feature = "selftest")] pub fn inject(s: Sample) { QUEUE.lock().unwrap().push(s); }

/// Pen sintetis dari Windows sendiri, supaya jalur WM_POINTER asli ikut teruji.
#[cfg(feature = "selftest")] pub mod uji {
    use super::*; use std::sync::atomic::{AtomicIsize, Ordering}; use windows_sys::Win32::Graphics::Gdi::ClientToScreen; use windows_sys::Win32::UI::Controls::*;
    pub static HWND_APP: AtomicIsize = AtomicIsize::new(0); static DEV: AtomicIsize = AtomicIsize::new(0);
    pub fn close() { unsafe { PostMessageW(HWND_APP.load(Ordering::Relaxed) as HWND, WM_CLOSE, 0, 0); } }
    /// x, y piksel klien. Hanya dikirim bila titik itu milik jendela uji.
    pub fn send(x: f32, y: f32, pressure: f32, flags: u32) -> Result<(), String> { unsafe {
        let h = HWND_APP.load(Ordering::Relaxed) as HWND; let mut p = POINT { x: x.round() as i32, y: y.round() as i32 }; ClientToScreen(h, &mut p); if GetAncestor(WindowFromPoint(p), GA_ROOT) != h { return Err("jendela uji tertutup jendela lain".into()); }
        if DEV.load(Ordering::Relaxed) == 0 { DEV.store(CreateSyntheticPointerDevice(PT_PEN, 1, POINTER_FEEDBACK_NONE) as isize, Ordering::Relaxed); }
        let mut i: POINTER_TYPE_INFO = std::mem::zeroed(); i.r#type = PT_PEN; let mut n: POINTER_PEN_INFO = std::mem::zeroed(); n.pointerInfo.pointerType = PT_PEN; n.pointerInfo.pointerId = 1; n.pointerInfo.ptPixelLocation = p; n.pointerInfo.pointerFlags = flags; n.penMask = PEN_MASK_PRESSURE; n.pressure = (pressure * 1024.0) as u32; i.Anonymous.penInfo = n;
        if InjectSyntheticPointerInput(DEV.load(Ordering::Relaxed) as _, &i, 1) == 0 { return Err(format!("galat Windows {}", windows_sys::Win32::Foundation::GetLastError())); } Ok(()) } }
    pub const HOVER: u32 = POINTER_FLAG_INRANGE | POINTER_FLAG_UPDATE; pub const DOWN: u32 = POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT | POINTER_FLAG_DOWN; pub const MOVE: u32 = POINTER_FLAG_INRANGE | POINTER_FLAG_INCONTACT | POINTER_FLAG_UPDATE; pub const UP: u32 = POINTER_FLAG_INRANGE | POINTER_FLAG_UP;
}
