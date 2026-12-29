// codechi:test zit
use super::super::*;
use super::support::*;

// ── data-retention decision matrix ──────────────────────────────────
// The prompt/flag matrix is the safety contract: every branch that can
// destroy data must be reachable only through an explicit human 'yes'
// or the --purge --yes automation pair.

#[test]
fn non_interactive_without_purge_leaves_data() {
    let d = decide_data_removal(false, false, false, never_called, never_called);
    assert!(matches!(d, DataDecision::Leave(_)));
}

#[test]
fn non_interactive_yes_alone_still_leaves_data() {
    // --yes alone never touches data; automation relying on
    // that contract must not start losing estates.
    let d = decide_data_removal(false, true, false, never_called, never_called);
    assert!(matches!(d, DataDecision::Leave(_)));
}

#[test]
fn purge_yes_trashes_without_prompting() {
    let d = decide_data_removal(true, true, false, never_called, never_called);
    assert_eq!(d, DataDecision::Trash);
}

#[test]
fn purge_without_yes_non_interactive_leaves_data() {
    let d = decide_data_removal(true, false, false, never_called, never_called);
    assert!(matches!(d, DataDecision::Leave(_)));
}

#[test]
fn interactive_offer_declined_leaves_data() {
    let d = decide_data_removal(false, false, true, || false, never_called);
    assert!(matches!(d, DataDecision::Leave(_)));
}

#[test]
fn interactive_offer_accepted_still_requires_typed_yes() {
    let d = decide_data_removal(false, false, true, || true, || false);
    assert_eq!(d, DataDecision::Aborted);
}

#[test]
fn interactive_offer_and_confirm_trashes() {
    let d = decide_data_removal(false, false, true, || true, || true);
    assert_eq!(d, DataDecision::Trash);
}

#[test]
fn purge_interactive_skips_offer_but_confirms() {
    let d = decide_data_removal(true, false, true, never_called, || true);
    assert_eq!(d, DataDecision::Trash);
}

#[test]
fn yes_without_purge_interactive_leaves_data_without_offer() {
    let d = decide_data_removal(false, true, true, never_called, never_called);
    assert_eq!(
        d,
        DataDecision::Leave(
            "estate data left in place (--yes without --purge; pass --purge --yes to remove)"
        )
    );
}
