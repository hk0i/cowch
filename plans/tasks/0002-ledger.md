---
id: "0002"
title: "Ledger crate (SQLite)"
type: feature
status: todo
track: A
assignee: ""
branch: ""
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
