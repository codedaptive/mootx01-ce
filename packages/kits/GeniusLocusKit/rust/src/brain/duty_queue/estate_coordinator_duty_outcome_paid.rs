use super::{DutyKind, DutyModelOutcome, DutyPaid, DutyRetrainOutcome};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError, ProviderTrainingStop, RootRebuildFinish, VerbDispatchError};
use crate::lattice_scoring::{LatticeScoreRan, LatticeScoreWork};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn duty_outcome_paid(&mut self, handle: &EstateHandle, kind: DutyKind, outcome: DutyModelOutcome, now_millis: i64)
        -> Result<DutyPaid, GeniusLocusKitError> {
        let units_paid = |units: usize| DutyPaid { units, advanced: units > 0, ..DutyPaid::default() };
        match outcome {
            DutyModelOutcome::RetrainYielded(_) => Ok(DutyPaid::default()),
            DutyModelOutcome::Paid(paid) => Ok(paid),
            DutyModelOutcome::FactExtraction(result) => result.map(|result| {
                if result.facts_filed > 0 {
                    self.duty_batch_ran(handle, DutyKind::SpanEncode);
                }
                DutyPaid { units: result.completed_sources, advanced: result.made_progress, facts_filed: result.facts_filed, ..DutyPaid::default() }
            }),
            DutyModelOutcome::SpanEncode(ran) => self.commit_span_encode_duty(handle, ran, now_millis)
                .map(|(units, gave_way)| DutyPaid { gave_way, ..units_paid(units) }),
            DutyModelOutcome::SubjectBackfill(ran) => match ran.transpose() {
                None => Ok(DutyPaid::default()),
                Some(ran) => self.commit_subject_backfill(handle, ran, now_millis).map(|report| DutyPaid {
                    refused: report.refused, skipped: report.skipped_inadmissible, ..units_paid(report.written) }),
            },
            DutyModelOutcome::RetrainBasis(ran) => self.commit_retrain(handle, ran)
                .map(|complete| DutyPaid {
                    retrain_outcome: if complete { DutyRetrainOutcome::Completed } else { DutyRetrainOutcome::Degraded },
                    ..units_paid(usize::from(complete)) })
                .map_err(|e| match e {
                    VerbDispatchError::EstateNotOpen { estate_uuid } => GeniusLocusKitError::EstateNotOpen { estate_uuid },
                    e => Self::duty_failure(kind, e.to_string()),
                }),
            DutyModelOutcome::ProviderTrain(Err(text)) => Err(Self::duty_failure(kind, text)),
            DutyModelOutcome::ProviderTrain(Ok(Err(ProviderTrainingStop::NotOpen))) =>
                Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid }),
            DutyModelOutcome::ProviderTrain(Ok(Err(ProviderTrainingStop::Failed(e)))) => Err(Self::duty_failure(kind, e.to_string())),
            DutyModelOutcome::ProviderTrain(Ok(Ok(units))) => {
                self.duty_batch_ran(handle, kind);
                Ok(units_paid(units))
            }
            DutyModelOutcome::RootRebuild(Err(error)) => Err(error),
            DutyModelOutcome::RootRebuild(Ok(ran)) => match ran.result {
                Err(text) => Err(Self::duty_failure(kind, text)),
                Ok(()) => self.finish_root_rebuild(handle, Some(&ran.watch), ran.landed).map(|finish| match finish {
                    RootRebuildFinish::Cleared => units_paid(1),
                    RootRebuildFinish::NotCleared => DutyPaid::default(),
                    RootRebuildFinish::Discarded => DutyPaid { gave_way: true, ..DutyPaid::default() },
                }),
            },
            DutyModelOutcome::FactsBackfill(ran) => ran
                .and_then(|ran| self.commit_facts_backfill(handle, &ran)
                    .map(|units| DutyPaid { units, advanced: ran.drawers > 0, gave_way: ran.gave_way, ..DutyPaid::default() }))
                .map_err(|e| Self::duty_failure(kind, e.to_string())),
            DutyModelOutcome::AnomalySweep(scored) => scored
                .and_then(|scored| self.anomaly_sweep_settle(handle, &scored, now_millis))
                .map(units_paid),
            DutyModelOutcome::RoomTopics(ran) => ran
                .and_then(|ran| {
                    let gave_way = ran.gave_way;
                    self.commit_room_topics(handle, ran).map(|reports| DutyPaid {
                        gave_way: gave_way || self.foreground_gate.is_busy(),
                        ..units_paid(reports.values().filter(|report| report.completed).count()) })
                })
                .map_err(|e| Self::duty_failure(kind, format!("room topics: {e}"))),
            DutyModelOutcome::WingLexicon(ran) => ran
                .and_then(|ran| {
                    let gave_way = ran.gave_way;
                    self.commit_wing_lexicon(handle, ran)
                        .map(|units| DutyPaid { gave_way: gave_way || self.foreground_gate.is_busy(), ..units_paid(units) })
                })
                .map_err(|e| Self::duty_failure(kind, format!("wing lexicon: {e}"))),
            DutyModelOutcome::ChestRebin(ran) => ran.and_then(|ran| {
                let gave_way = ran.gave_way;
                self.commit_chest_rebin(handle, ran)
                    .map(|units| DutyPaid { gave_way: gave_way || self.foreground_gate.is_busy(), ..units_paid(units) })
            }),
            DutyModelOutcome::LatticeScore(ran) => ran
                .and_then(|LatticeScoreRan { work: LatticeScoreWork { activation, batch }, scored }| {
                    let gave_way = scored.gave_way;
                    self.commit_lattice_score(handle, batch, scored, activation.scorer.as_ref(), &activation.catalog, &activation.policy)
                        .map(|report| DutyPaid {
                            gave_way: gave_way || self.foreground_gate.is_busy(),
                            ..units_paid(report.scored + report.negative) })
                })
                .map_err(|e| Self::duty_failure(kind, format!("lattice batch: {e}"))),
        }
    }
}
