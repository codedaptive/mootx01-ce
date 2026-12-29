//! `FactDerivationAdapter` typed publication: `publish_typed_with_profile` and one attempt.

use fact_extraction_kit::FactExtractorModelSpec;
use locus_kit::{drawer::Drawer, estate::Estate, kg_fact::KGFact};
use locus_kit::fact_derivation_binding::{FactDerivationPublicationContext, FactDerivationPublicationDecision, FactDerivationSourceGuard};
use std::collections::BTreeMap;

use crate::derivations::{DerivationAcceptancePolicy, DerivationArtifactRef, DerivationDisposition, DerivationIdentity,
    DerivationOutcome, DerivationResult, DerivationResultPart, DerivationSourceSnapshot, DerivationStore, SourceRevision};
use super::fact_artifact_bytes::fact_artifact_bytes;
use super::guard_trace::{GuardTrace, GuardVerdict};
use super::{FactDerivationAdapter, TypedFactProgress};

impl FactDerivationAdapter {
    /// Publishes typed facts for one source; same guarded-row staging,
    /// refusal and discard reporting as `publish_with_profile`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn publish_typed_with_profile(estate_id: &str, source: &Drawer, recipe_id: &str,
        spec: &FactExtractorModelSpec, library: Option<&fact_extraction_kit::FactTemplateLibrary>, facts: &[KGFact], progress: &TypedFactProgress,
        store: &Estate, derivations: &DerivationStore, now: i64, qualified_profile: Option<&crate::preferred_worker::QualifiedWorkerProfile>,
        on_discard_failure: Option<&dyn Fn(&str)>) -> Result<Option<usize>, String> {
        Self::publishing_against_guarded_row(store, derivations, source, on_discard_failure, |current, verdict|
            Self::publish_typed_attempt(estate_id,current,recipe_id,spec,library,facts,progress,store,derivations,now,qualified_profile,verdict))
    }
    #[allow(clippy::too_many_arguments)]
    fn publish_typed_attempt(estate_id: &str, source: &Drawer, recipe_id: &str,
        spec: &FactExtractorModelSpec, library: Option<&fact_extraction_kit::FactTemplateLibrary>, facts: &[KGFact], progress: &TypedFactProgress,
        store: &Estate, derivations: &DerivationStore, now: i64, qualified_profile: Option<&crate::preferred_worker::QualifiedWorkerProfile>,
        verdict: &GuardTrace) -> Result<Option<usize>, String> {
        use fact_extraction_kit::FactShapeCatalog;
        // Stage the facts as they are stored (see `publish_attempt`). The stored
        // ids are inherited before the canonical values are keyed by id below.
        let normalized: Vec<_> = facts.iter().map(|fact|
            fact.normalized_for_source(source.adjective_bitmap, source.provenance)).collect();
        let work = Self::typed_work_key(estate_id, source);
        let normalized = store.inherit_stored_fact_identities(&source.id, &work.digest().map_err(|e| e.to_string())?,
            &normalized).map_err(|e| e.to_string())?;
        let facts = normalized.as_slice();
        if let Some(profile)=qualified_profile {
            if profile.task_id!=work.task_id || profile.contract_version<=0 || profile.rank<0
                || profile.package_id!=format!("{}@{}",spec.model_id,spec.model_version)
                || profile.provider_recipe_id!=recipe_id || profile.quality_profile_id.is_empty() {
                return Err("qualified publication identity mismatch".into());
            }
        }
        let publication_profile=qualified_profile.map(|p|p.quality_profile_id.clone()).unwrap_or_else(||Self::quality_profile_id(spec));
        let publication_rank=qualified_profile.map(|p|p.rank).unwrap_or(Self::LOCAL_PUBLICATION_RANK);

        let mut covered = progress.coverage();
        let completed_outcome = if facts.is_empty() { DerivationOutcome::CompleteEmpty } else { DerivationOutcome::CompleteWithResults };
        let complete = covered.validates(source.content.len(), completed_outcome);
        covered.complete = complete;
        let outcome = if complete {completed_outcome} else {DerivationOutcome::Partial};
        if !covered.validates(source.content.len(), outcome) || (!complete && facts.is_empty()) || facts.len() != progress.candidates.len()
            || facts.iter().map(|fact| &fact.id).collect::<std::collections::BTreeSet<_>>().len() != facts.len()
            || (facts.is_empty() && progress.rejection_reason_counts.as_ref().is_some_and(|counts|!counts.is_empty())) {
            return Err("typed source coverage is incomplete".into());
        }
        for item in &progress.candidates {
            let c=&item.candidate;
            if c.source_attribution_proof.as_ref().is_some_and(|proof| !proof.validates_source(&source.content,&c.subject,&c.evidence_quote)
                || (!fact_extraction_kit::FactGroundingValidator::object_is_grounded(&c.subject,&c.evidence_quote) && proof.speaker != c.subject)
                || !fact_extraction_kit::FactGroundingValidator::object_is_grounded(&c.object,&c.evidence_quote)
                || item.canonical_value.attribution.as_ref().is_some_and(|a|a != &proof.speaker)) {
                return Err("checkpoint source attribution proof is invalid".into());
            }let value=&item.canonical_value;
            let raw=fact_extraction_kit::FactCandidate { source_attribution_proof: c.source_attribution_proof.clone(), subject:c.subject.clone(),predicate:c.predicate.clone(),object:c.object.clone(),
                evidence_quote:c.evidence_quote.clone(),confidence:c.confidence,assertion_kind:c.assertion_kind,search_aliases:c.search_aliases.clone() };
            if !Self::validates_canonical(&raw,value,&source.content,library) { return Err("checkpoint canonical normalization is invalid".into()); }
        }
        let values: BTreeMap<String, fact_extraction_kit::CanonicalFactValue> = facts.iter().zip(&progress.candidates)
            .map(|(fact, item)| (fact.id.clone(), item.canonical_value.clone())).collect();
        let fact_values: serde_json::Value = serde_json::from_slice(&fact_artifact_bytes(facts).map_err(|e|e.to_string())?)
            .map_err(|e|e.to_string())?;
        let bytes = DerivationIdentity::canonical_data(&serde_json::json!({"facts":fact_values,"canonicalValues":&values,"rejectionReasonCounts":&progress.rejection_reason_counts}))
            .map_err(|e|e.to_string())?;
        let reference = DerivationArtifactRef::new("canonical-facts-v1", "kg-canonical-facts.v1", 1,
            DerivationIdentity::raw_digest(&bytes), bytes.len() as i64, 1);
        let result = DerivationResult::new(work.clone(), "local", format!("{}@{}",spec.model_id,spec.model_version),
            recipe_id, publication_profile.clone(), outcome, covered,
            if facts.is_empty() { vec![] } else { vec![reference.clone()] }, now).map_err(|e|e.to_string())?;
        derivations.stage(&result).map_err(|e|e.to_string())?;
        verdict.record_staged(&result.result_id);
        if !facts.is_empty() { derivations.stage_part(&DerivationResultPart::new(&result.result_id,
            &reference.artifact_id, 0, bytes.clone())).map_err(|e|e.to_string())?; }
        let snapshot = DerivationSourceSnapshot::new(work.source_revision.clone(), &source.content,
            source.is_fact_extraction_source(), true);
        let policy = DerivationAcceptancePolicy::new(Self::TASK_ID, Self::TYPED_SEMANTIC_RECIPE_ID,
            FactShapeCatalog::CATALOG_ID, Self::typed_target_policy_revision(), BTreeMap::from([(publication_profile.clone(),publication_rank)]))
            // The drain publishes under the estate's active recipe (see `publish_attempt`).
            .with_active_provider_recipe(Some(recipe_id.to_owned()));
        let validator = |candidate: &DerivationResult, artifacts: &BTreeMap<String, Vec<u8>>, snapshot: &DerivationSourceSnapshot| {
            Ok(candidate.artifact_refs.len() == 1 && candidate.artifact_refs[0].kind == "kg-canonical-facts.v1"
                && artifacts.get("canonical-facts-v1") == Some(&bytes)
                && facts.iter().all(|fact| {
                    let Some(value) = values.get(&fact.id) else { return false; };
                    let start = usize::try_from(fact.evidence_start_utf8_byte).ok();
                    let end = usize::try_from(fact.evidence_end_utf8_byte).ok();
                    value.catalog_id == FactShapeCatalog::CATALOG_ID && value.catalog_digest == FactShapeCatalog::DIGEST
                        && value.predicate_id == fact.predicate && FactShapeCatalog::contains(&value.shape_id,&value.predicate_id)
                        && fact.source_drawer_id == snapshot.revision.source_id && fact.source_digest == snapshot.revision.content_digest
                        && matches!((start,end), (Some(start),Some(end)) if start < end && end <= snapshot.text.len()
                            && &snapshot.text.as_bytes()[start..end] == fact.evidence_quote.as_bytes())
                }))
        };
        let preparation = derivations.prepare(&result.result_id, Some(&snapshot), &policy, Some(&validator)).map_err(|e|e.to_string())?;
        if preparation.disposition != DerivationDisposition::Ready { return Err(format!("typed result not ready: {:?}",preparation.reason)); }
        let prepared = preparation.prepared.ok_or("missing prepared typed result")?;
        let mut context = FactDerivationPublicationContext::new(&result.result_id,
            work.digest().map_err(|e|e.to_string())?, work.source_revision.digest().map_err(|e|e.to_string())?,source.content_kind().raw_value());
        context.source_complete = complete;
        // LocusKit writes each fact's canonical value with the fact (a new row,
        // or a refreshed one) and leaves a withdrawn row's value alone.
        for fact in facts {
            let value = values.get(&fact.id).ok_or("canonical value missing")?;
            context.canonical_values.insert(fact.id.clone(), Self::stored_canonical_value(value, fact.assertion_kind())?);
        }
        let mut accept = |rows: &dyn persistence_kit::RowStore, guarded: &FactDerivationSourceGuard| {
            use locus_kit::error::LocusKitError;
            let error = |reason: String| LocusKitError::InvalidContent(reason);
            let decided = Self::guard_verdict(guarded, source);
            if decided != GuardVerdict::Passed {
                verdict.set(decided);
                return Ok(FactDerivationPublicationDecision::Refuse);
            }
            let state = locus_kit::adjectives::State::from_raw(guarded.adjective_bitmap & 63);
            let current = DerivationSourceSnapshot::new(SourceRevision::new(estate_id,&guarded.source_id,
                DerivationIdentity::content_digest(&guarded.content),format!("content-kind:{}",guarded.content_kind)),
                &guarded.content,state.is_cluster_a() || state == locus_kit::adjectives::State::Superseded,true);
            // This device's own publication: a receipt it cites that is not
            // accepted here is refused like any other failed check.
            if crate::derivation_receiver::validate_qualification_exclusions(&result,rows,source.content.len(),None)
                .map_err(|e|error(e.into()))? != crate::derivation_receiver::QualificationProof::Valid {
                return Ok(FactDerivationPublicationDecision::Refuse);
            }
            match DerivationStore::commit(&prepared,&current,rows).map_err(|e|error(e.to_string()))? {
                DerivationDisposition::Accepted => Ok(FactDerivationPublicationDecision::Publish),
                DerivationDisposition::Retained => Ok(FactDerivationPublicationDecision::RetainExisting),
                _ => Ok(FactDerivationPublicationDecision::Refuse),
            }
        };
        store.publish_extracted_facts_with_derivation(&source.id,&source.content,recipe_id,facts,now,&context,&mut accept)
            .map_err(|e|e.to_string())
    }
}
