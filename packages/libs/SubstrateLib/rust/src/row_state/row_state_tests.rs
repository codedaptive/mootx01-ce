// codechi:test rit
use super::*;
use std::collections::HashMap;
use super::transitions::transitions;

fn fields_with_state(state_raw: u64, trust_raw: u64, sens_raw: u64) -> BitmapFields {
    // Cookbook §2.3 packing: state bits 0-5, sensitivity bits 6-11,
    // exportability bits 12-17, trust bits 18-23.
    let adj = state_raw | (sens_raw << 6) | (trust_raw << 18);
    BitmapFields { adjective: adj, operational: 0, provenance: 0 }
}

#[test]
fn pending_to_active_via_observe() {
    let next = transition(RowState::Pending, RowVerb::Observe);
    assert_eq!(next, Some(RowState::Active));
}

#[test]
fn accepted_cannot_be_tombstoned() {
    // S-3: enforced by absence from the § 9 lifecycle transition table.
    let next = transition(RowState::Accepted, RowVerb::Tombstone);
    assert_eq!(next, None);
}

#[test]
fn accepted_requires_canonical_trust() {
    // S-1: accepted with trust = verbatim (raw 0) must fail.
    // §2.3 raw values: accepted=3, trust.verbatim=0, trust.canonical=3.
    let fields = fields_with_state(RowState::Accepted as u64, 0, 0);
    let r = check_forbidden_combinations(RowState::Accepted, fields);
    assert!(r.is_err());

    // Same row with trust = canonical (raw 3) must pass.
    let fields_ok = fields_with_state(RowState::Accepted as u64, 3, 0);
    let r_ok = check_forbidden_combinations(RowState::Accepted, fields_ok);
    assert!(r_ok.is_ok());
}

#[test]
fn accepted_refuses_trust_outside_canonical_to_proposed() {
    // S-1 admits only canonical (3), derived (4) and proposed (5) on an
    // accepted row (SPEC § 5.2 S-1, cookbook § 2.3). Verbatim, observed and
    // imported (0-2) are below canonical; ambient (6) is declared but not
    // admitted; 7 and 63 are not declared trust raws at all.
    for trust in [0u64, 1, 2, 6, 7, 63] {
        let fields = fields_with_state(RowState::Accepted as u64, trust, 0);
        let r = check_forbidden_combinations(RowState::Accepted, fields);
        assert!(
            matches!(&r, Err(RowStateError::ViolatesInvariant(msg)) if msg.starts_with("S-1:")),
            "trust raw {trust}: expected an S-1 ViolatesInvariant, got {r:?}"
        );
    }
}

#[test]
fn accepted_allows_canonical_derived_and_proposed_trust() {
    // Control for accepted_refuses_trust_outside_canonical_to_proposed:
    // canonical (3), derived (4) and proposed (5) pass S-1 at sensitivity 0.
    for trust in 3u64..=5 {
        let fields = fields_with_state(RowState::Accepted as u64, trust, 0);
        let r = check_forbidden_combinations(RowState::Accepted, fields);
        assert!(r.is_ok(), "trust raw {trust}: expected Ok, got {r:?}");
    }
}

#[test]
fn tombstoned_preserves_bitmaps() {
    // Acceptance only: this asserts the gate admits non-zero metadata on a
    // tombstoned row, because cookbook § 9.5 sets no invariant on its flag
    // bits. It does not check that bitmaps persist through tombstone; this
    // gate does not own persistence.
    let with_metadata = BitmapFields { adjective: 1, operational: 0, provenance: 0 };
    let r = check_forbidden_combinations(RowState::Tombstoned, with_metadata);
    assert!(r.is_ok(), "tombstoned state must admit non-zero adjective metadata");

    let clean = BitmapFields { adjective: 0, operational: 0, provenance: 0xCAFE };
    let r_ok = check_forbidden_combinations(RowState::Tombstoned, clean);
    assert!(r_ok.is_ok());
}

#[test]
fn mutate_active_stays_active() {
    let next = transition(RowState::Active, RowVerb::Mutate);
    assert_eq!(next, Some(RowState::Active));
}

#[test]
fn decayed_can_revive_on_observe() {
    let next = transition(RowState::Decayed, RowVerb::Observe);
    assert_eq!(next, Some(RowState::Active));
}

#[test]
fn all_cluster_b_states_revive_on_observe() {
    // revive surface (cookbook §9.3): every Cluster-B historical state
    // restores to Active via Observe. Superseded is admitted here; the
    // lineage-conflict rule is enforced at LocusKit's revive guard.
    for from in [
        RowState::Decayed,
        RowState::Withdrawn,
        RowState::Expired,
        RowState::Superseded,
    ] {
        assert_eq!(
            transition(from, RowVerb::Observe),
            Some(RowState::Active),
            "{from:?} should revive to Active via Observe"
        );
    }
}

#[test]
fn terminal_cluster_c_states_do_not_revive() {
    // Rejected/Tombstoned have no Observe→Active edge; revive is refused
    // at the automaton (LocusKit's guard names the domain rule on top).
    assert_eq!(transition(RowState::Rejected, RowVerb::Observe), None);
    assert_eq!(transition(RowState::Tombstoned, RowVerb::Observe), None);
    // Accepted is live audit-grade, not historical — no revive edge.
    assert_eq!(transition(RowState::Accepted, RowVerb::Observe), None);
}

#[test]
fn validate_rejects_illegal_transitions() {
    let fields = BitmapFields { adjective: 0, operational: 0, provenance: 0 };
    // Pending --Promote--> is illegal (must Observe first).
    let r = validate(RowState::Pending, RowVerb::Promote, fields);
    assert!(matches!(r, Err(RowStateError::IllegalTransition(_, _))));
}


// ---- contested → superseded ----

#[test]
fn contested_can_be_superseded() {
    // §9 lifecycle table: Contested --Supersede--> Superseded (cookbook § 9.3: δ(contested, mutate.supersede)).
    // The §10 verb table already admits (contested, "supersede") in verbs/can_transition.rs.
    let fields = BitmapFields { adjective: 0, operational: 0, provenance: 0 };
    assert_eq!(transition(RowState::Contested, RowVerb::Supersede), Some(RowState::Superseded));
    assert_eq!(validate(RowState::Contested, RowVerb::Supersede, fields), Ok(RowState::Superseded));
}

#[test]
fn pending_cannot_be_superseded() {
    // The lifecycle table admits Supersede from Active, Accepted and Contested
    // only. Pending gains no supersede edge; this test guards against one
    // being added. validate refuses the verb before any field check runs.
    let fields = BitmapFields { adjective: 0, operational: 0, provenance: 0 };
    assert_eq!(transition(RowState::Pending, RowVerb::Supersede), None);
    let r = validate(RowState::Pending, RowVerb::Supersede, fields);
    assert_eq!(r, Err(RowStateError::IllegalTransition(RowState::Pending, RowVerb::Supersede)));
}


// ---- mutate self-loops across the active cluster ----
//
// LOCUSKIT_SPEC refresh updates an active-cluster row (raws 0-3) in place
// with one mutate audit event, so Mutate leaves Pending, Contested and
// Accepted where they are, as it leaves Active.

#[test]
fn pending_mutate_stays_pending() {
    let fields = fields_with_state(RowState::Pending as u64, 0, 0);
    assert_eq!(transition(RowState::Pending, RowVerb::Mutate), Some(RowState::Pending));
    assert_eq!(validate(RowState::Pending, RowVerb::Mutate, fields), Ok(RowState::Pending));
}

#[test]
fn contested_mutate_stays_contested() {
    let fields = fields_with_state(RowState::Contested as u64, 0, 0);
    assert_eq!(transition(RowState::Contested, RowVerb::Mutate), Some(RowState::Contested));
    assert_eq!(validate(RowState::Contested, RowVerb::Mutate, fields), Ok(RowState::Contested));
}

#[test]
fn accepted_mutate_stays_accepted() {
    let fields = fields_with_state(RowState::Accepted as u64, 3, 0);
    assert_eq!(transition(RowState::Accepted, RowVerb::Mutate), Some(RowState::Accepted));
    assert_eq!(validate(RowState::Accepted, RowVerb::Mutate, fields), Ok(RowState::Accepted));
    // The self-loop still runs the forbidden-combination check: a mutate
    // that drops an accepted row below canonical trust is refused.
    let below = fields_with_state(RowState::Accepted as u64, 0, 0);
    assert_eq!(
        validate(RowState::Accepted, RowVerb::Mutate, below),
        Err(RowStateError::ViolatesInvariant("S-1: accepted row must have trust canonical, derived or proposed"))
    );
}

#[test]
fn accepted_restricted_sensitivity_refusal_text() {
    // S-4 vector: accepted + sensitivity restricted (32) with canonical trust (3).
    // S-1 passes at trust 3, so S-4 is the only rule that fires. Pins the full
    // refusal payload (SPEC § 5.2), which both ports emit byte for byte.
    assert_eq!(
        validate(RowState::Accepted, RowVerb::Mutate, fields_with_state(RowState::Accepted as u64, 3, 32)),
        Err(RowStateError::ViolatesInvariant("S-4: accepted row must have sensitivity <= elevated"))
    );
}

// ---- edges out of Accepted ----

/// Every row state and every lifecycle verb. Kept in the test: the enums
/// carry no list of their variants, so the counts below fail loudly when a
/// variant is added and these arrays are not.
const ALL_STATES: [RowState; 10] = [
    RowState::Active, RowState::Pending, RowState::Contested, RowState::Accepted,
    RowState::Superseded, RowState::Decayed, RowState::Withdrawn, RowState::Expired,
    RowState::Rejected, RowState::Tombstoned,
];
const ALL_VERBS: [RowVerb; 12] = [
    RowVerb::Capture, RowVerb::Observe, RowVerb::Mutate, RowVerb::Retract, RowVerb::Promote,
    RowVerb::Reject, RowVerb::Supersede, RowVerb::Decay, RowVerb::Expire, RowVerb::Contest,
    RowVerb::ResolveContest, RowVerb::Tombstone,
];

/// The four cookbook §9.3 edges out of Accepted in the §9 vocabulary, with
/// the §10 verb-table string that carries each (`withdraw` is the §10 name
/// of `Retract`).
const ACCEPTED_EDGES: [(RowVerb, RowState, &str); 4] = [
    (RowVerb::Contest, RowState::Contested, "contest"),
    (RowVerb::Supersede, RowState::Superseded, "supersede"),
    (RowVerb::Retract, RowState::Withdrawn, "withdraw"),
    (RowVerb::Decay, RowState::Decayed, "decay"),
];

#[test]
fn accepted_edges_match_the_verb_table() {
    for (verb, next, verb_table_verb) in ACCEPTED_EDGES {
        assert_eq!(transition(RowState::Accepted, verb), Some(next), "{verb:?}");
        assert!(crate::verbs::can_transition(RowState::Accepted, next, verb_table_verb),
            "the verb table carries Accepted --{verb_table_verb}--> {next:?}");
        // The gate's check: an Accepted row at canonical trust moves along the edge.
        let fields = fields_with_state(next as u64, 3, 0);
        assert_eq!(validate(RowState::Accepted, verb, fields), Ok(next));
    }
}

#[test]
fn accepted_refuses_what_the_verb_table_refuses() {
    // Mutate is the Accepted self-loop (accepted_mutate_stays_accepted), not a
    // state move, so the §10 verb table has nothing to refuse for it.
    for verb in ALL_VERBS {
        if verb == RowVerb::Mutate || ACCEPTED_EDGES.iter().any(|(edge, _, _)| *edge == verb) {
            continue;
        }
        assert_eq!(transition(RowState::Accepted, verb), None, "Accepted --{verb:?}--> is illegal");
    }
    assert!(!crate::verbs::can_transition(RowState::Accepted, RowState::Tombstoned, "expunge"), "S-3");
    assert!(!crate::verbs::can_transition(RowState::Accepted, RowState::Active, "confirm"));
    assert!(!crate::verbs::can_transition(RowState::Accepted, RowState::Rejected, "reject"));
    assert!(!crate::verbs::can_transition(RowState::Accepted, RowState::Expired, "expire"));
}

#[test]
fn accepted_to_contested_still_checks_i22() {
    // sensitivity=secret(48) bits 6-11, exportability=public(32) bits 12-17.
    let adj = RowState::Contested as u64 | (48 << 6) | (32 << 12);
    let fields = BitmapFields { adjective: adj, operational: 0, provenance: 0 };
    let r = validate(RowState::Accepted, RowVerb::Contest, fields);
    assert!(matches!(r, Err(RowStateError::ViolatesInvariant(_))), "expected I-22 violation");
}

#[test]
fn s3_bars_only_the_direct_edge() {
    // The table bars only the direct edge: contested and withdrawn reach
    // tombstoned, which a drawer that was never accepted needs. The row
    // itself is protected one layer up: LocusKit `expunge_gated` refuses
    // any drawer that was ever accepted.
    assert_eq!(transition(RowState::Accepted, RowVerb::Tombstone), None);
    for exit in [RowVerb::Contest, RowVerb::Retract] {
        let middle = transition(RowState::Accepted, exit).expect("an exit out of Accepted");
        assert_eq!(transition(middle, RowVerb::Tombstone), Some(RowState::Tombstoned), "{exit:?} then Tombstone");
    }
}

/// Pins the whole lifecycle table: every edge, and no other. The
/// (Accepted, Contest) edge carries the privacy tightening of a fact whose
/// source tightens (LocusKit `fact_source_regrade::demoted`); without it,
/// every source tightening that reaches an accepted fact is refused.
#[test]
fn whole_table_is_pinned() {
    use RowState::*;
    use RowVerb::*;
    let expected: HashMap<TransitionKey, RowState> = [
        (Pending, Mutate, Pending), (Pending, Observe, Active), (Pending, Reject, Rejected), (Pending, Retract, Withdrawn),
        (Pending, Expire, Expired), (Pending, Contest, Contested), (Pending, Tombstone, Tombstoned),
        (Active, Mutate, Active), (Active, Promote, Accepted), (Active, Retract, Withdrawn),
        (Active, Supersede, Superseded), (Active, Decay, Decayed), (Active, Expire, Expired),
        (Active, Contest, Contested), (Active, Tombstone, Tombstoned),
        (Contested, Mutate, Contested), (Contested, ResolveContest, Active),
        (Contested, Reject, Rejected),
        (Contested, Supersede, Superseded),
        (Contested, Retract, Withdrawn), (Contested, Tombstone, Tombstoned),
        (Accepted, Mutate, Accepted), (Accepted, Contest, Contested),
        (Accepted, Supersede, Superseded),
        (Accepted, Retract, Withdrawn), (Accepted, Decay, Decayed),
        (Decayed, Observe, Active), (Decayed, Expire, Expired), (Decayed, Tombstone, Tombstoned),
        (Superseded, Observe, Active), (Superseded, Tombstone, Tombstoned),
        (Withdrawn, Observe, Active), (Withdrawn, Tombstone, Tombstoned),
        (Expired, Observe, Active), (Expired, Tombstone, Tombstoned),
        (Rejected, Tombstone, Tombstoned),
    ]
    .into_iter()
    .map(|(from, verb, to)| (TransitionKey::new(from, verb), to))
    .collect();
    // 36 edges: a Mutate self-loop on each of the four Cluster-A states,
    // and 32 state moves.
    assert_eq!(expected.len(), 36);
    assert_eq!(transitions().len(), expected.len());
    for state in ALL_STATES {
        for verb in ALL_VERBS {
            assert_eq!(transition(state, verb), expected.get(&TransitionKey::new(state, verb)).copied(),
                "{state:?} --{verb:?}-->");
        }
    }
}

// S-16; SUBSTRATELIB_SPEC § 5.2 (the § 10 verb table): a rejected row
// reaches only tombstoned, so confirm is refused and expunge admitted.
#[test]
fn rejected_admits_only_expunge_in_the_verb_table() {
    assert!(!crate::verbs::can_transition(RowState::Rejected, RowState::Accepted, "confirm"));
    assert!(crate::verbs::can_transition(RowState::Rejected, RowState::Tombstoned, "expunge"));
}

// Cookbook § 9.3: δ(contested, expunge) = tombstoned, so the § 10 verb table
// admits that edge. S-3 keeps the same edge closed for an accepted row, which
// is never expunged while it is accepted.
#[test]
fn contested_expunge_reaches_tombstoned() {
    assert!(
        crate::verbs::can_transition(RowState::Contested, RowState::Tombstoned, "expunge"),
        "cookbook § 9.3: δ(contested, expunge) = tombstoned"
    );
    assert!(
        !crate::verbs::can_transition(RowState::Accepted, RowState::Tombstoned, "expunge"),
        "S-3: an accepted row is not expunged while it is accepted"
    );
}

#[test]
fn s2_withdrawn_must_encode_its_state() {
    assert_eq!(check_forbidden_combinations(RowState::Withdrawn, fields_with_state(0, 0, 0)),
        Err(RowStateError::ViolatesInvariant("S-2: withdrawn state must encode state=18")));
    assert_eq!(check_forbidden_combinations(RowState::Withdrawn, fields_with_state(18, 0, 0)), Ok(()));
}

#[test]
fn s2_rejected_must_encode_its_state() {
    assert_eq!(check_forbidden_combinations(RowState::Rejected, fields_with_state(0, 0, 0)),
        Err(RowStateError::ViolatesInvariant("S-2: rejected state must encode state=32")));
    assert_eq!(check_forbidden_combinations(RowState::Rejected, fields_with_state(32, 0, 0)), Ok(()));
}
