// codechi:test zut
use std::time::Duration;

use genius_locus_kit::brain::duty_queue::DutyKind;

use super::duty_schedule::DutySchedule;

#[test]
fn duty_schedule_period() {
    let rows = [
        ("fact 3600", 3600, 30, 300, 86_400, DutyKind::FactExtraction, Duration::from_secs(3600)),
        ("fact 0 clamps", 0, 30, 300, 86_400, DutyKind::FactExtraction, Duration::from_secs(1)),
        ("span fast 30", 3600, 30, 300, 86_400, DutyKind::SpanEncode, Duration::from_secs(30)),
        ("facts backfill fast 30", 3600, 30, 300, 86_400, DutyKind::FactsBackfill, Duration::from_secs(30)),
        ("retrain fast 30", 3600, 30, 300, 86_400, DutyKind::RetrainBasis, Duration::from_secs(30)),
        ("span fast 0 clamps", 3600, 0, 300, 86_400, DutyKind::SpanEncode, Duration::from_secs(1)),
        ("subject fact 3600", 3600, 30, 300, 86_400, DutyKind::SubjectBackfill, Duration::from_secs(300)),
        ("subject fact 1", 1, 30, 300, 86_400, DutyKind::SubjectBackfill, Duration::from_secs(300)),
        ("lattice fact 3600", 3600, 30, 300, 86_400, DutyKind::LatticeScore, Duration::from_secs(300)),
        ("lattice fact 1", 1, 30, 300, 86_400, DutyKind::LatticeScore, Duration::from_secs(300)),
        ("wing fact 3600", 3600, 30, 300, 86_400, DutyKind::WingLexicon, Duration::from_secs(300)),
        ("wing fact 1", 1, 30, 300, 86_400, DutyKind::WingLexicon, Duration::from_secs(300)),
        ("rooms fact 3600", 3600, 30, 300, 86_400, DutyKind::RoomTopics, Duration::from_secs(300)),
        ("rooms fact 1", 1, 30, 300, 86_400, DutyKind::RoomTopics, Duration::from_secs(300)),
        ("chest fact 3600", 3600, 30, 300, 86_400, DutyKind::ChestRebin, Duration::from_secs(300)),
        ("chest fact 1", 1, 30, 300, 86_400, DutyKind::ChestRebin, Duration::from_secs(300)),
        ("root fact 3600", 3600, 30, 300, 86_400, DutyKind::RootRebuild, Duration::from_secs(300)),
        ("root fact 1", 1, 30, 300, 86_400, DutyKind::RootRebuild, Duration::from_secs(300)),
        ("anomaly fact 3600", 3600, 30, 300, 86_400, DutyKind::AnomalySweep, Duration::from_secs(86_400)),
        ("anomaly fact 1", 1, 30, 300, 86_400, DutyKind::AnomalySweep, Duration::from_secs(86_400)),
        ("anomaly fact 1 fast 1", 1, 1, 300, 86_400, DutyKind::AnomalySweep, Duration::from_secs(86_400)),
        ("subject slow 1", 3600, 30, 1, 86_400, DutyKind::SubjectBackfill, Duration::from_secs(1)),
        ("lattice slow 1", 3600, 30, 1, 86_400, DutyKind::LatticeScore, Duration::from_secs(1)),
        ("wing slow 1", 3600, 30, 1, 86_400, DutyKind::WingLexicon, Duration::from_secs(1)),
        ("rooms slow 1", 3600, 30, 1, 86_400, DutyKind::RoomTopics, Duration::from_secs(1)),
        ("chest slow 1", 3600, 30, 1, 86_400, DutyKind::ChestRebin, Duration::from_secs(1)),
        ("root slow 1", 3600, 30, 1, 86_400, DutyKind::RootRebuild, Duration::from_secs(1)),
        ("root slow 45", 3600, 30, 45, 86_400, DutyKind::RootRebuild, Duration::from_secs(45)),
        ("subject slow 0 clamps", 3600, 30, 0, 86_400, DutyKind::SubjectBackfill, Duration::from_secs(1)),
        ("chest slow 0 clamps", 3600, 30, 0, 86_400, DutyKind::ChestRebin, Duration::from_secs(1)),
        ("lattice slow 45", 3600, 30, 45, 86_400, DutyKind::LatticeScore, Duration::from_secs(45)),
        ("anomaly 1", 3600, 30, 300, 1, DutyKind::AnomalySweep, Duration::from_secs(1)),
        ("anomaly 0 clamps", 3600, 30, 300, 0, DutyKind::AnomalySweep, Duration::from_secs(1)),
        ("anomaly 7", 3600, 30, 300, 7, DutyKind::AnomalySweep, Duration::from_secs(7)),
        ("fact with slow and anomaly 1", 3600, 30, 1, 1, DutyKind::FactExtraction, Duration::from_secs(3600)),
        ("span with slow and anomaly 1", 3600, 30, 1, 1, DutyKind::SpanEncode, Duration::from_secs(30)),
    ];
    for (name, fact, fast, slow, anomaly, kind, expected) in rows {
        assert_eq!(DutySchedule::new(fact, fast, slow, anomaly).period(kind), expected, "row {name}");
    }
}

#[test]
fn duty_schedule_product_periods() {
    assert_eq!(DutySchedule::PRODUCT_SLOW_DUTY_SECS, 300);
    assert_eq!(DutySchedule::PRODUCT_ANOMALY_SWEEP_SECS, 86_400);
}
