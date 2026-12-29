// codechi:test zit
//! The tunnel writers refuse undeclared access and secret with public, and write nothing.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use uuid::Uuid;

use super::support::*;

const REFUSED: [(i64, &str); 5] = [
    (8 << 6, "sensitivity"), (50 << 6, "sensitivity"), (7 << 18, "trust"), (63 << 18, "trust"),
    // Secret (48) with public exportability (32): I-22.
    (48 << 6 | 32 << 12, "I-22"),
];

#[test]
fn the_tunnel_writers_refuse_undeclared_access_and_secret_with_public_and_write_nothing() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    for (adjective, field) in REFUSED {
        let id = Uuid::new_v4().to_string();
        assert_refused(store.add_tunnel(&tunnel(&id, adjective)), adjective, field);
        assert!(store.get_tunnel(&id).unwrap().is_none(), "{adjective}: nothing written");
    }
    // A public tunnel to a secret drawer: the stamped tier makes the I-22 pair.
    let secret = drawer(&store, 48);
    let id = Uuid::new_v4().to_string();
    let mut public = tunnel(&id, 32 << 12);
    public.target_drawer_id = Some(secret);
    assert_refused(store.add_tunnel(&public), 32 << 12, "I-22");
    assert!(store.get_tunnel(&id).unwrap().is_none(), "public to secret: nothing written");

    // The consolidation restamp refuses the same values and keeps the stored one.
    store.add_tunnel(&tunnel("restamped", 16 << 6)).unwrap();
    for (adjective, field) in REFUSED {
        assert_refused(store.stamp_tunnel_adjective_bitmap("restamped", adjective), adjective, field);
        assert_eq!(store.get_tunnel("restamped").unwrap().unwrap().adjective_bitmap, 16 << 6, "{adjective}: kept");
    }
    store.stamp_tunnel_adjective_bitmap("restamped", 32 << 6).unwrap();
    assert_eq!(store.get_tunnel("restamped").unwrap().unwrap().adjective_bitmap, 32 << 6, "a tier is stamped");
}
