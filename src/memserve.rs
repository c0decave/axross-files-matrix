//! A small MCP server in the program itself serving files from memory as
//! axross's server serves a backend's (`read_file` with an offset and a
//! limit, `get_path_info`) - over a pair of pipes, the real client on the
//! other end. The tests read "remote" files through it; nothing else uses
//! it.

use crate::mcp::Client;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The most a read hands out (axross's cap).
pub const MAX_READ: usize = 4 << 20;

fn b64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for k in 0..4 {
            if k <= chunk.len() {
                out.push(ABC[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// How the server behaves (the tests' odd servers).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Normal,
    /// Hands out one byte a call, saying there is more.
    OneByte,
    /// Ignores a read's offset (axross before 0.15.177).
    IgnoreOffset,
}

/// What a call answers (a tools/call result).
fn answer(files: &HashMap<String, Vec<u8>>, mode: Mode, name: &str, args: &Value) -> Value {
    let wrap = |v: Value| json!({"content": [{"type": "text", "text": v.to_string()}]});
    let error = |m: &str| json!({"isError": true, "content": [{"type": "text", "text": m}]});
    let path = args["path"].as_str().unwrap_or("");
    let Some(data) = files.get(path) else {
        return error("no such file");
    };
    match name {
        "read_file" => {
            let offset = if mode == Mode::IgnoreOffset {
                0
            } else {
                args["offset"].as_u64().unwrap_or(0) as usize
            };
            let mut max =
                (args["max_bytes"].as_u64().unwrap_or(MAX_READ as u64) as usize).min(MAX_READ);
            if mode == Mode::OneByte {
                max = max.min(1);
            }
            let a = offset.min(data.len());
            let b = a.saturating_add(max).min(data.len());
            let truncated = b < data.len();
            let mut v =
                json!({"content_b64": b64(&data[a..b]), "size": b - a, "truncated": truncated});
            if (offset > 0 || truncated) && mode != Mode::IgnoreOffset {
                v["offset"] = json!(a);
                v["next_offset"] = json!(b);
            }
            wrap(v)
        }
        "get_path_info" => wrap(json!({"size": data.len()})),
        _ => error("unknown tool"),
    }
}

/// Serves `files` (path -> bytes); the client that reads them.
pub fn serve(files: Vec<(String, Vec<u8>)>) -> Result<Arc<Client>, String> {
    serve_as(files, Mode::Normal)
}

/// [`serve`], the server behaving as `mode` says.
pub fn serve_as(files: Vec<(String, Vec<u8>)>, mode: Mode) -> Result<Arc<Client>, String> {
    let files: Arc<HashMap<String, Vec<u8>>> = Arc::new(files.into_iter().collect());
    let (to_server_r, to_server_w) = std::io::pipe().map_err(|e| e.to_string())?;
    let (from_server_r, from_server_w) = std::io::pipe().map_err(|e| e.to_string())?;
    let out = Arc::new(Mutex::new(from_server_w));
    std::thread::Builder::new()
        .name("afm-memserve".into())
        .spawn(move || {
            for line in BufReader::new(to_server_r).lines() {
                let Ok(line) = line else { return };
                let Ok(m) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                let Some(id) = m.get("id").cloned() else {
                    continue;
                };
                let result = match m["method"].as_str().unwrap_or("") {
                    "initialize" => json!({"protocolVersion": "2025-06-18",
                        "serverInfo": {"name": "memserve", "version": "1"},
                        "capabilities": {"tools": {}}}),
                    "tools/list" => {
                        json!({"tools": [{"name": "read_file"}, {"name": "get_path_info"}]})
                    }
                    "tools/call" => answer(
                        &files,
                        mode,
                        m["params"]["name"].as_str().unwrap_or(""),
                        &m["params"]["arguments"],
                    ),
                    _ => continue,
                };
                if let Ok(mut w) = out.lock() {
                    let _ = writeln!(
                        w,
                        "{}",
                        json!({"jsonrpc": "2.0", "id": id, "result": result})
                    );
                    let _ = w.flush();
                }
            }
        })
        .map_err(|e| e.to_string())?;
    Client::over(from_server_r, to_server_w, Duration::from_secs(10)).map(Arc::new)
}
