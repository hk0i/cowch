---
id: "0007"
title: "Two-stage dedupe and ingest"
type: feature
status: doing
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
