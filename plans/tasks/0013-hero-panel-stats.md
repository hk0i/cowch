---
id: "0013"
title: "Hero panel stats for the self player"
type: enhancement
status: doing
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
