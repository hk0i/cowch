# 0001 — cOWch architecture

Status: approved 2026-12-27

## Goal

cOWch (pronounced "coach") watches the Overwatch screenshots folder. For each new, non-duplicate scoreboard, read every player's name, role, hero and stats with local OCR, write one markdown file, and queue it for an AI coach. The player copies queued boards to the clipboard and pastes them into their own Claude or ChatGPT chat.

## Constraints

1. Runs during gameplay: near-zero idle CPU, small memory, low priority.
2. Free app. No AI API in v1; no AI website embedded or automated (terms of service).
3. Built on macOS, ships to Windows.
4. Modular crates so parts are reusable and testable alone.
5. Ships no Blizzard images. Icons are matched by fingerprints only.

## Decisions

| Decision | Why |
|---|---|
| Name: cOWch; crates `cowch-*`, command `cowch` | "Coach" with an OW nod; Rust package names are lowercase. |
| Rust | Small binary, low memory, stable long-running process. |
| Tray app first; Tauri review window deferred | Copying needs only a menu (~5 MB); a webview costs 50–100 MB. |
| Clipboard hand-off through a `Sink` trait | The user pastes into their own chat. A future `ApiSink` plugs into the same trait. |
| Copying marks boards reported | The app cannot detect a paste. |
| Two copy modes: last, all unreported | "Last" saves tokens; "unreported" catches up after a session. |
| "Copy last" leaves older boards queued | Nothing is lost by choosing the cheap option. |
| Backlog is marked seen on first run | Avoids OCR of hundreds of old screenshots; `cowch scan` processes them on request. |
| SQLite ledger (WAL) | Tray and CLI share state safely across processes. |
| Two-stage duplicate check | Stage 1: dHash of black-and-white stat cells skips OCR for repeats. Stage 2: parsed `stats_key` catches repeats whose hash changed under the transparent overlay. Mid-match boards with changed stats are kept. |
| Local OCR behind `OcrEngine` | `ocrs` first; PaddleOCR via `ort` only if accuracy falls short. |
| Icons by fingerprint | dHash + 3x3 zone colours (~30 bytes, not reversible) for heroes, roles and rank tiers. Bundled fingerprints plus ones learned from the user's screenshots via `cowch label`. |
| Rank range optional in v1 | Tier icons + division digits; `None` when unreadable. |
| Folder overrides on every binary | `--screenshots-dir`, `--boards-dir`, `--data-dir` let tests and parallel work use fixture folders. |

## Folder tree

```
cowch/
├── Cargo.toml                    workspace
├── NOTICE.md                     Blizzard trademark / copyright notice
├── .gitignore                    keeps icon-sources/ out of git
├── assets/
│   └── icon-fingerprints.toml    names + fingerprints only
├── fixtures/screenshots/<case>/  test screenshot folders
├── kanban.toml                   local task board settings
├── plans/                        design docs + tasks/ (see plans/README.md)
└── crates/
    ├── core/      config, model, layout, detect, icons, rank, dedupe, ocr, parse, markdown
    ├── ocr-ocrs/  OcrEngine backed by ocrs
    ├── ledger/    SQLite: files seen, boards, copy batches
    ├── deliver/   compose, Sink trait, clipboard sink, prompt.md
    ├── ingest/    one screenshot → ledger + .md
    ├── tray/      background process: watcher + tray menu
    └── cli/       scan, read, copy, status, label, icons build
```

## Components

```mermaid
flowchart LR
  OW[Overwatch<br/>screenshots folder] -- "file created" --> W
  subgraph TRAY[cowch-tray process]
    W[watcher<br/>notify, debounced] --> ING
    MENU[tray menu]
  end
  CLI[cowch-cli] -- "scan / read" --> ING[ingest]
  ING --> CORE[core<br/>detect · dedupe · parse · render]
  CORE -- "OcrEngine trait" --> OCR[ocr-ocrs]
  ING -- "writes" --> MD[(boards/*.md)]
  ING -- "insert unreported" --> DB[(ledger.db<br/>SQLite WAL)]
  MENU -- "copy last / unreported" --> DEL[deliver]
  CLI -- "copy" --> DEL
  DEL -- "read + mark reported" --> DB
  DEL -- "Sink: set text" --> CB[clipboard]
  CB -. "user pastes" .-> AI[Claude / ChatGPT<br/>in user's browser]
  DEL -. "future ApiSink" .-> API[AI API]
```

## Ingest

```mermaid
sequenceDiagram
  participant FS as Screenshots folder
  participant W as Watcher
  participant I as Ingestor
  participant C as core
  participant L as Ledger
  FS->>W: create event (png/jpg)
  W->>W: wait until file size is stable
  W->>I: ingest(path)
  I->>L: seen(path)?
  I->>C: layout_for + is_scoreboard
  alt not a scoreboard
    I->>L: record NotBoard
  else scoreboard
    I->>C: cells_hash (black-and-white stat cells)
    I->>L: recent hashes
    alt near-identical hash
      I->>L: record Duplicate
    else
      I->>C: read_board (OCR, icons, rank)
      I->>C: stats_key
      I->>L: recent stats keys
      alt same stats
        I->>L: record Duplicate
      else new board
        I->>C: render
        I->>I: write .md atomically
        I->>L: insert board (unreported)
      end
    end
  end
```

## Board lifecycle

```mermaid
stateDiagram-v2
  [*] --> Unreported: new board ingested
  Unreported --> Reported: Copy N unreported (all queued)
  Unreported --> Reported: Copy last (newest only)
  Unreported --> Unreported: older boards on Copy last stay queued
  Reported --> Reported: Copy last again (re-copy, no change)
```

## Copy

```mermaid
sequenceDiagram
  actor U as Player
  participant T as Tray or CLI
  participant D as deliver::copy
  participant L as Ledger
  participant S as Sink (clipboard)
  U->>T: Copy N unreported
  T->>D: copy(Unreported)
  D->>L: unreported()
  D->>D: compose(prompt + boards)
  D->>S: deliver(text)
  alt deliver ok
    D->>L: mark_reported(ids) in one transaction
  else error
    D-->>T: error, nothing marked
  end
  U->>U: paste into AI chat
```

## Folder overrides

Every binary resolves folders in this order: command-line flag, then `config.toml`, then the OS default.

```
cowch --screenshots-dir fixtures/screenshots/dupes \
           --boards-dir /tmp/sb/boards \
           --data-dir /tmp/sb/data \
           scan
```

`--data-dir` holds `ledger.db`, learned fingerprints and unlabeled crops, so a test run never touches real state.

## Output format

One file per board, `boards/YYYY-MM-DD/<screenshot-stem>.md`:

```markdown
## Scoreboard 2026-12-27 21:04

source: `ScreenShot_26-12-27_21-04-11-000.png`

rank range: Gold 3 – Platinum 1

| Team | Role | Player | Hero | You | E | A | D | DMG | H | MIT |
|---|---|---|---|:-:|--:|--:|--:|--:|--:|--:|
| Allies | Support | Player1 | Ana | ✓ | 4 | 18 | 3 | 2104 | 9870 | 0 |
```

Unreadable cells are `?`. A copy is the coaching prompt once, then each board in capture order.

## Detection rules

1. **Board or not:** use layout only — table grid, "VS" divider, row positions. Never hue.
2. **Colours are arbitrary:** colour-blind settings let users pick any team colours.
3. **Layouts to support:** Overwatch 1 (6v6) and Overwatch 2 (5v5); in-match (hero panel on the right) and post-match (menu nav bar top right, no hero panel).
4. **Our team:** the table containing the highlighted self-row. Fallback: top table is ours, bottom is the enemy.
5. **Hero panel (optional):** when present, read the self player's extra hero stats as label/value pairs.
6. **Reference set:** `samples/ref/labels.csv` (60 labelled shots, git-ignored).

## Build order

Each step is approved and reviewed on its own.

1. Workspace, `core` model and markdown, snapshot test.
2. `ledger` with tests.
3. `deliver`: `Sink`, `compose`, `copy`, clipboard sink.
4. OCR spike on samples: `layout`, `detect`, `parse`, `ocr-ocrs`.
5. Fingerprints: `Fingerprint`, `cowch icons build`, `assets/icon-fingerprints.toml`, match rate on samples, `NOTICE.md`.
6. `icons` (bundled + learned), self row, `rank`, `cowch label`.
7. `dedupe` and `ingest`.
8. `cli`, with folder overrides.
9. `tray`, with folder overrides.
10. Windows build: cargo-xwin locally, GitHub Actions for releases.

## Not in v1

1. Tauri review window (check/correct OCR, history).
2. `ApiSink` for Anthropic or OpenAI with the user's key, keychain and monthly cap.
3. Global hotkeys.
4. Start on login, installer, code signing.
5. Toast on new board.
6. Undo last copy.
7. PaddleOCR engine via `ort`.
8. Layouts beyond the sampled resolutions.
9. Grouping several boards from one match.
10. Labelling unmatched icons from the tray.

## Open questions

1. Sample screenshots: resolution, folder path, each role, the self-row highlight, rank icons, a duplicate pair.
2. Whether the Tab board shows hero names as text or only portraits.
