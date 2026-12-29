//! Runs ingest on copies of labelled reference shots (git-ignored, so ignored by default).
//! Run: `cargo test -p cowch-ingest --release --test samples -- --ignored`

use cowch_core::Config;
use cowch_ingest::Ingestor;
use cowch_ledger::Outcome;
use std::path::PathBuf;

fn samples() -> PathBuf {
    std::env::var("COWCH_SAMPLES")
        .unwrap_or_else(|_| "/Users/pekk/code/scoreboard/samples".into())
        .into()
}

/// `(sample n, OW file name)` from `ref/labels.csv`.
const BOARDS: [(&str, &str); 2] = [
    ("04", "ScreenShot_26-12-14_17-10-55-000.jpg"),
    ("13", "ScreenShot_26-12-01_20-51-28-000.jpg"),
];
const NOT_BOARD: (&str, &str) = ("01", "ScreenShot_24-12-24_08-04-22-000.jpg");

#[test]
#[ignore]
fn boards_once_and_repeats_as_duplicates() {
    let tmp = tempfile::tempdir().unwrap();
    let shots = tmp.path().join("shots");
    std::fs::create_dir(&shots).unwrap();
    let config = Config {
        screenshots_dir: shots.clone(),
        boards_dir: tmp.path().join("boards"),
        data_dir: tmp.path().join("data"),
        prompt_file: None,
    };
    let models = samples().join("../models");
    let mut ingestor = Ingestor::new(&config, models).unwrap();
    let copy = |n: &str, name: &str| {
        let dest = shots.join(name);
        std::fs::copy(samples().join("ref").join(format!("{n}.jpg")), &dest).unwrap();
        dest
    };

    let menu = copy(NOT_BOARD.0, NOT_BOARD.1);
    assert_eq!(ingestor.process_file(&menu), Some(Outcome::NotBoard));
    for (n, name) in BOARDS {
        let path = copy(n, name);
        assert_eq!(ingestor.process_file(&path), Some(Outcome::Board), "{n}");
        assert!(config.boards_dir.join(name).with_extension("md").is_file());
        assert_eq!(ingestor.process_file(&path), None, "{n} seen");
        let again = copy(n, &name.replace("-000.", "-001."));
        assert_eq!(
            ingestor.process_file(&again),
            Some(Outcome::Duplicate),
            "{n} copy"
        );
    }
}
