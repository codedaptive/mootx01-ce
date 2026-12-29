// codechi:test rit
//! Expunge leaves an S-3-refused sibling byte-identical.

use locus_kit::adjectives::{AdjectiveSensitivity, State, Trust};
use locus_kit::drawer_store::DrawerStore;
use substrate_lib::row_state::RowVerb;
use uuid::Uuid;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer};

/// S-3 refusal conformance: a lineage sibling that was ever
/// accepted (here: accepted now) is never tombstoned (LOCUSKIT_SPEC § S-3
/// protects the row), so it is left byte-identical — content verbatim,
/// representation columns intact, state unchanged. A refusal is not a
/// partial apply.
///
/// Scenario:
///   D1 — Trust=Canonical, promoted to Accepted. Representation columns
///        populated to confirm they SURVIVE the refusal untouched.
///   D2 — Active, same lineage. D1 is Accepted (g_state_cluster = 3 which
///        is NOT < 3), so implicit predecessor selection
///        (`DrawerStoreCore::find_active_predecessor_in`) skips it — D1 is
///        NOT superseded when D2 is added.
///   expunge_gated(D2) → D2 tombstoned; sibling loop processes D1 → S-3
///        refuses it (ever accepted) → D1 is preserved verbatim.
#[test]
fn expunge_s3_refused_sibling_left_byte_identical() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let lineage = Uuid::new_v4();

    // D1: Trust=Canonical (bits 18-23) so S-1 allows promote to Accepted.
    // Content-derived columns populated so their survival through the
    // S-3 refusal can be verified byte-identical below.
    let mut d1 = sample_drawer("d1-s3-refused-accepted", "w", "r", "accepted-sibling-content");
    d1.lineage_id = lineage;
    d1.adjective_bitmap = Trust::Canonical.raw_value() << 18;
    d1.ssc_facts = Some("kind: note, entity: sibling".to_string());
    d1.subject = Some("Accepted sibling".to_string());
    d1.subject_pipeline_version = Some("p1".to_string());
    d1.subject_at = Some(NOW);
    store.add_drawer(&d1, NOW).unwrap();
    // Promote D1: Active → Accepted. Trust=Canonical satisfies S-1.
    store
        .mutate_state(
            &d1.id,
            State::Accepted,
            RowVerb::Promote,
            "alice",
            None,
            NOW + 100,
        )
        .unwrap();

    // D2: Active state, same lineage.
    // D1 is Accepted (g_state_cluster = 3, NOT < 3) so implicit predecessor
    // selection (`find_active_predecessor_in`) skips D1 — D1 is NOT superseded.
    let mut d2 = sample_drawer("d2-s3-refused-head", "w", "r", "head-content");
    d2.lineage_id = lineage;
    store.add_drawer(&d2, NOW + 200).unwrap();

    // Confirm D1 is still Accepted (not superseded by the D2 add).
    let d1_mid = store.get_drawer(&d1.id).unwrap().unwrap();
    assert_eq!(
        d1_mid.adjective_bitmap & 0x3F,
        State::Accepted.raw_value(),
        "D1 must remain Accepted after D2 is added (Accepted is not an active predecessor)"
    );

    // Capture D1's full pre-expunge shape for byte-identity comparison.
    let d1_before = store.get_drawer(&d1.id).unwrap().unwrap();

    // Expunge D2. The sibling loop processes D1. S-3 refuses it (a drawer
    // that was ever accepted is never expunged). The refusal must leave D1
    // byte-identical: no content write, no state write, no
    // representation clear.
    store
        .expunge_gated(&d2.id, "test", None, NOW + 300, true, AdjectiveSensitivity::Secret, false)
        .unwrap();

    // D2 itself is scrubbed and tombstoned as before.
    let d2_after = store.get_drawer(&d2.id).unwrap().unwrap();
    assert_eq!(
        d2_after.adjective_bitmap & 0x3F,
        State::Tombstoned.raw_value(),
        "the expunge target itself must still be tombstoned"
    );
    assert_eq!(d2_after.content, "");

    let d1_after = store.get_drawer(&d1.id).unwrap().unwrap();
    // State unchanged — S-3 refused the sibling.
    assert_eq!(
        d1_after.adjective_bitmap & 0x3F,
        State::Accepted.raw_value(),
        "D1 state must remain Accepted after the S-3 refusal"
    );
    // Content survives verbatim: the refused sibling was not scrubbed. No
    // read-time overlay exists: an expunge scrubs the row in place and records
    // its id in `erasure_ledger`, and the inbound sync seam refuses a write to a
    // ledgered or tombstoned drawer (ERASED_DRAWER_WRITE_REFUSAL). This read does
    // not consult the ledger.
    assert_eq!(
        d1_after.content, "accepted-sibling-content",
        "S-3-refused sibling content must survive verbatim"
    );
    // Bitmaps unchanged.
    assert_eq!(
        d1_after.adjective_bitmap, d1_before.adjective_bitmap,
        "adjective bitmap must be untouched on refusal"
    );
    assert_eq!(
        d1_after.operational_bitmap, d1_before.operational_bitmap,
        "operational bitmap must be untouched on refusal"
    );
    // Content-derived columns intact.
    assert_eq!(
        d1_after.ssc_facts.as_deref(),
        Some("kind: note, entity: sibling"),
        "ssc_facts must survive the refusal"
    );
    assert_eq!(
        d1_after.subject.as_deref(),
        Some("Accepted sibling"),
        "subject must survive the refusal"
    );
    assert_eq!(
        d1_after.subject_pipeline_version.as_deref(),
        Some("p1"),
        "subject_pipeline_version must survive the refusal"
    );
    assert_eq!(d1_after.subject_at, Some(NOW), "subject_at must survive the refusal");
    assert!(
        d1_after.tombstoned_at.is_none(),
        "refused sibling must not be tombstone-stamped"
    );
}
