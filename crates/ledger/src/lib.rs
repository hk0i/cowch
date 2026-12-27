use anyhow::Result;
use chrono::{DateTime, Local};
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::path::{Path, PathBuf};
use std::time::Duration;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Board,
    NotBoard,
    Duplicate,
    Error,
}

impl Outcome {
    fn as_str(self) -> &'static str {
        match self {
            Outcome::Board => "board",
            Outcome::NotBoard => "not_board",
            Outcome::Duplicate => "duplicate",
            Outcome::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyMode {
    Last,
    Unreported,
}

impl CopyMode {
    fn as_str(self) -> &'static str {
        match self {
            CopyMode::Last => "last",
            CopyMode::Unreported => "unreported",
        }
    }
}

pub struct NewBoard<'a> {
    pub image_path: &'a Path,
    pub md_path: &'a Path,
    pub cells_hash: u64,
    pub stats_key: &'a str,
    pub captured_at: DateTime<Local>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardRecord {
    pub id: i64,
    pub image_path: PathBuf,
    pub md_path: PathBuf,
    pub cells_hash: u64,
    pub stats_key: String,
    pub reported: bool,
}

/// Shared state for the tray and CLI processes; WAL lets them open it at the same time.
pub struct Ledger {
    conn: Connection,
}

impl Ledger {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.busy_timeout(BUSY_TIMEOUT)?;
        conn.execute_batch(include_str!("schema.sql"))?;
        Ok(Self { conn })
    }

    pub fn seen(&self, path: &Path) -> Result<bool> {
        let found = self
            .conn
            .query_row("SELECT 1 FROM files WHERE path = ?1", [text(path)], |_| Ok(()))
            .optional()?;
        Ok(found.is_some())
    }

    pub fn record_file(&self, path: &Path, outcome: Outcome) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO files (path, outcome, seen_at) VALUES (?1, ?2, ?3)",
            params![text(path), outcome.as_str(), now()],
        )?;
        Ok(())
    }

    pub fn insert_board(&mut self, board: &NewBoard) -> Result<i64> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO files (path, outcome, seen_at) VALUES (?1, 'board', ?2)",
            params![text(board.image_path), now()],
        )?;
        tx.execute(
            "INSERT INTO boards (image_path, md_path, cells_hash, stats_key, captured_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                text(board.image_path),
                text(board.md_path),
                board.cells_hash as i64,
                board.stats_key,
                board.captured_at.to_rfc3339(),
            ],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(id)
    }

    /// Boards captured at or after `since`, for duplicate checks.
    pub fn boards_since(&self, since: DateTime<Local>) -> Result<Vec<BoardRecord>> {
        self.boards("WHERE captured_at >= ?1 ORDER BY captured_at", [since.to_rfc3339()])
    }

    pub fn latest(&self) -> Result<Option<BoardRecord>> {
        Ok(self.boards("ORDER BY captured_at DESC LIMIT 1", [])?.pop())
    }

    pub fn unreported(&self) -> Result<Vec<BoardRecord>> {
        self.boards("WHERE batch_id IS NULL ORDER BY captured_at", [])
    }

    pub fn mark_reported(&mut self, ids: &[i64], mode: CopyMode, sink: &str) -> Result<i64> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO batches (copied_at, mode, sink) VALUES (?1, ?2, ?3)",
            params![now(), mode.as_str(), sink],
        )?;
        let batch = tx.last_insert_rowid();
        for id in ids {
            tx.execute(
                "UPDATE boards SET batch_id = ?1 WHERE id = ?2 AND batch_id IS NULL",
                params![batch, id],
            )?;
        }
        tx.commit()?;
        Ok(batch)
    }

    fn boards<P: rusqlite::Params>(&self, clause: &str, args: P) -> Result<Vec<BoardRecord>> {
        let sql = format!(
            "SELECT id, image_path, md_path, cells_hash, stats_key, batch_id IS NOT NULL FROM boards {clause}"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(args, record)?.collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
}

fn record(row: &Row) -> rusqlite::Result<BoardRecord> {
    Ok(BoardRecord {
        id: row.get(0)?,
        image_path: PathBuf::from(row.get::<_, String>(1)?),
        md_path: PathBuf::from(row.get::<_, String>(2)?),
        cells_hash: row.get::<_, i64>(3)? as u64,
        stats_key: row.get(4)?,
        reported: row.get(5)?,
    })
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn now() -> String {
    Local::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn board(ledger: &mut Ledger, name: &str, minute: u32) -> i64 {
        let image = PathBuf::from(format!("{name}.png"));
        let md = PathBuf::from(format!("{name}.md"));
        ledger
            .insert_board(&NewBoard {
                image_path: &image,
                md_path: &md,
                cells_hash: u64::MAX,
                stats_key: name,
                captured_at: Local.with_ymd_and_hms(2026, 12, 27, 21, minute, 0).unwrap(),
            })
            .unwrap()
    }

    #[test]
    fn copy_last_leaves_older_boards_queued() {
        let dir = tempfile::tempdir().unwrap();
        let mut ledger = Ledger::open(&dir.path().join("ledger.db")).unwrap();
        let first = board(&mut ledger, "a", 1);
        let second = board(&mut ledger, "b", 2);
        assert!(ledger.seen(Path::new("a.png")).unwrap());

        let latest = ledger.latest().unwrap().unwrap();
        assert_eq!((latest.id, latest.cells_hash), (second, u64::MAX));
        ledger.mark_reported(&[latest.id], CopyMode::Last, "test").unwrap();

        let queued: Vec<_> = ledger.unreported().unwrap().iter().map(|b| b.id).collect();
        assert_eq!(queued, vec![first]);
    }

    #[test]
    fn second_connection_sees_writes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ledger.db");
        let mut writer = Ledger::open(&path).unwrap();
        let reader = Ledger::open(&path).unwrap();
        board(&mut writer, "a", 1);
        writer.record_file(Path::new("menu.png"), Outcome::NotBoard).unwrap();

        assert_eq!(reader.unreported().unwrap().len(), 1);
        assert!(reader.seen(Path::new("menu.png")).unwrap());
    }
}
