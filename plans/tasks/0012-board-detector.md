---
id: "0012"
title: "Board detector: scoreboard or not, by layout"
type: feature
status: todo
track: B
assignee: ""
branch: ""
depends_on: ["0001"]
tags: [ocr, detector]
---
## Goal
`is_scoreboard(&RgbImage) -> bool` using layout only (grid, VS divider, row bands). See "Detection rules" in `docs/edd/0001-architecture.md`.

## Acceptance
- Matches all 60 labels in `samples/ref/labels.csv`.
- No hue checks; works for 5v5/6v6, in-match and post-match.
- Cheap: runs on a downscaled image.

## Log
