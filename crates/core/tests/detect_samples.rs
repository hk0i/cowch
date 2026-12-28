//! Checks `is_scoreboard` against the labelled reference shots (git-ignored, so ignored by default).
//! Run: `cargo test -p cowch-core --release --test detect_samples -- --ignored --nocapture`

use std::path::PathBuf;

fn samples() -> PathBuf {
    std::env::var("COWCH_SAMPLES")
        .unwrap_or_else(|_| "/Users/pekk/code/scoreboard/samples".into())
        .into()
}

#[test]
#[ignore]
fn matches_reference_labels() {
    let dir = samples().join("ref");
    let labels = std::fs::read_to_string(dir.join("labels.csv")).expect("labels.csv");
    let mut mismatches = Vec::new();
    for line in labels.lines().skip(1) {
        let cols: Vec<&str> = line.splitn(4, ',').collect();
        let (n, want) = (cols[0], cols[2] == "1");
        let img = image::open(dir.join(format!("{n}.jpg")))
            .expect("image")
            .to_rgb8();
        let got = cowch_core::detect::is_scoreboard(&img);
        if got != want {
            println!("mismatch {n}: got {got}, want {want} ({})", cols[3]);
            mismatches.push(n.to_string());
        }
    }
    assert!(mismatches.is_empty(), "mismatches: {mismatches:?}");
}

/// Counts boards in the unlabelled full folder (`$COWCH_SAMPLES/../Overwatch`).
#[test]
#[ignore]
fn counts_full_folder() {
    let dir = samples().join("../Overwatch");
    let (mut boards, mut total) = (0, 0);
    for entry in std::fs::read_dir(dir).expect("Overwatch folder") {
        let Ok(img) = image::open(entry.expect("entry").path()) else {
            continue;
        };
        total += 1;
        boards += cowch_core::detect::is_scoreboard(&img.to_rgb8()) as usize;
    }
    println!("{boards} boards of {total} shots");
}
