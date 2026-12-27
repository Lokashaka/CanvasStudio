//! Sambungan untuk program luar di komputer yang sama lewat named pipe Windows. Mati secara bawaan, menolak komputer lain, dan setiap program menunggu izin pengguna.
//! Protokol: satu JSON per baris. Pertama `{"hello": "Nama program"}`, lalu `{"id": 1, "call": "rect", "args": {…}}`.
use crate::api::{short, Res, API};
use crate::lang::tl;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::sync::Arc;
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_PIPE_CONNECTED, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows_sys::Win32::System::Pipes::*;

pub enum Ev { Hello { id: u32, name: String, exe: String, cut: Arc<AtomicBool>, reply: SyncSender<Res> }, Call { id: u32, name: String, args: Value, reply: SyncSender<Res> }, Bye(u32) }
pub struct Link { stop: Arc<AtomicBool>, pub rx: Receiver<Ev> }
const MAX: usize = 8 << 20; const CLIENTS: u32 = 8;

pub fn pipe_name() -> String { if let Ok(n) = std::env::var("CANVASSTUDIO_PIPE") { return n; } let mut b = [0u16; 257]; let mut n = 257; let ok = unsafe { windows_sys::Win32::System::WindowsProgramming::GetUserNameW(b.as_mut_ptr(), &mut n) } != 0; format!(r"\\.\pipe\CanvasStudio-{}", if ok { String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)]) } else { "user".into() }) }
fn create(first: bool) -> HANDLE { let n: Vec<u16> = pipe_name().encode_utf16().chain([0]).collect(); unsafe { CreateNamedPipeW(n.as_ptr(), PIPE_ACCESS_DUPLEX | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 }, PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, CLIENTS + 1, 1 << 16, 1 << 16, 0, std::ptr::null()) } }
/// Lokasi program di ujung sambungan, menurut Windows (bukan menurut program itu sendiri).
fn exe_of(h: HANDLE) -> String {
    use windows_sys::Win32::System::Threading::*; let mut pid = 0; unsafe { if GetNamedPipeClientProcessId(h, &mut pid) == 0 { return String::new(); } let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid); if p.is_null() { return String::new(); } let mut b = vec![0u16; 4096]; let mut n = 4096; let ok = QueryFullProcessImageNameW(p, 0, b.as_mut_ptr(), &mut n) != 0; CloseHandle(p); if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() } }
}
impl Link {
    pub fn start(wake: impl Fn() + Send + Sync + 'static) -> Result<Link, String> {
        let first = create(true); if first == INVALID_HANDLE_VALUE { return Err(tl("Sambungan sedang dipakai jendela CanvasStudio yang lain.").into()); }
        let (tx, rx) = std::sync::mpsc::channel(); let stop = Arc::new(AtomicBool::new(false)); let s = stop.clone(); let first = first as usize; let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(wake);
        std::thread::spawn(move || { let mut h = first as HANDLE; let mut id = 0; loop {
            let ok = unsafe { ConnectNamedPipe(h, std::ptr::null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED }; if s.load(Relaxed) { unsafe { CloseHandle(h); } return; }
            if ok { id += 1; let (tx, s, w, n, p) = (tx.clone(), s.clone(), wake.clone(), id, h as usize); std::thread::spawn(move || { serve(p as HANDLE, n, &tx, s, &*w); let _ = tx.send(Ev::Bye(n)); w(); }); } else { unsafe { CloseHandle(h); } }
            loop { h = create(false); if h != INVALID_HANDLE_VALUE { break; } if s.load(Relaxed) { return; } std::thread::sleep(Duration::from_millis(200)); }
        } });
        Ok(Link { stop, rx })
    }
}
impl Drop for Link { fn drop(&mut self) { self.stop.store(true, Relaxed); let _ = std::fs::OpenOptions::new().read(true).write(true).open(pipe_name()); } }

fn serve(h: HANDLE, id: u32, tx: &Sender<Ev>, stop: Arc<AtomicBool>, wake: &dyn Fn()) {
    let mut f = unsafe { std::fs::File::from_raw_handle(h) }; let cut = Arc::new(AtomicBool::new(false)); let mut buf: Vec<u8> = vec![]; let mut ready = false; let mut quiet = 0u32;
    // Jumlah byte yang menunggu; None = ujung sana sudah menutup, atau sambungan diputus dari sini.
    let waiting = |f: &std::fs::File| -> Option<u32> { let mut n = 0; (!stop.load(Relaxed) && !cut.load(Relaxed) && unsafe { PeekNamedPipe(f.as_raw_handle() as HANDLE, std::ptr::null_mut(), 0, std::ptr::null_mut(), &mut n, std::ptr::null_mut()) } != 0).then_some(n) };
    loop {
        while let Some(i) = buf.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = buf.drain(..=i).collect(); if line.iter().all(|b| b.is_ascii_whitespace()) { continue; } let v: Value = serde_json::from_slice(&line).unwrap_or(Value::Null); let (rtx, rrx) = sync_channel(1); let n = v.get("id").cloned().unwrap_or(Value::Null);
            let ev = if !ready { match v.get("hello").and_then(|h| h.as_str()) { Some(h) => Ev::Hello { id, name: short(h).chars().take(40).collect(), exe: exe_of(f.as_raw_handle() as HANDLE), cut: cut.clone(), reply: rtx }, None => { let _ = writeln!(f, "{}", json!({ "error": "Start with {\"hello\": \"Your program\"}." })); return; } } }
                else { match v.get("call").and_then(|c| c.as_str()) { Some(c) => Ev::Call { id, name: c.into(), args: v.get("args").cloned().unwrap_or(Value::Null), reply: rtx }, None => { if writeln!(f, "{}", json!({ "id": n, "error": "Send one JSON object per line: {\"id\": 1, \"call\": \"canvas\", \"args\": {}}." })).is_err() { return; } continue; } } };
            if tx.send(ev).is_err() { return; } wake(); let r = loop { match rrx.recv_timeout(Duration::from_millis(100)) { Ok(r) => break r, Err(RecvTimeoutError::Disconnected) => return, Err(_) => if waiting(&f).is_none() { return; } } };
            let out = match (ready, r) { (false, Ok(_)) => { ready = true; json!({ "ok": true, "app": "CanvasStudio", "version": env!("CARGO_PKG_VERSION"), "api": API }) } (false, Err(e)) => { let _ = writeln!(f, "{}", json!({ "error": e })); let _ = f.flush(); std::thread::sleep(Duration::from_millis(200)); return; } (_, Ok(v)) => json!({ "id": n, "result": v }), (_, Err(e)) => json!({ "id": n, "error": e }) };
            if f.write_all((out.to_string() + "\n").as_bytes()).is_err() { return; } quiet = 0;
        }
        match waiting(&f) { None => return, Some(0) => { quiet = quiet.saturating_add(1); std::thread::sleep(Duration::from_millis(if quiet < 200 { 5 } else { 40 })); } Some(n) => { quiet = 0; let mut b = vec![0; n.min(1 << 16) as usize]; match f.read(&mut b) { Ok(0) | Err(_) => return, Ok(k) => buf.extend_from_slice(&b[..k]) } if buf.len() > MAX { let _ = writeln!(f, "{}", json!({ "error": "The message is larger than 8 MB." })); return; } } }
    }
}
