// codechi:test rit
//! The charter gate: a TRANSIENT opening seeds no charter drawers, on every
//! backend.
//!
//! A transient estate holds exactly what was imported into
//! it. A benchmark RAM arm that serves seven `AI_Charter_Hint` drawers measures
//! a candidate pool the spec never described. Every constructor honours
//! `EstateOpening::seed_charters`, which this gate pins.
//!
//! A freshly opened estate has no content of its own, so the whole drawer
//! count IS the charter count: seven with seeding, zero without.
//!
//! PostgreSQL needs a live server (`DrawerStoreCore::new` initialises the
//! manifest on first open) and is gated on `PERSISTENCEKIT_PG_URL`, the same
//! gate `persistence_tests.rs` uses.

use aria_mcp::estate_registry::{EstateRegistry, EstateOpening};

use crate::scratch;
use scratch::ScratchDir;

/// Number of drawers in the estate right after the open.
fn drawer_count(registry: &EstateRegistry) -> usize {
    let coord = registry.coord.lock().unwrap();
    coord
        .all_drawers(&registry.default.handle)
        .expect("all_drawers must succeed on a freshly opened estate")
        .len()
}

/// A unique SQLite path inside a fresh scratch directory. The caller binds the
/// guard for the whole test. The directory holds the database and any SQLite
/// `-wal`/`-shm` siblings, so dropping the guard removes all of them.
fn scratch_sqlite_path(label: &str) -> (ScratchDir, String) {
    let scratch = ScratchDir::new(&format!("aria-charter-gate-{label}"));
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    (scratch, path)
}

/// Read `PERSISTENCEKIT_PG_URL`; None when absent or empty.
fn pg_url() -> Option<String> {
    std::env::var("PERSISTENCEKIT_PG_URL").ok().filter(|s| !s.is_empty())
}

#[test]
fn inmemory_transient_opening_seeds_no_charters() {
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    assert_eq!(
        drawer_count(&registry),
        0,
        "a transient in-memory estate must hold exactly what was imported into it"
    );
}

#[test]
fn inmemory_registered_opening_seeds_charters() {
    // The control: the same constructor with the registered opening still
    // seeds, so the assertion above is discriminating rather than vacuous.
    let registry = EstateRegistry::new_inmemory_with(EstateOpening::REGISTERED);
    assert!(
        drawer_count(&registry) > 0,
        "a registered in-memory estate seeds its seven default wings"
    );
}

#[test]
fn inmemory_default_constructor_seeds_charters() {
    // `new_inmemory()` is the test and development default and keeps seeding;
    // only the product's `--in-memory` path passes TRANSIENT.
    let registry = EstateRegistry::new_inmemory();
    assert!(drawer_count(&registry) > 0, "new_inmemory() seeds the default wings");
}

#[test]
fn inmemory_registered_peer_opening_seeds_charters() {
    let mut registry = EstateRegistry::new_inmemory();
    let requester = registry.default.handle;
    let peer_id = registry.register_inmemory_with("registered-peer", EstateOpening::REGISTERED);
    let peer_uuid = registry.handle_uuid_for(peer_id).expect("registered peer UUID");
    let coord = registry.coord.lock().unwrap();
    let peer = coord.handles().into_iter()
        .find(|handle| uuid::Uuid::from_bytes(handle.estate_uuid) == peer_uuid)
        .expect("registered peer handle");
    assert_eq!(registry.default.handle, requester, "the requester stays the default");
    assert_ne!(peer, requester, "the source is a separate estate");
    assert_eq!(coord.all_drawers(&peer).unwrap().len(), 7, "registered peers seed seven charter drawers");
}

#[test]
fn inmemory_peer_openings_honor_federation_and_seeding_independently() {
    let units = genius_locus_kit::EncoderComputeUnits {
        compute: corpus_kit::encoder::PlacementUnit::Cpu,
        bulk: corpus_kit::encoder::PlacementUnit::Cpu,
    };
    let mut registry = EstateRegistry::new_inmemory_with(EstateOpening {
        encoder_compute_units: units,
        ..EstateOpening::TRANSIENT
    });
    let requester = registry.default.handle;
    for opening in [
        None,
        Some(EstateOpening::TRANSIENT),
        Some(EstateOpening::REGISTERED),
        Some(EstateOpening { federate: true, ..EstateOpening::TRANSIENT }),
        Some(EstateOpening { seed_charters: true, ..EstateOpening::TRANSIENT }),
    ] {
        let peer_id = match &opening {
            Some(opening) => registry.register_inmemory_with("opening-peer", opening.clone()),
            None => registry.register_inmemory("legacy-peer"),
        };
        let opening = opening.unwrap_or(EstateOpening::TRANSIENT);
        let peer_uuid = registry.handle_uuid_for(peer_id).expect("registered peer UUID");
        let coord = registry.coord.lock().unwrap();
        let peer = coord.handles().into_iter()
            .find(|handle| uuid::Uuid::from_bytes(handle.estate_uuid) == peer_uuid)
            .expect("registered peer handle");
        let manifest = coord.estate_for(&peer).unwrap().manifest().unwrap();
        assert_eq!(manifest.ed25519_public_key.is_some(), opening.federate);
        assert_eq!(coord.all_drawers(&peer).unwrap().len(), if opening.seed_charters { 7 } else { 0 });
        assert_eq!(coord.encoder_compute_units(), units, "extra estates keep the registry's encoder units");
        assert_eq!(registry.default.handle, requester, "extra estates never replace the default");
    }
}

#[test]
fn sqlite_transient_opening_seeds_no_charters() {
    // The config override sets a process fallback read by every registry constructor.
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = scratch_sqlite_path("transient");
    let registry = EstateRegistry::new_sqlite_with(&path, "charter-gate-owner", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("scratch SQLite estate must open");
    assert_eq!(
        drawer_count(&registry),
        0,
        "a transient SQLite estate must hold exactly what was imported into it"
    );
    drop(registry);
}

/// Every opening constructor installs the process admission ledger, so the
/// encoder programs a served estate loads (the recall encoder, and the bulk
/// lanes' own when the compute units differ) are charged.
#[test]
fn every_opening_charges_encoders_to_the_admission_ledger() {
    // The config override sets a process fallback read by every registry constructor.
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = scratch_sqlite_path("accounting");
    let sqlite = EstateRegistry::new_sqlite_with(&path, "charter-gate-owner", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("scratch SQLite estate must open");
    assert!(sqlite.coord.lock().unwrap().has_runtime_accounting_context(), "SQLite open");
    drop(sqlite);
    let memory = EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT);
    assert!(memory.coord.lock().unwrap().has_runtime_accounting_context(), "in-memory open");
}

#[test]
fn sqlite_registered_opening_seeds_charters() {
    // The config override sets a process fallback read by every registry constructor.
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = scratch_sqlite_path("registered");
    let registry = EstateRegistry::new_sqlite_with(&path, "charter-gate-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("scratch SQLite estate must open");
    assert!(
        drawer_count(&registry) > 0,
        "a registered SQLite estate seeds its seven default wings"
    );
    drop(registry);
}

#[test]
fn postgres_transient_opening_seeds_no_charters() {
    let Some(url) = pg_url() else {
        eprintln!("skip: PERSISTENCEKIT_PG_URL not set — PostgreSQL charter gate needs a live server");
        return;
    };
    let registry = EstateRegistry::new_postgres_with(&url, "charter-gate-owner", EstateOpening::TRANSIENT)
        .expect("PostgreSQL estate must open");
    assert_eq!(
        drawer_count(&registry),
        0,
        "a transient PostgreSQL estate must hold exactly what was imported into it"
    );
}
