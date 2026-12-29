---
id: "0006"
title: "Icons learned from screenshots: heroes, roles, rank"
type: feature
status: doing
track: icons
assignee: "agent-icons"
branch: "feat/icons-learned"
depends_on: ["0005"]
tags: [icons, rank]
---
## Goal
Hero and role icons matched in `read_teams` from fingerprints learned from the dev's screenshots with a dev-only tool. Website hero portraits are dropped (0/16 matched); the 3 role fingerprints stay. Rank tier icons best-effort. No `cowch label` in v1; end users never label.

## Acceptance
- Dev tool crops and clusters hero, role and rank icons from boards for labelling; no images committed.
- `assets/icon-fingerprints.toml` holds learned hero fingerprints (several per hero allowed) plus role fingerprints.
- `read_teams` fills `PlayerRow.hero` and `role`; match rate measured on the 45 ref boards and the full folder.
- Rank returns None when unsure.
- Icon matching ignores team colours; works on 5v5 and 6v6 tables.

## Log
- 2026-12-28 agent-icons: started on feat/icons-learned
- 2026-12-28 agent-icons: layout gives `role` and inset `hero` rects; `icon_crops` example crops and clusters icons into git-ignored `samples/icons/` (crops, sheets, `clusters.csv`). Roles fingerprinted as a white-glyph mask. Waiting for user labels.
