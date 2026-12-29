// codechi:test rit
use aria_mcp::v2::memory_user_only_gate::{is_proposal, USER_ONLY_ACCEPT_MESSAGE, USER_ONLY_CONFIRM_MESSAGE};
use locus_kit::adjectives::{State, Trust};

#[test]
fn proposal_classification_covers_every_state_and_trust() {
    let trusts = [Trust::Verbatim, Trust::Observed, Trust::Imported, Trust::Canonical, Trust::Derived, Trust::Proposed, Trust::Ambient];
    let cases = [
        (State::Active,     [false, false, false, false, false, true,  false]),
        (State::Pending,    [true,  true,  true,  true,  true,  true,  true ]),
        (State::Contested,  [false, false, false, false, false, true,  false]),
        (State::Accepted,   [false, false, false, false, false, false, false]),
        (State::Superseded, [false, false, false, false, false, true,  false]),
        (State::Decayed,    [false, false, false, false, false, true,  false]),
        (State::Withdrawn,  [false, false, false, false, false, true,  false]),
        (State::Expired,    [false, false, false, false, false, true,  false]),
        (State::Rejected,   [false, false, false, false, false, true,  false]),
        (State::Tombstoned, [false, false, false, false, false, true,  false]),
    ];
    for (state, expected) in cases {
        for (trust, expected) in trusts.into_iter().zip(expected) {
            assert_eq!(is_proposal(state, trust), expected, "state {state:?}, trust {trust:?}");
        }
    }
}

#[test]
fn accept_refusal_message_is_stable() {
    assert_eq!(USER_ONLY_ACCEPT_MESSAGE, "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'.");
}

#[test]
fn confirm_refusal_message_is_stable() {
    assert_eq!(USER_ONLY_CONFIRM_MESSAGE, "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.");
}
