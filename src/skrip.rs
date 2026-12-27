//! Skrip Rhai milik add-on, dijalankan di utas sendiri. Skrip hanya bisa memanggil perintah di `api.rs`: tidak ada akses file, internet, maupun program lain.
use crate::api::{Res, CMDS};
use rhai::{Dynamic, Engine, EvalAltResult, Map, Scope};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{sync_channel, Receiver, Sender, SyncSender};
use std::sync::{Arc, Mutex};

pub enum Msg { Call(&'static str, Value, SyncSender<Res>), Done(Res) }
pub type Log = Arc<Mutex<Vec<String>>>;
type Ret = Result<Dynamic, Box<EvalAltResult>>;

fn to_json(d: &Dynamic, depth: u8) -> Res {
    if depth > 24 { return Err("The value is nested too deeply.".into()); } if d.is_unit() { return Ok(Value::Null); } if let Ok(v) = d.as_bool() { return Ok(v.into()); } if let Ok(v) = d.as_int() { return Ok(v.into()); }
    if let Ok(v) = d.as_float() { return serde_json::Number::from_f64(v).map(Value::Number).ok_or_else(|| "A number is not finite. Check for a division by zero.".into()); } if d.is_string() || d.is_char() { return Ok(d.to_string().into()); }
    if let Some(l) = d.read_lock::<rhai::Array>() { return l.iter().map(|x| to_json(x, depth + 1)).collect::<Res<Vec<_>>>().map(Value::Array); } if let Some(m) = d.read_lock::<Map>() { return m.iter().map(|(k, x)| Ok((k.to_string(), to_json(x, depth + 1)?))).collect::<Res<serde_json::Map<_, _>>>().map(Value::Object); }
    Err(format!("A {} cannot be used here.", d.type_name()))
}
fn from_json(v: Value) -> Dynamic { match v { Value::Null => Dynamic::UNIT, Value::Bool(b) => b.into(), Value::Number(n) => n.as_i64().map(Dynamic::from).unwrap_or_else(|| Dynamic::from(n.as_f64().unwrap_or(0.0))), Value::String(s) => s.into(), Value::Array(l) => l.into_iter().map(from_json).collect::<rhai::Array>().into(), Value::Object(m) => m.into_iter().map(|(k, v)| (k.into(), from_json(v))).collect::<Map>().into() } }
fn hex(c: [f64; 3]) -> String { let k = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8; format!("#{:02X}{:02X}{:02X}", k(c[0]), k(c[1]), k(c[2])) }

fn engine(tx: Sender<Msg>, stop: Arc<AtomicBool>, log: Log) -> Engine {
    let mut e = Engine::new(); e.set_max_call_levels(48).set_max_expr_depths(64, 48).set_max_string_size(4 << 20).set_max_array_size(100_000).set_max_map_size(10_000).set_max_variables(500).set_max_functions(300).disable_symbol("eval");
    let s = stop.clone(); e.on_progress(move |_| s.load(Relaxed).then(|| "Stopped.".into()));
    let l = log.clone(); let add = move |t: &str| { let mut l = l.lock().unwrap(); if l.len() < 500 { l.push(t.chars().take(1000).collect()); } }; let a2 = add.clone(); e.on_print(add); e.on_debug(move |t, _, p| a2(&format!("{p:?} {t}")));
    for (name, _, _) in CMDS {
        let tx = tx.clone(); let call = move |m: Value| -> Ret { let (rtx, rrx) = sync_channel(1); let gone = |_| -> Box<EvalAltResult> { "Stopped.".into() }; tx.send(Msg::Call(name, m, rtx)).map_err(|_| gone(()))?; rrx.recv().map_err(|_| gone(()))?.map(from_json).map_err(|e| e.into()) };
        let c2 = call.clone(); e.register_fn(*name, move || c2(Value::Null)); e.register_fn(*name, move |m: Map| -> Ret { call(to_json(&m.into(), 0).map_err(Box::<EvalAltResult>::from)?) });
    }
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64) | 1; let r = Arc::new(Mutex::new(seed)); let next = move || { let mut s = r.lock().unwrap(); *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; (*s >> 11) as f64 / (1u64 << 53) as f64 };
    let f = |d: &Dynamic| d.as_float().or_else(|_| d.as_int().map(|v| v as f64)).map_err(|_| -> Box<EvalAltResult> { "This needs a number.".into() });
    let n = next.clone(); e.register_fn("rand", move || n()); e.register_fn("rand", move |a: Dynamic, b: Dynamic| -> Result<f64, Box<EvalAltResult>> { let (a, b) = (f(&a)?, f(&b)?); Ok(a + (b - a) * next()) });
    e.register_fn("hsv", move |h: Dynamic, s: Dynamic, v: Dynamic| -> Result<String, Box<EvalAltResult>> { let c = crate::widgets::hsv2rgb([f(&h)?.rem_euclid(1.0) as f32, f(&s)?.clamp(0.0, 1.0) as f32, f(&v)?.clamp(0.0, 1.0) as f32]); Ok(hex(c.map(|v| v as f64))) });
    e.register_fn("mix", move |a: &str, b: &str, t: Dynamic| -> Result<String, Box<EvalAltResult>> { let p = |s: &str| crate::app::parse_hex(s).ok_or_else(|| -> Box<EvalAltResult> { format!("mix: \"{s}\" is not a color like \"#ff8800\".").into() }); let (a, b, t) = (p(a)?, p(b)?, f(&t)?); Ok(hex([0, 1, 2].map(|i| a[i] as f64 + (b[i] - a[i]) as f64 * t))) });
    // Bilangan bulat juga boleh dipakai di fungsi matematika.
    e.register_fn("sin", |v: i64| (v as f64).sin()); e.register_fn("cos", |v: i64| (v as f64).cos()); e.register_fn("tan", |v: i64| (v as f64).tan()); e.register_fn("sqrt", |v: i64| (v as f64).sqrt()); e.register_fn("floor", |v: i64| v as f64); e.register_fn("round", |v: i64| v as f64);
    e
}
/// Jalankan `code`. Dengan `call`, fungsi itu dipanggil dengan isian pengguna; tanpa `call`, nilai terakhir skrip jadi hasilnya.
pub fn start(code: String, call: Option<(String, Value)>, stop: Arc<AtomicBool>, log: Log, wake: impl Fn() + Send + 'static) -> Receiver<Msg> {
    let (tx, rx) = std::sync::mpsc::channel(); let t2 = tx.clone();
    let r = std::thread::Builder::new().name("addon".into()).stack_size(64 << 20).spawn(move || {
        let run = || -> Res {
            let e = engine(tx.clone(), stop, log); let ast = e.compile(&code).map_err(|e| e.to_string())?; let mut sc = Scope::new();
            let d: Dynamic = match call { None => e.eval_ast_with_scope(&mut sc, &ast).map_err(|e| e.to_string())?, Some((f, v)) => { let n = ast.iter_functions().filter(|x| x.name == f).map(|x| x.params.len()).min().ok_or_else(|| format!("main.rhai has no function called {f}."))?; let v = from_json(v); match n { 0 => e.call_fn(&mut sc, &ast, &f, ()), 1 => e.call_fn(&mut sc, &ast, &f, (v,)), _ => return Err(format!("{f} may only take one parameter.")) }.map_err(|e| e.to_string())? } };
            to_json(&d, 0).or(Ok(Value::Null))
        };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).unwrap_or_else(|_| Err("The script stopped unexpectedly.".into())); let _ = tx.send(Msg::Done(r)); wake();
    });
    if r.is_err() { let _ = t2.send(Msg::Done(Err("The script could not be started.".into()))); } rx
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(code: &str, call: Option<(&str, Value)>) -> (Res, Vec<(String, Value)>, Vec<String>) { let log = Log::default(); let rx = start(code.into(), call.map(|(a, b)| (a.into(), b)), Default::default(), log.clone(), || {}); let mut v = vec![]; loop { match rx.recv_timeout(std::time::Duration::from_secs(20)).expect("skrip macet") { Msg::Call(n, a, tx) => { v.push((n.into(), a)); let _ = tx.send(if n == "delete_layer" { Err("no".into()) } else { Ok(serde_json::json!({ "width": 200, "k": [1, 2.5] })) }); } Msg::Done(r) => { let l = log.lock().unwrap().clone(); return (r, v, l); } } } }
    #[test] fn panggil_perintah() { let (r, v, l) = run("let c = canvas(); rect(#{x: 1, y: 2.5, w: c.width / 2, h: c.k[1], fill: \"#ff0000\"}); print(c.width); c.width", None); assert_eq!(r.unwrap(), 200); assert_eq!(v[1], ("rect".into(), serde_json::json!({ "x": 1, "y": 2.5, "w": 100, "h": 2.5, "fill": "#ff0000" }))); assert_eq!(l, ["200"]); }
    #[test] fn fungsi_dengan_isian() { let c = "fn a(i) { i.n * 2 } fn b() { 7 }"; assert_eq!(run(c, Some(("a", serde_json::json!({ "n": 4 })))).0.unwrap(), 8); assert_eq!(run(c, Some(("b", Value::Null))).0.unwrap(), 7); assert!(run(c, Some(("c", Value::Null))).0.unwrap_err().contains("no function called c")); }
    #[test] fn galat_menyebut_baris() { let e = run("let a = 1;\ndelete_layer();", None).0.unwrap_err(); assert!(e.contains("no") && e.contains("line 2"), "{e}"); assert!(run("let a = ;", None).0.unwrap_err().contains("line 1")); }
    #[test] fn terkurung() { for c in ["eval(\"1\")", "import \"fs\" as f;", "open_file(\"a\")", "fn f(n) { f(n + 1) } f(0)", "let a = [1]; loop { a += a; }", "let s = \"x\"; loop { s += s; }", "timestamp()"] { assert!(run(c, None).0.is_err(), "{c}"); } }
    #[test] fn bisa_dihentikan() { let s = Arc::new(AtomicBool::new(false)); let rx = start("loop { }".into(), None, s.clone(), Log::default(), || {}); std::thread::sleep(std::time::Duration::from_millis(100)); assert!(rx.try_recv().is_err()); s.store(true, Relaxed); assert!(matches!(rx.recv_timeout(std::time::Duration::from_secs(5)), Ok(Msg::Done(Err(_))))); }
    /// Nama pilihan tidak boleh memakai kata yang dipesan Rhai, dan nama perintah tidak boleh menimpa fungsi bawaan untuk map.
    #[test] fn nama_bisa_ditulis() { let e = Engine::new(); for (n, k, _) in CMDS { for k in k.split_whitespace() { e.compile(format!("{n}(#{{{k}: 1}})")).unwrap_or_else(|x| panic!("{n}.{k}: {x}")); } assert!(e.eval::<Dynamic>(&format!("let m = #{{}}; {n}(m)")).is_err(), "{n} sudah ada di Rhai"); } }
    #[test] fn warna() { assert_eq!(run("[hsv(0, 1, 1), hsv(0.5, 1, 1.0), mix(\"#000000\", \"#ffffff\", 0.5)]", None).0.unwrap(), serde_json::json!(["#FF0000", "#00FFFF", "#808080"])); let r = run("let ok = true; for i in 0..500 { let v = rand(2, 5); if v < 2.0 || v >= 5.0 { ok = false; } } ok && rand() != rand()", None).0.unwrap(); assert_eq!(r, true); }
}
