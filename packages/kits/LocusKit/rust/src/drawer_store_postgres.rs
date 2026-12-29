//! PostgreSQL-backed `DrawerStore` implementation.
//!
//! `PostgresDrawerStore` is a thin public newtype over `DrawerStoreCore` backed
//! by a `PostgresStorage` handle. All verb logic — drawer CRUD, supersession
//! cascade, bitmap mutation paths, tunnel / kg-fact / diary CRUD, recall
//! trace, audit reads, and summary projections — lives once in
//! `DrawerStoreCore`, which delegates every operation through its
//! `Arc<dyn Storage>` handle. Because `PostgresStorage`, `SqliteStorage`, and
//! `InMemoryStorage` all implement the same `Storage` trait, the entire verb
//! surface works without duplication.
//!
//! ## Backend-identity rule
//!
//! `PostgresDrawerStore` constructs a `PostgresStorage` and hands it directly to
//! `DrawerStoreCore::open_over`. It does NOT wrap `InMemoryDrawerStore` or
//! `SqliteDrawerStore` — those newtypes allocate their own backends internally and
//! wrapping them would be semantically wrong (wrong estate type inside a
//! different backend). Backend identity is visible at the construction site:
//!
//! - `InMemoryDrawerStore` = ephemeral, in-process `InMemoryStorage`
//! - `SqliteDrawerStore`   = durable WAL-mode `SqliteStorage`
//! - `PostgresDrawerStore` = pooled PostgreSQL `PostgresStorage`
//!
//! All three newtypes delegate through the same `DrawerStoreCore`, so verb
//! behaviour is byte-identical across backends.
//!
//! ## Why a newtype rather than a type alias
//!
//! A type alias would expose the wrong constructor as the public API. A
//! newtype hides the inner type, enforces the Postgres-specific constructor
//! (`from_connection_string`), and lets callers import `PostgresDrawerStore`
//! without coupling to `DrawerStoreCore`'s existence.
//!
//! ## Connection pooling and defaults
//!
//! `from_connection_string` opens the pool with `pool_size = 10`,
//! `connection_timeout_secs = 5.0`, and `idle_timeout_secs = 300.0` (5 minutes).
//! Must stay identical to the other port's declaration.
//!
//! ## Lazy connection
//!
//! `PostgresStorage::new` does NOT connect eagerly — the pool acquires
//! connections on first use. Construction succeeds even when the database is
//! temporarily unreachable; the first operation surfaces the connection error.
//! This matches the PersistenceKit contract (`#[test] fn new_does_not_connect_eagerly`
//! in postgres.rs).
//!
//! ## Schema invariants
//!
//! Inherited from `DrawerStoreCore`:
//! - Dates stored as TEXT ISO-8601 (never REAL / epoch). `PostgresStorage`
//!   serialises `TypedValue::Timestamp` as ISO-8601; the schema declares
//!   those columns as `TEXT` (schema invariant).
//! - Boolean state lives in `i64` bitmap columns, never `bool` columns.
//! - Forbidden adjective combinations (I-22 secret+exportable) are rejected
//!   by the write gate (`audit_gate::admit`) before any projection commits;
//!   enforced identically across all backends since the gate is substrate-level.

// Stays whole: one trait impl (`impl DrawerStore for PostgresDrawerStore`) plus its constructor; tools/temperare/tao.toml's postgres-drawer-store-no-estate-id rule scans this path, so the constructor must stay here for that rule to see it.

use crate::drawer_store::DrawerStore;
use crate::drawer_store_inmemory::DrawerStoreCore;
use crate::error::LocusKitError;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::PostgresStorage;
use std::sync::Arc;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

// Pool defaults. Must stay identical to the other port's declaration.
const POOL_SIZE: usize = 10;
const CONNECTION_TIMEOUT_SECS: f64 = 5.0;
const IDLE_TIMEOUT_SECS: f64 = 300.0;

/// Pooled PostgreSQL-backed `DrawerStore`. Durable across process restarts.
/// Constructed from a libpq-style connection string; the pool is lazy
/// (connections are acquired on first use, not at construction time).
///
/// All verb behaviour is identical to `SqliteDrawerStore` and
/// `InMemoryDrawerStore` — this type wraps `DrawerStoreCore` directly with a
/// `PostgresStorage` backend, not any other newtype.
pub struct PostgresDrawerStore(DrawerStoreCore);

impl PostgresDrawerStore {
    /// Open a pooled PostgreSQL estate at the given connection string.
    ///
    /// The connection string must be a libpq-compatible URL or key-value
    /// string (e.g. `"postgresql://user:pass@host/db"`).
    ///
    /// `now` seeds the `created_at` / `last_modified` manifest rows on
    /// first open; subsequent opens leave those values unchanged.
    ///
    /// `hlc`: `None` = the estate's shared clock (`estate_clock`), seeded
    /// with `now` at open; `Some(gen)` = installed into that shared clock,
    /// which takes `gen`'s node and advances to at least its state.
    ///
    /// Pool defaults: `pool_size=10`, `connection_timeout_secs=5.0`,
    /// `idle_timeout_secs=300.0`.
    ///
    /// Construction is lazy — `PostgresStorage::new` does not open a
    /// network connection; the pool acquires connections on first use.
    pub fn from_connection_string(
        conn: &str,
        now: i64,
        hlc: Option<HLCGenerator>,
    ) -> Result<Self, LocusKitError> {
        // PersistenceKit's PostgreSQL backend does not read
        // `config.estate_id` (it is still returned by
        // `Storage::configuration`, as nil here): one database is one
        // estate, its tables in PersistenceKit's fixed schema (R-10). The
        // estate identity is the manifest `estate_uuid`, written once on first
        // open by DrawerStoreCore and read back on every later open.
        // `Uuid::nil()` fills the constructor's required field and states
        // "no id" rather than minting one the backend never reads.
        let config = EstateConfiguration::new(
            Uuid::nil(),
            BackendConfiguration::Postgresql {
                connection_string: conn.to_string(),
                pool_size: POOL_SIZE,
                connection_timeout_secs: CONNECTION_TIMEOUT_SECS,
                idle_timeout_secs: IDLE_TIMEOUT_SECS,
            },
        );
        let storage = PostgresStorage::new(config)
            .map_err(LocusKitError::Storage)?;
        // DrawerStoreCore::open_over is pub(crate) — accessible here because
        // drawer_store_postgres is in the same LocusKit crate. External crates
        // must use PostgresDrawerStore::from_connection_string so the backend
        // is always named at the construction site.
        let core = DrawerStoreCore::open_over(Arc::new(storage), now, hlc, false)?;
        Ok(PostgresDrawerStore(core))
    }
}

// ---------------------------------------------------------------------------
// DrawerStore delegation — all methods forward to DrawerStoreCore.
// The `DrawerStoreCore` type implements `DrawerStore` directly, so this
// delegation is a zero-overhead forward through the newtype wrapper.
// Method set mirrors drawer_store_sqlite/sqlite_drawer_store_drawer_store.rs exactly — any addition to that
// file must be mirrored here and vice-versa.
// ---------------------------------------------------------------------------

impl DrawerStore for PostgresDrawerStore {
    fn set_source_mutation_observer(&self, observer: Option<Arc<dyn crate::source_mutation::SourceMutationObserver>>) -> bool { self.0.set_source_mutation_observer(observer) }
    fn has_source_mutation_observer(&self) -> bool { self.0.has_source_mutation_observer() }
    fn install_fact_derivation_acceptance_source(&self, source: Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>>) -> bool { self.0.install_fact_derivation_acceptance_source(source) }
    fn fact_derivation_acceptance_source(&self) -> Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>> { self.0.fact_derivation_acceptance_source() }

    fn storage(&self) -> Option<std::sync::Arc<dyn persistence_kit::storage::Storage>> {
        self.0.storage()
    }

    fn atomic_file_conflict_proposals(
        &self,
        requests: &[crate::drawer_store::AtomicConflictProposalRequest],
        now: i64,
    ) -> Result<crate::drawer_store::AtomicConflictProposalBatchOutcome, LocusKitError> {
        self.0.atomic_file_conflict_proposals(requests, now)
    }

    fn read_manifest(&self) -> Result<crate::manifest::ManifestValues, LocusKitError> {
        self.0.read_manifest()
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        self.0.set_meta(key, value)
    }

    fn get_meta(&self, key: &str) -> Result<Option<String>, LocusKitError> {
        self.0.get_meta(key)
    }

    fn add_drawer(&self, drawer: &crate::drawer::Drawer, now: i64) -> Result<(), LocusKitError> {
        self.0.add_drawer(drawer, now)
    }
    fn insert_capture_batch(&self, drawers: &[crate::drawer::Drawer], now: i64) -> Result<(), LocusKitError> {
        self.0.insert_capture_batch(drawers, now)
    }
    fn add_drawer_with_metadata(&self, request: &crate::drawer_store::CaptureRequest, now: i64) -> Result<crate::drawer::Drawer, LocusKitError> {
        self.0.add_drawer_with_metadata(request, now)
    }
    fn insert_capture_batch_with_metadata(&self, requests: &[crate::drawer_store::CaptureRequest], now: i64) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.insert_capture_batch_with_metadata(requests, now)
    }

    fn get_drawer(&self, id: &str) -> Result<Option<crate::drawer::Drawer>, LocusKitError> {
        self.0.get_drawer(id)
    }

    fn get_drawers(&self, ids: &[&str]) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.get_drawers(ids)
    }

    fn get_drawers_at(
        &self,
        ids: &[String],
        hydration_level: crate::filter::HydrationLevel,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.get_drawers_at(ids, hydration_level)
    }

    fn occupied_lineage_ids(
        &self,
        lineage_ids: &[uuid::Uuid],
    ) -> Result<crate::drawer_store::LineageOccupancy, LocusKitError> {
        self.0.occupied_lineage_ids(lineage_ids)
    }

    fn drawers_carrying_lineages(
        &self,
        lineage_ids: &[uuid::Uuid],
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.drawers_carrying_lineages(lineage_ids)
    }

    fn living_successor_in_lineage(
        &self,
        lineage_id: &str,
        excluding_id: &str,
    ) -> Result<Option<String>, LocusKitError> {
        self.0.living_successor_in_lineage(lineage_id, excluding_id)
    }

    fn drawers_in_wing(&self, wing: &str) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.drawers_in_wing(wing)
    }

    fn drawers_in_wing_room(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.drawers_in_wing_room(wing, room)
    }

    fn drawers_by_source(
        &self,
        source_file: &str,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.drawers_by_source(source_file)
    }

    fn all_drawers(&self) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.all_drawers()
    }

    fn all_drawers_bounded(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.all_drawers_bounded(limit)
    }

    fn all_drawers_bounded_projected(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.all_drawers_bounded_projected(limit)
    }

    // Forwarding override for the reindex-sweep cursor scan. Without this,
    // trait-object dispatch (Arc<dyn DrawerStore>) hits the O(estate)
    // default (load all_drawers, filter, sort, truncate) instead of the
    // efficient (id > cursor, tombstonedAt IS NULL, LIMIT) query in
    // DrawerStoreCore.
    fn active_drawers_after(
        &self,
        after_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.active_drawers_after(after_id, limit)
    }
    fn active_corpus_content_ids_limited(
        &self,
        limit: usize,
    ) -> Result<Vec<String>, LocusKitError> {
        self.0.active_corpus_content_ids_limited(limit)
    }

    // Forwarding overrides for the DESC bounded scan methods. Without these,
    // trait-object dispatch (Arc<dyn DrawerStore>) hits the O(estate) default
    // (load all_drawers, reverse, truncate) instead of the efficient
    // (eventTime DESC, content DESC, id DESC, LIMIT) query in DrawerStoreCore.
    // Forwarding here ensures PostgreSQL estates also take the O(cap) bounded
    // path.

    fn all_drawers_bounded_desc(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.all_drawers_bounded_desc(limit)
    }

    fn all_drawers_bounded_projected_desc(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.all_drawers_bounded_projected_desc(limit)
    }

    fn drawer_ids(&self) -> Result<Vec<crate::estate_types::RowID>, LocusKitError> {
        self.0.drawer_ids()
    }

    fn mutate_provenance(
        &self,
        drawer_id: &str,
        new_provenance: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0
            .mutate_provenance(drawer_id, new_provenance, changed_by, reason, now)
    }

    fn mutate_adjective(
        &self,
        drawer_id: &str,
        new_adjective: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0
            .mutate_adjective(drawer_id, new_adjective, changed_by, reason, now)
    }

    fn mutate_operational(
        &self,
        drawer_id: &str,
        new_operational: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0
            .mutate_operational(drawer_id, new_operational, changed_by, reason, now)
    }

    fn mutate_state(
        &self,
        drawer_id: &str,
        new_state: crate::adjectives::State,
        via: substrate_lib::row_state::RowVerb,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0
            .mutate_state(drawer_id, new_state, via, changed_by, reason, now)
    }

    fn lineage_chain(&self, drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        self.0.lineage_chain(drawer_id)
    }

    fn expunge_gated(
        &self,
        drawer_id: &str,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
        seal_audit: bool,
        sensitivity_ceiling: crate::adjectives::AdjectiveSensitivity,
        exportable_only: bool,
    ) -> Result<crate::drawer_store::ExpungeOutcome, LocusKitError> {
        self.0.expunge_gated(drawer_id, changed_by, reason, now, seal_audit, sensitivity_ceiling, exportable_only)
    }
    fn set_ssc_facts(&self, drawer_id: &str, facts: Option<&str>, now: i64) -> Result<usize, LocusKitError> {
        self.0.set_ssc_facts(drawer_id, facts, now)
    }
    fn update_dataset_content(&self, drawer_id: &str, content: &str, now: i64) -> Result<usize, LocusKitError> {
        self.0.update_dataset_content(drawer_id, content, now)
    }
    fn set_span_indexed_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError> {
        self.0.set_span_indexed_at(drawer_id, now)
    }
    fn span_index_debt_batch(
        &self,
        limit: usize,
        after_drawer_id: Option<&str>,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.span_index_debt_batch(limit, after_drawer_id)
    }
    fn count_span_index_debt(&self) -> Result<usize, LocusKitError> {
        self.0.count_span_index_debt()
    }
    fn set_fact_vectors_indexed(&self, fact_id: &str, indexed: bool) -> Result<usize, LocusKitError> {
        self.0.set_fact_vectors_indexed(fact_id, indexed)
    }
    fn fact_vector_debt_batch(
        &self,
        limit: usize,
        after_fact_id: Option<&str>,
    ) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.0.fact_vector_debt_batch(limit, after_fact_id)
    }
    fn count_fact_vector_debt(&self) -> Result<usize, LocusKitError> {
        self.0.count_fact_vector_debt()
    }
    fn retired_fact_vector_holders(&self, limit: usize, after_fact_id: Option<&str>) -> Result<Vec<String>, LocusKitError> {
        self.0.retired_fact_vector_holders(limit, after_fact_id)
    }
    fn count_retired_fact_vector_holders(&self) -> Result<usize, LocusKitError> {
        self.0.count_retired_fact_vector_holders()
    }
    fn set_facts_extracted_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError> {
        self.0.set_facts_extracted_at(drawer_id, now)
    }
    fn set_facts_extracted_if_content_matches(
        &self, drawer_id: &str, expected_content: &str, now: i64
    ) -> Result<usize, LocusKitError> {
        self.0.set_facts_extracted_if_content_matches(drawer_id, expected_content, now)
    }
    fn publish_extracted_facts(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, facts: &[crate::kg_fact::KGFact], now: i64) -> Result<Option<usize>, LocusKitError> {
        self.0.publish_extracted_facts(source_id, expected_content, recipe_id, facts, now)
    }
    fn publish_extracted_facts_with_derivation(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, facts: &[crate::kg_fact::KGFact], now: i64,
        context: &crate::fact_derivation_binding::FactDerivationPublicationContext,
        accept_derivation: &mut crate::fact_derivation_binding::FactDerivationAcceptanceWriter<'_>
    ) -> Result<Option<usize>, LocusKitError> {
        self.0.publish_extracted_facts_with_derivation(source_id, expected_content, recipe_id,
            facts, now, context, accept_derivation)
    }
    fn inherit_stored_fact_identities(&self, source_id: &str, work_key_digest: &str, facts: &[crate::kg_fact::KGFact])
        -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.0.inherit_stored_fact_identities(source_id, work_key_digest, facts)
    }
    fn refresh_transferred_facts(&self, source_id: &str, facts: &[crate::kg_fact::KGFact], now: i64,
        context: &crate::fact_derivation_binding::FactDerivationPublicationContext,
        accept_derivation: &mut crate::fact_derivation_binding::FactDerivationAcceptanceWriter<'_>
    ) -> Result<Option<usize>, LocusKitError> {
        self.0.refresh_transferred_facts(source_id, facts, now, context, accept_derivation)
    }
    fn fact_extraction_debt_batch(
        &self,
        limit: usize,
        after_drawer_id: Option<&str>,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.fact_extraction_debt_batch(limit, after_drawer_id)
    }
    fn count_fact_extraction_debt(&self) -> Result<usize, LocusKitError> {
        self.0.count_fact_extraction_debt()
    }
    fn mark_fact_extraction_rejected(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, now: i64) -> Result<Option<usize>, LocusKitError> {
        self.0.mark_fact_extraction_rejected(source_id, expected_content, recipe_id, now)
    }
    fn mark_fact_extraction_settled(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, now: i64) -> Result<Option<usize>, LocusKitError> {
        self.0.mark_fact_extraction_settled(source_id, expected_content, recipe_id, now)
    }
    fn count_fact_extraction_rejected(&self) -> Result<usize, LocusKitError> {
        self.0.count_fact_extraction_rejected()
    }
    fn resolve_node_names(
        &self,
        parent_node_ids: &[String],
    ) -> Result<std::collections::BTreeMap<String, (String, String)>, LocusKitError> {
        self.0.resolve_node_names(parent_node_ids)
    }
    fn set_subject_representation(
        &self,
        drawer_id: &str,
        subject: &str,
        pipeline_version: &str,
        generated_at: i64,
        changed_by: &str,
        reason: Option<&str>,
    ) -> Result<usize, LocusKitError> {
        self.0.set_subject_representation(
            drawer_id,
            subject,
            pipeline_version,
            generated_at,
            changed_by,
            reason,
        )
    }

    fn append_encode_complete_marker(
        &self,
        drawer_id: &str,
        row_count: usize,
        unit_session_id: &str,
        completed_at: i64,
    ) -> Result<(), LocusKitError> {
        self.0.append_encode_complete_marker(drawer_id, row_count, unit_session_id, completed_at)
    }

    fn append_dream_cycle_marker(
        &self,
        verb: &str,
        unit_session_id: &str,
        marked_at: i64,
    ) -> Result<(), LocusKitError> {
        self.0.append_dream_cycle_marker(verb, unit_session_id, marked_at)
    }

    fn append_reindex_complete_marker(
        &self,
        row_count: usize,
        unit_session_id: &str,
        completed_at: i64,
    ) -> Result<(), LocusKitError> {
        self.0.append_reindex_complete_marker(row_count, unit_session_id, completed_at)
    }
    fn count_missing_subject(&self, pipeline_version: &str) -> Result<usize, LocusKitError> {
        self.0.count_missing_subject(pipeline_version)
    }
    fn count_subject_debt(&self) -> Result<usize, LocusKitError> {
        self.0.count_subject_debt()
    }
    fn subject_debt_batch(&self, limit: usize) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.subject_debt_batch(limit)
    }
    fn count_subject_debt_including(&self, pipelines: &[String]) -> Result<usize, LocusKitError> {
        self.0.count_subject_debt_including(pipelines)
    }
    fn subject_debt_batch_including(
        &self,
        limit: usize,
        pipelines: &[String],
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.subject_debt_batch_including(limit, pipelines)
    }
    fn set_anomalous_flag(&self, drawer_id: &str, anomalous: bool, now: i64) -> Result<usize, LocusKitError> {
        self.0.set_anomalous_flag(drawer_id, anomalous, now)
    }
    fn seal_expunge_audit(
        &self,
        event: &substrate_lib::verbs::AuditEvent,
    ) -> Result<(), LocusKitError> {
        self.0.seal_expunge_audit(event)
    }
    fn seal_expunge_orphan_audit(
        &self,
        drawer_id: &str,
        success_event: &substrate_lib::verbs::AuditEvent,
        changed_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0.seal_expunge_orphan_audit(drawer_id, success_event, changed_by, now)
    }

    fn reanchor_gated(
        &self,
        drawer_id: &str,
        to_room: Option<&str>,
        to_wing: Option<&str>,
        to_lattice: Option<crate::estate_types::LatticeAnchor>,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0
            .reanchor_gated(drawer_id, to_room, to_wing, to_lattice, changed_by, reason, now)
    }

    fn reanchor_lattice_if(&self, drawer_id: &str,
        to_lattice: crate::estate_types::LatticeAnchor, changed_by: &str,
        reason: &str, now: i64, validation: &dyn Fn(&persistence_kit::StorageRow, &dyn persistence_kit::RowStore) -> Result<bool, persistence_kit::StorageError>) -> Result<(), LocusKitError> {
        self.0.reanchor_lattice_if(drawer_id, to_lattice, changed_by, reason, now, validation)
    }

    fn add_tunnel(&self, tunnel: &crate::tunnel::Tunnel) -> Result<(), LocusKitError> {
        self.0.add_tunnel(tunnel)
    }

    fn add_tunnel_audited(&self, tunnel: &crate::tunnel::Tunnel, changed_by: &str, now: i64) -> Result<crate::tunnel::Tunnel, LocusKitError> {
        self.0.add_tunnel_audited(tunnel, changed_by, now)
    }

    fn draw_audit_stamp(&self, now_millis: i64) -> Result<substrate_types::hlc::HLC, LocusKitError> {
        self.0.draw_audit_stamp(now_millis)
    }

    fn get_tunnel(&self, id: &str) -> Result<Option<crate::tunnel::Tunnel>, LocusKitError> {
        self.0.get_tunnel(id)
    }

    fn tunnels_from_wing(&self, wing: &str) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.0.tunnels_from_wing(wing)
    }

    fn tunnels_from_wing_room(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.0.tunnels_from_wing_room(wing, room)
    }

    fn tunnels_to_wing(&self, wing: &str) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.0.tunnels_to_wing(wing)
    }

    fn all_tunnels(&self) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        // Must forward: the trait default for all_tunnels is fail-loud
        // (DatabaseUnavailable). Omitting this forward would make the durable
        // Postgres backend hard-error on the dreaming-reader path
        // (Estate::all_tunnels), so the read is delegated to DrawerStoreCore's
        // real backend implementation.
        self.0.all_tunnels()
    }

    // The anchored active-tunnel read forwards for the same reason as
    // all_tunnels: the trait default is fail-loud, and a missing forward
    // degrades the unionBest graph lane on every recall.
    fn active_tunnels_from_sources(&self, source_ids: &[String]) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.0.active_tunnels_from_sources(source_ids)
    }

    // The batched by-kind read forwards for the same reason: without it the
    // newtype inherits the fail-loud default.
    fn active_tunnels_touching(
        &self,
        kinds: &[crate::tunnel_operational::TunnelKind],
        drawer_ids: &[String],
        direction: crate::tunnel::TunnelReadDirection,
    ) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.0.active_tunnels_touching(kinds, drawer_ids, direction)
    }

    // Retirement methods forward to DrawerStoreCore for the recall-driven dreaming path.
    fn retire_tunnel(&self, tunnel_id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError> {
        self.0.retire_tunnel(tunnel_id, changed_by, now)
    }

    fn unretire_tunnel(&self, tunnel_id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError> {
        self.0.unretire_tunnel(tunnel_id, changed_by, now)
    }

    fn unretire_tunnel_audited(&self, tunnel_id: &str, changed_by: &str, now: i64) -> Result<crate::tunnel::Tunnel, LocusKitError> {
        self.0.unretire_tunnel_audited(tunnel_id, changed_by, now)
    }

    fn respond_to_tunnel(
        &self,
        tunnel_id: &str,
        accept: bool,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0.respond_to_tunnel(tunnel_id, accept, changed_by, reason, now)
    }

    fn stamp_tunnel_adjective_bitmap(
        &self,
        tunnel_id: &str,
        adj_bitmap: i64,
    ) -> Result<(), LocusKitError> {
        self.0.stamp_tunnel_adjective_bitmap(tunnel_id, adj_bitmap)
    }

    fn stamp_tunnel_review(
        &self,
        tunnel_id: &str,
        operational_bitmap: i64,
        ext: Option<&str>,
    ) -> Result<(), LocusKitError> {
        self.0.stamp_tunnel_review(tunnel_id, operational_bitmap, ext)
    }

    fn outline_children(&self, parent_drawer_id: &str) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.0.outline_children(parent_drawer_id)
    }

    fn outline_ancestors(&self, drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        self.0.outline_ancestors(drawer_id)
    }

    fn reparent_drawer(
        &self,
        child_id: &str,
        new_parent_id: Option<&str>,
        order_key: f64,
        wing: &str,
        room: &str,
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0.reparent_drawer(child_id, new_parent_id, order_key, wing, room, added_by, now)
    }

    fn add_kg_fact(&self, fact: &crate::kg_fact::KGFact) -> Result<(), LocusKitError> {
        self.0.add_kg_fact(fact)
    }

    fn withdraw_kg_fact(
        &self,
        id: &str,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0.withdraw_kg_fact(id, changed_by, reason, now)
    }
    fn accept_kg_fact(&self, id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError> {
        self.0.accept_kg_fact(id, changed_by, now)
    }

    fn get_kg_fact(&self, id: &str) -> Result<Option<crate::kg_fact::KGFact>, LocusKitError> {
        self.0.get_kg_fact(id)
    }

    fn kg_facts_for_drawer(
        &self,
        source_drawer_id: &str,
    ) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.0.kg_facts_for_drawer(source_drawer_id)
    }

    fn add_proposal(&self, proposal: &crate::proposal::Proposal) -> Result<(), LocusKitError> {
        self.0.add_proposal(proposal)
    }

    fn get_proposal(&self, id: &str) -> Result<Option<crate::proposal::Proposal>, LocusKitError> {
        self.0.get_proposal(id)
    }

    fn proposals_for_target(
        &self,
        target_row_id: &str,
    ) -> Result<Vec<crate::proposal::Proposal>, LocusKitError> {
        self.0.proposals_for_target(target_row_id)
    }

    fn add_association(
        &self,
        association: &crate::association::Association,
    ) -> Result<(), LocusKitError> {
        self.0.add_association(association)
    }

    fn get_association(
        &self,
        id: &str,
    ) -> Result<Option<crate::association::Association>, LocusKitError> {
        self.0.get_association(id)
    }

    fn associations_from(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Vec<crate::association::Association>, LocusKitError> {
        self.0.associations_from(wing, room)
    }

    fn associations_to(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Vec<crate::association::Association>, LocusKitError> {
        self.0.associations_to(wing, room)
    }

    fn add_learned_reference(
        &self,
        reference: &crate::learned_reference::LearnedReference,
    ) -> Result<(), LocusKitError> {
        self.0.add_learned_reference(reference)
    }

    fn get_learned_reference(
        &self,
        id: &str,
    ) -> Result<Option<crate::learned_reference::LearnedReference>, LocusKitError> {
        self.0.get_learned_reference(id)
    }

    fn learned_references_from_source(
        &self,
        source_catalog_id: &str,
    ) -> Result<Vec<crate::learned_reference::LearnedReference>, LocusKitError> {
        self.0.learned_references_from_source(source_catalog_id)
    }

    fn add_source_catalog_entry(
        &self,
        entry: &crate::source_catalog_entry::SourceCatalogEntry,
    ) -> Result<(), LocusKitError> {
        self.0.add_source_catalog_entry(entry)
    }

    fn get_source_catalog_entry(
        &self,
        id: &str,
    ) -> Result<Option<crate::source_catalog_entry::SourceCatalogEntry>, LocusKitError> {
        self.0.get_source_catalog_entry(id)
    }

    fn source_catalog_entry_for_handle(
        &self,
        handle: &str,
    ) -> Result<Option<crate::source_catalog_entry::SourceCatalogEntry>, LocusKitError> {
        self.0.source_catalog_entry_for_handle(handle)
    }

    fn add_diary_entry(&self, entry: &crate::diary_entry::DiaryEntry) -> Result<(), LocusKitError> {
        self.0.add_diary_entry(entry)
    }

    fn get_diary_entry(
        &self,
        id: &str,
    ) -> Result<Option<crate::diary_entry::DiaryEntry>, LocusKitError> {
        self.0.get_diary_entry(id)
    }

    fn read_diary(
        &self,
        agent_name: &str,
        last_n: usize,
    ) -> Result<Vec<crate::diary_entry::DiaryEntry>, LocusKitError> {
        self.0.read_diary(agent_name, last_n)
    }

    fn read_diary_in_wing(
        &self,
        agent_name: &str,
        wing: &str,
        last_n: usize,
    ) -> Result<Vec<crate::diary_entry::DiaryEntry>, LocusKitError> {
        self.0.read_diary_in_wing(agent_name, wing, last_n)
    }

    fn insert_recall_trace(
        &self,
        item: &crate::recall_trace_item::RecallTraceItem,
    ) -> Result<(), LocusKitError> {
        self.0.insert_recall_trace(item)
    }

    fn insert_recall_traces(
        &self,
        items: &[crate::recall_trace_item::RecallTraceItem],
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0.insert_recall_traces(items, now)
    }

    fn get_recall_trace(
        &self,
        id: &str,
    ) -> Result<Option<crate::recall_trace_item::RecallTraceItem>, LocusKitError> {
        self.0.get_recall_trace(id)
    }

    fn recall_trace_since(
        &self,
        since: &str,
    ) -> Result<Vec<crate::recall_trace_item::RecallTraceItem>, LocusKitError> {
        self.0.recall_trace_since(since)
    }

    fn recent_recall_traces(
        &self,
        since: &str,
        now: &str,
    ) -> Result<Vec<crate::recall_trace_item::RecallTraceItem>, LocusKitError> {
        self.0.recent_recall_traces(since, now)
    }

    fn mark_recall_trace_used(&self, id: &str, now: i64) -> Result<(), LocusKitError> {
        self.0.mark_recall_trace_used(id, now)
    }

    fn prune_recall_traces(&self, cutoff: &str) -> Result<usize, LocusKitError> {
        self.0.prune_recall_traces(cutoff)
    }

    fn mark_recall_traces_used(
        &self,
        target: &str,
        since: &str,
        now: &str,
    ) -> Result<usize, LocusKitError> {
        self.0.mark_recall_traces_used(target, since, now)
    }

    fn count_recall_traces(&self) -> Result<usize, LocusKitError> {
        self.0.count_recall_traces()
    }

    fn upsert_recall_ratings(
        &self,
        ratings: &[crate::recall_rating::RecallRating],
    ) -> Result<(), LocusKitError> {
        self.0.upsert_recall_ratings(ratings)
    }

    fn recall_ratings(
        &self,
        ids: &[&str],
    ) -> Result<Vec<crate::recall_rating::RecallRating>, LocusKitError> {
        self.0.recall_ratings(ids)
    }

    fn count_drawer_rows(&self) -> Result<usize, LocusKitError> {
        self.0.count_drawer_rows()
    }
    fn count_status_drawers(&self) -> Result<crate::status_counts::DrawerStatusCounts, LocusKitError> {
        self.0.count_status_drawers()
    }
    fn count_status_kg_facts(&self) -> Result<crate::status_counts::KGFactStatusCounts, LocusKitError> {
        self.0.count_status_kg_facts()
    }

    fn count_tunnel_rows(&self) -> Result<usize, LocusKitError> {
        self.0.count_tunnel_rows()
    }

    fn count_tunnel_states(&self) -> Result<crate::status_counts::TunnelStateCounts, LocusKitError> {
        self.0.count_tunnel_states()
    }

    fn count_kg_fact_rows(&self) -> Result<usize, LocusKitError> {
        self.0.count_kg_fact_rows()
    }

    fn count_node_rows(&self) -> Result<usize, LocusKitError> {
        self.0.count_node_rows()
    }

    fn count_tombstoned_node_rows(&self) -> Result<usize, LocusKitError> {
        self.0.count_tombstoned_node_rows()
    }

    fn count_subject_debt_for_producer(
        &self,
        pipelines: &[String],
        refused_by: Option<&str>,
    ) -> Result<usize, LocusKitError> {
        self.0.count_subject_debt_for_producer(pipelines, refused_by)
    }
    fn subject_debt_batch_for_producer(
        &self,
        limit: usize,
        pipelines: &[String],
        refused_by: Option<&str>,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.subject_debt_batch_for_producer(limit, pipelines, refused_by)
    }
    fn count_subject_refused(&self, pipeline_version: &str) -> Result<usize, LocusKitError> {
        self.0.count_subject_refused(pipeline_version)
    }
    fn mark_subject_refused(
        &self,
        drawer_id: &str,
        pipeline_version: &str,
        reason: &str,
        generated_at: i64,
        changed_by: &str,
    ) -> Result<usize, LocusKitError> {
        self.0.mark_subject_refused(drawer_id, pipeline_version, reason, generated_at, changed_by)
    }

    fn audit_events(
        &self,
        after: Option<substrate_types::hlc::HLC>,
        limit: usize,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        self.0.audit_events(after, limit)
    }
    fn audit_events_for_row(
        &self,
        row_id: &str,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        self.0.audit_events_for_row(row_id)
    }

    fn tombstoned_rows_without_expunge_audit(&self) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        // DrawerStoreCore::tombstoned_rows_without_expunge_audit runs two
        // queries that together are semantically equivalent to a SQL LEFT JOIN:
        //
        //   SELECT d.* FROM drawers d
        //   LEFT JOIN "_storagekit_audit" a
        //     ON UPPER(d.id) = a.row_id
        //     AND a.verb IN ('tombstone', 'expungeOrphan')
        //   WHERE d.tombstonedAt IS NOT NULL
        //     AND a.row_id IS NULL
        //   ORDER BY d.tombstonedAt ASC
        //
        // The first query fetches tombstoned drawers via the indexed
        // idx_drawers_tombstoned predicate; the second resolves to:
        //
        //   SELECT DISTINCT "row_id" FROM "_storagekit_audit"
        //   WHERE "row_id" IN (?) AND "verb" IN ('tombstone','expungeOrphan')
        //
        // via AuditLog::row_ids_with_audit_verbs, which PgAuditLog implements
        // as a single SQL query; the _storagekit_audit_row_chrono index serves
        // the row_id filter and the verb filter is applied after the scan.
        // Two queries total, not N+1. No schema change is needed.
        self.0.tombstoned_rows_without_expunge_audit()
    }

    fn seal_expunge_orphan_for_sweep(
        &self,
        drawer_id: &str,
        changed_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0.seal_expunge_orphan_for_sweep(drawer_id, changed_by, now)
    }

    fn list_wings(&self) -> Result<Vec<crate::summaries::WingSummary>, LocusKitError> {
        self.0.list_wings()
    }

    fn list_rooms(
        &self,
        wing: Option<&str>,
    ) -> Result<Vec<crate::summaries::RoomSummary>, LocusKitError> {
        self.0.list_rooms(wing)
    }

    fn taxonomy(&self) -> Result<Vec<crate::summaries::WingSummary>, LocusKitError> {
        self.0.taxonomy()
    }

    fn all_proposals(&self) -> Result<Vec<crate::proposal::Proposal>, LocusKitError> {
        self.0.all_proposals()
    }

    fn all_associations(&self) -> Result<Vec<crate::association::Association>, LocusKitError> {
        self.0.all_associations()
    }

    fn all_learned_references(
        &self,
    ) -> Result<Vec<crate::learned_reference::LearnedReference>, LocusKitError> {
        self.0.all_learned_references()
    }

    fn all_kg_facts(&self) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.0.all_kg_facts()
    }

    fn all_kg_facts_including_retired(&self) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.0.all_kg_facts_including_retired()
    }

    fn all_diary_entries(&self) -> Result<Vec<crate::diary_entry::DiaryEntry>, LocusKitError> {
        self.0.all_diary_entries()
    }
    fn fingerprints_captured_in(
        &self,
        start_epoch: i64,
        end_epoch: i64,
    ) -> Result<Vec<Fingerprint256>, LocusKitError> {
        self.0.fingerprints_captured_in(start_epoch, end_epoch)
    }
    fn fingerprint_bit_series(
        &self,
        bit: usize,
        bucket_seconds: i64,
        bucket_count: usize,
        ending_at: i64,
    ) -> Result<Vec<bool>, LocusKitError> {
        self.0
            .fingerprint_bit_series(bit, bucket_seconds, bucket_count, ending_at)
    }
    fn room_level_fingerprints(
        &self,
    ) -> Result<Vec<crate::container_fingerprint_store::RoomLevelEntry>, LocusKitError> {
        self.0.room_level_fingerprints()
    }
    fn or_in_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
        adjective: i64,
        operational: i64,
        provenance: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0
            .or_in_container_fingerprint(wing, room, adjective, operational, provenance, now)
    }
    fn and_in_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
        operational: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0.and_in_container_fingerprint(wing, room, operational, now)
    }
    fn rebuild_container_fingerprints(&self, now: i64) -> Result<(), LocusKitError> {
        self.0.rebuild_container_fingerprints(now)
    }
    fn get_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Option<crate::container_fingerprint_store::ContainerFingerprint>, LocusKitError>
    {
        self.0.get_container_fingerprint(wing, room)
    }

    // Vague-tier delegation — forward to DrawerStoreCore.
    //
    // These four methods ARE implemented in DrawerStoreCore (which serves all
    // three backends through the shared Arc<dyn Storage> handle). The trait
    // defaults return DatabaseUnavailable so every newtype wrapper MUST override
    // them explicitly — omitting a forward silently routes callers to the error
    // path. PostgresDrawerStore is a durable store; consolidation and vague_recall
    // hop-2 MUST work on it. Method set mirrors drawer_store_sqlite/sqlite_drawer_store_drawer_store.rs exactly.
    fn consolidate_transactionally(
        &self,
        vague_drawer: &crate::drawer::Drawer,
        constituent_ids: &[&str],
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0.consolidate_transactionally(vague_drawer, constituent_ids, added_by, now)
    }

    fn drawers_eligible_for_consolidation(
        &self,
        older_than: i64,
        limit: usize,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.0.drawers_eligible_for_consolidation(older_than, limit)
    }

    fn constituent_ids_for_vague_item(
        &self,
        vague_drawer_id: &str,
    ) -> Result<Vec<String>, LocusKitError> {
        self.0.constituent_ids_for_vague_item(vague_drawer_id)
    }

    fn fold_in_transactionally(
        &self,
        vague_v2: &crate::drawer::Drawer,
        prior_vague_id: &str,
        enlarged_constituent_ids: &[&str],
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.0
            .fold_in_transactionally(vague_v2, prior_vague_id, enlarged_constituent_ids, added_by, now)
    }
}

#[cfg(test)]
#[path = "drawer_store_postgres_forwarding_tests.rs"]
mod forwarding_tests;
