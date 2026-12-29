---
id: "0005"
title: "Icon fingerprints and NOTICE.md"
type: feature
status: done
track: icons
assignee: "agent-a71c"
branch: "feat/icon-fingerprints"
depends_on: ["0001", "0011"]
tags: [icons]
---
## Goal
`Fingerprint`, `cowch icons build`, `assets/icon-fingerprints.toml` from git-ignored `icon-sources/`.

## Acceptance
- Match rate measured on samples for heroes, roles, rank tiers.
- No images committed. `NOTICE.md` added.

## Log
- 2026-12-27 agent-a71c: started on feat/icon-fingerprints
- 2026-12-27 agent-a71c: added `cowch-icons` (Fingerprint, fingerprint, distance, nearest), `icons-build` bin, `scripts/fetch-icons.sh`, `assets/icon-fingerprints.toml` (55 heroes, 3 roles), NOTICE.md.
- 2026-12-27 agent-a71c: rank tier icons are not on overwatch.blizzard.com; none fetched (0 rank entries). Need another source or learning via `cowch label`.
- 2026-12-27 agent-a71c: match rate on hand-picked crops of samples 02 (OW2) and 20 (OW1): roles 11/12 (one support read as damage); heroes 0/16 (14 row portraits + 2 hero-panel portraits). Website portraits are different art from in-game icons, so bundled hero fingerprints do not work.
- 2026-12-27 agent-a71c: learned check: fingerprints from in-game crops matched 3/3 other in-game crops (ana, kiriko) across boards, with only 5 candidates; hero matching needs fingerprints learned from screenshots (0006).
- 2026-12-27 agent-a71c: verify: `./scripts/fetch-icons.sh && cargo run -p cowch-icons --bin icons-build`; `cargo run -p cowch-icons --example match_rate -- <crops.csv>` (lines `image,kind,x,y,w,h,expected`); `cargo test -p cowch-icons`.
- 2026-12-27 orchestrator: merged to master; done
