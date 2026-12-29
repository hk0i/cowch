---
id: "0007"
title: "Two-stage dedupe and ingest"
type: feature
status: done
track: core
assignee: "agent-0007"
branch: "feat/ingest"
depends_on: ["0002", "0004", "0006"]
tags: [dedupe, ingest]
---
## Goal
`cells_hash`, `stats_key`, `same_stats`; `Ingestor::ingest` per the plan diagram.

## Acceptance
- Fixture folder with a duplicate pair yields one board.
- `.md` written atomically; OCR unloads when idle.

## Log
- 2026-12-28 agent-0007: started on feat/ingest
- 2026-12-28 agent-0007: added `crates/ingest`: `Ingestor::process_file` (seen → None; detect; stage 1 FNV hash of thresholded 12x6 stat cells, exact match vs boards of the last 2 h; OCR; stage 2 `stats_key`; atomic `.md`; `insert_board`; errors recorded), panel hero moved to the self row, `first_run_backlog` (records `not_board`, no schema change), `watch` (2 s debounce, min thread priority).
- 2026-12-28 agent-0007: review. Verify: `cargo test -p cowch-ingest`; `cargo test -p cowch-ingest --release --test samples -- --ignored` (needs samples/ref and models/).
- 2026-12-28 orchestrator: merged to master; done. Follow-ups: OCR idle unload, models_dir source → 0008/0009.
