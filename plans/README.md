# Plans and tasks

`plans/NNNN-*.md` are design docs. `plans/tasks/NNNN-*.md` are tickets, one file per task.

View the board: `kanban serve` from the repo root (see `~/code/kanban`), then open http://127.0.0.1:7878.

## Task file

```markdown
---
id: "0007"
title: Ledger crate
type: feature        # feature | enhancement | bug | task | spike | docs | chore
status: todo         # todo | doing | review | blocked | done
track: A             # parallel track; core = shared, must land first
assignee: ""         # agent name or "user"
branch: ""
depends_on: ["0001"]
tags: [ledger]
---
## Goal
## Acceptance
## Log
- 2026-12-27 agent-a: started on feat/ledger
```

## Who updates what

| Who | Updates |
|---|---|
| Agent on the task | `status` todo → doing → review, `branch`, one dated `## Log` line per meaningful change. |
| Orchestrator | Creates and assigns tasks, sets `blocked`/`todo` as dependencies change, sets `done` after merge, fixes stale status. |
| User | Approves review → done by merging, or tells the orchestrator. |

While a task is `doing`, only its assignee edits the file.

## Flow

1. Pick a `todo` task whose `depends_on` are all `done`.
2. Set `status: doing`, `assignee`, `branch`; commit that change first on the task branch.
3. Work in a git worktree on that branch. Keep changes small; one task per branch.
4. Set `status: review` and log what changed and how to verify.
5. After the user merges, the orchestrator sets `done`.

New work found mid-task becomes a new task file (`type: bug`, `enhancement`, …), not scope creep.

## Ids

Next free four-digit number. Never reuse an id.
