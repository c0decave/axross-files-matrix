//! The demo's systems, served in the program itself as axross's MCP server
//! would serve them (over a pair of pipes, the real client on the other
//! end): a phone, a cloud bucket and a web server to open, walk and read,
//! and a few that show the other states - one that needs unlocking, one
//! whose connect fails, one that takes its time.

use crate::demo::{self, Place};
use crate::mcp::Client;
use crate::tree::{Entry, Kind};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// A demo system: its name, protocol, host, and how its connect goes.
struct System {
    name: &'static str,
    protocol: &'static str,
    host: &'static str,
    user: &'static str,
    place: Option<Place>,
    state: Connect,
}

#[derive(Clone, Copy, PartialEq)]
enum Connect {
    Opens,
    /// Takes `seconds`, then opens.
    Slow(u64),
    Fails,
    NeedsSecret,
}

const SYSTEMS: [System; 6] = [
    System {
        name: "web-01",
        protocol: "sftp",
        host: "web-01.example.net",
        user: "deploy",
        place: Some(Place::Server),
        state: Connect::Opens,
    },
    System {
        name: "media-bucket",
        protocol: "s3",
        host: "s3.eu-central-1.example.com",
        user: "media",
        place: Some(Place::Cloud),
        state: Connect::Opens,
    },
    System {
        name: "pixel-phone",
        protocol: "adb",
        host: "usb",
        user: "",
        place: Some(Place::Phone),
        state: Connect::Slow(4),
    },
    System {
        name: "lab-printer",
        protocol: "smb",
        host: "printer.lab.example.net",
        user: "scan",
        place: None,
        state: Connect::NeedsSecret,
    },
    System {
        name: "old-ftp",
        protocol: "ftp",
        host: "ftp.old.example.net",
        user: "anonymous",
        place: None,
        state: Connect::Fails,
    },
    System {
        name: "archive-tape",
        protocol: "webdav",
        host: "archive.example.net",
        user: "alex",
        place: Some(Place::Cloud),
        state: Connect::Slow(25),
    },
];

/// The systems opened at the start of the demo (the others wait in the
/// Teleport menu).
pub const OPEN_AT_START: [&str; 2] = ["web-01", "media-bucket"];

/// A place's tree as paths, children by parent (made once, on first use).
struct Tree {
    entries: Vec<Entry>,
    children: Vec<Vec<u32>>,
    paths: Vec<String>,
}

/// The trees made so far, by place, seed and scale (per mille).
type Trees = Mutex<HashMap<(u8, u64, u32), Arc<Tree>>>;

fn tree(place: Place, seed: u64, scale: f32, now: i64) -> Arc<Tree> {
    static TREES: OnceLock<Trees> = OnceLock::new();
    let key = (place as u8, seed, (scale * 1000.0) as u32);
    let map = TREES.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(t) = map.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return t;
    }
    let entries = demo::entries(place, seed, scale, now);
    let mut children = vec![Vec::new(); entries.len() + 1];
    let mut paths = vec![String::new(); entries.len() + 1];
    for (i, e) in entries.iter().enumerate() {
        let id = i + 1;
        children[e.parent as usize].push(id as u32);
        paths[id] = format!("{}/{}", paths[e.parent as usize], e.name.to_string_lossy());
    }
    let t = Arc::new(Tree {
        entries,
        children,
        paths,
    });
    if let Ok(mut m) = map.lock() {
        m.insert(key, t.clone());
    }
    t
}

fn wrap(v: Value) -> Value {
    json!({"content": [{"type": "text", "text": v.to_string()}], "isError": false})
}

fn error(text: &str) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": true})
}

fn iso(secs: i64) -> String {
    // (days since 1970 to a date: the civil calendar)
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

struct Server {
    seed: u64,
    scale: f32,
    now: i64,
    open: Mutex<Vec<String>>,
}

impl Server {
    fn system(name: &str) -> Option<&'static System> {
        SYSTEMS.iter().find(|s| s.name == name)
    }

    fn answer(&self, tool: &str, args: &Value) -> Value {
        let backend = args["backend"].as_str().unwrap_or("");
        let name = backend.strip_prefix("profile:").unwrap_or("");
        match tool {
            "list_backends" => wrap(json!({"backends": []})),
            "list_remote_profiles" => {
                let rows: Vec<Value> = SYSTEMS
                    .iter()
                    .map(|s| {
                        let locked = s.state == Connect::NeedsSecret;
                        json!({"name": s.name, "protocol": s.protocol, "host": s.host,
                               "port": 0, "username": s.user, "auth_type": "password",
                               "store_password": !locked, "production": false,
                               "open_as": null, "openable": !locked,
                               "reason": if locked { "needs a password that is not stored in the keyring; store it once from the axross GUI (connection dialog: Store password)" } else { "" },
                               "needs_secret": locked})
                    })
                    .collect();
                wrap(
                    json!({"profiles": rows, "total": rows.len(), "next_offset": null,
                            "left_out": 0, "protocols": []}),
                )
            }
            "open_remote_profile" => {
                let p = args["profile"].as_str().unwrap_or("");
                let Some(s) = Self::system(p) else {
                    return error(&format!("no saved profile named {p:?}"));
                };
                match s.state {
                    Connect::Fails => {
                        std::thread::sleep(Duration::from_millis(900));
                        error(&format!(
                            "cannot open profile {p:?}: ConnectionRefusedError: [Errno 111] Connection refused (a demo: this one always fails)"
                        ))
                    }
                    Connect::NeedsSecret => error(&format!(
                        "profile {p:?} needs a password that is not stored in the keyring; store it once from the axross GUI (connection dialog: Store password) - the MCP server never prompts"
                    )),
                    Connect::Slow(secs) => {
                        std::thread::sleep(Duration::from_secs(secs));
                        self.opened(s)
                    }
                    Connect::Opens => self.opened(s),
                }
            }
            "close_remote_profile" => {
                if let Ok(mut o) = self.open.lock() {
                    o.retain(|b| b != backend);
                }
                wrap(json!({"backend": backend, "closed": true}))
            }
            "walk_tree" | "list_directory" => {
                let Some(place) = Self::system(name).and_then(|s| s.place) else {
                    return error(&format!("unknown backend {backend:?}"));
                };
                let t = tree(place, self.seed, self.scale, self.now);
                let path = args["path"].as_str().unwrap_or("/").trim_end_matches('/');
                let start = if path.is_empty() {
                    Some(0usize)
                } else {
                    t.paths.iter().position(|p| p == path)
                };
                let Some(start) = start else {
                    return error(&format!("no such folder: {path}"));
                };
                let depth = if tool == "list_directory" {
                    1
                } else {
                    args["max_depth"].as_u64().unwrap_or(1).clamp(1, 64) as usize
                };
                // breadth first, as deep as asked
                let mut out = Vec::new();
                let mut level = vec![start as u32];
                for _ in 0..depth {
                    let mut next = Vec::new();
                    for d in level {
                        for &c in &t.children[d as usize] {
                            out.push(c);
                            if t.entries[c as usize - 1].kind == Kind::Dir {
                                next.push(c);
                            }
                        }
                    }
                    level = next;
                    if level.is_empty() {
                        break;
                    }
                }
                let entry = |c: u32| {
                    let e = &t.entries[c as usize - 1];
                    json!({"path": t.paths[c as usize], "name": e.name.to_string_lossy(),
                           "is_dir": e.kind == Kind::Dir, "is_link": false, "size": e.size,
                           "modified": iso(e.mtime)})
                };
                if tool == "list_directory" {
                    return wrap(json!(out.into_iter().map(entry).collect::<Vec<_>>()));
                }
                let offset = args["offset"].as_u64().unwrap_or(0) as usize;
                let max = args["max_entries"].as_u64().unwrap_or(1000).clamp(1, 5000) as usize;
                let page: Vec<Value> = out
                    .iter()
                    .skip(offset)
                    .take(max)
                    .map(|&c| entry(c))
                    .collect();
                let next = (offset + page.len() < out.len()).then_some(offset + page.len());
                wrap(
                    json!({"entries": page, "truncated": next.is_some(), "unreadable": [],
                            "complete": next.is_none(), "offset": offset, "next_offset": next}),
                )
            }
            "read_file" => {
                let path = args["path"].as_str().unwrap_or("");
                let bytes = sample_bytes(path);
                use base64_lite::encode;
                // (a window of it: an offset and a limit, as axross's)
                let offset = args["offset"].as_u64().unwrap_or(0) as usize;
                let max = args["max_bytes"].as_u64().unwrap_or(4 << 20) as usize;
                let a = offset.min(bytes.len());
                let b = a.saturating_add(max.min(4 << 20)).min(bytes.len());
                let truncated = b < bytes.len();
                let mut v = json!({"content_b64": encode(&bytes[a..b]), "size": b - a, "truncated": truncated});
                if offset > 0 || truncated {
                    v["offset"] = json!(a);
                    v["next_offset"] = json!(b);
                }
                wrap(v)
            }
            // (the size of what it serves: a viewer reading a ZIP's end
            // needs it)
            "get_path_info" => {
                let path = args["path"].as_str().unwrap_or("");
                wrap(json!({"size": sample_bytes(path).len()}))
            }
            _ => error("unknown tool"),
        }
    }

    fn opened(&self, s: &System) -> Value {
        let backend = format!("profile:{}", s.name);
        if let Ok(mut o) = self.open.lock() {
            o.push(backend.clone());
        }
        wrap(
            json!({"backend": backend, "profile": s.name, "protocol": s.protocol,
                    "class": "Demo", "production": false, "writable": false, "reused": false}),
        )
    }
}

/// What a demo file holds, by its kind: a picture for a photo, a tone for
/// a song, pages for a PDF, a table for a database - made up, and said so.
pub fn sample_bytes(path: &str) -> Vec<u8> {
    use crate::samples;
    let seed = crate::math::hash32(path.as_bytes());
    let name = path.rsplit('/').next().unwrap_or(path);
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "heic" | "webp" | "gif" => samples::png(480, 320, seed),
        "jpg" | "jpeg" | "raw" | "cr2" | "nef" => samples::jpeg(480, 320, seed),
        "wav" | "flac" | "mp3" | "ogg" | "m4a" | "aac" | "opus" => samples::wav(4.0),
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" => {
            samples::mp4(60 + seed % 3000, 1920, 1080)
        }
        "pdf" => samples::pdf(
            name,
            &[
                vec![
                    name.to_string(),
                    "A page of the demo town's made-up PDF.".into(),
                    "Nothing here was read from a disk.".into(),
                ],
                vec!["The second page.".into()],
            ],
        ),
        "md" | "markdown" => format!(
            "# {name}\n\n{}\n## In the demo\n\n- made up from a seed\n- the same town each time\n",
            sample_text(path)
        )
        .into_bytes(),
        "zip" => samples::zip(&[("readme.txt", b"made up"), ("data/one.csv", b"a,b\n1,2\n")]),
        "tar" => samples::tar(&[("readme.txt", b"made up")]),
        "gz" | "tgz" => samples::gzip(&samples::tar(&[("readme.txt", b"made up")])),
        "sqlite" | "db" | "sqlite3" => samples::sqlite(
            "photos",
            &[
                ("beach.jpg", 3_200_000),
                ("hills.jpg", 2_900_000),
                ("city.jpg", 4_100_000),
            ],
        ),
        _ => sample_text(path).into_bytes(),
    }
}

/// What a demo file holds when it is previewed: a few lines saying so.
pub fn sample_text(path: &str) -> String {
    format!(
        "This is a file of the demo town: {path}\n\nNothing here was read from a disk - the town and \
         its machine are made up from a seed each time the demo starts.\n"
    )
}

/// The smallest base64 encoder (the demo's file previews).
mod base64_lite {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub fn encode(bytes: &[u8]) -> String {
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
}

/// Starts the demo's server (threads in this program) and the client that
/// talks to it.
pub fn start(seed: u64, scale: f32, now: i64) -> Result<Arc<Client>, String> {
    let (to_server_r, to_server_w) = std::io::pipe().map_err(|e| e.to_string())?;
    let (from_server_r, from_server_w) = std::io::pipe().map_err(|e| e.to_string())?;
    let out = Arc::new(Mutex::new(from_server_w));
    let server = Arc::new(Server {
        seed,
        scale,
        now,
        open: Mutex::new(Vec::new()),
    });
    std::thread::Builder::new()
        .name("afm-demo-server".into())
        .spawn(move || {
            for line in BufReader::new(to_server_r).lines() {
                let Ok(line) = line else { return };
                let Ok(m) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                let Some(id) = m.get("id").cloned() else {
                    continue;
                };
                let method = m["method"].as_str().unwrap_or("").to_string();
                let (out, server) = (out.clone(), server.clone());
                let _ = std::thread::Builder::new()
                    .name("afm-demo-call".into())
                    .spawn(move || {
                        let result = match method.as_str() {
                            "initialize" => json!({"protocolVersion": "2025-06-18",
                                "serverInfo": {"name": "axross demo", "version": env!("CARGO_PKG_VERSION")},
                                "capabilities": {"tools": {}}}),
                            "tools/list" => {
                                let tools: Vec<Value> = [
                                    "list_directory",
                                    "walk_tree",
                                    "get_path_info",
                                    "read_file",
                                    "list_backends",
                                    "list_remote_profiles",
                                    "open_remote_profile",
                                    "close_remote_profile",
                                ]
                                .iter()
                                .map(|n| json!({"name": n}))
                                .collect();
                                json!({ "tools": tools })
                            }
                            "tools/call" => server.answer(
                                m["params"]["name"].as_str().unwrap_or(""),
                                &m["params"]["arguments"],
                            ),
                            _ => return,
                        };
                        if let Ok(mut w) = out.lock() {
                            let _ = writeln!(w, "{}", json!({"jsonrpc": "2.0", "id": id, "result": result}));
                            let _ = w.flush();
                        }
                    });
            }
        })
        .map_err(|e| e.to_string())?;
    Client::over(from_server_r, to_server_w, Duration::from_secs(10)).map(Arc::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demo_systems_list_open_walk_and_fail_as_they_should() {
        let c = start(7, 0.05, 1_795_000_000).expect("the demo server");
        let s = c.systems(Duration::from_secs(10)).expect("listed");
        assert_eq!(s.profiles.len(), SYSTEMS.len());
        let o = c
            .open_profile("web-01", Duration::from_secs(10))
            .expect("opens");
        assert_eq!(o.backend, "profile:web-01");
        assert!(c.open_profile("old-ftp", Duration::from_secs(10)).is_err());
        let e = c
            .open_profile("lab-printer", Duration::from_secs(10))
            .unwrap_err();
        assert!(e.contains("password"), "{e}");
        let p = crate::mcp::PathArg::Text("/".into());
        let page = c
            .walk("profile:web-01", &p, 2, 1000, 0, Duration::from_secs(10))
            .expect("walked");
        assert!(page.entries.len() > 10);
        assert_eq!(base64_lite::encode(b"hello"), "aGVsbG8=");
        assert!(iso(0).starts_with("1970-01-01T00:00:00"));
        assert!(iso(1_795_000_000).starts_with("2026-11-18"));
    }
}
