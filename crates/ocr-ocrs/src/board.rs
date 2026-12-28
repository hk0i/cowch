use crate::layout::{self, Rect};
use cowch_core::{CellKind, OcrEngine, PlayerRow, Side, Team};
use image::{imageops, GrayImage, RgbImage};

const INK_MARGIN: u32 = 3;
const NUMBER_SCALE: u32 = 2;

fn crop(img: &GrayImage, r: Rect) -> GrayImage {
    imageops::crop_imm(img, r.x, r.y, r.w, r.h).to_image()
}

/// Shrinks `r` to its glyph pixels plus a margin; unchanged if it holds none.
fn ink_box(img: &RgbImage, r: Rect) -> Rect {
    let ink: Vec<(u32, u32)> = (r.y..r.y + r.h)
        .flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y)))
        .filter(|&(x, y)| layout::is_glyph(img.get_pixel(x, y)))
        .collect();
    let (Some(x0), Some(x1)) = (ink.iter().map(|p| p.0).min(), ink.iter().map(|p| p.0).max())
    else {
        return r;
    };
    let (y0, y1) = (
        ink.iter().map(|p| p.1).min().unwrap(),
        ink.iter().map(|p| p.1).max().unwrap(),
    );
    let x = x0.saturating_sub(INK_MARGIN).max(r.x);
    let y = y0.saturating_sub(INK_MARGIN).max(r.y);
    Rect {
        x,
        y,
        w: (x1 + INK_MARGIN + 1).min(r.x + r.w) - x,
        h: (y1 + INK_MARGIN + 1).min(r.y + r.h) - y,
    }
}

fn number_crop(img: &RgbImage, gray: &GrayImage, r: Rect) -> GrayImage {
    let cell = crop(gray, ink_box(img, r));
    let (w, h) = cell.dimensions();
    imageops::resize(
        &cell,
        w * NUMBER_SCALE,
        h * NUMBER_SCALE,
        imageops::FilterType::CatmullRom,
    )
}

/// Digits only, thousands separators dropped; `None` if nothing numeric was read.
pub fn parse_number(text: &str) -> Option<u32> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// Reads both tables of a scoreboard; hero and role stay `None` (icon tasks).
pub fn read_teams(img: &RgbImage, engine: &mut dyn OcrEngine) -> anyhow::Result<[Team; 2]> {
    let layout = layout::locate(img)?;
    let gray = image::DynamicImage::ImageRgb8(img.clone()).to_luma8();
    let mut read_table = |rows: &[layout::RowCells], side| -> anyhow::Result<Team> {
        let mut players = Vec::new();
        for row in rows {
            let name = engine.read_cell(&crop(&gray, row.name), CellKind::Name)?;
            let mut stats = [None; layout::STAT_COLUMNS];
            for (stat, rect) in stats.iter_mut().zip(row.stats) {
                *stat = parse_number(
                    &engine.read_cell(&number_crop(img, &gray, rect), CellKind::Number)?,
                );
            }
            let [eliminations, assists, deaths, damage, healing, mitigation] = stats;
            let name = name.trim();
            players.push(PlayerRow {
                name: (!name.is_empty()).then(|| name.to_string()),
                is_self: row.is_self,
                eliminations,
                assists,
                deaths,
                damage,
                healing,
                mitigation,
                ..Default::default()
            });
        }
        Ok(Team { side, players })
    };
    let ours = read_table(&layout.tables[layout.ours], Side::Allies)?;
    Ok([
        ours,
        read_table(&layout.tables[1 - layout.ours], Side::Enemies)?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_drop_separators() {
        assert_eq!(parse_number("12,289"), Some(12289));
        assert_eq!(parse_number(""), None);
    }
}
