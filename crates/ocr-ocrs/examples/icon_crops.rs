//! Dev-only: crops hero, role and rank icons from boards and clusters them for labelling.
//! Usage: `cargo run --release -p cowch-ocr-ocrs --example icon_crops -- <samples/ref> <out> [extra-folder]`
//! Writes `<out>/crops/`, `<out>/tiles/`, `<out>/sheet-<kind>.png` and `<out>/clusters.csv`.

use cowch_icons::{distance, fingerprint, Fingerprint, Kind};
use cowch_ocr_ocrs::layout::{self, Rect};
use image::{imageops, RgbImage};
use std::path::{Path, PathBuf};

const TILE: u32 = 96;
const EXAMPLES_PER_TILE: usize = 3;
const SHEET_COLUMNS: u32 = 8;
/// Most lit pixels a text column has in the rank corner; icon columns have more.
const RANK_TEXT_MAX: u32 = 40;

struct Crop {
    kind: Kind,
    file: String,
    fp: Fingerprint,
    img: RgbImage,
}

fn cut(img: &RgbImage, r: Rect) -> RgbImage {
    imageops::crop_imm(img, r.x, r.y, r.w, r.h).to_image()
}

/// Rank tier icons in the "MATCH RANK RANGE" corner: columns with more lit pixels than any text.
fn rank_icons(img: &RgbImage) -> Vec<Rect> {
    let (w, h) = img.dimensions();
    let (x0, y1) = (w * 7 / 8, h / 6);
    let on = |x: u32, y: u32| img.get_pixel(x, y).0.iter().max().unwrap() > &90;
    let tall = |x: u32| (0..y1).filter(|&y| on(x, y)).count() as u32 > RANK_TEXT_MAX;
    let mut cols: Vec<(u32, u32)> = Vec::new();
    for x in x0..w {
        if !tall(x) {
            continue;
        }
        match cols.last_mut() {
            Some(c) if x <= c.1 + 4 => c.1 = x + 1,
            _ => cols.push((x, x + 1)),
        }
    }
    cols.into_iter()
        .filter(|c| c.1 - c.0 >= 25)
        .filter_map(|(a, b)| {
            let ys: Vec<u32> = (0..y1).filter(|&y| (a..b).any(|x| on(x, y))).collect();
            let (top, bottom) = (*ys.first()?, *ys.last()?);
            Some(Rect {
                x: a,
                y: top,
                w: b - a,
                h: bottom + 1 - top,
            })
        })
        .collect()
}

fn boards(refs: &Path, extra: Option<&Path>) -> anyhow::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for line in std::fs::read_to_string(refs.join("labels.csv"))?
        .lines()
        .skip(1)
    {
        let f: Vec<&str> = line.split(',').collect();
        if f.get(2) == Some(&"1") {
            out.push(refs.join(format!("{}.jpg", f[0])));
        }
    }
    if let Some(dir) = extra {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "jpg" || e == "png"))
            .collect();
        files.sort();
        out.extend(files);
    }
    Ok(out)
}

/// Leader clustering: a crop joins the first cluster whose leader is within `max`.
fn cluster(crops: &[&Crop], max: u32) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, c) in crops.iter().enumerate() {
        let zones = c.kind != Kind::Role;
        match groups
            .iter_mut()
            .map(|g| (distance(&crops[g[0]].fp, &c.fp, zones), g))
            .filter(|(d, _)| *d <= max)
            .min_by_key(|(d, _)| *d)
        {
            Some((_, g)) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.len()));
    groups
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let refs = PathBuf::from(&args[0]);
    let out = PathBuf::from(&args[1]);
    let extra = args.get(2).map(PathBuf::from);
    for d in ["hero", "role", "rank"] {
        std::fs::create_dir_all(out.join("tiles").join(d))?;
        std::fs::create_dir_all(out.join("crops").join(d))?;
    }
    let mut crops = Vec::new();
    let (mut seen, mut used) = (0, 0);
    for path in boards(&refs, extra.as_deref())? {
        let img = image::open(&path)?.to_rgb8();
        let from_extra = !path.starts_with(&refs);
        seen += 1;
        if from_extra && !cowch_core::detect::is_scoreboard(&img) {
            continue;
        }
        let Ok(layout) = layout::locate(&img) else {
            println!("{}: no layout", path.display());
            continue;
        };
        used += 1;
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        let mut rects = Vec::new();
        for (t, table) in layout.tables.iter().enumerate() {
            for (r, row) in table.iter().enumerate() {
                rects.push((Kind::Hero, format!("{stem}_{t}{r}"), row.hero));
                rects.push((Kind::Role, format!("{stem}_{t}{r}"), row.role));
            }
        }
        for (i, r) in rank_icons(&img).into_iter().enumerate() {
            rects.push((Kind::Rank, format!("{stem}_{i}"), r));
        }
        for (kind, name, r) in rects {
            let img = cut(&img, r);
            let file = format!("crops/{}/{name}.png", kind_name(kind));
            img.save(out.join(&file))?;
            let fp = if kind == Kind::Role {
                fingerprint(&glyph_mask(&img))
            } else {
                fingerprint(&img)
            };
            crops.push(Crop {
                kind,
                file,
                fp,
                img,
            });
        }
    }
    let mut csv = String::from("cluster,kind,name,count,example\n");
    let mut n = 0;
    for (kind, max) in [(Kind::Hero, 20), (Kind::Role, 6), (Kind::Rank, 14)] {
        let of_kind: Vec<&Crop> = crops.iter().filter(|c| c.kind == kind).collect();
        let groups = cluster(&of_kind, max);
        let first = n + 1;
        for g in &groups {
            n += 1;
            let mut tile = RgbImage::new(TILE * EXAMPLES_PER_TILE as u32, TILE);
            for (slot, &i) in g.iter().take(EXAMPLES_PER_TILE).enumerate() {
                let small =
                    imageops::resize(&of_kind[i].img, TILE, TILE, imageops::FilterType::Triangle);
                imageops::replace(&mut tile, &small, slot as i64 * TILE as i64, 0);
            }
            tile.save(out.join(format!("tiles/{}/{n:03}.png", kind_name(kind))))?;
            csv += &format!(
                "{n},{},,{},{}\n",
                kind_name(kind),
                g.len(),
                of_kind[g[0]].file
            );
        }
        println!(
            "{}: {} crops, {} clusters",
            kind_name(kind),
            of_kind.len(),
            groups.len()
        );
        if !groups.is_empty() {
            sheet(&out, kind_name(kind), first, groups.len())?;
        }
    }
    std::fs::write(out.join("clusters.csv"), csv)?;
    println!("boards: {used} of {seen}");
    Ok(())
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Hero => "hero",
        Kind::Role => "role",
        Kind::Rank => "rank",
    }
}

/// Numbered grid of tiles `first..first+count` via ffmpeg (no image text rendering in-crate).
fn sheet(out: &Path, kind: &str, first: usize, count: usize) -> anyhow::Result<()> {
    let rows = (count as u32).div_ceil(SHEET_COLUMNS);
    let filter = format!(
        "drawtext=text='%{{eif\\:n+{first}\\:d}}':x=4:y=4:fontsize=22:fontcolor=yellow:box=1:boxcolor=black,tile={SHEET_COLUMNS}x{rows}:padding=4"
    );
    let status = std::process::Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-y",
            "-start_number",
            &first.to_string(),
            "-i",
        ])
        .arg(out.join(format!("tiles/{kind}/%03d.png")))
        .args(["-vf", &filter, "-frames:v", "1"])
        .arg(out.join(format!("sheet-{kind}.png")))
        .status()?;
    anyhow::ensure!(status.success(), "ffmpeg failed");
    Ok(())
}

/// White role glyph on black, so the user-set team colour does not move the hash.
fn glyph_mask(img: &RgbImage) -> RgbImage {
    RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y).0;
        let white = p.iter().min().unwrap() > &180;
        image::Rgb([if white { 255 } else { 0 }; 3])
    })
}
