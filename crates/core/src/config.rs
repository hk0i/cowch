use anyhow::{Context, Result};
use directories::{ProjectDirs, UserDirs};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub screenshots_dir: PathBuf,
    pub boards_dir: PathBuf,
    /// Ledger, learned fingerprints and unlabeled crops.
    pub data_dir: PathBuf,
    /// Replaces the built-in coaching prompt when set.
    pub prompt_file: Option<PathBuf>,
}

/// Command-line folder flags; each beats `config.toml`, which beats the OS default.
#[derive(Debug, Clone, Default)]
pub struct Overrides {
    pub screenshots_dir: Option<PathBuf>,
    pub boards_dir: Option<PathBuf>,
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Default, Deserialize)]
struct FileConfig {
    screenshots_dir: Option<PathBuf>,
    boards_dir: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    prompt_file: Option<PathBuf>,
}

impl Config {
    pub fn load(overrides: Overrides) -> Result<Self> {
        let dirs = ProjectDirs::from("", "", "cowch").context("no home directory")?;
        let path = dirs.config_dir().join("config.toml");
        let file: FileConfig = match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).with_context(|| format!("reading {}", path.display()))?,
            Err(_) => FileConfig::default(),
        };

        let data_dir = overrides.data_dir.or(file.data_dir).unwrap_or_else(|| dirs.data_dir().to_path_buf());
        Ok(Self {
            screenshots_dir: overrides
                .screenshots_dir
                .or(file.screenshots_dir)
                .unwrap_or_else(default_screenshots_dir),
            boards_dir: overrides.boards_dir.or(file.boards_dir).unwrap_or_else(|| data_dir.join("boards")),
            data_dir,
            prompt_file: file.prompt_file,
        })
    }
}

fn default_screenshots_dir() -> PathBuf {
    let documents = UserDirs::new()
        .and_then(|u| u.document_dir().map(PathBuf::from))
        .unwrap_or_default();
    documents.join("Overwatch").join("ScreenShots").join("Overwatch")
}
