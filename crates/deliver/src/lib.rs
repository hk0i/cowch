mod clipboard;

use std::fs;
use std::path::Path;

use anyhow::Result;
use cowch_ledger::{CopyMode, Ledger};

pub use clipboard::ClipboardSink;

/// Where composed text goes: the clipboard now, an API later.
pub trait Sink {
    fn name(&self) -> &str;
    fn send(&mut self, text: &str) -> Result<()>;
}

pub fn compose(prompt: &str, boards: &[String]) -> String {
    let mut out = prompt.trim_end().to_string();
    for board in boards {
        out.push_str("\n\n");
        out.push_str(board.trim_end());
    }
    out
}

/// Sends the selected boards and marks them reported only after the sink succeeds.
/// Returns how many boards were sent.
pub fn copy(ledger: &mut Ledger, mode: CopyMode, prompt: &str, sink: &mut dyn Sink) -> Result<usize> {
    let boards = match mode {
        CopyMode::Last => ledger.latest()?.into_iter().collect(),
        CopyMode::Unreported => ledger.unreported()?,
    };
    if boards.is_empty() {
        return Ok(0);
    }
    let mds = boards
        .iter()
        .map(|b| fs::read_to_string(&b.md_path))
        .collect::<Result<Vec<_>, _>>()?;
    sink.send(&compose(prompt, &mds))?;
    let ids: Vec<i64> = boards.iter().map(|b| b.id).collect();
    ledger.mark_reported(&ids, mode, sink.name())?;
    Ok(boards.len())
}

/// Reads the user's prompt file, or the built-in default when none is set.
pub fn load_prompt(file: Option<&Path>) -> Result<String> {
    match file {
        Some(p) => Ok(fs::read_to_string(p)?),
        None => Ok(include_str!("../prompt.md").to_string()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_prompt_is_built_in() {
        assert!(super::load_prompt(None).unwrap().contains('✓'));
    }
}
