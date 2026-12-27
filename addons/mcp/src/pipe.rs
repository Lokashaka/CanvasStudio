//! Connection to a running CanvasStudio through its local named pipe.
use serde_json::{json, Value};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::time::Duration;

const NOT_RUNNING: &str = "CanvasStudio cannot be reached. Ask the user to open CanvasStudio, then choose Add-ons > Manage add-ons and turn on \"Let programs on this computer connect\". Then try again.";
/// Lets the pipe server see who connects, but not act as that user.
const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;
const ERROR_PIPE_BUSY: i32 = 231;

#[link(name = "advapi32")]
extern "system" {
    fn GetUserNameW(buffer: *mut u16, size: *mut u32) -> i32;
}
fn pipe_name() -> String {
    if let Ok(name) = std::env::var("CANVASSTUDIO_PIPE") {
        return name;
    }
    let mut buffer = [0u16; 257];
    let mut size = buffer.len() as u32;
    // SAFETY: the buffer and its length belong together, and Windows writes at most `size` units.
    let ok = unsafe { GetUserNameW(buffer.as_mut_ptr(), &mut size) } != 0;
    let user = if ok { String::from_utf16_lossy(&buffer[..(size as usize).saturating_sub(1)]) } else { "user".into() };
    format!(r"\\.\pipe\CanvasStudio-{user}")
}

#[derive(Default)]
pub struct Studio {
    link: Option<BufReader<File>>,
    next: u64,
}
impl Studio {
    /// Runs one command in CanvasStudio. The first call waits until the user has allowed the connection.
    pub fn call(&mut self, who: &str, call: &str, args: Value) -> Result<Value, String> {
        self.next += 1;
        let line = json!({ "id": self.next, "call": call, "args": args }).to_string() + "\n";
        // CanvasStudio may have been restarted since the last call. Nothing has run yet when sending fails, so one retry is safe.
        let sent = self.link.as_mut().is_some_and(|l| l.get_mut().write_all(line.as_bytes()).is_ok());
        if !sent {
            self.link = None;
            let mut link = connect(who)?;
            link.get_mut().write_all(line.as_bytes()).map_err(|_| NOT_RUNNING.to_string())?;
            self.link = Some(link);
        }
        let Some(reply) = self.link.as_mut().and_then(read) else {
            self.link = None;
            return Err("CanvasStudio closed the connection before it answered. The user may have closed the app or pressed Disconnect.".into());
        };
        match reply.get("error") {
            Some(e) => Err(e.as_str().unwrap_or("Unknown error.").into()),
            None => Ok(reply.get("result").cloned().unwrap_or(Value::Null)),
        }
    }
}
fn read(link: &mut BufReader<File>) -> Option<Value> {
    let mut line = String::new();
    match link.read_line(&mut line) {
        Ok(n) if n > 0 => serde_json::from_str(&line).ok(),
        _ => None,
    }
}
fn connect(who: &str) -> Result<BufReader<File>, String> {
    let name = pipe_name();
    let mut tries = 0;
    let file = loop {
        match OpenOptions::new().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION).open(&name) {
            Ok(f) => break f,
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) && tries < 40 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => return Err(NOT_RUNNING.into()),
        }
    };
    let mut link = BufReader::new(file);
    let hello = json!({ "hello": who }).to_string() + "\n";
    link.get_mut().write_all(hello.as_bytes()).map_err(|_| NOT_RUNNING.to_string())?;
    let reply = read(&mut link).ok_or("CanvasStudio closed the connection. Ask the user to allow it in the CanvasStudio window, then try again.")?;
    match reply.get("error").and_then(|e| e.as_str()) {
        Some(e) => Err(e.into()),
        None => Ok(link),
    }
}
