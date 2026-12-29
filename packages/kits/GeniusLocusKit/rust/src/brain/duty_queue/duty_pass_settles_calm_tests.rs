// codechi:test zut
use super::duty_pass_requeues::duty_pass_requeues;
use super::duty_pass_settles_calm::duty_pass_settles_calm;
use super::DutyKind;

#[test]
fn duty_pass_settles_calm_rows() {
    let rows: [(&str, usize, usize, bool, bool, bool); 6] = [
        ("a pass that paid settles", 1, 1, false, false, true),
        ("a pass that paid nothing on a free gate settles", 1, 0, false, false, true),
        ("a pass that gave way to a foreground call and paid nothing does not settle", 1, 0, true, false, false),
        ("a pass that paid and then met a busy gate settles", 1, 1, true, false, true),
        ("a pass thrown away does not settle", 1, 0, false, true, false),
        ("a drain that ran no jobs does not settle", 0, 0, false, false, false),
    ];
    for (name, jobs_run, units_paid, yielded, gave_way, expected) in rows {
        assert_eq!(duty_pass_settles_calm(jobs_run, units_paid, yielded, gave_way), expected, "{name}");
    }
}

#[test]
fn duty_pass_requeues_rows() {
    let rows: [(DutyKind, usize, bool, usize, bool, bool, bool); 12] = [
        (DutyKind::SpanEncode, 0, false, 5, false, true, false),
        (DutyKind::SpanEncode, 1, true, 5, false, false, true),
        (DutyKind::SpanEncode, 1, true, 0, false, false, false),
        (DutyKind::SpanEncode, 1, false, 5, false, false, false),
        (DutyKind::SpanEncode, 1, true, 5, true, false, false),
        (DutyKind::SpanEncode, 1, false, 5, true, true, true),
        (DutyKind::SpanEncode, 1, true, 0, false, true, true),
        (DutyKind::RootRebuild, 1, false, 1, true, true, false),
        (DutyKind::RootRebuild, 1, false, 1, false, true, false),
        (DutyKind::RoomTopics, 1, true, 3, true, true, true),
        (DutyKind::RoomTopics, 1, false, 3, true, true, false),
        (DutyKind::RetrainBasis, 1, true, 5, false, true, false),
    ];
    for (row, (kind, jobs_run, advanced, remaining, yielded, gave_way, expected)) in rows.into_iter().enumerate() {
        assert_eq!(duty_pass_requeues(kind, jobs_run, advanced, remaining, yielded, gave_way), expected, "row {row}: {kind:?}");
    }
}
