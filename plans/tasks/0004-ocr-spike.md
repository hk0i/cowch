---
id: "0004"
title: "OCR spike: layout, detect, parse, ocr-ocrs"
type: spike
status: todo
track: B
assignee: ""
branch: ""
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
