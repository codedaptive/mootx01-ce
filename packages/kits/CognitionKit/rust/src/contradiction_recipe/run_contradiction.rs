use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use neuron_kit::{anomalies, shingle_similarity};

use crate::error::{RecipeRunError, SubstrateError};

use super::ContradictionOutput;

/// Flag drawers that don't fit the recalled set: cohesion[i] = mean content
/// shingle-similarity of drawer i to the others; a drawer whose cohesion is a
/// negative-z outlier (below the set, beyond `threshold`) is in tension.
/// Needs at least 3 drawers to define "fit". Read-only; recall failure →
/// `RecipeRunError::Substrate`.
pub fn run_contradiction(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    mut frame: RecallFrame,
    threshold: f32,
    now: i64,
) -> Result<ContradictionOutput, RecipeRunError> {
    // Force .full hydration. Shingle similarity reads each drawer's `content`,
    // and .structured / .bitmapOnly recall returns content == "" (LOCUSKIT_SPEC
    // § 5 B-12 for .structured, B-6 for .bitmapOnly). Without the override every
    // similarity is zero and no contradiction is flagged. Only hydration_level is
    // replaced; the caller cannot opt out.
    frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    let drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
    let n = drawers.len();
    if n < 3 {
        return Ok(ContradictionOutput {
            outliers: Vec::new(),
            considered: n,
        });
    }

    let mut cohesion = vec![0.0_f32; n];
    for i in 0..n {
        let mut sum = 0.0_f32;
        for j in 0..n {
            if i != j {
                sum += shingle_similarity(&drawers[i].content, &drawers[j].content);
            }
        }
        cohesion[i] = sum / (n - 1) as f32;
    }

    // Only low-cohesion outliers (negative z) count as contradictions.
    let outliers: Vec<String> = anomalies(&cohesion, threshold)
        .into_iter()
        .filter(|a| a.z_score < 0.0)
        .map(|a| drawers[a.index].id.clone())
        .collect();

    Ok(ContradictionOutput {
        outliers,
        considered: n,
    })
}
