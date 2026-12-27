use image::GrayImage;

/// Lets engines restrict numeric cells to digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellKind {
    Name,
    Number,
}

/// Reads the text in one cropped cell; implementations may keep loaded models between calls.
pub trait OcrEngine: Send {
    fn read_cell(&mut self, cell: &GrayImage, kind: CellKind) -> anyhow::Result<String>;
}
