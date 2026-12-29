---
id: "0003"
title: "Deliver crate: Sink, compose, copy, clipboard"
type: feature
status: done
track: output
assignee: claude
branch: feat/deliver-clipboard
depends_on: ["0002"]
tags: [deliver, clipboard]
---
## Goal
`Sink` trait, `compose`, `copy(mode)`, `ClipboardSink`, built-in `prompt.md`.

## Acceptance
- Boards marked reported only after the sink succeeds.
- "Copy last" leaves older boards queued.
- Tested with a fake sink.

## Log
- 2026-12-27 claude: 3a done: Sink, compose, copy; 1 test with a fake sink. Verify: `cargo test -p cowch-deliver`.
- 2026-12-27 claude: 3b done: ClipboardSink (arboard, no default features), prompt.md, load_prompt; 1 test for default prompt. Verify: `cargo test -p cowch-deliver`.
- 2026-12-27 orchestrator: merged to master; done
