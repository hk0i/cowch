//! Icon fingerprints: a 64-bit dHash plus 3x3 zone mean colours. Not reversible to an image.

use image::{imageops, imageops::FilterType, RgbImage};
use serde::{Deserialize, Serialize};

/// Zone colour distance (sum of channel diffs over 9 zones) worth one hash bit.
const ZONE_DIFF_PER_BIT: u32 = 64;
/// Darkest channel value of a white role glyph pixel.
const GLYPH_MIN: u8 = 180;
/// Learned labels that mean "no hero here": empty slot, respawn timer, UI clutter.
pub const NOT_A_HERO: [&str; 3] = ["none", "dead", "junk"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Hero,
    Role,
    Rank,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    #[serde(with = "hex_u64")]
    pub hash: u64,
    pub zones: [[u8; 3]; 9],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    pub kind: Kind,
    #[serde(flatten)]
    pub fingerprint: Fingerprint,
}

/// The `assets/icon-fingerprints.toml` file.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Catalog {
    #[serde(rename = "icon")]
    pub icons: Vec<Entry>,
}

impl Catalog {
    /// The catalog shipped in `assets/icon-fingerprints.toml`.
    pub fn bundled() -> &'static Catalog {
        static CATALOG: std::sync::OnceLock<Catalog> = std::sync::OnceLock::new();
        CATALOG.get_or_init(|| {
            toml::from_str(include_str!("../../../assets/icon-fingerprints.toml"))
                .expect("bundled icon catalog parses")
        })
    }
}

/// TOML integers are i64, so the hash is stored as 16 hex digits.
mod hex_u64 {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &u64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{v:016x}"))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
        u64::from_str_radix(&String::deserialize(d)?, 16).map_err(D::Error::custom)
    }
}

pub fn fingerprint(img: &RgbImage) -> Fingerprint {
    let gray = imageops::grayscale(img);
    let small = imageops::resize(&gray, 9, 8, FilterType::Triangle);
    let mut hash = 0u64;
    for y in 0..8 {
        for x in 0..8 {
            hash <<= 1;
            if small.get_pixel(x, y)[0] < small.get_pixel(x + 1, y)[0] {
                hash |= 1;
            }
        }
    }
    let tiny = imageops::resize(img, 3, 3, FilterType::Triangle);
    let mut zones = [[0u8; 3]; 9];
    for (zone, px) in zones.iter_mut().zip(tiny.pixels()) {
        *zone = px.0;
    }
    Fingerprint { hash, zones }
}

/// Fingerprint of the white role glyph alone, so the user-set team colour behind it does not count.
pub fn role_fingerprint(img: &RgbImage) -> Fingerprint {
    fingerprint(&RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let white = img.get_pixel(x, y).0.iter().all(|&c| c > GLYPH_MIN);
        image::Rgb([if white { 255 } else { 0 }; 3])
    }))
}

/// Hash bits that differ plus zone colour difference in bit units; zones count only when `use_zones`.
pub fn distance(a: &Fingerprint, b: &Fingerprint, use_zones: bool) -> u32 {
    let bits = (a.hash ^ b.hash).count_ones();
    if !use_zones {
        return bits;
    }
    let zone: u32 = a
        .zones
        .iter()
        .flatten()
        .zip(b.zones.iter().flatten())
        .map(|(x, y)| x.abs_diff(*y) as u32)
        .sum();
    bits + zone / ZONE_DIFF_PER_BIT
}

/// Closest entry of `kind` within `max_distance`. Role glyphs sit on user-chosen team colours, so their zones are ignored.
pub fn nearest<'a>(
    fp: &Fingerprint,
    entries: &'a [Entry],
    kind: Kind,
    max_distance: u32,
) -> Option<(&'a Entry, u32)> {
    entries
        .iter()
        .filter(|e| e.kind == kind)
        .map(|e| (e, distance(fp, &e.fingerprint, kind != Kind::Role)))
        .min_by_key(|(_, d)| *d)
        .filter(|(_, d)| *d <= max_distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn gradient(flip: bool) -> RgbImage {
        RgbImage::from_fn(32, 32, |x, _| {
            let v = (x * 8) as u8;
            Rgb([if flip { 255 - v } else { v }; 3])
        })
    }

    fn entry(name: &str, img: &RgbImage) -> Entry {
        Entry {
            name: name.into(),
            kind: Kind::Hero,
            fingerprint: fingerprint(img),
        }
    }

    #[test]
    fn identical_image_has_zero_distance() {
        let fp = fingerprint(&gradient(false));
        assert_eq!(distance(&fp, &fp, true), 0);
    }

    #[test]
    fn nearest_picks_closest_and_respects_threshold() {
        let entries = [
            entry("up", &gradient(false)),
            entry("down", &gradient(true)),
        ];
        let fp = fingerprint(&gradient(true));
        assert_eq!(
            nearest(&fp, &entries, Kind::Hero, 5).unwrap().0.name,
            "down"
        );
        assert!(nearest(&fp, &entries, Kind::Role, 64).is_none());
    }

    #[test]
    fn bundled_catalog_parses() {
        assert!(!Catalog::bundled().icons.is_empty());
    }

    #[test]
    fn catalog_round_trips_through_toml() {
        let cat = Catalog {
            icons: vec![entry("up", &gradient(false))],
        };
        let text = toml::to_string(&cat).unwrap();
        let back: Catalog = toml::from_str(&text).unwrap();
        assert_eq!(back.icons, cat.icons);
    }
}
