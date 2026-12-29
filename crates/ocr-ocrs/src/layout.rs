//! Finds the two team tables on a scoreboard by brightness and shape only; team colours are user-set.

use anyhow::{bail, Context};
use image::{Rgb, RgbImage};

/// Stat columns, left to right: E, A, D, DMG, H, MIT.
pub const STAT_COLUMNS: usize = 6;
const HEADER_MIN_WIDTH: u32 = 600;
const HEADER_HEIGHT: std::ops::RangeInclusive<u32> = 12..=60;
const GLYPH_HEIGHT: std::ops::RangeInclusive<u32> = 7..=22;
/// A self-row is this much brighter than its team's median row.
/// Header bar border pixels to skip when looking for labels.
const EDGE_MARGIN: u32 = 6;
const SELF_ROW_GAIN: f32 = 1.12;
/// With the hero panel the tables shift left: their centre is at most this % of the screen width (vs ~50 without).
const PANEL_MAX_TABLE_CENTRE: u32 = 45;
const PANEL_GAP: u32 = 16;
/// The panel ends above the ability bar, at this % of the screen height.
const PANEL_BOTTOM_PCT: u32 = 85;
/// Panel width as a % of the screen height; it does not scale with the tables.
const PANEL_WIDTH_PCT: u32 = 41;
/// The panel is opaque: this % of its pixels sit within the tolerance of its median brightness.
const PANEL_MIN_FLAT_PCT: usize = 80;
const PANEL_FLAT_TOLERANCE: i32 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone)]
pub struct RowCells {
    /// Role glyph strip at the row's left edge.
    pub role: Rect,
    /// Square hero portrait right of the role strip.
    pub hero: Rect,
    pub name: Rect,
    pub stats: [Rect; STAT_COLUMNS],
    pub is_self: bool,
}

#[derive(Debug, Clone)]
pub struct Layout {
    /// Top and bottom table, in screen order.
    pub tables: [Vec<RowCells>; 2],
    /// Index of our table: the one holding the self-row, else the top one.
    pub ours: usize,
    /// False when no self-row was found and the top-table fallback was used.
    pub self_found: bool,
}

fn value(p: &Rgb<u8>) -> u8 {
    *p.0.iter().max().unwrap()
}

fn saturation(p: &Rgb<u8>) -> u8 {
    value(p) - *p.0.iter().min().unwrap()
}

/// Light grey header bar pixel.
fn is_header(p: &Rgb<u8>) -> bool {
    value(p) > 180 && saturation(p) < 40
}

/// White or grey stat text (zeros are dimmed) on any team colour.
pub(crate) fn is_glyph(p: &Rgb<u8>) -> bool {
    value(p) > 150 && saturation(p) < 60
}

/// Inclusive-exclusive runs of `true`, merging gaps up to `max_gap`.
fn runs(flags: impl Iterator<Item = bool>, max_gap: u32) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (i, on) in flags.enumerate() {
        let i = i as u32;
        if !on {
            continue;
        }
        match out.last_mut() {
            Some(last) if i <= last.1 + max_gap => last.1 = i + 1,
            _ => out.push((i, i + 1)),
        }
    }
    out
}

/// Header bar: `(top, bottom, left, right)`.
fn find_header(img: &RgbImage) -> Option<(u32, u32, u32, u32)> {
    let longest = |y: u32| {
        runs((0..img.width()).map(|x| is_header(img.get_pixel(x, y))), 40)
            .into_iter()
            .max_by_key(|r| r.1 - r.0)
            .filter(|r| r.1 - r.0 >= HEADER_MIN_WIDTH)
    };
    let bands = runs((0..img.height() / 2).map(|y| longest(y).is_some()), 0);
    let (top, bottom) = bands
        .into_iter()
        .find(|b| HEADER_HEIGHT.contains(&(b.1 - b.0)))?;
    let (left, right) = longest((top + bottom) / 2)?;
    Some((top, bottom, left, right))
}

/// Centres of the last six dark labels in the header (E … MIT).
fn stat_columns(
    img: &RgbImage,
    (top, bottom, left, right): (u32, u32, u32, u32),
) -> Option<[u32; STAT_COLUMNS]> {
    let dark = |x: u32| (top..bottom).any(|y| value(img.get_pixel(x, y)) < 140);
    let (left, right) = (left + EDGE_MARGIN, right - EDGE_MARGIN);
    let labels = runs((left..right).map(dark), 8);
    let labels = labels.get(labels.len().checked_sub(STAT_COLUMNS)?..)?;
    let centres: Vec<u32> = labels.iter().map(|r| left + (r.0 + r.1) / 2).collect();
    centres.try_into().ok()
}

/// Vertical glyph runs `(top, bottom)` in the E, A and D columns.
fn text_rows(img: &RgbImage, header_bottom: u32, cols: &[u32; STAT_COLUMNS]) -> Vec<(u32, u32)> {
    let half = (cols[1] - cols[0]) / 2;
    let has_text = |y: u32| {
        cols[..3].iter().any(|&cx| {
            (cx - half..cx + half)
                .filter(|&x| is_glyph(img.get_pixel(x, y)))
                .count()
                >= 2
        })
    };
    runs((header_bottom..img.height()).map(has_text), 3)
        .into_iter()
        .map(|(a, b)| (a + header_bottom, b + header_bottom))
        .filter(|r| GLYPH_HEIGHT.contains(&(r.1 - r.0)))
        .collect()
}

/// Median HSV value, so stat text does not count; the highlight brightens the team colour, see-through scenery shifts its hue.
fn median_value(img: &RgbImage, r: Rect) -> f32 {
    let mut values: Vec<u8> = (r.y..r.y + r.h)
        .flat_map(|y| (r.x..r.x + r.w).map(move |x| value(img.get_pixel(x, y))))
        .collect();
    values.sort_unstable();
    values[values.len() / 2] as f32
}

/// Each row's background brightness over its team's median row.
/// Takes the lower of the E–D and DMG–MIT halves, since see-through rows can catch a bright scene on one side.
fn brightness_gains(img: &RgbImage, table: &[RowCells]) -> Vec<f32> {
    let half_gains = |cols: std::ops::Range<usize>| -> Vec<f32> {
        let lum: Vec<f32> = table
            .iter()
            .map(|r| {
                let (first, last) = (r.stats[cols.start], r.stats[cols.end - 1]);
                median_value(
                    img,
                    Rect {
                        x: first.x,
                        y: r.name.y,
                        w: last.x + last.w - first.x,
                        h: r.name.h,
                    },
                )
            })
            .collect();
        let mut sorted = lum.clone();
        sorted.sort_by(f32::total_cmp);
        let median = sorted[sorted.len() / 2].max(1.);
        lum.iter().map(|l| l / median).collect()
    };
    let (left, right) = (half_gains(0..3), half_gains(3..STAT_COLUMNS));
    left.iter().zip(&right).map(|(l, r)| l.min(*r)).collect()
}

/// Hero panel: an opaque dark box right of the tables, which then sit left of centre.
pub fn hero_panel(img: &RgbImage) -> Option<Rect> {
    let (top, _, left, right) = find_header(img)?;
    if (left + right) / 2 > img.width() * PANEL_MAX_TABLE_CENTRE / 100 {
        return None;
    }
    let x = right + PANEL_GAP;
    let panel = Rect {
        x,
        y: top,
        w: (img.height() * PANEL_WIDTH_PCT / 100).min(img.width().checked_sub(x)?),
        h: (img.height() * PANEL_BOTTOM_PCT / 100).checked_sub(top)?,
    };
    let mut values: Vec<u8> = (panel.y + panel.h / 3..panel.y + panel.h * 2 / 3)
        .step_by(3)
        .flat_map(|y| (panel.x..panel.x + panel.w).step_by(3).map(move |x| (x, y)))
        .map(|(x, y)| value(img.get_pixel(x, y)))
        .collect();
    values.sort_unstable();
    let median = i32::from(values[values.len() / 2]);
    let flat = values
        .iter()
        .filter(|&&v| (i32::from(v) - median).abs() <= PANEL_FLAT_TOLERANCE)
        .count();
    (flat * 100 >= values.len() * PANEL_MIN_FLAT_PCT).then_some(panel)
}

pub fn locate(img: &RgbImage) -> anyhow::Result<Layout> {
    let header = find_header(img).context("no header bar")?;
    let (_, header_bottom, left, _) = header;
    let cols = stat_columns(img, header).context("header has fewer than six labels")?;
    let rows = text_rows(img, header_bottom, &cols);
    if rows.len() < 4 {
        bail!("found {} rows", rows.len());
    }
    // Rows are evenly spaced; the first wider gap is the VS divider, the next one ends the bottom table.
    let pitch = rows[1].0 - rows[0].0;
    let split = (1..rows.len())
        .find(|&i| rows[i].0 - rows[i - 1].0 > pitch * 3 / 2)
        .context("no VS gap")?;
    let (top, bottom) = rows.split_at(split);
    let bottom_len = 1 + bottom
        .windows(2)
        .take_while(|w| w[1].0 - w[0].0 <= pitch * 3 / 2)
        .count();
    let bottom = &bottom[..bottom_len];
    for team in [top, bottom] {
        if !(5..=6).contains(&team.len()) {
            bail!("team with {} rows", team.len());
        }
    }
    let gaps: Vec<u32> = (0..STAT_COLUMNS)
        .map(|i| {
            let prev = if i > 0 {
                cols[i] - cols[i - 1]
            } else {
                u32::MAX
            };
            let next = if i + 1 < STAT_COLUMNS {
                cols[i + 1] - cols[i]
            } else {
                prev
            };
            prev.min(next)
        })
        .collect();
    let name_x = left + (cols[0] - left) / 5;
    let name_w = (cols[0] - left) * 3 / 5;
    let cells = |team: &[(u32, u32)]| -> Vec<RowCells> {
        team.iter()
            .map(|&(t, b)| {
                let mid = (t + b) / 2;
                let row_top = mid - pitch / 2 + 2;
                let stats = std::array::from_fn(|i| {
                    let half = gaps[i] * 9 / 20;
                    Rect {
                        x: cols[i] - half,
                        y: t - 4,
                        w: half * 2,
                        h: b - t + 8,
                    }
                });
                let name = Rect {
                    x: name_x,
                    y: row_top,
                    w: name_w,
                    h: pitch - 4,
                };
                let role_w = pitch * 2 / 5;
                let role_side = role_w - 4;
                let role = Rect {
                    x: left + 2,
                    y: mid - role_side / 2,
                    w: role_side,
                    h: role_side,
                };
                // Inset so the team-coloured portrait background stays out.
                let inset = pitch / 8;
                let hero = Rect {
                    x: left + role_w + inset,
                    y: row_top + inset,
                    w: pitch - 4 - inset * 2,
                    h: pitch - 4 - inset * 2,
                };
                RowCells {
                    role,
                    hero,
                    name,
                    stats,
                    is_self: false,
                }
            })
            .collect()
    };
    let mut tables = [cells(top), cells(bottom)];
    let mut best: Option<(f32, usize, usize)> = None;
    for (ti, table) in tables.iter().enumerate() {
        for (ri, gain) in brightness_gains(img, table).into_iter().enumerate() {
            if gain > SELF_ROW_GAIN && best.is_none_or(|b| gain > b.0) {
                best = Some((gain, ti, ri));
            }
        }
    }
    if let Some((_, ti, ri)) = best {
        tables[ti][ri].is_self = true;
    }
    Ok(Layout {
        tables,
        ours: best.map_or(0, |b| b.1),
        self_found: best.is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_merge_small_gaps() {
        let flags = [false, true, true, false, true, false, false, false, true];
        assert_eq!(runs(flags.into_iter(), 1), vec![(1, 5), (8, 9)]);
    }

    #[test]
    fn blank_image_has_no_layout() {
        assert!(locate(&RgbImage::new(1920, 1080)).is_err());
    }
}
