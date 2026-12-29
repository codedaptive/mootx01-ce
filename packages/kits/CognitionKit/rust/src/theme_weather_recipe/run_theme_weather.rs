use std::collections::BTreeMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use neuron_kit::{recency_weight, theme_weather, CategoryMomentum};

use crate::error::{RecipeRunError, SubstrateError};

/// Per-room momentum (heating positive, cooling negative), hottest first.
/// `half_life_seconds` sets how fast attention decays with age. Read-only;
/// recall failure → `RecipeRunError::Substrate`.
pub fn run_theme_weather(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    half_life_seconds: f64,
    now: i64,
) -> Result<Vec<CategoryMomentum>, RecipeRunError> {
    let drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    let mut raw: BTreeMap<String, f64> = BTreeMap::new();
    let mut weighted: BTreeMap<String, f64> = BTreeMap::new();
    for d in &drawers {
        // now and filed_at are epoch ms. half_life_seconds is in seconds, so elapsed
        // is converted to seconds at the decay boundary.
        let elapsed = (now - d.filed_at).max(0) as f64 / 1000.0;
        *raw.entry(d.parent_node_id.clone()).or_insert(0.0) += 1.0;
        *weighted.entry(d.parent_node_id.clone()).or_insert(0.0) +=
            recency_weight(elapsed, half_life_seconds);
    }

    let cats: Vec<(String, f64, f64)> = raw
        .keys()
        .map(|k| (k.clone(), raw[k], weighted.get(k).copied().unwrap_or(0.0)))
        .collect();
    Ok(theme_weather(&cats))
}
