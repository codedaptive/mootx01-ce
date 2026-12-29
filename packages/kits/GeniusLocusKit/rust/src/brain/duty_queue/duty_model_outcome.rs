use super::{DutyPaid, YieldedRetrain};
use crate::brain::anomaly_flag_sweep::AnomalyContainer;
use crate::brain::chest_rebin::ChestRebinRan;
use crate::brain::fact_extraction_duty::FactExtractionBatchResult;
use crate::brain::span_encode_duty::SpanEncodeRan;
use crate::coordinator::{GeniusLocusKitError, ProviderTrainingStop, RetrainRan, RootRebuildRan, SubjectBackfillReport, SubjectBackfillStop};
use crate::intake::FactsBackfillRan;
use crate::lattice_scoring::LatticeScoreRan;
use crate::room_topics::RoomTopicsRan;
use crate::signal_read::SignalReadError;
use crate::wing_lexicon_duty::WingLexiconRan;

pub(crate) enum DutyModelOutcome {
    RetrainYielded(YieldedRetrain),
    FactExtraction(Result<FactExtractionBatchResult, GeniusLocusKitError>),
    SpanEncode(Result<Option<SpanEncodeRan>, String>),
    SubjectBackfill(Result<Option<SubjectBackfillReport>, SubjectBackfillStop>),
    RetrainBasis(RetrainRan),
    ProviderTrain(Result<Result<usize, ProviderTrainingStop>, String>),
    RootRebuild(Result<RootRebuildRan, GeniusLocusKitError>),
    FactsBackfill(Result<FactsBackfillRan, GeniusLocusKitError>),
    AnomalySweep(Result<Vec<AnomalyContainer>, GeniusLocusKitError>),
    RoomTopics(Result<RoomTopicsRan, SignalReadError>),
    WingLexicon(Result<WingLexiconRan, SignalReadError>),
    ChestRebin(Result<ChestRebinRan, GeniusLocusKitError>),
    LatticeScore(Result<LatticeScoreRan, String>),
    Paid(DutyPaid),
}
