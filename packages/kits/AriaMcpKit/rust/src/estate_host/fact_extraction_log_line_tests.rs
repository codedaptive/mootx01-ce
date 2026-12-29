// codechi:test zut
use genius_locus_kit::brain::duty_census::DutyDebtStatus;
use super::fact_extraction_log_line::fact_extraction_log_line;

#[test]
fn fact_extraction_log_line_rows() {
    let rows: [(i64, bool, Result<(usize, usize, Option<&str>), &str>, Option<&str>, Option<usize>); 13] = [
        (0, false, Ok((5, 5, None)), None, None),
        (0, true, Ok((5, 5, None)), Some("AriaResident duty fact-extraction: 0 paid, 0 refused, 0 skipped, 5 remaining"), Some(5)),
        (0, true, Ok((5, 5, None)), None, Some(5)),
        (2, true, Ok((5, 5, None)), Some("AriaResident duty fact-extraction: 2 paid, 0 refused, 0 skipped, 5 remaining"), Some(5)),
        (0, true, Ok((3, 3, None)), Some("AriaResident duty fact-extraction: 0 paid, 0 refused, 0 skipped, 3 remaining"), Some(3)),
        (0, false, Ok((7, 7, None)), None, Some(3)),
        (0, true, Ok((3, 3, None)), None, Some(3)),
        (0, false, Err("lock poisoned"), None, Some(3)),
        (0, true, Ok((4, 4, None)), Some("AriaResident duty fact-extraction: 0 paid, 0 refused, 0 skipped, 4 remaining"), Some(4)),
        (0, true, Err("lock poisoned"), Some("AriaResident duty fact-extraction failed: lock poisoned"), Some(4)),
        (0, true, Ok((4, 4, None)), None, Some(4)),
        (2, true, Ok((10, 7, None)), Some("AriaResident duty fact-extraction: 2 paid, 0 refused, 0 skipped, 10 remaining, 7 payable"), Some(10)),
        (0, true, Ok((9, 0, Some("no model"))), Some("AriaResident duty fact-extraction: 0 paid, 0 refused, 0 skipped, 9 remaining, lane off: no model"), Some(9)),
    ];

    let mut last = None;
    for (settled, enabled, debt, expected, expected_last) in rows {
        let mut reads = 0;
        let line = fact_extraction_log_line(settled, enabled, &mut last, None, || {
            reads += 1;
            debt.map(|(owed, payable, reason)| DutyDebtStatus { owed, payable, stop_reason: reason.map(str::to_owned) })
                .map_err(str::to_owned)
        });
        assert_eq!(line.as_deref(), expected, "row: {settled}, {enabled}, {debt:?}");
        assert_eq!(last, expected_last, "last after row: {settled}, {enabled}, {debt:?}");
        assert_eq!(reads, usize::from(enabled), "debt reads in row: {settled}, {enabled}, {debt:?}");
    }
}
