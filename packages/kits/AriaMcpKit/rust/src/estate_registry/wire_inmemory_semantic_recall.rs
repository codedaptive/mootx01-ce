//! `wire_inmemory_semantic_recall`: the in-memory semantic recall wiring.

use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::NewEstateDatabase;
use genius_locus_kit_migrations::MigrationChainExt;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use super::{lock_coordinator, wire_glk, INIT_NOW};

/// Wire the semantic recall lanes for an in-memory estate.
///
/// Called by `open_inmemory_estate` and `register_inmemory_with` after
/// `coord.open`. Gives the estate's own storage the current layout
/// (`create_current_layout`, spending `new_database`, the token classified on
/// that storage before the store was built), then creates a fresh
/// `InMemoryStorage` handle dedicated to the Corpus + VectorStore tables, opens
/// GLK's estate layout and both payload declarations, stamps it at the current estate
/// format, and hands it to `wire_glk_substores`.
///
/// Two storage handles: the DrawerStore already owns one (an `InMemoryStorage`
/// built by `new_inmemory_store`, or whatever storage the caller of
/// `new_inmemory_over_store` built the store over). The Corpus + VectorStore
/// tables (chunks, vectors) are disjoint from the LocusKit tables (drawers, tunnels, kg_facts)
/// so a second handle is safe — there is no shared table namespace to conflict.
/// This is the in-memory equivalent of the SQLite two-handle pattern.
///
/// Propagates layout, schema, coordinator-lock and wiring failures to the
/// caller; the default in-memory constructor expects the open to succeed.
pub(super) fn wire_inmemory_semantic_recall(
    handle: &EstateHandle,
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    new_database: NewEstateDatabase,
) -> Result<(), String> {
    // Dedicated InMemoryStorage for Corpus + VectorStore. The estate_id is a
    // fresh UUID — this storage holds no LocusKit rows and is never read via
    // the DrawerStore path, so the estate_id is a logging hint only.
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    // The canonical source is a new database: it takes the current layout and
    // stamp. The separate backing below is newly allocated; runtime wiring
    // only validates it.
    lock_coordinator(coord)?.create_current_layout(handle, new_database, INIT_NOW)
        .map_err(|error| format!("in-memory estate migration chain: {error}"))?;
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref())
        .map_err(|error| format!("fresh in-memory semantic schema: {error}"))?;
    // Match GLK's distinct-backing setup by opening both payload declarations on
    // this storage. WingLexiconStore's open_existing needs its own ledger row.
    storage.open(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration())
        .map_err(|error| format!("fresh in-memory wing lexicon schema: {error}"))?;
    storage.open(&locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration())
        .map_err(|error| format!("fresh in-memory canonical fact value schema: {error}"))?;
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(EstateFormatVersion::CURRENT, INIT_NOW)
        .map_err(|error| format!("estate-format stamp: {error:?}"))?;
    wire_glk(handle, coord, storage, INIT_NOW, false)
}
