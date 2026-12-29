//! dream_duty_step.rs — the stage label `mootx01 dream` names a duty kind by
//! in its "✗ <step> failed: <cause>" line.

use genius_locus_kit::brain::duty_queue::DutyKind;

/// Swift's dream stage label for `kind`, byte for byte: the `runDreamStage`
/// labels of DreamCommand.swift:286-345 (wing-lexicon and room-topics are the
/// kind's raw value there), "lattice score" from
/// DreamCommand+PayModelBatches.swift:85 and "fact extraction cycle" from
/// DreamCommand+FactExtractionBatch.swift:37. The match has no wildcard so a
/// new kind must choose its label.
pub(super) fn dream_duty_step(kind: DutyKind) -> &'static str {
    match kind {
        DutyKind::SubjectBackfill => "subject backfill",
        DutyKind::SpanEncode => "span encode",
        DutyKind::ChestRebin => "chest re-bin",
        DutyKind::AnomalySweep => "anomaly sweep",
        DutyKind::WingLexicon => "wing-lexicon",
        DutyKind::RoomTopics => "room-topics",
        DutyKind::LatticeScore => "lattice score",
        DutyKind::FactExtraction => "fact extraction cycle",
        // Swift's dream runs no stage for these kinds, so it has no label for
        // them; the kind's wire name stands in.
        DutyKind::FactsBackfill | DutyKind::RetrainBasis | DutyKind::RootRebuild => {
            kind.wire_name()
        }
    }
}

#[cfg(test)]
#[path = "dream_duty_step_tests.rs"]
mod tests;
