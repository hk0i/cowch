use crate::layout::{self, Rect};
use crate::OcrsEngine;
use cowch_core::{CellKind, OcrEngine, PlayerRow, Role, Side, Team};
use cowch_icons::{Catalog, Kind};
use image::{imageops, GrayImage, RgbImage};

const INK_MARGIN: u32 = 3;
const NUMBER_SCALE: u32 = 2;
/// Largest fingerprint distance accepted as a match; measured in `icons-build --holdout`.
pub const HERO_MAX_DISTANCE: u32 = 24;
pub const ROLE_MAX_DISTANCE: u32 = 12;

fn cut(img: &RgbImage, r: Rect) -> RgbImage {
    imageops::crop_imm(img, r.x, r.y, r.w, r.h).to_image()
}

/// Hero id from the row portrait; `None` for empty slots, respawn timers and unknown icons.
fn hero(img: &RgbImage, r: Rect) -> Option<String> {
    let fp = cowch_icons::fingerprint(&cut(img, r));
    let (entry, _) = cowch_icons::nearest(
        &fp,
        &Catalog::bundled().icons,
        Kind::Hero,
        HERO_MAX_DISTANCE,
    )?;
    (!cowch_icons::NOT_A_HERO.contains(&entry.name.as_str())).then(|| entry.name.clone())
}

fn role(img: &RgbImage, r: Rect) -> Option<Role> {
    let fp = cowch_icons::role_fingerprint(&cut(img, r));
    let (entry, _) = cowch_icons::nearest(
        &fp,
        &Catalog::bundled().icons,
        Kind::Role,
        ROLE_MAX_DISTANCE,
    )?;
    match entry.name.as_str() {
        "tank" => Some(Role::Tank),
        "damage" => Some(Role::Damage),
        "support" => Some(Role::Support),
        _ => None,
    }
}
const HERO_NAME_MIN_LETTERS: usize = 3;
const BADGE_MAX_CHARS: usize = 2;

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

/// Reads both tables of a scoreboard, heroes and roles from their icons.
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
                hero: hero(img, row.hero),
                role: role(img, row.role),
                eliminations,
                assists,
                deaths,
                damage,
                healing,
                mitigation,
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

/// Hero panel as `(label, value)` pairs, hero name first as `("Hero", name)`; empty without a panel.
pub fn read_hero_panel(
    img: &RgbImage,
    engine: &mut OcrsEngine,
) -> anyhow::Result<Vec<(String, String)>> {
    let Some(panel) = layout::hero_panel(img) else {
        return Ok(Vec::new());
    };
    let gray = image::DynamicImage::ImageRgb8(img.clone()).to_luma8();
    let lines = engine.read_lines(&crop(&gray, panel))?;
    Ok(pair_panel_lines(&lines))
}

/// Each value line sits above its label; the first other wordy line is the hero name, minus its rank badge.
fn pair_panel_lines(lines: &[String]) -> Vec<(String, String)> {
    let is_value = |l: &str| l.chars().next().is_some_and(|c| c.is_ascii_digit());
    let mut pairs = Vec::new();
    let mut hero = None;
    let mut lines = lines
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .peekable();
    while let Some(line) = lines.next() {
        if is_value(line) {
            if let Some(label) = lines.next_if(|l| !is_value(l)) {
                pairs.push((label.to_string(), line.to_string()));
            }
        } else if hero.is_none()
            && line.chars().filter(|c| c.is_alphabetic()).count() >= HERO_NAME_MIN_LETTERS
        {
            hero = Some(strip_badge(line).to_string());
        }
    }
    if let Some(hero) = hero {
        pairs.insert(0, ("Hero".to_string(), hero));
    }
    pairs
}

/// Drops a short trailing token: the rank badge read as text.
fn strip_badge(line: &str) -> &str {
    match line.rsplit_once(' ') {
        Some((name, badge)) if badge.chars().count() <= BADGE_MAX_CHARS => name,
        _ => line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_drop_separators() {
        assert_eq!(parse_number("12,289"), Some(12289));
        assert_eq!(parse_number(""), None);
    }

    #[test]
    fn panel_values_pair_with_the_label_below() {
        let lines = [
            "9",
            "FINAL BLOWS",
            "I",
            "TORBJORN S",
            "27%",
            "WEAPON ACCURACY",
        ]
        .map(String::from);
        let pairs = pair_panel_lines(&lines);
        assert_eq!(pairs[0], ("Hero".into(), "TORBJORN".into()));
        assert_eq!(pairs[2], ("WEAPON ACCURACY".into(), "27%".into()));
    }
}
