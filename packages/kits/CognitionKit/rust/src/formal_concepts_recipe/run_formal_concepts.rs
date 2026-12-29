use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use substrate_ml::formal_concept_analysis::BoundedConceptMiner;

use crate::error::RecipeRunError;

use super::{run_formal_concepts_receipt, FormalConceptResult, FormalConceptsOutput};

/// Run the FormalConcepts recipe: recall drawers via `frame`, build a
/// `FormalContext`, and mine bounded formal concepts.
pub fn run_formal_concepts(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    miner: BoundedConceptMiner,
    now: i64,
) -> Result<FormalConceptsOutput, RecipeRunError> {
    let receipt = run_formal_concepts_receipt(coord, handle, frame, miner, now)?;
    let concepts = receipt
        .raw_concepts
        .into_iter()
        .map(|concept| {
            let intent = concept
                .intent
                .iter()
                .map(|attr| format!("{}.{}={}", attr.namespace, attr.key, attr.value))
                .collect();
            let extent_drawer_ids = concept
                .extent
                .iter()
                .filter_map(|&row_id| receipt.drawer_ids.get(row_id as usize).cloned())
                .collect();
            FormalConceptResult {
                intent,
                extent_drawer_ids,
                support: concept.support,
            }
        })
        .collect();
    Ok(FormalConceptsOutput {
        concepts,
        drawer_count: receipt.drawer_ids.len(),
    })
}
