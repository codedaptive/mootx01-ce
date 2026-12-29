// codechi:test zut
use super::*;

#[test]
fn outcome_lines_match_the_contract() {
    assert_eq!(FILE_NAME, "THIRD_PARTY_MODEL_NOTICES.txt");
    for (name, outcome, expected) in [
        ("placed", PayloadFileOutcome::Placed, "✓ THIRD_PARTY_MODEL_NOTICES.txt: placed from the release payload"),
        ("unchanged", PayloadFileOutcome::Unchanged, "✓ THIRD_PARTY_MODEL_NOTICES.txt: already in place"),
        ("missing", PayloadFileOutcome::Missing, "! THIRD_PARTY_MODEL_NOTICES.txt: not placed, no release payload carries it (the model release assets do not)"),
        ("failed", PayloadFileOutcome::Failed { reason: "disk error".into() }, "✗ THIRD_PARTY_MODEL_NOTICES.txt: not placed, disk error"),
    ] {
        assert_eq!(outcome.line(FILE_NAME, MISSING_DETAIL), expected, "{name}");
    }
}
