// codechi:test rit
use aria_mcp::dream_runner::{DreamDutyRefusal, DreamRunError, DreamRunResult};
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::GeniusLocusKitError;

/// Pins the runner's `Err` -> exit 1 mapping; Swift's counterpart is `run()` exiting 1 when the estate cannot be opened.
#[test]
fn dream_exit_code_fails_on_cycle_err() {
    let nothing_ran = DreamRunResult {
        cycle_ran: false,
        proposals_emitted: 0,
        candidates_considered: 0,
        dreamed_tunnel_pairs: 0,
        suppressed_duplicates: 0,
        theta_ran: false,
        theta_proposals_emitted: 0,
    };
    let cycle_ran = DreamRunResult { cycle_ran: true, ..nothing_ran };
    let rows = [
        ("cycle ran", Ok(cycle_ran), 0),
        ("nothing ran", Ok(nothing_ran), 0),
        ("estate open failed", Err(DreamRunError::EstateOpen("probe".into())), 1),
        ("after-open step failed", Err(DreamRunError::AfterOpen("probe".into())), 1),
        ("lock poisoned", Err(DreamRunError::CoordinatorLockPoisoned("probe".into())), 1),
        (
            "duty refused",
            Err(DreamRunError::DutyRefused(DreamDutyRefusal {
                kind: DutyKind::SpanEncode,
                error: GeniusLocusKitError::CounterExhausted,
            })),
            1,
        ),
    ];
    for (row, result, expected) in rows {
        assert_eq!(super::dream_exit_code(&result), expected, "row: {row}");
    }
}
