use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_fingerprint::{uuid_text, EstateFingerprintFamilies};
use locus_kit::filter::RecallFrame;
use neuron_kit::partial_recall;
use substrate_types::RowId;

use crate::error::{AnchorNotInRecalledSetError, RecipeRunError, SubstrateError};

use super::{CueMatch, CueMode};

/// Recall via `frame`, then rank the recalled memories (excluding the anchor)
/// by partial-cue similarity to `anchor_id` under `mode`, top `k`. Errors with
/// `RecipeRunError::Substrate` if recall fails or `anchor_id` is not in the
/// recalled set. Read-only.
pub fn run_partial_cue_recall(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    anchor_id: &str,
    mode: CueMode,
    k: usize,
    now: i64,
) -> Result<Vec<CueMatch>, RecipeRunError> {
    let drawers = coord
        .recall(handle, frame, now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    // Fingerprint families seeded by the estate uuid so the four blocks are
    // computed consistently for every drawer in this call.
    let estate = coord
        .estate_for(handle)
        .map_err(|e| SubstrateError::new("estate", format!("{e:?}")))?;
    let families = EstateFingerprintFamilies::new(uuid_text(&estate.estate_uuid()));

    // The anchor is pulled out; other drawers get RowId(index) in recall order.
    let mut anchor_fp = None;
    let mut rows = Vec::new();
    let mut id_by_index: Vec<String> = Vec::new();
    for d in &drawers {
        let fp = families.fingerprint(d);
        if d.id == anchor_id {
            anchor_fp = Some(fp);
            continue; // never rank the anchor against itself
        }
        rows.push((RowId(id_by_index.len() as u128), fp));
        id_by_index.push(d.id.clone());
    }
    // An anchor missing from the recalled set returns a SubstrateError whose
    // detail names AnchorNotInRecalledSetError, so the return type stays
    // RecipeRunError.
    let anchor_fp = anchor_fp.ok_or_else(|| {
        let typed = AnchorNotInRecalledSetError::new(anchor_id);
        SubstrateError::new("anchor", format!("{typed}"))
    })?;

    let (match_blocks, differ_blocks) = mode.blocks();
    let ranked = partial_recall(anchor_fp, &rows, &match_blocks, &differ_blocks, k);

    Ok(ranked
        .into_iter()
        .map(|(rid, score)| CueMatch {
            id: id_by_index[rid.0 as usize].clone(),
            score,
        })
        .collect())
}
