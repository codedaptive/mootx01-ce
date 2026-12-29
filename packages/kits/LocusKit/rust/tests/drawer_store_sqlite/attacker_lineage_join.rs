// codechi:test rit
//! An attacker's row joined to an accepted row's lineage cannot get that row scrubbed by expunge.

use std::sync::Arc;

use locus_kit::adjectives::{AdjectiveSensitivity, State, Trust};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use substrate_lib::row_state::RowVerb;
use uuid::Uuid;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer};

/// The reachability case, end to end: lineage membership is selected solely by
/// matching lineageID, and a capture accepts a caller-supplied lineage id
/// (VaultKit maps a vault note's frontmatter `moot_id` straight into
/// `CaptureFrame.lineage_id`). An attacker can therefore create their own row
/// inside a protected accepted row's lineage and then expunge it, walking the
/// shared lineage. The accepted row must survive byte-identical.
#[test]
fn attacker_lineage_join_cannot_scrub_accepted_row() {
    let db = TempDb::new();
    let store = Arc::new(open_sqlite(db.path()));
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();
    let lineage = Uuid::new_v4();

    // The protected row: added and promoted to accepted legitimately
    // (trust=canonical at bits 18-23 satisfies S-1).
    let mut protected = sample_drawer(
        "protected-accepted-row",
        "w",
        "r",
        "protected-audit-grade-content",
    );
    protected.lineage_id = lineage;
    protected.adjective_bitmap = Trust::Canonical.raw_value() << 18;
    store.add_drawer(&protected, NOW).unwrap();
    store
        .mutate_state(
            &protected.id,
            State::Accepted,
            RowVerb::Promote,
            "owner",
            None,
            NOW + 100,
        )
        .unwrap();
    let before = store.get_drawer(&protected.id).unwrap().unwrap();
    assert_eq!(before.adjective_bitmap & 0x3F, State::Accepted.raw_value());

    // The attacker's row: an ordinary capture that names the protected
    // row's lineage id — the moot_id path.
    let mut frame = CaptureFrame::new(
        "attacker-controlled note",
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("004"),
        "attacker",
        "test-v1",
    );
    frame.lineage_id = Some(lineage);
    let attacker_row = estate.capture(frame, NOW + 200).unwrap();

    // Expunging the attacker's own row walks the shared lineage.
    estate
        .expunge(&attacker_row.id, "attacker-initiated expunge", true, NOW + 300, true, AdjectiveSensitivity::Secret, false)
        .unwrap();

    // The attacker's row is gone…
    let attacker_after = store.get_drawer(&attacker_row.id).unwrap().unwrap();
    assert_eq!(
        attacker_after.adjective_bitmap & 0x3F,
        State::Tombstoned.raw_value()
    );
    assert_eq!(attacker_after.content, "");

    // …and the protected accepted row is byte-identical.
    let after = store.get_drawer(&protected.id).unwrap().unwrap();
    assert_eq!(
        after.content, "protected-audit-grade-content",
        "the protected accepted row must survive an attacker-initiated lineage expunge"
    );
    assert_eq!(after.adjective_bitmap & 0x3F, State::Accepted.raw_value());
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
    assert_eq!(after.operational_bitmap, before.operational_bitmap);
    assert!(after.tombstoned_at.is_none());
}
