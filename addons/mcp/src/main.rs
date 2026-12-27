//! CanvasStudio MCP server over stdio. It speaks the stateless 2026-07-28 revision and the older revisions that open with `initialize`.
mod pipe;
mod tools;

use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::{BufRead, Write};
use std::sync::{mpsc, Arc, Mutex};

const MODERN: &str = "2026-07-28";
const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CLIENT_KEY: &str = "io.modelcontextprotocol/clientInfo";

struct Job { id: Value, who: String, name: String, args: Value, modern: bool }
type Cancelled = Arc<Mutex<HashSet<String>>>;

fn info() -> Value {
    json!({ "name": "canvasstudio-mcp", "title": "CanvasStudio", "version": env!("CARGO_PKG_VERSION") })
}
fn send(message: Value) {
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{message}").and_then(|_| out.flush()).is_err() {
        std::process::exit(0); // The client is gone.
    }
}
fn answer(id: Value, mut result: Value, modern: bool) {
    if modern {
        result["resultType"] = json!("complete");
        result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": info() });
    }
    send(json!({ "jsonrpc": "2.0", "id": id, "result": result }));
}
fn fail(id: Value, code: i32, message: &str, data: Value) {
    let mut error = json!({ "code": code, "message": message });
    if !data.is_null() {
        error["data"] = data;
    }
    send(json!({ "jsonrpc": "2.0", "id": id, "error": error }));
}

fn handle(message: Value, client: &mut String, jobs: &mpsc::Sender<Job>, cancelled: &Cancelled) {
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        // Replies are ignored because this server never asks the client anything.
        if message.get("result").is_none() && message.get("error").is_none() {
            fail(message.get("id").cloned().unwrap_or(Value::Null), -32600, "Invalid Request", Value::Null);
        }
        return;
    };
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let Some(id) = message.get("id").filter(|i| i.is_string() || i.is_number()).cloned() else {
        if method == "notifications/cancelled" {
            cancelled.lock().unwrap().insert(params["requestId"].to_string());
        }
        return;
    };
    let version = params["_meta"][VERSION_KEY].as_str();
    let modern = version.is_some() && method != "initialize";
    if let Some(v) = version.filter(|v| modern && *v != MODERN) {
        return fail(id, -32022, "Unsupported protocol version", json!({ "supported": [MODERN], "requested": v }));
    }
    let named = |v: &Value| v["title"].as_str().or(v["name"].as_str()).map(|n| format!("{n} (MCP)"));
    match method {
        "initialize" => {
            if let Some(n) = named(&params["clientInfo"]) {
                *client = n;
            }
            let v = params["protocolVersion"].as_str().and_then(|v| LEGACY.iter().find(|l| **l == v)).unwrap_or(&LEGACY[0]);
            answer(id, json!({ "protocolVersion": v, "capabilities": { "tools": {} }, "serverInfo": info(), "instructions": tools::INSTRUCTIONS }), false);
        }
        "ping" => answer(id, json!({}), modern),
        "server/discover" if modern => answer(id, json!({ "supportedVersions": [MODERN], "capabilities": { "tools": {} }, "instructions": tools::INSTRUCTIONS, "ttlMs": 3_600_000, "cacheScope": "public" }), true),
        "tools/list" => {
            let mut result = json!({ "tools": tools::list() });
            if modern {
                result["ttlMs"] = json!(3_600_000);
                result["cacheScope"] = json!("public");
            }
            answer(id, result, modern);
        }
        "tools/call" => {
            let Some(name) = params["name"].as_str() else { return fail(id, -32602, "The tool name is missing", Value::Null) };
            let who = named(&params["_meta"][CLIENT_KEY]).unwrap_or_else(|| client.clone());
            let _ = jobs.send(Job { id, who, name: name.into(), args: params["arguments"].clone(), modern });
        }
        _ => fail(id, -32601, "Method not found", json!({ "method": method })),
    }
}

fn main() {
    let cancelled = Cancelled::default();
    let (jobs, queue) = mpsc::channel::<Job>();
    // Tool calls run one after another on their own thread, so pings and cancellations are still answered meanwhile.
    let gone = cancelled.clone();
    let worker = std::thread::spawn(move || {
        let mut studio = pipe::Studio::default();
        for job in queue {
            let key = job.id.to_string();
            if gone.lock().unwrap().remove(&key) {
                continue;
            }
            let result = tools::call(&mut studio, &job.who, &job.name, &job.args);
            if gone.lock().unwrap().remove(&key) {
                continue;
            }
            match result {
                None => fail(job.id, -32602, &format!("Unknown tool: {}", job.name), Value::Null),
                Some(Ok(content)) => answer(job.id, json!({ "content": content, "isError": false }), job.modern),
                Some(Err(e)) => answer(job.id, json!({ "content": [{ "type": "text", "text": e }], "isError": true }), job.modern),
            }
        }
    });
    let mut client = String::from("MCP");
    for line in std::io::stdin().lock().split(b'\n') {
        let Ok(line) = line else { break };
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        match serde_json::from_slice::<Value>(&line) {
            Ok(Value::Array(batch)) => batch.into_iter().for_each(|m| handle(m, &mut client, &jobs, &cancelled)),
            Ok(message) => handle(message, &mut client, &jobs, &cancelled),
            Err(_) => fail(Value::Null, -32700, "Parse error", Value::Null),
        }
    }
    // The client closed stdin. Finish quickly, even if CanvasStudio is still waiting for the user.
    drop(jobs);
    for _ in 0..20 {
        if worker.is_finished() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
