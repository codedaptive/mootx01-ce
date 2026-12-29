use std::sync::Arc;

use corpus_kit::CorpusContentEngine;

use super::{DutyPaid, RetrainBasisReason};
use crate::brain::anomaly_flag_sweep::AnomalySweepWork;
use crate::brain::chest_rebin::ChestRebinWork;
use crate::brain::fact_extraction_workflow::FactExtractionBatchWork;
use crate::brain::span_encode_duty::SpanEncodeWork;
use crate::coordinator::{EstateOpenReader, GeniusLocusKitError, RetrainWork, RootRebuildWork, SubjectBackfillWork};
use crate::intake::FactsBackfillWork;
use crate::lattice_scoring::LatticeScoreWork;
use crate::room_topics::RoomTopicsWork;
use crate::signal_read::SignalReadError;
use crate::wing_lexicon_duty::WingLexiconWork;

pub(crate) enum DutyModelPhase {
    FactExtraction(Box<FactExtractionBatchWork>),
    SpanEncode(Result<Option<SpanEncodeWork>, String>),
    SubjectBackfill(Result<Option<SubjectBackfillWork>, GeniusLocusKitError>),
    RetrainBasis(RetrainWork, RetrainBasisReason),
    ProviderTrain(Result<(Arc<CorpusContentEngine>, EstateOpenReader, i64), String>),
    RootRebuild(Result<RootRebuildWork, GeniusLocusKitError>),
    FactsBackfill(Result<FactsBackfillWork, GeniusLocusKitError>),
    AnomalySweep(Result<AnomalySweepWork, GeniusLocusKitError>, i64),
    RoomTopics(Result<RoomTopicsWork, SignalReadError>),
    WingLexicon(Result<WingLexiconWork, SignalReadError>),
    ChestRebin(Result<ChestRebinWork, GeniusLocusKitError>),
    LatticeScore(Result<LatticeScoreWork, String>),
    Paid(DutyPaid),
}
