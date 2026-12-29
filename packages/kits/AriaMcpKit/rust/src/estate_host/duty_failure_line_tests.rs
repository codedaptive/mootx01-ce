use super::duty_failure_line::duty_failure_line;
use genius_locus_kit::brain::duty_queue::DutyKind;

#[test]
fn duty_failure_line_formats_and_redacts_error() {
    for (kind, error, secret, expected) in [
        (
            DutyKind::SpanEncode,
            "Storage(\"connect postgres://moot:s3cret@db.example/estate failed\")",
            Some("postgres://moot:s3cret@db.example/estate"),
            "AriaResident duty span-encode failed: Storage(\"connect [REDACTED] failed\")",
        ),
        (
            DutyKind::AnomalySweep,
            "auth failed for password s3cret",
            Some("postgres://moot:s3cret@db.example/estate"),
            "AriaResident duty anomaly-sweep failed: auth failed for password [REDACTED]",
        ),
        (
            DutyKind::FactExtraction,
            "estate busy",
            None,
            "AriaResident duty fact-extraction failed: estate busy",
        ),
    ] {
        assert_eq!(duty_failure_line(kind, error, secret), expected, "{kind:?}");
    }
}
