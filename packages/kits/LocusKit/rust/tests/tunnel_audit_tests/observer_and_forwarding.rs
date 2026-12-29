// codechi:test zit
//! A failed finish rolls both verbs back; the audited verbs forward through every store.

use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::tunnel::Tunnel;
use crate::scratch::ScratchDir;
use super::support::{NOW, Backend, BACKENDS, Open, open, tunnel, tunnel_row, audit_of, audit_total, retired_tunnel, install_observer};

/// A finish that fails rolls back both verbs on both backends: the insert leaves no row
/// and no event, and the unretire leaves the row and the event log as they were.
#[test]
fn observer_finish_failure_rolls_back() {
    for backend in BACKENDS {
        let open = open(backend);
        install_observer(open.store.as_ref(), true);
        let total = audit_total(open.store.as_ref());
        assert!(
            open.store.add_tunnel_audited(&tunnel("obs-insert"), "filer-a", NOW + 1).is_err(),
            "{backend:?}: a refused finish fails the insert"
        );
        assert!(open.store.get_tunnel("obs-insert").unwrap().is_none(), "{backend:?}: no row");
        assert!(audit_of(open.store.as_ref(), "obs-insert").is_empty(), "{backend:?}: no event");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: log unchanged");

        let open = open_with_retired(backend, "obs-retire");
        let row = tunnel_row(open.store.as_ref(), "obs-retire");
        let total = audit_total(open.store.as_ref());
        install_observer(open.store.as_ref(), true);
        assert!(
            open.store.unretire_tunnel_audited("obs-retire", "reviewer", NOW + 2).is_err(),
            "{backend:?}: a refused finish fails the unretire"
        );
        assert_eq!(tunnel_row(open.store.as_ref(), "obs-retire"), row, "{backend:?}: row unchanged");
        assert_eq!(audit_total(open.store.as_ref()), total, "{backend:?}: log unchanged");
    }
}

/// Opens a native store on `backend` holding one retired tunnel `id`.
fn open_with_retired(backend: Backend, id: &str) -> Open {
    let open = open(backend);
    retired_tunnel(open.store.as_ref(), id);
    open
}

/// Insert, retire with the unaudited write, then unretire through the audited verb,
/// reading the audit verbs back for the store routes exercised below.
fn forward_roundtrip(store: &dyn DrawerStore, label: &str) {
    let id = format!("fwd-{label}");
    store
        .add_tunnel_audited(&tunnel(&id), "fwd", NOW + 1)
        .unwrap_or_else(|e| panic!("{label}: insert refused: {e:?}"));
    store.retire_tunnel(&id, "omega", NOW + 2).unwrap();
    let restored = store
        .unretire_tunnel_audited(&id, "fwd", NOW + 3)
        .unwrap_or_else(|e| panic!("{label}: unretire refused: {e:?}"));
    assert_eq!(restored.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0, "{label}: bit 13 cleared");
    let verbs: Vec<String> = audit_of(store, &id).into_iter().map(|e| e.verb).collect();
    assert_eq!(verbs, ["capture", "mutate"], "{label}: both audited verbs reached the store");
}

/// Exercises audited calls through InMemory and SQLite stores, an
/// `Arc<dyn DrawerStore>`, and `Estate`. PostgreSQL forwarding is not exercised
/// here. The fn-pointer lines pin method signatures and also compile for inherited
/// defaults, so they do not show forwarding.
#[test]
fn forwarding() {
    let memory = InMemoryDrawerStore::new(NOW, None).unwrap();
    forward_roundtrip(&memory, "in-memory");

    let scratch = ScratchDir::new("tunnel-audit-forwarding");
    let sqlite = SqliteDrawerStore::from_path(&scratch.file("forwarding.sqlite"), NOW, None, 5.0).unwrap();
    forward_roundtrip(&sqlite, "sqlite");

    let arc: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    forward_roundtrip(&arc, "arc");

    let estate_store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let estate = Estate::create(estate_store.clone(), OwnerCredentials::new("owner"), None).expect("create estate");
    estate.add_tunnel_audited(&tunnel("fwd-estate"), "fwd", NOW + 1).unwrap();
    estate_store.retire_tunnel("fwd-estate", "omega", NOW + 2).unwrap();
    let restored = estate.unretire_tunnel_audited("fwd-estate", "fwd", NOW + 3).unwrap();
    assert_eq!(restored.operational_bitmap & Tunnel::IS_RETIRED_BIT, 0, "estate: bit 13 cleared");
    let verbs: Vec<String> = audit_of(estate_store.as_ref(), "fwd-estate").into_iter().map(|e| e.verb).collect();
    assert_eq!(verbs, ["capture", "mutate"], "estate: both audited verbs reached the store");

    // Signatures only: inherited defaults compile too, so these do not show forwarding.
    let _: fn(&InMemoryDrawerStore, &Tunnel, &str, i64) -> Result<Tunnel, LocusKitError> =
        <InMemoryDrawerStore as DrawerStore>::add_tunnel_audited;
    let _: fn(&SqliteDrawerStore, &Tunnel, &str, i64) -> Result<Tunnel, LocusKitError> =
        <SqliteDrawerStore as DrawerStore>::add_tunnel_audited;
    let _: fn(&PostgresDrawerStore, &Tunnel, &str, i64) -> Result<Tunnel, LocusKitError> =
        <PostgresDrawerStore as DrawerStore>::add_tunnel_audited;
    let _: fn(&PostgresDrawerStore, &str, &str, i64) -> Result<Tunnel, LocusKitError> =
        <PostgresDrawerStore as DrawerStore>::unretire_tunnel_audited;
    let _: fn(&Estate, &Tunnel, &str, i64) -> Result<Tunnel, LocusKitError> = Estate::add_tunnel_audited;
    let _: fn(&Estate, &str, &str, i64) -> Result<Tunnel, LocusKitError> = Estate::unretire_tunnel_audited;
}
