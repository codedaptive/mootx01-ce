// codechi:test zut
use genius_locus_kit::brain::duty_queue::DutyKind;

use super::DRAIN_SETTLE_ORDER;

#[test]
fn drain_settle_order_pays_roots_first_and_the_lattice_score_last() {
    let expected = [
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
    assert_eq!(DRAIN_SETTLE_ORDER, expected);
}
