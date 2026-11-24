//! The demo: a town and a computer made up from a seed - nothing is read
//! from the disks or the machine, no MCP server is started. Islands with a
//! character each - a laptop's home folder (photos, music, projects), a NAS
//! (films, series, backups), and, as systems in the Teleport menu, a phone,
//! a cloud bucket and a web server over SSH - with believable folders,
//! sizes, types and ages, and a few landmarks: one huge file, a folder
//! sixty deep, a district of tens of thousands of tiny files, a corner that
//! changed a moment ago and glows.

use crate::tree::{Entry, Kind, NodeId};
use std::ffi::OsStr;

/// The demo's islands and systems.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// A laptop's home folder: photos, music, projects, documents.
    Home,
    /// A NAS: films, series, music, backups.
    Nas,
    /// A phone (a system: over MTP through axross).
    Phone,
    /// A cloud bucket (a system: S3).
    Cloud,
    /// A web server over SSH (a system: SFTP).
    Server,
}

pub const PLACES: [Place; 5] = [
    Place::Home,
    Place::Nas,
    Place::Phone,
    Place::Cloud,
    Place::Server,
];

impl Place {
    /// Its name (an island's title, a system's name).
    pub fn name(self) -> &'static str {
        match self {
            Place::Home => "/home/alex",
            Place::Nas => "/mnt/nas",
            Place::Phone => "pixel-phone",
            Place::Cloud => "media-bucket",
            Place::Server => "web-01",
        }
    }

    /// The entries it has at `scale` (1: the default - a few hundred
    /// thousand in all).
    fn share(self) -> f32 {
        match self {
            Place::Home => 0.42,
            Place::Nas => 0.14,
            Place::Phone => 0.12,
            Place::Cloud => 0.2,
            Place::Server => 0.12,
        }
    }
}

/// Entries in the demo at scale 1 (all places together).
pub const ENTRIES: usize = 280_000;

/// A small, quick random source (SplitMix64): the same seed, the same town.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn range(&mut self, lo: u64, hi: u64) -> u64 {
        lo + self.below(hi.saturating_sub(lo).max(1))
    }
    fn pick<'a>(&mut self, list: &[&'a str]) -> &'a str {
        list[self.below(list.len() as u64) as usize]
    }
    /// A size around `typical` (from a fifth to five times, most near it).
    fn size(&mut self, typical: u64) -> u64 {
        let f = (self.below(1000) as f64 / 1000.0 - 0.5) * 3.2;
        ((typical as f64) * f.exp()).max(1.0) as u64
    }
}

const DAY: i64 = 86_400;

/// Builds a place's entries.
struct B {
    out: Vec<Entry>,
    rng: Rng,
    now: i64,
    budget: usize,
    /// The current section's end (a share of the budget: every part of a
    /// place has its turn, however small the town).
    cap: usize,
}

impl B {
    fn push(&mut self, parent: NodeId, name: &str, kind: Kind, size: u64, mtime: i64) -> NodeId {
        self.out.push(Entry {
            parent,
            name: Box::from(OsStr::new(name)),
            kind,
            size,
            alloc: size,
            mtime,
        });
        self.out.len() as NodeId
    }
    fn dir(&mut self, parent: NodeId, name: &str, age_days: i64) -> NodeId {
        let m = self.now - age_days * DAY;
        self.push(parent, name, Kind::Dir, 4096, m)
    }
    fn file(&mut self, parent: NodeId, name: &str, size: u64, age_days: i64) {
        // (a few hours either way: not all at midnight)
        let jitter = self.rng.below(DAY as u64) as i64;
        let m = self.now - age_days * DAY - jitter;
        self.push(parent, name, Kind::File, size, m);
    }
    fn full(&self) -> bool {
        self.out.len() >= self.budget.min(self.cap)
    }

    /// The next section may take `share` of the budget (from here).
    fn section(&mut self, share: f32) {
        self.cap = self.out.len() + (self.budget as f32 * share) as usize;
    }
    /// `n` files named by `name(k)`, each about `typical` bytes, `age`
    /// days old give or take `spread`.
    fn files(
        &mut self,
        parent: NodeId,
        n: usize,
        typical: u64,
        age: i64,
        spread: i64,
        name: &dyn Fn(&mut Rng, usize) -> String,
    ) {
        for k in 0..n {
            if self.full() {
                return;
            }
            let nm = name(&mut self.rng, k);
            let size = self.rng.size(typical);
            let a = (age + self.rng.below(spread.max(1) as u64) as i64).max(0);
            self.file(parent, &nm, size, a);
        }
    }
}

const ARTISTS: [&str; 16] = [
    "Neon Harbor",
    "The Lattice",
    "Mira Okafor",
    "Static Gardens",
    "Kepler Drive",
    "Juniper & Ash",
    "Low Orbit",
    "Paper Lanterns",
    "Vela Quartet",
    "Night Transit",
    "Halcyon Static",
    "Glass Meridian",
    "Copper Fields",
    "Arctic Relay",
    "Sundial",
    "Echo Valley",
];
const WORDS: [&str; 24] = [
    "river", "signal", "harbor", "lantern", "meridian", "orbit", "cascade", "ember", "summit",
    "atlas", "willow", "quartz", "nova", "delta", "aurora", "canyon", "prairie", "beacon", "tide",
    "falcon", "ridge", "solstice", "garden", "circuit",
];
const MONTHS: [&str; 12] = [
    "01-january",
    "02-february",
    "03-march",
    "04-april",
    "05-may",
    "06-june",
    "07-july",
    "08-august",
    "09-september",
    "10-october",
    "11-november",
    "12-december",
];

fn title_of(r: &mut Rng) -> String {
    format!("{} {}", r.pick(&WORDS), r.pick(&WORDS))
}

/// A software project: sources, tests, docs, a build folder; `deps` a
/// folder of tiny files (node_modules, a vendor tree).
fn project(b: &mut B, parent: NodeId, name: &str, lang: &str, age: i64, deps: usize) {
    let p = b.dir(parent, name, age);
    let (ext, build) = match lang {
        "rust" => ("rs", "target"),
        "python" => ("py", "__pycache__"),
        "web" => ("ts", "dist"),
        _ => ("c", "build"),
    };
    let src = b.dir(p, "src", age);
    for m in 0..b.rng.range(3, 9) {
        if b.full() {
            break;
        }
        let module = b.dir(
            src,
            WORDS[(m as usize * 7 + age as usize) % WORDS.len()],
            age,
        );
        let n = b.rng.range(4, 30) as usize;
        b.files(module, n, 9_000, age, 200, &|r, k| {
            format!("{}_{k}.{ext}", r.pick(&WORDS))
        });
    }
    let tests = b.dir(p, "tests", age);
    let n = b.rng.range(5, 25) as usize;
    b.files(tests, n, 6_000, age, 100, &|r, _| {
        format!("test_{}.{ext}", r.pick(&WORDS))
    });
    let docs = b.dir(p, "docs", age + 3);
    b.files(docs, 6, 14_000, age + 3, 90, &|r, _| {
        format!("{}.md", r.pick(&WORDS))
    });
    for f in ["README.md", "LICENSE", ".gitignore", "Makefile"] {
        let s = b.rng.size(3_000);
        b.file(p, f, s, age + 10);
    }
    let out = b.dir(p, build, age);
    let n = b.rng.range(40, 400) as usize;
    b.files(out, n, 400_000, age, 20, &|r, k| {
        format!("{}-{k:04}.o", r.pick(&WORDS))
    });
    if deps > 0 {
        // (thousands of tiny files: a district of specks)
        let nm = if lang == "web" {
            "node_modules"
        } else {
            "vendor"
        };
        let d = b.dir(p, nm, age + 2);
        let mut left = deps;
        let mut k = 0;
        while left > 0 && !b.full() {
            let pkg_name = format!("{}-{}", b.rng.pick(&WORDS), k);
            let pkg = b.dir(d, &pkg_name, age + 30);
            let n = (b.rng.range(5, 80) as usize).min(left);
            b.files(pkg, n, 1_800, age + 30, 400, &|r, j| {
                format!(
                    "{}{j}.{}",
                    r.pick(&WORDS),
                    if lang == "web" { "js" } else { "c" }
                )
            });
            left -= n;
            k += 1;
        }
    }
}

fn home(b: &mut B) {
    let root = 0;
    // Photos: a folder a month for eight years
    b.section(0.25);
    let photos = b.dir(root, "Photos", 1);
    'photos: for year in 2019..=2026 {
        let y = b.dir(photos, &year.to_string(), (2026 - year) * 365);
        for (m, month) in MONTHS.iter().enumerate() {
            if b.full() {
                break 'photos;
            }
            let age = (2026 - year) * 365 + (11 - m as i64) * 30;
            if age < 0 {
                continue;
            }
            let d = b.dir(y, month, age);
            let n = b.rng.range(20, 260) as usize;
            b.files(d, n, 4_200_000, age, 28, &|r, k| {
                if r.below(12) == 0 {
                    format!("VID_{year}{:02}{k:04}.mp4", m + 1)
                } else {
                    format!("IMG_{year}{:02}{k:04}.jpg", m + 1)
                }
            });
        }
    }
    // Music: artists, albums, tracks
    b.section(0.08);
    let music = b.dir(root, "Music", 40);
    for a in ARTISTS {
        let artist_age = b.rng.range(30, 2000) as i64;
        let ad = b.dir(music, a, artist_age);
        for _ in 0..b.rng.range(1, 5) {
            let t = title_of(&mut b.rng);
            let age = b.rng.range(30, 2500) as i64;
            let al = b.dir(ad, &t, age);
            let n = b.rng.range(8, 16) as usize;
            let flac = b.rng.below(3) == 0;
            b.files(
                al,
                n,
                if flac { 32_000_000 } else { 9_000_000 },
                age,
                2,
                &|r, k| {
                    format!(
                        "{:02} {}.{}",
                        k + 1,
                        title_of(r),
                        if flac { "flac" } else { "mp3" }
                    )
                },
            );
            b.file(al, "cover.jpg", 420_000, age);
        }
    }
    // Projects: a few, one of them changed a moment ago (it glows), one
    // with a node_modules of tiny files, one folder sixty deep
    b.section(0.4);
    let projects = b.dir(root, "Projects", 0);
    let tiny = (b.budget as f32 * 0.22) as usize;
    project(b, projects, "matrix-city", "rust", 0, 0);
    project(b, projects, "webshop", "web", 12, tiny);
    project(b, projects, "data-pipeline", "python", 45, tiny / 9);
    project(b, projects, "firmware", "c", 300, 0);
    let mut deep = b.dir(projects, "deep-nesting", 90);
    for k in 1..=60 {
        deep = b.dir(deep, &format!("level-{k:02}"), 90);
    }
    b.file(deep, "you-found-the-bottom.md", 1_200, 90);
    // Documents
    b.section(0.08);
    let docs = b.dir(root, "Documents", 5);
    for (f, ext, typical) in [
        ("Taxes", "pdf", 300_000u64),
        ("Contracts", "pdf", 500_000),
        ("Letters", "docx", 60_000),
        ("Spreadsheets", "xlsx", 120_000),
        ("Notes", "md", 4_000),
        ("Talks", "pptx", 3_000_000),
    ] {
        let age = b.rng.range(5, 900) as i64;
        let d = b.dir(docs, f, age);
        let n = b.rng.range(10, 120) as usize;
        b.files(d, n, typical, age, 700, &|r, k| {
            format!("{}-{k:03}.{ext}", r.pick(&WORDS))
        });
    }
    // Downloads: installers and an image of an operating system
    b.section(0.05);
    let dl = b.dir(root, "Downloads", 2);
    b.file(dl, "ubuntu-24.04-desktop-amd64.iso", 6_100_000_000, 120);
    b.file(dl, "blender-4.2-linux-x64.tar.xz", 340_000_000, 60);
    b.files(dl, 60, 2_000_000, 2, 300, &|r, k| {
        format!(
            "{}-{k}.{}",
            r.pick(&WORDS),
            r.pick(&["pdf", "zip", "png", "deb"])
        )
    });
    // Videos, the hidden folders
    b.section(1.0);
    let videos = b.dir(root, "Videos", 30);
    b.files(videos, 40, 1_400_000_000, 30, 900, &|r, k| {
        format!("{}-{k}.mkv", r.pick(&WORDS))
    });
    let config = b.dir(root, ".config", 1);
    for app in ["nvim", "fish", "git", "kitty", "axross", "mpv"] {
        let app_age = b.rng.range(1, 400) as i64;
        let d = b.dir(config, app, app_age);
        b.files(d, 6, 3_000, 10, 300, &|r, _| {
            format!("{}.toml", r.pick(&WORDS))
        });
    }
    let cache = b.dir(root, ".cache", 0);
    let left = b.budget.saturating_sub(b.out.len());
    let n = left.min(40_000);
    let mut k = 0;
    while k < n && !b.full() {
        let d = b.dir(cache, &format!("{:02x}", k / 400), 3);
        let m = (n - k).min(400);
        b.files(d, m, 30_000, 0, 60, &|r, j| {
            format!("{:08x}{j}", r.next() as u32)
        });
        k += m;
    }
}

fn nas(b: &mut B) {
    let root = 0;
    let media = b.dir(root, "media", 10);
    let films = b.dir(media, "films", 10);
    for _ in 0..180 {
        let t = title_of(&mut b.rng);
        let year = b.rng.range(1960, 2026);
        let age = b.rng.range(10, 3000) as i64;
        let d = b.dir(films, &format!("{t} ({year})"), age);
        let s = b.rng.size(9_000_000_000);
        b.file(d, &format!("{t}.mkv"), s, age);
        b.file(d, &format!("{t}.srt"), 90_000, age);
        b.file(d, "poster.jpg", 600_000, age);
    }
    let series = b.dir(media, "series", 20);
    for _ in 0..24 {
        let t = title_of(&mut b.rng);
        let series_age = b.rng.range(20, 2000) as i64;
        let sd = b.dir(series, &t, series_age);
        for season in 1..=b.rng.range(1, 7) {
            let age = b.rng.range(20, 2000) as i64;
            let d = b.dir(sd, &format!("Season {season:02}"), age);
            let n = b.rng.range(6, 13) as usize;
            b.files(d, n, 1_300_000_000, age, 10, &|_, k| {
                format!("S{season:02}E{:02}.mkv", k + 1)
            });
        }
    }
    // backups: one huge file - the tallest tower of the town
    let backups = b.dir(root, "backups", 1);
    let vm = b.dir(backups, "vm-images", 200);
    b.file(vm, "archive-2019.qcow2", 1_100_000_000_000, 200);
    b.files(vm, 6, 60_000_000_000, 30, 300, &|r, k| {
        format!("{}-{k}.qcow2", r.pick(&WORDS))
    });
    for host in ["laptop", "desktop", "web-01"] {
        let h = b.dir(backups, host, 1);
        for day in 0..60 {
            if b.full() {
                break;
            }
            let d = b.dir(
                h,
                &format!("2026-{:02}-{:02}", 11 - day / 30, 28 - day % 28),
                day,
            );
            b.files(d, 12, 800_000_000, day, 1, &|r, k| {
                format!("{}-{k}.tar.zst", r.pick(&WORDS))
            });
        }
    }
    let photos = b.dir(root, "photo-archive", 400);
    while !b.full() {
        let age = b.rng.range(400, 5000) as i64;
        let folder = format!("{}-{}", 2000 + age / 365, title_of(&mut b.rng));
        let d = b.dir(photos, &folder, age);
        let n = b.rng.range(30, 300) as usize;
        b.files(d, n, 6_000_000, age, 3, &|_, k| format!("DSC{k:05}.NEF"));
    }
}

fn phone(b: &mut B) {
    let root = 0;
    let dcim = b.dir(root, "DCIM", 0);
    let cam = b.dir(dcim, "Camera", 0);
    let n = (b.budget as f32 * 0.5) as usize;
    b.files(cam, n.min(9_000), 3_500_000, 0, 700, &|r, k| {
        if r.below(10) == 0 {
            format!("PXL_2026{k:06}.mp4")
        } else {
            format!("PXL_2026{k:06}.jpg")
        }
    });
    let shots = b.dir(root, "Pictures", 1);
    let ss = b.dir(shots, "Screenshots", 1);
    b.files(ss, 800, 900_000, 0, 400, &|_, k| {
        format!("Screenshot_{k:05}.png")
    });
    let wa = b.dir(root, "WhatsApp", 0);
    let wm = b.dir(wa, "Media", 0);
    for (f, ext, typical) in [
        ("Images", "jpg", 180_000u64),
        ("Video", "mp4", 9_000_000),
        ("Voice Notes", "opus", 60_000),
        ("Documents", "pdf", 400_000),
    ] {
        let d = b.dir(wm, f, 0);
        b.files(d, 1_500, typical, 0, 600, &|_, k| {
            format!("{f}-{k:05}.{ext}")
        });
    }
    let music = b.dir(root, "Music", 90);
    b.files(music, 300, 8_000_000, 90, 600, &|r, k| {
        format!("{} {k}.mp3", title_of(r))
    });
    let dl = b.dir(root, "Download", 3);
    b.files(dl, 200, 1_500_000, 3, 300, &|r, k| {
        format!("{}-{k}.pdf", r.pick(&WORDS))
    });
    let android = b.dir(root, "Android", 30);
    let data = b.dir(android, "data", 30);
    while !b.full() {
        let app_name = format!("com.{}.{}", b.rng.pick(&WORDS), b.rng.pick(&WORDS));
        let app = b.dir(data, &app_name, 30);
        let n = b.rng.range(10, 400) as usize;
        b.files(app, n, 20_000, 5, 300, &|r, k| {
            format!("{}{k}.dat", r.pick(&WORDS))
        });
    }
}

fn cloud(b: &mut B) {
    let root = 0;
    let logs = b.dir(root, "logs", 0);
    // many small logs, a folder an hour: the newest glow
    'days: for day in 0..30 {
        let d = b.dir(logs, &format!("2026-11-{:02}", 30 - day), day);
        for hour in 0..24 {
            if b.full() {
                break 'days;
            }
            let h = b.dir(d, &format!("{hour:02}"), day);
            let n = b.rng.range(20, 60) as usize;
            b.files(h, n, 40_000, day, 1, &|_, k| {
                format!("access-{k:03}.json.gz")
            });
        }
    }
    let assets = b.dir(root, "static", 40);
    for kind in ["img", "video", "fonts", "css", "js"] {
        let d = b.dir(assets, kind, 40);
        let (ext, typical) = match kind {
            "img" => ("webp", 120_000u64),
            "video" => ("mp4", 40_000_000),
            "fonts" => ("woff2", 60_000),
            "css" => ("css", 30_000),
            _ => ("js", 80_000),
        };
        b.files(d, 600, typical, 40, 400, &|r, k| {
            format!("{}-{k:04}.{ext}", r.pick(&WORDS))
        });
    }
    let db = b.dir(root, "db-dumps", 0);
    b.files(db, 90, 30_000_000_000, 0, 90, &|_, k| {
        format!("shop-{k:03}.sql.gz")
    });
    let data = b.dir(root, "datasets", 100);
    while !b.full() {
        let folder = title_of(&mut b.rng);
        let d = b.dir(data, &folder, 100);
        let n = b.rng.range(20, 200) as usize;
        b.files(d, n, 200_000_000, 100, 300, &|_, k| {
            format!("part-{k:05}.parquet")
        });
    }
}

fn server(b: &mut B) {
    let root = 0;
    let etc = b.dir(root, "etc", 20);
    for d in [
        "nginx",
        "systemd",
        "ssh",
        "postgresql",
        "letsencrypt",
        "cron.d",
    ] {
        let conf_age = b.rng.range(5, 400) as i64;
        let dd = b.dir(etc, d, conf_age);
        b.files(dd, 12, 3_000, 20, 400, &|r, _| {
            format!("{}.conf", r.pick(&WORDS))
        });
    }
    let var = b.dir(root, "var", 0);
    let log = b.dir(var, "log", 0);
    for svc in ["nginx", "postgresql", "app", "auth", "journal"] {
        let d = b.dir(log, svc, 0);
        b.file(d, &format!("{svc}.log"), 80_000_000, 0);
        b.files(d, 30, 20_000_000, 1, 30, &|_, k| {
            format!("{svc}.log.{}.gz", k + 1)
        });
    }
    let lib = b.dir(var, "lib", 3);
    let pg = b.dir(lib, "postgresql", 0);
    b.files(pg, 2_000, 1_073_741_824 / 8, 0, 10, &|_, k| {
        format!("{}", 16384 + k)
    });
    let srv = b.dir(root, "srv", 2);
    let www = b.dir(srv, "www", 2);
    project(b, www, "shop-frontend", "web", 2, 8_000);
    let home = b.dir(root, "home", 50);
    let deploy = b.dir(home, "deploy", 1);
    let releases = b.dir(deploy, "releases", 1);
    while !b.full() {
        let age = b.rng.range(1, 600) as i64;
        let release = format!("2026{:04}-{}", age, b.rng.range(1000, 9999));
        let r = b.dir(releases, &release, age);
        let n = b.rng.range(50, 300) as usize;
        b.files(r, n, 30_000, age, 1, &|r, k| {
            format!("{}{k}.py", r.pick(&WORDS))
        });
    }
}

/// The entries of `place` (parents before children; node ids from 1, the
/// root 0), the same for the same `seed`; ages counted back from `now`
/// (seconds since 1970). `scale` multiplies the number of entries.
pub fn entries(place: Place, seed: u64, scale: f32, now: i64) -> Vec<Entry> {
    let budget = ((ENTRIES as f32 * place.share() * scale.max(0.01)) as usize).max(500);
    let mut b = B {
        out: Vec::with_capacity(budget + 1000),
        rng: Rng(seed ^ (place as u64 + 1).wrapping_mul(0x2545_f491_4f6c_dd1d)),
        now,
        budget,
        cap: usize::MAX,
    };
    match place {
        Place::Home => home(&mut b),
        Place::Nas => nas(&mut b),
        Place::Phone => phone(&mut b),
        Place::Cloud => cloud(&mut b),
        Place::Server => server(&mut b),
    }
    b.out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_town_is_made_from_its_seed_with_its_landmarks() {
        let now = 1_795_000_000;
        let a = entries(Place::Home, 7, 0.2, now);
        let b = entries(Place::Home, 7, 0.2, now);
        assert_eq!(a.len(), b.len());
        assert!(
            a.iter()
                .zip(&b)
                .all(|(x, y)| x.name == y.name && x.size == y.size)
        );
        let c = entries(Place::Home, 8, 0.2, now);
        assert!(
            a.iter().zip(&c).any(|(x, y)| x.size != y.size),
            "another seed"
        );
        // parents before children
        for (i, e) in a.iter().enumerate() {
            assert!((e.parent as usize) <= i, "{i}");
        }
        let names: Vec<String> = a
            .iter()
            .map(|e| e.name.to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().any(|n| n == "level-60"), "the deep folder");
        assert!(names.iter().any(|n| n == "node_modules"), "the tiny files");
        // a corner changed a moment ago
        assert!(
            a.iter()
                .any(|e| now - e.mtime < 2 * DAY && e.kind == Kind::File)
        );
        let nas = entries(Place::Nas, 7, 0.2, now);
        let biggest = nas.iter().map(|e| e.size).max().unwrap();
        assert!(biggest >= 1_000_000_000_000, "the huge file");
        // every place has its entries; the whole town a few hundred thousand
        let all: usize = PLACES.iter().map(|p| entries(*p, 7, 1.0, now).len()).sum();
        assert!((200_000..400_000).contains(&all), "{all}");
    }
}
