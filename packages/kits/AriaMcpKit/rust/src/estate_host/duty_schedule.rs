use std::time::Duration;

use genius_locus_kit::brain::duty_queue::DutyKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DutySchedule {
    fact_cadence_secs: u64,
    fast_cadence_secs: u64,
    slow_duty_secs: u64,
    anomaly_sweep_secs: u64,
}

impl DutySchedule {
    pub(crate) const PRODUCT_SLOW_DUTY_SECS: u64 = 300;

    pub(crate) const PRODUCT_ANOMALY_SWEEP_SECS: u64 = 86_400;

    pub(crate) fn new(fact_cadence_secs: u64, fast_cadence_secs: u64, slow_duty_secs: u64, anomaly_sweep_secs: u64) -> Self {
        Self { fact_cadence_secs, fast_cadence_secs, slow_duty_secs, anomaly_sweep_secs }
    }

    pub(crate) fn period(&self, kind: DutyKind) -> Duration {
        let secs = match kind {
            DutyKind::FactExtraction => self.fact_cadence_secs,
            DutyKind::SpanEncode | DutyKind::FactsBackfill | DutyKind::RetrainBasis => self.fast_cadence_secs,
            DutyKind::SubjectBackfill
            | DutyKind::LatticeScore
            | DutyKind::WingLexicon
            | DutyKind::RoomTopics
            | DutyKind::ChestRebin
            | DutyKind::RootRebuild => self.slow_duty_secs,
            DutyKind::AnomalySweep => self.anomaly_sweep_secs,
        };
        Duration::from_secs(secs.max(1))
    }
}
