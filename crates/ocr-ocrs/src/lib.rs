pub mod board;
pub mod layout;

use anyhow::Context;
use cowch_core::{CellKind, OcrEngine};
use image::GrayImage;
use ocrs::{ImageSource, OcrEngineParams};
use rten_imageproc::{RectF, RotatedRect};
use std::path::PathBuf;

const DIGITS: &str = "0123456789,";
/// Fraction of the tallest word's height a word needs to count as part of the name.
const NAME_WORD_MIN_HEIGHT: f32 = 0.75;

/// `ocrs` engine; models load from `models_dir` on the first read.
pub struct OcrsEngine {
    models_dir: PathBuf,
    loaded: Option<Loaded>,
}

/// One engine per cell kind, since `allowed_chars` is fixed at construction.
struct Loaded {
    names: ocrs::OcrEngine,
    numbers: ocrs::OcrEngine,
}

impl OcrsEngine {
    /// `models_dir` holds `text-detection.onnx` and `text-recognition.onnx`.
    pub fn new(models_dir: impl Into<PathBuf>) -> Self {
        Self {
            models_dir: models_dir.into(),
            loaded: None,
        }
    }

    fn engine(&self, allowed_chars: Option<&str>) -> anyhow::Result<ocrs::OcrEngine> {
        let load = |file: &str| {
            let path = self.models_dir.join(file);
            rten::Model::load_file(&path).with_context(|| format!("load {}", path.display()))
        };
        Ok(ocrs::OcrEngine::new(OcrEngineParams {
            detection_model: Some(load("text-detection.onnx")?),
            recognition_model: Some(load("text-recognition.onnx")?),
            allowed_chars: allowed_chars.map(str::to_string),
            ..Default::default()
        })?)
    }

    fn loaded(&mut self) -> anyhow::Result<&Loaded> {
        if self.loaded.is_none() {
            self.loaded = Some(Loaded {
                names: self.engine(None)?,
                numbers: self.engine(Some(DIGITS))?,
            });
        }
        Ok(self.loaded.as_ref().expect("just loaded"))
    }

    /// Every text line in `img`, top to bottom.
    pub fn read_lines(&mut self, img: &GrayImage) -> anyhow::Result<Vec<String>> {
        let engine = &self.loaded()?.names;
        let input =
            engine.prepare_input(ImageSource::from_bytes(img.as_raw(), img.dimensions())?)?;
        let words = engine.detect_words(&input)?;
        let lines = engine.find_text_lines(&input, &words);
        let text = engine.recognize_text(&input, &lines)?;
        Ok(text.into_iter().flatten().map(|l| l.to_string()).collect())
    }
}

impl OcrEngine for OcrsEngine {
    fn read_cell(&mut self, cell: &GrayImage, kind: CellKind) -> anyhow::Result<String> {
        let loaded = self.loaded()?;
        let source = ImageSource::from_bytes(cell.as_raw(), cell.dimensions())?;
        match kind {
            CellKind::Number => {
                // Number cells hold one line, so skip detection and recognise the whole crop.
                let input = loaded.numbers.prepare_input(source)?;
                let (w, h) = cell.dimensions();
                let whole = RotatedRect::from_rect(RectF::from_tlbr(0., 0., h as f32, w as f32));
                let lines = loaded.numbers.recognize_text(&input, &[vec![whole]])?;
                Ok(lines.into_iter().flatten().map(|l| l.to_string()).collect())
            }
            CellKind::Name => {
                // Name cells also hold titles and rank badges; the name is the tallest line.
                let engine = &loaded.names;
                let input = engine.prepare_input(source)?;
                let words = engine.detect_words(&input)?;
                let lines = engine.find_text_lines(&input, &words);
                let tallest = lines
                    .iter()
                    .max_by(|a, b| line_height(a).total_cmp(&line_height(b)));
                let Some(line) = tallest else {
                    return Ok(String::new());
                };
                // Rank badges sit on the name line but are smaller than the name.
                let height = line_height(line);
                let name: Vec<RotatedRect> = line
                    .iter()
                    .filter(|w| w.height() >= height * NAME_WORD_MIN_HEIGHT)
                    .copied()
                    .collect();
                let text = engine.recognize_text(&input, &[name])?;
                Ok(text.into_iter().flatten().map(|l| l.to_string()).collect())
            }
        }
    }
}

fn line_height(words: &[RotatedRect]) -> f32 {
    words.iter().map(|w| w.height()).fold(0., f32::max)
}
