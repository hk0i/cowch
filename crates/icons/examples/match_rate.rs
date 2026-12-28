//! `match_rate <crops.csv> [catalog.toml]`: each CSV line is `image,kind,x,y,w,h,expected`.
//! Prints each guess and the hit rate per kind; crop paths stay outside the repo.

use anyhow::Result;
use cowch_icons::{fingerprint, nearest, Catalog, Kind};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let catalog_path = args.get(2).map_or("assets/icon-fingerprints.toml", |s| s.as_str());
    let catalog: Catalog = toml::from_str(&std::fs::read_to_string(catalog_path)?)?;
    let mut tally = std::collections::BTreeMap::<String, (u32, u32)>::new();
    for line in std::fs::read_to_string(&args[1])?.lines().filter(|l| !l.is_empty()) {
        let f: Vec<&str> = line.split(',').collect();
        let kind: Kind = toml::Value::String(f[1].into()).try_into()?;
        let n = |i: usize| f[i].parse::<u32>();
        let img = image::open(f[0])?.to_rgb8();
        let crop = image::imageops::crop_imm(&img, n(2)?, n(3)?, n(4)?, n(5)?).to_image();
        let guess = nearest(&fingerprint(&crop), &catalog.icons, kind, u32::MAX);
        let (name, dist) = guess.map_or(("-", 0), |(e, d)| (e.name.as_str(), d));
        let hit = name == f[6];
        println!("{} {:?} {} -> {name} ({dist}) {}", f[0], kind, f[6], if hit { "ok" } else { "MISS" });
        let t = tally.entry(f[1].into()).or_default();
        t.0 += hit as u32;
        t.1 += 1;
    }
    for (kind, (hits, total)) in tally {
        println!("{kind}: {hits}/{total}");
    }
    Ok(())
}
