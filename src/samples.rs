//! Small files of every kind the viewer shows, made up in memory: the
//! demo's content (a picture for a photo, a tone for a song, a page for a
//! PDF) and the tests' cases. Each is a real file of its format, as small
//! as it can be.

use std::io::Write;

/// A picture `w` x `h` as PNG (a gradient and a ring, by `seed`).
pub fn png(w: u32, h: u32, seed: u32) -> Vec<u8> {
    let img = picture(w, h, seed);
    let mut out = Vec::new();
    let _ = image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png);
    out
}

/// The same as JPEG.
pub fn jpeg(w: u32, h: u32, seed: u32) -> Vec<u8> {
    let img = picture(w, h, seed);
    let mut out = Vec::new();
    let _ = image::DynamicImage::ImageRgb8(img).write_to(
        &mut std::io::Cursor::new(&mut out),
        image::ImageFormat::Jpeg,
    );
    out
}

fn picture(w: u32, h: u32, seed: u32) -> image::RgbImage {
    let s = seed as f32 * 0.37;
    image::RgbImage::from_fn(w, h, |x, y| {
        let (fx, fy) = (x as f32 / w.max(1) as f32, y as f32 / h.max(1) as f32);
        let r = ((fx - 0.5).powi(2) + (fy - 0.5).powi(2)).sqrt();
        let ring = if (r * 9.0 + s).fract() < 0.18 {
            1.0
        } else {
            0.0
        };
        image::Rgb([
            (20.0 + 60.0 * fy) as u8,
            (90.0 + 120.0 * fx * (1.0 - ring * 0.5) + 40.0 * ring) as u8,
            (60.0 + 100.0 * (1.0 - fx) + 60.0 * ring) as u8,
        ])
    })
}

/// A tone of `seconds` (16-bit mono WAV at 8000 Hz, its volume swelling).
pub fn wav(seconds: f32) -> Vec<u8> {
    let rate = 8000u32;
    let n = (seconds * rate as f32) as u32;
    let mut data = Vec::with_capacity(n as usize * 2);
    for i in 0..n {
        let t = i as f32 / rate as f32;
        let env = (t * std::f32::consts::PI / seconds.max(0.01)).sin();
        let v = (t * 440.0 * std::f32::consts::TAU).sin() * env * 0.7;
        data.extend_from_slice(&((v * 32767.0) as i16).to_le_bytes());
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&data);
    out
}

/// An MP3's start: an ID3v2.3 tag (title, artist) and a frame header.
pub fn mp3(title: &str, artist: &str) -> Vec<u8> {
    let frame = |id: &[u8], text: &str| {
        let mut f = Vec::new();
        f.extend_from_slice(id);
        f.extend_from_slice(&((text.len() + 1) as u32).to_be_bytes());
        f.extend_from_slice(&[0, 0, 0]);
        f.extend_from_slice(text.as_bytes());
        f
    };
    let mut tags = frame(b"TIT2", title);
    tags.extend(frame(b"TPE1", artist));
    let n = tags.len();
    let mut out = b"ID3\x03\x00\x00".to_vec();
    out.extend_from_slice(&[
        ((n >> 21) & 0x7f) as u8,
        ((n >> 14) & 0x7f) as u8,
        ((n >> 7) & 0x7f) as u8,
        (n & 0x7f) as u8,
    ]);
    out.extend(tags);
    // MPEG-1 layer III, 128 kbit/s, 44.1 kHz
    for _ in 0..8 {
        out.extend_from_slice(&[0xff, 0xfb, 0x90, 0x64]);
        out.extend_from_slice(&[0u8; 413]);
    }
    out
}

/// A FLAC's start: its STREAMINFO (44.1 kHz stereo, `seconds` long).
pub fn flac(seconds: u32) -> Vec<u8> {
    let rate = 44100u64;
    let total = rate * seconds as u64;
    let mut s = [0u8; 34];
    s[10] = (rate >> 12) as u8;
    s[11] = (rate >> 4) as u8;
    s[12] = ((rate & 0xf) as u8) << 4 | (1 << 1); // 2 channels, bps high bit 0
    s[13] = (15 << 4) | ((total >> 32) & 0xf) as u8; // 16 bits
    s[14..18].copy_from_slice(&(total as u32).to_be_bytes());
    let mut out = b"fLaC".to_vec();
    out.extend_from_slice(&[0x80, 0, 0, 34]);
    out.extend_from_slice(&s);
    out
}

/// An MP4's boxes: ftyp and a moov with its length and picture size.
pub fn mp4(seconds: u32, w: u32, h: u32) -> Vec<u8> {
    let bx = |kind: &[u8], body: &[u8]| {
        let mut b = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        b.extend_from_slice(kind);
        b.extend_from_slice(body);
        b
    };
    let mut mvhd = vec![0u8; 100];
    mvhd[12..16].copy_from_slice(&1000u32.to_be_bytes());
    mvhd[16..20].copy_from_slice(&(seconds * 1000).to_be_bytes());
    let mut tkhd = vec![0u8; 84];
    let n = tkhd.len();
    tkhd[n - 8..n - 4].copy_from_slice(&(w << 16).to_be_bytes());
    tkhd[n - 4..].copy_from_slice(&(h << 16).to_be_bytes());
    let trak = bx(b"trak", &bx(b"tkhd", &tkhd));
    let mut moov_body = bx(b"mvhd", &mvhd);
    moov_body.extend(trak);
    let mut out = bx(b"ftyp", b"isom\0\0\x02\0isomiso2mp41");
    out.extend(bx(b"mdat", &[0u8; 64]));
    out.extend(bx(b"moov", &moov_body));
    out
}

/// A PDF of `pages` pages, each with its lines of text (Flate-compressed
/// content streams, a page tree, an Info dictionary).
pub fn pdf(title: &str, pages: &[Vec<String>]) -> Vec<u8> {
    let mut objs: Vec<Vec<u8>> = Vec::new();
    let n = pages.len();
    // 1 catalogue, 2 pages, 3 font, 4 info, then page + content pairs
    let kids: Vec<String> = (0..n).map(|k| format!("{} 0 R", 5 + 2 * k)).collect();
    objs.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objs.push(format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")).into_bytes());
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec());
    objs.push(
        format!("<< /Title ({title}) /Producer (axross-files-matrix samples) >>").into_bytes(),
    );
    for (k, lines) in pages.iter().enumerate() {
        let mut content = String::from("BT /F1 12 Tf 72 720 Td 14 TL\n");
        for l in lines {
            let esc = l
                .replace('\\', "\\\\")
                .replace('(', "\\(")
                .replace(')', "\\)");
            content.push_str(&format!("({esc}) Tj T*\n"));
        }
        content.push_str("ET\n");
        let z = miniz_oxide::deflate::compress_to_vec_zlib(content.as_bytes(), 6);
        objs.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                6 + 2 * k
            )
            .into_bytes(),
        );
        let mut s =
            format!("<< /Length {} /Filter /FlateDecode >>\nstream\n", z.len()).into_bytes();
        s.extend_from_slice(&z);
        s.extend_from_slice(b"\nendstream");
        objs.push(s);
    }
    let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::new();
    for (k, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", k + 1).as_bytes());
        out.extend_from_slice(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info 4 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    out
}

/// A ZIP of `files` (stored, not compressed).
pub fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let at = out.len() as u32;
        let crc = crc32(data);
        let mut local = Vec::new();
        local.extend_from_slice(b"PK\x03\x04");
        local.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        local.extend_from_slice(&crc.to_le_bytes());
        local.extend_from_slice(&(data.len() as u32).to_le_bytes());
        local.extend_from_slice(&(data.len() as u32).to_le_bytes());
        local.extend_from_slice(&(name.len() as u16).to_le_bytes());
        local.extend_from_slice(&0u16.to_le_bytes());
        local.extend_from_slice(name.as_bytes());
        out.extend(local);
        out.extend_from_slice(data);
        central.extend_from_slice(b"PK\x01\x02");
        central.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&at.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let cd_at = out.len() as u32;
    let cd_len = central.len() as u32;
    out.extend(central);
    out.extend_from_slice(b"PK\x05\x06\0\0\0\0");
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_len.to_le_bytes());
    out.extend_from_slice(&cd_at.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xedb8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// A TAR of `files`.
pub fn tar(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, data) in files {
        let mut h = [0u8; 512];
        h[..name.len().min(100)].copy_from_slice(&name.as_bytes()[..name.len().min(100)]);
        h[100..107].copy_from_slice(b"0000644");
        h[124..135].copy_from_slice(format!("{:011o}", data.len()).as_bytes());
        h[136..147].copy_from_slice(b"00000000000");
        h[156] = b'0';
        h[257..263].copy_from_slice(b"ustar\0");
        h[263..265].copy_from_slice(b"00");
        h[148..156].copy_from_slice(b"        ");
        let sum: u32 = h.iter().map(|&c| c as u32).sum();
        h[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
        out.extend_from_slice(&h);
        out.extend_from_slice(data);
        out.resize(out.len().div_ceil(512) * 512, 0);
    }
    out.extend_from_slice(&[0u8; 1024]);
    out
}

/// `data` gzipped.
pub fn gzip(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];
    out.extend(miniz_oxide::deflate::compress_to_vec(data, 6));
    out.extend_from_slice(&crc32(data).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

fn varint(mut v: u64) -> Vec<u8> {
    if v > 0x00ff_ffff_ffff_ffff {
        // (nine bytes: not needed for these)
        v &= 0x00ff_ffff_ffff_ffff;
    }
    let mut groups = vec![(v & 0x7f) as u8];
    v >>= 7;
    while v > 0 {
        groups.push((v & 0x7f) as u8 | 0x80);
        v >>= 7;
    }
    groups.reverse();
    groups
}

/// A value of an SQLite record.
enum Val<'a> {
    Null,
    Int(i64),
    Text(&'a str),
}

/// A record (SQLite's).
fn record(values: &[Val]) -> Vec<u8> {
    let mut types = Vec::new();
    let mut body = Vec::new();
    for v in values {
        match v {
            Val::Null => types.extend(varint(0)),
            Val::Int(i) => {
                types.extend(varint(6));
                body.extend_from_slice(&i.to_be_bytes());
            }
            Val::Text(t) => {
                types.extend(varint(13 + 2 * t.len() as u64));
                body.extend_from_slice(t.as_bytes());
            }
        }
    }
    let mut out = varint((types.len() + 1) as u64);
    out.extend(types);
    out.extend(body);
    out
}

/// A table leaf page of `cells` (rowid, record), `size` bytes, its
/// header at `at` (100 on page 1).
fn leaf(size: usize, at: usize, cells: &[(i64, Vec<u8>)]) -> Vec<u8> {
    let mut page = vec![0u8; size];
    let mut end = size;
    let mut ptrs = Vec::new();
    for (rowid, rec) in cells {
        let mut c = varint(rec.len() as u64);
        c.extend(varint(*rowid as u64));
        c.extend_from_slice(rec);
        end -= c.len();
        page[end..end + c.len()].copy_from_slice(&c);
        ptrs.push(end as u16);
    }
    page[at] = 0x0d;
    page[at + 3..at + 5].copy_from_slice(&(cells.len() as u16).to_be_bytes());
    page[at + 5..at + 7].copy_from_slice(&(end as u16).to_be_bytes());
    for (k, p) in ptrs.iter().enumerate() {
        page[at + 8 + 2 * k..at + 10 + 2 * k].copy_from_slice(&p.to_be_bytes());
    }
    page
}

/// An SQLite database (format 3) with one table `name` of `rows` (an id,
/// a title, a size) - small enough for one page each.
pub fn sqlite(name: &str, rows: &[(&str, i64)]) -> Vec<u8> {
    sqlite_tables(&[(name, rows)])
}

/// An SQLite database (format 3) of `tables`, each of `rows` (an id, a
/// title, a size) on a page of its own - small enough for one page each.
pub fn sqlite_tables(tables: &[(&str, &[(&str, i64)])]) -> Vec<u8> {
    let size = 4096usize;
    let sqls: Vec<String> = tables
        .iter()
        .map(|(name, _)| {
            format!("CREATE TABLE {name}(id INTEGER PRIMARY KEY, title TEXT, size INTEGER)")
        })
        .collect();
    let schema: Vec<(i64, Vec<u8>)> = tables
        .iter()
        .zip(&sqls)
        .enumerate()
        .map(|(k, ((name, _), sql))| {
            (
                k as i64 + 1,
                record(&[
                    Val::Text("table"),
                    Val::Text(name),
                    Val::Text(name),
                    Val::Int(k as i64 + 2),
                    Val::Text(sql),
                ]),
            )
        })
        .collect();
    let mut p1 = leaf(size, 100, &schema);
    let mut h = Vec::new();
    h.extend_from_slice(b"SQLite format 3\0");
    h.extend_from_slice(&(size as u16).to_be_bytes());
    h.extend_from_slice(&[1, 1, 0, 64, 32, 32]);
    h.extend_from_slice(&1u32.to_be_bytes()); // change counter
    h.extend_from_slice(&(tables.len() as u32 + 1).to_be_bytes()); // pages
    h.extend_from_slice(&[0; 8]); // freelist
    h.extend_from_slice(&1u32.to_be_bytes()); // schema cookie
    h.extend_from_slice(&4u32.to_be_bytes()); // schema format
    h.extend_from_slice(&[0; 4]); // cache size
    h.extend_from_slice(&[0; 4]); // vacuum
    h.extend_from_slice(&1u32.to_be_bytes()); // text: UTF-8
    h.extend_from_slice(&[0; 4]); // user version
    h.extend_from_slice(&[0; 4]); // incremental vacuum
    h.extend_from_slice(&[0; 4]); // application id
    h.extend_from_slice(&[0; 20]); // reserved
    h.extend_from_slice(&1u32.to_be_bytes()); // version-valid-for
    h.extend_from_slice(&3_045_000u32.to_be_bytes()); // SQLite version
    p1[..100].copy_from_slice(&h);
    let mut out = p1;
    for (_, rows) in tables {
        // (the id column is the rowid: stored as NULL in the record)
        let cells: Vec<(i64, Vec<u8>)> = rows
            .iter()
            .enumerate()
            .map(|(k, (t, n))| {
                (
                    k as i64 + 1,
                    record(&[Val::Null, Val::Text(t), Val::Int(*n)]),
                )
            })
            .collect();
        out.extend(leaf(size, 0, &cells));
    }
    out
}

/// A short Markdown file.
pub fn markdown(title: &str) -> Vec<u8> {
    let mut s = Vec::new();
    let _ = write!(
        s,
        "# {title}\n\nA file of the **matrix**: read where it lies.\n\n## Lines\n\n- one\n- two\n\n```\ncode block\n```\n"
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewer::{MemFile, Progress, sqlite};

    /// A database of several tables reads back with each table's rows -
    /// wide titles (three bytes a character) too.
    #[test]
    fn a_database_of_several_tables_reads_back() {
        let wide = "\u{2588}".repeat(32);
        let full: Vec<(&str, i64)> = (0..30).map(|k| (wide.as_str(), k)).collect();
        let db = sqlite_tables(&[("a", &full[..]), ("b", &[][..]), ("c", &[("x", 1)][..])]);
        let (tables, _) =
            sqlite::read_db(&MemFile(db, "t.sqlite".into()), &Progress::default()).expect("read");
        let rows: Vec<usize> = tables.iter().map(|t| t.rows.len()).collect();
        assert_eq!(rows, vec![30, 0, 1], "{tables:?}");
    }
}
