//! The command line, read whole: which mode, its options, the folders.
//! Every argument is one the mode knows - an unknown option or a stray
//! word ends the program with code 2 and a line that names it (and the
//! option it was likely meant to be: `--nomsaa`, did you mean `--no-msaa`?).

use std::ffi::OsString;
use std::path::PathBuf;

/// What the program was asked to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    SelfTest,
    /// Every GPU adapter wgpu finds, per backend.
    Adapters,
    Benchmark(Bench),
    DumpCity(Dump),
    Window(Window),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bench {
    pub files: usize,
    pub frames: usize,
    pub size: (u32, u32),
    pub all: bool,
    pub flat: bool,
    pub msaa: bool,
    /// The bloom passes (bright, down, up).
    pub bloom: bool,
    /// The flash guard's measuring (the luminance grid and its readback).
    pub guard: bool,
    /// The sky and its rain.
    pub sky: bool,
    pub path: String,
    /// The design drawn, and its low detail.
    pub design: String,
    pub low_detail: bool,
    pub json: bool,
}

impl Default for Bench {
    fn default() -> Bench {
        Bench {
            files: 200_000,
            frames: 600,
            size: (1920, 1080),
            all: false,
            flat: false,
            msaa: true,
            bloom: true,
            guard: true,
            sky: true,
            path: "spiral".into(),
            design: "matrix".into(),
            low_detail: false,
            json: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dump {
    pub dir: Option<PathBuf>,
    /// Names made up or hidden (`--anonymous[=hide|replace]`).
    pub anonymous: Option<crate::anon::Style>,
    pub json: bool,
    pub depth: usize,
    pub synthetic: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub paths: Vec<PathBuf>,
    pub synthetic: Option<usize>,
    pub mcp: bool,
    pub hardware: bool,
    pub cache: bool,
    pub frame_stats: bool,
    pub fixed_lod: bool,
    /// Stays in the terminal (`--foreground`, `-F`; `--after-update` too).
    pub foreground: bool,
    /// Anonymous mode from the start (`--anonymous[=hide|replace]`).
    pub anonymous: Option<crate::anon::Style>,
    /// The demo town and computer (`--demo`).
    pub demo: bool,
    /// The demo's size (`--demo-scale`, 1: a few hundred thousand entries).
    pub demo_scale: f32,
    /// The level of detail's state over the view and on stderr
    /// (`--debug-lod`: what a flicker on another GPU is made of).
    pub debug_lod: bool,
    /// More in the log file, and on stderr (`--debug`; src/diag.rs).
    pub debug: bool,
}

impl Default for Window {
    fn default() -> Window {
        Window {
            paths: Vec::new(),
            synthetic: None,
            mcp: true,
            hardware: true,
            cache: true,
            frame_stats: false,
            fixed_lod: false,
            foreground: false,
            anonymous: None,
            demo: false,
            demo_scale: 1.0,
            debug_lod: false,
            debug: false,
        }
    }
}

/// Why the command line cannot be followed (said on one line, code 2).
#[derive(Clone, Debug, PartialEq)]
pub struct Error(pub String);

/// The options of each mode: (name, takes a value).
const BENCH: &[(&str, bool)] = &[
    ("--frames", true),
    ("--size", true),
    ("--all", false),
    ("--flat", false),
    ("--no-msaa", false),
    ("--no-bloom", false),
    ("--no-post", false),
    ("--no-guard", false),
    ("--no-sky", false),
    ("--path", true),
    ("--design", true),
    ("--low-detail", false),
    ("--json", false),
];
const DUMP: &[(&str, bool)] = &[
    ("--json", false),
    ("--depth", true),
    ("--synthetic", true),
    ("--anonymous", false),
];
const WINDOW: &[(&str, bool)] = &[
    ("--synthetic", true),
    ("--no-mcp", false),
    ("--no-hardware", false),
    ("--no-cache", false),
    ("--frame-stats", false),
    ("--fixed-lod", false),
    ("--foreground", false),
    ("-F", false),
    ("--after-update", false),
    ("--anonymous", false),
    ("--demo", false),
    ("--demo-scale", true),
    ("--debug-lod", false),
    ("--debug", false),
];
const MODES: &[&str] = &[
    "--help",
    "-h",
    "--version",
    "--self-test",
    "--adapters",
    "--benchmark",
    "--dump-city",
];
const PATHS: &[&str] = &["spiral", "fly", "orbit", "teleport"];

/// How many single-letter edits turn `a` into `b`.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// The known option `word` was likely meant to be (`--nomsaa`, `all`,
/// `-no-msaa`): the same letters without dashes, or two edits away.
fn meant(word: &str, known: &[&str]) -> Option<String> {
    let bare = |s: &str| {
        s.trim_start_matches('-')
            .replace(['-', '_'], "")
            .to_lowercase()
    };
    let w = bare(word);
    known
        .iter()
        .find(|k| bare(k) == w)
        .or_else(|| {
            known
                .iter()
                .filter(|k| k.len() > 2)
                .map(|k| (distance(&bare(k), &w), k))
                .filter(|(d, _)| *d <= 2)
                .min_by_key(|(d, _)| *d)
                .map(|(_, k)| k)
        })
        .map(|k| k.to_string())
}

fn unknown(word: &str, known: &[&str], what: &str) -> Error {
    let hint = meant(word, known)
        .map(|k| format!(" - did you mean {k}?"))
        .unwrap_or_default();
    Error(format!("{what} {word}{hint} (--help says which there are)"))
}

/// Reads the command line (without the program's name). Everything after
/// `--` is a folder, whatever it looks like.
pub fn parse(all: &[OsString]) -> Result<Command, Error> {
    let (raw, rest): (&[OsString], &[OsString]) = match all.iter().position(|a| a == "--") {
        Some(i) => (&all[..i], &all[i + 1..]),
        None => (all, &[]),
    };
    let args: Vec<String> = raw.iter().map(|a| crate::fspath::os_to_string(a)).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        return Ok(Command::Help);
    }
    if args.iter().any(|a| a == "--version") {
        return Ok(Command::Version);
    }
    let modes: Vec<&str> = args
        .iter()
        .filter(|a| MODES.contains(&a.as_str()))
        .map(String::as_str)
        .collect();
    if modes.len() > 1 {
        return Err(Error(format!(
            "{} and {} cannot be given together",
            modes[0], modes[1]
        )));
    }
    let alone = |mode: &str| -> Result<(), Error> {
        match args.iter().find(|a| *a != mode) {
            Some(other) => Err(Error(format!("{mode} takes no other arguments ({other})"))),
            None if !rest.is_empty() => Err(Error(format!("{mode} takes no folders"))),
            None => Ok(()),
        }
    };
    match modes.first().copied() {
        Some("--self-test") => alone("--self-test").map(|_| Command::SelfTest),
        Some("--adapters") => alone("--adapters").map(|_| Command::Adapters),
        Some("--benchmark") => bench(&args, rest).map(Command::Benchmark),
        Some("--dump-city") => dump(raw, &args, rest).map(Command::DumpCity),
        _ => window(raw, &args, rest).map(Command::Window),
    }
}

/// `--anonymous` or `--anonymous=hide|replace`: the style (replace
/// without one).
fn anonymous(arg: &str) -> Option<Result<crate::anon::Style, Error>> {
    let rest = arg.strip_prefix("--anonymous")?;
    Some(match rest {
        "" => Ok(crate::anon::Style::Replace),
        r => match r.strip_prefix('=').and_then(crate::anon::Style::parse) {
            Some(s) => Ok(s),
            None => Err(Error(format!(
                "{arg}: --anonymous=hide or --anonymous=replace"
            ))),
        },
    })
}

/// The value after option `k` (k: its index), or why not.
fn value(args: &[String], k: usize) -> Result<&str, Error> {
    match args.get(k + 1) {
        Some(v) if !v.starts_with("--") => Ok(v),
        _ => Err(Error(format!("{} needs a value", args[k]))),
    }
}

fn number<T: std::str::FromStr>(args: &[String], k: usize) -> Result<T, Error> {
    let v = value(args, k)?;
    v.parse()
        .map_err(|_| Error(format!("{} wants a number, not {v}", args[k])))
}

fn bench(args: &[String], rest: &[OsString]) -> Result<Bench, Error> {
    if !rest.is_empty() {
        return Err(Error("--benchmark takes no folders".into()));
    }
    let mut b = Bench::default();
    let names: Vec<&str> = BENCH.iter().map(|(n, _)| *n).collect();
    let mut k = 0;
    let mut files_given = false;
    while k < args.len() {
        let a = args[k].as_str();
        match a {
            "--benchmark" => {
                // (the number of files, if one follows)
                if let Some(n) = args.get(k + 1).filter(|v| !v.starts_with('-'))
                    && let Ok(n) = n.parse::<usize>()
                {
                    b.files = n.max(1);
                    files_given = true;
                    k += 1;
                }
            }
            "--frames" => {
                b.frames = number::<usize>(args, k)?.max(1);
                k += 1;
            }
            "--size" => {
                let v = value(args, k)?;
                b.size = v
                    .split_once(['x', 'X'])
                    .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
                    .filter(|(w, h): &(u32, u32)| {
                        *w >= 64 && *h >= 64 && *w <= 16384 && *h <= 16384
                    })
                    .ok_or_else(|| Error(format!("--size wants WIDTHxHEIGHT, not {v}")))?;
                k += 1;
            }
            "--all" => b.all = true,
            "--flat" => b.flat = true,
            "--no-msaa" => b.msaa = false,
            "--no-bloom" => b.bloom = false,
            "--no-guard" => b.guard = false,
            "--no-sky" => b.sky = false,
            "--no-post" => {
                b.bloom = false;
                b.guard = false;
                b.sky = false;
            }
            "--json" => b.json = true,
            "--low-detail" => b.low_detail = true,
            "--design" => {
                let v = value(args, k)?;
                let keys: Vec<&str> = crate::theme::THEMES.iter().map(|t| t.key).collect();
                if !keys.contains(&v) {
                    return Err(Error(format!("--design {v}: one of {}", keys.join(", "))));
                }
                b.design = v.to_string();
                k += 1;
            }
            "--path" => {
                let v = value(args, k)?;
                if !PATHS.contains(&v) {
                    let hint = meant(v, PATHS)
                        .map(|p| format!(" - did you mean {p}?"))
                        .unwrap_or_default();
                    return Err(Error(format!(
                        "--path {v}: one of {}{hint}",
                        PATHS.join(", ")
                    )));
                }
                b.path = v.to_string();
                k += 1;
            }
            other if other.starts_with('-') => {
                return Err(unknown(other, &names, "unknown option"));
            }
            other => {
                // (a word where an option was meant: `all` for `--all`)
                let mut known = names.clone();
                known.extend(PATHS);
                let what = if files_given {
                    "unexpected word"
                } else {
                    "--benchmark takes a number of files, not"
                };
                return Err(unknown(other, &known, what));
            }
        }
        k += 1;
    }
    Ok(b)
}

fn dump(raw: &[OsString], args: &[String], rest: &[OsString]) -> Result<Dump, Error> {
    let mut d = Dump {
        depth: 3,
        ..Default::default()
    };
    let names: Vec<&str> = DUMP.iter().map(|(n, _)| *n).collect();
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            "--dump-city" => {
                // (the folder: right after the option, or after `--`)
                if let Some(dir) = raw
                    .get(k + 1)
                    .filter(|a| !a.to_string_lossy().starts_with('-'))
                {
                    d.dir = Some(PathBuf::from(dir));
                    k += 1;
                }
            }
            a if anonymous(a).is_some() => {
                d.anonymous = Some(anonymous(a).expect("checked")?);
            }
            "--json" => d.json = true,
            "--depth" => {
                d.depth = number(args, k)?;
                k += 1;
            }
            "--synthetic" => {
                d.synthetic = Some(number(args, k)?);
                k += 1;
            }
            other if other.starts_with('-') => {
                return Err(unknown(other, &names, "unknown option"));
            }
            other => {
                return Err(Error(format!(
                    "unexpected word {other} (one folder after --dump-city)"
                )));
            }
        }
        k += 1;
    }
    match (d.dir.is_some(), rest) {
        (false, [one]) => d.dir = Some(PathBuf::from(one)),
        (false, []) if d.synthetic.is_some() => d.dir = Some(PathBuf::from("synthetic")),
        (false, []) => return Err(Error("--dump-city needs a folder".into())),
        (false, _) | (true, [_, ..]) => {
            return Err(Error("--dump-city takes one folder".into()));
        }
        (true, []) => {}
    }
    Ok(d)
}

fn window(raw: &[OsString], args: &[String], rest: &[OsString]) -> Result<Window, Error> {
    let mut w = Window::default();
    let mut known: Vec<&str> = WINDOW.iter().map(|(n, _)| *n).collect();
    known.extend(MODES);
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            "--synthetic" => {
                w.synthetic = Some(number(args, k)?);
                k += 1;
            }
            "--no-mcp" => w.mcp = false,
            "--no-hardware" => w.hardware = false,
            "--no-cache" => w.cache = false,
            "--frame-stats" => w.frame_stats = true,
            "--fixed-lod" => w.fixed_lod = true,
            "--foreground" | "-F" | "--after-update" => w.foreground = true,
            "--demo" => w.demo = true,
            "--debug-lod" => w.debug_lod = true,
            "--debug" => w.debug = true,
            "--demo-scale" => {
                w.demo_scale = number::<f32>(args, k)?.clamp(0.01, 20.0);
                w.demo = true;
                k += 1;
            }
            a if anonymous(a).is_some() => {
                w.anonymous = Some(anonymous(a).expect("checked")?);
            }
            other if other.starts_with('-') => {
                // (benchmark options without --benchmark: said so)
                let mut all = known.clone();
                all.extend(BENCH.iter().map(|(n, _)| *n));
                if BENCH.iter().any(|(n, _)| *n == other) || DUMP.iter().any(|(n, _)| *n == other) {
                    return Err(Error(format!(
                        "{other} belongs to --benchmark or --dump-city (--help says which there are)"
                    )));
                }
                return Err(unknown(other, &all, "unknown option"));
            }
            _ => w.paths.push(PathBuf::from(&raw[k])),
        }
        k += 1;
    }
    w.paths.extend(rest.iter().map(PathBuf::from));
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(line: &str) -> Result<Command, Error> {
        let args: Vec<OsString> = line.split_whitespace().map(OsString::from).collect();
        parse(&args)
    }

    #[test]
    fn the_benchmark_takes_its_options_and_nothing_else() {
        let Ok(Command::Benchmark(b)) = p("--benchmark 2000000 --no-msaa --all --path fly --json")
        else {
            panic!()
        };
        assert_eq!(b.files, 2_000_000);
        assert!(!b.msaa && b.all && b.json && b.bloom && b.guard);
        assert_eq!(b.path, "fly");
        let Ok(Command::Benchmark(b)) = p("--benchmark --no-post --size 1280x720") else {
            panic!()
        };
        assert!(!b.bloom && !b.guard && b.msaa);
        assert_eq!((b.files, b.size), (200_000, (1280, 720)));
        // the user's two: `all` and `--nomsaa` - errors, with what was meant
        let e = p("--benchmark all").unwrap_err().0;
        assert!(
            e.contains("all") && e.contains("did you mean --all?"),
            "{e}"
        );
        let e = p("--benchmark --nomsaa").unwrap_err().0;
        assert!(
            e.contains("--nomsaa") && e.contains("did you mean --no-msaa?"),
            "{e}"
        );
        let e = p("--benchmark --path spirl").unwrap_err().0;
        assert!(e.contains("did you mean spiral?"), "{e}");
        assert!(p("--benchmark 5000 extra").is_err());
        assert!(p("--benchmark --frames").is_err());
        assert!(p("--benchmark --frames many").is_err());
        assert!(p("--benchmark --size 12").is_err());
        assert!(p("--benchmark -- /tmp").is_err());
        // a design to draw, its low detail; Matrix unless asked
        assert_eq!(b.design, "matrix");
        assert!(!b.low_detail);
        let Ok(Command::Benchmark(b)) = p("--benchmark --design lightgrid --low-detail") else {
            panic!()
        };
        assert_eq!(b.design, "lightgrid");
        assert!(b.low_detail);
        let e = p("--benchmark --design neon").unwrap_err().0;
        assert!(e.contains("matrix, datastream, lightgrid"), "{e}");
        assert!(p("--benchmark --design").is_err());
    }

    #[test]
    fn the_window_and_the_dump_say_what_they_do_not_know() {
        let Ok(Command::Window(w)) = p("--no-mcp /data -F") else {
            panic!()
        };
        assert!(!w.mcp && w.foreground);
        assert_eq!(w.paths, vec![PathBuf::from("/data")]);
        let e = p("--no-mpc").unwrap_err().0;
        assert!(e.contains("did you mean --no-mcp?"), "{e}");
        let Ok(Command::Window(w)) = p("--debug-lod") else {
            panic!()
        };
        assert!(w.debug_lod && !w.debug);
        let Ok(Command::Window(w)) = p("--debug /data") else {
            panic!()
        };
        assert!(w.debug && !w.debug_lod);
        let e = p("--debuglod").unwrap_err().0;
        assert!(e.contains("did you mean --debug-lod?"), "{e}");
        assert!(p("--frobnicate").is_err());
        assert!(p("--all").unwrap_err().0.contains("--benchmark"));
        // after `--`: folders, whatever they look like
        let Ok(Command::Window(w)) = p("-- --all -x") else {
            panic!()
        };
        assert_eq!(w.paths, vec![PathBuf::from("--all"), PathBuf::from("-x")]);
        let Ok(Command::DumpCity(d)) = p("--dump-city /x --json --depth 5") else {
            panic!()
        };
        assert_eq!(
            (d.dir, d.json, d.depth),
            (Some(PathBuf::from("/x")), true, 5)
        );
        assert!(p("--dump-city").is_err());
        assert!(p("--dump-city /x --jsn").unwrap_err().0.contains("--json"));
        assert!(p("--dump-city /x /y").is_err());
        assert!(p("--self-test --json").is_err());
        assert!(p("--benchmark --dump-city /x").is_err());
        assert_eq!(p("--adapters"), Ok(Command::Adapters));
        let Ok(Command::Window(w)) = p("--demo --anonymous=hide") else {
            panic!()
        };
        assert!(w.demo && w.anonymous == Some(crate::anon::Style::Hide));
        assert!(p("--anonymous=maybe").is_err());
        let Ok(Command::DumpCity(d)) = p("--dump-city /x --anonymous") else {
            panic!()
        };
        assert_eq!(d.anonymous, Some(crate::anon::Style::Replace));
        assert_eq!(p("x --help"), Ok(Command::Help));
    }
}
