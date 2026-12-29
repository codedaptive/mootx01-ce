// codechi:test zit
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::scratch::ScratchDir;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::frames::TunnelCaptureFrame;
use locus_kit::status_counts::TunnelStateCounts;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};

const NOW: i64 = 1_700_000_000;

fn generic_count<S: DrawerStore>(store: &S) -> TunnelStateCounts {
    store.count_tunnel_states().unwrap()
}

#[test]
fn counts_all_tunnel_states_including_tombstones_and_undeclared_lifecycles() {
    let scratch = ScratchDir::new("tunnel-state-counts");
    let store = Arc::new(SqliteDrawerStore::from_path(&scratch.file("estate.db"), NOW, None, 5.0).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();
    let rows = store.storage().unwrap().row_store();
    for (bitmap, count, tombstone) in [
        (8200, 1, true), (16384, 2, false), (32768, 3, false),
        (8, 3, false), (16, 5, false), (24, 2, false),
        (32, 1, false), (40, 1, false), (48, 1, false),
        (56, 1, false), (0, 1, false),
    ] {
        for _ in 0..count {
            let frame = TunnelCaptureFrame::new("wing_a", "room_1", "wing_b", "room_2", "links", "owner");
            let tunnel = estate.capture_tunnel(frame, NOW).unwrap();
            let predicate = StoragePredicate::Eq(Column::new("tunnels", "id"), TypedValue::Text(tunnel.id));
            let mut values = BTreeMap::from([("operationalBitmap".to_owned(), TypedValue::Bitmap(bitmap))]);
            if tombstone {
                values.insert("tombstonedAt".to_owned(), TypedValue::Timestamp(NOW + 1));
            }
            assert_eq!(rows.update("tunnels", values, &predicate).unwrap(), 1);
        }
    }
    let expected = TunnelStateCounts {
        retired: 1, endorsed: 2, contested: 3, proposed: 4, superseded: 5, withdrawn: 6,
    };
    assert_eq!(estate.count_tunnel_states().unwrap(), expected);
    assert_eq!(store.count_tunnel_states().unwrap(), expected);
    let erased: Arc<dyn DrawerStore> = store;
    assert_eq!(generic_count(&erased), expected);
}
