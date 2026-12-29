use super::DutyKind;
use crate::brain::chest_rebin::chest_rebin_scope;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError, VerbDispatchError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn count_duty_debt(&self, handle: &EstateHandle, kind: DutyKind, now: i64) -> Result<Option<usize>, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?;
        let count = match kind {
            DutyKind::SpanEncode => {
                let provisioned = matches!(
                    estate.meta(Self::EMBEDDING_PROVIDER_META_KEY),
                    Ok(Some(ref id)) if id == Self::ENCODER_PROVIDER_ID
                );
                if !provisioned || !self.vector_stores.contains_key(handle) {
                    return Ok(Some(0));
                }
                let span_debt = estate.count_span_index_debt()
                    .and_then(|drawers| {
                        Ok(drawers
                            + estate.count_fact_vector_debt()?
                            + estate.count_retired_fact_vector_holders()?)
                    })
                    .map_err(|e| Self::duty_failure(kind, format!("debt count: {e}")))?;
                let centroid_debt = if self.registered_span_encoder(handle).is_some() {
                    self.container_centroids_owed(handle)
                        .map_err(|e| Self::duty_failure(kind, format!("centroid debt: {e}")))?
                } else { false };
                return Ok(Some(span_debt + usize::from(centroid_debt)));
            }
            DutyKind::SubjectBackfill => {
                let Some(producer) = self.subject_producers.get(handle) else { return Ok(Some(0)) };
                estate.count_subject_debt_for_producer(&producer.regenerates_pipelines(), Some(producer.pipeline_version()))
            }
            DutyKind::FactExtraction => {
                if !self.fact_extractors.contains_key(handle) {
                    return Ok(Some(0));
                }
                if !self.fact_extraction_permitted(handle)
                    .map_err(|e| Self::duty_failure(kind, format!("fact extraction gate: {e}")))? {
                    return Ok(Some(0));
                }
                let Some(state) = self.fact_extraction_work_status_until(handle, now, &|| !self.duty_count_gives_way())?
                    else { return Ok(None) };
                let upgrades = self.provider_upgrade_owed_count(handle, "fact-extraction")
                    .map_err(|e| Self::duty_failure(kind, format!("upgrade debt: {e}")))?;
                return Ok(Some(state.runnable + state.in_flight + state.retrying + state.blocked + upgrades));
            }
            DutyKind::RoomTopics => {
                let Some(rooms) = self.room_topics_owed_rooms(handle)
                    .map_err(|e| Self::duty_failure(kind, format!("room topic debt: {e}")))? else { return Ok(None) };
                let count = rooms.len();
                self.retain_owed_scopes(handle, kind, rooms);
                return Ok(Some(count));
            }
            DutyKind::LatticeScore => {
                let Some(ordinary) = self.lattice_score_owed_count_until(handle, &|| !self.duty_count_gives_way())
                    .map_err(|e| Self::duty_failure(kind, format!("lattice debt: {e}")))? else { return Ok(None) };
                let upgrades = self.provider_upgrade_owed_count(handle, "lattice-score")
                    .map_err(|e| Self::duty_failure(kind, format!("lattice upgrade debt: {e}")))?;
                return Ok(Some(ordinary + upgrades));
            }
            DutyKind::WingLexicon => {
                let Some(wings) = self.wing_lexicon_owed_wings(handle, now / 1000)
                    .map_err(|e| Self::duty_failure(kind, format!("wing lexicon debt: {e}")))? else { return Ok(None) };
                self.retain_wing_refusal_holds(handle, &wings);
                self.retain_owed_scopes(handle, kind, wings.iter().map(|(wing, _)| wing.clone()).collect());
                return Ok(Some(wings.len()));
            }
            DutyKind::AnomalySweep => return Ok(self.anomaly_sweep_owed_containers(handle, now)?.map(|owed| owed.len())),
            DutyKind::ChestRebin => {
                let Some(rooms) = self.chest_rebin_owed_rooms(handle)? else { return Ok(None) };
                let count = rooms.len();
                self.retain_owed_scopes(handle, kind, rooms.iter().map(|(wing, room)| chest_rebin_scope(wing, room)).collect());
                return Ok(Some(count));
            }
            DutyKind::RetrainBasis => {
                let failure = |e: VerbDispatchError| Self::duty_failure(kind, format!("retrain debt: {e}"));
                let basis = self.basis_retrain_owed(handle).map_err(failure)?;
                let provider = self.provider_train_owed(handle).map_err(failure)?;
                return Ok(Some(usize::from(basis || provider)));
            }
            DutyKind::FactsBackfill => return Ok(Some(self.facts_backfill_debt(handle))),
            DutyKind::RootRebuild => return crate::coordinator::root_rebuild_meta_pending(estate)
                .map(|pending| Some(usize::from(pending)))
                .map_err(|e| Self::duty_failure(kind, format!("root rebuild debt: {e}"))),
        };
        count.map(Some).map_err(|e| Self::duty_failure(kind, format!("debt count: {e}")))
    }
}
