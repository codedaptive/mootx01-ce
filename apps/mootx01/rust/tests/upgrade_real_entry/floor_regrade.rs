// codechi:test rit
//! The floor gate. The fact source re-grade repair marks, per field, the stored
//! whole floor of an old active fact whose source ID is empty or whose source
//! drawer is absent (LocusKit `fact_source_regrade::backfill_lax`): only bit 36
//! is added, the access and the stored floor stay as found, one re-grade event
//! is recorded per marked fact, and a second run writes nothing. A fact already
//! marked and a fact with a present source and a current floor are controls:
//! never written.
//!
//! Evidence boundary of the floor gate: the fixture facts' stored bitmaps, their
//! `regradeFromSource` audit events and the transcript counts. It does not
//! compare the database byte for byte: other estate steps in the same run (the
//! manifest refresh, the search projection) write rows the gate does not cover.

use locus_kit::kg_fact::KGFact;

use super::floor_fixture::{fact_state, seed_floor_fixture, FactState, MISSING_DRAWER};
use super::support::{create_plaintext_estate, describe, run, Scratch, ESTATE};

// The transcript lines are the binary crate's private code, spelled out here so
// a drift fails here.

/// The re-grade repair's transcript line when it wrote facts, with `{n}` the
/// count. Both ports print these bytes.
const REGRADED_LINE: &str = "  ✓ active-fact re-grade: {n} fact(s) re-graded: each raised to the stricter of its own access and its source's, its filed-access floor recorded, or, where its source is empty or absent, its stored whole floor kept and marked";

/// The re-grade repair's transcript line when it wrote none.
const NONE_REGRADED_LINE: &str = "  ✓ active, pending and contested facts: none laxer than their source, no floor to record";

/// The floor gate (see the module doc), through the real entry twice. Real
/// binary subprocesses (create, then two upgrades, each running every estate
/// step on the fixture); the gate needs the shipped sequence, not the step function alone.
#[test]
fn upgrade_real_entry_marks_sourceless_stored_whole_floors_once() {
    let s = Scratch::new();
    create_plaintext_estate(&s);
    let ids = seed_floor_fixture(&s);
    let before: Vec<FactState> = ids.iter().map(|id| fact_state(&s, id)).collect();
    assert_eq!(before[0].source, "", "setup: the empty-source fact");
    assert_eq!(before[1].source, MISSING_DRAWER, "setup: the absent-source fact");
    for state in &before {
        assert_eq!(state.regrade_events, 0, "setup: no re-grade yet");
        assert_ne!(state.operational & KGFact::ACCESS_FLOOR_RECORDED_FLAG, 0, "setup: a recorded floor");
    }

    // The stored state of both runs is asserted before either transcript, so a
    // wrong write fails on the state it left, not on the wording that reports it.
    let first = run(&s, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(first.status.success(), "the first upgrade succeeds:\n{}", describe(&first));
    let after: Vec<FactState> = ids.iter().map(|id| fact_state(&s, id)).collect();
    for marked in [0, 1] {
        assert_eq!(after[marked].operational, before[marked].operational | KGFact::ACCESS_FLOOR_PER_FIELD_FLAG,
            "{}: only bit 36 is added, the stored floor kept", ids[marked]);
        assert_eq!(after[marked].adjective, before[marked].adjective, "{}: the access is unchanged", ids[marked]);
        assert_eq!(after[marked].source, before[marked].source, "{}: the source id is unchanged", ids[marked]);
        assert_eq!(after[marked].regrade_events, 1, "{}: one re-grade event", ids[marked]);
    }
    for control in [2, 3] {
        assert_eq!(after[control], before[control], "{}: a control is never written", ids[control]);
    }

    let second = run(&s, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(second.status.success(), "the second upgrade succeeds:\n{}", describe(&second));
    let again: Vec<FactState> = ids.iter().map(|id| fact_state(&s, id)).collect();
    assert_eq!(again, after, "a second run writes nothing and records no event");

    assert!(String::from_utf8_lossy(&first.stdout).lines().any(|line| line == REGRADED_LINE.replace("{n}", "2")),
        "the transcript counts the two marked facts:\n{}", describe(&first));
    assert!(String::from_utf8_lossy(&second.stdout).lines().any(|line| line == NONE_REGRADED_LINE),
        "the second run re-grades nothing:\n{}", describe(&second));
}
