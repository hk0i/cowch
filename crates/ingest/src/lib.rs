//! One screenshot → ledger row and, for new boards, a `.md` file.

use anyhow::{Context, Result};
use chrono::{DateTime, Duration, Local, NaiveDateTime, TimeZone};
use cowch_core::{detect, markdown, Config, Scoreboard};
use cowch_ledger::{Ledger, NewBoard, Outcome};
use cowch_ocr_ocrs::{board, layout, OcrsEngine};
use image::{imageops, RgbImage};
use notify_debouncer_full::{new_debouncer, notify::RecursiveMode};
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// Boards captured this long before a new one are checked for duplicates.
const DUPLICATE_WINDOW: Duration = Duration::hours(2);
const DEBOUNCE: std::time::Duration = std::time::Duration::from_secs(2);
const CELL_HASH_SIZE: (u32, u32) = (12, 6);
const CELL_INK_LUMA: u8 = 150;
const FILENAME_PREFIX: &str = "ScreenShot_";
const FILENAME_TIME: &str = "%y-%m-%d_%H-%M-%S";
const FILENAME_TIME_LEN: usize = 17;

pub struct Ingestor {
    ledger: Ledger,
    engine: OcrsEngine,
    boards_dir: PathBuf,
}

impl Ingestor {
    /// Opens `<data_dir>/ledger.db`; OCR models load from `models_dir` on the first board.
    pub fn new(config: &Config, models_dir: impl Into<PathBuf>) -> Result<Self> {
        std::fs::create_dir_all(&config.data_dir)?;
        Ok(Self {
            ledger: Ledger::open(&config.data_dir.join("ledger.db"))?,
            engine: OcrsEngine::new(models_dir),
            boards_dir: config.boards_dir.clone(),
        })
    }

    /// `None` when the file was already seen. Never panics: errors are recorded as `Outcome::Error`.
    pub fn process_file(&mut self, path: &Path) -> Option<Outcome> {
        match self.ledger.seen(path) {
            Ok(true) => return None,
            Ok(false) => {}
            Err(err) => eprintln!("cowch: ledger: {err:#}"),
        }
        Some(match self.try_process(path) {
            Ok(outcome) => outcome,
            Err(err) => {
                eprintln!("cowch: {}: {err:#}", path.display());
                if let Err(err) = self.ledger.record_file(path, Outcome::Error) {
                    eprintln!("cowch: ledger: {err:#}");
                }
                Outcome::Error
            }
        })
    }

    fn try_process(&mut self, path: &Path) -> Result<Outcome> {
        let img = image::open(path)?.to_rgb8();
        if !detect::is_scoreboard(&img) {
            return self.record(path, Outcome::NotBoard);
        }
        let captured_at = captured_at(path)?;
        let recent = self.ledger.boards_since(captured_at - DUPLICATE_WINDOW)?;
        let cells_hash = cells_hash(&img)?;
        if recent.iter().any(|b| b.cells_hash == cells_hash) {
            return self.record(path, Outcome::Duplicate);
        }
        let board = self.read_board(&img, path, captured_at)?;
        let stats_key = stats_key(&board);
        if recent.iter().any(|b| b.stats_key == stats_key) {
            return self.record(path, Outcome::Duplicate);
        }
        let stem = path.file_stem().context("no file name")?;
        let md_path = self.boards_dir.join(stem).with_extension("md");
        write_atomically(&md_path, &markdown::render(&board))?;
        self.ledger.insert_board(&NewBoard {
            image_path: path,
            md_path: &md_path,
            cells_hash,
            stats_key: &stats_key,
            captured_at,
        })?;
        Ok(Outcome::Board)
    }

    fn record(&self, path: &Path, outcome: Outcome) -> Result<Outcome> {
        self.ledger.record_file(path, outcome)?;
        Ok(outcome)
    }

    fn read_board(
        &mut self,
        img: &RgbImage,
        path: &Path,
        captured_at: DateTime<Local>,
    ) -> Result<Scoreboard> {
        let mut teams = board::read_teams(img, &mut self.engine)?;
        let mut hero_stats = board::read_hero_panel(img, &mut self.engine)?;
        let panel_hero = match hero_stats.first() {
            Some((label, _)) if label == "Hero" => Some(hero_stats.remove(0).1),
            _ => None,
        };
        if let Some(me) = teams
            .iter_mut()
            .flat_map(|t| &mut t.players)
            .find(|p| p.is_self)
        {
            // The row icon gives a stable hero id; the panel's OCR text is only a fallback.
            me.hero = me.hero.take().or(panel_hero);
        }
        Ok(Scoreboard {
            captured_at,
            source: path.to_path_buf(),
            teams,
            rank_range: None,
            hero_stats,
        })
    }

    /// Marks every existing screenshot seen without reading it, so a first run skips the backlog.
    pub fn first_run_backlog(&self, screenshots_dir: &Path) -> Result<usize> {
        let mut count = 0;
        for entry in std::fs::read_dir(screenshots_dir)? {
            let path = entry?.path();
            if is_screenshot(&path) && !self.ledger.seen(&path)? {
                self.ledger.record_file(&path, Outcome::NotBoard)?;
                count += 1;
            }
        }
        Ok(count)
    }
}

/// Watches `screenshots_dir` on the calling thread (at low priority) and calls `on_board` with each new `.md` path.
pub fn watch(config: &Config, models_dir: &Path, mut on_board: impl FnMut(&Path)) -> Result<()> {
    if let Err(err) =
        thread_priority::set_current_thread_priority(thread_priority::ThreadPriority::Min)
    {
        eprintln!("cowch: low priority unavailable: {err:?}");
    }
    let mut ingestor = Ingestor::new(config, models_dir)?;
    let (tx, rx) = mpsc::channel();
    let mut debouncer = new_debouncer(DEBOUNCE, None, tx)?;
    debouncer.watch(&config.screenshots_dir, RecursiveMode::NonRecursive)?;
    for result in rx {
        let Ok(events) = result else {
            continue;
        };
        for path in events.iter().flat_map(|e| &e.paths) {
            if !is_screenshot(path) || !path.is_file() {
                continue;
            }
            if ingestor.process_file(path) == Some(Outcome::Board) {
                on_board(
                    &config
                        .boards_dir
                        .join(path.file_stem().unwrap_or_default())
                        .with_extension("md"),
                );
            }
        }
    }
    Ok(())
}

fn is_screenshot(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("png"))
}

/// From `ScreenShot_YY-MM-DD_HH-MM-SS-000.jpg`, else the file's modified time.
fn captured_at(path: &Path) -> Result<DateTime<Local>> {
    if let Some(time) = filename_time(path) {
        return Ok(time);
    }
    Ok(std::fs::metadata(path)?.modified()?.into())
}

fn filename_time(path: &Path) -> Option<DateTime<Local>> {
    let stem = path.file_stem()?.to_str()?.strip_prefix(FILENAME_PREFIX)?;
    let naive =
        NaiveDateTime::parse_from_str(stem.get(..FILENAME_TIME_LEN)?, FILENAME_TIME).ok()?;
    Local.from_local_datetime(&naive).earliest()
}

/// FNV-1a over every stat cell shrunk and thresholded to black and white, so it matches only identical stats.
fn cells_hash(img: &RgbImage) -> Result<u64> {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0100_0000_01b3;
    let layout = layout::locate(img)?;
    let gray = imageops::grayscale(img);
    let (w, h) = CELL_HASH_SIZE;
    let mut hash = FNV_OFFSET;
    for rect in layout.tables.iter().flatten().flat_map(|row| row.stats) {
        let cell = imageops::crop_imm(&gray, rect.x, rect.y, rect.w, rect.h).to_image();
        let small = imageops::resize(&cell, w, h, imageops::FilterType::Triangle);
        for p in small.pixels() {
            hash = (hash ^ u64::from(p[0] >= CELL_INK_LUMA)).wrapping_mul(FNV_PRIME);
        }
    }
    Ok(hash)
}

/// Every player's numeric stats, in table order; `?` for unreadable cells.
fn stats_key(board: &Scoreboard) -> String {
    let player = |p: &cowch_core::PlayerRow| {
        [
            p.eliminations,
            p.assists,
            p.deaths,
            p.damage,
            p.healing,
            p.mitigation,
        ]
        .map(|v| v.map_or("?".to_string(), |v| v.to_string()))
        .join(",")
    };
    board
        .teams
        .iter()
        .map(|t| t.players.iter().map(player).collect::<Vec<_>>().join(";"))
        .collect::<Vec<_>>()
        .join("|")
}

fn write_atomically(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("md.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Datelike, Timelike};

    #[test]
    fn filename_gives_capture_time() {
        let t = filename_time(Path::new("x/ScreenShot_26-12-27_21-04-11-000.jpg")).unwrap();
        assert_eq!(
            (
                t.year(),
                t.month(),
                t.day(),
                t.hour(),
                t.minute(),
                t.second()
            ),
            (2026, 12, 27, 21, 4, 11)
        );
        assert!(filename_time(Path::new("other.png")).is_none());
    }
}
