---
id: "0013"
title: "Hero panel stats for the self player"
type: enhancement
status: done
track: ocr
assignee: "agent-0013"
branch: "feat/hero-panel"
depends_on: ["0004"]
tags: [ocr, hero-panel]
---
## Goal
When the right-hand hero panel is present, read its label/value pairs (e.g. weapon accuracy) for the self player and render them under the table.

## Acceptance
- `Scoreboard.hero_stats: Vec<(String, String)>`, empty when there is no panel.
- Markdown adds a short "Hero stats" list only when non-empty.
- Optional for v1: skip if OCR accuracy is poor.

## Log
- 2026-12-28 agent-0013: started on feat/hero-panel
- 2026-12-28 agent-0013: `Scoreboard.hero_stats` + `### Hero stats` markdown list; `layout::hero_panel` (tables left of 45% screen centre + flat opaque box), `board::read_hero_panel` (value line above label; hero name first as `("Hero", name)`).
- 2026-12-28 agent-0013: samples/ref (45 boards): panel detected correctly 45/45 (40 with, 5 without: 3 no-panel in-match, 2 post-match). By eye: 04 hero + 7/7 pairs right; 13 hero + 5/7 (WEAPON ACCURACY missed, CHARGEN typo). Across boards most pairs are present; ~1 label typo per board (WFAPON, SAVFD), occasional dropped pair, rare junk pair (31 "10QD", 53 "S: 0"), 25 labels clipped on the left, hero name wrong on 24, 26, 31, 36, 42.
- 2026-12-28 agent-0013: review. Verify: `cargo test -p cowch-core -p cowch-ocr-ocrs`; `cargo run --release -p cowch-ocr-ocrs --example read_samples -- samples/ref models --panel`.
- 2026-12-28 orchestrator: merged to master; done
