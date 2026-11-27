//! Hostile files of review 7, made here (its `gen7.py`): an archive whose
//! entry names are 64 KB of control bytes, a small tgz of 12 000 long
//! names, a PDF whose every object starts an unended hex string, a PNG
//! whose colour profile inflates to hundreds of megabytes, UTF-32 text and
//! a UTF-8 mark before binary bytes.
#![allow(dead_code)]

use std::io::Write;

fn le16(v: usize) -> [u8; 2] {
    (v as u16).to_le_bytes()
}
fn le32(v: u64) -> [u8; 4] {
    (v as u32).to_le_bytes()
}

fn zip_cd_entry(name: &[u8]) -> Vec<u8> {
    let mut e = b"PK\x01\x02".to_vec();
    for v in [20usize, 20, 0, 0, 0, 0] {
        e.extend_from_slice(&le16(v));
    }
    e.extend_from_slice(&le32(0)); // crc
    e.extend_from_slice(&le32(0)); // compressed
    e.extend_from_slice(&le32(0)); // size
    e.extend_from_slice(&le16(name.len()));
    for v in [0usize, 0, 0, 0] {
        e.extend_from_slice(&le16(v));
    }
    e.extend_from_slice(&le32(0)); // attributes
    e.extend_from_slice(&le32(0)); // offset
    e.extend_from_slice(name);
    e
}

/// 240 entries, each named with 65 535 bytes of 0x01 (15 MB): every name
/// 262 140 characters once escaped - a row past the GPU's buffer limit.
pub fn zip_ctrl_names() -> Vec<u8> {
    let mut cd = Vec::new();
    for _ in 0..240 {
        cd.extend(zip_cd_entry(&[1u8; 65_535]));
    }
    let mut out = b"PK\x03\x04".to_vec();
    out.extend_from_slice(&[0u8; 26]);
    let off = out.len() as u64;
    let size = cd.len() as u64;
    out.extend(cd);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&le16(240));
    out.extend_from_slice(&le16(240));
    out.extend_from_slice(&le32(size));
    out.extend_from_slice(&le32(off));
    out.extend_from_slice(&[0, 0]);
    out
}

fn tar_header(name: &[u8], size: u64, kind: u8) -> [u8; 512] {
    let mut h = [0u8; 512];
    let n = name.len().min(100);
    h[..n].copy_from_slice(&name[..n]);
    h[100..108].copy_from_slice(b"0000644\0");
    h[124..136].copy_from_slice(format!("{size:011o}\0").as_bytes());
    h[156] = kind;
    h[257..263].copy_from_slice(b"ustar\0");
    h[148..156].copy_from_slice(b"        ");
    let sum: u32 = h.iter().map(|&b| b as u32).sum();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    h
}

/// 12 000 GNU long names of 4 095 control bytes, gzipped: about 200 KB.
pub fn tgz_long_ctrl_names() -> Vec<u8> {
    let mut t = Vec::new();
    let mut name = vec![2u8; 4095];
    name.push(0);
    for i in 0..12_000 {
        t.extend_from_slice(&tar_header(b"././@LongLink", name.len() as u64, b'L'));
        t.extend_from_slice(&name);
        t.resize(t.len().div_ceil(512) * 512, 0);
        t.extend_from_slice(&tar_header(format!("x{i}").as_bytes(), 0, b'0'));
    }
    t.extend_from_slice(&[0u8; 1024]);
    let mut gz = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
    gz.extend(miniz_oxide::deflate::compress_to_vec(&t, 9));
    let crc = crc32(&t);
    gz.extend_from_slice(&crc.to_le_bytes());
    gz.extend_from_slice(&(t.len() as u32).to_le_bytes());
    gz
}

fn crc32(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for &x in b {
        c ^= x as u32;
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

/// `1 0obj<` three million times: every object an unended hex string (a
/// re-scan of megabytes from each, once).
pub fn pdf_hex_reparse() -> Vec<u8> {
    let mut out = b"%PDF-1.4\n".to_vec();
    for _ in 0..(3 << 20) {
        out.extend_from_slice(b"1 0obj<");
    }
    out
}

fn png_chunk(kind: &[u8], data: &[u8]) -> Vec<u8> {
    let mut c = (data.len() as u32).to_be_bytes().to_vec();
    c.extend_from_slice(kind);
    c.extend_from_slice(data);
    let mut both = kind.to_vec();
    both.extend_from_slice(data);
    c.extend_from_slice(&crc32(&both).to_be_bytes());
    c
}

/// A 16 x 16 PNG with an iCCP chunk inflating to `mb` megabytes.
pub fn png_iccp_bomb(mb: usize) -> Vec<u8> {
    let small = axross_files_matrix::samples::png(16, 16, 1);
    // (zeros deflated block by block: no buffer of `mb` megabytes)
    let mut z = flate_zeros(mb);
    let mut data = b"p\0\0".to_vec();
    data.append(&mut z);
    let mut out = small[..33].to_vec();
    out.extend(png_chunk(b"iCCP", &data));
    out.extend_from_slice(&small[33..]);
    out
}

/// A zlib stream of `mb` megabytes of zeros, made a megabyte at a time.
fn flate_zeros(mb: usize) -> Vec<u8> {
    use miniz_oxide::deflate::core::{
        CompressorOxide, TDEFLFlush, compress_to_output, create_comp_flags_from_zip_params,
    };
    let mut c = CompressorOxide::new(create_comp_flags_from_zip_params(9, 15, 0));
    let mut out = Vec::new();
    let block = vec![0u8; 1 << 20];
    for k in 0..mb {
        let flush = if k + 1 == mb {
            TDEFLFlush::Finish
        } else {
            TDEFLFlush::None
        };
        let _ = compress_to_output(&mut c, &block, flush, |o| {
            out.extend_from_slice(o);
            true
        });
    }
    out
}

/// UTF-32 little-endian text with its mark.
pub fn utf32le_bom() -> Vec<u8> {
    let mut out = vec![0xff, 0xfe, 0, 0];
    for _ in 0..200 {
        for c in "UTF-32 little-endian text\n".chars() {
            out.extend_from_slice(&(c as u32).to_le_bytes());
        }
    }
    out
}

/// UTF-8's mark, then 10 000 random bytes.
pub fn utf8bom_binary() -> Vec<u8> {
    let mut out = vec![0xef, 0xbb, 0xbf];
    let mut x = 0x2545_f491_4f6c_dd1du64;
    for _ in 0..10_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push((x >> 24) as u8);
    }
    out
}

fn varint(v: u64) -> Vec<u8> {
    if v < 0x80 {
        return vec![v as u8];
    }
    let mut b = Vec::new();
    let mut v = v;
    while v > 0 {
        b.push((v & 0x7f) as u8);
        v >>= 7;
    }
    b.reverse();
    let n = b.len();
    b.iter()
        .enumerate()
        .map(|(k, x)| if k + 1 < n { x | 0x80 } else { *x })
        .collect()
}

/// Review 8's SQLite file of 128 KiB (pages of 64 KiB): page 1 a schema
/// leaf of 2000 cells, each claiming a payload of some 330 KB that
/// overflows to page 2 - whose overflow pointer is page 2 itself. It held
/// 281 MB.
pub fn sqlite_overflow_loop() -> Vec<u8> {
    let ps = 65536usize;
    let u = ps as u64;
    let m = ((u - 12) * 32 / 255) - 23;
    // (a total past what fits on the page: the local part is m)
    let total = m + 65531 + (u - 4) * 4;
    let mut p1 = vec![0u8; ps];
    p1[..16].copy_from_slice(b"SQLite format 3\0");
    p1[16..18].copy_from_slice(&1u16.to_be_bytes());
    p1[18] = 1;
    p1[19] = 1;
    p1[21] = 64;
    p1[22] = 32;
    p1[23] = 32;
    p1[28..32].copy_from_slice(&2u32.to_be_bytes());
    p1[44..48].copy_from_slice(&4u32.to_be_bytes());
    p1[56..60].copy_from_slice(&1u32.to_be_bytes());
    let h = 100;
    p1[h] = 0x0d;
    let cells = 2000usize;
    p1[h + 3..h + 5].copy_from_slice(&(cells as u16).to_be_bytes());
    let mut cell = varint(total);
    cell.extend(varint(1));
    for i in 0..cells {
        let at = 4200 + 16 * i;
        p1[h + 8 + 2 * i..h + 10 + 2 * i].copy_from_slice(&(at as u16).to_be_bytes());
        p1[at..at + cell.len()].copy_from_slice(&cell);
        let ov = at + cell.len() + m as usize;
        p1[ov..ov + 4].copy_from_slice(&2u32.to_be_bytes());
    }
    let mut p2 = vec![0x41u8; ps];
    p2[..4].copy_from_slice(&2u32.to_be_bytes());
    p1.extend(p2);
    p1
}

/// Writes them into `dir` (to open them by hand).
pub fn write_all(dir: &std::path::Path) {
    for (name, bytes) in [
        ("zip-ctrl-names.zip", zip_ctrl_names()),
        ("tgz-long-ctrl-names.tar.gz", tgz_long_ctrl_names()),
    ] {
        std::fs::File::create(dir.join(name))
            .and_then(|mut f| f.write_all(&bytes))
            .unwrap();
    }
}
