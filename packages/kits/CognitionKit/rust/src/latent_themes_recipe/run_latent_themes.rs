use std::collections::{BTreeMap, BTreeSet};

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::filter::RecallFrame;
use neuron_kit::{latent_themes, LatentThemes};

use crate::error::{RecipeRunError, SubstrateError};

/// Fixed deterministic NMF seed so a given recalled set yields identical
/// themes across runs (the reasoning is reproducible, per the determinism rule).
const LATENT_THEMES_SEED: u64 = 0x_4C41_5445_4E54_3031; // "LATENT01"

/// The canonical label token for a content kind: the camelCase case name.
/// Debug formatting would differ, for example on `structuredJSON`.
fn kind_label(k: ContentKind) -> &'static str {
    match k {
        ContentKind::Prose => "prose",
        ContentKind::Code => "code",
        ContentKind::Transcript => "transcript",
        ContentKind::List => "list",
        ContentKind::StructuredJson => "structuredJSON",
        ContentKind::ImageCaption => "imageCaption",
        ContentKind::FingerprintOnly => "fingerprintOnly",
        ContentKind::Dataset => "dataset",
    }
}

/// The canonical label token for a capture channel (camelCase case name).
fn channel_label(c: CaptureChannel) -> &'static str {
    match c {
        CaptureChannel::Typed => "typed",
        CaptureChannel::Voiced => "voiced",
        CaptureChannel::Ocr => "ocr",
        CaptureChannel::ImportedFile => "importedFile",
        CaptureChannel::Sensor => "sensor",
        CaptureChannel::Actuator => "actuator",
    }
}

/// The canonical label token for a sensitivity (camelCase case name).
fn sensitivity_label(s: AdjectiveSensitivity) -> &'static str {
    match s {
        AdjectiveSensitivity::Normal => "normal",
        AdjectiveSensitivity::Elevated => "elevated",
        AdjectiveSensitivity::Restricted => "restricted",
        AdjectiveSensitivity::Secret => "secret",
    }
}

/// The metadata field-value labels of a drawer: the tokens whose co-occurrence
/// the lens factors. Uses the canonical case-name vocabulary, so labels are
/// stable.
fn field_value_labels(d: &Drawer) -> Vec<String> {
    let mut fv = vec![
        format!("room:{}", d.parent_node_id),
        format!("kind:{}", kind_label(d.content_kind())),
        format!("channel:{}", channel_label(d.capture_channel())),
        format!(
            "sensitivity:{}",
            sensitivity_label(d.adjective_sensitivity())
        ),
    ];
    fv.sort();
    fv.dedup();
    fv
}

/// Recall via `frame`, then factor the recalled set's metadata field-value
/// co-occurrence into `k` soft latent themes. Read-only; a recall failure
/// propagates as `RecipeRunError::Substrate`.
pub fn run_latent_themes(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    k: usize,
    now: i64,
) -> Result<LatentThemes, RecipeRunError> {
    let drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    let mut labels: BTreeSet<String> = BTreeSet::new();
    // Canonical (a < b) pair -> co-occurrence weight.
    let mut cooc: BTreeMap<(String, String), f64> = BTreeMap::new();
    for d in &drawers {
        let fv = field_value_labels(d);
        for l in &fv {
            labels.insert(l.clone());
        }
        for i in 0..fv.len() {
            for j in (i + 1)..fv.len() {
                *cooc.entry((fv[i].clone(), fv[j].clone())).or_insert(0.0) += 1.0;
            }
        }
    }

    let label_vec: Vec<String> = labels.into_iter().collect();
    let cooccurrence: Vec<(String, String, f64)> =
        cooc.into_iter().map(|((a, b), w)| (a, b, w)).collect();

    Ok(latent_themes(
        &label_vec,
        &cooccurrence,
        k,
        LATENT_THEMES_SEED,
    ))
}
