// lattice_scoring/derivation_checks.rs — the filing derivation checks the scoring pass, review
// and apply share: the acceptance policy, artifact validity, accepted standing
// and the text-equality predicate.

use crate::derivations::{DerivationAcceptancePolicy, DerivationDisposition, DerivationIdentity,
    DerivationOutcome, DerivationResult, DerivationSourceSnapshot, DerivationStore};
use crate::lattice_suggestion_adapter::{LatticeScorePolicy, LatticeSuggestionAdapter as A};
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScoreResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;

pub(super) fn policy_for_derivation(policy: &LatticeScorePolicy) -> DerivationAcceptancePolicy {
    DerivationAcceptancePolicy::new(A::TASK_ID, A::SEMANTIC_RECIPE_ID,
        &policy.catalog_id, &policy.policy_revision, policy.quality_ranks.clone())
}
pub(super) fn artifact_valid(result: &DerivationResult, artifacts: &BTreeMap<String, Vec<u8>>,
                  source: &DerivationSourceSnapshot, catalog: &LatticeLabelCatalog,
                  policy: &LatticeScorePolicy) -> bool {
    if result.artifact_refs.len() != 1 || result.artifact_refs[0].artifact_id != A::ARTIFACT_ID
        || result.artifact_refs[0].kind != A::ARTIFACT_KIND { return false; }
    let Some(bytes) = artifacts.get(A::ARTIFACT_ID) else { return false; };
    let Ok(score) = crate::derivations::received_json::from_slice::<LatticeScoreResult>(bytes) else { return false; };
    score.source_revision == source.revision.digest().unwrap_or_default()
        && score.package_id == result.package_id
        && score.provider_recipe_id == result.provider_recipe_id
        && score.policy_profile_id == result.quality_profile_id
        && A::valid_score(&score, catalog, policy)
        && DerivationIdentity::canonical_data_swift_numbers(&score).ok().as_ref() == Some(bytes)
}
/// Whether `work`'s accepted result settles its source. A complete result
/// whose `prepare` with the score validator is `Invalid` never does: an
/// artifact that fails `artifact_valid` (malformed, or not in the current key
/// layout) can never be read. Its source is owed and scored again, and the new
/// result replaces it (`DerivationStore::commit_replacing_invalid`; ruling Q1 A).
/// Parts still arriving (`Waiting`) or a profile no longer qualified (`Refused`)
/// is not invalid: that source stays settled. Each accepted source costs one
/// `prepare` (part reads, digest, decode) per scan.
pub(super) fn accepted_standing(derivations: &DerivationStore, work: &crate::derivations::WorkKey,
                     source: &locus_kit::drawer::Drawer, catalog: &LatticeLabelCatalog,
                     policy: &LatticeScorePolicy) -> Result<AcceptedStanding, String> {
    let Some(accepted) = derivations.accepted(work).map_err(|e|e.to_string())? else { return Ok(AcceptedStanding::Absent); };
    if accepted.outcome != DerivationOutcome::CompleteWithResults { return Ok(AcceptedStanding::Readable); }
    let snapshot = DerivationSourceSnapshot::new(work.source_revision.clone(), &source.content, true, true);
    let prepared = derivations.prepare(&accepted.result_id, Some(&snapshot), &policy_for_derivation(policy),
        Some(&|result, artifacts, source| Ok(artifact_valid(result, artifacts, source, catalog, policy))))
        .map_err(|e|e.to_string())?;
    Ok(if prepared.disposition == DerivationDisposition::Invalid { AcceptedStanding::Invalid(accepted.result_id) }
        else { AcceptedStanding::Readable })
}
/// What a work key's acceptance pointer holds, for the scoring pass.
pub(super) enum AcceptedStanding {
    /// No accepted result: the source is owed.
    Absent,
    /// A result that settles the source.
    Readable,
    /// An accepted result that can never be read (its id): owed, and replaced.
    Invalid(String),
}
pub(super) fn equals(table: &str, column: &str, value: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, column), TypedValue::Text(value.into()))
}
