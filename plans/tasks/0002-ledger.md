---
id: "0002"
title: "Ledger crate (SQLite)"
type: feature
status: doing
track: A
assignee: "claude"
branch: "feat/ledger"
depends_on: ["0001"]
tags: [ledger, storage]
---
## Goal
SQLite ledger shared by tray and CLI: files seen, boards, copy batches.

## Acceptance
- WAL + busy timeout; schema from plan.
- `unreported`, `latest`, `mark_reported` in one transaction.
- A few tests incl. two connections.

## Log
- 2026-12-27 claude: started on feat/ledger
