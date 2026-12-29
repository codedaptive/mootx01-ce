//! `FactDerivationAdapter` untyped publication: `publish`, `publish_with_profile` and one attempt.

use fact_extraction_kit::FactExtractorModelSpec;
use locus_kit::drawer::Drawer;
use locus_kit::estate::Estate;
use locus_kit::fact_derivation_binding::{FactDerivationPublicationContext, FactDerivationPublicationDecision, FactDerivationSourceGuard};
use locus_kit::kg_fact::KGFact;
use std::collections::BTreeMap;

use crate::derivations::{DerivationAcceptancePolicy, DerivationArtifactRef, DerivationCoverage, DerivationDisposition,
    DerivationIdentity, DerivationOutcome, DerivationResult, DerivationResultPart, DerivationSourceSnapshot,
    DerivationStore, SourceByteRange, SourceRevision};
use super::fact_artifact_bytes::fact_artifact_bytes;
use super::guard_trace::{GuardTrace, GuardVerdict};
use super::FactDerivationAdapter;

impl FactDerivationAdapter {
    pub fn publish(estate_id: &str, source: &Drawer, recipe_id: &str,
        spec: &FactExtractorModelSpec, facts: &[KGFact], store: &Estate,
        derivations: &DerivationStore, now: i64) -> Result<Option<usize>, String> { Self::publish_with_profile(estate_id,source,recipe_id,spec,facts,store,derivations,now,None,None) }
    /// Publishes untyped facts for one source, staged from the source row the
    /// publication transaction guards (`publishing_against_guarded_row`).
    /// Returns `Err(SOURCE_CHANGED_DURING_EXTRACTION)` when the source's access
    /// or provenance changed since inference. A staged result whose discard
    /// fails is reported to `on_discard_failure`.
    #[allow(clippy::too_many_arguments)]
    pub fn publish_with_profile(estate_id: &str, source: &Drawer, recipe_id: &str,
        spec: &FactExtractorModelSpec, facts: &[KGFact], store: &Estate,
        derivations: &DerivationStore, now: i64, qualified_profile: Option<&crate::preferred_worker::QualifiedWorkerProfile>,
        on_discard_failure: Option<&dyn Fn(&str)>) -> Result<Option<usize>, String> {
        Self::publishing_against_guarded_row(store, derivations, source, on_discard_failure, |current, verdict|
            Self::publish_attempt(estate_id,current,recipe_id,spec,facts,store,derivations,now,qualified_profile,verdict))
    }
    #[allow(clippy::too_many_arguments)]
    fn publish_attempt(estate_id: &str, source: &Drawer, recipe_id: &str,
        spec: &FactExtractorModelSpec, facts: &[KGFact], store: &Estate,
        derivations: &DerivationStore, now: i64, qualified_profile: Option<&crate::preferred_worker::QualifiedWorkerProfile>,
        verdict: &GuardTrace) -> Result<Option<usize>, String> {
        // Stage the facts with this source read's access policy, provenance and
        // state, as the store writes a new row, so the artifact records that
        // policy and a new row matches it bit for bit. A fact matching a stored
        // claim takes the stored id here, before the artifact is digested, so
        // the artifact names the row it refreshes and a replay of the same
        // recipe stays a replay (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity
        // refresh). A refreshed row agrees with the artifact on the claim and
        // the refreshed columns; its review state, access bits, provenance and
        // bit 13 stay the row's own.
        let normalized: Vec<_> = facts.iter().map(|fact|
            fact.normalized_for_source(source.adjective_bitmap, source.provenance)).collect();
        let work = Self::work_key(estate_id,source);
        let normalized = store.inherit_stored_fact_identities(&source.id, &work.digest().map_err(|error| error.to_string())?,
            &normalized).map_err(|error| error.to_string())?;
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

        let payload = fact_artifact_bytes(facts).map_err(|error|error.to_string())?;
        let reference = DerivationArtifactRef::new("facts-v1","kg-facts.v1",1,
            DerivationIdentity::raw_digest(&payload),payload.len() as i64,1);
        let coverage = DerivationCoverage::new(vec![Self::SHAPE_ID.into()],
            BTreeMap::from([(Self::SHAPE_ID.into(),vec![SourceByteRange::new(0,source.content.len() as i64)])]),
            vec![],true,None);
        let result = DerivationResult::new(work.clone(),"local",
            format!("{}@{}",spec.model_id,spec.model_version),recipe_id,publication_profile.clone(),
            if facts.is_empty() { DerivationOutcome::CompleteEmpty } else { DerivationOutcome::CompleteWithResults },
            coverage,if facts.is_empty() { vec![] } else { vec![reference.clone()] },now)
            .map_err(|error|error.to_string())?;
        derivations.stage(&result).map_err(|error|error.to_string())?;
        verdict.record_staged(&result.result_id);
        if !facts.is_empty() {
            derivations.stage_part(&DerivationResultPart::new(&result.result_id,&reference.artifact_id,0,payload.clone()))
                .map_err(|error|error.to_string())?;
        }
        let source_digest = work.source_revision.content_digest.clone();
        let snapshot = DerivationSourceSnapshot::new(work.source_revision.clone(),&source.content,
            source.content_kind() != locus_kit::drawer_operational::ContentKind::FingerprintOnly
                && source.content_kind() != locus_kit::drawer_operational::ContentKind::Dataset,
            true);
        let policy = DerivationAcceptancePolicy::new(Self::TASK_ID,Self::SEMANTIC_RECIPE_ID,
            Self::CATALOG_ID,Self::TARGET_POLICY_REVISION,
            BTreeMap::from([(publication_profile.clone(),publication_rank)]))
            // The drain publishes under the estate's active recipe, so it breaks
            // equal-rank ties for its own result.
            .with_active_provider_recipe(Some(recipe_id.to_owned()));
        let validator = |candidate: &DerivationResult,artifacts: &BTreeMap<String,Vec<u8>>,snapshot: &DerivationSourceSnapshot| {
            let valid = candidate.artifact_refs.len() == 1 && candidate.artifact_refs[0].kind == "kg-facts.v1"
                && artifacts.get("facts-v1") == Some(&payload)
                && facts.iter().all(|fact| {
                    let start = usize::try_from(fact.evidence_start_utf8_byte).ok();
                    let end = usize::try_from(fact.evidence_end_utf8_byte).ok();
                    fact.source_drawer_id == snapshot.revision.source_id && fact.source_digest == source_digest
                        && matches!((start,end), (Some(start),Some(end)) if start < end && end <= snapshot.text.len()
                            && &snapshot.text.as_bytes()[start..end] == fact.evidence_quote.as_bytes())
                });
            Ok(valid)
        };
        let prepared = derivations.prepare(&result.result_id,Some(&snapshot),&policy,Some(&validator))
            .map_err(|error|error.to_string())?;
        if prepared.disposition != DerivationDisposition::Ready {
            return Err(format!("fact result not ready: {:?}",prepared.reason));
        }
        let prepared = prepared.prepared.ok_or("missing prepared result")?;
        let context = FactDerivationPublicationContext::new(&result.result_id,
            work.digest().map_err(|error|error.to_string())?,
            work.source_revision.digest().map_err(|error|error.to_string())?,source.content_kind().raw_value());
        let mut accept = |rows: &dyn persistence_kit::RowStore, guarded: &FactDerivationSourceGuard| {
            let decided = Self::guard_verdict(guarded, source);
            if decided != GuardVerdict::Passed {
                verdict.set(decided);
                return Ok(FactDerivationPublicationDecision::Refuse);
            }
            let state = locus_kit::adjectives::State::from_raw(guarded.adjective_bitmap & 63);
            let current = DerivationSourceSnapshot::new(SourceRevision::new(estate_id,&guarded.source_id,
                DerivationIdentity::content_digest(&guarded.content),format!("content-kind:{}",guarded.content_kind)),
                &guarded.content,state.is_cluster_a() || state == locus_kit::adjectives::State::Superseded,true);
            let disposition = DerivationStore::commit(&prepared,&current,rows)
                .map_err(|error|locus_kit::error::LocusKitError::InvalidContent(error.to_string()))?;
            Ok(match disposition {
                DerivationDisposition::Accepted => FactDerivationPublicationDecision::Publish,
                DerivationDisposition::Retained => FactDerivationPublicationDecision::RetainExisting,
                _ => FactDerivationPublicationDecision::Refuse,
            })
        };
        store.publish_extracted_facts_with_derivation(&source.id,&source.content,recipe_id,facts,now,&context,&mut accept)
            .map_err(|error|error.to_string())
    }
}
