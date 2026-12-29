use super::{DutyKind, DutyModelPhase, DutyPaid};
use crate::brain::fact_extraction_workflow::FactExtractionBatchWork;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn prepare_duty_model_phase(&self, handle: &EstateHandle, kind: DutyKind,
        extraction: Option<FactExtractionBatchWork>, now_millis: i64) -> DutyModelPhase {
        match (kind, extraction) {
            (_, Some(work)) => DutyModelPhase::FactExtraction(Box::new(work)),
            (DutyKind::SpanEncode, None) => DutyModelPhase::SpanEncode(self.prepare_span_encode_work(handle, now_millis)),
            (DutyKind::SubjectBackfill, None) => DutyModelPhase::SubjectBackfill(
                if self.subject_producers.contains_key(handle) {
                    self.prepare_subject_backfill_work(handle, self.duty_limits(handle).subject_backfill_batch, now_millis).map(Some)
                } else { Ok(None) }),
            (DutyKind::RetrainBasis, None) => self.prepare_retrain_basis_phase(handle, now_millis),
            (DutyKind::RootRebuild, None) => self.prepare_root_rebuild_work(handle, now_millis),
            (DutyKind::FactsBackfill, None) => DutyModelPhase::FactsBackfill(self.prepare_facts_backfill_work(handle, now_millis)
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure { reason: e.to_string() })),
            (DutyKind::AnomalySweep, None) => match self.anomaly_sweep_listed_work(handle, self.duty_limits(handle).anomaly_sweep_chests, now_millis) {
                Ok(Some(work)) => DutyModelPhase::AnomalySweep(Ok(work), now_millis),
                Ok(None) => DutyModelPhase::Paid(DutyPaid { gave_way: true, ..DutyPaid::default() }),
                Err(error) => DutyModelPhase::AnomalySweep(Err(error), now_millis),
            },
            (DutyKind::RoomTopics, None) => DutyModelPhase::RoomTopics(self.prepare_room_topics_work(handle, 1, now_millis)),
            (DutyKind::WingLexicon, None) => DutyModelPhase::WingLexicon(self.prepare_wing_lexicon_work(handle, now_millis)),
            (DutyKind::ChestRebin, None) => DutyModelPhase::ChestRebin(
                self.prepare_chest_rebin_work(handle, self.duty_limits(handle).chest_rebin_batch, now_millis)),
            (DutyKind::LatticeScore, None) => self.prepare_lattice_score_phase(handle, now_millis),
            (DutyKind::FactExtraction, None) => DutyModelPhase::Paid(DutyPaid::default()),
        }
    }
}
