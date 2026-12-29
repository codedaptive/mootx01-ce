// codechi:test rit
//! Proves audited tunnel forwarding to the wrapped core (LOCUSKIT_SPEC
//! § DRAWER_STORE_FORWARDING). The public constructor opens PostgresStorage;
//! this seam builds the same newtype over an in-memory core instead.

use std::sync::Arc;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::row_key_derivation::deterministic_row_key;
use uuid::Uuid;

use super::PostgresDrawerStore;
use crate::drawer_store::DrawerStore;
use crate::drawer_store_inmemory::DrawerStoreCore;
use crate::tunnel::Tunnel;

const NOW: i64 = 1_700_000_000_000;

fn store() -> PostgresDrawerStore {
    PostgresDrawerStore(
        DrawerStoreCore::open_over(
            Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
            NOW,
            None,
            false,
        )
        .unwrap(),
    )
}

fn tunnel(id: &str) -> Tunnel {
    Tunnel::new(
        id.to_string(),
        "Wing".into(),
        "Room".into(),
        "Wing".into(),
        "Room".into(),
        format!("edge-{id}"),
        "filer".into(),
        NOW,
    )
}

fn audit_verbs(store: &PostgresDrawerStore, id: &str) -> Vec<String> {
    store.0.storage().unwrap().audit_log()
        .events_for_row(deterministic_row_key(id)).unwrap()
        .into_iter().map(|event| event.verb).collect()
}

#[test]
fn add_tunnel_audited_reaches_the_wrapped_core() {
    let store = store();
    let id = Uuid::new_v4().to_string();
    let returned = <PostgresDrawerStore as DrawerStore>::add_tunnel_audited(
        &store, &tunnel(&id), "filer", NOW,
    ).unwrap_or_else(|error| panic!("add_tunnel_audited failed: {error:?}"));

    assert_eq!(store.0.get_tunnel(&id).unwrap(), Some(returned));
    assert_eq!(audit_verbs(&store, &id), ["capture"]);
}

#[test]
fn unretire_tunnel_audited_reaches_the_wrapped_core() {
    let store = store();
    let id = Uuid::new_v4().to_string();
    store.0.add_tunnel_audited(&tunnel(&id), "filer", NOW).unwrap();
    store.0.retire_tunnel(&id, "filer", NOW).unwrap();
    assert_ne!(
        store.0.get_tunnel(&id).unwrap().unwrap().operational_bitmap & Tunnel::IS_RETIRED_BIT,
        0,
    );

    let returned = <PostgresDrawerStore as DrawerStore>::unretire_tunnel_audited(
        &store, &id, "filer", NOW,
    ).unwrap_or_else(|error| panic!("unretire_tunnel_audited failed: {error:?}"));

    assert_eq!(returned.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0);
    assert_eq!(
        store.0.get_tunnel(&id).unwrap().unwrap().operational_bitmap & Tunnel::IS_RETIRED_BIT,
        0,
    );
    assert_eq!(audit_verbs(&store, &id), ["capture", "mutate"]);
}
