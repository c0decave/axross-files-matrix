//! "Items below flicker when flying high", as review 7 found it: a dive
//! high over a big city (W held, 1256 m up, 200 000 files) at the frame
//! rates real screens run at, 1920 x 1080 with four samples a pixel (the
//! owner's OpenGL: `WGPU_BACKEND=gl`). Fine detail streaming past - lit
//! windows, specks, the edges' glow - aliased into shimmer: pixels of the
//! view below that turn bright and back (or dark and back) within two
//! frames. Measured: the share of such pixels a frame and the 8 x 8 cells
//! that do it (what the eye sees as a flicker). `SHIMMER` lines.
//! AFM_SHIMMER_FPS (120,240), AFM_SHIMMER_SIZE (1920x1080),
//! AFM_SHIMMER_SECONDS (1.5); AFM_SHIMMER_SHOTS=DIR keeps a frame and a
//! map of where it shimmered.

mod support;

use axross_files_matrix::math::vec3;
use support::{Scratch, options};

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(d)
}

fn lum(img: &image::RgbaImage) -> Vec<f32> {
    img.pixels()
        .map(|p| {
            let l = |v: u8| support::m11::lin(v);
            0.2126 * l(p[0]) + 0.7152 * l(p[1]) + 0.0722 * l(p[2])
        })
        .collect()
}

/// A dive at `fps`: the share of the view below whose pixels go A-B-A in
/// two frames (per frame), and the 8 x 8 cells that do (in all).
fn dive(fps: f32, w: f32, hgt: f32, seconds: f32) -> (f64, usize) {
    let s = Scratch::new(&format!("shimmer-{fps}"));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(
        s.0.join("config/settings.json"),
        br#"{"hint_seen": true, "msaa": true, "rain": false}"#,
    )
    .unwrap();
    let mut o = options(&s);
    o.synthetic = Some(200_000);
    o.hardware = false;
    o.fixed_lod = false;
    o.lod_frame_ms = Some(25.0);
    o.step = Some(1.0 / fps);
    let mut h = support::harness(o, egui::vec2(w, hgt));
    support::settle(&mut h);
    let (c, side) = h
        .state_mut()
        .islands
        .iter()
        .find_map(|i| i.city.as_ref().map(|c| (c.center(), c.side())))
        .unwrap();
    {
        let app = h.state_mut();
        app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
        app.look_from(
            c + vec3(-side * 0.6, side * 0.5, -side * 0.6),
            c + vec3(side * 0.1, 0.0, side * 0.1),
        );
    }
    // (the pointer at the edge: no hover light)
    h.hover_at(egui::pos2(w - 3.0, hgt * 0.5));
    for _ in 0..(0.5 * fps) as usize {
        h.step();
        let _ = h.render();
    }
    let frames = (seconds * fps) as usize;
    let mut hist: Vec<Vec<f32>> = Vec::new();
    let (mut px_all, mut cells_all) = (0usize, 0usize);
    let mut map: Vec<u32> = Vec::new();
    let mut kept = None;
    h.key_down(egui::Key::W);
    for k in 0..frames {
        h.step();
        let img = h.render().expect("rendered");
        let (iw, ih) = (img.width() as usize, img.height() as usize);
        if k == frames / 2 {
            kept = Some(img.clone());
        }
        hist.push(lum(&img));
        if hist.len() > 3 {
            hist.remove(0);
        }
        if map.is_empty() {
            map = vec![0; iw * ih];
        }
        if hist.len() < 3 {
            continue;
        }
        let (a, b, cc) = (&hist[0], &hist[1], &hist[2]);
        let (y0, y1) = (ih * 35 / 100, ih * 95 / 100);
        for y in y0..y1 {
            for x in 0..iw {
                let i = y * iw + x;
                let (d1, d2) = (b[i] - a[i], cc[i] - b[i]);
                if d1.abs() > 0.12
                    && d2.abs() > 0.12
                    && d1.signum() != d2.signum()
                    && (cc[i] - a[i]).abs() < 0.04
                {
                    px_all += 1;
                    map[i] += 1;
                }
            }
        }
        let cs = 8;
        for cy in y0 / cs..y1 / cs {
            for cx in 0..iw / cs {
                let mean = |v: &Vec<f32>| {
                    let mut s = 0.0;
                    for y in 0..cs {
                        for x in 0..cs {
                            s += v[(cy * cs + y) * iw + cx * cs + x];
                        }
                    }
                    s / (cs * cs) as f32
                };
                let (ma, mb, mc) = (mean(a), mean(b), mean(cc));
                let (d1, d2) = (mb - ma, mc - mb);
                if d1.abs() > 0.03
                    && d2.abs() > 0.03
                    && d1.signum() != d2.signum()
                    && (mc - ma).abs() < 0.01
                {
                    cells_all += 1;
                }
            }
        }
    }
    h.key_up(egui::Key::W);
    let below = (hgt as usize * 60 / 100) * w as usize;
    let share = px_all as f64 / (frames.max(3) - 2) as f64 / below as f64;
    eprintln!(
        "SHIMMER dive {fps} fps {w}x{hgt} ({:?}): {:.4} % of the view below A-B-A a frame; {cells_all} 8x8 cells in all; eye {:.0} m up at the end",
        std::env::var("WGPU_BACKEND").ok(),
        share * 100.0,
        h.state_mut().camera.pos.y
    );
    if let Some(dir) = std::env::var_os("AFM_SHIMMER_SHOTS") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        if let Some(img) = kept {
            img.save(dir.join(format!("shimmer-{fps}-mid.png")))
                .unwrap();
        }
        let mx = (*map.iter().max().unwrap_or(&1)).max(1);
        let m = image::GrayImage::from_fn(w as u32, hgt as u32, |x, y| {
            let v = map[(y * w as u32 + x) as usize];
            image::Luma([((v as f32 / mx as f32).sqrt() * 255.0) as u8])
        });
        m.save(dir.join(format!("shimmer-{fps}-map.png"))).unwrap();
    }
    (share, cells_all)
}

#[test]
fn a_dive_high_over_the_city_does_not_shimmer() {
    if !support::gpu_available() {
        return;
    }
    let (w, hgt) = match std::env::var("AFM_SHIMMER_SIZE").ok().as_deref() {
        Some(s) => {
            let (a, b) = s.split_once('x').expect("WxH");
            (a.parse().unwrap(), b.parse().unwrap())
        }
        None => (1920.0, 1080.0),
    };
    let seconds = env("AFM_SHIMMER_SECONDS", 1.5f32);
    let rates = std::env::var("AFM_SHIMMER_FPS").unwrap_or("120,240".into());
    for fps in rates.split(',').filter_map(|f| f.parse::<f32>().ok()) {
        let (share, _) = dive(fps, w, hgt, seconds);
        // (before the calming: 1.32 % at 120 frames a second here - 1.73 %
        // in review 7 - and 0.14 % at 240; after it 0.04 % and 0.005 %)
        assert!(share < 0.002, "{fps} fps: {:.4} %", share * 100.0);
    }
}
