//! Dev tool: `icons-build <samples/icons> [assets/icon-fingerprints.toml] [--holdout]`.
//! Turns the user-labelled clusters of `icon_crops` into fingerprints. `--holdout` builds from the
//! earlier half of the boards (by name, so by date), reports the match rate on the other half and writes nothing.

use anyhow::{Context, Result};
use cowch_icons::{fingerprint, nearest, role_fingerprint, Catalog, Entry, Fingerprint, Kind};
use std::collections::HashMap;
use std::path::Path;

/// A crop this close to a kept fingerprint of the same name adds nothing.
const DEDUP_DISTANCE: u32 = 6;
/// Same as `HERO_MAX_DISTANCE` and `ROLE_MAX_DISTANCE` in `cowch_ocr_ocrs::board`.
const HERO_MAX: u32 = 24;
const ROLE_MAX: u32 = 12;

struct Sample {
    board: String,
    kind: Kind,
    name: String,
    fp: Fingerprint,
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = Path::new(args.first().map_or("samples/icons", String::as_str));
    let out = args
        .get(1)
        .filter(|a| *a != "--holdout")
        .map_or("assets/icon-fingerprints.toml", String::as_str);
    let samples = load(dir)?;
    if args.iter().any(|a| a == "--holdout") {
        let mut boards: Vec<&str> = samples.iter().map(|s| s.board.as_str()).collect();
        boards.sort();
        boards.dedup();
        let train: std::collections::HashSet<&str> =
            boards[..boards.len() / 2].iter().copied().collect();
        let (a, b): (Vec<&Sample>, Vec<&Sample>) = samples
            .iter()
            .partition(|s| train.contains(s.board.as_str()));
        let catalog = build(&a);
        println!(
            "train {} boards, {} fingerprints",
            train.len(),
            catalog.icons.len()
        );
        report("held-out", &catalog, &b);
        return Ok(());
    }
    let all: Vec<&Sample> = samples.iter().collect();
    let catalog = build(&all);
    // Ref boards are named by their two-digit number.
    let refs: Vec<&Sample> = all.iter().copied().filter(|s| s.board.len() == 2).collect();
    report("ref boards (in training set)", &catalog, &refs);
    std::fs::write(out, toml::to_string(&catalog)?)?;
    println!("wrote {} icons to {out}", catalog.icons.len());
    Ok(())
}

fn load(dir: &Path) -> Result<Vec<Sample>> {
    let mut labels = HashMap::new();
    for line in std::fs::read_to_string(dir.join("clusters.csv"))?
        .lines()
        .skip(1)
    {
        let f: Vec<&str> = line.split(',').collect();
        let name: String = f[2]
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        let kind = match f[1] {
            "hero" => Kind::Hero,
            "role" => Kind::Role,
            _ => continue,
        };
        if !name.is_empty() {
            labels.insert(f[0].to_string(), (kind, name));
        }
    }
    let mut out = Vec::new();
    for line in std::fs::read_to_string(dir.join("members.csv"))?
        .lines()
        .skip(1)
    {
        let (cluster, file) = line.split_once(',').context("bad members.csv")?;
        let Some((kind, name)) = labels.get(cluster) else {
            continue;
        };
        let img = image::open(dir.join(file))?.to_rgb8();
        let fp = if *kind == Kind::Role {
            role_fingerprint(&img)
        } else {
            fingerprint(&img)
        };
        let stem = Path::new(file).file_stem().unwrap().to_string_lossy();
        let board = stem.rsplit_once('_').map_or(&*stem, |b| b.0).to_string();
        out.push(Sample {
            board,
            kind: *kind,
            name: name.clone(),
            fp,
        });
    }
    Ok(out)
}

fn build(samples: &[&Sample]) -> Catalog {
    let mut catalog = Catalog::default();
    for s in samples {
        let near = catalog.icons.iter().any(|e| {
            e.kind == s.kind
                && e.name == s.name
                && cowch_icons::distance(&e.fingerprint, &s.fp, s.kind == Kind::Hero)
                    <= DEDUP_DISTANCE
        });
        if !near {
            catalog.icons.push(Entry {
                name: s.name.clone(),
                kind: s.kind,
                fingerprint: s.fp,
            });
        }
    }
    catalog
        .icons
        .sort_by(|a, b| (a.kind as u8, &a.name).cmp(&(b.kind as u8, &b.name)));
    catalog
}

/// Correct = nearest label within the threshold equals the true label; a miss beyond it counts as unmatched.
fn report(title: &str, catalog: &Catalog, samples: &[&Sample]) {
    for (kind, max) in [(Kind::Hero, HERO_MAX), (Kind::Role, ROLE_MAX)] {
        let (mut total, mut ok, mut unmatched) = (0, 0, 0);
        for s in samples
            .iter()
            .filter(|s| s.kind == kind && s.name != "junk")
        {
            total += 1;
            match nearest(&s.fp, &catalog.icons, kind, max) {
                Some((e, _)) if e.name == s.name => ok += 1,
                None => unmatched += 1,
                _ => {}
            }
        }
        println!("{title} {kind:?}: {ok}/{total} correct, {unmatched} unmatched");
    }
}
