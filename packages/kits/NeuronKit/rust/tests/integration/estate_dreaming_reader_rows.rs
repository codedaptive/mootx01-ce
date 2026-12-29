//! `EstateDreamingReader::existing_tunnel_rows` over a real GLK estate.
//! Integration group (rule 11).

use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::tunnel::Tunnel;
use neuron_kit::dreaming_cycle::DreamingSubstrateReader;
use neuron_kit::EstateDreamingReader;

// Each non-tombstoned row `all_tunnels` returns reaches `existing_tunnel_rows`
// with its provenance bit: a declared row stays declared, a dreamed row dreamed.
#[test]
fn existing_tunnel_rows_carry_each_row_with_its_provenance() {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
    let row = |id: &str| {
        Tunnel::new(
            id.into(), "wA".into(), "r1".into(), "wB".into(), "r2".into(),
            "association".into(), "test".into(), 1_700_000_000,
        )
    };
    store.add_tunnel(&row("declared")).expect("add declared");
    store.add_tunnel(&row("dreamed").with_dreamed_provenance()).expect("add dreamed");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    let reader = EstateDreamingReader::new(&coord, &handle, "2000-01-01T00:00:00.000Z", "2099-01-01T00:00:00.000Z", 1_000_000.0)
        .expect("new");
    let mut rows: Vec<(String, bool)> = reader
        .existing_tunnel_rows()
        .into_iter()
        .map(|t| (t.id.clone(), t.is_dreamed()))
        .collect();
    rows.sort();
    assert_eq!(rows, vec![("declared".to_string(), false), ("dreamed".to_string(), true)]);
}

// The production reader over GLK/Locus excludes stored tombstones of either
// provenance while retaining live controls, so an empty read cannot pass.
#[test]
fn existing_tunnel_rows_exclude_tombstoned_rows() {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
    for (id, dreamed, tombstoned) in [
        ("live-declared", false, false),
        ("live-dreamed", true, false),
        ("tombstoned-declared", false, true),
        ("tombstoned-dreamed", true, true),
    ] {
        let mut tunnel = Tunnel::new(
            id.into(), "wA".into(), "r1".into(), "wB".into(), "r2".into(),
            "association".into(), "test".into(), 1_700_000_000,
        );
        tunnel.source_drawer_id = Some("a".into());
        tunnel.target_drawer_id = Some("b".into());
        if dreamed {
            tunnel = tunnel.with_dreamed_provenance();
        }
        if tombstoned {
            tunnel.tombstoned_at = Some(1_700_000_001);
        }
        store.add_tunnel(&tunnel).expect("plant tunnel row");
    }
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    let reader = EstateDreamingReader::new(
        &coord, &handle, "2000-01-01T00:00:00.000Z", "2099-01-01T00:00:00.000Z", 1_000_000.0,
    ).expect("reader");
    let mut rows: Vec<(String, bool)> = reader
        .existing_tunnel_rows()
        .into_iter()
        .map(|t| (t.id.clone(), t.is_dreamed()))
        .collect();
    rows.sort();
    assert_eq!(rows, vec![("live-declared".into(), false), ("live-dreamed".into(), true)]);
}
