// codechi:test rit
use aria_mcp::runtime::FactExtractionCycleError;

#[test]
fn drain_fact_settle_line_names_settled_closed_and_failed() {
    let mut uuid = [0u8; 16];
    uuid[15] = 0x2A;
    let rows: [(&str, Result<i64, FactExtractionCycleError>, &str, bool); 4] = [
        ("settled", Ok(4), "mootx01 drain: fact extraction — 4 source(s) settled", false),
        (
            "estate not open",
            Err(FactExtractionCycleError::EstateNotOpen { estate_uuid: uuid, step: "fact extraction cycle" }),
            "mootx01 drain: \u{2717} fact-extraction settle failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit \u{2014} run `mootx01 drain` to retry",
            true,
        ),
        (
            "failed",
            Err(FactExtractionCycleError::Failed("model refused".into())),
            "mootx01 drain warning: fact extraction settle error: model refused — continuing",
            false,
        ),
        (
            "counter exhausted",
            Err(FactExtractionCycleError::CounterExhausted),
            "mootx01 drain warning: fact extraction settle error: CounterExhausted — continuing",
            false,
        ),
    ];
    for (row, outcome, line, closed) in rows {
        assert_eq!(super::drain_fact_settle_line(outcome), (line.to_string(), closed), "row: {row}");
    }
}
