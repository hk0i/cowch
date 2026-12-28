use anyhow::Result;

use crate::Sink;

pub struct ClipboardSink;

impl Sink for ClipboardSink {
    fn name(&self) -> &str {
        "clipboard"
    }

    fn send(&mut self, text: &str) -> Result<()> {
        arboard::Clipboard::new()?.set_text(text)?;
        Ok(())
    }
}
