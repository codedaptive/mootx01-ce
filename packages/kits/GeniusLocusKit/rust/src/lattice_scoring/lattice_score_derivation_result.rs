use crate::derivations::{DerivationArtifactRef, DerivationCoverage, DerivationIdentity, DerivationOutcome,
    DerivationResult, SourceByteRange, WorkKey};
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
use lattice_lib::lattice_scoring::LatticeScoreResult;
use std::collections::BTreeMap;

pub(super) fn lattice_score_derivation_result(work: WorkKey, device_id: &str, score: &LatticeScoreResult,
    outcome: DerivationOutcome, content_len: usize, now_millis: i64) -> Result<(DerivationResult, Vec<u8>), String> {
    let complete = outcome == DerivationOutcome::CompleteWithResults;
    let coverage = DerivationCoverage::new(vec![A::SHAPE_ID.into()],
        if complete { BTreeMap::from([(A::SHAPE_ID.into(), vec![SourceByteRange::new(0, content_len as i64)])]) }
        else { BTreeMap::new() }, Vec::new(), complete,
        if complete { None } else { Some(format!("{:?}", score.disposition)) });
    let bytes = if complete { DerivationIdentity::canonical_data_swift_numbers(score).map_err(|e| e.to_string())? }
        else { Vec::new() };
    let reference = DerivationArtifactRef::new(A::ARTIFACT_ID, A::ARTIFACT_KIND, 1,
        DerivationIdentity::raw_digest(&bytes), bytes.len() as i64, 1);
    let result = DerivationResult::new(work, device_id, &score.package_id, &score.provider_recipe_id,
        &score.policy_profile_id, outcome, coverage, if complete { vec![reference] } else { Vec::new() }, now_millis)
        .map_err(|e| e.to_string())?;
    Ok((result, bytes))
}
