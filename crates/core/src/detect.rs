//! Scoreboard detection by layout: brightness only, never hue (team colours are user-configurable).

use image::{imageops, imageops::FilterType, GrayImage, RgbImage};

const W: u32 = 160;
const H: u32 = 90;
/// Columns sampled: both team tables cover this band in every supported layout.
const STRIP: std::ops::Range<u32> = 48..72;
/// Rows where the white column-header bar can sit (in-match and post-match).
const HEADER_ROWS: std::ops::Range<usize> = 8..22;
const MIN_HEADER_LUMA: f32 = 150.0;
/// The "VS" gap sits this many rows below the header.
const GAP_OFFSET: std::ops::Range<usize> = 26..40;
const TABLE_ROWS: usize = 24;
/// The VS gap must be this much darker than the mean of the top table...
const MAX_GAP_TO_TOP: f32 = 0.6;
/// ...and than the bright rows of the bottom table.
const MAX_GAP_TO_BOTTOM: f32 = 0.85;

/// True when `img` is a Tab scoreboard: a white header bar, a team table, a dark VS gap, then a second table.
pub fn is_scoreboard(img: &RgbImage) -> bool {
    let profile = row_profile(&imageops::grayscale(img));
    HEADER_ROWS
        .filter(|&h| profile[h] >= MIN_HEADER_LUMA)
        .any(|h| has_tables_below(&profile, h))
}

/// Mean luma per row of the downscaled strip.
fn row_profile(gray: &GrayImage) -> Vec<f32> {
    let small = imageops::resize(gray, W, H, FilterType::Triangle);
    (0..H)
        .map(|y| {
            STRIP
                .clone()
                .map(|x| small.get_pixel(x, y)[0] as f32)
                .sum::<f32>()
                / STRIP.len() as f32
        })
        .collect()
}

fn has_tables_below(p: &[f32], header: usize) -> bool {
    let mean = |r: std::ops::Range<usize>| p[r.clone()].iter().sum::<f32>() / r.len() as f32;
    let (gap, gap_luma) = GAP_OFFSET
        .map(|o| header + o)
        .map(|g| (g, mean(g..g + 2)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("non-empty range");
    let top = mean(header + 2..gap - 1);
    let bottom = upper_half_mean(&p[gap + 3..(gap + 3 + TABLE_ROWS).min(p.len())]);
    gap_luma <= MAX_GAP_TO_TOP * top && gap_luma <= MAX_GAP_TO_BOTTOM * bottom
}

/// Mean of the brighter half: table rows count, their dark separators do not.
fn upper_half_mean(rows: &[f32]) -> f32 {
    let mut v = rows.to_vec();
    v.sort_by(|a, b| b.total_cmp(a));
    let half = &v[..v.len().div_ceil(2)];
    half.iter().sum::<f32>() / half.len() as f32
}
