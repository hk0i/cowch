use anyhow::Result;
use chrono::Local;
use cowch_deliver::{copy, Sink};
use cowch_ledger::{CopyMode, Ledger, NewBoard};

#[derive(Default)]
struct VecSink(Vec<String>);

impl Sink for VecSink {
    fn name(&self) -> &str {
        "test"
    }
    fn send(&mut self, text: &str) -> Result<()> {
        self.0.push(text.to_string());
        Ok(())
    }
}

#[test]
fn copy_last_then_unreported_sends_each_board_once() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut ledger = Ledger::open(&dir.path().join("ledger.db"))?;
    for (i, name) in ["a", "b"].into_iter().enumerate() {
        let image = dir.path().join(format!("{name}.png"));
        let md = dir.path().join(format!("{name}.md"));
        std::fs::write(&md, format!("board {name}"))?;
        ledger.insert_board(&NewBoard {
            image_path: &image,
            md_path: &md,
            cells_hash: i as u64,
            stats_key: name,
            captured_at: Local::now(),
        })?;
    }

    let mut sink = VecSink::default();
    assert_eq!(copy(&mut ledger, CopyMode::Last, "P", &mut sink)?, 1);
    assert_eq!(copy(&mut ledger, CopyMode::Unreported, "P", &mut sink)?, 1);
    assert_eq!(copy(&mut ledger, CopyMode::Unreported, "P", &mut sink)?, 0);

    assert_eq!(sink.0.len(), 2);
    assert!(sink.0.iter().all(|t| t.starts_with("P\n\nboard ")));
    assert_ne!(sink.0[0], sink.0[1]);
    Ok(())
}
