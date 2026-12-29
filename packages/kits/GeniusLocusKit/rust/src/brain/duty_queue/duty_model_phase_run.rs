use super::root_rebuild_may_continue::root_rebuild_may_continue;
use super::{duty_step_may_continue, DutyModelOutcome, DutyModelPhase, DutyPaid, YieldedRetrain};
use crate::brain::anomaly_flag_sweep::anomaly_sweep_score;
use crate::brain::chest_rebin::run_chest_rebin;
use crate::brain::foreground_gate::ForegroundGate;
use crate::intake::run_facts_backfill;
use crate::lattice_scoring::{run_lattice_score, LatticeScoreRan};
use crate::room_topics::run_room_topics;
use crate::wing_lexicon_duty::run_wing_lexicon;
use crate::brain::span_encode_duty::run_span_encode_model;
use crate::coordinator::{run_provider_training, run_retrain_model, run_subject_backfill_model, RootRebuildRan, SubjectBackfillStop};

impl DutyModelPhase {
    pub(super) fn run(self, gate: &ForegroundGate) -> DutyModelOutcome {
        match self {
            Self::Paid(paid) => DutyModelOutcome::Paid(paid),
            Self::RetrainBasis(work, reason) if gate.is_busy() =>
                DutyModelOutcome::RetrainYielded(YieldedRetrain { span: work.span, reason }),
            Self::RootRebuild(_) | Self::SpanEncode(_) | Self::SubjectBackfill(_) | Self::FactsBackfill(_)
            | Self::AnomalySweep(..) | Self::RoomTopics(_) | Self::WingLexicon(_) | Self::ChestRebin(_)
            | Self::LatticeScore(_) if gate.is_busy() => gave_way(),
            Self::FactExtraction(_) if gate.is_busy() => DutyModelOutcome::Paid(DutyPaid::default()),
            Self::FactExtraction(mut work) => {
                work.yield_to(gate.clone());
                DutyModelOutcome::FactExtraction((*work).run())
            }
            Self::SpanEncode(prepared) => DutyModelOutcome::SpanEncode(prepared.and_then(|work| work.map(|work|
                run_span_encode_model(&work.estate, work.encoder.as_deref(), &work.store, work.limit, work.facts,
                    Some(gate), work.now_millis)).transpose())),
            Self::SubjectBackfill(prepared) => DutyModelOutcome::SubjectBackfill(prepared.map_err(SubjectBackfillStop::Failed)
                .and_then(|work| work.map(|work| run_subject_backfill_model(&work, Some(gate))).transpose())),
            Self::RetrainBasis(work, _) => DutyModelOutcome::RetrainBasis(run_retrain_model(work)),
            Self::ProviderTrain(prepared) => DutyModelOutcome::ProviderTrain(prepared.map(|(corpus, open, now_millis)|
                run_provider_training(&corpus, &open, now_millis))),
            Self::FactsBackfill(prepared) => DutyModelOutcome::FactsBackfill(prepared.and_then(|work| run_facts_backfill(&work, gate))),
            Self::AnomalySweep(Err(error), _) => DutyModelOutcome::AnomalySweep(Err(error)),
            Self::AnomalySweep(Ok(work), now_millis) if duty_step_may_continue(gate) =>
                DutyModelOutcome::AnomalySweep(anomaly_sweep_score(&work, now_millis)),
            Self::AnomalySweep(Ok(_), _) => gave_way(),
            Self::RoomTopics(prepared) => DutyModelOutcome::RoomTopics(prepared.map(|work| run_room_topics(&work, gate))),
            Self::WingLexicon(prepared) => DutyModelOutcome::WingLexicon(prepared.map(|work| run_wing_lexicon(&work, gate))),
            Self::ChestRebin(prepared) => DutyModelOutcome::ChestRebin(prepared.map(|work| run_chest_rebin(&work, gate))),
            Self::LatticeScore(prepared) => DutyModelOutcome::LatticeScore(prepared.map(|work| LatticeScoreRan {
                scored: run_lattice_score(&work.batch, work.activation.scorer.as_ref(), gate), work })),
            Self::RootRebuild(Err(error)) => DutyModelOutcome::RootRebuild(Err(error)),
            Self::RootRebuild(Ok(work)) => match work.estate
                .recompute_all_merkle_roots_until(work.now_millis, &|| root_rebuild_may_continue(gate)) {
                Ok(outcome) if !outcome.completed => gave_way(),
                result => DutyModelOutcome::RootRebuild(Ok(RootRebuildRan {
                    result: result.map(|_| ()).map_err(|e| e.to_string()),
                    watch: work.watch,
                    landed: work.landed,
                })),
            },
        }
    }
}

fn gave_way() -> DutyModelOutcome {
    DutyModelOutcome::Paid(DutyPaid { gave_way: true, ..DutyPaid::default() })
}
