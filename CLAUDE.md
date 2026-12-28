# Agent brief

cOWch: Overwatch scoreboard screenshots → markdown tables → clipboard. Rust workspace in `crates/`.

## Before you start

1. Read your task in `plans/tasks/` and the EDDs in `docs/edd/` it relies on.
2. Read `plans/README.md` for the ticket rules.

## While working

1. Work only on your task's branch, in your own worktree. Never commit to `master`.
2. Set your ticket to `doing` with your name and branch; append dated lines to its Log.
3. Keep code small and simple; light tests only.
4. Stop and report if the work needs files or scope the task doesn't name.
5. Run `cargo test -p <crate>` and `cargo clippy -p <crate> --all-targets` before committing.
6. Never commit screenshots with player names; `samples/` and `icon-sources/` are git-ignored.

## When done

1. Set your ticket to `review` and log how to verify.
2. Commit, push your branch, and report back. The orchestrator marks `done` after merge.

## Docs

1. Designs and EDDs live in `docs/edd/<task-id>-<name>.md`, with mermaid diagrams.
2. Every plan artifact also gets a markdown copy there.
