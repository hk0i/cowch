CREATE TABLE IF NOT EXISTS files (
  path     TEXT PRIMARY KEY,
  outcome  TEXT NOT NULL CHECK (outcome IN ('board', 'not_board', 'duplicate', 'error')),
  seen_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS batches (
  id        INTEGER PRIMARY KEY,
  copied_at TEXT NOT NULL,
  mode      TEXT NOT NULL CHECK (mode IN ('last', 'unreported')),
  sink      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS boards (
  id          INTEGER PRIMARY KEY,
  image_path  TEXT NOT NULL UNIQUE REFERENCES files(path),
  md_path     TEXT NOT NULL,
  cells_hash  INTEGER NOT NULL,
  stats_key   TEXT NOT NULL,
  captured_at TEXT NOT NULL,
  batch_id    INTEGER REFERENCES batches(id)
);

CREATE INDEX IF NOT EXISTS boards_unreported ON boards(captured_at) WHERE batch_id IS NULL;
