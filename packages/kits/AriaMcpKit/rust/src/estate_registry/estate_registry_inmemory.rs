//! `EstateRegistry`'s in-memory constructors.

use std::collections::HashMap;
use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use uuid::Uuid;

use super::{
    new_inmemory_coordinator, new_inmemory_store, open_inmemory_estate, EstateOpening, EstateRegistry,
    EstateStorageBackend, OpenEstate, DEFAULT_OWNER, INIT_NOW,
};

impl EstateRegistry {
    /// Construct a registry with one new in-memory default estate: charters
    /// seeded, no federation.
    ///
    /// The test and development default, and the two halves have different
    /// reasons. Charters are seeded because a test estate should look like a
    /// served one, with the seven default wings in place. Federation is off
    /// because it mints the estate's Ed25519 identity into a manifest that
    /// dies with the process, leaving no identity for a peer to address
    /// later. The default estate does not issue grants; tests that need a
    /// grant source add a separate federating peer with
    /// `register_inmemory_with(owner, EstateOpening::REGISTERED)`.
    ///
    /// The product's `--in-memory` never arrives here. It calls
    /// `new_inmemory_with(EstateOpening::TRANSIENT)`, so a RAM benchmark arm
    /// measures a candidate pool with no charter drawers in it.
    pub fn new_inmemory() -> Self {
        Self::new_inmemory_with(EstateOpening { federate: false, seed_charters: true, ..EstateOpening::TRANSIENT })
    }

    /// Construct a registry with one new in-memory default estate under the
    /// opening the caller's catalog record decides.
    ///
    /// **Semantic recall lanes (BM25 + vector) are wired** — a `Corpus` and
    /// a `VectorStore` are registered on a second `InMemoryStorage` handle so BM25
    /// and vector recall are live from the first capture.
    ///
    /// Two `InMemoryStorage` handles are used: one inside `InMemoryDrawerStore`
    /// (the LocusKit tables — drawers, tunnels, kg_facts, audit log) and one
    /// allocated here for the Corpus + VectorStore tables (chunks, vectors). Both
    /// handles are `Arc<dyn Storage>` over separate `InMemoryStorage` allocations;
    /// they are disjoint table namespaces and do not interfere with each other.
    /// This is the in-memory equivalent of the SQLite two-handle pattern.
    pub fn new_inmemory_with(opening: EstateOpening) -> Self {
        let coord = Arc::new(std::sync::Mutex::new(new_inmemory_coordinator(&opening)));
        // Panics on an open or wiring failure: this must not fail in a
        // correct build, because the InMemory backend never returns I/O errors.
        let default_estate = new_inmemory_store()
            .and_then(|(store, new_database)| open_inmemory_estate(&coord, store, new_database, opening))
            .expect("default in-memory estate open must succeed");
        Self::assemble(default_estate)
    }

    /// Construct a registry with one in-memory estate and NO corpus or vector
    /// store registered — the dense recall lane is intentionally dark.
    ///
    /// Use this in tests that need to verify dark-lane behaviour (e.g. the
    /// `recall_provenance:` hint in `moot_fact_search` when no semantic index
    /// is present). For tests that require semantic recall to be live, use
    /// `new_inmemory()` instead.
    ///
    /// Also used to verify that `server_identity` overrides take effect: the
    /// field is `pub`, so callers can set `registry.server_identity =
    /// "mootx01".to_owned()` after construction. The value names the host
    /// and never makes a caller the user.
    pub fn new_inmemory_bare() -> Self {
        let coord = Arc::new(std::sync::Mutex::new(Self::coordinator()));
        let estate_id = Uuid::new_v4();
        let store: Arc<dyn DrawerStore> =
            Arc::new(InMemoryDrawerStore::new(INIT_NOW, None).unwrap());
        let handle = coord
            .lock()
            .unwrap()
            .open(Arc::clone(&store), OwnerCredentials::new(DEFAULT_OWNER), 0, 100)
            .expect("default bare estate open must succeed");
        // Intentionally skip wire_inmemory_semantic_recall — dense lane is dark.
        let default_estate = OpenEstate {
            coord: Arc::clone(&coord),
            handle,
            estate_name: estate_id.to_string(),
            estate_id,
            store,
            backend: EstateStorageBackend::InMemory,
        };
        let mut extras = HashMap::new();
        extras.insert(estate_id, default_estate.clone());
        EstateRegistry {
            default: default_estate,
            backend: EstateStorageBackend::InMemory,
            extras,
            coord,
            server_identity: "mootx01".to_owned(),
        }
    }
}
