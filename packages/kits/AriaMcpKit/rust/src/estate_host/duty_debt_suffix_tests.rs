// codechi:test zut
use genius_locus_kit::brain::duty_census::DutyDebtStatus;
use genius_locus_kit::brain::duty_queue::DutyKind;
use super::duty_debt_suffix::duty_debt_suffix;
use super::duty_log_line::duty_log_line;

#[test]
fn duty_debt_suffix_rows() {
    let rows = [
        (5, 5, None, ""),
        (0, 0, None, ""),
        (13961, 0, Some("no encoder"), ", lane off: no encoder"),
        (10, 7, None, ", 7 payable"),
    ];
    for (owed, payable, stop_reason, expected) in rows {
        let status = DutyDebtStatus { owed, payable, stop_reason: stop_reason.map(str::to_owned) };
        assert_eq!(duty_debt_suffix(&status), expected, "{status:?}");
    }
    let status = DutyDebtStatus { owed: 13961, payable: 0, stop_reason: Some("no encoder".into()) };
    assert_eq!(
        format!("{}{}", duty_log_line(DutyKind::SpanEncode, 0, 0, 0, status.owed), duty_debt_suffix(&status)),
        "AriaResident duty span-encode: 0 paid, 0 refused, 0 skipped, 13961 remaining, lane off: no encoder"
    );
}
