// desired_claim_keys.rs: the claim rule every claim writer follows
// (`desired_claim_keys`, over the `CLAIMED_LANES` lanes in content_engine/engine_constants/claimed_lanes.rs):
// which lane-0 and lane-1 keys a corpus consumer holds for each slot.
// content_engine.rs re-exports `desired_claim_keys`, so crate paths name it there.
//
// Tests: rust/src/content_engine_claims_tests.rs.

use super::*;

/// The claims a corpus consumer holds for `slot_providers` (each slot's
/// (model_id, model_version), in slot order): lane 0 for every slot (attached
/// mode: the default slot only), and lane 1 for a slot whose lane-1 key is in
/// `existing` or, when it is not, whose model has no coverage row
/// (`has_coverage_row` answers false). A held slot is never probed; a probe
/// error is returned.
pub(crate) fn desired_claim_keys(
    slot_providers: &[(String, String)],
    attached: bool,
    existing: &BTreeSet<VectorRepresentationKey>,
    mut has_coverage_row: impl FnMut(&str) -> CorpusKitResult<bool>,
) -> CorpusKitResult<BTreeSet<VectorRepresentationKey>> {
    let mut desired = BTreeSet::new();
    for (slot_index, (model_id, model_version)) in slot_providers.iter().enumerate() {
        if slot_index == 0 || !attached {
            desired.insert(VectorRepresentationKey::new(
                model_id.clone(),
                model_version.clone(),
                0,
            ));
        }
        let lane1 = VectorRepresentationKey::new(model_id.clone(), model_version.clone(), 1);
        if existing.contains(&lane1) || !has_coverage_row(model_id)? {
            desired.insert(lane1);
        }
    }
    Ok(desired)
}
