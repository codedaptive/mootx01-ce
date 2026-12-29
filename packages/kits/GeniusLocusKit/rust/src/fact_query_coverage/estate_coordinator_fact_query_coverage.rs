// fact_query_coverage/estate_coordinator_fact_query_coverage.rs — the
// EstateCoordinator coverage walk over the receiver's accepted projection.
// Kept whole past 150 lines: the walk is one function, and cutting it is a logic edit.

use std::collections::BTreeSet;
use fact_extraction_kit::{FactQualificationMode, FactShapeCatalog};
use locus_kit::{adjectives::State, drawer::Drawer, fact_derivation_binding::FactDerivationBindingStore,
    fact_query::{FactCoverage, FactQuery, FactSourceScope, FactSourceState}, id_binding::{id_key, text_id_in}};
use persistence_kit::{Column, OrderClause, OrderDirection, StoragePredicate as P, TypedValue as V};
use super::exclusions_current;
use crate::{coordinator::{EstateCoordinator, GeniusLocusKitError}, handle::EstateHandle,
    glk_fact_derivation_acceptance_source::GlkFactDerivationAcceptanceSource,
    brain::fact_qualification_derivation::FactQualificationDerivation,
    derivations::{DerivationOutcome, DerivationResult, DerivationStore, FactDerivationAdapter}};

impl EstateCoordinator {
    pub fn fact_query_coverage(&self, handle: &EstateHandle, query: &FactQuery)
        -> Result<FactCoverage, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let Some(storage) = self.storages.get(handle) else { return Ok(FactCoverage::unavailable()); };
        if query.catalog_id != FactShapeCatalog::CATALOG_ID || query.predicate_ids.is_empty()
            || query.predicate_ids.iter().any(|id| FactShapeCatalog::shape_for_predicate(id).is_none())
            || query.shape_id.as_ref().is_some_and(|id| FactShapeCatalog::shape(id).is_none()) {
            return Ok(FactCoverage::unavailable());
        }
        let shapes: BTreeSet<String> = match &query.shape_id {
            Some(id) => BTreeSet::from([id.clone()]),
            None => query.predicate_ids.iter().filter_map(|id|
                FactShapeCatalog::shape_for_predicate(id).map(|shape| shape.id.to_string())).collect(),
        };
        // A scope names caller ids, which match a stored id in either spelling
        // (LOCUSKIT_SPEC § ID binding): kept by id key, one source named in two
        // spellings counts once, and the sorted keys batch deterministically.
        let allowed: Option<BTreeSet<String>> = match &query.scope {
            FactSourceScope::Estate => None,
            FactSourceScope::SourceIDs(ids) => Some(ids.iter().map(|id| id_key(id)).collect()),
        };
        let protocol_available = FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(storage.as_ref(),
            Some(&GlkFactDerivationAcceptanceSource::new(storage.clone()))).map_err(coverage_error)?;
        let derivations = DerivationStore::new(storage.clone());
        let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let recipe_id = self.fact_extractor_recipe_ids.get(handle);
        let qualifier = self.fact_qualifiers.get(handle);
        let policy = self.fact_qualification_policies.get(handle);
        let language_hint = self.fact_qualification_languages.get(handle).map(String::as_str);
        let language = language_hint.map(str::to_lowercase);
        let rows = storage.row_store();
        let mut counts = FactCoverage::default();
        let mut after: Option<String> = None;
        let scoped_ids: Option<Vec<&str>> = allowed.as_ref().map(|ids| ids.iter().map(String::as_str).collect());
        let mut scoped_batches = scoped_ids.as_ref().map(|ids| ids.chunks(256));
        loop {
            let mut predicates = vec![P::IsNull(Column::new("drawers", "tombstonedAt"))];
            if let Some(batches) = &mut scoped_batches {
                let Some(ids) = batches.next() else { break; };
                // Restrict by the existing primary key before SELECT * decodes
                // unrelated estate content. A batch of 256 id keys binds at
                // most two spellings each, below bind limits.
                predicates.push(text_id_in(Column::new("drawers", "id"), ids));
            } else if let Some(after) = &after {
                predicates.push(P::Gt(Column::new("drawers", "id"), V::Text(after.clone())));
            }
            let roster = rows.query("drawers", Some(&P::And(predicates)),
                &[OrderClause::new(Column::new("drawers", "id"), OrderDirection::Ascending)], Some(256), None)
                .map_err(coverage_error)?;
            if roster.is_empty() {
                if scoped_batches.is_some() { continue; }
                break;
            }
            let ids = roster.iter().map(|row| match row.get("id") {
                Some(V::Text(id)) => Ok(id.clone()),
                _ => Err(coverage_error("fact source roster identity")),
            }).collect::<Result<Vec<_>, _>>()?;
            after = ids.last().cloned();
            let selected: Vec<&str> = ids.iter().filter(|id| allowed.as_ref().is_none_or(|set| set.contains(&id_key(id))))
                .map(String::as_str).collect();
            let sources = estate.get_drawers(&selected).map_err(coverage_error)?;
            for source in sources {
                if !source.is_fact_extraction_source() { continue; }
                let state = if source.state() == State::Superseded { FactSourceState::Superseded } else { FactSourceState::Current };
                if !query.source_states.contains(&state) { continue; }
                counts.eligible_sources += 1;
                if !protocol_available {
                    if source.are_facts_extracted() { counts.legacy_unknown += 1; } else { counts.deferred += 1; }
                    continue;
                }
                let current_qualification = match (qualifier,policy,language.as_ref()) {
                    (Some(qualifier),Some(policy),Some(language)) if policy.mode == FactQualificationMode::Filter
                        && policy.qualified_for_filtering && policy.languages.iter().any(|value|value.to_lowercase()==*language) =>
                        Some(FactQualificationDerivation::work_key(&estate_id,&source,qualifier.as_ref(),policy,language_hint)),
                    _ => None,
                };
                let work = FactDerivationAdapter::typed_work_key(&estate_id, &source);
                let accepted = derivations.accepted(&work).map_err(coverage_error)?;
                if let Some(result) = &accepted {
                    if work.catalog_id == query.catalog_id && covers(result, &source, &shapes)
                        && exclusions_current(result,&shapes,current_qualification.as_ref()) {
                        match result.outcome {
                            DerivationOutcome::CompleteWithResults => { counts.completed_with_facts += 1; continue; },
                            DerivationOutcome::CompleteEmpty => { counts.completed_empty += 1; continue; },
                            _ => (),
                        }
                    }
                }
                if let (Some(qualifier), Some(policy), Some(language)) = (qualifier, policy, language.as_ref()) {
                    if policy.mode == FactQualificationMode::Filter && policy.qualified_for_filtering
                        && policy.languages.iter().any(|value| value.to_lowercase() == *language) {
                        let qualification = FactQualificationDerivation::work_key(&estate_id, &source, qualifier.as_ref(), policy, language_hint);
                        if qualification.catalog_id == query.catalog_id {
                            if let Some(result) = derivations.accepted(&qualification).map_err(coverage_error)? {
                                if result.outcome == DerivationOutcome::FilteredNegative && result.artifact_refs.is_empty()
                                    && covers(&result, &source, &shapes) {
                                    counts.filtered_negative += 1; continue;
                                }
                            }
                        }
                    }
                }
                // An accepted partial publication is the source's coverage:
                // the accepted result is read first, and no discard removes it.
                if accepted.as_ref().is_some_and(|result| work.catalog_id == query.catalog_id
                    && result.outcome == DerivationOutcome::Partial) {
                    counts.partial += 1; continue;
                }
                // Indexed, bounded history inspection. Exhaustion can leave
                // work deferred; it can never turn producer claims into done.
                // Only the duty's attempt records count (no artifact, coverage
                // not complete): every chunk except a filtered-negative one
                // writes one and no discard removes it, whereas a publication's
                // staged result is discarded unless it is accepted or filed.
                let attempts = rows.query("derivation_results",
                    Some(&P::Eq(Column::new("derivation_results", "work_key_digest"), V::Text(work.digest().map_err(coverage_error)?))),
                    &[OrderClause::new(Column::new("derivation_results", "created_at"), OrderDirection::Descending),
                      OrderClause::new(Column::new("derivation_results", "id"), OrderDirection::Descending)],
                    Some(64), None).map_err(coverage_error)?;
                let mut current = None;
                if work.catalog_id == query.catalog_id {
                    for row in attempts {
                        let Some(V::Blob(bytes)) = row.get("envelope") else { return Err(coverage_error("fact attempt envelope")); };
                        let result: DerivationResult = crate::derivations::received_json::from_slice(bytes).map_err(coverage_error)?;
                        if !result.validates_identity().map_err(coverage_error)? || result.work_key != work {
                            return Err(coverage_error("fact attempt identity"));
                        }
                        if !result.artifact_refs.is_empty() || result.coverage.complete { continue; }
                        if recipe_id.is_some_and(|recipe| result.provider_recipe_id != *recipe) { continue; }
                        current = Some(result); break;
                    }
                }
                if let Some(result) = current {
                    match result.outcome {
                        DerivationOutcome::Rejected => counts.rejected += 1,
                        DerivationOutcome::Failed => counts.failed += 1,
                        DerivationOutcome::Unsupported => counts.unsupported += 1,
                        DerivationOutcome::Partial | DerivationOutcome::CompleteWithResults |
                        DerivationOutcome::CompleteEmpty | DerivationOutcome::FilteredNegative => counts.partial += 1,
                    }
                } else if source.are_facts_extracted() || (accepted.is_some() && work.catalog_id != query.catalog_id) {
                    counts.legacy_unknown += 1;
                } else { counts.deferred += 1; }
            }
            if scoped_batches.is_none() && roster.len() < 256 { break; }
        }
        counts.complete = counts.eligible_sources == counts.completed_with_facts + counts.completed_empty + counts.filtered_negative;
        Ok(counts)
    }
}

fn covers(result: &DerivationResult, source: &Drawer, shapes: &BTreeSet<String>) -> bool {
    let covered: BTreeSet<_> = result.coverage.requested_shape_ids.iter().cloned().collect();
    result.coverage.complete && shapes.is_subset(&covered)
        && result.coverage.validates(source.content.len(), result.outcome)
}
fn coverage_error(error: impl std::fmt::Display) -> GeniusLocusKitError {
    GeniusLocusKitError::UnderlyingEstateFailure { reason: error.to_string() }
}
