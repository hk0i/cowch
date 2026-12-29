use anyhow::{bail, Context, Result};
use chrono::{DateTime, Local};
use clap::{Parser, Subcommand, ValueEnum};
use cowch_core::{detect, markdown, Config, Overrides, Scoreboard};
use cowch_deliver::ClipboardSink;
use cowch_ingest::Ingestor;
use cowch_ledger::{CopyMode, Ledger, Outcome};
use cowch_ocr_ocrs::{board, OcrsEngine};
use image::RgbImage;
use std::io::Read;
use std::path::{Path, PathBuf};

const MODELS: [&str; 2] = ["text-detection.onnx", "text-recognition.onnx"];
const MODELS_URL: &str = "https://ocrs-models.s3-accelerate.amazonaws.com";

#[derive(Parser)]
#[command(name = "cowch", about = "Overwatch scoreboard screenshots to markdown")]
struct Cli {
    #[arg(long, global = true)]
    screenshots_dir: Option<PathBuf>,
    #[arg(long, global = true)]
    boards_dir: Option<PathBuf>,
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Process the given screenshots, or every unseen one in the screenshots folder.
    Scan { files: Vec<PathBuf> },
    /// Process new screenshots as they appear; a first run skips the existing backlog.
    Watch,
    /// Print one image's markdown without touching the ledger; `-` reads stdin.
    Read {
        #[arg(required_unless_present = "clipboard")]
        file: Option<PathBuf>,
        #[arg(long, conflicts_with = "file")]
        clipboard: bool,
    },
    /// Copy boards with the coaching prompt to the clipboard.
    Copy { which: Which },
    /// Download the OCR models into `<data_dir>/models`.
    Models,
}

#[derive(Clone, Copy, ValueEnum)]
enum Which {
    /// The newest board.
    Last,
    /// Every unreported board.
    All,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::load(Overrides {
        screenshots_dir: cli.screenshots_dir,
        boards_dir: cli.boards_dir,
        data_dir: cli.data_dir,
    })?;
    let models_dir = config.data_dir.join("models");
    match cli.command {
        Command::Scan { files } => scan(&config, &models_dir, files),
        Command::Watch => watch(&config, &models_dir),
        Command::Read { file, clipboard } => read(&models_dir, file.as_deref(), clipboard),
        Command::Copy { which } => copy(&config, which),
        Command::Models => download_models(&models_dir),
    }
}

fn scan(config: &Config, models_dir: &Path, files: Vec<PathBuf>) -> Result<()> {
    require_models(models_dir)?;
    let files = if files.is_empty() {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(&config.screenshots_dir)
            .with_context(|| format!("reading {}", config.screenshots_dir.display()))?
        {
            let path = entry?.path();
            if is_image(&path) {
                found.push(path);
            }
        }
        found.sort();
        found
    } else {
        files
    };
    let mut ingestor = Ingestor::new(config, models_dir)?;
    for path in files {
        match ingestor.process_file(&path) {
            None => println!("seen       {}", path.display()),
            Some(Outcome::Board) => println!("board      {}", md_path(config, &path).display()),
            Some(Outcome::NotBoard) => println!("not board  {}", path.display()),
            Some(Outcome::Duplicate) => println!("duplicate  {}", path.display()),
            Some(Outcome::Error) => println!("error      {}", path.display()),
        }
    }
    Ok(())
}

fn watch(config: &Config, models_dir: &Path) -> Result<()> {
    require_models(models_dir)?;
    if !config.data_dir.join("ledger.db").exists() {
        let skipped =
            Ingestor::new(config, models_dir)?.first_run_backlog(&config.screenshots_dir)?;
        println!("first run: skipped {skipped} existing screenshots");
    }
    println!("watching {}", config.screenshots_dir.display());
    cowch_ingest::watch(config, models_dir, |md| {
        println!("board      {}", md.display())
    })
}

fn read(models_dir: &Path, file: Option<&Path>, clipboard: bool) -> Result<()> {
    require_models(models_dir)?;
    let (img, source, captured_at) = if clipboard {
        let data = arboard::Clipboard::new()?
            .get_image()
            .context("no image on the clipboard")?;
        let rgba = image::RgbaImage::from_raw(
            data.width as u32,
            data.height as u32,
            data.bytes.into_owned(),
        )
        .context("bad clipboard image")?;
        (
            image::DynamicImage::from(rgba).to_rgb8(),
            PathBuf::from("clipboard"),
            Local::now(),
        )
    } else {
        let file = file.context("no file given")?;
        if file == Path::new("-") {
            let mut bytes = Vec::new();
            std::io::stdin().read_to_end(&mut bytes)?;
            (
                image::load_from_memory(&bytes)?.to_rgb8(),
                PathBuf::from("stdin"),
                Local::now(),
            )
        } else {
            let modified: DateTime<Local> = std::fs::metadata(file)?.modified()?.into();
            (image::open(file)?.to_rgb8(), file.to_path_buf(), modified)
        }
    };
    if !detect::is_scoreboard(&img) {
        bail!("not a scoreboard");
    }
    print!(
        "{}",
        markdown::render(&read_board(&img, models_dir, source, captured_at)?)
    );
    Ok(())
}

/// Same reading as ingest, minus dedupe and the ledger.
fn read_board(
    img: &RgbImage,
    models_dir: &Path,
    source: PathBuf,
    captured_at: DateTime<Local>,
) -> Result<Scoreboard> {
    let mut engine = OcrsEngine::new(models_dir);
    let mut teams = board::read_teams(img, &mut engine)?;
    let mut hero_stats = board::read_hero_panel(img, &mut engine)?;
    if hero_stats.first().is_some_and(|(label, _)| label == "Hero") {
        let hero = hero_stats.remove(0).1;
        if let Some(me) = teams
            .iter_mut()
            .flat_map(|t| &mut t.players)
            .find(|p| p.is_self)
        {
            me.hero = Some(hero);
        }
    }
    Ok(Scoreboard {
        captured_at,
        source,
        teams,
        rank_range: None,
        hero_stats,
    })
}

fn copy(config: &Config, which: Which) -> Result<()> {
    let mode = match which {
        Which::Last => CopyMode::Last,
        Which::All => CopyMode::Unreported,
    };
    let mut ledger = Ledger::open(&config.data_dir.join("ledger.db"))?;
    let prompt = cowch_deliver::load_prompt(config.prompt_file.as_deref())?;
    let count = cowch_deliver::copy(&mut ledger, mode, &prompt, &mut ClipboardSink)?;
    println!("copied {count} board(s)");
    Ok(())
}

fn download_models(models_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(models_dir)?;
    for name in MODELS {
        let path = models_dir.join(name);
        if path.exists() {
            println!("have       {}", path.display());
            continue;
        }
        println!("download   {name}");
        let response = ureq::get(&format!("{MODELS_URL}/{name}")).call()?;
        let tmp = path.with_extension("part");
        std::io::copy(
            &mut response.into_reader(),
            &mut std::fs::File::create(&tmp)?,
        )?;
        std::fs::rename(&tmp, &path)?;
    }
    Ok(())
}

fn require_models(models_dir: &Path) -> Result<()> {
    if MODELS.iter().any(|m| !models_dir.join(m).exists()) {
        bail!(
            "OCR models missing in {}; run `cowch models`",
            models_dir.display()
        );
    }
    Ok(())
}

fn md_path(config: &Config, image: &Path) -> PathBuf {
    config
        .boards_dir
        .join(image.file_stem().unwrap_or_default())
        .with_extension("md")
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("png"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_global_flags_after_subcommand() {
        let cli = Cli::try_parse_from(["cowch", "copy", "all", "--data-dir", "/tmp/d"]).unwrap();
        assert_eq!(cli.data_dir, Some(PathBuf::from("/tmp/d")));
        assert!(matches!(cli.command, Command::Copy { which: Which::All }));
    }
}
