use std::collections::HashMap;

use genius_locus_kit::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer::Drawer;
use locus_kit::filter::RecallFrame;

use crate::error::{RecipeRunError, SubstrateError};
use neuron_kit::complexity;

use super::ComplexityOutput;

/// Extract the `field` value from a recalled drawer. Supported fields:
/// "room", "wing", "addedBy", "embeddingModelID". Unknown field → "_unknown"
/// (B-8: total behaviour over edge inputs rather than panic).
///
/// Both "room" and "wing" resolve to `parent_node_id` — display names are
/// resolved from the node tree by the caller. For within-estate entropy
/// analysis, grouping by node ID is semantically correct.
fn field_value<'a>(drawer: &'a Drawer, field: &str) -> &'a str {
    match field {
        "room" | "wing" => &drawer.parent_node_id,
        "addedBy" => &drawer.added_by,
        "embeddingModelID" => &drawer.embedding_model_id,
        _ => "_unknown",
    }
}

/// Build a sorted frequency vector over `field` from `drawers`.
/// Returns (counts, sorted_keys) so the joint matrix can align axes.
pub(super) fn distribution(drawers: &[Drawer], field: &str) -> (Vec<f32>, Vec<String>) {
    let mut freq: HashMap<String, usize> = HashMap::new();
    for d in drawers {
        *freq.entry(field_value(d, field).to_owned()).or_insert(0) += 1;
    }
    let mut keys: Vec<String> = freq.keys().cloned().collect();
    keys.sort();
    let counts = keys.iter().map(|k| freq[k] as f32).collect();
    (counts, keys)
}

/// Build the joint co-occurrence matrix aligned to `keys_a` × `keys_b`.
fn joint_matrix(
    drawers: &[Drawer],
    keys_a: &[String],
    keys_b: &[String],
    field_a: &str,
    field_b: &str,
) -> Vec<Vec<f32>> {
    let idx_a: HashMap<&str, usize> = keys_a.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
    let idx_b: HashMap<&str, usize> = keys_b.iter().enumerate().map(|(i, k)| (k.as_str(), i)).collect();
    let mut matrix = vec![vec![0.0f32; keys_b.len()]; keys_a.len()];
    for d in drawers {
        if let (Some(&ia), Some(&ib)) =
            (idx_a.get(field_value(d, field_a)), idx_b.get(field_value(d, field_b)))
        {
            matrix[ia][ib] += 1.0;
        }
    }
    matrix
}

/// Recall via `frame`, derive the frequency distribution of `field_a` (and
/// optionally `field_b`) values, and compute Shannon entropy / mutual
/// information.
///
/// Empty recall yields zero entropy (B-8). A recall failure propagates as
/// `RecipeRunError::Substrate`.
pub fn run_complexity(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    field_a: &str,
    field_b: Option<&str>,
    now: i64,
) -> Result<ComplexityOutput, RecipeRunError> {
    let drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    let total_count = drawers.len();

    let (counts_a, keys_a) = distribution(&drawers, field_a);

    let result = if let Some(fb) = field_b {
        let (counts_b, keys_b) = distribution(&drawers, fb);
        let joint = joint_matrix(&drawers, &keys_a, &keys_b, field_a, fb);
        complexity(&counts_a, Some(&counts_b), Some(&joint))
    } else {
        complexity(&counts_a, None, None)
    };

    Ok(ComplexityOutput { result, total_count })
}
