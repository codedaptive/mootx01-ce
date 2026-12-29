// codechi:test zit
//! The supersession cascade on `SqliteDrawerStore`.

use locus_kit::adjectives::State;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;

use super::support::{NOW, TempDb, open_sqlite, sample_drawer};

// ---------------------------------------------------------------------------
// § 3 — Supersession cascade (parity)
// ---------------------------------------------------------------------------

#[test]
fn supersession_cascade_flips_predecessor_state_and_files_tunnel() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let lineage = Uuid::new_v4();
    let mut prior = sample_drawer("11111111-1111-4111-8111-111111111111", "w", "k", "v1");
    prior.lineage_id = lineage;
    prior.filed_at = NOW;
    let mut next = sample_drawer("22222222-2222-4222-8222-222222222222", "w", "k", "v2");
    next.lineage_id = lineage;
    next.filed_at = NOW + 100;

    store.add_drawer(&prior, NOW).unwrap();
    store.add_drawer(&next, NOW + 100).unwrap();

    // Predecessor state nibble flipped to Superseded (raw 16).
    let p_back = store
        .get_drawer("11111111-1111-4111-8111-111111111111")
        .unwrap()
        .unwrap();
    assert_eq!(
        p_back.adjective_bitmap & 0x3F,
        State::Superseded.raw_value()
    );

    // Directional supersedes tunnel exists from new → prior.
    let tunnel = store
        .get_tunnel(&format!(
            "supersedes:{}:{}",
            "22222222-2222-4222-8222-222222222222", "11111111-1111-4111-8111-111111111111"
        ))
        .unwrap()
        .unwrap();
    assert_eq!(tunnel.kind, TunnelKind::Supersedes);
}
