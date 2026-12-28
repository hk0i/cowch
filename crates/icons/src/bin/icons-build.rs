//! Dev tool: `icons-build [icon-sources] [assets/icon-fingerprints.toml]`.
//! Reads `<sources>/{hero,role,rank}/<name>.png` and writes their fingerprints.

use anyhow::Result;
use cowch_icons::{fingerprint, Catalog, Entry, Kind};
use image::{Rgba, RgbaImage};
use std::path::Path;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let sources = Path::new(args.get(1).map_or("icon-sources", |s| s.as_str()));
    let out = args.get(2).map_or("assets/icon-fingerprints.toml", |s| s.as_str());
    let mut catalog = Catalog::default();
    for (dir, kind) in [("hero", Kind::Hero), ("role", Kind::Role), ("rank", Kind::Rank)] {
        let Ok(read) = std::fs::read_dir(sources.join(dir)) else { continue };
        let mut paths: Vec<_> = read.filter_map(|e| e.ok().map(|e| e.path())).collect();
        paths.sort();
        for path in paths.iter().filter(|p| p.extension().is_some_and(|x| x == "png")) {
            let img = flatten_on_black(&image::open(path)?.to_rgba8());
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            catalog.icons.push(Entry { name, kind, fingerprint: fingerprint(&img) });
        }
    }
    std::fs::write(out, toml::to_string(&catalog)?)?;
    println!("wrote {} icons to {out}", catalog.icons.len());
    Ok(())
}

/// Transparent pixels become black, close to the dark scoreboard behind icons.
fn flatten_on_black(img: &RgbaImage) -> image::RgbImage {
    image::RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let Rgba([r, g, b, a]) = *img.get_pixel(x, y);
        let k = |c: u8| (c as u16 * a as u16 / 255) as u8;
        image::Rgb([k(r), k(g), k(b)])
    })
}
