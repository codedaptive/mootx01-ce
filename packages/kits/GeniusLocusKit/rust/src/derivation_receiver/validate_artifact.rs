//! `validate_artifact`: the receiver's artifact contract check per task.

use crate::derivations::received_json;
use crate::derivations::{DerivationIdentity, DerivationOutcome, DerivationResult, DerivationSourceSnapshot};
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter;
use fact_extraction_kit::{CanonicalFactInput, CanonicalFactNormalizer, FactCandidate, FactShapeCatalog};
use lattice_lib::lattice_scoring::LatticeScoreResult;
use std::collections::{BTreeMap, BTreeSet};
use super::fields::{fact_string, fact_bitmap, swift_assertion_raw, missing_required_fact_key, fact_evidence};
use super::received_canonical_facts::ReceivedCanonicalFacts;
use super::LatticeReceiverProfile;

pub(super) fn validate_artifact(result: &DerivationResult, artifacts: &BTreeMap<String,Vec<u8>>,
    source: &DerivationSourceSnapshot, lattice: Option<&LatticeReceiverProfile>) -> bool {
    if result.work_key.task_id == "fact-extraction" {
        if result.outcome == DerivationOutcome::CompleteEmpty { return artifacts.is_empty(); }
        if !matches!(result.outcome,DerivationOutcome::CompleteWithResults | DerivationOutcome::Partial) || artifacts.len() != 1
            || result.artifact_refs.len() != 1 { return false; }
        if let Some(bytes) = artifacts.get("facts-v1") {
            if result.outcome == DerivationOutcome::Partial || result.artifact_refs[0].kind != "kg-facts.v1" { return false; }
            return received_json::from_slice::<Vec<serde_json::Value>>(bytes).ok()
                .is_some_and(|facts| facts.iter().all(|fact|missing_required_fact_key(fact).is_none()
                    && fact_evidence(fact,source,result)));
        }
        let Some(bytes) = artifacts.get("canonical-facts-v1") else { return false; };
        if result.artifact_refs[0].kind != "kg-canonical-facts.v1" { return false; }
        let Ok(payload) = received_json::from_slice::<ReceivedCanonicalFacts>(bytes) else { return false; };
        if result.outcome == DerivationOutcome::Partial && payload.facts.is_empty() {return false;}
        let ids: BTreeSet<_> = payload.facts.iter().filter_map(|fact|fact_string(fact,"id")).collect();
        if ids.len() != payload.facts.len() || ids != payload.canonical_values.keys().map(String::as_str).collect() { return false; }
        payload.facts.iter().all(|fact| {
            if missing_required_fact_key(fact).is_some() { return false; }
            let Some(value) = fact_string(fact,"id").and_then(|id|payload.canonical_values.get(id)) else { return false; };
            let (Some(subject),Some(predicate),Some(object),Some(quote)) =
                (fact_string(fact,"subject"),fact_string(fact,"predicate"),
                 fact_string(fact,"object"),fact_string(fact,"evidenceQuote")) else { return false; };
            if !fact_evidence(fact,source,result) || value.catalog_id != FactShapeCatalog::CATALOG_ID
                || value.catalog_digest != FactShapeCatalog::DIGEST || value.predicate_id != predicate
                || !FactShapeCatalog::contains(&value.shape_id,predicate) { return false; }
            // An absent bitmap is 0, reserved raws are asserted, and
            // contradicted is checked as inferred.
            let assertion = match fact_bitmap(fact,"operationalBitmap").map(swift_assertion_raw) {
                Some(0) => fact_extraction_kit::FactAssertionKind::Asserted,
                Some(1) | Some(3) => fact_extraction_kit::FactAssertionKind::Inferred,
                Some(2) => fact_extraction_kit::FactAssertionKind::Hypothesized,
                _ => return false,
            };
            if value.assertion_kind != assertion { return false; }
            if value.source_attribution_proof.as_ref().is_some_and(|proof| !proof.validates_source(&source.text,subject,quote)
                || (!fact_extraction_kit::FactGroundingValidator::object_is_grounded(subject,quote) && proof.speaker != subject)
                || !fact_extraction_kit::FactGroundingValidator::object_is_grounded(object,quote)
                || value.attribution.as_ref().is_some_and(|a|a != &proof.speaker)) {return false;}
            let candidate = FactCandidate { source_attribution_proof: value.source_attribution_proof.clone(),subject:subject.into(),predicate:predicate.into(),object:object.into(),
                evidence_quote:quote.into(),confidence:1.0,assertion_kind:value.assertion_kind,search_aliases:Vec::new()};
            CanonicalFactNormalizer::normalize(CanonicalFactInput {candidate:&candidate,polarity:value.polarity,
                modality:value.modality,attribution:value.attribution.clone()}).ok().as_ref() == Some(value)
        })
    } else if result.work_key.task_id == LatticeSuggestionAdapter::TASK_ID {
        let Some(profile) = lattice else { return false; };
        let Some(bytes) = artifacts.get(LatticeSuggestionAdapter::ARTIFACT_ID) else { return false; };
        let Ok(score) = received_json::from_slice::<LatticeScoreResult>(bytes) else { return false; };
        result.artifact_refs.len() == 1 && result.artifact_refs[0].kind == LatticeSuggestionAdapter::ARTIFACT_KIND
            && score.source_revision == source.revision.digest().unwrap_or_default()
            && score.package_id == result.package_id && score.provider_recipe_id == result.provider_recipe_id
            && score.policy_profile_id == result.quality_profile_id
            && LatticeSuggestionAdapter::valid_score(&score,&profile.catalog,&profile.policy)
            && score.scores.iter().map(|s|&s.code).collect::<BTreeSet<_>>().len() == score.scores.len()
            && score.scores.iter().all(|s|s.score_kind == lattice_lib::lattice_scoring::LatticeScoreKind::Sigmoid)
            // The artifact must match its canonical fdc-score.v2 number form byte for byte.
            && DerivationIdentity::canonical_data_swift_numbers(&score).ok().as_ref() == Some(bytes)
    } else {
        // Every other task carries no artifact this receiver reads. `prepare`
        // calls this validator only when the result has artifacts, so an
        // artifact-free qualification receipt never reaches it.
        false
    }
}
