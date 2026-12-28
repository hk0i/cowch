# 0003 — Deliver

Status: approved 2026-12-27 · Task: `plans/tasks/0003-deliver.md` · Branch: `feat/deliver`

## Goal

Send composed scoreboards to a `Sink` (clipboard now, API later) and mark them reported only after the send succeeds.

## Sub-steps

1. **3a:** `Sink`, `compose`, `copy`; one test with a fake sink.
2. **3b:** `ClipboardSink` (arboard) and the default `prompt.md`.

## Flow

```mermaid
flowchart LR
  T[Tray / CLI<br/>copy last / copy all] --> C[copy]
  C -->|Last| L1[ledger.latest]
  C -->|Unreported| L2[ledger.unreported]
  L1 --> R[read md files]
  L2 --> R
  R --> P[compose<br/>prompt + boards]
  P --> S{{Sink}}
  S --> CB[ClipboardSink]
  S -.future.-> API[ApiSink]
  S -->|ok| M[ledger.mark_reported]
```

```mermaid
sequenceDiagram
  participant U as User
  participant D as deliver::copy
  participant L as Ledger
  participant S as Sink
  U->>D: copy(Unreported)
  D->>L: unreported()
  L-->>D: boards
  D->>S: send(text)
  S-->>D: Ok
  D->>L: mark_reported(ids, mode, sink.name())
  Note over D,L: marked only after send succeeds
```

## Code

```rust
pub trait Sink {
    fn name(&self) -> &str;
    fn send(&mut self, text: &str) -> Result<()>;
}

pub fn copy(ledger: &mut Ledger, mode: CopyMode, prompt: &str, sink: &mut dyn Sink) -> Result<usize>;
```

3b:

```rust
pub struct ClipboardSink;

impl Sink for ClipboardSink {
    fn name(&self) -> &str { "clipboard" }
    fn send(&mut self, text: &str) -> Result<()> {
        arboard::Clipboard::new()?.set_text(text)?;
        Ok(())
    }
}

pub fn load_prompt(file: Option<&Path>) -> Result<String> {
    match file {
        Some(p) => Ok(fs::read_to_string(p)?),
        None => Ok(include_str!("../prompt.md").to_string()),
    }
}
```

## Not in this step

1. API sink.
2. Tray / CLI wiring (0008–0009).
3. Token count or size warnings.
4. Undo of mark-reported.
