//! Usage: `cargo run --release -p cowch-ocr-ocrs --example read_samples -- <samples/ref> <models> [--dump] [--layout-only] [--panel] [--truth <file>] [--names <file>]`

use cowch_ocr_ocrs::{board, OcrsEngine};
use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let samples = PathBuf::from(args.first().map_or("samples/ref", String::as_str));
    let models = PathBuf::from(args.get(1).map_or("models", String::as_str));
    let dump = args.iter().any(|a| a == "--dump");
    let layout_only = args.iter().any(|a| a == "--layout-only");
    let panel = args.iter().any(|a| a == "--panel");
    // Optional hand-checked stats: `<n> E A D DMG H MIT` per row, in screen order.
    let truth = args
        .iter()
        .position(|a| a == "--truth")
        .map(|i| std::fs::read_to_string(&args[i + 1]))
        .transpose()?;
    let names_truth = args
        .iter()
        .position(|a| a == "--names")
        .map(|i| std::fs::read_to_string(&args[i + 1]))
        .transpose()?;
    let (mut checked, mut correct, mut names_checked, mut names_correct, mut swapped) =
        (0, 0, 0, 0, 0);
    let mut engine = OcrsEngine::new(models);
    let (mut boards, mut located, mut self_found, mut panels) = (0, 0, 0, 0);
    let (mut numbers, mut numbers_read, mut names, mut names_read) = (0, 0, 0, 0);
    for line in std::fs::read_to_string(samples.join("labels.csv"))?
        .lines()
        .skip(1)
    {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.get(2) != Some(&"1") {
            continue;
        }
        boards += 1;
        let img = image::open(samples.join(format!("{}.jpg", fields[0])))?.to_rgb8();
        if panel {
            let pairs = board::read_hero_panel(&img, &mut engine)?;
            panels += !pairs.is_empty() as u32;
            println!("{}: {pairs:?}", fields[0]);
            continue;
        }
        let bottom = cowch_ocr_ocrs::layout::locate(&img).is_ok_and(|l| l.ours == 1);
        swapped += bottom as u32;
        if layout_only {
            println!("{}{}", fields[0], if bottom { " BOTTOM" } else { "" });
            continue;
        }
        let teams = match board::read_teams(&img, &mut engine) {
            Ok(t) => t,
            Err(e) => {
                println!("{}: FAIL {e}", fields[0]);
                continue;
            }
        };
        located += 1;
        let rows: Vec<_> = teams.iter().flat_map(|t| &t.players).collect();
        self_found += rows.iter().any(|r| r.is_self) as u32;
        let stats = |r: &cowch_core::PlayerRow| {
            [
                r.eliminations,
                r.assists,
                r.deaths,
                r.damage,
                r.healing,
                r.mitigation,
            ]
        };
        let read = rows
            .iter()
            .flat_map(|r| stats(r))
            .filter(Option::is_some)
            .count();
        numbers += rows.len() * 6;
        numbers_read += read;
        names += rows.len();
        names_read += rows.iter().filter(|r| r.name.is_some()).count();
        println!(
            "{}: {}v{} numbers {read}/{} self={}{}",
            fields[0],
            teams[0].players.len(),
            teams[1].players.len(),
            rows.len() * 6,
            rows.iter().any(|r| r.is_self),
            if bottom { " BOTTOM" } else { "" }
        );
        if let Some(truth) = &truth {
            let screen_order = teams.iter().flat_map(|t| &t.players);
            let mut expected = truth
                .lines()
                .filter(|l| l.starts_with(&format!("{} ", fields[0])));
            for (row, want) in screen_order.zip(&mut expected) {
                for (got, want) in stats(row).iter().zip(want.split_whitespace().skip(1)) {
                    checked += 1;
                    correct += (got.map(|v| v.to_string()).as_deref() == Some(want)) as u32;
                }
            }
        }
        if let Some(truth) = &names_truth {
            let expected = truth
                .lines()
                .filter_map(|l| l.strip_prefix(&format!("{} ", fields[0])));
            for (row, want) in teams.iter().flat_map(|t| &t.players).zip(expected) {
                names_checked += 1;
                names_correct +=
                    row.name
                        .as_deref()
                        .is_some_and(|n| n.eq_ignore_ascii_case(want)) as u32;
            }
        }
        if dump {
            for t in &teams {
                for r in &t.players {
                    let s = stats(r).map(|v| v.map_or("?".into(), |v| v.to_string()));
                    println!(
                        "  {:?} {}{:?} {}",
                        t.side,
                        if r.is_self { "*" } else { " " },
                        r.name,
                        s.join(" ")
                    );
                }
            }
        }
    }
    if panel {
        println!("hero panel on {panels}/{boards}");
        return Ok(());
    }
    println!(
        "boards {located}/{boards} located, self-row on {self_found}, ours at bottom on {swapped}"
    );
    println!("numbers read {numbers_read}/{numbers}, names read {names_read}/{names}");
    if truth.is_some() {
        println!("numbers correct {correct}/{checked}");
    }
    if names_truth.is_some() {
        println!("names correct {names_correct}/{names_checked}");
    }
    Ok(())
}
