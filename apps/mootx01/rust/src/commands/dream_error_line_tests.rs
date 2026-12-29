// codechi:test rit
use aria_mcp::dream_runner::{DreamDutyRefusal, DreamRunError};
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

/// Rust twin of Swift `DreamDutyRefusalTests.refusalExitsFailureWithMessage` (its message half): a refused duty
/// stamp prints as itself, a closed estate prints Swift's closed-estate line naming the step that met it, a failed
/// estate open or a failed after-open step prints Swift's fatal open/wiring line (DreamCommand.swift), and every
/// other Err prints as a cycle error.
#[test]
fn dream_error_line_prints_refusal_closed_estate_open_wiring_or_cycle_error() {
    let refused = |kind| DreamRunError::DutyRefused(DreamDutyRefusal { kind, error: GeniusLocusKitError::CounterExhausted });
    let mut uuid = [0u8; 16];
    uuid[15] = 0x2A;
    let closed = |step: &'static str| {
        (
            step,
            DreamRunError::EstateNotOpen { estate_uuid: uuid, step },
            format!(
                "mootx01 dream: \u{2717} {step} failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit \u{2014} run `mootx01 dream` to retry"
            ),
        )
    };
    let steps = [
        "dreaming cycle",
        "subject backfill",
        "span encode",
        "chest re-bin",
        "anomaly sweep",
        "wing-lexicon",
        "room-topics",
        "lattice score",
        "fact extraction cycle",
        "fact-extraction preference read",
    ];
    let rows = [
        (
            "span-encode refusal",
            refused(DutyKind::SpanEncode),
            "mootx01 dream: span-encode duty refused: HLC counter exhausted: the clock cannot mint a later stamp",
        ),
        (
            "lattice-score refusal",
            refused(DutyKind::LatticeScore),
            "mootx01 dream: lattice-score duty refused: HLC counter exhausted: the clock cannot mint a later stamp",
        ),
        (
            "estate open failed",
            DreamRunError::EstateOpen("probe".into()),
            "mootx01 dream fatal: estate open/wiring failed: probe",
        ),
        (
            "after-open step failed",
            DreamRunError::AfterOpen("probe".into()),
            "mootx01 dream fatal: estate open/wiring failed: probe",
        ),
        (
            "lattice scorer activation failed",
            DreamRunError::LatticeScorerActivation("probe".into()),
            "mootx01 dream: cycle error: dream: lattice scorer activation failed: probe",
        ),
    ];
    let rows = rows.map(|(row, error, expected)| (row, error, expected.to_string())).into_iter().chain(steps.map(closed));
    for (row, error, expected) in rows {
        assert_eq!(super::dream_error_line(&error), expected, "row: {row}");
    }
}
