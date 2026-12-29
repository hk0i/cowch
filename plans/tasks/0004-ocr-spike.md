---
id: "0004"
title: "OCR spike: layout, detect, parse, ocr-ocrs"
type: spike
status: done
track: ocr
assignee: "agent-ocr"
branch: "feat/ocr-spike"
depends_on: ["0001", "0011"]
tags: [ocr, layout]
---
## Goal
Read names and stats from sample screenshots with `ocrs`.

## Acceptance
- Layout for the sampled resolution.
- Handles 5v5 and 6v6 tables, in-match and post-match layouts.
- Never relies on team colours (colour-blind settings vary).
- Report cell accuracy; decide if PaddleOCR is needed.

## Log
- 2026-12-27 agent-ocr: started on feat/ocr-spike
- 2026-12-27 agent-ocr: added `crates/ocr-ocrs` (engine, `layout`, `board::read_teams`) and `examples/read_samples`; models go in git-ignored `models/` (see crate README).
- 2026-12-27 agent-ocr: layout finds the grey header bar, the six stat labels in it, and rows from grey/white glyph runs in E/A/D; the first wide gap is VS. Self-row = row whose median HSV value beats its team median by 12% in both stat halves; luma failed on see-through rows (31).
- 2026-12-27 agent-ocr: results on 45 boards: 45/45 located (5v5, 6v6, in/post-match, no hero panel), self-row found on 45, our table never at the bottom. Numbers: 189/192 correct on 3 hand-checked boards (98%) after trimming crops to ink and upscaling 2x (was 87%). Names: 22/32 exact (69%); errors are O/0 swaps, badge junk, truncation; non-Latin names cannot be read (ocrs alphabet is ASCII). ~2.2 s/board release, mostly name detection.
- 2026-12-27 agent-ocr: decision: ocrs is good enough for stats; keep it for v1. Names are best-effort; PaddleOCR (or a multilingual model) only if name accuracy or non-Latin names matter, as a separate task.
- 2026-12-27 agent-ocr: verify: download models (crate README), then `cargo run --release -p cowch-ocr-ocrs --example read_samples -- samples/ref models --truth crates/ocr-ocrs/examples/stats_truth.txt`.
- 2026-12-27 orchestrator: merged to master; done
