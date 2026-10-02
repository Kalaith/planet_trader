//! Prepare Rajdhani glyphs before the first visible interface frame.

use std::collections::BTreeSet;

use macroquad_toolkit::ui::{
    default_ui_font, prepare_font_text, prewarm_default_ui_font, prewarm_default_ui_font_text,
};

const MIN_FITTED_BASE_SIZE: u16 = 1;
const MAX_NON_TITLE_BASE_SIZE: u16 = 32;
const TITLE_BASE_SIZE: u16 = 58;
const STANDARD_TEXT_SCALES: [f32; 3] = [0.9, 1.0, 1.15];
const TITLE_SAMPLES: [&str; 2] = ["PLANET", "TRADER"];
const TARGETED_PUNCTUATION: &str = "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~°";

/// Caches every used text size and targeted glyph before uploading the final atlas.
///
/// The 1..=32 base range covers current non-title styles, toolkit buttons and
/// notifications, plus every integer step used by text fitting. Extend it when
/// future UI styles exceed that range; keep title text targeted at its 58-point
/// base size so the full character set is not cached at display-heading sizes.
pub(crate) fn prepare_default_ui_font_atlas(loaded_text_scale: f32) -> Result<(), String> {
    let scales = prepared_text_scales(loaded_text_scale);
    let sizes = prepared_font_sizes(&scales);
    prewarm_default_ui_font(&sizes)?;

    let targeted_samples = targeted_font_samples(&scales);
    prewarm_default_ui_font_text(&targeted_samples)?;
    let font = default_ui_font()
        .ok_or_else(|| "the toolkit's default Rajdhani font is unavailable".to_owned())?;
    prepare_font_text(font, &targeted_samples);
    Ok(())
}

fn prepared_text_scales(loaded_text_scale: f32) -> Vec<f32> {
    let loaded_scale = if loaded_text_scale.is_finite() {
        loaded_text_scale.clamp(0.25, 4.0)
    } else {
        1.0
    };
    let mut scales = STANDARD_TEXT_SCALES.to_vec();
    if !scales.contains(&loaded_scale) {
        scales.push(loaded_scale);
    }
    scales
}

fn prepared_font_sizes(scales: &[f32]) -> Vec<u16> {
    let mut sizes = BTreeSet::new();
    for scale in scales {
        for base_size in MIN_FITTED_BASE_SIZE..=MAX_NON_TITLE_BASE_SIZE {
            sizes.insert(scaled_font_size(base_size, *scale));
        }
    }
    sizes.into_iter().collect()
}

fn targeted_font_samples(scales: &[f32]) -> Vec<(u16, &'static str)> {
    let mut samples = Vec::new();
    for scale in scales {
        for base_size in MIN_FITTED_BASE_SIZE..=MAX_NON_TITLE_BASE_SIZE {
            samples.push((scaled_font_size(base_size, *scale), TARGETED_PUNCTUATION));
        }
        for title in TITLE_SAMPLES {
            samples.push((scaled_font_size(TITLE_BASE_SIZE, *scale), title));
        }
    }
    samples
}

fn scaled_font_size(base_size: u16, scale: f32) -> u16 {
    (f32::from(base_size) * scale)
        .round()
        .clamp(1.0, f32::from(u16::MAX)) as u16
}
