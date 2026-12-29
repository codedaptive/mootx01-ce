// codechi:test rit
use super::dream_duty_step;
use genius_locus_kit::brain::duty_queue::DutyKind;

#[test]
fn dream_duty_step_labels() {
    let rows = [
        (DutyKind::SubjectBackfill, "subject backfill"),
        (DutyKind::SpanEncode, "span encode"),
        (DutyKind::ChestRebin, "chest re-bin"),
        (DutyKind::AnomalySweep, "anomaly sweep"),
        (DutyKind::WingLexicon, "wing-lexicon"),
        (DutyKind::RoomTopics, "room-topics"),
        (DutyKind::LatticeScore, "lattice score"),
        (DutyKind::FactExtraction, "fact extraction cycle"),
        (DutyKind::FactsBackfill, "facts-backfill"),
        (DutyKind::RetrainBasis, "retrain-basis"),
        (DutyKind::RootRebuild, "root-rebuild"),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(kind, expected)| {
            let got = dream_duty_step(*kind);
            (got != *expected).then(|| format!("{kind:?}: got {got:?}, expected {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "failing rows:\n{}", failures.join("\n"));
}
