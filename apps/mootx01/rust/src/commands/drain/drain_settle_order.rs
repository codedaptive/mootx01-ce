//! commands/drain/drain_settle_order.rs — `DRAIN_SETTLE_ORDER`, the order `mootx01 drain` pays its row-debt duties in.

use genius_locus_kit::brain::duty_queue::DutyKind;

/// The order `mootx01 drain` pays its row-debt duties in.
pub(crate) const DRAIN_SETTLE_ORDER: [DutyKind; 9] = [
    DutyKind::RootRebuild,
    DutyKind::SpanEncode,
    DutyKind::SubjectBackfill,
    DutyKind::FactExtraction,
    DutyKind::ChestRebin,
    DutyKind::AnomalySweep,
    DutyKind::WingLexicon,
    DutyKind::RoomTopics,
    DutyKind::LatticeScore,
];

#[cfg(test)]
#[path = "drain_settle_order_tests.rs"]
mod tests;
