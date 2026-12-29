// This file stays over 150 lines because it holds the whole `impl DrawerStore for DrawerStoreCore` (one trait impl, kept whole under the small-files conversion's no-logic-change rule; store_impls_define_trait_defaults reads this path).
//! Drawer-store implementations backed by persistence-kit `Storage`.
//!
//! ## Architecture — core + three newtypes
//!
//! Backend identity is **structurally visible at every construction site**
//! and **deliberately erased at the trait surface**.  The module exposes:
//!
//! - [`DrawerStoreCore`] — the storage-agnostic verb-logic core over
//!   `Arc<dyn Storage>`.  Its constructor is `pub(crate)` — no external
//!   crate may construct a bare storage-unknown core.  Kit-internal code
//!   (e.g. tests that share a single `InMemoryStorage` across two opens)
//!   may call `DrawerStoreCore::open_over` directly.
//!
//! - [`InMemoryDrawerStore`] — thin public newtype wrapping
//!   `DrawerStoreCore` over an `InMemoryStorage` backend.  This is what
//!   every external construction site names.  Its constructor allocates
//!   the `InMemoryStorage` internally so callers name their backend in
//!   the type.
//!
//! - [`SqliteDrawerStore`] — symmetric newtype over a `SqliteStorage`
//!   backend (WAL-mode, durable); see `drawer_store_sqlite.rs`.
//!
//! - [`PostgresDrawerStore`] — symmetric newtype over a `PostgresStorage`
//!   backend (pooled, durable); see `drawer_store_postgres.rs`.
//!
//! The `DrawerStore` trait is the cross-port surface; the newtype split is Rust-only.
//!
//! The persistence-kit `Storage` trait is sync. `InMemoryStorage` serialises each
//! operation through an internal `Mutex`, which gives per-operation atomicity.
//! Transaction isolation comes from the storage's transaction owner
//! (persistence-kit `tx_coordinator`, both backends): while one thread's
//! `transaction()` is open, another thread's transaction and plain writes wait
//! for it to close, so a rollback never reverts another thread's write and no
//! other thread's write joins it.
//!
//! Mutations that record a time take an explicit `i64` clock value, so the
//! deterministic-clock rule is visible at each call. Source writes pass the
//! caller's instant to `source_transaction` (the caller's isolation level, a
//! storage-error result) or `source_transaction_at` (serializable; a typed
//! `LocusKitError` refusal from the block survives the rollback). Each hands
//! the instant to the source-mutation observer, whose session finishes on the
//! transaction's rows before commit (LOCUSKIT_SPEC I-6).
//!
//! Each projection write and its audit append run in one `storage.transaction()`,
//! so an audit failure rolls back the row write (single-item write atomicity).
//! The InMemory backend uses a state-snapshot rollback; SQLite uses `BEGIN IMMEDIATE`.
//!
//! Audit-row id assignment: SQLite assigns the rowid to omitted `id` columns. The
//! InMemory persistence-kit backend keys rows by an internal UUID and does not
//! surface a public auto-id. Audit ids are dense and monotone within a process and
//! ordered by insertion.

use crate::adjectives::State;
use crate::carry_out::carry_out;
use crate::declared_state_raws;
use crate::diary_entry::DiaryEntry;
use crate::drawer::Drawer;
use crate::drawer_fingerprint::{uuid_text, EstateFingerprintFamilies};
use crate::drawer_operational::DrawerFeatureFlags;
use crate::fact_extraction_source::fact_extraction_source_predicate;
use crate::id_binding::{id_eq, id_key, in_texts, matching_rows, preferred_row, storage_id_text, text_id_eq, text_id_in, texts_id_spellings};
use persistence_kit::inmemory::InMemoryStorage;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::RowState;
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical implementations
// across both ports of every primitive listed in docs/engineering/HARNESS_REFERENCE.md
// (SimHash, Hamming distance, OR-reduce, Fingerprint256 ops, HammingNN top-K,
// HLC tick, MatrixDecay, audit-log fold, Bradley-Terry update, NMF, FFT,
// eigenvalue centrality). If you need one, it is already in substrate-types,
// substrate-kernel or substrate-ml. The write gate, `audit_gate::admit`, lives in
// substrate-lib (`substrate_lib::audit_gate`).
// See packages/libs/Substrate{Types,Kernel,ML,Lib}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
use crate::association::Association;
use crate::container_fingerprint_store::{ContainerFingerprintStore, RoomLevelEntry};
use crate::node::Node;
use crate::node_store::T_NODES;
use crate::drawer_store::{subject_length, CaptureRequest, DrawerStore, ENCODE_COMPLETE_VERB, ENCODE_WORKER_ACTOR, SUBJECT_LENGTH_CONTRACT};
use crate::error::LocusKitError;
use crate::estate_types::{LatticeAnchor, RowID};
use crate::kg_fact::KGFact;
use crate::learned_reference::LearnedReference;
use crate::manifest::{ManifestKey, ManifestValues};
use crate::proposal::Proposal;
use crate::recall_trace_item::RecallTraceItem;
use crate::record_erasure::record_erasure;
use crate::schema;
use crate::source_catalog_entry::{SourceCatalogEntry, SourceKind};
use crate::summaries::{RoomSummary, WingSummary};
use crate::tunnel::Tunnel;
use crate::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};
use persistence_kit::audit_log::AuditEvent as PkAuditEvent;
use persistence_kit::predicate::{OrderClause, OrderDirection, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::storage::{IsolationLevel, Storage};
use persistence_kit::types::{Column, StorageRow, TypedValue};
// The manifest's `created_at` / `last_modified` and the recall-trace dates are
// text in their columns, written and read through the public PersistenceKit
// codec (`YYYY-MM-DDTHH:MM:SS.fffZ`, proleptic Gregorian). The text matches the
// Swift port's, so a value written by either port reads back through the other
// (LOCUSKIT_SPEC I-7).
use persistence_kit::timestamp::{format_iso8601, parse_iso8601};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;
use std::sync::Mutex;
use substrate_kernel::bit_field;
use substrate_lib::audit_gate;
use substrate_lib::row_state::BitmapFields;
use substrate_lib::row_state::RowVerb;
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

mod tables;
mod core_helpers;
mod drawer_store_core;
mod source_transaction;
mod drawer_store_core_open_over;
mod classify_estate_uuid;
mod estate_uuid_state;
mod add_drawer_with_cascade;
mod recomputed_fingerprint;
mod gated_column_write;
mod prepare_capture;
mod supersedes_tunnel;
mod flip_state_in;
mod capture_in;
mod live_drawer_rows_parented_by;
mod room_node_id;
mod resolve_node_names;
mod file_conflict_proposal_in_transaction;
mod in_memory_drawer_store;
mod in_memory_drawer_store_new;
mod in_memory_drawer_store_trait_impl;
mod debt_predicates;
mod insert_cleared_representation;
mod drawer_values;
mod drawer_from_row;
mod stored_fingerprint;
mod temporal_bit_set;
mod physical_drawers;
mod preferred_drawers;
mod tunnel_values;
mod tunnel_from_row;
mod active_tunnel_predicate;
mod diary_rows;
mod kg_fact_rows;
mod association_rows;
mod proposal_rows;
mod recall_trace_rows;
mod subject_debt_predicate;
mod subject_debt_order;
mod subject_debt_page;
mod skipped_subject_debt_ids;
mod decode_rows_collecting_corrupt;
mod stored_row_is_undecodable;
mod undecodable_verdict;
mod flag_subject_not_subject;
mod subject_debt_batch;
mod conflict_proposal_helpers;
mod value_accessors;
mod opt_stored_date_ms;
mod learned_reference_rows;
mod source_catalog_rows;
mod bulk_exportable;
mod assign_stored_fact_identities;
mod refresh_stored_fact;
mod recall_rating_rows;
mod corpus_content_ids_page;
mod query_by_id_chunks;
mod was_ever_accepted_in;
mod audit_event_conversion;
mod update_dataset_content;

use tables::*;
use core_helpers::*;
use estate_uuid_state::*;
use debt_predicates::*;
use drawer_values::*;
use stored_fingerprint::*;
use temporal_bit_set::*;
use physical_drawers::*;
use tunnel_values::*;
use tunnel_from_row::*;
use active_tunnel_predicate::*;
use diary_rows::*;
use kg_fact_rows::*;
use association_rows::*;
use proposal_rows::*;
use recall_trace_rows::*;
use subject_debt_predicate::*;
use conflict_proposal_helpers::*;
use value_accessors::*;
use opt_stored_date_ms::opt_stored_date_ms;
use learned_reference_rows::*;
use source_catalog_rows::*;
use bulk_exportable::*;
use assign_stored_fact_identities::*;
use recall_rating_rows::*;
use corpus_content_ids_page::*;
use query_by_id_chunks::*;

pub use drawer_store_core::DrawerStoreCore;
pub use in_memory_drawer_store::InMemoryDrawerStore;
pub(crate) use tables::{T_DRAWERS, T_KG_FACTS};
pub(crate) use debt_predicates::{span_index_debt_predicate, fact_vector_debt_predicate, fact_vector_debt_query, retired_fact_vector_holder_predicate};
pub(crate) use insert_cleared_representation::insert_cleared_representation;
pub(crate) use drawer_from_row::drawer_from_row;
pub(crate) use physical_drawers::decode_rows_skip_corrupt;
pub(crate) use preferred_drawers::preferred_drawers;
pub(crate) use assign_stored_fact_identities::{refresh_reason, assign_stored_fact_identities};
pub(crate) use corpus_content_ids_page::room_read_id_cmp;
pub(crate) use query_by_id_chunks::{validate_non_empty, require_uuid};
pub(crate) use was_ever_accepted_in::was_ever_accepted_in;
pub(crate) use audit_event_conversion::{pk_audit_event_from, substrate_audit_event_from};

// ---------------------------------------------------------------------------
// DrawerStore trait impl
// ---------------------------------------------------------------------------

impl DrawerStore for DrawerStoreCore {
    fn set_source_mutation_observer(&self, observer: Option<Arc<dyn crate::source_mutation::SourceMutationObserver>>) -> bool {
        *self.source_mutation_observer.lock().unwrap() = observer;
        true
    }
    fn has_source_mutation_observer(&self) -> bool { self.source_mutation_observer.lock().unwrap().is_some() }
    fn install_fact_derivation_acceptance_source(&self, source: Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>>) -> bool {
        let mut installed = self.fact_derivation_acceptance_source.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *installed = source;
        installed.is_some()
    }
    fn fact_derivation_acceptance_source(&self) -> Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>> {
        self.fact_derivation_acceptance_source.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }
    fn storage(&self) -> Option<Arc<dyn Storage>> {
        Some(Arc::clone(&self.storage))
    }

    fn atomic_file_conflict_proposals(
        &self,
        requests: &[crate::drawer_store::AtomicConflictProposalRequest],
        now: i64,
    ) -> Result<crate::drawer_store::AtomicConflictProposalBatchOutcome, LocusKitError> {
        use crate::drawer_store::{
            AtomicConflictProposalBatchOutcome, AtomicConflictProposalOutcome,
            FiledConflictProposalOutcome,
        };
        if requests.is_empty() {
            return Ok(AtomicConflictProposalBatchOutcome::Filed(Vec::new()));
        }
        validate_conflict_proposal_timestamp(now)?;

        // The timed seam retains typed errors and gives observer finish the same
        // clock as every creation. Only this side channel identifies stale;
        // storage and observer faults must remain errors (LOCUSKIT_SPEC § 5).
        let mut stale_index = None;
        let transaction = self.source_transaction_at(now, |txn| {
            stale_index = None;
            let mut filed = Vec::with_capacity(requests.len());
            for (index, request) in requests.iter().enumerate() {
                filed.push(match self.file_conflict_proposal_in_transaction(txn, request, now)? {
                    AtomicConflictProposalOutcome::Created { tunnel_id, lifecycle } => {
                        FiledConflictProposalOutcome::Created { tunnel_id, lifecycle }
                    }
                    AtomicConflictProposalOutcome::Existing { tunnel_id, lifecycle } => {
                        FiledConflictProposalOutcome::Existing { tunnel_id, lifecycle }
                    }
                    AtomicConflictProposalOutcome::Settled => FiledConflictProposalOutcome::Settled,
                    AtomicConflictProposalOutcome::Stale => {
                        stale_index = Some(index);
                        return Err(LocusKitError::DatabaseUnavailable("atomic conflict proposal batch is stale".to_owned()));
                    }
                });
            }
            Ok(filed)
        });
        if let Some(index) = stale_index {
            return Ok(AtomicConflictProposalBatchOutcome::Stale { index });
        }
        let filed = transaction?;
        for outcome in &filed {
            if matches!(outcome, FiledConflictProposalOutcome::Created { .. }) {
                crate::telemetry::emit_tunnel_add(
                    crate::telemetry::epoch_ms_to_secs(now),
                    &self.estate_uuid,
                );
            }
        }
        Ok(AtomicConflictProposalBatchOutcome::Filed(filed))
    }

    fn resolve_node_names(
        &self,
        parent_node_ids: &[String],
    ) -> Result<BTreeMap<String, (String, String)>, LocusKitError> {
        // Delegate to the private helper that queries the nodes table.
        DrawerStoreCore::resolve_node_names(self, parent_node_ids)
    }

    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
        let row_store = self.storage.row_store();
        let rows = row_store
            .query(T_MANIFEST, None, &[], None, None)
            .map_err(LocusKitError::Storage)?;
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        for row in &rows {
            let key = string_value_of(row.get("key"));
            let value = string_value_of(row.get("value"));
            map.insert(key, value);
        }
        let get = |k: ManifestKey| map.get(k.as_str()).cloned().unwrap_or_default();
        let get_int = |k: ManifestKey, default: i64| -> i64 {
            map.get(k.as_str())
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(default)
        };
        let get_opt = |k: ManifestKey| map.get(k.as_str()).cloned();
        let get_opt_int = |k: ManifestKey| -> Option<i64> {
            map.get(k.as_str()).and_then(|s| s.parse::<i64>().ok())
        };
        let get_date = |k: ManifestKey| -> i64 {
            map.get(k.as_str())
                .and_then(|s| parse_iso8601(s))
                .unwrap_or(0)
        };

        Ok(ManifestValues {
            manifest_version: if get(ManifestKey::ManifestVersion).is_empty() {
                "1.0".to_string()
            } else {
                get(ManifestKey::ManifestVersion)
            },
            schema_version: if get(ManifestKey::SchemaVersion).is_empty() {
                "1.0".to_string()
            } else {
                get(ManifestKey::SchemaVersion)
            },
            estate_uuid: get(ManifestKey::EstateUUID),
            estate_name: get(ManifestKey::EstateName),
            owner_identifier: get(ManifestKey::OwnerIdentifier),
            lattice_citation: if get(ManifestKey::LatticeCitation).is_empty() {
                "UDC:2024+Wikidata:2024-Q3".to_string()
            } else {
                get(ManifestKey::LatticeCitation)
            },
            framework_profile: if get(ManifestKey::FrameworkProfile).is_empty() {
                "unspecified_v0".to_string()
            } else {
                get(ManifestKey::FrameworkProfile)
            },
            framework_profile_definition: if get(ManifestKey::FrameworkProfileDefinition).is_empty()
            {
                "{}".to_string()
            } else {
                get(ManifestKey::FrameworkProfileDefinition)
            },
            zoom_window_low: get_int(ManifestKey::ZoomWindowLow, 0),
            zoom_window_high: get_int(ManifestKey::ZoomWindowHigh, 99),
            access_posture: get_int(ManifestKey::AccessPosture, 0),
            provenance_defaults: get_int(ManifestKey::ProvenanceDefaults, 0),
            active_storage_mode: get_int(ManifestKey::ActiveStorageMode, 8),
            tables_present: get(ManifestKey::TablesPresent),
            created_at: get_date(ManifestKey::CreatedAt),
            last_modified: get_date(ManifestKey::LastModified),
            bitmap_layout_version: if get(ManifestKey::BitmapLayoutVersion).is_empty() {
                "v1.0".to_string()
            } else {
                get(ManifestKey::BitmapLayoutVersion)
            },
            provenance_bitmap_version: if get(ManifestKey::ProvenanceBitmapVersion).is_empty() {
                "v1.0".to_string()
            } else {
                get(ManifestKey::ProvenanceBitmapVersion)
            },
            federation_group_id: get_opt(ManifestKey::FederationGroupID),
            mining_patterns_hash: get_opt(ManifestKey::MiningPatternsHash),
            tiny_model_id: get_opt(ManifestKey::TinyModelID),
            tiny_model_training_corpus_size: get_opt_int(ManifestKey::TinyModelTrainingCorpusSize),
            operational_bitmap_layouts: get_opt(ManifestKey::OperationalBitmapLayouts),
            ed25519_public_key: get_opt(ManifestKey::Ed25519PublicKey),
            ed25519_private_key_wrapped: get_opt(ManifestKey::Ed25519PrivateKeyWrapped),
        })
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        let mut values = BTreeMap::new();
        values.insert("key".to_string(), TypedValue::Text(key.to_string()));
        values.insert("value".to_string(), TypedValue::Text(value.to_string()));
        self.storage
            .row_store()
            .upsert(T_MANIFEST, values, &["key".to_string()])
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn get_meta(&self, key: &str) -> Result<Option<String>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_MANIFEST,
                Some(&StoragePredicate::Eq(
                    Column::new(T_MANIFEST, "key"),
                    TypedValue::Text(key.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(|r| string_value_of(r.get("value"))))
    }

    // -----------------------------------------------------------------
    // Drawer CRUD
    // -----------------------------------------------------------------

    fn add_drawer(&self, drawer: &Drawer, now: i64) -> Result<(), LocusKitError> {
        let mut request = CaptureRequest::new(drawer.clone());
        request.lineage_id = Some(drawer.lineage_id);
        self.add_drawer_with_metadata(&request, now).map(|_| ())
    }

    fn add_drawer_with_metadata(
        &self,
        request: &CaptureRequest,
        now: i64,
    ) -> Result<Drawer, LocusKitError> {
        Self::validate_batch_drawers(std::slice::from_ref(&request.drawer))?;
        // The capture gate enforces I-22 and initial-field legality.
        let tel_start = std::time::Instant::now();
        let families = estate_families(&self.estate_uuid);
        let drawer = self.source_transaction_at(now, |txn| {
            self.capture_in(txn, request, &families, now)
        })?;
        // Report the committed capture before coverage, whose failure cannot
        // roll back the source transaction.
        crate::telemetry::emit_drawer_capture(
            &tel_start,
            crate::telemetry::epoch_ms_to_secs(now),
            &self.estate_uuid,
        );
        self.or_in_coverage(std::slice::from_ref(&drawer), now)?;
        Ok(drawer)
    }

    fn insert_capture_batch(&self, drawers: &[Drawer], now: i64) -> Result<(), LocusKitError> {
        let requests: Vec<_> = drawers.iter().map(|drawer| {
            let mut request = CaptureRequest::new(drawer.clone());
            request.lineage_id = Some(drawer.lineage_id);
            request
        }).collect();
        self.insert_capture_batch_with_metadata(&requests, now).map(|_| ())
    }

    fn insert_capture_batch_with_metadata(
        &self,
        requests: &[CaptureRequest],
        now: i64,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        if requests.is_empty() {
            return Ok(Vec::new());
        }
        for request in requests {
            Self::validate_batch_drawers(std::slice::from_ref(&request.drawer))?;
        }
        let families = estate_families(&self.estate_uuid);
        let drawers = self.source_transaction_at(now, |txn| {
            requests.iter().map(|request| {
                self.capture_in(txn, request, &families, request.drawer.filed_at)
            }).collect::<Result<Vec<_>, _>>()
        })?;
        self.or_in_coverage(&drawers, now)?;
        Ok(drawers)
    }

    fn get_drawer(&self, id: &str) -> Result<Option<Drawer>, LocusKitError> {
        preferred_drawers(self.storage.row_store().as_ref(), &[id])?.remove(id).transpose()
    }

    /// One `WHERE id IN (...)` query per chunk of shared spellings, decoded as
    /// `get_drawer` decodes a row. Expansion and byte deduplication precede the
    /// 900-bound-value chunks, below SQLite's conservative 999-parameter ceiling
    /// with headroom; each physical row is returned once, deduplicated by its
    /// stored id (`physical_drawers`), not by the decoded `Drawer::id`.
    fn get_drawers(&self, ids: &[&str]) -> Result<Vec<Drawer>, LocusKitError> {
        const CHUNK: usize = 900;
        let spellings = texts_id_spellings(ids);
        let mut seen = HashSet::new();
        let mut out = Vec::with_capacity(ids.len());
        for chunk in spellings.chunks(CHUNK) {
            let rows = self
                .storage
                .row_store()
                .query(
                    T_DRAWERS,
                    Some(&in_texts(Column::new(T_DRAWERS, "id"), chunk.to_vec())),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            out.extend(physical_drawers(&rows, &mut seen)?.into_iter().map(|(_, drawer)| drawer));
        }
        Ok(out)
    }

    /// One `WHERE id IN (...)` query per chunk of 900 expanded spellings, projected
    /// to `DRAWER_STRUCTURED_COLUMNS` (no `content`) at `Structured` and
    /// `BitmapOnly` and unprojected at `Full`, decoded as `get_drawer` decodes
    /// a row. Each physical row is returned once, ordered by the first caller
    /// id in `ids` whose spellings include its stored id, then by spelling
    /// priority, not engine row order. Deduplication and ordering use the
    /// stored id (`physical_drawers`), not the decoded `Drawer::id`.
    /// See `DrawerStore::get_drawers_at`.
    fn get_drawers_at(
        &self,
        ids: &[String],
        hydration_level: crate::filter::HydrationLevel,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        // 900 stays below SQLite's 999 bound-parameter ceiling with headroom.
        const CHUNK: usize = 900;
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        // An empty projection is "every column" (`RowStore::query_projected`).
        let columns: &[&str] = match hydration_level {
            crate::filter::HydrationLevel::Structured | crate::filter::HydrationLevel::BitmapOnly => {
                DRAWER_STRUCTURED_COLUMNS
            }
            crate::filter::HydrationLevel::Full => &[],
        };
        let spellings = texts_id_spellings(ids);
        let mut position = std::collections::HashMap::new();
        for (at, id) in ids.iter().enumerate() {
            for (rank, spelling) in crate::id_binding::text_id_spellings(id).into_iter().enumerate() {
                position.entry(spelling).or_insert((at, rank));
            }
        }
        let mut seen = HashSet::new();
        let mut out: Vec<((usize, usize), Drawer)> = Vec::with_capacity(ids.len());
        for chunk in spellings.chunks(CHUNK) {
            let rows = self
                .storage
                .row_store()
                .query_projected(
                    T_DRAWERS,
                    columns,
                    Some(&in_texts(Column::new(T_DRAWERS, "id"), chunk.to_vec())),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            for (stored, drawer) in physical_drawers(&rows, &mut seen)? {
                let at = stored.and_then(|stored| position.get(&stored).copied())
                    .unwrap_or((usize::MAX, usize::MAX));
                out.push((at, drawer));
            }
        }
        out.sort_by_key(|(at, _)| *at);
        Ok(out.into_iter().map(|(_, drawer)| drawer).collect())
    }

    /// Indexed lookup of just the asked lineages; see
    /// `DrawerStore::occupied_lineage_ids` for what counts as occupied
    /// (any row at all).
    ///
    /// Each lineage is asked in both spellings, lower case (`Uuid::to_string`)
    /// and upper case (the Swift port's `UUID.uuidString`), because the column
    /// is compared as text. Rows are matched back by parsed `Uuid`, never by
    /// spelling. Rows whose `lineageID` is not a valid UUID are skipped.
    fn occupied_lineage_ids(
        &self,
        lineage_ids: &[Uuid],
    ) -> Result<crate::drawer_store::LineageOccupancy, LocusKitError> {
        let row_store = self.storage.row_store();
        let lineage_column = Column::new(T_DRAWERS, "lineageID");
        // Both spellings of every distinct lineage in one flat list, so the
        // chunking bound is on bound values, which is what SQLite limits.
        let distinct: std::collections::BTreeSet<Uuid> = lineage_ids.iter().copied().collect();
        let mut spellings: Vec<TypedValue> = Vec::with_capacity(distinct.len() * 2);
        for uuid in &distinct {
            let lower = uuid.hyphenated().to_string();
            spellings.push(TypedValue::Text(lower.to_uppercase()));
            spellings.push(TypedValue::Text(lower));
        }
        let mut occupied = std::collections::HashSet::new();
        let mut rows_read = 0usize;
        for chunk in persistence_kit::in_list_chunks(&spellings) {
            let rows = row_store
                .query_projected(
                    T_DRAWERS,
                    &["lineageID"],
                    Some(&StoragePredicate::In(lineage_column.clone(), chunk.to_vec())),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            rows_read += rows.len();
            for row in &rows {
                if let Ok(uuid) = Uuid::parse_str(&string_value_of(row.get("lineageID"))) {
                    occupied.insert(uuid);
                }
            }
        }
        Ok(crate::drawer_store::LineageOccupancy { lineage_ids: occupied, rows_read })
    }

    /// Indexed lookup of the rows carrying the asked lineages, fully
    /// hydrated; see `DrawerStore::drawers_carrying_lineages`. The lineage
    /// spellings and `IN (...)` chunking are those of `occupied_lineage_ids`.
    fn drawers_carrying_lineages(
        &self,
        lineage_ids: &[Uuid],
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        let row_store = self.storage.row_store();
        let lineage_column = Column::new(T_DRAWERS, "lineageID");
        let distinct: std::collections::BTreeSet<Uuid> = lineage_ids.iter().copied().collect();
        let mut spellings: Vec<TypedValue> = Vec::with_capacity(distinct.len() * 2);
        for uuid in &distinct {
            let lower = uuid.hyphenated().to_string();
            spellings.push(TypedValue::Text(lower.to_uppercase()));
            spellings.push(TypedValue::Text(lower));
        }
        let mut drawers = Vec::new();
        for chunk in persistence_kit::in_list_chunks(&spellings) {
            let rows = row_store
                .query(
                    T_DRAWERS,
                    Some(&StoragePredicate::In(lineage_column.clone(), chunk.to_vec())),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            for row in &rows {
                if let Ok(drawer) = drawer_from_row(row) {
                    drawers.push(drawer);
                }
            }
        }
        Ok(drawers)
    }

    /// Read one currently believed successor by filedAt DESC, id DESC, the
    /// same total order as capture's implicit head over its narrower state set.
    fn living_successor_in_lineage(
        &self,
        lineage_id: &str,
        excluding_id: &str,
    ) -> Result<Option<String>, LocusKitError> {
        // Living means currently believed: `g_state_cluster` is in the
        // declared Cluster-A set (raws 0-3: active, pending, contested,
        // accepted). An undeclared raw reads as `.rejected`, so it is not
        // living.
        let rows = self
            .storage
            .row_store()
            .query(
                T_DRAWERS,
                Some(&StoragePredicate::all(vec![
                    text_id_eq(Column::new(T_DRAWERS, "lineageID"), lineage_id),
                    // The excluded row in every spelling: the lineage match is
                    // spelling-tolerant, so its own twin must not answer.
                    StoragePredicate::Not(Box::new(text_id_eq(Column::new(T_DRAWERS, "id"), excluding_id))),
                    declared_state_raws::membership(
                        Column::new(T_DRAWERS, "g_state_cluster"),
                        declared_state_raws::CURRENTLY_BELIEVED,
                    ),
                ])),
                &[
                    OrderClause::new(Column::new(T_DRAWERS, "filedAt"), OrderDirection::Descending),
                    OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Descending),
                ],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(|r| storage_id_text(r.get("id")).unwrap_or_default()))
    }

    fn drawers_in_wing(&self, wing: &str) -> Result<Vec<Drawer>, LocusKitError> {
        let _tel_start = std::time::Instant::now();

        // Resolve wing name to room node IDs through the node tree, then query
        // drawers by parent_node_id IN (...).
        let room_ids = self.room_node_ids_in_wing(wing)?;
        if room_ids.is_empty() {
            crate::telemetry::emit_drawer_query(&_tel_start, 0, &self.estate_uuid, "wing");
            return Ok(Vec::new());
        }
        // The wing's subtree: its rooms and every chest under them (ADR-026).
        let mut parents = room_ids.clone();
        parents.extend(self.chest_node_ids_in_rooms(&room_ids)?);
        let rows = self.live_drawer_rows_parented_by(&parents)?;
        let drawers = decode_rows_skip_corrupt(&rows, "drawers_in_wing")?;

        crate::telemetry::emit_drawer_query(&_tel_start, drawers.len(), &self.estate_uuid, "wing");
        Ok(drawers)
    }

    fn drawers_in_wing_room(&self, wing: &str, room: &str) -> Result<Vec<Drawer>, LocusKitError> {
        // Resolve wing/room to a room node ID through the node tree.
        let room_id = match self.room_node_id(wing, room)? {
            Some(id) => id,
            None => return Ok(Vec::new()),
        };
        // The room's subtree: drawers parented to the room itself (a room never
        // re-binned) and to every chest under it (ADR-026, spec § 12). One
        // query per parent; the union is sorted once below.
        let mut parents = vec![room_id.clone()];
        parents.extend(self.chest_node_ids_in_room(&room_id)?);
        let mut drawers: Vec<Drawer> = Vec::new();
        for parent in &parents {
            let (rows, _skipped) = self
                .storage
                .row_store()
                .query_skip_corrupt(
                    T_DRAWERS,
                    Some(&StoragePredicate::all(vec![
                        text_id_eq(Column::new(T_DRAWERS, "parent_node_id"), parent),
                        StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
                    ])),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            drawers.extend(decode_rows_skip_corrupt(&rows, "drawers_in_wing_room")?);
        }
        // Three-column sort: (eventTime ASC, content ASC, id ASC), ids
        // case-insensitively (`room_read_id_cmp`).
        drawers.sort_by(|a, b| {
            a.event_time
                .cmp(&b.event_time)
                .then_with(|| a.content.cmp(&b.content))
                .then_with(|| room_read_id_cmp(&a.id, &b.id))
        });
        Ok(drawers)
    }

    fn drawers_by_source(&self, source_file: &str) -> Result<Vec<Drawer>, LocusKitError> {
        let (rows, _skipped) = self
            .storage
            .row_store()
            .query_skip_corrupt(
                T_DRAWERS,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_DRAWERS, "sourceFile"),
                        TypedValue::Text(source_file.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
                ])),
                &[
                    OrderClause::new(
                        Column::new(T_DRAWERS, "chunkIndex"),
                        OrderDirection::Ascending,
                    ),
                    OrderClause::new(Column::new(T_DRAWERS, "eventTime"), OrderDirection::Ascending),
                ],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let drawers = decode_rows_skip_corrupt(&rows, "drawers_by_source")?;

        Ok(drawers)
    }

    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        // Capture start instant before I/O for latency telemetry.
        let _tel_start = std::time::Instant::now();

        // Use query_skip_corrupt so rows with corrupt timestamp columns (e.g.
        // a poison filedAt like "+58432-..." from a bad Vault import or
        // millisecond-vs-seconds epoch confusion) are skipped at the SQLite
        // cursor level and do not abort the entire corpus scan.
        //
        // Three-column stable sort: (eventTime ASC, content ASC, id ASC).
        // content is identical across builds of the same data, breaking
        // eventTime ties before id (the declared TEXT primary key, portable
        // across SQLite + PostgreSQL + InMemory). DESC variants use
        // (eventTime DESC, content DESC, id DESC) — the exact reverse.
        let (rows, _skipped) = self
            .storage
            .row_store()
            .query_skip_corrupt(
                T_DRAWERS,
                None,
                &[
                    OrderClause::new(Column::new(T_DRAWERS, "eventTime"), OrderDirection::Ascending),
                    OrderClause::new(Column::new(T_DRAWERS, "content"), OrderDirection::Ascending),
                    OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Ascending),
                ],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        // decode_rows_skip_corrupt handles any remaining drawer_from_row failures.
        let drawers = decode_rows_skip_corrupt(&rows, "all_drawers")?;


        // Emit query telemetry at the post-query operation boundary.
        crate::telemetry::emit_drawer_query(&_tel_start, drawers.len(), &self.estate_uuid, "all");
        Ok(drawers)
    }

    fn all_drawers_bounded(&self, limit: Option<usize>) -> Result<Vec<Drawer>, LocusKitError> {
        // Bounded corpus scan for the recall locus lane. Passes `limit` to
        // the storage query so only the first `limit` rows (in eventTime,
        // content, id order) are materialised. When `limit` is `None` this is
        // equivalent to `all_drawers()`.
        //
        // This path loads full rows including the content blob: it is the
        // `.full` recall scan. The no-blob `.structured` scan goes through
        // `all_drawers_bounded_projected`, which uses `RowStore::query_projected`
        // to omit the content column.
        //
        // Three-column stable sort: (eventTime ASC, content ASC, id ASC).
        // content breaks eventTime ties before id (TEXT primary key, portable
        // across all backends). DESC variant flips all three directions.
        let _tel_start = std::time::Instant::now();

        let (rows, _skipped) = self
            .storage
            .row_store()
            .query_skip_corrupt(
                T_DRAWERS,
                None,
                &[
                    OrderClause::new(Column::new(T_DRAWERS, "eventTime"), OrderDirection::Ascending),
                    OrderClause::new(Column::new(T_DRAWERS, "content"), OrderDirection::Ascending),
                    OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Ascending),
                ],
                limit,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let drawers = decode_rows_skip_corrupt(&rows, "all_drawers_bounded")?;


        crate::telemetry::emit_drawer_query(
            &_tel_start,
            drawers.len(),
            &self.estate_uuid,
            "all_bounded",
        );
        Ok(drawers)
    }

    fn active_drawers_after(
        &self,
        after_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        // Storage-tier predicate, not an in-memory filter: `tombstonedAt IS
        // NULL` plus, when a cursor is supplied, `id > after_id`. Ordered by
        // `id` ASC with `LIMIT limit` — O(limit) I/O regardless of table
        // size, unlike the trait default (which loads every row via
        // all_drawers() first). See trait doc for the reindex-sweep caller.
        let tombstone_clause =
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt"));
        let pred = match after_id {
            Some(cursor) => StoragePredicate::And(vec![
                tombstone_clause,
                StoragePredicate::Gt(
                    Column::new(T_DRAWERS, "id"),
                    TypedValue::Text(cursor.to_string()),
                ),
            ]),
            None => tombstone_clause,
        };
        let rows = self
            .storage
            .row_store()
            .query(
                T_DRAWERS,
                Some(&pred),
                &[OrderClause::new(
                    Column::new(T_DRAWERS, "id"),
                    OrderDirection::Ascending,
                )],
                Some(limit),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        rows.iter().map(drawer_from_row).collect::<Result<Vec<_>, _>>()
    }

    fn active_corpus_content_ids_limited(
        &self,
        limit: usize,
    ) -> Result<Vec<String>, LocusKitError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let content_kind_mask = 0xFC0i64;
        let dataset_kind = (crate::drawer_operational::ContentKind::Dataset as i64) << 6;
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
            StoragePredicate::Neq(
                Column::new(T_DRAWERS, "content"),
                TypedValue::Text(String::new()),
            ),
            StoragePredicate::Not(Box::new(StoragePredicate::BitwiseEq {
                column: Column::new(T_DRAWERS, "operationalBitmap"),
                expected: dataset_kind,
                mask: content_kind_mask,
            })),
            StoragePredicate::Neq(
                Column::new(T_DRAWERS, "embeddingModelID"),
                TypedValue::Text(
                    crate::dataset_handle::DATASET_HANDLE_EMBEDDING_MODEL_ID.to_string(),
                ),
            ),
        ]);
        // Training order is (filedAt, content, id) ascending. That is the order of
        // the trait default, LOCUSKIT_SPEC, the Swift port's activeCorpusContentIDs
        // and the unbounded active_content_ids in GeniusLocusKit intake. The id key
        // compares as that list does: ASCII case folded, then the stored bytes
        // (`room_read_id_cmp`), so this read is always a prefix of it.
        // An ORDER BY cannot fold case, so the ids are read twice, id ascending and
        // id descending, and `fold_tied_id_runs` re-sorts the runs of rows equal on
        // filedAt and content. Only ids are read: the retraining budget probe never
        // loads document bodies.
        let mut fetch = limit;
        loop {
            let ascending = corpus_content_ids_page(self, &predicate, fetch, OrderDirection::Ascending)?;
            let descending = corpus_content_ids_page(self, &predicate, fetch, OrderDirection::Descending)?;
            // Short of `fetch` rows: the read reached the end, every run is whole.
            let whole = ascending.len() < fetch;
            if let Some(mut ids) = fold_tied_id_runs(&ascending, &descending, whole) {
                ids.truncate(limit);
                return Ok(ids);
            }
            // The last run continues past `fetch` rows: read further until it
            // is whole. Ids only, so the extra read stays cheap.
            fetch = fetch.saturating_mul(2);
        }
    }

    fn all_drawers_bounded_projected(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        // No-blob bounded corpus scan for the `.structured` recall lane.
        // Projects to the structured column set (every drawer column except
        // `content`) via `query_projected`, so the content blob is never read
        // off disk and `drawer_from_row` decodes the absent column to `""`.
        // `limit` is pushed to the storage layer, in (eventTime, content, id)
        // order (spec § 7.3).
        let _tel_start = std::time::Instant::now();

        // Use query_projected_skip_corrupt so corrupt timestamp columns in the
        // structured projection (filedAt is still included; only content is
        // excluded) do not abort the scan. Skipped rows are logged at the
        // storage level; decode_rows_skip_corrupt handles any remaining
        // drawer_from_row failures.
        //
        // Three-column stable sort: (eventTime ASC, content ASC, id ASC) — same
        // deterministic total order as all_drawers_bounded (full path) and
        // all_drawers. content is left out of the projection
        // (DRAWER_STRUCTURED_COLUMNS), but the ORDER BY names the stored
        // column, which the storage sorts on without returning it.
        let (rows, _skipped) = self
            .storage
            .row_store()
            .query_projected_skip_corrupt(
                T_DRAWERS,
                DRAWER_STRUCTURED_COLUMNS,
                None,
                &[
                    OrderClause::new(Column::new(T_DRAWERS, "eventTime"), OrderDirection::Ascending),
                    OrderClause::new(Column::new(T_DRAWERS, "content"), OrderDirection::Ascending),
                    OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Ascending),
                ],
                limit,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let drawers = decode_rows_skip_corrupt(&rows, "all_drawers_bounded_projected")?;


        crate::telemetry::emit_drawer_query(
            &_tel_start,
            drawers.len(),
            &self.estate_uuid,
            "all_bounded_structured",
        );
        Ok(drawers)
    }

    // -----------------------------------------------------------------
    // DESC-ordered bounded scan overrides.
    //
    // The trait defaults for all_drawers_bounded_desc and
    // all_drawers_bounded_projected_desc call all_drawers() then reverse
    // in memory — correct but O(N). These overrides push the ORDER BY
    // Descending + LIMIT directly to the storage layer so only `limit`
    // rows are materialised, matching the efficiency of the ASC path.
    // -----------------------------------------------------------------

    fn all_drawers_bounded_desc(&self, limit: Option<usize>) -> Result<Vec<Drawer>, LocusKitError> {
        // Newest-first bounded scan. Supplies (eventTime DESC, content DESC,
        // id DESC) — the exact reverse of the (eventTime ASC, content ASC,
        // id ASC) total order from all_drawers / all_drawers_bounded. content
        // is identical across builds of the same data; id is the TEXT primary
        // key, portable to PostgreSQL where rowid is undefined.
        let _tel_start = std::time::Instant::now();

        let (rows, _skipped) = self
            .storage
            .row_store()
            .query_skip_corrupt(
                T_DRAWERS,
                None,
                &[
                    OrderClause::new(Column::new(T_DRAWERS, "eventTime"), OrderDirection::Descending),
                    OrderClause::new(Column::new(T_DRAWERS, "content"), OrderDirection::Descending),
                    OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Descending),
                ],
                limit,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let drawers = decode_rows_skip_corrupt(&rows, "all_drawers_bounded_desc")?;

        crate::telemetry::emit_drawer_query(
            &_tel_start,
            drawers.len(),
            &self.estate_uuid,
            "all_bounded_desc",
        );
        Ok(drawers)
    }

    fn all_drawers_bounded_projected_desc(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        // Newest-first no-blob bounded scan. Combines (eventTime DESC, content
        // DESC, id DESC) ordering with the structured projection (content is
        // left out of DRAWER_STRUCTURED_COLUMNS, but the ORDER BY names the
        // stored column, which the storage sorts on without returning it). This
        // is the exact reverse of the ASC projected path.
        // Portable to PostgreSQL, where rowid is undefined.
        let _tel_start = std::time::Instant::now();

        let (rows, _skipped) = self
            .storage
            .row_store()
            .query_projected_skip_corrupt(
                T_DRAWERS,
                DRAWER_STRUCTURED_COLUMNS,
                None,
                &[
                    OrderClause::new(Column::new(T_DRAWERS, "eventTime"), OrderDirection::Descending),
                    OrderClause::new(Column::new(T_DRAWERS, "content"), OrderDirection::Descending),
                    OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Descending),
                ],
                limit,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let drawers = decode_rows_skip_corrupt(&rows, "all_drawers_bounded_projected_desc")?;

        crate::telemetry::emit_drawer_query(
            &_tel_start,
            drawers.len(),
            &self.estate_uuid,
            "all_bounded_structured_desc",
        );
        Ok(drawers)
    }

    fn drawer_ids(&self) -> Result<Vec<RowID>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(T_DRAWERS, None, &[], None, None)
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(|r| string_value_of(r.get("id"))).collect())
    }

    // -----------------------------------------------------------------
    // Bitmap mutation paths
    // -----------------------------------------------------------------

    fn mutate_provenance(
        &self,
        drawer_id: &str,
        new_provenance: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        validate_non_empty(drawer_id, "drawerId")?;
        validate_non_empty(changed_by, "changedBy")?;
        self.gated_column_write(
            drawer_id,
            audit_gate::Column::Provenance,
            new_provenance,
            changed_by,
            reason,
            now,
        )
    }

    fn mutate_adjective(
        &self,
        drawer_id: &str,
        new_adjective: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        validate_non_empty(drawer_id, "drawerId")?;
        validate_non_empty(changed_by, "changedBy")?;
        // I-22 (secret+exportable) is enforced by the gate's basis check in
        // SubstrateLib, so no separate validator runs here.
        self.gated_column_write(
            drawer_id,
            audit_gate::Column::Adjective,
            new_adjective,
            changed_by,
            reason,
            now,
        )
    }

    fn mutate_operational(
        &self,
        drawer_id: &str,
        new_operational: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        validate_non_empty(drawer_id, "drawerId")?;
        validate_non_empty(changed_by, "changedBy")?;
        self.gated_column_write(
            drawer_id,
            audit_gate::Column::Operational,
            new_operational,
            changed_by,
            reason,
            now,
        )
    }

    fn mutate_state(
        &self,
        drawer_id: &str,
        new_state: State,
        via: RowVerb,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        validate_non_empty(drawer_id, "drawerId")?;
        validate_non_empty(changed_by, "changedBy")?;
        // Reads, gate admission, projection write and audit append all run
        // inside one source transaction (`flip_state_in`). A LocusKitError
        // (not found, gate rejection) cannot cross the `StorageResult`
        // closure, so it is threaded out through `failure` and returned as is.
        let mut failure: Option<LocusKitError> = None;
        let result = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            match self.flip_state_in(txn, drawer_id, new_state, via, changed_by, reason, false, now) {
                Ok(()) => Ok(()),
                Err(e) => {
                    failure = Some(e);
                    Err(persistence_kit::error::StorageError::TransactionConflict {
                        detail: "mutate_state failed".to_string(),
                    })
                }
            }
        });
        if let Some(e) = failure {
            return Err(e);
        }
        result.map_err(LocusKitError::Storage)
    }

    fn lineage_chain(&self, drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        Self::lineage_chain_in(&*self.storage.row_store(), drawer_id)
    }

    /// Lineage-wide expunge. The target drawer and every lineage sibling are
    /// read, gated and written inside one serializable transaction. The prior
    /// bitmaps the gate checks, the anchor and the fingerprint input all come from
    /// the row the update replaces, so a write that commits between a read and the
    /// update (an accept that would make the row unexpungeable under S-3, say)
    /// cannot slip past the S-3 check or the gate (LOCUSKIT_SPEC § 5 B-8b). A target
    /// that was ever accepted is refused with `DisciplineViolation`
    /// (LOCUSKIT_SPEC § S-3 protects the row). A refusal raised inside the transaction rolls the
    /// whole expunge back and is returned as the LocusKit error it is. The lineage
    /// chain is read inside the same transaction, so a sibling filed before it
    /// commits is walked (LOCUSKIT_SPEC § 5 B-8b). The caller's unlock is
    /// `sensitivity_ceiling` (LOCUSKIT_SPEC § B-8c): a target whose tier, read up
    /// from the row inside the transaction, is above it is skipped (nothing
    /// written, lineage not walked, `skipped_above_unlock == 1`, no error); a
    /// sibling above it is left byte-identical and counted in
    /// `ExpungeOutcome::skipped_above_unlock`, never named. Under
    /// `exportable_only` (the caller's exportable-only posture, part of its
    /// unlock) a target or sibling whose exportability is not public is skipped
    /// the same way and counted in `ExpungeOutcome::skipped_not_exportable`. A
    /// sibling that was ever accepted, one whose id is not a hyphenated UUID
    /// (LOCUSKIT_SPEC § 5 B-8b), or one the gate refuses, is left byte-identical and
    /// reported in `ExpungeOutcome::refused_sibling_ids`; the target is still
    /// tombstoned. The target and every scrubbed sibling are listed in
    /// `ExpungeOutcome::scrubbed_ids`. With `seal_audit` the target's event,
    /// carrying `reason`, and each scrubbed sibling's event are appended in the
    /// same transaction; without it the target's event is returned for the caller
    /// to seal (§B-2a).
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
        validate_non_empty(drawer_id, "drawerId")?;
        validate_non_empty(changed_by, "changedBy")?;

        let has_canonical_values = self.storage.current_schema_version_for(
            "LocusKitCanonicalFactValues").map_err(LocusKitError::Storage)? > 0;

        let row_uuid = require_uuid(drawer_id, "drawerId")?;

        // Two FieldWrites in one admit call.
        // 1) State slot: shift 0, width 6 → 33 (tombstoned).
        let state_slot = audit_gate::FieldSlot::with_values(
            audit_gate::Column::Adjective,
            0,
            6,
            "state",
            declared_state_raws::DECLARED,
        );
        // 2) Flags slot: shift 24, width 3. Bit 24 = state_extension; bit 25 =
        //    lineage_clustering; bit 26 = dreaming_recalc_required.
        //    Expunge sets bit 26 (the third bit of the 3-bit field,
        //    raw value 0b100) while preserving bits 24-25.
        let flags_slot = audit_gate::FieldSlot::new(audit_gate::Column::Adjective, 24, 3, "flags");
        let id_predicate = |id: &str| StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.to_string())); // id-binding: stored-row key
        let estate_uuid = self.estate_uuid;
        // Built once: generating the families is the costly part of a
        // fingerprint.
        let families = estate_families(&estate_uuid);
        let fingerprint_of = |row: &StorageRow, patch: &dyn Fn(&mut Drawer)| -> Result<TypedValue, LocusKitError> {
            let mut drawer = drawer_from_row(row)?;
            patch(&mut drawer);
            Ok(TypedValue::Blob(families.fingerprint(&drawer).wire_bytes().to_vec()))
        };
        // A refusal raised inside the transaction (a missing drawer, the gate,
        // an undecodable row, an exhausted clock) is carried out as the
        // LocusKit error it is; the transaction itself sees a constraint
        // violation and rolls back.
        let mut refusal: Option<LocusKitError> = None;
        let mut outcome: Option<(Option<substrate_lib::verbs::AuditEvent>, Vec<String>, Vec<String>, usize, usize)> = None;
        let result = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            refusal = None;
            outcome = None;
            let rows = txn.row_store();
            let refuse = |refusal: &mut Option<LocusKitError>, error: LocusKitError| {
                *refusal = Some(error);
                Err(persistence_kit::error::StorageError::ConstraintViolation { detail: "gated expunge refused".to_string() })
            };

            // ── Step 1: gate and scrub the target drawer ──
            let stored = rows.query(T_DRAWERS, Some(&text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id)), &[], None, None)?;
            let Some(row) = preferred_row(&stored, "id", drawer_id) else {
                return refuse(&mut refusal, LocusKitError::DrawerNotFound { id: drawer_id.to_string() });
            };
            let stored_id = storage_id_text(row.get("id")).unwrap_or_default();
            let drawer_id = stored_id.as_str();
            let prior_bitmap = i64_value_of(row.get("adjectiveBitmap"));
            let prior_operational = i64_value_of(row.get("operationalBitmap"));
            let prior = BitmapFields {
                adjective: prior_bitmap as u64,
                operational: prior_operational as u64,
                provenance: i64_value_of(row.get("provenance")) as u64,
            };
            let udc = string_value_of(row.get("udcCode"));
            let anchor = substrate_lib::verbs::LatticeAnchor::udc(&udc);
            // The caller's unlock (LOCUSKIT_SPEC § B-8c). The target's tier is read
            // from the row this transaction will replace and read up, so an off-tier
            // raw (say 40) counts as secret and a tier raised by a write that
            // committed first is seen. A target above the unlock is skipped and
            // counted: no write, no lineage walk, no error. The check runs before
            // S-3, so a skipped record tells the caller nothing about its acceptance
            // history.
            let target_tier =
                crate::adjectives::AdjectiveSensitivity::from_raw_upward(bit_field::extract_field(prior_bitmap, 6, 6));
            if target_tier.raw_value() > sensitivity_ceiling.raw_value() {
                outcome = Some((None, Vec::new(), Vec::new(), 1, 0));
                return Ok(());
            }
            // The exportable-only posture is part of the caller's unlock: a target
            // that is not public (exportability bits 12-17 not exactly 32, so an
            // off-scale raw counts as private) is skipped and counted the same way,
            // read from the same row in the same transaction.
            if exportable_only && !is_public_adjective(prior_bitmap) {
                outcome = Some((None, Vec::new(), Vec::new(), 0, 1));
                return Ok(());
            }
            // LOCUSKIT_SPEC § S-3 protects the row: a drawer that was ever accepted is
            // refused before the gate, inside this transaction, so an accept or an
            // exit from accepted that commits first is seen. A tombstoned target
            // skips the check and meets the gate's own refusal.
            let prior_state = bit_field::extract_field(prior_bitmap, 0, 6);
            if prior_state != State::Tombstoned.raw_value()
                && was_ever_accepted_in(prior_bitmap, prior_operational, Some(row_uuid), txn.audit_log().as_ref())?
            {
                return refuse(&mut refusal, LocusKitError::DisciplineViolation {
                    from: prior_state,
                    to: State::Tombstoned.raw_value(),
                    reason: crate::drawer_store::EVER_ACCEPTED_EXPUNGE_REFUSAL.to_string(),
                });
            }
            let prior_flags_value = bit_field::extract_field(prior_bitmap, 24, 3);
            let new_flags_value = (prior_flags_value & 0b011) | 0b100;
            // One tick per logical mutation.
            let stamp = match crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now) {
                Ok(stamp) => stamp,
                Err(error) => return refuse(&mut refusal, error),
            };
            let event = match audit_gate::admit(
                estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(row_uuid.as_u128()),
                substrate_lib::verbs::NounType::Drawer,
                RowVerb::Tombstone,
                Some(prior),
                Some(anchor),
                &[
                    audit_gate::FieldWrite { slot: state_slot.clone(), value: State::Tombstoned.raw_value() },
                    audit_gate::FieldWrite { slot: flags_slot.clone(), value: new_flags_value },
                ],
                anchor,
                &self.vocabulary,
                stamp,
                changed_by,
                None,
                reason.map(str::to_string),
            ) {
                Ok(event) => event,
                Err(v) => return refuse(&mut refusal,
                    LocusKitError::InvalidContent(format!("expunge rejected by gate: {}", v))),
            };

            let cleared_op = prior_operational & !DrawerFeatureFlags::CLEARED_ON_CONTENT_WRITE;
            let mut update_vals = BTreeMap::new();
            update_vals.insert("adjectiveBitmap".to_string(), TypedValue::Bitmap(event.after_bitmaps.0));
            update_vals.insert("operationalBitmap".to_string(), TypedValue::Bitmap(cleared_op));
            update_vals.insert("content".to_string(), TypedValue::Text(String::new()));
            update_vals.insert("tombstonedAt".to_string(), TypedValue::Timestamp(now));
            insert_cleared_representation(&mut update_vals);
            // Fold the recomputed content_fingerprint into the SAME update
            // (LocusKitSchema v9), from the row read above. Refreshed even
            // though this row becomes tombstoned — see
            // `recomputed_fingerprint`'s doc comment for why a blanket rule
            // beats a per-site judgment call.
            let after_adjective = event.after_bitmaps.0;
            match fingerprint_of(row, &|d| {
                d.adjective_bitmap = after_adjective;
                d.content = String::new();
                d.tombstoned_at = Some(now);
            }) {
                Ok(value) => { update_vals.insert("content_fingerprint".to_string(), value); }
                Err(error) => return refuse(&mut refusal, error),
            }
            rows.update(T_DRAWERS, update_vals, &id_predicate(drawer_id))?;
            if has_canonical_values {
                crate::fact_enumeration::FactCanonicalValueStore::delete_for_source(rows.as_ref(), drawer_id)?;
            }

            // Deletion cascade (§5.3 / SPEC_CONSOLIDATION_VAGUE_RECALL): if this
            // drawer is a vague item (bit 20), clear representedByVague (bit 21) from
            // every constituent before they lose their reference home, in this
            // transaction. One level per death.
            if (prior_operational & DrawerFeatureFlags::IS_VAGUE) != 0 {
                let tunnel_pred = StoragePredicate::And(vec![
                    text_id_eq(Column::new(T_TUNNELS, "sourceDrawerId"), drawer_id),
                    StoragePredicate::Eq(Column::new(T_TUNNELS, "label"), TypedValue::Text("_consolidated_from".to_string())),
                    StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                ]);
                for tr in rows.query(T_TUNNELS, Some(&tunnel_pred), &[], None, None)? {
                    let Some(constituent_id) = opt_string_value_of(tr.get("targetDrawerId")) else { continue };
                    let constituents = rows.query(T_DRAWERS,
                        Some(&text_id_eq(Column::new(T_DRAWERS, "id"), &constituent_id)), &[], None, None)?;
                    for constituent in &constituents {
                        let cleared = i64_value_of(constituent.get("operationalBitmap"))
                            & !DrawerFeatureFlags::REPRESENTED_BY_VAGUE;
                        rows.update(T_DRAWERS, BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(cleared))]),
                            &id_predicate(&storage_id_text(constituent.get("id")).unwrap_or_default()))?;
                    }
                }
            }

            // Record head drawer in the erasure ledger.
            record_erasure(rows.as_ref(), drawer_id, stamp)?;

            // ── Step 2: walk every lineage sibling ──
            // The chain is read here, through this transaction's rows, so a
            // sibling filed before the transaction is walked (LOCUSKIT_SPEC §
            // 5 B-8b). The unlock check runs first; a sibling above the caller's
            // unlock is left untouched without reaching the gate, and is
            // counted, not named. A sibling within the unlock that has no
            // hyphenated UUID id, or that was ever accepted (S-3), is refused;
            // the rest are evaluated by the gate: admitted siblings are
            // scrubbed, refused siblings are left untouched and collected for
            // the outcome.
            let mut lineage_ids = match Self::lineage_chain_in(rows.as_ref(), drawer_id) {
                Ok(ids) => ids,
                Err(error) => return refuse(&mut refusal, error),
            };
            // A second physical spelling is guarded as a sibling, never scrubbed
            // by a widened UPDATE that could bypass its unlock or acceptance.
            for candidate in &stored {
                let id = storage_id_text(candidate.get("id")).unwrap_or_default();
                if !lineage_ids.contains(&id) { lineage_ids.push(id); }
            }
            let mut refused_sibling_ids: Vec<String> = Vec::new();
            let mut scrubbed_ids: Vec<String> = vec![drawer_id.to_string()];
            let mut skipped_above_unlock = 0usize;
            let mut skipped_not_exportable = 0usize;
            for sibling_id in &lineage_ids {
                if sibling_id == drawer_id {
                    continue;
                }
                let sib_rows = rows.query(T_DRAWERS, Some(&id_predicate(sibling_id)), &[], Some(1), None)?;
                let Some(sib_row) = sib_rows.first() else { continue };
                let sib_bitmap = i64_value_of(sib_row.get("adjectiveBitmap"));
                let sib_operational = i64_value_of(sib_row.get("operationalBitmap"));
                let sib_state = bit_field::extract_field(sib_bitmap, 0, 6);

                // The caller's unlock (§ B-8c): a sibling whose tier, read up
                // (an off-tier raw is never read as normal), exceeds the
                // caller's unlock is skipped: left byte-identical (no content
                // write, no state write, no audit append, no erasure-ledger
                // entry) and counted, never named. A caller bounded at
                // Elevated cannot tombstone rows above that tier through the
                // lineage cascade, even when the target is within its unlock.
                let sib_tier =
                    crate::adjectives::AdjectiveSensitivity::from_raw_upward(bit_field::extract_field(sib_bitmap, 6, 6));
                if sib_tier.raw_value() > sensitivity_ceiling.raw_value() {
                    skipped_above_unlock += 1;
                    continue;
                }
                // The exportable-only posture (§ B-8c): under it, a sibling
                // within the tier that is not public is skipped the same way,
                // left byte-identical and counted, never named. Checked before
                // the already-tombstoned re-zero, as the tier is.
                if exportable_only && !is_public_adjective(sib_bitmap) {
                    skipped_not_exportable += 1;
                    continue;
                }

                let sib_cleared_op = sib_operational & !DrawerFeatureFlags::CLEARED_ON_CONTENT_WRITE;
                let mut vals = BTreeMap::new();
                vals.insert("content".to_string(), TypedValue::Text(String::new()));
                vals.insert("operationalBitmap".to_string(), TypedValue::Bitmap(sib_cleared_op));
                insert_cleared_representation(&mut vals);
                let sib_event = if sib_state == State::Tombstoned.raw_value() {
                    // Already tombstoned — just ensure content is empty. The
                    // fingerprint refresh is best-effort: a sibling row that
                    // does not decode is still scrubbed.
                    if let Ok(value) = fingerprint_of(sib_row, &|d| d.content = String::new()) {
                        vals.insert("content_fingerprint".to_string(), value);
                    }
                    None
                } else {
                    // Gate the sibling through the state machine. A sibling
                    // whose id is not a hyphenated UUID has no audit row key,
                    // so it can be neither gated nor checked for S-3 in its
                    // trail: it is refused, left byte-identical and reported,
                    // and the target is still erased (LOCUSKIT_SPEC § 5 B-8b). The
                    // hyphenated form is Swift's `UUID(uuidString:)`;
                    // `require_uuid` alone would also take 32 bare hex digits,
                    // braces or a urn prefix.
                    let Some(sib_uuid) = hyphenated_uuid(sibling_id) else {
                        refused_sibling_ids.push(sibling_id.to_string());
                        continue;
                    };
                    // LOCUSKIT_SPEC § S-3 protects the row: a sibling that was
                    // ever accepted is refused like an accepted one, left
                    // byte-identical and reported in refused_sibling_ids.
                    if was_ever_accepted_in(sib_bitmap, sib_operational, Some(sib_uuid), txn.audit_log().as_ref())? {
                        refused_sibling_ids.push(sibling_id.to_string());
                        continue;
                    }
                    let sib_prior = BitmapFields {
                        adjective: sib_bitmap as u64,
                        operational: sib_operational as u64,
                        provenance: i64_value_of(sib_row.get("provenance")) as u64,
                    };
                    let sib_udc = string_value_of(sib_row.get("udcCode"));
                    let sib_anchor = substrate_lib::verbs::LatticeAnchor::udc(&sib_udc);
                    let sib_new_flags = (bit_field::extract_field(sib_bitmap, 24, 3) & 0b011) | 0b100;
                    let sib_stamp = match self.hlc.lock().unwrap().send(now) {
                        Ok(stamp) => stamp,
                        Err(error) => {
                            refusal = Some(LocusKitError::HlcCounterExhausted);
                            return Err(crate::inbound_sync::clock_refusal(error));
                        }
                    };
                    let Ok(sib_event) = audit_gate::admit(
                        estate_uuid.as_u128(),
                        substrate_lib::verbs::RowId(sib_uuid.as_u128()),
                        substrate_lib::verbs::NounType::Drawer,
                        RowVerb::Tombstone,
                        Some(sib_prior),
                        Some(sib_anchor),
                        &[
                            audit_gate::FieldWrite { slot: state_slot.clone(), value: State::Tombstoned.raw_value() },
                            audit_gate::FieldWrite { slot: flags_slot.clone(), value: sib_new_flags },
                        ],
                        sib_anchor,
                        &self.vocabulary,
                        sib_stamp,
                        changed_by,
                        None,
                        Some(format!("lineage expunge cascade from {}", drawer_id)),
                    ) else {
                        // Gate rejected the state transition. An ever-accepted sibling
                        // never reaches the gate (S-3 check above), so this is the
                        // table's own refusal of any other state. A refused gate is a
                        // refusal, not a partial apply: the sibling is left
                        // byte-identical: no content write, no state write, no audit
                        // append, and no erasure-ledger record. A ledgered id is an
                        // erased drawer, and the inbound sync seam refuses every write
                        // to it (ERASED_DRAWER_WRITE_REFUSAL), so a ledger record alone
                        // would lock the live sibling against sync. The refusal is
                        // carried to the caller via ExpungeOutcome::refused_sibling_ids;
                        // the walk continues over the remaining lineage members.
                        refused_sibling_ids.push(sibling_id.to_string());
                        continue;
                    };
                    let sib_after = sib_event.after_bitmaps.0;
                    vals.insert("adjectiveBitmap".to_string(), TypedValue::Bitmap(sib_after));
                    vals.insert("tombstonedAt".to_string(), TypedValue::Timestamp(now));
                    // Best-effort, as for the tombstoned branch above.
                    if let Ok(value) = fingerprint_of(sib_row, &|d| {
                        d.adjective_bitmap = sib_after;
                        d.content = String::new();
                        d.tombstoned_at = Some(now);
                    }) {
                        vals.insert("content_fingerprint".to_string(), value);
                    }
                    Some(sib_event)
                };
                rows.update(T_DRAWERS, vals, &id_predicate(sibling_id))?;
                if has_canonical_values {
                    crate::fact_enumeration::FactCanonicalValueStore::delete_for_source(rows.as_ref(), sibling_id)?;
                }
                if let (true, Some(sib_event)) = (seal_audit, sib_event) {
                    txn.audit_log().append(pk_audit_event_from(&sib_event))?;
                }
                // The sibling is scrubbed in place above (content emptied,
                // state tombstoned, tombstonedAt stamped); record it in the
                // erasure ledger. The inbound sync seam refuses every write to
                // a ledgered or tombstoned drawer (ERASED_DRAWER_WRITE_REFUSAL),
                // so a peer's copy cannot bring the content back. Skipped
                // (unlock) and refused (id, S-3, gate) siblings never reach
                // this point (they `continue` above): they are live, and a
                // ledger record would lock them against sync.
                record_erasure(rows.as_ref(), sibling_id, stamp)?;
                scrubbed_ids.push(sibling_id.to_string());
            }

            if seal_audit {
                txn.audit_log().append(pk_audit_event_from(&event))?;
            }
            outcome = Some((Some(event), refused_sibling_ids, scrubbed_ids, skipped_above_unlock, skipped_not_exportable));
            Ok(())
        });
        if let Some(error) = refusal { return Err(error); }
        result.map_err(LocusKitError::Storage)?;
        let (event, refused_sibling_ids, scrubbed_ids, skipped_above_unlock, skipped_not_exportable) = outcome.ok_or_else(|| LocusKitError::DatabaseUnavailable(
            "expunge transaction committed without an outcome".to_string()))?;
        Ok(crate::drawer_store::ExpungeOutcome { event, refused_sibling_ids, scrubbed_ids, skipped_above_unlock, skipped_not_exportable })
    }

    fn seal_expunge_audit(
        &self,
        event: &substrate_lib::verbs::AuditEvent,
    ) -> Result<(), LocusKitError> {
        // Append the gate-produced success event produced earlier by
        // expunge_gated(seal_audit: false). This is the §B-2a success seal:
        // storage (step 1) + cross-kit delete (step 2) both succeeded.
        self.storage
            .audit_log()
            .append(pk_audit_event_from(event))
            .map_err(LocusKitError::Storage)
    }

    fn seal_expunge_orphan_audit(
        &self,
        drawer_id: &str,
        success_event: &substrate_lib::verbs::AuditEvent,
        changed_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        // Construct an "expungeOrphan" audit event to record the partial
        // expunge honestly: storage tombstoned+scrubbed (step 1 succeeded),
        // but the cross-kit vector delete (step 2) failed. The verb string
        // "expungeOrphan" is preserved in the substrate audit trail for
        // forensic inspection; verb_from_str maps it to
        // UnifiedAuditVerb::Expunge in the unified log so downstream
        // consumers see the storage-level expunge without requiring a
        // distinct ARIA verb.
        let _ = drawer_id; // rowId is carried by success_event.row_id
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        let event_id = substrate_lib::audit_gate::content_id(
            success_event.estate_uuid,
            success_event.row_id,
            &stamp,
            "expungeOrphan",
            success_event.after_bitmaps,
            success_event.after_lattice_anchor.clone(),
        );
        let orphan = substrate_lib::verbs::AuditEvent {
            event_id,
            estate_uuid: success_event.estate_uuid,
            row_id: success_event.row_id,
            hlc: stamp,
            verb: "expungeOrphan".to_string(),
            before_bitmaps: success_event.before_bitmaps,
            after_bitmaps: success_event.after_bitmaps,
            before_lattice_anchor: success_event.before_lattice_anchor.clone(),
            after_lattice_anchor: success_event.after_lattice_anchor.clone(),
            actor: changed_by.to_string(),
            // orphan events have no caller-supplied reason.
            reason: None,
        };
        self.storage
            .audit_log()
            .append(pk_audit_event_from(&orphan))
            .map_err(LocusKitError::Storage)
    }

    fn seal_expunge_orphan_for_sweep(
        &self,
        drawer_id: &str,
        changed_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        // Build a synthetic "expungeOrphan" audit event from the drawer's
        // current on-disk state. The original step-1 gate event was lost
        // (crash window or double-failure); we reconstruct using the
        // tombstoned drawer's current bitmaps.
        //
        // "before_bitmaps" is set to None (unknown) because the pre-tombstone
        // snapshot is unavailable. The audit event accurately records the
        // expunge happened and the vector orphan state; the missing before
        // bitmaps are acceptable for crash-recovery forensics.
        //
        // The bitmaps and the anchor come from ONE read of the row, and that
        // read and the append share one serializable transaction, so the event
        // records bitmaps the row held together at the moment it is sealed
        // (LOCUSKIT_SPEC § 5 B-8a). This path admits no gate (the row is already tombstoned).
        let row_uuid = require_uuid(drawer_id, "drawerId")?;
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        let estate_uuid = self.estate_uuid;
        let mut missing = false;
        let result = self.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            missing = false;
            let rows = txn.row_store().query(T_DRAWERS, Some(&text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id)), &[], None, None)?;
            let Some(row) = preferred_row(&rows, "id", drawer_id) else {
                missing = true;
                return Err(persistence_kit::error::StorageError::ConstraintViolation {
                    detail: "orphan seal: drawer not found".to_string() });
            };
            let udc = string_value_of(row.get("udcCode"));
            let anchor = substrate_lib::verbs::LatticeAnchor::udc(&udc);
            let after_bitmaps: (i64, i64, i64) = (i64_value_of(row.get("adjectiveBitmap")),
                i64_value_of(row.get("operationalBitmap")), i64_value_of(row.get("provenance")));
            let event_id = substrate_lib::audit_gate::content_id(
                estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(row_uuid.as_u128()),
                &stamp,
                "expungeOrphan",
                after_bitmaps,
                anchor.clone(),
            );
            let orphan = substrate_lib::verbs::AuditEvent {
                event_id,
                estate_uuid: estate_uuid.as_u128(),
                row_id: substrate_lib::verbs::RowId(row_uuid.as_u128()),
                hlc: stamp,
                verb: "expungeOrphan".to_string(),
                before_bitmaps: None,       // pre-tombstone snapshot unavailable (sweep path)
                after_bitmaps,
                before_lattice_anchor: None, // pre-tombstone anchor unavailable (sweep path)
                after_lattice_anchor: anchor,
                actor: changed_by.to_string(),
                // sweep-path orphan events have no caller-supplied reason.
                reason: None,
            };
            txn.audit_log().append(pk_audit_event_from(&orphan))
        });
        if missing { return Err(LocusKitError::DrawerNotFound { id: drawer_id.to_string() }); }
        result.map_err(LocusKitError::Storage)
    }

    /// Write (or clear, with `None`) one drawer's SSC facts (Encoder Rerank
    /// Program §6). A direct column write like the subject line: no audit
    /// event, no supersession cascade, no lifecycle/lineage field, no content
    /// digest bump. Returns the count of rows updated (0 = drawer not found).
    /// The preferred row is read and written in one serializable source
    /// transaction; `now` is the caller's instant for its derived rows.
    fn set_ssc_facts(&self, drawer_id: &str, facts: Option<&str>, now: i64) -> Result<usize, LocusKitError> {
        if drawer_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "drawerId must not be empty".to_string(),
            ));
        }
        if facts == Some("") {
            return Err(LocusKitError::InvalidContent(
                "ssc_facts must be None or non-empty".to_string(),
            ));
        }
        let id_pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        let mut updated_rows = 0usize;
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rows = txn.row_store();
            updated_rows = 0;
            let candidates = rows.query(T_DRAWERS, Some(&id_pred), &[], None, None)?;
            let Some(row) = preferred_row(&candidates, "id", drawer_id) else { return Ok(()) };
            let predicate = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
            let value = facts.map(|f| TypedValue::Text(f.to_string())).unwrap_or(TypedValue::Null);
            updated_rows = rows.update(T_DRAWERS, BTreeMap::from([("ssc_facts".to_string(), value)]), &predicate)?;
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(updated_rows)
    }

    fn update_dataset_content(&self, drawer_id: &str, content: &str, now: i64) -> Result<usize, LocusKitError> {
        self.update_dataset_content_core(drawer_id, content, now)
    }

    /// Set bit 27 (`SPAN_INDEXED`) on one drawer after its span rows were
    /// written under the active encoder model. A DERIVED SIGNAL write (the
    /// duty owns it): no audit event, no cascade, no digest bump.
    /// Read-modify-write like `set_anomalous_flag`; returns 0 when the
    /// drawer is not found or the bit is already set. `now` is the caller's
    /// instant for the source transaction's derived rows.
    fn set_span_indexed_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError> {
        if drawer_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "drawerId must not be empty".to_string(),
            ));
        }
        // Read and write in one serializable source transaction, so a bit a peer
        // set between the read and the write (bit 31 `EVER_ACCEPTED`) is never
        // dropped (LOCUSKIT_SPEC § operationalBitmap bit 31: everAccepted).
        let id_pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        let mut updated_rows = 0usize;
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rows = txn.row_store();
            updated_rows = 0;
            let candidates = rows.query(T_DRAWERS, Some(&id_pred), &[], None, None)?;
            let Some(row) = preferred_row(&candidates, "id", drawer_id) else {
                return Ok(());
            };
            let id_pred = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
            let current_op = i64_value_of(row.get("operationalBitmap"));
            let updated_op = current_op | DrawerFeatureFlags::SPAN_INDEXED;
            if updated_op == current_op {
                return Ok(());
            }
            updated_rows = rows.update(T_DRAWERS,
                BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(updated_op))]), &id_pred)?;
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(updated_rows)
    }

    /// The span-encode duty's work items: active drawers with non-empty content
    /// whose bit 27 is clear, ordered by id, at most `limit`, resuming after
    /// `after_drawer_id`. Empty-content active rows (gate-rejected erasure
    /// scrubs) carry nothing to encode and are excluded.
    fn span_index_debt_batch(
        &self,
        limit: usize,
        after_drawer_id: Option<&str>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        let mut clauses = vec![span_index_debt_predicate()];
        if let Some(after) = after_drawer_id {
            clauses.push(StoragePredicate::Gt(
                Column::new(T_DRAWERS, "id"),
                TypedValue::Text(after.to_string()),
            ));
        }
        let predicate = StoragePredicate::And(clauses);
        let (rows, _skipped) = self
            .storage
            .row_store()
            .query_skip_corrupt(
                T_DRAWERS,
                Some(&predicate),
                &[OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Ascending)],
                Some(limit),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        decode_rows_skip_corrupt(&rows, "span_index_debt_batch")
    }

    /// Count of active, non-empty drawers whose bit 27 is clear: the span-encode
    /// drain's `pending`. A single `COUNT(*)` query (`RowStore::count`) rather
    /// than materialising and decoding every matching row, because this duty
    /// polls on a five-second cadence. The predicate goes in as `Literal`, so
    /// SQLite answers from `idx_drawers_span_debt_count` alone; with bound values
    /// it re-checked `content != ''` against every owed drawer's table row.
    fn count_span_index_debt(&self) -> Result<usize, LocusKitError> {
        self.storage
            .row_store()
            .count(T_DRAWERS, Some(&StoragePredicate::Literal(Box::new(span_index_debt_predicate()))))
            .map_err(LocusKitError::Storage)
    }

    /// Set or clear bit 14 (`FACT_VECTORS_INDEXED_FLAG`) on one kg-fact
    /// row: set after the fact's two span vectors were written under the
    /// active encoder model, cleared after they were deleted. A DERIVED
    /// SIGNAL write, the same class as drawer bit 27 (`set_span_indexed_at`):
    /// no audit event, no cascade. Read-modify-write in one serializable
    /// transaction so a concurrent gated write (a withdrawal) cannot
    /// interleave between the read and the write. Returns 0 when the fact
    /// is not found or the bit already had the requested value; 1 on a
    /// write.
    fn set_fact_vectors_indexed(&self, fact_id: &str, indexed: bool) -> Result<usize, LocusKitError> {
        validate_non_empty(fact_id, "factID")?;
        let mut updated_rows = 0usize;
        self.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            let rs = txn.row_store();
            let id_pred = StoragePredicate::Eq(
                Column::new(T_KG_FACTS, "id"),
                TypedValue::Text(fact_id.to_string()),
            );
            let rows = rs.query(T_KG_FACTS, Some(&id_pred), &[], Some(1), None)?;
            let Some(row) = rows.first() else {
                updated_rows = 0;
                return Ok(());
            };
            let current = i64_value_of(row.get("operationalBitmap"));
            let updated = if indexed {
                current | KGFact::FACT_VECTORS_INDEXED_FLAG
            } else {
                current & !KGFact::FACT_VECTORS_INDEXED_FLAG
            };
            if updated == current {
                updated_rows = 0;
                return Ok(());
            }
            updated_rows = rs.update(
                T_KG_FACTS,
                BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(updated))]),
                &id_pred,
            )?;
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(updated_rows)
    }

    /// The span-encode duty's fact work items: ACTIVE kg-facts (the declared
    /// Cluster-A raws 0-3, `declared_state_raws::CURRENTLY_BELIEVED`) whose
    /// bit 14 is clear, ordered by id ascending, at most `limit`, resuming
    /// after `after_fact_id` when paging. Bit 14 is never set on insert and is
    /// cleared on every active fact by encoder activation, so this predicate
    /// is the whole fact re-encode policy.
    fn fact_vector_debt_batch(
        &self,
        limit: usize,
        after_fact_id: Option<&str>,
    ) -> Result<Vec<KGFact>, LocusKitError> {
        let mut clauses = vec![fact_vector_debt_query()];
        if let Some(after) = after_fact_id {
            clauses.push(StoragePredicate::Gt(
                Column::new(T_KG_FACTS, "id"),
                TypedValue::Text(after.to_string()),
            ));
        }
        let rows = self
            .storage
            .row_store()
            .query(
                T_KG_FACTS,
                Some(&StoragePredicate::And(clauses)),
                &[OrderClause::new(Column::new(T_KG_FACTS, "id"), OrderDirection::Ascending)],
                Some(limit),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(kg_fact_from_row).collect())
    }

    /// Count of active kg-facts whose bit 14 is clear: the `facts.vectors`
    /// drain lane's `pending`. A single `COUNT(*)`, like
    /// `count_span_index_debt`, served by the partial index
    /// `idx_kg_facts_vector_debt_count` (its terms ride in `Literal`, raws
    /// 0-15 with bit 14 clear) with the declared Cluster A membership (raws
    /// 0-3) ANDed on, so an undeclared raw 4-15 the index holds is not counted.
    fn count_fact_vector_debt(&self) -> Result<usize, LocusKitError> {
        // The index's own terms ride in `Literal`, so the count reads
        // `idx_kg_facts_vector_debt_count` alone; the declared membership is
        // bound outside it. The index covers both predicate columns, so no
        // table row is read for the membership either.
        self.storage
            .row_store()
            .count(
                T_KG_FACTS,
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::Literal(Box::new(fact_vector_debt_predicate())),
                    declared_state_raws::membership(
                        Column::new(T_KG_FACTS, "g_state_cluster"),
                        declared_state_raws::CURRENTLY_BELIEVED,
                    ),
                ])),
            )
            .map_err(LocusKitError::Storage)
    }

    /// Ids of RETIRED kg-facts (any raw outside the declared Cluster A, so an
    /// undeclared raw counts as retired) whose bit 14 is still set: every
    /// retire here sets the bit, and it stays set until the rows are deleted
    /// under every encoder lane, by the fact withdrawal verb or, for a retire
    /// that cannot reach SynapseKit (the extraction publication's replacement
    /// retire) or whose delete failed, by the span-encode duty's sweep, which
    /// reads this. Ordered by id ascending, at most `limit`, resuming after
    /// `after_fact_id` when paging (the sweep's cursor, so a holder whose
    /// delete keeps failing cannot hold back the ones behind it).
    ///
    /// Two reads, merged: the indexed raws 16 and above, and the undeclared
    /// raws 4-15 that sit below the index's floor. The raw sets are disjoint
    /// and each read is id-ordered and capped at `limit`, so the first `limit`
    /// of the merged ids are contained in the two reads.
    fn retired_fact_vector_holders(
        &self,
        limit: usize,
        after_fact_id: Option<&str>,
    ) -> Result<Vec<String>, LocusKitError> {
        let mut indexed = vec![retired_fact_vector_holder_predicate()];
        let mut below_b = vec![
            declared_state_raws::membership(
                Column::new(T_KG_FACTS, "g_state_cluster"),
                declared_state_raws::UNDECLARED_BELOW_B,
            ),
            StoragePredicate::BitmaskAll {
                column: Column::new(T_KG_FACTS, "operationalBitmap"),
                mask: KGFact::FACT_VECTORS_INDEXED_FLAG,
            },
        ];
        if let Some(after) = after_fact_id {
            let resume = || {
                StoragePredicate::Gt(
                    Column::new(T_KG_FACTS, "id"),
                    TypedValue::Text(after.to_string()),
                )
            };
            indexed.push(resume());
            below_b.push(resume());
        }
        let page = |clauses: Vec<StoragePredicate>| -> Result<Vec<String>, LocusKitError> {
            let rows = self
                .storage
                .row_store()
                .query(
                    T_KG_FACTS,
                    Some(&StoragePredicate::And(clauses)),
                    &[OrderClause::new(Column::new(T_KG_FACTS, "id"), OrderDirection::Ascending)],
                    Some(limit),
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            Ok(rows.iter().map(|row| string_value_of(row.get("id"))).filter(|id| !id.is_empty()).collect())
        };
        let mut ids = page(indexed)?;
        ids.extend(page(below_b)?);
        ids.sort();
        ids.truncate(limit);
        Ok(ids)
    }

    /// Count of retired kg-facts still holding span vectors (bit 14 set):
    /// the indexed raws 16 and above plus the undeclared raws 4-15. Part of
    /// the span-encode duty's debt so the duty runs to delete them; not part
    /// of the `facts.vectors` lane, which counts facts owed vectors.
    fn count_retired_fact_vector_holders(&self) -> Result<usize, LocusKitError> {
        // The indexed half reads `idx_kg_facts_vector_holders_bytes` alone (`Literal`;
        // with bound values SQLite re-checked each holder's bitmap in its table
        // row). The undeclared half is a plain read: `Literal` refuses `IN`.
        let indexed = self
            .storage
            .row_store()
            .count(T_KG_FACTS, Some(&StoragePredicate::Literal(Box::new(retired_fact_vector_holder_predicate()))))
            .map_err(LocusKitError::Storage)?;
        let below_b = self
            .storage
            .row_store()
            .count(
                T_KG_FACTS,
                Some(&StoragePredicate::And(vec![
                    declared_state_raws::membership(
                        Column::new(T_KG_FACTS, "g_state_cluster"),
                        declared_state_raws::UNDECLARED_BELOW_B,
                    ),
                    StoragePredicate::BitmaskAll {
                        column: Column::new(T_KG_FACTS, "operationalBitmap"),
                        mask: KGFact::FACT_VECTORS_INDEXED_FLAG,
                    },
                ])),
            )
            .map_err(LocusKitError::Storage)?;
        Ok(indexed + below_b)
    }

    fn set_facts_extracted_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError> {
        if drawer_id.is_empty() {
            return Err(LocusKitError::InvalidContent("drawerId must not be empty".into()));
        }
        let predicate = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        // Read and write in one serializable source transaction, so a bit a peer
        // set between the read and the write (bit 31 `EVER_ACCEPTED`) is never
        // dropped (LOCUSKIT_SPEC § operationalBitmap bit 31: everAccepted).
        let mut updated_rows = 0usize;
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rows = txn.row_store();
            updated_rows = 0;
            let candidates = rows.query(T_DRAWERS, Some(&predicate), &[], None, None)?;
            let Some(row) = preferred_row(&candidates, "id", drawer_id) else { return Ok(()) };
            let predicate = StoragePredicate::And(vec![predicate.clone(),
                StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())), // id-binding: stored-row key
            ]);
            let current = i64_value_of(row.get("operationalBitmap"));
            let updated = current | DrawerFeatureFlags::FACTS_EXTRACTED;
            if updated == current { return Ok(()); }
            updated_rows = rows.update(T_DRAWERS,
                BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(updated))]), &predicate)?;
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(updated_rows)
    }

    fn set_facts_extracted_if_content_matches(
        &self, drawer_id: &str, expected_content: &str, now: i64
    ) -> Result<usize, LocusKitError> {
        if drawer_id.is_empty() {
            return Err(LocusKitError::InvalidContent("drawerId must not be empty".into()));
        }
        let predicate = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        // Read and write in one serializable source transaction, so a bit a peer
        // set between the read and the write (bit 31 `EVER_ACCEPTED`) is never
        // dropped (LOCUSKIT_SPEC § operationalBitmap bit 31: everAccepted). The
        // write is guarded by the compare-and-set predicate, and by bit 28 still being clear.
        let mut updated_rows = 0usize;
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rows = txn.row_store();
            updated_rows = 0;
            let candidates = rows.query(T_DRAWERS, Some(&predicate), &[], None, None)?;
            let Some(row) = preferred_row(&candidates, "id", drawer_id) else { return Ok(()) };
            let predicate = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())), // id-binding: stored-row key
                StoragePredicate::Eq(Column::new(T_DRAWERS, "content"), TypedValue::Text(expected_content.into())),
                StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
            ]);
            if rows.count(T_DRAWERS, Some(&predicate))? == 0 { return Ok(()) }
            let current = i64_value_of(row.get("operationalBitmap"));
            let updated = current | DrawerFeatureFlags::FACTS_EXTRACTED;
            if updated == current { updated_rows = 1; return Ok(()); }
            let guarded = StoragePredicate::And(vec![predicate.clone(), StoragePredicate::BitmaskNone {
                column: Column::new(T_DRAWERS, "operationalBitmap"), mask: DrawerFeatureFlags::FACTS_EXTRACTED }]);
            updated_rows = rows.update(T_DRAWERS,
                BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(updated))]), &guarded)?;
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(updated_rows)
    }

    fn publish_extracted_facts(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, facts: &[KGFact], now: i64) -> Result<Option<usize>, LocusKitError> {
        for fact in facts {
            validate_non_empty(&fact.subject, "subject")?;
            validate_non_empty(&fact.predicate, "predicate")?;
            validate_non_empty(&fact.object, "object")?;
            if fact.source_drawer_id != source_id || fact.extraction_schema_version.is_empty() {
                return Err(LocusKitError::InvalidContent("extraction publication source mismatch".into()));
            }
        }
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        let mut result = None;
        // A gate refusal cannot cross the `StorageResult` closure: it is
        // threaded out through `failure` and returned as is.
        let mut failure: Option<LocusKitError> = None;
        let transaction = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rs = txn.row_store();
            // Content and eligibility must not redirect a request to another copy.
            let source_predicate = text_id_eq(Column::new(T_DRAWERS, "id"), source_id);
            let sources = rs.query(T_DRAWERS, Some(&source_predicate), &[], None, None)?;
            let Some(source) = preferred_row(&sources, "id", source_id) else { return Ok(()) };
            let source_predicate = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(source.get("id")).unwrap_or_default())), // id-binding: stored-row key
                StoragePredicate::Eq(Column::new(T_DRAWERS, "content"), TypedValue::Text(expected_content.into())),
                fact_extraction_source_predicate(),
            ]);
            if rs.count(T_DRAWERS, Some(&source_predicate))? == 0 { return Ok(()) }
            let registry = rs.query("fact_extractor_models", Some(&StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("fact_extractor_models", "recipe_id"), TypedValue::Text(recipe_id.into())),
                StoragePredicate::BitmaskAll { column: Column::new("fact_extractor_models", "is_active"), mask: crate::fact_extractor_model_store::FactExtractorModelRow::ACTIVE_FLAG },
            ])), &[], Some(1), None)?;
            if registry.is_empty() { return Ok(()); }
            let op = i64_value_of(source.get("operationalBitmap"));
            if op & DrawerFeatureFlags::FACTS_EXTRACTED != 0 { result = Some(0); return Ok(()); }
            let history = rs.query(T_KG_FACTS, Some(&text_id_eq(Column::new(T_KG_FACTS, "sourceDrawerID"), source_id)), &[], None, None)?;
            let mut filed = 0;
            let mut ids: std::collections::HashSet<_> = history.iter().map(|row| string_value_of(row.get("id"))).collect();
            let inactive_ids: std::collections::HashSet<_> = history.iter()
                .filter(|row| !declared_state_raws::is_currently_believed(i64_value_of(row.get("adjectiveBitmap")) & 63))
                .map(|row| string_value_of(row.get("id"))).collect();
            let anchor = substrate_lib::verbs::LatticeAnchor::udc_qid(
                &string_value_of(source.get("udcCode")), &string_value_of(source.get("wikidataQID")));
            let mut seen = std::collections::HashSet::new();
            for fact in facts {
                if !seen.insert(fact.id.clone()) { continue; }
                if !ids.insert(fact.id.clone()) {
                    // The id is stored: the identity refresh (LOCUSKIT_SPEC
                    // § FACT_EXTRACTION). Only an active-cluster machine row
                    // naming the same claim is refreshed; any other row is left
                    // as it is.
                    if let Some(existing) = history.iter().find(|row| string_value_of(row.get("id")) == fact.id) {
                        if is_refreshable_fact_row(existing) && same_stored_claim(existing, fact) {
                            if let Err(error) = self.refresh_stored_fact(existing, fact, None, None, txn, stamp, anchor, "fact-extraction-duty") {
                                return Err(carry_out(&mut failure, error));
                            }
                        }
                    }
                    continue;
                }
                let values = kg_fact_values(&fact.normalized_for_source(
                    i64_value_of(source.get("adjectiveBitmap")), i64_value_of(source.get("provenance"))));
                rs.insert(T_KG_FACTS, values)?;
                filed += 1;
            }
            for row in &history {
                let id = string_value_of(row.get("id"));
                if facts.is_empty() || facts.iter().any(|fact| fact.id == id)
                    || string_value_of(row.get("extractionSchemaVersion")).is_empty()
                    || !declared_state_raws::is_currently_believed(i64_value_of(row.get("adjectiveBitmap")) & 63)
                    || !facts.iter().any(|fact| !inactive_ids.contains(&fact.id)
                        && fact.subject == string_value_of(row.get("subject"))
                        && fact.predicate == string_value_of(row.get("predicate"))
                        && fact.object == string_value_of(row.get("object"))
                        && fact.evidence_quote == string_value_of(row.get("evidenceQuote"))) { continue; }
                let event = audit_gate::admit(self.estate_uuid.as_u128(),
                    substrate_lib::verbs::RowId(persistence_kit::row_key_derivation::deterministic_row_key(&id).as_u128()),
                    substrate_lib::verbs::NounType::KGFact, RowVerb::Retract,
                    Some(BitmapFields { adjective: i64_value_of(row.get("adjectiveBitmap")) as u64,
                        operational: i64_value_of(row.get("operationalBitmap")) as u64,
                        provenance: i64_value_of(row.get("provenanceBitmap")) as u64 }), Some(anchor),
                    &[audit_gate::FieldWrite { slot: audit_gate::FieldSlot::with_values(
                        audit_gate::Column::Adjective, 0, 6, "state", declared_state_raws::DECLARED), value: 18 }],
                    anchor, &self.vocabulary, stamp, "fact-extraction-duty",
                    None, Some("replaced by grounded extraction generation".into()))
                    .map_err(|v| carry_out(&mut failure,
                        LocusKitError::InvalidContent(format!("fact replacement rejected by audit gate: {}", v))))?;
                // Bit 14 is set on the retired row for the same reason as in
                // `withdraw_kg_fact`: this retire cannot reach the vector store,
                // so it hands the fact to the span-encode duty's sweep, which
                // deletes its rows under every encoder lane and clears the bit.
                rs.update(T_KG_FACTS, BTreeMap::from([
                        ("adjectiveBitmap".into(), TypedValue::Bitmap(event.after_bitmaps.0)),
                        ("operationalBitmap".into(), TypedValue::Bitmap(
                            i64_value_of(row.get("operationalBitmap")) | KGFact::FACT_VECTORS_INDEXED_FLAG)),
                    ]),
                    &StoragePredicate::Eq(Column::new(T_KG_FACTS, "id"), TypedValue::Text(id)))?;
                txn.audit_log().append(pk_audit_event_from(&event))?;
            }
            rs.update(T_DRAWERS, BTreeMap::from([("operationalBitmap".into(),
                TypedValue::Bitmap(op | DrawerFeatureFlags::FACTS_EXTRACTED))]), &source_predicate)?;
            result = Some(filed);
            Ok(())
        });
        if let Some(error) = failure { return Err(error); }
        transaction.map_err(LocusKitError::Storage)?;
        Ok(result)
    }

    fn publish_extracted_facts_with_derivation(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, facts: &[KGFact], now: i64,
        context: &crate::fact_derivation_binding::FactDerivationPublicationContext,
        accept_derivation: &mut crate::fact_derivation_binding::FactDerivationAcceptanceWriter<'_>) -> Result<Option<usize>, LocusKitError> {
        for fact in facts {
            validate_non_empty(&fact.subject, "subject")?;
            validate_non_empty(&fact.predicate, "predicate")?;
            validate_non_empty(&fact.object, "object")?;
            if fact.source_drawer_id != source_id || fact.extraction_schema_version.is_empty() {
                return Err(LocusKitError::InvalidContent("extraction publication source mismatch".into()));
            }
        }
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        let mut result = None;
        let mut callback_error = None;
        let transaction = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rs = txn.row_store();
            // Content and eligibility must not redirect a request to another copy.
            let source_predicate = text_id_eq(Column::new(T_DRAWERS, "id"), source_id);
            let sources = rs.query(T_DRAWERS, Some(&source_predicate), &[], None, None)?;
            let Some(source) = preferred_row(&sources, "id", source_id) else { return Ok(()) };
            let source_predicate = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(source.get("id")).unwrap_or_default())), // id-binding: stored-row key
                StoragePredicate::Eq(Column::new(T_DRAWERS, "content"), TypedValue::Text(expected_content.into())),
                fact_extraction_source_predicate(),
            ]);
            if rs.count(T_DRAWERS, Some(&source_predicate))? == 0 { return Ok(()) }
            let registry = rs.query("fact_extractor_models", Some(&StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("fact_extractor_models", "recipe_id"), TypedValue::Text(recipe_id.into())),
                StoragePredicate::BitmaskAll { column: Column::new("fact_extractor_models", "is_active"), mask: crate::fact_extractor_model_store::FactExtractorModelRow::ACTIVE_FLAG },
            ])), &[], Some(1), None)?;
            if registry.is_empty() { return Ok(()); }
            let op = i64_value_of(source.get("operationalBitmap"));
            let guard = crate::fact_derivation_binding::FactDerivationSourceGuard {
                source_id: source_id.into(), content: string_value_of(source.get("content")),
                content_kind: ((op >> 6) & 63), adjective_bitmap: i64_value_of(source.get("adjectiveBitmap")),
                provenance: i64_value_of(source.get("provenance")),
            };
            if guard.content_kind != context.expected_content_kind { return Ok(()); }
            match accept_derivation(rs.as_ref(), &guard) {
                Ok(crate::fact_derivation_binding::FactDerivationPublicationDecision::Publish) => {},
                Ok(crate::fact_derivation_binding::FactDerivationPublicationDecision::RetainExisting) => {
                    if context.source_complete {
                        rs.update(T_DRAWERS, BTreeMap::from([("operationalBitmap".into(),
                            TypedValue::Bitmap(op | DrawerFeatureFlags::FACTS_EXTRACTED))]), &source_predicate)?;
                    }
                    result = Some(0); return Ok(());
                },
                Ok(crate::fact_derivation_binding::FactDerivationPublicationDecision::Refuse) => {
                    callback_error = Some(LocusKitError::InvalidContent("derivation acceptance refused".into()));
                    return Err(persistence_kit::StorageError::InvalidQuery { detail: "derivation acceptance refused".into() });
                },
                Err(error) => {
                    callback_error = Some(error);
                    return Err(persistence_kit::StorageError::InvalidQuery { detail: "derivation acceptance refused".into() });
                }
            }
            let history = rs.query(T_KG_FACTS, Some(&text_id_eq(Column::new(T_KG_FACTS, "sourceDrawerID"), source_id)), &[], None, None)?;
            let mut filed = 0;
            let mut bindable = Vec::new();
            let mut ids: std::collections::HashSet<_> = history.iter().map(|row| string_value_of(row.get("id"))).collect();
            let inactive_ids: std::collections::HashSet<_> = history.iter()
                .filter(|row| !declared_state_raws::is_currently_believed(i64_value_of(row.get("adjectiveBitmap")) & 63))
                .map(|row| string_value_of(row.get("id"))).collect();
            let anchor = substrate_lib::verbs::LatticeAnchor::udc_qid(
                &string_value_of(source.get("udcCode")), &string_value_of(source.get("wikidataQID")));
            // An id already stored must name the same claim as the fact and be
            // protocol-bound; anything else is an identity collision and the
            // whole publication is refused (the claim, not every field: the
            // refresh below rewrites the rest).
            for fact in facts {
                let Some(existing) = history.iter().find(|row| string_value_of(row.get("id")) == fact.id) else { continue };
                let existing_binding = rs.query("fact_derivation_bindings", Some(&StoragePredicate::Eq(
                    Column::new("fact_derivation_bindings", "id"), TypedValue::Text(fact.id.clone()))),
                    &[], Some(1), None)?;
                if existing_binding.is_empty() {
                    callback_error = Some(LocusKitError::InvalidContent("existing unbound fact identity collision".into()));
                    return Err(persistence_kit::StorageError::InvalidQuery { detail: "fact identity collision".into() });
                }
                if !same_stored_claim(existing, fact) {
                    callback_error = Some(LocusKitError::InvalidContent("derivation fact identity collision".into()));
                    return Err(persistence_kit::StorageError::InvalidQuery { detail: "fact identity collision".into() });
                }
            }
            // The facts the publication binds to its result: every new row and
            // every refreshed or unchanged active row. A withdrawn row (state 18)
            // keeps its binding: it stays withdrawn and is never written.
            let mut seen = std::collections::HashSet::new();
            for fact in facts {
                if !seen.insert(fact.id.clone()) { continue; }
                if !ids.insert(fact.id.clone()) {
                    // The id is stored: the identity refresh (LOCUSKIT_SPEC
                    // § FACT_EXTRACTION). Only an active-cluster machine row is
                    // refreshed; a withdrawn or otherwise retired row is left as it is.
                    let Some(existing) = history.iter().find(|row| string_value_of(row.get("id")) == fact.id) else { continue };
                    if !is_refreshable_fact_row(existing) { continue; }
                    if let Err(error) = self.refresh_stored_fact(existing, fact, Some(&context.result_id),
                        context.canonical_values.get(&fact.id), txn, stamp, anchor, "fact-extraction-duty") {
                        return Err(carry_out(&mut callback_error, error));
                    }
                    bindable.push(fact.clone());
                    continue;
                }
                let values = kg_fact_values(&fact.normalized_for_source(guard.adjective_bitmap, guard.provenance));
                rs.insert(T_KG_FACTS, values)?;
                if let Some(canonical) = context.canonical_values.get(&fact.id) {
                    crate::fact_enumeration::FactCanonicalValueStore::insert(rs.as_ref(), &fact.id, canonical)?;
                }
                filed += 1;
                bindable.push(fact.clone());
            }
            for row in &history {
                let id = string_value_of(row.get("id"));
                if facts.is_empty() || facts.iter().any(|fact| fact.id == id)
                    || string_value_of(row.get("extractionSchemaVersion")).is_empty()
                    || !declared_state_raws::is_currently_believed(i64_value_of(row.get("adjectiveBitmap")) & 63)
                    || !facts.iter().any(|fact| !inactive_ids.contains(&fact.id)
                        && fact.subject == string_value_of(row.get("subject"))
                        && fact.predicate == string_value_of(row.get("predicate"))
                        && fact.object == string_value_of(row.get("object"))
                        && fact.evidence_quote == string_value_of(row.get("evidenceQuote"))) { continue; }
                let event = audit_gate::admit(self.estate_uuid.as_u128(),
                    substrate_lib::verbs::RowId(persistence_kit::row_key_derivation::deterministic_row_key(&id).as_u128()),
                    substrate_lib::verbs::NounType::KGFact, RowVerb::Retract,
                    Some(BitmapFields { adjective: i64_value_of(row.get("adjectiveBitmap")) as u64,
                        operational: i64_value_of(row.get("operationalBitmap")) as u64,
                        provenance: i64_value_of(row.get("provenanceBitmap")) as u64 }), Some(anchor),
                    &[audit_gate::FieldWrite { slot: audit_gate::FieldSlot::with_values(
                        audit_gate::Column::Adjective, 0, 6, "state", declared_state_raws::DECLARED), value: 18 }],
                    anchor, &self.vocabulary, stamp, "fact-extraction-duty",
                    None, Some("replaced by grounded extraction generation".into()))
                    .map_err(|v| carry_out(&mut callback_error,
                        LocusKitError::InvalidContent(format!("fact replacement rejected by audit gate: {}", v))))?;
                // Bit 14 is set on the retired row, as in the other arm: the
                // span-encode duty's sweep deletes its vectors and clears the bit.
                rs.update(T_KG_FACTS, BTreeMap::from([
                        ("adjectiveBitmap".into(), TypedValue::Bitmap(event.after_bitmaps.0)),
                        ("operationalBitmap".into(), TypedValue::Bitmap(
                            i64_value_of(row.get("operationalBitmap")) | KGFact::FACT_VECTORS_INDEXED_FLAG)),
                    ]),
                    &StoragePredicate::Eq(Column::new(T_KG_FACTS, "id"), TypedValue::Text(id)))?;
                txn.audit_log().append(pk_audit_event_from(&event))?;
            }
            if let Err(error) = crate::fact_derivation_binding::FactDerivationBindingStore::publish(
                context, &bindable, &guard, rs.as_ref()) {
                callback_error = Some(error);
                return Err(persistence_kit::StorageError::InvalidQuery { detail: "fact derivation binding refused".into() });
            }
            if context.source_complete {
                rs.update(T_DRAWERS, BTreeMap::from([("operationalBitmap".into(),
                    TypedValue::Bitmap(op | DrawerFeatureFlags::FACTS_EXTRACTED))]), &source_predicate)?;
            }
            result = Some(filed);
            Ok(())
        });
        if let Some(error) = callback_error { return Err(error); }
        transaction.map_err(LocusKitError::Storage)?;
        Ok(result)
    }

    fn inherit_stored_fact_identities(&self, source_id: &str, work_key_digest: &str, facts: &[KGFact])
        -> Result<Vec<KGFact>, LocusKitError> {
        validate_non_empty(source_id, "source_id")?;
        validate_non_empty(work_key_digest, "work_key_digest")?;
        if facts.is_empty() { return Ok(Vec::new()); }
        let rows = self.storage.row_store().query(T_KG_FACTS, Some(&text_id_eq(Column::new(T_KG_FACTS, "sourceDrawerID"), source_id)), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        // Bindings by the source's own fact ids (the table is indexed by id,
        // not by work key), kept when they name this work key.
        let mut bound_ids = std::collections::HashSet::new();
        for row in rows.iter().filter(|row| !string_value_of(row.get("extractionSchemaVersion")).is_empty()) {
            let id = string_value_of(row.get("id"));
            let binding = self.storage.row_store().query("fact_derivation_bindings", Some(&StoragePredicate::Eq(
                Column::new("fact_derivation_bindings", "id"), TypedValue::Text(id.clone()))), &[], Some(1), None)
                .map_err(LocusKitError::Storage)?;
            if binding.first().map(|binding| string_value_of(binding.get("work_key_digest"))).as_deref() == Some(work_key_digest) {
                bound_ids.insert(id);
            }
        }
        Ok(assign_stored_fact_identities(facts, &rows, &bound_ids))
    }

    fn refresh_transferred_facts(&self, source_id: &str, facts: &[KGFact], now: i64,
        context: &crate::fact_derivation_binding::FactDerivationPublicationContext,
        accept_derivation: &mut crate::fact_derivation_binding::FactDerivationAcceptanceWriter<'_>
    ) -> Result<Option<usize>, LocusKitError> {
        validate_non_empty(source_id, "source_id")?;
        if facts.iter().any(|fact| fact.source_drawer_id != source_id) {
            return Err(LocusKitError::InvalidContent("transferred fact source mismatch".into()));
        }
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        let mut result = None;
        let mut callback_error = None;
        let transaction = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rs = txn.row_store();
            let sources = rs.query(T_DRAWERS, Some(&text_id_eq(Column::new(T_DRAWERS, "id"), source_id)), &[], None, None)?;
            let Some(source) = preferred_row(&sources, "id", source_id) else { return Ok(()) };
            let op = i64_value_of(source.get("operationalBitmap"));
            let guard = crate::fact_derivation_binding::FactDerivationSourceGuard {
                source_id: source_id.into(), content: string_value_of(source.get("content")),
                content_kind: ((op >> 6) & 63), adjective_bitmap: i64_value_of(source.get("adjectiveBitmap")),
                provenance: i64_value_of(source.get("provenance")),
            };
            match accept_derivation(rs.as_ref(), &guard) {
                Ok(crate::fact_derivation_binding::FactDerivationPublicationDecision::Publish) => {},
                Ok(crate::fact_derivation_binding::FactDerivationPublicationDecision::RetainExisting) => {
                    result = Some(0); return Ok(());
                },
                Ok(crate::fact_derivation_binding::FactDerivationPublicationDecision::Refuse) => {
                    callback_error = Some(LocusKitError::InvalidContent("derivation acceptance refused".into()));
                    return Err(persistence_kit::StorageError::InvalidQuery { detail: "derivation acceptance refused".into() });
                },
                Err(error) => {
                    callback_error = Some(error);
                    return Err(persistence_kit::StorageError::InvalidQuery { detail: "derivation acceptance refused".into() });
                }
            }
            let anchor = substrate_lib::verbs::LatticeAnchor::udc_qid(
                &string_value_of(source.get("udcCode")), &string_value_of(source.get("wikidataQID")));
            let mut seen = std::collections::HashSet::new();
            let mut refreshed = Vec::new();
            for fact in facts {
                if !seen.insert(fact.id.clone()) { continue; }
                let rows = rs.query(T_KG_FACTS, Some(&StoragePredicate::Eq(
                    Column::new(T_KG_FACTS, "id"), TypedValue::Text(fact.id.clone()))), &[], Some(1), None)?;
                let Some(row) = rows.first().filter(|row| same_stored_claim(row, fact)) else {
                    callback_error = Some(LocusKitError::InvalidContent("transferred fact identity collision".into()));
                    return Err(persistence_kit::StorageError::InvalidQuery { detail: "fact identity collision".into() });
                };
                if !is_refreshable_fact_row(row) { continue; }
                let binding = rs.query("fact_derivation_bindings", Some(&StoragePredicate::Eq(
                    Column::new("fact_derivation_bindings", "id"), TypedValue::Text(fact.id.clone()))), &[], Some(1), None)?;
                // A row of another work key is never taken over.
                if binding.first().map(|binding| string_value_of(binding.get("work_key_digest"))).as_deref()
                    != Some(context.work_key_digest.as_str()) {
                    callback_error = Some(LocusKitError::InvalidContent("transferred fact bound to another work key".into()));
                    return Err(persistence_kit::StorageError::InvalidQuery { detail: "fact identity collision".into() });
                }
                // Already applied only when the marker and the binding both name
                // this result; either one naming another is repaired here.
                if string_value_of(row.get("derivation_result_id")) == context.result_id
                    && binding.first().map(|binding| string_value_of(binding.get("result_id"))).as_deref()
                        == Some(context.result_id.as_str()) { continue; }
                if let Err(error) = self.refresh_stored_fact(row, fact, Some(&context.result_id),
                    context.canonical_values.get(&fact.id), txn, stamp, anchor, "derivation-receiver") {
                    return Err(carry_out(&mut callback_error, error));
                }
                refreshed.push(fact.clone());
            }
            if let Err(error) = crate::fact_derivation_binding::FactDerivationBindingStore::publish(
                context, &refreshed, &guard, rs.as_ref()) {
                callback_error = Some(error);
                return Err(persistence_kit::StorageError::InvalidQuery { detail: "fact derivation binding refused".into() });
            }
            result = Some(refreshed.len());
            Ok(())
        });
        if let Some(error) = callback_error { return Err(error); }
        transaction.map_err(LocusKitError::Storage)?;
        Ok(result)
    }

    fn fact_extraction_debt_batch(
        &self, limit: usize, after_drawer_id: Option<&str>
    ) -> Result<Vec<Drawer>, LocusKitError> {
        let mut clauses = vec![fact_extraction_debt_predicate()];
        if let Some(after) = after_drawer_id {
            clauses.push(StoragePredicate::Gt(
                Column::new(T_DRAWERS, "id"), TypedValue::Text(after.to_string())));
        }
        let (rows, _) = self.storage.row_store().query_skip_corrupt(
            T_DRAWERS, Some(&StoragePredicate::And(clauses)),
            &[OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Ascending)],
            Some(limit), None).map_err(LocusKitError::Storage)?;
        decode_rows_skip_corrupt(&rows, "fact_extraction_debt_batch")
    }

    fn count_fact_extraction_debt(&self) -> Result<usize, LocusKitError> {
        self.storage.row_store().count(
            T_DRAWERS, Some(&fact_extraction_debt_predicate()))
            .map_err(LocusKitError::Storage)
    }

    // The read (is there still a matching, extractable, unrejected source?), the
    // active-recipe check and the bitmap write run in one
    // `IsolationLevel::Serializable` transaction. `runFactExtractionBatch` runs
    // the model call off the coordinator lock (§ DUTY_LIFECYCLE), so a recipe
    // activation can land between a read and a later write. The write must then
    // OR the settle bits into the bitmap the transaction itself read, never one
    // captured earlier, or it would revert the activation's changes. This is the
    // same read-check-write shape as `publish_extracted_facts`. Only bits 28|29
    // are OR'd, into the bitmap read in this transaction.
    fn mark_fact_extraction_rejected(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, now: i64) -> Result<Option<usize>, LocusKitError> {
        validate_non_empty(source_id, "sourceID")?;
        // Identity selects the copy before content and eligibility are checked.
        let predicate = text_id_eq(Column::new(T_DRAWERS, "id"), source_id);
        let mut result = None;
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rs = txn.row_store();
            let rows = rs.query(T_DRAWERS, Some(&predicate), &[], None, None)?;
            let Some(row) = preferred_row(&rows, "id", source_id) else { return Ok(()) };
            let predicate = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())), // id-binding: stored-row key
                StoragePredicate::Eq(Column::new(T_DRAWERS, "content"), TypedValue::Text(expected_content.into())),
                fact_extraction_source_predicate(),
            ]);
            if rs.count(T_DRAWERS, Some(&predicate))? == 0 { return Ok(()) }
            let active = rs.query_projected("fact_extractor_models", &["recipe_id"],
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::Eq(Column::new("fact_extractor_models", "recipe_id"), TypedValue::Text(recipe_id.into())),
                    StoragePredicate::BitmaskAll { column: Column::new("fact_extractor_models", "is_active"), mask: crate::fact_extractor_model_store::FactExtractorModelRow::ACTIVE_FLAG },
                ])), &[], Some(1), None)?;
            if active.is_empty() { return Ok(()); }
            // Read inside this same transaction — never a value captured
            // before the recipe-activation check above could have run.
            let current = i64_value_of(row.get("operationalBitmap"));
            if current & DrawerFeatureFlags::FACTS_EXTRACTED != 0 { result = Some(0); return Ok(()); }
            let settled = DrawerFeatureFlags::FACTS_EXTRACTED | DrawerFeatureFlags::FACTS_REJECTED;
            let mut values = BTreeMap::new();
            values.insert("operationalBitmap".into(), TypedValue::Bitmap(current | settled));
            let updated = rs.update(T_DRAWERS, values, &predicate)?;
            result = Some(updated);
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(result)
    }

    /// Settle one source from a peer result this device accepted (bit 28
    /// alone), under the same transaction and guards as
    /// `mark_fact_extraction_rejected` above.
    fn mark_fact_extraction_settled(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, now: i64) -> Result<Option<usize>, LocusKitError> {
        validate_non_empty(source_id, "sourceID")?;
        // Identity selects the copy before content and eligibility are checked.
        let predicate = text_id_eq(Column::new(T_DRAWERS, "id"), source_id);
        let mut result = None;
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rs = txn.row_store();
            let rows = rs.query(T_DRAWERS, Some(&predicate), &[], None, None)?;
            let Some(row) = preferred_row(&rows, "id", source_id) else { return Ok(()) };
            let predicate = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())), // id-binding: stored-row key
                StoragePredicate::Eq(Column::new(T_DRAWERS, "content"), TypedValue::Text(expected_content.into())),
                fact_extraction_source_predicate(),
            ]);
            if rs.count(T_DRAWERS, Some(&predicate))? == 0 { return Ok(()) }
            let active = rs.query_projected("fact_extractor_models", &["recipe_id"],
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::Eq(Column::new("fact_extractor_models", "recipe_id"), TypedValue::Text(recipe_id.into())),
                    StoragePredicate::BitmaskAll { column: Column::new("fact_extractor_models", "is_active"), mask: crate::fact_extractor_model_store::FactExtractorModelRow::ACTIVE_FLAG },
                ])), &[], Some(1), None)?;
            if active.is_empty() { return Ok(()); }
            // Read inside this same transaction — never a value captured
            // before the recipe-activation check above could have run.
            let current = i64_value_of(row.get("operationalBitmap"));
            if current & DrawerFeatureFlags::FACTS_EXTRACTED != 0 { result = Some(0); return Ok(()); }
            // Bit 28 alone: the accepted result is a settlement, not a rejection.
            let settled = DrawerFeatureFlags::FACTS_EXTRACTED;
            let mut values = BTreeMap::new();
            values.insert("operationalBitmap".into(), TypedValue::Bitmap(current | settled));
            let updated = rs.update(T_DRAWERS, values, &predicate)?;
            result = Some(updated);
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(result)
    }

    fn count_fact_extraction_rejected(&self) -> Result<usize, LocusKitError> {
        self.storage.row_store().count(T_DRAWERS, Some(&StoragePredicate::And(vec![
            fact_extraction_source_predicate(),
            StoragePredicate::BitmaskAll {
                column: Column::new(T_DRAWERS, "operationalBitmap"),
                mask: DrawerFeatureFlags::FACTS_REJECTED,
            },
        ]))).map_err(LocusKitError::Storage)
    }

    /// Set or clear bit 26 (`IS_ANOMALOUS`) on one drawer's `operational_bitmap`.
    ///
    /// A DERIVED SIGNAL write — no audit event, no supersession cascade, no
    /// lifecycle or lineage field touched. Implements a read-modify-write:
    /// reads the current bitmap, sets or clears bit 26, and writes only if
    /// the value changed (idempotent skip-write). Does NOT update the room/wing
    /// container-fingerprint aggregate — the anomaly gate reads bit 26 per
    /// hydrated drawer, not from the aggregate; `rebuild_all` at reopen tightens
    /// any stale AND bits.
    ///
    /// Returns 0 when the drawer is not found or the bit is already correct; 1
    /// on a successful write. `now` is the caller's instant for the source
    /// transaction's derived rows.
    fn set_anomalous_flag(
        &self,
        drawer_id: &str,
        anomalous: bool,
        now: i64,
    ) -> Result<usize, LocusKitError> {
        if drawer_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "drawerId must not be empty".to_string(),
            ));
        }
        let id_pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        // Read and write in one serializable source transaction, so a bit a peer
        // set between the read and the write (bit 31 `EVER_ACCEPTED`) is never
        // dropped (LOCUSKIT_SPEC § operationalBitmap bit 31: everAccepted).
        let mut updated_rows = 0usize;
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rows = txn.row_store();
            updated_rows = 0;
            // Read the current operationalBitmap. Row not found → 0.
            let candidates = rows.query(T_DRAWERS, Some(&id_pred), &[], None, None)?;
            let Some(row) = preferred_row(&candidates, "id", drawer_id) else {
                return Ok(());
            };
            let id_pred = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
            let current_op = i64_value_of(row.get("operationalBitmap"));
            let updated_op: i64 = if anomalous {
                // Set bit 26 — drawer is a low-cohesion outlier (LOCUSKIT_INTERFACE, Anomalous-flag write primitive).
                current_op | DrawerFeatureFlags::IS_ANOMALOUS
            } else {
                // Clear bit 26 — drawer is not anomalous (or room too small).
                current_op & !DrawerFeatureFlags::IS_ANOMALOUS
            };
            // Skip the write when the bitmap is unchanged — avoids spurious
            // UPDATE traffic when the sweep re-runs on a stable estate.
            if updated_op == current_op {
                return Ok(());
            }
            updated_rows = rows.update(T_DRAWERS,
                BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(updated_op))]), &id_pred)?;
            Ok(())
        }).map_err(LocusKitError::Storage)?;
        Ok(updated_rows)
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
        if drawer_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "drawerId must not be empty".to_string(),
            ));
        }
        if subject.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "subject must not be empty".to_string(),
            ));
        }
        if pipeline_version.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "pipelineVersion must not be empty".to_string(),
            ));
        }
        if changed_by.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "changedBy must not be empty".to_string(),
            ));
        }
        // Length contract enforced at the storage boundary — the last
        // common gate under every producer (filing AI, backfill AI, model
        // rider), so no producer can quietly inflate contact-sheet rows.
        // Counts grapheme clusters, as Swift's String.count does, so both ports bound the same input alike.
        let char_count = subject_length(subject);
        if char_count > SUBJECT_LENGTH_CONTRACT {
            return Err(LocusKitError::InvalidContent(format!(
                "subject exceeds the {SUBJECT_LENGTH_CONTRACT}-character length contract \
                 ({char_count} characters); the AI-facing register requires one capped sentence"
            )));
        }
        // One UPDATE of the three columns plus a sealed custody event, committed
        // together in one transaction: a subject change must never persist without
        // its audit row. There is no presence bit for the subject (the feature-flag
        // region is full) and no container-fingerprint rollup: the rollup exists
        // because recall filters on bit 19, and nothing filters on subject presence.
        let row_uuid = require_uuid(drawer_id, "drawerId")?;
        let id_pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        // Read the current row once for the custody event's value fields.
        // An absent row returns Ok(0) with no audit row and no error.
        let rows = self
            .storage
            .row_store()
            .query(T_DRAWERS, Some(&id_pred), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        let Some(row) = preferred_row(&rows, "id", drawer_id) else {
            return Ok(0);
        };
        let id_pred = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
        let bitmaps = (
            i64_value_of(row.get("adjectiveBitmap")),
            i64_value_of(row.get("operationalBitmap")),
            i64_value_of(row.get("provenance")),
        );
        let anchor =
            substrate_lib::verbs::LatticeAnchor::udc(&string_value_of(row.get("udcCode")));
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), generated_at)?;
        // Custody event on the existing AuditEvent shape, constructed
        // directly rather than through `audit_gate::admit` — the gate
        // validates bitmap FieldWrites and setSubject touches no bitmap.
        // The custom verb string follows the "expungeOrphan" precedent:
        // the substrate trail preserves it verbatim so consumers can
        // identify subject changes, while GLK's AuditBridge collapses
        // unknown verbs to `.mutate` (safe default). Bitmaps and anchor
        // are unchanged, so before == after on every value field; the
        // row records WHO changed the subject, WHEN, and WHY. The prior
        // subject text is deliberately NOT preserved: the audit shape
        // carries no text values, subject is derived from `content`,
        // and content has its own audit trail — custody row + content
        // trail reconstructs the picture.
        let event = substrate_lib::verbs::AuditEvent {
            event_id: audit_gate::content_id(
                self.estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(row_uuid.as_u128()),
                &stamp,
                "setSubject",
                bitmaps,
                anchor,
            ),
            estate_uuid: self.estate_uuid.as_u128(),
            row_id: substrate_lib::verbs::RowId(row_uuid.as_u128()),
            hlc: stamp,
            verb: "setSubject".to_string(),
            before_bitmaps: Some(bitmaps),
            after_bitmaps: bitmaps,
            before_lattice_anchor: Some(anchor),
            after_lattice_anchor: anchor,
            actor: changed_by.to_string(),
            // The caller's note; None when none was supplied (the audit
            // row still exists — an absent reason is not an absent row).
            reason: reason.map(|s| s.to_string()),
        };
        let mut values = BTreeMap::new();
        values.insert(
            "subject".to_string(),
            TypedValue::Text(subject.to_string()),
        );
        values.insert(
            "subject_pipeline_version".to_string(),
            TypedValue::Text(pipeline_version.to_string()),
        );
        values.insert(
            "subject_at".to_string(),
            TypedValue::Timestamp(generated_at),
        );
        // Fold the recomputed content_fingerprint into the SAME update —
        // the blanket rule for every `drawers` write in this module (see
        // `recomputed_fingerprint`).
        let fingerprint_value = self.recomputed_fingerprint(&storage_id_text(row.get("id")).unwrap_or_default(), |d| {
            d.subject = Some(subject.to_string());
            d.subject_pipeline_version = Some(pipeline_version.to_string());
            d.subject_at = Some(generated_at);
        })?;
        values.insert("content_fingerprint".to_string(), fingerprint_value);
        let audit_row = pk_audit_event_from(&event);
        // Column write + audit append succeed or fail together. The
        // closure returns StorageResult<()>; errors are converted to
        // LocusKitError::Storage on the outer transaction() call.
        let mut updated: usize = 0;
        self.source_transaction(IsolationLevel::Serializable, generated_at, &mut |txn| {
                updated = txn.row_store().update(T_DRAWERS, values.clone(), &id_pred)?;
                // The row can vanish between the read above and this
                // transaction; a 0-row update seals no custody event.
                if updated > 0 {
                    txn.audit_log().append(audit_row.clone())?;
                }
                Ok(())
            })
            .map_err(LocusKitError::Storage)?;
        Ok(updated)
    }

    /// Append an encode-completion audit marker: one event per encode drain
    /// unit, anchored on the unit's first drawer.
    ///
    /// Capture supplies a start timestamp and this marker supplies the encode
    /// end, so ingest time can be derived from the audit log. A single production
    /// write is its own drain unit (exact per-row marker); a bulk pass emits ONE
    /// marker carrying `rows=N`.
    ///
    /// Shape follows the `set_subject_representation` precedent: an
    /// informational event with before == after on every value field,
    /// appended WITHOUT `audit_gate::admit` (the gate validates bitmap
    /// FieldWrites; this event mutates nothing). The `reason` column
    /// carries the machine-parseable payload (`session=<id> rows=<n>`) —
    /// no schema change. An absent drawer row is a silent no-op: the row
    /// may be expunged between encode completion and the marker write,
    /// and a marker must never fail the drain worker.
    fn append_encode_complete_marker(
        &self,
        drawer_id: &str,
        row_count: usize,
        unit_session_id: &str,
        completed_at: i64,
    ) -> Result<(), LocusKitError> {
        if drawer_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "drawerId must not be empty".to_string(),
            ));
        }
        if unit_session_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "unitSessionID must not be empty".to_string(),
            ));
        }
        let row_uuid = require_uuid(drawer_id, "drawerId")?;
        let id_pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        let rows = self
            .storage
            .row_store()
            .query(T_DRAWERS, Some(&id_pred), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        let Some(row) = preferred_row(&rows, "id", drawer_id) else {
            return Ok(());
        };
        let bitmaps = (
            i64_value_of(row.get("adjectiveBitmap")),
            i64_value_of(row.get("operationalBitmap")),
            i64_value_of(row.get("provenance")),
        );
        let anchor =
            substrate_lib::verbs::LatticeAnchor::udc(&string_value_of(row.get("udcCode")));
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), completed_at)?;
        let event = substrate_lib::verbs::AuditEvent {
            event_id: audit_gate::content_id(
                self.estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(row_uuid.as_u128()),
                &stamp,
                ENCODE_COMPLETE_VERB,
                bitmaps,
                anchor,
            ),
            estate_uuid: self.estate_uuid.as_u128(),
            row_id: substrate_lib::verbs::RowId(row_uuid.as_u128()),
            hlc: stamp,
            verb: ENCODE_COMPLETE_VERB.to_string(),
            before_bitmaps: Some(bitmaps),
            after_bitmaps: bitmaps,
            before_lattice_anchor: Some(anchor),
            after_lattice_anchor: anchor,
            actor: ENCODE_WORKER_ACTOR.to_string(),
            reason: Some(format!("session={unit_session_id} rows={row_count}")),
        };
        let audit_row = pk_audit_event_from(&event);
        self.source_transaction(IsolationLevel::Serializable, completed_at, &mut |txn| {
                txn.audit_log().append(audit_row.clone())
            })
            .map_err(LocusKitError::Storage)
    }

    /// Append a reindex-completion marker: estate-anchored informational event
    /// sealing when a full-corpus basis retrain FINISHED — the CYCLE tier-3
    /// boundary. Verb `reindexComplete`, actor `reindex_worker`, reason
    /// `session=<id> rows=<n>`.
    fn append_reindex_complete_marker(
        &self,
        row_count: usize,
        unit_session_id: &str,
        completed_at: i64,
    ) -> Result<(), LocusKitError> {
        if unit_session_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "unitSessionID must not be empty".to_string(),
            ));
        }
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), completed_at)?;
        let zero = (0i64, 0i64, 0i64);
        let anchor = substrate_lib::verbs::LatticeAnchor::udc("000");
        let event = substrate_lib::verbs::AuditEvent {
            event_id: audit_gate::content_id(
                self.estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(self.estate_uuid.as_u128()),
                &stamp,
                "reindexComplete",
                zero,
                anchor,
            ),
            estate_uuid: self.estate_uuid.as_u128(),
            row_id: substrate_lib::verbs::RowId(self.estate_uuid.as_u128()),
            hlc: stamp,
            verb: "reindexComplete".to_string(),
            before_bitmaps: Some(zero),
            after_bitmaps: zero,
            before_lattice_anchor: Some(anchor),
            after_lattice_anchor: anchor,
            actor: "reindex_worker".to_string(),
            reason: Some(format!("session={unit_session_id} rows={row_count}")),
        };
        let audit_row = pk_audit_event_from(&event);
        self.source_transaction(IsolationLevel::Serializable, completed_at, &mut |txn| {
                txn.audit_log().append(audit_row.clone())
            })
            .map_err(LocusKitError::Storage)
    }

    /// Append a dream-cycle bracket marker: an informational audit event anchored
    /// on the ESTATE itself (`row_id == estate_uuid` — a dream cycle belongs to no
    /// single drawer), with zero bitmaps, the unclassified lattice anchor, actor
    /// `dreaming_daemon`, and reason `session=<id>`. `verb` is one of
    /// `dreamStart` / `dreamEnd` (callers pass the phase's verb string).
    /// Same no-gate rationale as the encode marker: nothing mutates.
    fn append_dream_cycle_marker(
        &self,
        verb: &str,
        unit_session_id: &str,
        marked_at: i64,
    ) -> Result<(), LocusKitError> {
        // This is the single shared write boundary behind SqliteDrawerStore,
        // InMemoryDrawerStore and PostgresDrawerStore (all three are thin
        // pass-through newtypes over DrawerStoreCore), so validating here covers
        // every backend at once: the in-memory backend cannot be more permissive
        // than SQLite, since they run the identical code path. This is defense in
        // depth alongside the same check in `Estate::append_dream_cycle_marker`
        // (estate_verbs/audit_markers.rs): this trait method is `pub` and reachable without
        // going through `Estate`.
        crate::estate_verbs::audit_verbs::validate(verb, &crate::estate_verbs::audit_verbs::DREAM_CYCLE)?;
        if unit_session_id.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "unitSessionID must not be empty".to_string(),
            ));
        }
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), marked_at)?;
        let zero = (0i64, 0i64, 0i64);
        let anchor = substrate_lib::verbs::LatticeAnchor::udc("000");
        let event = substrate_lib::verbs::AuditEvent {
            event_id: audit_gate::content_id(
                self.estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(self.estate_uuid.as_u128()),
                &stamp,
                verb,
                zero,
                anchor,
            ),
            estate_uuid: self.estate_uuid.as_u128(),
            row_id: substrate_lib::verbs::RowId(self.estate_uuid.as_u128()),
            hlc: stamp,
            verb: verb.to_string(),
            before_bitmaps: Some(zero),
            after_bitmaps: zero,
            before_lattice_anchor: Some(anchor),
            after_lattice_anchor: anchor,
            actor: "dreaming_daemon".to_string(),
            reason: Some(format!("session={unit_session_id}")),
        };
        let audit_row = pk_audit_event_from(&event);
        self.source_transaction(IsolationLevel::Serializable, marked_at, &mut |txn| {
                txn.audit_log().append(audit_row.clone())
            })
            .map_err(LocusKitError::Storage)
    }

    fn count_missing_subject(&self, pipeline_version: &str) -> Result<usize, LocusKitError> {
        let row_store = self.storage.row_store();
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
            StoragePredicate::Neq(
                Column::new(T_DRAWERS, "content"),
                TypedValue::Text(String::new()),
            ),
            StoragePredicate::BitmaskNone {
                column: Column::new(T_DRAWERS, "operationalBitmap"),
                mask: DrawerFeatureFlags::SUBJECT_NOT_SUBJECT,
            },
            StoragePredicate::Or(vec![
                StoragePredicate::IsNull(Column::new(T_DRAWERS, "subject")),
                StoragePredicate::IsNull(Column::new(T_DRAWERS, "subject_pipeline_version")),
                StoragePredicate::Neq(
                    Column::new(T_DRAWERS, "subject_pipeline_version"),
                    TypedValue::Text(pipeline_version.to_string()),
                ),
            ]),
        ]);
        let rows = row_store
            .query_projected(T_DRAWERS, &["id"], Some(&predicate), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        Ok(rows.len())
    }

    fn count_subject_debt(&self) -> Result<usize, LocusKitError> {
        self.count_subject_debt_including(&[])
    }

    fn count_subject_debt_including(&self, pipelines: &[String]) -> Result<usize, LocusKitError> {
        self.count_subject_debt_for_producer(pipelines, None)
    }

    fn count_subject_debt_for_producer(
        &self,
        pipelines: &[String],
        refused_by: Option<&str>,
    ) -> Result<usize, LocusKitError> {
        self.storage
            .row_store()
            .count(T_DRAWERS, Some(&subject_debt_predicate(pipelines, refused_by)))
            .map_err(LocusKitError::Storage)
    }

    /// Rows one producer has refused: NULL subject with that producer's
    /// refusal marker in `subject_pipeline_version`.
    fn count_subject_refused(&self, pipeline_version: &str) -> Result<usize, LocusKitError> {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "subject")),
            StoragePredicate::Eq(
                Column::new(T_DRAWERS, "subject_pipeline_version"),
                TypedValue::Text(crate::drawer_store::subject_refused_marker(pipeline_version)),
            ),
        ]);
        self.storage
            .row_store()
            .count(T_DRAWERS, Some(&predicate))
            .map_err(LocusKitError::Storage)
    }

    /// Record that `pipeline_version` refused to produce a subject for
    /// `drawer_id`: the subject stays NULL, `subject_pipeline_version`
    /// takes the refusal marker, `subject_at` the time, and one sealed
    /// custody event (verb `subjectRefused`, reason = the producer's
    /// reason) lands in the same transaction.
    fn mark_subject_refused(
        &self,
        drawer_id: &str,
        pipeline_version: &str,
        reason: &str,
        generated_at: i64,
        changed_by: &str,
    ) -> Result<usize, LocusKitError> {
        if drawer_id.is_empty() {
            return Err(LocusKitError::InvalidContent("drawerId must not be empty".to_string()));
        }
        if pipeline_version.is_empty() {
            return Err(LocusKitError::InvalidContent("pipelineVersion must not be empty".to_string()));
        }
        if changed_by.is_empty() {
            return Err(LocusKitError::InvalidContent("changedBy must not be empty".to_string()));
        }
        let row_uuid = require_uuid(drawer_id, "drawerId")?;
        let id_pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        let rows = self
            .storage
            .row_store()
            .query(T_DRAWERS, Some(&id_pred), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        let Some(row) = preferred_row(&rows, "id", drawer_id) else {
            return Ok(0);
        };
        let id_pred = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
        let bitmaps = (
            i64_value_of(row.get("adjectiveBitmap")),
            i64_value_of(row.get("operationalBitmap")),
            i64_value_of(row.get("provenance")),
        );
        let anchor =
            substrate_lib::verbs::LatticeAnchor::udc(&string_value_of(row.get("udcCode")));
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), generated_at)?;
        let event = substrate_lib::verbs::AuditEvent {
            event_id: audit_gate::content_id(
                self.estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(row_uuid.as_u128()),
                &stamp,
                "subjectRefused",
                bitmaps,
                anchor,
            ),
            estate_uuid: self.estate_uuid.as_u128(),
            row_id: substrate_lib::verbs::RowId(row_uuid.as_u128()),
            hlc: stamp,
            verb: "subjectRefused".to_string(),
            before_bitmaps: Some(bitmaps),
            after_bitmaps: bitmaps,
            before_lattice_anchor: Some(anchor),
            after_lattice_anchor: anchor,
            actor: changed_by.to_string(),
            reason: Some(reason.to_string()),
        };
        let marker = crate::drawer_store::subject_refused_marker(pipeline_version);
        let mut values = BTreeMap::new();
        values.insert("subject_pipeline_version".to_string(), TypedValue::Text(marker.clone()));
        values.insert("subject_at".to_string(), TypedValue::Timestamp(generated_at));
        let fingerprint_value = self.recomputed_fingerprint(&storage_id_text(row.get("id")).unwrap_or_default(), |d| {
            d.subject_pipeline_version = Some(marker.clone());
            d.subject_at = Some(generated_at);
        })?;
        values.insert("content_fingerprint".to_string(), fingerprint_value);
        let audit_row = pk_audit_event_from(&event);
        let mut updated: usize = 0;
        self.source_transaction(IsolationLevel::Serializable, generated_at, &mut |txn| {
                updated = txn.row_store().update(T_DRAWERS, values.clone(), &id_pred)?;
                if updated > 0 {
                    txn.audit_log().append(audit_row.clone())?;
                }
                Ok(())
            })
            .map_err(LocusKitError::Storage)?;
        Ok(updated)
    }

    fn subject_debt_batch(&self, limit: usize) -> Result<Vec<Drawer>, LocusKitError> {
        self.subject_debt_batch_including(limit, &[])
    }

    fn subject_debt_batch_including(
        &self,
        limit: usize,
        pipelines: &[String],
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.subject_debt_batch_for_producer(limit, pipelines, None)
    }

    fn subject_debt_batch_for_producer(
        &self,
        limit: usize,
        pipelines: &[String],
        refused_by: Option<&str>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.subject_debt_batch_core(limit, pipelines, refused_by)
    }

    /// Reanchor a drawer: update its placement columns and append one sealed
    /// audit event for the move. The stored row the gate checks, the prior anchor
    /// and the fingerprint input are read inside the write's serializable
    /// transaction, so a write that commits between a read and the update (a
    /// withdrawal that makes the `Mutate` verb illegal, say) cannot slip past the
    /// gate (LOCUSKIT_SPEC § 5 B-8b). A move to another wing or room resolves its node
    /// (create on demand, and the chest placement by content and sensitivity)
    /// through `NodeStore` before the transaction, because the node store writes
    /// through its own storage handle. The gate is checked on the row read for
    /// that placement before any node is created, so a move the gate refuses
    /// creates no node. The transaction then reads the row again, gates it again,
    /// and refuses the move when the row's parent, content or hidden placement
    /// changed since, so the drawer is never filed by a stale read. Only a write
    /// racing the move between those two reads can leave the nodes it resolved,
    /// empty (they are create-on-demand). A refusal is returned as the LocusKit
    /// error it is and writes nothing to the drawer.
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
        validate_non_empty(drawer_id, "drawerId")?;
        validate_non_empty(changed_by, "changedBy")?;
        let row_uuid = require_uuid(drawer_id, "drawerId")?;
        let id_predicate = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        // A restricted or secret drawer is placed only among hidden chests
        // (`NodeStore::placement_parent`); bits 6-11 of the adjective bitmap
        // carry the sensitivity the containment gate enforces.
        let hidden_of = |row: &StorageRow| matches!(
            crate::adjectives::AdjectiveSensitivity::from_raw(bit_field::extract_field(
                i64_value_of(row.get("adjectiveBitmap")), 6, 6)),
            crate::adjectives::AdjectiveSensitivity::Restricted | crate::adjectives::AdjectiveSensitivity::Secret
        );

        let estate_uuid = self.estate_uuid;
        // One tick per logical mutation: the stamp is taken once, and serves
        // the gate check before placement and the gate in the transaction.
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        // The gate (`Mutate` with no field writes; the anchor delta recorded
        // via prior/after anchor) over `row`.
        let gate = |row: &StorageRow| -> Result<substrate_lib::verbs::AuditEvent, LocusKitError> {
            let prior = BitmapFields {
                adjective: i64_value_of(row.get("adjectiveBitmap")) as u64,
                operational: i64_value_of(row.get("operationalBitmap")) as u64,
                provenance: i64_value_of(row.get("provenance")) as u64,
            };
            // Prior anchor is read from the row's current udcCode; the after
            // anchor is the new lattice if provided, else the prior anchor.
            let prior_udc = string_value_of(row.get("udcCode"));
            let after_udc = to_lattice.as_ref().map_or(prior_udc.clone(), |lattice| lattice.udc_code.clone());
            audit_gate::admit(
                estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(row_uuid.as_u128()),
                substrate_lib::verbs::NounType::Drawer,
                RowVerb::Mutate,
                Some(prior),
                Some(substrate_lib::verbs::LatticeAnchor::udc(&prior_udc)),
                &[],
                substrate_lib::verbs::LatticeAnchor::udc(&after_udc),
                &self.vocabulary,
                stamp,
                changed_by,
                None,
                reason.map(str::to_string),
            )
            .map_err(|v| LocusKitError::InvalidContent(format!("reanchor rejected by gate: {}", v)))
        };

        // Resolve wing/room names to parent_node_id via NodeStore
        // create-on-demand. `placement` keeps the new parent and the row
        // values the placement was chosen from.
        let mut placement: Option<(String, String, String, bool)> = None;
        if to_room.is_some() || to_wing.is_some() {
            let read = self.storage.row_store()
                .query(T_DRAWERS, Some(&id_predicate), &[], None, None)
                .map_err(LocusKitError::Storage)?;
            let row = preferred_row(&read, "id", drawer_id).ok_or_else(|| LocusKitError::DrawerNotFound { id: drawer_id.to_string() })?;
            // A move the gate refuses creates no node.
            gate(row)?;
            let current_parent_id = string_value_of(row.get("parent_node_id"));
            let content = string_value_of(row.get("content"));
            let moved_hidden = hidden_of(row);
            let current_names = self.resolve_node_names(&[current_parent_id.clone()])?;
            let current = current_names.get(&current_parent_id).cloned().unwrap_or_default();
            let resolved_wing = to_wing.unwrap_or(&current.0);
            let resolved_room = to_room.unwrap_or(&current.1);
            // Create-on-demand via NodeStore over the same storage, outside the
            // transaction: the nodes it creates persist even when the
            // transaction below refuses the move (a racing change of parent,
            // content or hidden).
            let ns = crate::node_store::NodeStore::new(Arc::clone(&self.storage), None);
            if let Some(root) = ns.root_node()? {
                let wing_node = ns.create_node(resolved_wing, root.id, now)?;
                let room_node = ns.create_node(resolved_room, wing_node.id, now)?;
                // Chest placement (ADR-026, spec § 12): a moved drawer is
                // filed by its content key under the target room.
                let parent_node_id = ns.placement_parent(room_node.id, &content, moved_hidden)?;
                placement = Some((parent_node_id.to_string(), current_parent_id, content, moved_hidden));
            }
        }

        // A refusal raised inside the transaction (a missing drawer, a moved
        // placement source, the gate, an undecodable row) is carried out as the
        // LocusKit error it is; the transaction itself sees a constraint
        // violation and rolls back.
        let mut refusal: Option<LocusKitError> = None;
        let result = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            refusal = None;
            let rows = txn.row_store();
            let refuse = |refusal: &mut Option<LocusKitError>, error: LocusKitError| {
                *refusal = Some(error);
                Err(persistence_kit::error::StorageError::ConstraintViolation { detail: "gated reanchor refused".to_string() })
            };
            let stored = rows.query(T_DRAWERS, Some(&id_predicate), &[], None, None)?;
            let Some(row) = preferred_row(&stored, "id", drawer_id) else {
                return refuse(&mut refusal, LocusKitError::DrawerNotFound { id: drawer_id.to_string() });
            };
            let id_predicate = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
            if let Some((_, parent, content, hidden)) = &placement {
                if string_value_of(row.get("parent_node_id")) != *parent
                    || string_value_of(row.get("content")) != *content
                    || hidden_of(row) != *hidden
                {
                    return refuse(&mut refusal, LocusKitError::InvalidContent(
                        "reanchor source changed while its placement was resolved".to_string()));
                }
            }
            // Reanchor is a placement move — no FieldWrites. The gate records
            // the anchor delta via prior/after anchor and validates verb=Mutate
            // on the row read in this transaction: a self-loop on active,
            // pending, contested and accepted; every other state is refused.
            let event = match gate(row) {
                Ok(event) => event,
                Err(error) => return refuse(&mut refusal, error),
            };

            // Materialized projection: update placement columns + append the
            // sealed event. Bitmaps are unchanged by a reanchor.
            let mut update_vals = BTreeMap::new();
            if let Some(ref new_lat) = to_lattice {
                let text_or_null = |value: &Option<String>| value.as_deref()
                    .map(|s| TypedValue::Text(s.to_string())).unwrap_or(TypedValue::Null);
                update_vals.insert("udcCode".to_string(), TypedValue::Text(new_lat.udc_code.clone()));
                update_vals.insert("udcFacets".to_string(), text_or_null(&new_lat.udc_facets));
                update_vals.insert("wikidataQID".to_string(), text_or_null(&new_lat.wikidata_qid));
                update_vals.insert("wikidataQidsSecondary".to_string(), text_or_null(&new_lat.wikidata_qids_secondary));
            }
            if let Some((parent_node_id, ..)) = &placement {
                update_vals.insert("parent_node_id".to_string(), TypedValue::Text(parent_node_id.clone()));
            }
            if !update_vals.is_empty() {
                // update_vals can include udcCode/wikidataQID (fingerprint
                // inputs) when to_lattice is Some — fold the recomputed
                // content_fingerprint, from the row read above, into the SAME
                // update (LocusKitSchema v9) rather than branching on which
                // fields changed.
                let mut drawer = match drawer_from_row(row) {
                    Ok(drawer) => drawer,
                    Err(error) => return refuse(&mut refusal, error),
                };
                if let Some(ref new_lat) = to_lattice {
                    drawer.udc_code = new_lat.udc_code.clone();
                    drawer.wikidata_qid = new_lat.wikidata_qid.clone();
                }
                let families = estate_families(&estate_uuid);
                update_vals.insert("content_fingerprint".to_string(),
                    TypedValue::Blob(families.fingerprint(&drawer).wire_bytes().to_vec()));
                rows.update(T_DRAWERS, update_vals, &id_predicate)?;
            }
            txn.audit_log().append(pk_audit_event_from(&event))?;
            Ok(())
        });
        if let Some(error) = refusal { return Err(error); }
        result.map_err(LocusKitError::Storage)
    }

    // -----------------------------------------------------------------
    fn reanchor_lattice_if(&self, drawer_id: &str,
        to_lattice: crate::estate_types::LatticeAnchor, changed_by: &str,
        reason: &str, now: i64,
        validation: &dyn Fn(&StorageRow, &dyn RowStore) -> Result<bool, persistence_kit::StorageError>)
        -> Result<(), LocusKitError> {
        validate_non_empty(drawer_id, "drawerId")?;
        validate_non_empty(changed_by, "changedBy")?;
        let row_uuid = require_uuid(drawer_id, "drawerId")?;
        let fingerprint = self.recomputed_fingerprint(drawer_id, |drawer| {
            drawer.udc_code = to_lattice.udc_code.clone();
            drawer.wikidata_qid = to_lattice.wikidata_qid.clone();
        })?;
        let id_pred = text_id_eq(Column::new(T_DRAWERS, "id"), drawer_id);
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        // A refusal (a missing drawer, a failed validation, the gate) cannot
        // cross the `StorageResult` closure: it is threaded out through
        // `refusal` and returned as is.
        let mut refusal: Option<LocusKitError> = None;
        let transaction = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            refusal = None;
            let rows = txn.row_store();
            let candidates = rows.query(T_DRAWERS, Some(&id_pred), &[], None, None)?;
            let Some(row) = preferred_row(&candidates, "id", drawer_id) else {
                return Err(carry_out(&mut refusal, LocusKitError::DrawerNotFound { id: drawer_id.to_string() }));
            };
            let id_pred = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(storage_id_text(row.get("id")).unwrap_or_default())); // id-binding: stored-row key
            if !validation(row, rows.as_ref())? {
                return Err(carry_out(&mut refusal,
                    LocusKitError::InvalidContent("reanchor source or accepted result changed".into())));
            }
            let value = |key: &str| match row.get(key) {
                Some(TypedValue::Int(v)) | Some(TypedValue::Bitmap(v)) => *v, _ => 0,
            };
            let prior = BitmapFields { adjective: value("adjectiveBitmap") as u64,
                operational: value("operationalBitmap") as u64,
                provenance: value("provenance") as u64 };
            let prior_anchor = substrate_lib::verbs::LatticeAnchor::udc(
                &string_value_of(row.get("udcCode")));
            let after_anchor = substrate_lib::verbs::LatticeAnchor::udc(&to_lattice.udc_code);
            let event = audit_gate::admit(self.estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(row_uuid.as_u128()),
                substrate_lib::verbs::NounType::Drawer, RowVerb::Mutate,
                Some(prior), Some(prior_anchor), &[], after_anchor,
                &self.vocabulary, stamp, changed_by, None, Some(reason.into()))
                .map_err(|v| carry_out(&mut refusal,
                    LocusKitError::InvalidContent(format!("reanchor rejected by gate: {}", v))))?;
            let values = BTreeMap::from([
                ("udcCode".into(), TypedValue::Text(to_lattice.udc_code.clone())),
                ("udcFacets".into(), to_lattice.udc_facets.as_ref().map_or(TypedValue::Null,
                    |v| TypedValue::Text(v.clone()))),
                ("wikidataQID".into(), to_lattice.wikidata_qid.as_ref().map_or(TypedValue::Null,
                    |v| TypedValue::Text(v.clone()))),
                ("wikidataQidsSecondary".into(), to_lattice.wikidata_qids_secondary.as_ref().map_or(TypedValue::Null,
                    |v| TypedValue::Text(v.clone()))),
                ("content_fingerprint".into(), fingerprint.clone()),
            ]);
            if rows.update(T_DRAWERS, values, &id_pred)? != 1 {
                return Err(carry_out(&mut refusal, LocusKitError::DrawerNotFound { id: drawer_id.to_string() }));
            }
            txn.audit_log().append(pk_audit_event_from(&event))?;
            Ok(())
        });
        if let Some(error) = refusal { return Err(error); }
        transaction.map_err(LocusKitError::Storage)
    }

    // Tunnel CRUD
    // -----------------------------------------------------------------

    /// Insert a tunnel, stamped and checked by [`stamped_tunnel`] (LOCUSKIT_SPEC
    /// § FACT_SOURCE_REGRADE, Receiver, The local tunnel writers): the caller's `adjective_bitmap` must be
    /// one a row may hold, bits 6-11 store the highest of the caller's tier and
    /// the endpoint drawers' tiers (an off-tier endpoint read up), and the
    /// result is checked again, so a public tunnel to a secret drawer is
    /// refused. A refusal is `LocusKitError::InvalidContent` naming the field,
    /// never the value, before any write.
    fn add_tunnel(&self, tunnel: &Tunnel) -> Result<(), LocusKitError> {
        validate_non_empty(&tunnel.source_wing, "sourceWing")?;
        validate_non_empty(&tunnel.source_room, "sourceRoom")?;
        validate_non_empty(&tunnel.target_wing, "targetWing")?;
        validate_non_empty(&tunnel.target_room, "targetRoom")?;
        validate_non_empty(&tunnel.label, "label")?;
        validate_non_empty(&tunnel.added_by, "addedBy")?;
        let stamped = stamped_tunnel(&*self.storage.row_store(), tunnel)?;

        // One parent per child: a drawer may have at
        // most one active Parent tunnel. Kit-level constraint
        // (not a DB-level partial unique index, which PersistenceKit's
        // schema declaration does not expose).
        if tunnel.kind == TunnelKind::Parent {
            if let Some(child_id) = &tunnel.source_drawer_id {
                let existing = self
                    .storage
                    .row_store()
                    .query(
                        T_TUNNELS,
                        Some(&StoragePredicate::all(vec![
                            StoragePredicate::Eq(
                                Column::new(T_TUNNELS, "kind_id"),
                                TypedValue::Int(TunnelKind::Parent.raw_value()),
                            ),
                            text_id_eq(Column::new(T_TUNNELS, "sourceDrawerId"), child_id),
                            StoragePredicate::IsNull(Column::new(
                                T_TUNNELS,
                                "tombstonedAt",
                            )),
                        ])),
                        &[],
                        Some(1),
                        None,
                    )
                    .map_err(LocusKitError::Storage)?;
                if !existing.is_empty() {
                    return Err(LocusKitError::InvalidContent(format!(
                        "Drawer {} already has a parent tunnel",
                        child_id
                    )));
                }
            }
        }

        self.storage
            .row_store()
            .insert(T_TUNNELS, tunnel_values(&stamped))
            .map_err(LocusKitError::Storage)?;

        // Emit tunnel-add telemetry at the post-insert boundary.
        // Tracks link density growth between drawers per estate.
        crate::telemetry::emit_tunnel_add(
            crate::telemetry::epoch_ms_to_secs(tunnel.filed_at),
            &self.estate_uuid,
        );
        Ok(())
    }

    fn draw_audit_stamp(&self, now_millis: i64) -> Result<substrate_types::hlc::HLC, LocusKitError> {
        crate::draw_audit_stamp::draw_audit_stamp(&self.hlc, now_millis)
    }

    /// Insert-only capture: validation, endpoint stamping and the single audit
    /// append share the serializable source transaction (LOCUSKIT_SPEC I-8).
    fn add_tunnel_audited(
        &self, tunnel: &Tunnel, changed_by: &str, now: i64,
    ) -> Result<Tunnel, LocusKitError> {
        validate_non_empty(&tunnel.id, "id")?;
        validate_non_empty(changed_by, "changedBy")?;
        validate_non_empty(&tunnel.source_wing, "sourceWing")?;
        validate_non_empty(&tunnel.source_room, "sourceRoom")?;
        validate_non_empty(&tunnel.target_wing, "targetWing")?;
        validate_non_empty(&tunnel.target_room, "targetRoom")?;
        validate_non_empty(&tunnel.label, "label")?;
        validate_non_empty(&tunnel.added_by, "addedBy")?;
        // Reserve one tick per validated call, even on refusal or no-op, and
        // reuse it across transaction retries so both ports order attempts alike.
        let stamp = crate::stamp::stamp(&mut *self.hlc.lock().map_err(|e| LocusKitError::DatabaseUnavailable(e.to_string()))?, now)?;
        let stored = self.source_transaction_at(now, |txn| {
            let rows = txn.row_store();
            if !matching_rows(rows.as_ref(), T_TUNNELS, "id", &tunnel.id, vec![]).map_err(LocusKitError::Storage)?.is_empty() {
                return Err(LocusKitError::InvalidContent("Tunnel id already exists".to_string()));
            }
            if let (TunnelKind::Parent, Some(child_id)) = (tunnel.kind, &tunnel.source_drawer_id) {
                let scope = vec![
                    StoragePredicate::Eq(Column::new(T_TUNNELS, "kind_id"),
                        TypedValue::Int(TunnelKind::Parent.raw_value())),
                    StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                ];
                if !matching_rows(rows.as_ref(), T_TUNNELS, "sourceDrawerId", child_id, scope).map_err(LocusKitError::Storage)?.is_empty() {
                    return Err(LocusKitError::InvalidContent(format!(
                        "Drawer {child_id} already has a parent tunnel",
                    )));
                }
            }
            let stamped = stamped_tunnel(rows.as_ref(), tunnel)?;
            let bitmaps = [stamped.adjective_bitmap, stamped.operational_bitmap, stamped.provenance_bitmap];
            let writes: Vec<audit_gate::FieldWrite> = audit_gate::basis().into_iter()
                .chain(crate::vocabulary::tunnel_slots()).map(|slot| {
                    let column = match slot.column {
                        audit_gate::Column::Adjective => 0,
                        audit_gate::Column::Operational => 1,
                        audit_gate::Column::Provenance => 2,
                    };
                    audit_gate::FieldWrite {
                        value: bit_field::extract_field(bitmaps[column], slot.shift, slot.width), slot,
                    }
                }).collect();
            let event = audit_gate::admit(
                self.estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(persistence_kit::row_key_derivation::deterministic_row_key(&stamped.id).as_u128()),
                substrate_lib::verbs::NounType::Tunnel, RowVerb::Capture, None, None, &writes,
                substrate_lib::verbs::LatticeAnchor::new(0, 0), &self.tunnel_vocabulary,
                stamp, changed_by, None, None,
            ).map_err(|e| LocusKitError::InvalidContent(format!("Tunnel capture rejected by gate: {e}")))?;
            // Capture starts from zero. Require an exact snapshot so bits
            // outside the vocabulary cannot silently disappear from the audit.
            if event.after_bitmaps != (bitmaps[0], bitmaps[1], bitmaps[2]) {
                return Err(LocusKitError::InvalidContent("Tunnel bitmap contains undeclared fields".to_string()));
            }
            rows.insert(T_TUNNELS, tunnel_values(&stamped)).map_err(LocusKitError::Storage)?;
            txn.audit_log().append(pk_audit_event_from(&event)).map_err(LocusKitError::Storage)?;
            Ok(stamped)
        })?;
        crate::telemetry::emit_tunnel_add(
            crate::telemetry::epoch_ms_to_secs(stored.filed_at), &self.estate_uuid,
        );
        Ok(stored)
    }

    fn get_tunnel(&self, id: &str) -> Result<Option<Tunnel>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_TUNNELS,
                Some(&StoragePredicate::Eq(
                    Column::new(T_TUNNELS, "id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(tunnel_from_row))
    }

    fn tunnels_from_wing(&self, wing: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_TUNNELS,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_TUNNELS, "sourceWing"),
                        TypedValue::Text(wing.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                ])),
                // Filing order, ties broken by id: a lens walks the tunnels
                // in this order, so the order is total and deterministic.
                &[
                    OrderClause::new(Column::new(T_TUNNELS, "filedAt"), OrderDirection::Ascending),
                    OrderClause::new(Column::new(T_TUNNELS, "id"), OrderDirection::Ascending),
                ],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(tunnel_from_row).collect())
    }

    fn tunnels_from_wing_room(&self, wing: &str, room: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_TUNNELS,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_TUNNELS, "sourceWing"),
                        TypedValue::Text(wing.to_string()),
                    ),
                    StoragePredicate::Eq(
                        Column::new(T_TUNNELS, "sourceRoom"),
                        TypedValue::Text(room.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                ])),
                // Filing order, ties broken by id: a lens walks the tunnels
                // in this order, so the order is total and deterministic.
                &[
                    OrderClause::new(Column::new(T_TUNNELS, "filedAt"), OrderDirection::Ascending),
                    OrderClause::new(Column::new(T_TUNNELS, "id"), OrderDirection::Ascending),
                ],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(tunnel_from_row).collect())
    }

    fn tunnels_to_wing(&self, wing: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_TUNNELS,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_TUNNELS, "targetWing"),
                        TypedValue::Text(wing.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                ])),
                &[OrderClause::new(
                    Column::new(T_TUNNELS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(tunnel_from_row).collect())
    }

    fn all_tunnels(&self) -> Result<Vec<Tunnel>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_TUNNELS,
                Some(&StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt"))),
                &[OrderClause::new(
                    Column::new(T_TUNNELS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(tunnel_from_row).collect())
    }

    fn active_tunnels_from_sources(&self, source_ids: &[String]) -> Result<Vec<Tunnel>, LocusKitError> {
        // Every kind named first so the planner seeks the compound
        // `(kind_id, sourceDrawerId)` index. The tunnels table has no
        // single-column index on the drawer columns, and without the leading
        // kind term a drawer-anchored read is a full table scan. Shared
        // spellings are expanded and deduplicated before the bounded endpoint
        // lists. A tunnel can match separate spelling chunks, so physical rows
        // are deduplicated and globally ordered by filedAt/id after all reads.
        // The tombstone, lifecycle and retirement guards stay store-side.
        let spellings = texts_id_spellings(source_ids);
        let mut by_id = BTreeMap::new();
        for chunk in spellings.chunks(BATCHED_TUNNEL_ENDPOINT_CHUNK) {
            let rows = self
                .storage
                .row_store()
                .query(
                    T_TUNNELS,
                    Some(&StoragePredicate::And(vec![
                        StoragePredicate::In(
                            Column::new(T_TUNNELS, "kind_id"),
                            crate::tunnel_operational::TunnelKind::ALL
                                .iter()
                                .map(|k| TypedValue::Int(*k as i64))
                                .collect(),
                        ),
                        in_texts(Column::new(T_TUNNELS, "sourceDrawerId"), chunk.to_vec()),
                        StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                        active_tunnel_predicate(),
                    ])),
                    &[OrderClause::new(
                        Column::new(T_TUNNELS, "filedAt"),
                        OrderDirection::Ascending,
                    )],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            for tunnel in rows.iter().map(tunnel_from_row) {
                by_id.insert(tunnel.id.clone(), tunnel);
            }
        }
        let mut out: Vec<Tunnel> = by_id.into_values().collect();
        out.sort_by(|a, b| a.filed_at.cmp(&b.filed_at).then_with(|| a.id.cmp(&b.id)));
        Ok(out)
    }

    fn active_tunnels_touching(
        &self,
        kinds: &[TunnelKind],
        drawer_ids: &[String],
        direction: crate::tunnel::TunnelReadDirection,
    ) -> Result<Vec<Tunnel>, LocusKitError> {
        use crate::tunnel::TunnelReadDirection;
        if kinds.is_empty() || drawer_ids.is_empty() {
            return Ok(Vec::new());
        }
        // B-11b broadens non-UUID probes too. Pass the supplied text and its
        // lowercase/uppercase forms into the shared lookup; ordinary non-UUID
        // lookup stays byte-exact. Returned endpoints keep their stored text.
        let broadened: Vec<String> = drawer_ids.iter()
            .flat_map(|id| [id.clone(), id.to_lowercase(), id.to_uppercase()])
            .collect();
        let drawer_ids = texts_id_spellings(&broadened);
        // The kind term leads so the planner seeks the compound
        // `(kind_id, sourceDrawerId)` / `(kind_id, targetDrawerId)` index
        // (`schema/indices.rs` idx_tunnels_kind_source_drawer /
        // idx_tunnels_kind_target_drawer). Kinds are sorted and deduplicated
        // so one kind set always compiles to one statement.
        let mut kind_raws: Vec<i64> = kinds.iter().map(|k| k.raw_value()).collect();
        kind_raws.sort_unstable();
        kind_raws.dedup();
        let kind_term = StoragePredicate::In(
            Column::new(T_TUNNELS, "kind_id"),
            kind_raws.into_iter().map(TypedValue::Int).collect(),
        );
        // `Both` is two index-served reads, one per endpoint column, never an
        // OR across the two columns: an OR spanning two columns cannot seek
        // either compound index and falls back to a table scan.
        let endpoint_columns: &[&str] = match direction {
            TunnelReadDirection::Outgoing => &["sourceDrawerId"],
            TunnelReadDirection::Incoming => &["targetDrawerId"],
            TunnelReadDirection::Both => &["sourceDrawerId", "targetDrawerId"],
        };
        // Keyed by tunnel id: a tunnel whose two ends both match (`Both`, or
        // endpoints in two chunks) is read twice and kept once.
        let mut by_id: BTreeMap<String, Tunnel> = BTreeMap::new();
        for chunk in drawer_ids.chunks(BATCHED_TUNNEL_ENDPOINT_CHUNK) {
            for endpoint in endpoint_columns {
                let rows = self
                    .storage
                    .row_store()
                    .query(
                        T_TUNNELS,
                        Some(&StoragePredicate::And(vec![
                            kind_term.clone(),
                            in_texts(Column::new(T_TUNNELS, *endpoint), chunk.to_vec()),
                            StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                            active_tunnel_predicate(),
                        ])),
                        &[],
                        None,
                        None,
                    )
                    .map_err(LocusKitError::Storage)?;
                for tunnel in rows.iter().map(tunnel_from_row) {
                    by_id.insert(tunnel.id.clone(), tunnel);
                }
            }
        }
        // One global order across every chunk and endpoint read: the chunks
        // are separate statements, so a store-side ORDER BY would only order
        // within each.
        let mut out: Vec<Tunnel> = by_id.into_values().collect();
        out.sort_by(|a, b| a.filed_at.cmp(&b.filed_at).then_with(|| a.id.cmp(&b.id)));
        Ok(out)
    }

    // -----------------------------------------------------------------
    // Tunnel retirement
    // -----------------------------------------------------------------

    fn retire_tunnel(
        &self,
        tunnel_id: &str,
        _changed_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        // Fetch the current tunnel to ensure it exists and get the current bitmap.
        let existing = self.get_tunnel(tunnel_id)?
            .ok_or_else(|| LocusKitError::TunnelNotFound { id: tunnel_id.to_string() })?;
        let retired = existing.with_retired();
        let mut vals = std::collections::BTreeMap::new();
        vals.insert("operationalBitmap".to_string(), TypedValue::Bitmap(retired.operational_bitmap));
        self.storage
            .row_store()
            .update(
                T_TUNNELS,
                vals,
                &StoragePredicate::Eq(
                    Column::new(T_TUNNELS, "id"),
                    TypedValue::Text(tunnel_id.to_string()),
                ),
            )
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn unretire_tunnel(
        &self,
        tunnel_id: &str,
        _changed_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        let existing = self.get_tunnel(tunnel_id)?
            .ok_or_else(|| LocusKitError::TunnelNotFound { id: tunnel_id.to_string() })?;
        let active = existing.with_unretired();
        let mut vals = std::collections::BTreeMap::new();
        vals.insert("operationalBitmap".to_string(), TypedValue::Bitmap(active.operational_bitmap));
        self.storage
            .row_store()
            .update(
                T_TUNNELS,
                vals,
                &StoragePredicate::Eq(
                    Column::new(T_TUNNELS, "id"),
                    TypedValue::Text(tunnel_id.to_string()),
                ),
            )
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    /// Clear only the retirement slot against the complete stored snapshot;
    /// unknown legacy fields remain untouched (LOCUSKIT_SPEC I-8).
    fn unretire_tunnel_audited(
        &self, tunnel_id: &str, changed_by: &str, now: i64,
    ) -> Result<Tunnel, LocusKitError> {
        validate_non_empty(tunnel_id, "tunnelId")?;
        validate_non_empty(changed_by, "changedBy")?;
        // A valid unretire attempt consumes one tick even when already clear or
        // missing. Retries use the same reserved stamp, not another clock send.
        let stamp = crate::stamp::stamp(&mut *self.hlc.lock().map_err(|e| LocusKitError::DatabaseUnavailable(e.to_string()))?, now)?;
        self.source_transaction_at(now, |txn| {
            let rows = txn.row_store();
            let stored = matching_rows(rows.as_ref(), T_TUNNELS, "id", tunnel_id, vec![
                StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
            ]).map_err(LocusKitError::Storage)?;
            // Two live spellings of one UUID name no single row: refuse rather
            // than unretire whichever the backend returns first.
            let mut tunnel = match stored.as_slice() {
                [] => return Err(LocusKitError::TunnelNotFound { id: tunnel_id.to_string() }),
                [row] => tunnel_from_row(row),
                _ => return Err(LocusKitError::InvalidContent(format!(
                    "Tunnel id {tunnel_id} matches {} live rows", stored.len(),
                ))),
            };
            if !tunnel.is_retired() {
                return Ok(tunnel);
            }
            let event = audit_gate::admit(
                self.estate_uuid.as_u128(),
                substrate_lib::verbs::RowId(persistence_kit::row_key_derivation::deterministic_row_key(&tunnel.id).as_u128()),
                substrate_lib::verbs::NounType::Tunnel, RowVerb::Mutate,
                Some(BitmapFields {
                    adjective: u64::from_ne_bytes(tunnel.adjective_bitmap.to_ne_bytes()),
                    operational: u64::from_ne_bytes(tunnel.operational_bitmap.to_ne_bytes()),
                    provenance: u64::from_ne_bytes(tunnel.provenance_bitmap.to_ne_bytes()),
                }),
                Some(substrate_lib::verbs::LatticeAnchor::new(0, 0)),
                &[audit_gate::FieldWrite { slot: crate::vocabulary::tunnel_retirement_slot(), value: 0 }],
                substrate_lib::verbs::LatticeAnchor::new(0, 0), &self.tunnel_vocabulary,
                stamp, changed_by, None, None,
            ).map_err(|e| LocusKitError::InvalidContent(format!("Tunnel unretire rejected by gate: {e}")))?;
            tunnel.operational_bitmap = event.after_bitmaps.1;
            rows.update(T_TUNNELS, BTreeMap::from([
                ("operationalBitmap".to_string(), TypedValue::Bitmap(tunnel.operational_bitmap)),
            ]), &StoragePredicate::Eq(Column::new(T_TUNNELS, "id"), TypedValue::Text(tunnel.id.clone())))
                .map_err(LocusKitError::Storage)?;
            txn.audit_log().append(pk_audit_event_from(&event)).map_err(LocusKitError::Storage)?;
            Ok(tunnel)
        })
    }

    fn respond_to_tunnel(
        &self,
        tunnel_id: &str,
        accept: bool,
        changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        let existing = self.get_tunnel(tunnel_id)?
            .ok_or_else(|| LocusKitError::TunnelNotFound { id: tunnel_id.to_string() })?;
        // Only a Proposed tunnel is reviewable — a settled edge cannot be
        // silently rewritten by a stale review request.
        if existing.lifecycle() != TunnelLifecycle::Proposed {
            return Err(LocusKitError::InvalidContent(format!(
                "tunnel {} is {:?} — only a proposed tunnel can be reviewed",
                tunnel_id,
                existing.lifecycle()
            )));
        }
        let reviewed = existing.with_lifecycle(if accept {
            TunnelLifecycle::Active
        } else {
            TunnelLifecycle::Withdrawn
        });
        // Reviewer identity on every transition: record `changed_by` into the ext
        // ledger's reviewedBy. Tolerant of unknown ext tenants; fail-loud on corruption.
        let mut ledger =
            crate::tunnel_review_ledger::TunnelReviewLedger::parse(existing.ext.as_deref())?;
        ledger.record_review(changed_by);
        let mut vals = std::collections::BTreeMap::new();
        vals.insert("operationalBitmap".to_string(), TypedValue::Bitmap(reviewed.operational_bitmap));
        vals.insert(
            "ext".to_string(),
            ledger
                .serialized()
                .map(|s| TypedValue::Json(s.into_bytes()))
                .unwrap_or(TypedValue::Null),
        );
        self.storage
            .row_store()
            .update(
                T_TUNNELS,
                vals,
                &StoragePredicate::Eq(
                    Column::new(T_TUNNELS, "id"),
                    TypedValue::Text(tunnel_id.to_string()),
                ),
            )
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    /// Persist a review-ladder state change: `operational_bitmap` (the
    /// endorsed/contested/lifecycle bits) and the `ext` review ledger, in
    /// one update. Write primitive behind the GLK endorsement verbs —
    /// LocusKit owns the column, GLK owns the review policy.
    ///
    /// Conditional write: if the tunnel is no longer `Proposed` at write
    /// time (because a concurrent `respond_to_tunnel` accepted or withdrew it),
    /// the write is rejected with `TunnelNoLongerProposed` so the caller can
    /// treat the stale model vote as a no-op. The user's lifecycle decision
    /// is always authoritative.
    fn stamp_tunnel_review(
        &self,
        tunnel_id: &str,
        operational_bitmap: i64,
        ext: Option<&str>,
    ) -> Result<(), LocusKitError> {
        use crate::tunnel_operational::TunnelLifecycle;
        let existing = self.get_tunnel(tunnel_id)?
            .ok_or_else(|| LocusKitError::TunnelNotFound { id: tunnel_id.to_string() })?;
        // Conditional write: only apply when the tunnel is still Proposed.
        // A concurrent respond_to_tunnel (accept or withdraw) moves the lifecycle
        // — the stale bitmap from the model reviewer must not clobber that decision.
        if existing.lifecycle() != TunnelLifecycle::Proposed {
            return Err(LocusKitError::TunnelNoLongerProposed {
                id: tunnel_id.to_string(),
            });
        }
        let mut vals = std::collections::BTreeMap::new();
        vals.insert(
            "operationalBitmap".to_string(),
            TypedValue::Bitmap(operational_bitmap),
        );
        vals.insert(
            "ext".to_string(),
            ext.map(|s| TypedValue::Json(s.as_bytes().to_vec()))
                .unwrap_or(TypedValue::Null),
        );
        self.storage
            .row_store()
            .update(
                T_TUNNELS,
                vals,
                &StoragePredicate::Eq(
                    Column::new(T_TUNNELS, "id"),
                    TypedValue::Text(tunnel_id.to_string()),
                ),
            )
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    /// Restamp `adjective_bitmap` on a tunnel (bits 6–11 carry the
    /// sensitivity tier per cookbook §2.3). Used by the consolidation
    /// repair prologue (§D.6 #4) to restamp `_consolidated_from` and
    /// `supersedes` tunnels that predate sensitivity inheritance.
    /// No audit event — this is a correction write, not a lifecycle transition.
    /// The new bitmap goes through [`stamped_tunnel`] as every tunnel write
    /// does (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, The local tunnel
    /// writers): `adj_bitmap` must be
    /// one a row may hold, anything else is `LocusKitError::InvalidContent`
    /// naming the field, never the value, before any write; and bits 6-11 store
    /// the highest of the repair's tier, the tunnel's stored tier (read up) and
    /// the endpoint drawers' tiers, so a repair never lowers a tunnel's tier.
    /// A bitmap the floor makes secret with public (I-22) is refused the same
    /// way.
    fn stamp_tunnel_adjective_bitmap(
        &self,
        tunnel_id: &str,
        adj_bitmap: i64,
    ) -> Result<(), LocusKitError> {
        if let Some(detail) = crate::fact_source_regrade::unfileable_access(adj_bitmap) {
            return Err(LocusKitError::InvalidContent(detail.to_string()));
        }
        // Verify the tunnel exists first so we can return TunnelNotFound; its
        // endpoints are what the stamp reads.
        let mut tunnel = self.get_tunnel(tunnel_id)?
            .ok_or_else(|| LocusKitError::TunnelNotFound { id: tunnel_id.to_string() })?;
        // The stored tier is a floor too: the derived tier never replaces it.
        let stored_tier = crate::adjectives::AdjectiveSensitivity::from_raw_upward(
            bit_field::extract_field(tunnel.adjective_bitmap, 6, 6)).raw_value();
        tunnel.adjective_bitmap = bit_field::write_field(
            stored_tier.max(bit_field::extract_field(adj_bitmap, 6, 6)), adj_bitmap, 6, 6);
        let stamped = stamped_tunnel(&*self.storage.row_store(), &tunnel)?;
        let mut vals = std::collections::BTreeMap::new();
        vals.insert("adjectiveBitmap".to_string(), TypedValue::Bitmap(stamped.adjective_bitmap));
        self.storage
            .row_store()
            .update(
                T_TUNNELS,
                vals,
                &StoragePredicate::Eq(
                    Column::new(T_TUNNELS, "id"),
                    TypedValue::Text(tunnel_id.to_string()),
                ),
            )
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    // -----------------------------------------------------------------
    // Outline helpers (node-tree integrity, NT-L5)
    // -----------------------------------------------------------------

    fn outline_children(&self, parent_drawer_id: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_TUNNELS,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_TUNNELS, "kind_id"),
                        TypedValue::Int(TunnelKind::Parent.raw_value()),
                    ),
                    text_id_eq(Column::new(T_TUNNELS, "targetDrawerId"), parent_drawer_id),
                    StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                ])),
                &[OrderClause::new(
                    Column::new(T_TUNNELS, "order_key"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(tunnel_from_row).collect())
    }

    fn outline_ancestors(&self, drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        let mut ancestors: Vec<String> = Vec::new();
        let mut current = drawer_id.to_string();
        let max_depth = 256;
        while ancestors.len() < max_depth {
            let rows = self
                .storage
                .row_store()
                .query(
                    T_TUNNELS,
                    Some(&StoragePredicate::all(vec![
                        StoragePredicate::Eq(
                            Column::new(T_TUNNELS, "kind_id"),
                            TypedValue::Int(TunnelKind::Parent.raw_value()),
                        ),
                        text_id_eq(Column::new(T_TUNNELS, "sourceDrawerId"), &current),
                        StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                    ])),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            let row = match preferred_row(&rows, "sourceDrawerId", &current) {
                Some(r) => r,
                None => break,
            };
            let tunnel = tunnel_from_row(row);
            match tunnel.target_drawer_id {
                Some(parent_id) => {
                    ancestors.push(parent_id.clone());
                    current = parent_id;
                }
                None => break,
            }
        }
        ancestors.reverse();
        Ok(ancestors)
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
        // Tombstone every matching parent edge before installing the new parent.
        let existing = self
            .storage
            .row_store()
            .query(
                T_TUNNELS,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_TUNNELS, "kind_id"),
                        TypedValue::Int(TunnelKind::Parent.raw_value()),
                    ),
                    text_id_eq(Column::new(T_TUNNELS, "sourceDrawerId"), child_id),
                    StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
                ])),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        for row in &existing {
            let old_tunnel = tunnel_from_row(row);
            self.storage
                .row_store()
                .update(
                    T_TUNNELS,
                    {
                        let mut vals = std::collections::BTreeMap::new();
                        vals.insert(
                            "tombstonedAt".to_string(),
                            TypedValue::Timestamp(now),
                        );
                        vals
                    },
                    &StoragePredicate::Eq(
                        Column::new(T_TUNNELS, "id"),
                        TypedValue::Text(old_tunnel.id),
                    ),
                )
                .map_err(LocusKitError::Storage)?;
        }

        // Create the new parent tunnel if new_parent_id is provided.
        if let Some(parent_id) = new_parent_id {
            let mut tunnel = Tunnel::new(
                uuid::Uuid::new_v4().to_string(),
                wing.to_string(),
                room.to_string(),
                wing.to_string(),
                room.to_string(),
                "parent".to_string(),
                added_by.to_string(),
                now,
            );
            tunnel.kind = TunnelKind::Parent;
            tunnel.source_drawer_id = Some(child_id.to_string());
            tunnel.target_drawer_id = Some(parent_id.to_string());
            tunnel.order_key = Some(order_key);
            self.add_tunnel(&tunnel)?;
        }

        Ok(())
    }

    // -----------------------------------------------------------------
    // KGFact CRUD
    // -----------------------------------------------------------------

    fn add_kg_fact(&self, fact: &KGFact) -> Result<(), LocusKitError> {
        validate_non_empty(&fact.subject, "subject")?;
        validate_non_empty(&fact.predicate, "predicate")?;
        validate_non_empty(&fact.object, "object")?;
        // The adjective must be one a row may hold: a sensitivity field (bits
        // 6-11) that is one of the four tiers, a trust field (bits 18-23)
        // that is a declared trust raw 0-6, and never secret with public
        // exportability, I-22 (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
        // Refusals). The
        // inbound seam refuses the same bitmaps from a peer, so a fact filed
        // here with one would be refused by every peer. The error names the
        // field, never the value.
        if let Some(detail) = crate::fact_source_regrade::unfileable_access(fact.adjective_bitmap) {
            return Err(LocusKitError::InvalidContent(detail.to_string()));
        }
        // source_drawer_id = "" is the "not anchored to a specific drawer"
        // sentinel, used by the MCP surface for freestanding triples and by
        // palace import for facts whose anchor lives in the foreign estate.
        // Non-empty values are admitted as-is.
        self.storage
            .row_store()
            .insert(T_KG_FACTS, kg_fact_values(fact))
            .map_err(LocusKitError::Storage)?;

        // Emit KGFact-add telemetry at the post-insert boundary.
        // Tracks knowledge-graph growth rate per estate.
        crate::telemetry::emit_kgfact_add(
            crate::telemetry::epoch_ms_to_secs(fact.filed_at),
            &self.estate_uuid,
        );
        Ok(())
    }

    fn withdraw_kg_fact(
        &self,
        id: &str,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        validate_non_empty(id, "id")?;
        validate_non_empty(changed_by, "changed_by")?;

        // Derive the canonical row key for the audit log: UUID passthrough for
        // UUID-shaped IDs; SHA-256 truncated name-based UUID for arbitrary strings.
        // deterministic_row_key handles both.
        let row_uuid = persistence_kit::row_key_derivation::deterministic_row_key(id);

        // State slot: bits 0-5 of the adjective bitmap. Its legal values are the
        // declared RowState raws (`declared_state_raws::DECLARED`). They must
        // match the Swift `DrawerStore.withdrawKGFact` stateSlot literal;
        // `GuardianPairParityTests` (`drawerStoreWithdrawKGFactSlotLegalValuesMatchesState`)
        // cross-checks them.
        let state_slot = audit_gate::FieldSlot::with_values(
            audit_gate::Column::Adjective,
            0,
            6,
            "state",
            declared_state_raws::DECLARED,
        );

        // One tick per logical mutation. The stamp is taken outside the closure,
        // before the transaction opens; it is deterministic because the clock
        // parameter is caller-supplied.
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;

        // Read the current kg_facts row and the source drawer for lattice
        // anchor derivation INSIDE the serializable transaction so that
        // `prior` and `anchor` are derived from the same consistent snapshot
        // as the update and the audit append. A concurrent writer between an
        // outside-transaction read and the transaction open could otherwise
        // lose an update on `after_bitmaps`.
        //
        // LocusKitErrors (e.g. "kgFact not found", gate rejection) cannot
        // propagate directly through a `StorageResult<()>` closure; they are
        // threaded out via `validation_error` using the same pattern as
        // `atomic_file_conflict_proposals`.
        let mut validation_error: Option<LocusKitError> = None;
        let tx_result = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let run = || -> Result<(), LocusKitError> {
                let row_store = txn.row_store();

                // READ 1 (inside transaction): kg_facts row → prior bitmaps.
                let fact_rows = row_store
                    .query(
                        T_KG_FACTS,
                        Some(&StoragePredicate::Eq(
                            Column::new(T_KG_FACTS, "id"),
                            TypedValue::Text(id.to_string()),
                        )),
                        &[],
                        Some(1),
                        None,
                    )
                    .map_err(LocusKitError::Storage)?;
                let fact_row = fact_rows
                    .first()
                    .ok_or_else(|| LocusKitError::InvalidContent(format!("kgFact not found: {id}")))?;
                let prior = BitmapFields {
                    adjective:   i64_value_of(fact_row.get("adjectiveBitmap")) as u64,
                    operational: i64_value_of(fact_row.get("operationalBitmap")) as u64,
                    provenance:  i64_value_of(fact_row.get("provenanceBitmap")) as u64,
                };
                let source_drawer_id = storage_id_text(fact_row.get("sourceDrawerID")).unwrap_or_default();
                let prior_operational = i64_value_of(fact_row.get("operationalBitmap"));

                // READ 2 (inside transaction): source drawer → lattice anchor.
                // KGFact rows carry no UDC/QID of their own; the source drawer
                // is the canonical anchor source. A null anchor is used when
                // source_drawer_id is empty or the drawer cannot be found;
                // audit_gate::admit accepts null anchors without rejection.
                let anchor: substrate_lib::verbs::LatticeAnchor = if source_drawer_id.is_empty() {
                    substrate_lib::verbs::LatticeAnchor::new(0, 0)
                } else {
                    let drawer_rows = row_store
                        .query(
                            T_DRAWERS,
                            Some(&text_id_eq(Column::new(T_DRAWERS, "id"), &source_drawer_id)),
                            &[],
                            None,
                            None,
                        )
                        .map_err(LocusKitError::Storage)?;
                    if let Some(drawer_row) = preferred_row(&drawer_rows, "id", &source_drawer_id) {
                        let udc = string_value_of(drawer_row.get("udcCode"));
                        let qid = string_value_of(drawer_row.get("wikidataQID"));
                        substrate_lib::verbs::LatticeAnchor::udc_qid(&udc, &qid)
                    } else {
                        substrate_lib::verbs::LatticeAnchor::new(0, 0)
                    }
                };

                // Route through the substrate write gate: validates the
                // active→withdrawn transition (verb Retract), enforces I-22
                // bitmap invariants, and emits the sealed snapshot event.
                let event = audit_gate::admit(
                    self.estate_uuid.as_u128(),
                    substrate_lib::verbs::RowId(row_uuid.as_u128()),
                    substrate_lib::verbs::NounType::KGFact,
                    RowVerb::Retract,
                    Some(prior),
                    Some(anchor),
                    &[audit_gate::FieldWrite {
                        slot: state_slot.clone(),
                        value: State::Withdrawn.raw_value(),
                    }],
                    anchor,
                    &self.vocabulary,
                    stamp,
                    changed_by,
                    None,
                    reason.map(str::to_string),
                )
                .map_err(|v| {
                    LocusKitError::InvalidContent(format!("kgFact withdrawal rejected by gate: {}", v))
                })?;

                // Materialized projection: write the merged adjective snapshot
                // to the live kg_facts row. Append the sealed event to the
                // audit log. Both writes are atomic in this same transaction.
                //
                // Bit 14 (`FACT_VECTORS_INDEXED_FLAG`) is set on the retired
                // row, outside the gate like every write of that derived bit: a
                // retired fact may hold span vectors under any encoder lane (its
                // current model's, or a replaced model's left behind when
                // `EncoderModelStore::activate` cleared the bit before a
                // re-encode), and a retired fact with the bit set is exactly the
                // span-encode duty's sweep item. The sweep deletes under every
                // lane and clears the bit, so each retirement is swept at most
                // once.
                let mut update_vals = BTreeMap::new();
                update_vals.insert(
                    "adjectiveBitmap".to_string(),
                    TypedValue::Bitmap(event.after_bitmaps.0),
                );
                update_vals.insert(
                    "operationalBitmap".to_string(),
                    TypedValue::Bitmap(prior_operational | KGFact::FACT_VECTORS_INDEXED_FLAG),
                );
                let update_pred = StoragePredicate::Eq(
                    Column::new(T_KG_FACTS, "id"),
                    TypedValue::Text(id.to_string()),
                );
                let audit_row = pk_audit_event_from(&event);
                row_store.update(T_KG_FACTS, update_vals, &update_pred).map_err(LocusKitError::Storage)?;
                txn.audit_log().append(audit_row).map_err(LocusKitError::Storage)?;
                Ok(())
            };
            match run() {
                Ok(()) => Ok(()),
                Err(e) => {
                    validation_error = Some(e);
                    Err(persistence_kit::error::StorageError::TransactionConflict {
                        detail: "withdraw_kg_fact failed".to_string(),
                    })
                }
            }
        });
        if let Some(e) = validation_error {
            return Err(e);
        }
        tx_result.map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn accept_kg_fact(&self, id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError> {
        validate_non_empty(id, "id")?;
        validate_non_empty(changed_by, "changed_by")?;
        let row_uuid = persistence_kit::row_key_derivation::deterministic_row_key(id);
        // The declared slot itself, so the gate's vocabulary lookup matches it
        // exactly. The vocabulary declares no kg_facts-specific operational
        // slot; `feature_flags` (bits 12–23) is a value-unconstrained bitset
        // that covers bit 15.
        let flags_slot = crate::vocabulary::union_slots()
            .into_iter()
            .find(|slot| slot.label == "feature_flags")
            .ok_or_else(|| LocusKitError::InvalidContent("operational feature_flags slot is not declared".into()))?;
        let stamp = crate::stamp::stamp(&mut self.hlc.lock().unwrap(), now)?;
        let mut validation_error: Option<LocusKitError> = None;
        let tx_result = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let run = || -> Result<(), LocusKitError> {
                let row_store = txn.row_store();
                let fact_rows = row_store
                    .query(
                        T_KG_FACTS,
                        Some(&StoragePredicate::Eq(Column::new(T_KG_FACTS, "id"), TypedValue::Text(id.to_string()))),
                        &[],
                        Some(1),
                        None,
                    )
                    .map_err(LocusKitError::Storage)?;
                let fact_row = fact_rows
                    .first()
                    .ok_or_else(|| LocusKitError::InvalidContent(format!("kgFact not found: {id}")))?;
                let prior_operational = i64_value_of(fact_row.get("operationalBitmap"));
                if prior_operational & KGFact::PROVISIONAL_MASK == 0 {
                    return Err(LocusKitError::InvalidContent(format!("kgFact is not provisional: {id}")));
                }
                // The audit entry records only the fact review bits: the gate sees
                // the operational bitmap masked to `KGFact::REVIEW_BITS_MASK`, so
                // bit 14 (`fact_vectors_indexed`), the extraction axes and the free
                // bits stay out of the review record. The row keeps every other bit
                // (written below).
                let prior_review = prior_operational & KGFact::REVIEW_BITS_MASK;
                let prior = BitmapFields {
                    adjective:   i64_value_of(fact_row.get("adjectiveBitmap")) as u64,
                    operational: prior_review as u64,
                    provenance:  i64_value_of(fact_row.get("provenanceBitmap")) as u64,
                };
                // The lattice anchor is the source drawer's, as in `withdraw_kg_fact`; null when unanchored.
                let source_drawer_id = storage_id_text(fact_row.get("sourceDrawerID")).unwrap_or_default();
                let mut anchor = substrate_lib::verbs::LatticeAnchor::new(0, 0);
                if !source_drawer_id.is_empty() {
                    let drawer_rows = row_store
                        .query(
                            T_DRAWERS,
                            Some(&text_id_eq(Column::new(T_DRAWERS, "id"), &source_drawer_id)),
                            &[],
                            None,
                            None,
                        )
                        .map_err(LocusKitError::Storage)?;
                    if let Some(drawer_row) = preferred_row(&drawer_rows, "id", &source_drawer_id) {
                        anchor = substrate_lib::verbs::LatticeAnchor::udc_qid(
                            &string_value_of(drawer_row.get("udcCode")),
                            &string_value_of(drawer_row.get("wikidataQID")),
                        );
                    }
                }
                // The review bits of slot 12–23 with bit 15 cleared.
                let flags = bit_field::extract_field(prior_review, flags_slot.shift, flags_slot.width);
                let cleared = flags & !(1i64 << (KGFact::PROVISIONAL_BIT - flags_slot.shift));
                let event = audit_gate::admit(
                    self.estate_uuid.as_u128(),
                    substrate_lib::verbs::RowId(row_uuid.as_u128()),
                    substrate_lib::verbs::NounType::KGFact,
                    RowVerb::Mutate,
                    Some(prior),
                    Some(anchor),
                    &[audit_gate::FieldWrite { slot: flags_slot.clone(), value: cleared }],
                    anchor,
                    &self.vocabulary,
                    stamp,
                    changed_by,
                    None,
                    Some("accepted".to_string()),
                )
                .map_err(|v| LocusKitError::InvalidContent(format!("kgFact accept rejected by gate: {}", v)))?;
                let mut update_vals = BTreeMap::new();
                // The row clears bit 15 and keeps every other bit, which the
                // masked audit snapshot does not carry.
                update_vals.insert("operationalBitmap".to_string(), TypedValue::Bitmap(prior_operational & !KGFact::PROVISIONAL_MASK));
                let update_pred = StoragePredicate::Eq(Column::new(T_KG_FACTS, "id"), TypedValue::Text(id.to_string()));
                let audit_row = pk_audit_event_from(&event);
                row_store.update(T_KG_FACTS, update_vals, &update_pred).map_err(LocusKitError::Storage)?;
                txn.audit_log().append(audit_row).map_err(LocusKitError::Storage)?;
                Ok(())
            };
            match run() {
                Ok(()) => Ok(()),
                Err(e) => {
                    validation_error = Some(e);
                    Err(persistence_kit::error::StorageError::TransactionConflict {
                        detail: "accept_kg_fact failed".to_string(),
                    })
                }
            }
        });
        if let Some(e) = validation_error {
            return Err(e);
        }
        tx_result.map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn get_kg_fact(&self, id: &str) -> Result<Option<KGFact>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_KG_FACTS,
                Some(&StoragePredicate::Eq(
                    Column::new(T_KG_FACTS, "id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let facts = rows.first().map(kg_fact_from_row).into_iter().collect();
        Ok(crate::fact_derivation_binding::FactDerivationBindingStore::filter_accepted_fact_derivations(
            self.storage.as_ref(), self, facts)?.into_iter().next())
    }

    fn kg_facts_for_drawer(&self, source_drawer_id: &str) -> Result<Vec<KGFact>, LocusKitError> {
        // Currently-believed facts (declared Cluster A, raws 0-3) from one
        // source drawer. An undeclared raw reads as `.rejected`, so it is not
        // in the set.
        let rows = self
            .storage
            .row_store()
            .query(
                T_KG_FACTS,
                Some(&StoragePredicate::all(vec![
                    text_id_eq(Column::new(T_KG_FACTS, "sourceDrawerID"), &source_drawer_id),
                    declared_state_raws::membership(
                        Column::new(T_KG_FACTS, "g_state_cluster"),
                        declared_state_raws::CURRENTLY_BELIEVED,
                    ),
                ])),
                &[OrderClause::new(
                    Column::new(T_KG_FACTS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let facts: Vec<KGFact> = rows.iter().map(kg_fact_from_row).collect();

        // Emit KGFact-query telemetry at the post-query boundary.
        // query="drawer" identifies the per-drawer query path.
        crate::telemetry::emit_kgfact_query(facts.len(), &self.estate_uuid, "drawer");
        crate::fact_derivation_binding::FactDerivationBindingStore::filter_accepted_fact_derivations(
            self.storage.as_ref(), self, facts)
    }

    // -----------------------------------------------------------------
    // Proposal CRUD
    // -----------------------------------------------------------------

    fn add_proposal(&self, proposal: &Proposal) -> Result<(), LocusKitError> {
        // Lattice anchor required per cookbook §2.7 (I-16). target_row_id
        // is intentionally not validated — brand-new-object proposals
        // carry no existing target.
        validate_non_empty(&proposal.lattice_anchor.udc_code, "latticeAnchor.udcCode")?;
        self.storage
            .row_store()
            .insert(T_PROPOSALS, proposal_values(proposal))
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn get_proposal(&self, id: &str) -> Result<Option<Proposal>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_PROPOSALS,
                Some(&StoragePredicate::Eq(
                    Column::new(T_PROPOSALS, "id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(proposal_from_row))
    }

    fn proposals_for_target(&self, target_row_id: &str) -> Result<Vec<Proposal>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_PROPOSALS,
                Some(&StoragePredicate::Eq(
                    Column::new(T_PROPOSALS, "targetRowID"),
                    TypedValue::Text(target_row_id.to_string()),
                )),
                &[OrderClause::new(
                    Column::new(T_PROPOSALS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(proposal_from_row).collect())
    }

    // -----------------------------------------------------------------
    // Association CRUD
    // -----------------------------------------------------------------

    fn add_association(&self, association: &Association) -> Result<(), LocusKitError> {
        // Edge endpoints + added_by required (mirroring add_tunnel); lattice
        // anchor required per cookbook §2.7 (I-16, mirroring add_proposal).
        validate_non_empty(&association.source_wing, "sourceWing")?;
        validate_non_empty(&association.source_room, "sourceRoom")?;
        validate_non_empty(&association.target_wing, "targetWing")?;
        validate_non_empty(&association.target_room, "targetRoom")?;
        validate_non_empty(&association.label, "label")?;
        validate_non_empty(&association.added_by, "addedBy")?;
        validate_non_empty(
            &association.lattice_anchor.udc_code,
            "latticeAnchor.udcCode",
        )?;
        match self
            .storage
            .row_store()
            .insert(T_ASSOCIATIONS, association_values(association))
        {
            Ok(_) => {}
            // The natural-key uniqueness constraint (v10) rejected a duplicate edge
            // insert: the association already exists. Treat it as a successful no-op.
            Err(persistence_kit::error::StorageError::DuplicateKey { .. }) => {}
            Err(e) => return Err(LocusKitError::Storage(e)),
        }
        Ok(())
    }

    fn get_association(&self, id: &str) -> Result<Option<Association>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_ASSOCIATIONS,
                Some(&StoragePredicate::Eq(
                    Column::new(T_ASSOCIATIONS, "id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(association_from_row))
    }

    fn associations_from(&self, wing: &str, room: &str) -> Result<Vec<Association>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_ASSOCIATIONS,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_ASSOCIATIONS, "sourceWing"),
                        TypedValue::Text(wing.to_string()),
                    ),
                    StoragePredicate::Eq(
                        Column::new(T_ASSOCIATIONS, "sourceRoom"),
                        TypedValue::Text(room.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_ASSOCIATIONS, "tombstonedAt")),
                ])),
                &[OrderClause::new(
                    Column::new(T_ASSOCIATIONS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(association_from_row).collect())
    }

    fn associations_to(&self, wing: &str, room: &str) -> Result<Vec<Association>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_ASSOCIATIONS,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_ASSOCIATIONS, "targetWing"),
                        TypedValue::Text(wing.to_string()),
                    ),
                    StoragePredicate::Eq(
                        Column::new(T_ASSOCIATIONS, "targetRoom"),
                        TypedValue::Text(room.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_ASSOCIATIONS, "tombstonedAt")),
                ])),
                &[OrderClause::new(
                    Column::new(T_ASSOCIATIONS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(association_from_row).collect())
    }

    // -----------------------------------------------------------------
    // LearnedReference CRUD
    // -----------------------------------------------------------------

    fn add_learned_reference(&self, reference: &LearnedReference) -> Result<(), LocusKitError> {
        // handle + added_by required; lattice anchor required per cookbook
        // §2.7 (I-16, mirroring add_association). source_catalog_id is
        // intentionally not validated — a reference may be ungrounded.
        validate_non_empty(&reference.handle, "handle")?;
        validate_non_empty(&reference.added_by, "addedBy")?;
        validate_non_empty(&reference.lattice_anchor.udc_code, "latticeAnchor.udcCode")?;
        self.storage
            .row_store()
            .insert(T_LEARNED_REFERENCES, learned_reference_values(reference))
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn get_learned_reference(&self, id: &str) -> Result<Option<LearnedReference>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_LEARNED_REFERENCES,
                Some(&StoragePredicate::Eq(
                    Column::new(T_LEARNED_REFERENCES, "id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(learned_reference_from_row))
    }

    fn learned_references_from_source(
        &self,
        source_catalog_id: &str,
    ) -> Result<Vec<LearnedReference>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_LEARNED_REFERENCES,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_LEARNED_REFERENCES, "sourceCatalogID"),
                        TypedValue::Text(source_catalog_id.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_LEARNED_REFERENCES, "tombstonedAt")),
                ])),
                &[OrderClause::new(
                    Column::new(T_LEARNED_REFERENCES, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(learned_reference_from_row).collect())
    }

    // -----------------------------------------------------------------
    // Source catalog CRUD
    // -----------------------------------------------------------------

    fn add_source_catalog_entry(&self, entry: &SourceCatalogEntry) -> Result<(), LocusKitError> {
        // handle + added_by required; lattice anchor required per cookbook
        // §2.7 (I-16). The genuine anchor recorded here is what the learn
        // verb copies onto each LearnedReference, so an empty anchor would
        // propagate a fabricated identity — hence the hard rejection.
        validate_non_empty(&entry.handle, "handle")?;
        validate_non_empty(&entry.added_by, "addedBy")?;
        validate_non_empty(&entry.lattice_anchor.udc_code, "latticeAnchor.udcCode")?;
        self.storage
            .row_store()
            .insert(T_SOURCE_CATALOG, source_catalog_values(entry))
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn get_source_catalog_entry(
        &self,
        id: &str,
    ) -> Result<Option<SourceCatalogEntry>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_SOURCE_CATALOG,
                Some(&StoragePredicate::Eq(
                    Column::new(T_SOURCE_CATALOG, "id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(source_catalog_from_row))
    }

    fn source_catalog_entry_for_handle(
        &self,
        handle: &str,
    ) -> Result<Option<SourceCatalogEntry>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_SOURCE_CATALOG,
                Some(&StoragePredicate::Eq(
                    Column::new(T_SOURCE_CATALOG, "handle"),
                    TypedValue::Text(handle.to_string()),
                )),
                &[OrderClause::new(
                    Column::new(T_SOURCE_CATALOG, "firstSeen"),
                    OrderDirection::Ascending,
                )],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(source_catalog_from_row))
    }

    // -----------------------------------------------------------------
    // Diary CRUD
    // -----------------------------------------------------------------

    fn add_diary_entry(&self, entry: &DiaryEntry) -> Result<(), LocusKitError> {
        validate_non_empty(&entry.agent_name, "agentName")?;
        validate_non_empty(&entry.entry, "entry")?;
        validate_non_empty(&entry.topic, "topic")?;
        validate_non_empty(&entry.wing, "wing")?;
        validate_non_empty(&entry.room, "room")?;
        validate_non_empty(&entry.embedding_model_id, "embeddingModelID")?;
        self.storage
            .row_store()
            .insert(T_DIARY, diary_values(entry))
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn get_diary_entry(&self, id: &str) -> Result<Option<DiaryEntry>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_DIARY,
                Some(&StoragePredicate::Eq(
                    Column::new(T_DIARY, "id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(diary_from_row))
    }

    fn read_diary(
        &self,
        agent_name: &str,
        last_n: usize,
    ) -> Result<Vec<DiaryEntry>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_DIARY,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_DIARY, "agentName"),
                        TypedValue::Text(agent_name.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_DIARY, "tombstonedAt")),
                ])),
                &[OrderClause::new(
                    Column::new(T_DIARY, "filedAt"),
                    OrderDirection::Descending,
                )],
                Some(last_n),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(diary_from_row).collect())
    }

    fn read_diary_in_wing(
        &self,
        agent_name: &str,
        wing: &str,
        last_n: usize,
    ) -> Result<Vec<DiaryEntry>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_DIARY,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new(T_DIARY, "agentName"),
                        TypedValue::Text(agent_name.to_string()),
                    ),
                    StoragePredicate::Eq(
                        Column::new(T_DIARY, "wing"),
                        TypedValue::Text(wing.to_string()),
                    ),
                    StoragePredicate::IsNull(Column::new(T_DIARY, "tombstonedAt")),
                ])),
                &[OrderClause::new(
                    Column::new(T_DIARY, "filedAt"),
                    OrderDirection::Descending,
                )],
                Some(last_n),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(diary_from_row).collect())
    }

    // -----------------------------------------------------------------
    // Recall trace CRUD
    // -----------------------------------------------------------------

    fn insert_recall_trace(&self, item: &RecallTraceItem) -> Result<(), LocusKitError> {
        self.storage
            .row_store()
            .insert(T_RECALL_TRACE, recall_trace_values(item))
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn insert_recall_traces(&self, items: &[RecallTraceItem], now: i64) -> Result<(), LocusKitError> {
        // An empty slice is a no-op and opens no transaction. Otherwise every
        // row is inserted inside one serializable source transaction at the
        // caller's `now`, so the batch is all-or-nothing: the first failing
        // insert (a duplicate id, say) rolls back the rows before it.
        // PersistenceKit's Rust RowStore has no multi-row insert primitive, so
        // each row is its own insert on the transaction's row store.
        if items.is_empty() { return Ok(()); }
        self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let rows = txn.row_store();
            for item in items {
                rows.insert(T_RECALL_TRACE, recall_trace_values(item))?;
            }
            Ok(())
        }).map_err(LocusKitError::Storage)
    }

    fn get_recall_trace(&self, id: &str) -> Result<Option<RecallTraceItem>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_RECALL_TRACE,
                Some(&StoragePredicate::Eq(
                    Column::new(T_RECALL_TRACE, "id"),
                    TypedValue::Text(id.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.first().map(recall_trace_from_row))
    }

    fn recall_trace_since(&self, since: &str) -> Result<Vec<RecallTraceItem>, LocusKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                T_RECALL_TRACE,
                Some(&StoragePredicate::Gte(
                    Column::new(T_RECALL_TRACE, "recalledAt"),
                    TypedValue::Text(since.to_string()),
                )),
                &[OrderClause::new(
                    Column::new(T_RECALL_TRACE, "recalledAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(recall_trace_from_row).collect())
    }

    fn recent_recall_traces(
        &self,
        since: &str,
        now: &str,
    ) -> Result<Vec<RecallTraceItem>, LocusKitError> {
        // The in-memory store uses TEXT ISO8601 timestamps for `recalledAt`.
        // Lexicographic comparison is correct for canonical ISO8601 strings.
        let rows = self
            .storage
            .row_store()
            .query(
                T_RECALL_TRACE,
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Gte(
                        Column::new(T_RECALL_TRACE, "recalledAt"),
                        TypedValue::Text(since.to_string()),
                    ),
                    StoragePredicate::Lte(
                        Column::new(T_RECALL_TRACE, "recalledAt"),
                        TypedValue::Text(now.to_string()),
                    ),
                ])),
                &[OrderClause::new(
                    Column::new(T_RECALL_TRACE, "recalledAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(recall_trace_from_row).collect())
    }

    fn mark_recall_trace_used(&self, id: &str, _now: i64) -> Result<(), LocusKitError> {
        let item = self
            .get_recall_trace(id)?
            .ok_or_else(|| LocusKitError::RecallTraceItemNotFound { id: id.to_string() })?;
        if item.used() {
            // Idempotent — already-marked rows skip the update.
            return Ok(());
        }
        let updated = item.with_used();
        self.storage
            .row_store()
            .update(
                T_RECALL_TRACE,
                recall_trace_values(&updated),
                &StoragePredicate::Eq(
                    Column::new(T_RECALL_TRACE, "id"),
                    TypedValue::Text(id.to_string()),
                ),
            )
            .map_err(LocusKitError::Storage)?;
        Ok(())
    }

    fn prune_recall_traces(&self, cutoff: &str) -> Result<usize, LocusKitError> {
        // Delete trace rows with recalledAt < cutoff. `cutoff` is an ISO8601
        // TEXT string; lexicographic `<` on canonical UTC ISO8601 strings
        // equals numeric less-than on the timestamps (fleet date rule).
        // `delete` returns the number of rows removed.
        self.storage
            .row_store()
            .delete(
                T_RECALL_TRACE,
                &StoragePredicate::Lt(
                    Column::new(T_RECALL_TRACE, "recalledAt"),
                    TypedValue::Text(cutoff.to_string()),
                ),
            )
            .map_err(LocusKitError::Storage)
    }

    fn mark_recall_traces_used(
        &self,
        target: &str,
        since: &str,
        now: &str,
    ) -> Result<usize, LocusKitError> {
        // Fetch all trace rows for `target` in the window [since, now].
        // ISO8601 string comparison is equivalent to numeric timestamp
        // comparison for canonical UTC ISO8601 strings (fleet date rule).
        let rows = self
            .storage
            .row_store()
            .query(
                T_RECALL_TRACE,
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::Eq(
                        Column::new(T_RECALL_TRACE, "target"),
                        TypedValue::Text(target.to_string()),
                    ),
                    StoragePredicate::Gte(
                        Column::new(T_RECALL_TRACE, "recalledAt"),
                        TypedValue::Text(since.to_string()),
                    ),
                    StoragePredicate::Lte(
                        Column::new(T_RECALL_TRACE, "recalledAt"),
                        TypedValue::Text(now.to_string()),
                    ),
                ])),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;

        let mut touched = 0usize;
        for row in &rows {
            let item = recall_trace_from_row(row);
            if item.used() {
                // Idempotent — already-marked rows are skipped.
                continue;
            }
            let updated = item.with_used();
            self.storage
                .row_store()
                .update(
                    T_RECALL_TRACE,
                    recall_trace_values(&updated),
                    &StoragePredicate::Eq(
                        Column::new(T_RECALL_TRACE, "id"),
                        TypedValue::Text(updated.id.clone()),
                    ),
                )
                .map_err(LocusKitError::Storage)?;
            touched += 1;
        }
        Ok(touched)
    }

    fn count_recall_traces(&self) -> Result<usize, LocusKitError> {
        // Query all rows in the recall_trace table (no predicate = full scan).
        // The table is bounded by retention pruning so this is not unbounded.
        let rows = self
            .storage
            .row_store()
            .query(T_RECALL_TRACE, None, &[], None, None)
            .map_err(LocusKitError::Storage)?;
        Ok(rows.len())
    }

    fn upsert_recall_ratings(
        &self,
        ratings: &[crate::recall_rating::RecallRating],
    ) -> Result<(), LocusKitError> {
        if ratings.is_empty() {
            return Ok(());
        }
        let conflict_columns = vec!["drawer_id".to_string()];
        for rating in ratings {
            self.storage
                .row_store()
                .upsert(T_RECALL_RATINGS, recall_rating_values(rating), &conflict_columns)
                .map_err(LocusKitError::Storage)?;
        }
        Ok(())
    }

    fn recall_ratings(
        &self,
        ids: &[&str],
    ) -> Result<Vec<crate::recall_rating::RecallRating>, LocusKitError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let schema = crate::recall_rating::recall_ratings_schema();
        if self
            .storage
            .current_schema_version_for(&schema.kit_id)
            .map_err(LocusKitError::Storage)?
            == 0
        {
            return Ok(Vec::new());
        }
        let mut ratings = Vec::with_capacity(ids.len());
        for id in ids {
            let rows = self
                .storage
                .row_store()
                .query(
                    T_RECALL_RATINGS,
                    Some(&text_id_eq(Column::new(T_RECALL_RATINGS, "drawer_id"), &((*id)))),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            if let Some(row) = preferred_row(&rows, "drawer_id", id) {
                ratings.push(recall_rating_from_row(row));
            }
        }
        Ok(ratings)
    }

    fn count_drawer_rows(&self) -> Result<usize, LocusKitError> {
        // COUNT(*) on the drawers table — bypasses all row-decode logic so
        // corrupt rows (e.g. a poison timestamp) are still counted. Used by the
        // vault-export fail-loud path: a non-zero count when recall returns 0
        // means the corpus is bricked, not empty.
        //
        // Hint drawers (AI_Charter_Hint room) are normal recallable drawers
        // and are counted like any other drawer.
        self.storage
            .row_store()
            .count(T_DRAWERS, None)
            .map_err(LocusKitError::Storage)
    }

    fn count_status_drawers(&self) -> Result<crate::status_counts::DrawerStatusCounts, LocusKitError> {
        // Three COUNT queries; no drawer row is read. Cluster A is the defined raw
        // states 0–3, so an undefined raw is never counted active.
        let mut visible = vec![
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
            bulk_exportable(T_DRAWERS),
        ];
        let cluster_a = StoragePredicate::Or(
            [State::Active, State::Pending, State::Contested, State::Accepted].into_iter()
                .map(|state| StoragePredicate::BitwiseEq {
                    column: Column::new(T_DRAWERS, "adjectiveBitmap"),
                    expected: state.raw_value(),
                    mask: 0x3F,
                })
                .collect(),
        );
        let rows = self.storage.row_store();
        let count = |predicates: Vec<StoragePredicate>| {
            rows.count(T_DRAWERS, Some(&StoragePredicate::And(predicates))).map_err(LocusKitError::Storage)
        };
        let active = count(visible.iter().cloned().chain([cluster_a]).collect())?;
        visible.push(StoragePredicate::Neq(Column::new(T_DRAWERS, "content"), TypedValue::Text(String::new())));
        let subject_eligible = count(visible.clone())?;
        visible.push(StoragePredicate::IsNotNull(Column::new(T_DRAWERS, "subject")));
        let subject_bearing = count(visible)?;
        Ok(crate::status_counts::DrawerStatusCounts { active, subject_eligible, subject_bearing })
    }

    fn count_status_kg_facts(&self) -> Result<crate::status_counts::KGFactStatusCounts, LocusKitError> {
        let source = self.fact_derivation_acceptance_source();
        // One COUNT query over the active facts; then, on an estate
        // carrying the derivation protocol, only the facts with a derivation
        // marker or a binding row are read and put through
        // `filter_accepted_fact_derivations`, and the ones it drops are
        // subtracted.
        let active_facts = declared_state_raws::membership(
            Column::new(T_KG_FACTS, "g_state_cluster"),
            declared_state_raws::CURRENTLY_BELIEVED,
        );
        let rows = self.storage.row_store();
        let active = rows.count(T_KG_FACTS, Some(&active_facts)).map_err(LocusKitError::Storage)?;
        if !crate::fact_derivation_binding::FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(
            self.storage.as_ref(), source.as_deref())? {
            return Ok(crate::status_counts::KGFactStatusCounts { active });
        }
        // The facts acceptance can drop: those marked with a derivation
        // result, and those a binding row names. Every other active fact is
        // kept by `filter_accepted_fact_derivations` unread.
        let mut candidate_ids = std::collections::BTreeSet::new();
        let marked = StoragePredicate::And(vec![
            active_facts.clone(),
            StoragePredicate::IsNotNull(Column::new(T_KG_FACTS, "derivation_result_id")),
        ]);
        for row in rows.query(T_KG_FACTS, Some(&marked), &[], None, None).map_err(LocusKitError::Storage)? {
            if let Some(TypedValue::Text(id)) = row.get("id") { candidate_ids.insert(id.clone()); }
        }
        for row in rows.query("fact_derivation_bindings", None, &[], None, None).map_err(LocusKitError::Storage)? {
            if let Some(TypedValue::Text(id)) = row.get("id") { candidate_ids.insert(id.clone()); }
        }
        if candidate_ids.is_empty() {
            return Ok(crate::status_counts::KGFactStatusCounts { active });
        }
        // Read the active candidates in bounded `IN` batches, in id order so
        // the reads are deterministic.
        let ordered: Vec<String> = candidate_ids.into_iter().collect();
        let mut candidates = Vec::new();
        for batch in ordered.chunks(512) {
            let predicate = StoragePredicate::And(vec![
                active_facts.clone(),
                StoragePredicate::In(Column::new(T_KG_FACTS, "id"),
                    batch.iter().map(|id| TypedValue::Text(id.clone())).collect()),
            ]);
            candidates.extend(rows.query(T_KG_FACTS, Some(&predicate), &[], None, None)
                .map_err(LocusKitError::Storage)?.iter().map(kg_fact_from_row));
        }
        let kept: std::collections::HashSet<String> =
            crate::fact_derivation_binding::FactDerivationBindingStore::filter_accepted_fact_derivations_with_acceptance_source(
                self.storage.as_ref(), source.as_deref(), candidates.clone())?
                .into_iter().map(|fact| fact.id).collect();
        let dropped = candidates.iter().filter(|fact| !kept.contains(&fact.id)).count();
        Ok(crate::status_counts::KGFactStatusCounts { active: active - dropped })
    }

    fn count_tunnel_rows(&self) -> Result<usize, LocusKitError> {
        self.storage
            .row_store()
            .count(T_TUNNELS, None)
            .map_err(LocusKitError::Storage)
    }

    fn count_tunnel_states(&self) -> Result<crate::status_counts::TunnelStateCounts, LocusKitError> {
        crate::status_counts::count_tunnel_states(&*self.storage.row_store(), T_TUNNELS)
    }

    fn count_kg_fact_rows(&self) -> Result<usize, LocusKitError> {
        // One COUNT(*) on the kg_facts table, retired facts included.
        // Used by the composite topology-change signature so the governor detects
        // standalone KG-fact writes that produce no audit event.
        self.storage
            .row_store()
            .count(T_KG_FACTS, None)
            .map_err(LocusKitError::Storage)
    }

    fn count_node_rows(&self) -> Result<usize, LocusKitError> {
        // COUNT(*) on the nodes table — including tombstoned nodes. For the
        // composite topology-change signature, so the governor can see node adds.
        self.storage
            .row_store()
            .count(T_NODES, None)
            .map_err(LocusKitError::Storage)
    }

    fn count_tombstoned_node_rows(&self) -> Result<usize, LocusKitError> {
        // lifecycle 1 = tombstoned, 0 = active; NodeStore::tombstone_node sets it.
        // A tombstone keeps the row, so the governor needs this count to see it.
        self.storage
            .row_store()
            .count(T_NODES, Some(&StoragePredicate::Eq(Column::new(T_NODES, "lifecycle"), TypedValue::Int(1))))
            .map_err(LocusKitError::Storage)
    }

    // -----------------------------------------------------------------
    // Audit reads
    // -----------------------------------------------------------------

    fn audit_events_for_row(
        &self,
        row_id: &str,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        let uuid = require_uuid(row_id, "rowID")?;
        let pk_events = self
            .storage
            .audit_log()
            .events_for_row(uuid)
            .map_err(LocusKitError::Storage)?;
        Ok(pk_events.iter().map(substrate_audit_event_from).collect())
    }

    fn audit_events(
        &self,
        after: Option<substrate_types::hlc::HLC>,
        limit: usize,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        let pk_events = self
            .storage
            .audit_log()
            .iterate(after, None, limit)
            .map_err(LocusKitError::Storage)?;
        Ok(pk_events.iter().map(substrate_audit_event_from).collect())
    }

    fn tombstoned_rows_without_expunge_audit(&self) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        // Step 1: fetch all tombstoned drawers (tombstonedAt IS NOT NULL),
        // ordered by tombstonedAt ascending so the result is deterministic.
        // The idx_drawers_tombstoned index covers this predicate on SQL backends.
        let rows = self
            .storage
            .row_store()
            .query(
                T_DRAWERS,
                Some(&StoragePredicate::IsNotNull(Column::new(
                    T_DRAWERS,
                    "tombstonedAt",
                ))),
                &[OrderClause::new(
                    Column::new(T_DRAWERS, "tombstonedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let tombstoned: Vec<crate::drawer::Drawer> = rows
            .iter()
            .map(drawer_from_row)
            .collect::<Result<Vec<_>, _>>()?;

        if tombstoned.is_empty() {
            return Ok(Vec::new());
        }

        // Step 2: parse drawer IDs as UUIDs — the audit log uses RowKey = Uuid.
        // Every drawer ID stored in the database must be a valid UUID (the write
        // gate validates this at insert time). An unparseable ID here means the
        // row is corrupt; propagate as an error rather than silently skipping.
        let row_keys: Vec<uuid::Uuid> = tombstoned
            .iter()
            .map(|d| require_uuid(&d.id, "drawerId"))
            .collect::<Result<Vec<_>, _>>()?;

        // Step 3: batch query — which of these tombstoned row_ids already have
        // a "tombstone" or "expungeOrphan" audit event?
        //
        // On SQL backends (SQLite, PostgreSQL) this resolves to a single
        // indexed query equivalent to:
        //   SELECT DISTINCT row_id FROM _storagekit_audit
        //   WHERE row_id IN (...) AND verb IN ('tombstone', 'expungeOrphan')
        //
        // On the InMemory backend the AuditLog scans its event vec once.
        // Either way: two total queries (drawers + audit batch) instead of
        // N+1 (drawers + one events_for_row per tombstoned drawer).
        let covered = self
            .storage
            .audit_log()
            .row_ids_with_audit_verbs(&row_keys, &["tombstone", "expungeOrphan"])
            .map_err(LocusKitError::Storage)?;

        // Step 4: return only those tombstoned drawers whose UUID is absent
        // from the covered set — these are the crash-window orphans.
        let orphans = tombstoned
            .into_iter()
            .zip(row_keys.into_iter())
            .filter(|(_, key)| !covered.contains(key))
            .map(|(drawer, _)| drawer)
            .collect();

        Ok(orphans)
    }

    // -----------------------------------------------------------------
    // Summary surface
    // -----------------------------------------------------------------

    fn list_wings(&self) -> Result<Vec<WingSummary>, LocusKitError> {
        // enumerate wings from the node tree (depth=1, active).
        let row_store = self.storage.row_store();
        let wing_rows = row_store
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "depth"),
                        TypedValue::Int(1),
                    ),
                    StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                ])),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let mut result: Vec<WingSummary> = Vec::new();
        for wing_row in &wing_rows {
            let wing_id = string_value_of(wing_row.get("id"));
            let wing_name = string_value_of(wing_row.get("display_name"));
            let room_rows = row_store
                .query(
                    T_NODES,
                    Some(&StoragePredicate::And(vec![
                        text_id_eq(Column::new(T_NODES, "parent_id"), &wing_id),
                        StoragePredicate::Eq(
                            Column::new(T_NODES, "depth"),
                            TypedValue::Int(2),
                        ),
                        StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                    ])),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            let room_ids: Vec<String> =
                room_rows.iter().map(|r| string_value_of(r.get("id"))).collect();
            let drawer_count = if room_ids.is_empty() {
                0
            } else {
                // `parent_node_id IN (...)` over the wing's rooms and their
                // chests (ADR-026), IN_LIST_CHUNK_SIZE parents per statement.
                let mut parents = room_ids.clone();
                parents.extend(self.chest_node_ids_in_rooms(&room_ids)?);
                self.count_live_drawers_parented_by(&parents)?
            };
            result.push(WingSummary {
                name: wing_name,
                drawer_count,
                room_count: room_ids.len() as i64,
            });
        }
        result.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(result)
    }

    fn list_rooms(&self, wing: Option<&str>) -> Result<Vec<RoomSummary>, LocusKitError> {
        // enumerate rooms from the node tree. Wing nodes are
        // depth=1, room nodes are depth=2 under them.
        let row_store = self.storage.row_store();
        let wing_predicate = match wing {
            Some(w) => {
                let wing_lookup = Node::normalize_lookup_name(w);
                StoragePredicate::And(vec![
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "lookup_name"),
                        TypedValue::Text(wing_lookup),
                    ),
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "depth"),
                        TypedValue::Int(1),
                    ),
                    StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                ])
            }
            None => StoragePredicate::And(vec![
                StoragePredicate::Eq(
                    Column::new(T_NODES, "depth"),
                    TypedValue::Int(1),
                ),
                StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
            ]),
        };
        let wing_rows = row_store
            .query(T_NODES, Some(&wing_predicate), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        let mut result: Vec<RoomSummary> = Vec::new();
        for wing_row in &wing_rows {
            let wing_id = string_value_of(wing_row.get("id"));
            let wing_name = string_value_of(wing_row.get("display_name"));
            let room_rows = row_store
                .query(
                    T_NODES,
                    Some(&StoragePredicate::And(vec![
                        text_id_eq(Column::new(T_NODES, "parent_id"), &wing_id),
                        StoragePredicate::Eq(
                            Column::new(T_NODES, "depth"),
                            TypedValue::Int(2),
                        ),
                        StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                    ])),
                    &[],
                    None,
                    None,
                )
                .map_err(LocusKitError::Storage)?;
            for room_row in &room_rows {
                let room_id = string_value_of(room_row.get("id"));
                let room_name = string_value_of(room_row.get("display_name"));
                // The room and its chests (ADR-026): a room's count is its subtree.
                let mut parents = vec![room_id.clone()];
                parents.extend(self.chest_node_ids_in_room(&room_id)?);
                let drawer_count = self.count_live_drawers_parented_by(&parents)?;
                result.push(RoomSummary {
                    wing: wing_name.clone(),
                    name: room_name,
                    drawer_count,
                });
            }
        }
        result.sort_by(|a, b| {
            let key_a = format!("{}\0{}", a.wing, a.name);
            let key_b = format!("{}\0{}", b.wing, b.name);
            key_a.cmp(&key_b)
        });
        Ok(result)
    }

    // -----------------------------------------------------------------
    // Unfiltered full-corpus reads (recall surface)
    // -----------------------------------------------------------------

    fn all_proposals(&self) -> Result<Vec<Proposal>, LocusKitError> {
        // All rows — no predicate filters out any state. Order by filedAt
        // ascending so results are stable and repeatable.
        let rows = self
            .storage
            .row_store()
            .query(
                T_PROPOSALS,
                None,
                &[OrderClause::new(
                    Column::new(T_PROPOSALS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(proposal_from_row).collect())
    }

    fn all_associations(&self) -> Result<Vec<Association>, LocusKitError> {
        // Non-tombstoned associations, filedAt ascending. Mirrors the
        // tombstone guard in associations_from/associations_to.
        let rows = self
            .storage
            .row_store()
            .query(
                T_ASSOCIATIONS,
                Some(&StoragePredicate::IsNull(Column::new(
                    T_ASSOCIATIONS,
                    "tombstonedAt",
                ))),
                &[OrderClause::new(
                    Column::new(T_ASSOCIATIONS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(association_from_row).collect())
    }

    fn all_learned_references(&self) -> Result<Vec<LearnedReference>, LocusKitError> {
        // Non-tombstoned learned references, filedAt ascending. Mirrors
        // the tombstone guard in learned_references_from_source.
        let rows = self
            .storage
            .row_store()
            .query(
                T_LEARNED_REFERENCES,
                Some(&StoragePredicate::IsNull(Column::new(
                    T_LEARNED_REFERENCES,
                    "tombstonedAt",
                ))),
                &[OrderClause::new(
                    Column::new(T_LEARNED_REFERENCES, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(learned_reference_from_row).collect())
    }

    fn all_kg_facts(&self) -> Result<Vec<KGFact>, LocusKitError> {
        // KG-facts in the declared Cluster A (raws 0-3: active, pending,
        // contested, accepted). `g_state_cluster` stores the raw 6-bit state,
        // and an undeclared raw reads as `.rejected`, so it is not in the set;
        // Cluster B and C are excluded. Mirrors kg_facts_for_drawer but
        // without the source-drawer predicate.
        let rows = self
            .storage
            .row_store()
            .query(
                T_KG_FACTS,
                Some(&declared_state_raws::membership(
                    Column::new(T_KG_FACTS, "g_state_cluster"),
                    declared_state_raws::CURRENTLY_BELIEVED,
                )),
                &[OrderClause::new(
                    Column::new(T_KG_FACTS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let facts: Vec<KGFact> = rows.iter().map(kg_fact_from_row).collect();

        // Emit KGFact-query telemetry at the post-query boundary.
        // query="all" identifies the estate-wide query path.
        crate::telemetry::emit_kgfact_query(facts.len(), &self.estate_uuid, "all");
        crate::fact_derivation_binding::FactDerivationBindingStore::filter_accepted_fact_derivations(
            self.storage.as_ref(), self, facts)
    }

    fn all_kg_facts_including_retired(&self) -> Result<Vec<KGFact>, LocusKitError> {
        // No state-cluster predicate — return every row, all lifecycle states,
        // so callers can trace the full evolution of structured knowledge.
        // This is the backing query for `moot_fact_timeline`.
        let rows = self
            .storage
            .row_store()
            .query(
                T_KG_FACTS,
                None,
                &[OrderClause::new(
                    Column::new(T_KG_FACTS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let facts: Vec<KGFact> = rows.iter().map(kg_fact_from_row).collect();

        // Emit KGFact-query telemetry at the post-query boundary.
        // query="timeline" distinguishes the all-history path from the
        // active-only "all" path in emitted telemetry.
        crate::telemetry::emit_kgfact_query(facts.len(), &self.estate_uuid, "timeline");
        crate::fact_derivation_binding::FactDerivationBindingStore::filter_accepted_fact_derivations(
            self.storage.as_ref(), self, facts)
    }

    fn all_diary_entries(&self) -> Result<Vec<DiaryEntry>, LocusKitError> {
        // Non-tombstoned diary entries, filedAt ascending. Mirrors the
        // tombstone guard used in read_diary / read_diary_in_wing.
        let rows = self
            .storage
            .row_store()
            .query(
                T_DIARY,
                Some(&StoragePredicate::IsNull(Column::new(
                    T_DIARY,
                    "tombstonedAt",
                ))),
                &[OrderClause::new(
                    Column::new(T_DIARY, "filedAt"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(rows.iter().map(diary_from_row).collect())
    }

    // ── Temporal reads ───────────────────────────────────────────────────────

    fn fingerprints_captured_in(
        &self,
        start_epoch: i64,
        end_epoch: i64,
    ) -> Result<Vec<Fingerprint256>, LocusKitError> {
        // Event time is the only clock (schema v23: eventTime NOT NULL);
        // served by idx_drawers_eventTime.
        let pred = StoragePredicate::all(vec![
            StoragePredicate::Gte(
                Column::new(T_DRAWERS, "eventTime"),
                TypedValue::Timestamp(start_epoch),
            ),
            StoragePredicate::Lte(
                Column::new(T_DRAWERS, "eventTime"),
                TypedValue::Timestamp(end_epoch),
            ),
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
        ]);
        let rows = self
            .storage
            .row_store()
            .query(
                T_DRAWERS,
                Some(&pred),
                &[OrderClause::new(
                    Column::new(T_DRAWERS, "id"),
                    OrderDirection::Ascending,
                )],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        // Read the persisted content_fingerprint column directly
        // (LocusKitSchema v9). DrawerStore computes the fingerprint once at
        // insert and refreshes it at every update that can change a fingerprint
        // input (see `recomputed_fingerprint`), so this read path is a column
        // decode, not a recompute.
        rows.iter()
            .map(|row| {
                let id = match row.get("id") {
                    Some(TypedValue::Text(s)) => s.clone(),
                    _ => String::new(),
                };
                stored_fingerprint(row, &id)
            })
            .collect::<Result<Vec<_>, _>>()
    }

    fn fingerprint_bit_series(
        &self,
        bit: usize,
        bucket_seconds: i64,
        bucket_count: usize,
        ending_at: i64,
    ) -> Result<Vec<bool>, LocusKitError> {
        if bit > 255 {
            return Err(LocusKitError::InvalidContent(format!(
                "fingerprint_bit_series: bit {} out of range [0, 255]",
                bit
            )));
        }
        if bucket_seconds < 1 {
            return Err(LocusKitError::InvalidContent(format!(
                "fingerprint_bit_series: bucket_seconds {} must be ≥ 1",
                bucket_seconds
            )));
        }
        if bucket_count == 0 {
            return Ok(Vec::new());
        }

        // `bucket_seconds` is a bucket width in seconds, while `ending_at` and the
        // captured `event_time` values are epoch milliseconds. Convert the width to
        // ms so all three share one unit.
        let bucket_millis = bucket_seconds * 1000;
        let window_start = ending_at - (bucket_count as i64) * bucket_millis;
        // Event time is the only clock (schema v23: eventTime NOT NULL);
        // served by idx_drawers_eventTime.
        let pred = StoragePredicate::all(vec![
            StoragePredicate::Gte(
                Column::new(T_DRAWERS, "eventTime"),
                TypedValue::Timestamp(window_start),
            ),
            StoragePredicate::Lte(
                Column::new(T_DRAWERS, "eventTime"),
                TypedValue::Timestamp(ending_at),
            ),
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
        ]);
        let rows = self
            .storage
            .row_store()
            .query(T_DRAWERS, Some(&pred), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        // Pre-compute (event_time, fingerprint) for all drawers in the window.
        // drawer.event_time is read from the eventTime column; drawer_from_row fails on a row without one.
        // The fingerprint itself is read from the persisted content_fingerprint
        // column (LocusKitSchema v9), not recomputed; see `fingerprints_captured_in`
        // above, which reads the same column.
        let captures: Vec<(i64, Fingerprint256)> = rows
            .iter()
            .map(|row| {
                let d = drawer_from_row(row)?;
                let fp = stored_fingerprint(row, &d.id)?;
                Ok((d.event_time, fp))
            })
            .collect::<Result<Vec<_>, LocusKitError>>()?;

        Ok((0..bucket_count)
            .map(|i| {
                let bucket_lower = ending_at - (bucket_count - i) as i64 * bucket_millis;
                let is_last = i == bucket_count - 1;
                captures.iter().any(|(t, fp)| {
                    let in_bucket = if is_last {
                        // Final bucket: [lower, ending_at] inclusive upper.
                        *t >= bucket_lower && *t <= ending_at
                    } else {
                        // [lower, upper): exclusive upper so edge belongs to later bucket.
                        let bucket_upper =
                            ending_at - (bucket_count - i - 1) as i64 * bucket_millis;
                        *t >= bucket_lower && *t < bucket_upper
                    };
                    in_bucket && temporal_bit_set(fp, bit)
                })
            })
            .collect())
    }

    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        // The container-fingerprint aggregate lives in the same backing
        // `Storage` this core wraps; build a read-only view over it and
        // enumerate the room-level rows. `ContainerFingerprintStore::new`
        // re-opens the LocusKit schema, a no-op once the estate is open
        // (the version gate short-circuits). No drawer scan happens here —
        // the OR aggregates are read straight from `container_fingerprints`.
        let fp_store = ContainerFingerprintStore::new(Arc::clone(&self.storage))?;
        fp_store.room_level_entries()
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
        // The container-fingerprint aggregate lives in the same backing
        // `Storage` this core wraps; build a view over it and OR the
        // drawer's bitmaps into the room-level and wing-rollup rows.
        // `ContainerFingerprintStore::new` re-opens the LocusKit schema, a
        // no-op once the estate is open (the version gate short-circuits).
        let fp_store = ContainerFingerprintStore::new(Arc::clone(&self.storage))?;
        fp_store.or_in(wing, room, adjective, operational, provenance, now)
    }

    fn and_in_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
        operational: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        // AND the operational bitmap into the operationalAND column only,
        // leaving the three OR columns unchanged. Used after a bit-CLEAR
        // event on a live (non-tombstoned) drawer.
        let fp_store = ContainerFingerprintStore::new(Arc::clone(&self.storage))?;
        fp_store.and_in_operational(wing, room, operational, now)
    }

    fn rebuild_container_fingerprints(&self, now: i64) -> Result<(), LocusKitError> {
        // Backfill so the aggregate covers every active row and is therefore
        // sound to prune against (spec § 11.5). One full scan at open, which
        // rebuilds the aggregate. Tombstoned drawers are
        // excluded — they are not part of the active set the OR must cover.
        //
        // ## Why the projected (no-blob) scan, and why it is still a FULL scan
        //
        // The scan is deliberately unbounded and unfiltered at the storage
        // tier: the aggregate is only sound to prune against if it covers
        // EVERY active row (§ 11.5). A limit, a sample, or a deferred
        // background rebuild would open a window where pruning runs against an
        // incomplete OR — a correctness regression, not a speed-up. Do not
        // "optimise" this into a bounded read.
        //
        // What narrows is the COLUMN set, not the row set. The fold below
        // reads exactly five fields — `tombstoned_at` (this filter),
        // `parent_node_id` (container grouping), and the three bitmaps
        // (`adjective_bitmap`, `operational_bitmap`, `provenance`) — so the
        // `content` blob is pure waste here. `all_drawers_bounded_projected`
        // issues a genuine projected SELECT over `DRAWER_STRUCTURED_COLUMNS`
        // (every drawer column except the `content` text payload), so the
        // blob is never read off disk; `drawer_from_row`
        // decodes the absent column to `""`. With `limit = None` the row set
        // and the `(eventTime ASC, content ASC, id ASC)` order are exactly
        // those of `all_drawers()`, so the fingerprints are byte-identical to
        // a full-row read while open-time cost stays proportional to the row
        // COUNT rather than to total content. A content-bearing read
        // here makes every subsequent open of a large, imported, or synced
        // estate more expensive, silently, as the estate grows.
        //
        // The structured projection rather than a bespoke five-column one:
        // `drawer_from_row` mints a fresh random `Uuid::new_v4()` when
        // `lineageID` is absent, which would burn entropy per row and break the
        // deterministic-engine rule for no gain — the rebuild never reads
        // `lineage_id`. Every other structured column is a small integer or
        // short text field; the blob is the whole cost.
        let active: Vec<Drawer> = self
            .all_drawers_bounded_projected(None)?
            .into_iter()
            .filter(|d| d.tombstoned_at.is_none())
            .collect();
        // resolve parent_node_id → (wing, room) display names
        // from the node tree so the fingerprint store can group by container.
        let parent_ids: Vec<String> = active.iter().map(|d| d.parent_node_id.clone()).collect();
        let node_names = self.resolve_node_names(&parent_ids)?;
        let fp_store = ContainerFingerprintStore::new(Arc::clone(&self.storage))?;
        fp_store.rebuild_all(&active, &node_names, now)
    }

    fn get_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Option<crate::container_fingerprint_store::ContainerFingerprint>, LocusKitError>
    {
        // Point lookup for one (wing, room) pair — used by the recall
        // pruning path to check the wing-level rollup (room == "") before
        // scanning individual rooms. `ContainerFingerprintStore::new`
        // re-opens the LocusKit schema, a no-op once the estate is open.
        let fp_store = ContainerFingerprintStore::new(Arc::clone(&self.storage))?;
        fp_store.get(wing, room)
    }

    // ── Vague tier (SPEC_CONSOLIDATION_VAGUE_RECALL §3.2 / §4.4 / §5.1) ──

    /// Atomically consolidate N constituents into a pre-built vague drawer.
    ///
    /// In one serializable source transaction, first refuse (`InvalidContent`)
    /// a lineage holding a living drawer (declared states 0–3), before
    /// constituent reads or any write; then read the constituent vault floor,
    /// capture the vague drawer, stamp its `_consolidated_from` tunnels, and OR
    /// representedByVague (bit 21) into every constituent. Historical-only
    /// lineages capture with no predecessor; only fold-in supersedes (R-258).
    /// Any refusal rolls back every source write. Coverage and telemetry follow
    /// commit.
    fn consolidate_transactionally(
        &self,
        vague_drawer: &crate::drawer::Drawer,
        constituent_ids: &[&str],
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        // Pre-condition: vague drawer must have bit 20 set.
        if (vague_drawer.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) == 0 {
            return Err(LocusKitError::InvalidContent(
                "vagueDrawer must have isVague (bit 20) set before calling \
                 consolidate_transactionally"
                    .to_string(),
            ));
        }
        // D5 minimum cluster size.
        if constituent_ids.len() < 3 {
            return Err(LocusKitError::InvalidContent(format!(
                "consolidation requires at least 3 constituents (D5); got {}",
                constituent_ids.len()
            )));
        }

        Self::validate_batch_drawers(std::slice::from_ref(vague_drawer))?;
        let tel_start = std::time::Instant::now();
        let families = estate_families(&self.estate_uuid);
        let request = CaptureRequest::new(vague_drawer.clone());
        let mut failure = None;
        let mut captured = None;
        let result = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let consolidation_result = (|| -> Result<Drawer, LocusKitError> {
                let row_store = txn.row_store();
                let living_drawers = row_store
                    .query(
                        T_DRAWERS,
                        Some(&StoragePredicate::all(vec![
                            id_eq(Column::new(T_DRAWERS, "lineageID"), &vague_drawer.lineage_id),
                            declared_state_raws::membership(
                                Column::new(T_DRAWERS, "g_state_cluster"),
                                declared_state_raws::CURRENTLY_BELIEVED,
                            ),
                        ])),
                        &[],
                        Some(1),
                        None,
                    )
                    .map_err(LocusKitError::Storage)?;
                if !living_drawers.is_empty() {
                    return Err(LocusKitError::InvalidContent(
                        "consolidation into a lineage that already holds a living drawer; fold-in is the only supersession of a vague item".to_string(),
                    ));
                }
                let mut constituent_parent_ids = Vec::with_capacity(constituent_ids.len());
                let mut constituent_op_bitmaps = Vec::with_capacity(constituent_ids.len());
                let mut constituent_actors = Vec::with_capacity(constituent_ids.len());
                for &cid in constituent_ids {
                    let rows = row_store
                        .query(
                            T_DRAWERS,
                            Some(&text_id_eq(Column::new(T_DRAWERS, "id"), cid)),
                            &[],
                            None,
                            None,
                        )
                        .map_err(LocusKitError::Storage)?;
                    let cr = preferred_row(&rows, "id", cid).ok_or_else(|| LocusKitError::DrawerNotFound {
                        id: cid.to_string(),
                    })?;
                    constituent_parent_ids.push(string_value_of(cr.get("parent_node_id")));
                    constituent_op_bitmaps.push(i64_value_of(cr.get("operationalBitmap")));
                    constituent_actors.push(string_value_of(cr.get("addedBy")));
                }
                // The vault floor uses this source transaction's bitmap and
                // actor reads, including the vault-import rule, before capture
                // (LOCUSKIT_SPEC § 5 B-2).
                require_inherited_vault_class(
                    vague_drawer.operational_bitmap,
                    constituent_op_bitmaps.iter().copied()
                        .zip(constituent_actors.iter().map(String::as_str)),
                )?;

                let mut all_parent_ids = Vec::with_capacity(constituent_ids.len() + 1);
                all_parent_ids.push(vague_drawer.parent_node_id.clone());
                all_parent_ids.extend_from_slice(&constituent_parent_ids);
                let node_names = Self::resolve_node_names_in(&*row_store, &all_parent_ids)?;
                let (vague_wing, vague_room) = node_names
                    .get(&vague_drawer.parent_node_id)
                    .cloned()
                    .unwrap_or_default();

                // No predecessor can be selected: the lineage check above
                // refused every living drawer before any constituent read.
                let drawer = self.capture_in(txn, &request, &families, now)?;
                for (i, &cid) in constituent_ids.iter().enumerate() {
                    let c_parent_id = &constituent_parent_ids[i];
                    let (c_wing, c_room) = node_names.get(c_parent_id).cloned().unwrap_or_default();
                    let mut tunnel = Tunnel::new(
                        format!("_consolidated_from:{}:{}", vague_drawer.id, cid),
                        vague_wing.clone(),
                        vague_room.clone(),
                        c_wing,
                        c_room,
                        "_consolidated_from".to_string(),
                        added_by.to_string(),
                        now,
                    );
                    tunnel.kind = TunnelKind::References;
                    tunnel.source_drawer_id = Some(vague_drawer.id.clone());
                    tunnel.target_drawer_id = Some(cid.to_string());
                    // Both endpoints are held; stamp their highest tier (#57, §D.1).
                    let tunnel = stamped_tunnel(&*row_store, &tunnel)?;
                    row_store.insert(T_TUNNELS, tunnel_values(&tunnel)).map_err(LocusKitError::Storage)?;
                }
                self.mark_represented_by_vague_in(txn, constituent_ids)?;
                Ok(drawer)
            })();
            match consolidation_result {
                Ok(drawer) => {
                    captured = Some(drawer);
                    Ok(())
                }
                Err(error) => {
                    failure = Some(error);
                    Err(persistence_kit::error::StorageError::TransactionConflict {
                        detail: "consolidation failed".to_string(),
                    })
                }
            }
        });
        if let Some(error) = failure {
            return Err(error);
        }
        result.map_err(LocusKitError::Storage)?;
        let drawer = captured.ok_or_else(|| LocusKitError::DatabaseUnavailable(
            "consolidation transaction completed without a drawer".to_string(),
        ))?;
        // Report the committed capture before coverage, whose failure cannot
        // undo source writes.
        crate::telemetry::emit_drawer_capture(
            &tel_start,
            crate::telemetry::epoch_ms_to_secs(now),
            &self.estate_uuid,
        );
        self.or_in_coverage(std::slice::from_ref(&drawer), now)?;
        Ok(())
    }


    /// Return a bounded slice of candidate drawers eligible for consolidation.
    ///
    /// Returns active, non-vague (bit 20 = 0), non-absorbed (bit 21 = 0)
    /// drawers ordered oldest-first. The `older_than` aging gate is applied
    /// by the caller (ConsolidationSweep) on top of this result set.
    fn drawers_eligible_for_consolidation(
        &self,
        _older_than: i64,
        limit: usize,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        let row_store = self.storage.row_store();
        // Eligible: not tombstoned, bit-20 clear, bit-21 clear.
        // The full aging gate (D3 recall-clock) and cluster detection (§3.1)
        // are applied by ConsolidationSweep on top of this result set.
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
            // bit 20 (is_vague) must be clear.
            StoragePredicate::BitmaskNone {
                column: Column::new(T_DRAWERS, "operationalBitmap"),
                mask: DrawerFeatureFlags::IS_VAGUE,
            },
            // bit 21 (represented_by_vague) must be clear.
            StoragePredicate::BitmaskNone {
                column: Column::new(T_DRAWERS, "operationalBitmap"),
                mask: DrawerFeatureFlags::REPRESENTED_BY_VAGUE,
            },
        ]);
        let limit_opt = if limit > 0 { Some(limit) } else { None };
        let rows = row_store
            .query(
                T_DRAWERS,
                Some(&predicate),
                &[OrderClause::new(
                    Column::new(T_DRAWERS, "filedAt"),
                    OrderDirection::Ascending,
                )],
                limit_opt,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        decode_rows_skip_corrupt(&rows, "drawers_eligible_for_consolidation")
    }

    /// Return the constituent drawer IDs for a vague item.
    ///
    /// Reads all active `_consolidated_from` tunnels where
    /// `sourceDrawerId == vague_drawer_id`. Used by the two-hop
    /// `vague_recall` verb and by the `expunge_gated` cascade.
    fn constituent_ids_for_vague_item(
        &self,
        vague_drawer_id: &str,
    ) -> Result<Vec<String>, LocusKitError> {
        let row_store = self.storage.row_store();
        let predicate = StoragePredicate::And(vec![
            text_id_eq(Column::new(T_TUNNELS, "sourceDrawerId"), vague_drawer_id),
            StoragePredicate::Eq(
                Column::new(T_TUNNELS, "label"),
                TypedValue::Text("_consolidated_from".to_string()),
            ),
            StoragePredicate::IsNull(Column::new(T_TUNNELS, "tombstonedAt")),
        ]);
        let tunnel_rows = row_store
            .query(T_TUNNELS, Some(&predicate), &[], None, None)
            .map_err(LocusKitError::Storage)?;
        Ok(tunnel_rows
            .iter()
            .filter_map(|r| opt_string_value_of(r.get("targetDrawerId")))
            .collect())
    }

    /// §5.1 fold-in reconsolidation with the named prior: captures the
    /// regenerated v2 in the prior's lineage, supersedes that prior followed
    /// by active or contested siblings in filedAt DESC, id DESC order, writes
    /// one supersedes tunnel per flip and stamped `_consolidated_from` tunnels
    /// to the FULL enlarged constituent set, and ORs `representedByVague`
    /// (bit 21) on every constituent, all in one serializable source transaction.
    /// The prior's gate admits active, contested or accepted; pending siblings
    /// refuse before capture writes, accepted siblings stay, and any refusal
    /// rolls back every source write.
    ///
    /// The vault-class floor reads the prior's and every constituent's bitmap
    /// and actor inside that transaction. R-222: every supersede audit row
    /// records reason `fold-in reconsolidation, vague lineage <UUID>`
    /// (uppercase hyphenated, `uuid_text`) with actor `added_by`, and every audit tick,
    /// v2's genesis included, is `now`. Coverage and telemetry follow the
    /// commit. The caller enforces the vague-level cap (§5.4) and drives the
    /// rejection-rate counter (D10).
    fn fold_in_transactionally(
        &self,
        vague_v2: &crate::drawer::Drawer,
        prior_vague_id: &str,
        enlarged_constituent_ids: &[&str],
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        // Validation failures are returned as errors, not trapped.
        if (vague_v2.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) == 0 {
            return Err(LocusKitError::InvalidContent(
                "vagueV2 must have isVague (bit 20) set before fold_in_transactionally"
                    .to_string(),
            ));
        }
        if enlarged_constituent_ids.len() < 3 {
            return Err(LocusKitError::InvalidContent(format!(
                "fold-in requires at least 3 constituents (D5); got {}",
                enlarged_constituent_ids.len()
            )));
        }
        Self::validate_batch_drawers(std::slice::from_ref(vague_v2))?;
        let tel_start = std::time::Instant::now();
        let families = estate_families(&self.estate_uuid);
        let mut request = CaptureRequest::new(vague_v2.clone());
        request.prior_id = Some(prior_vague_id.to_string());
        request.lineage_id = Some(vague_v2.lineage_id);
        request.fold_in_actor = Some(added_by.to_string());
        let mut failure = None;
        let mut captured = None;
        let result = self.source_transaction(IsolationLevel::Serializable, now, &mut |txn| {
            let fold_result = (|| -> Result<Drawer, LocusKitError> {
                let row_store = txn.row_store();
                let prior_rows = row_store
                    .query(
                        T_DRAWERS,
                        Some(&text_id_eq(Column::new(T_DRAWERS, "id"), prior_vague_id)),
                        &[],
                        None,
                        None,
                    )
                    .map_err(LocusKitError::Storage)?;
                let prior_row = preferred_row(&prior_rows, "id", prior_vague_id)
                    .ok_or_else(|| LocusKitError::DrawerNotFound {
                        id: prior_vague_id.to_string(),
                    })?;
                let prior_op = i64_value_of(prior_row.get("operationalBitmap"));
                if (prior_op & DrawerFeatureFlags::IS_VAGUE) == 0 {
                    return Err(LocusKitError::InvalidContent(format!(
                        "fold-in prior {} is not a vague item", prior_vague_id,
                    )));
                }
                let prior_lineage = string_value_of(prior_row.get("lineageID"));
                if id_key(&prior_lineage) != id_key(&vague_v2.lineage_id.to_string()) {
                    return Err(LocusKitError::InvalidContent(
                        "fold-in v2 must share the prior vague item's lineage (§3.3 containment)"
                            .to_string(),
                    ));
                }

                let mut constituent_parent_ids = Vec::with_capacity(enlarged_constituent_ids.len());
                let mut constituent_op_bitmaps = Vec::with_capacity(enlarged_constituent_ids.len());
                let mut constituent_actors = Vec::with_capacity(enlarged_constituent_ids.len());
                for &cid in enlarged_constituent_ids {
                    let rows = row_store
                        .query(
                            T_DRAWERS,
                            Some(&text_id_eq(Column::new(T_DRAWERS, "id"), cid)),
                            &[],
                            None,
                            None,
                        )
                        .map_err(LocusKitError::Storage)?;
                    let cr = preferred_row(&rows, "id", cid).ok_or_else(|| LocusKitError::DrawerNotFound {
                        id: cid.to_string(),
                    })?;
                    constituent_parent_ids.push(string_value_of(cr.get("parent_node_id")));
                    constituent_op_bitmaps.push(i64_value_of(cr.get("operationalBitmap")));
                    constituent_actors.push(string_value_of(cr.get("addedBy")));
                }
                // The prior and constituent vault marks, including their
                // actors for the vault-import rule, come from this transaction
                // (LOCUSKIT_SPEC § 5 B-2).
                let prior_actor = string_value_of(prior_row.get("addedBy"));
                require_inherited_vault_class(
                    vague_v2.operational_bitmap,
                    constituent_op_bitmaps.iter().copied()
                        .zip(constituent_actors.iter().map(String::as_str))
                        .chain(std::iter::once((prior_op, prior_actor.as_str()))),
                )?;
                let mut all_parent_ids = Vec::with_capacity(enlarged_constituent_ids.len() + 1);
                all_parent_ids.push(vague_v2.parent_node_id.clone());
                all_parent_ids.extend_from_slice(&constituent_parent_ids);
                let node_names = Self::resolve_node_names_in(&*row_store, &all_parent_ids)?;
                let (vague_wing, vague_room) = node_names
                    .get(&vague_v2.parent_node_id)
                    .cloned()
                    .unwrap_or_default();

                // Step 2 (§5.1, R-210): capture resolves the named prior and
                // all eligible siblings, refusing pending siblings before any
                // capture write. Every flip shares this source transaction.
                let drawer = self.capture_in(txn, &request, &families, now)?;

                // Step 3: _consolidated_from tunnels to the FULL enlarged set.
                // The supersedes tunnels were stamped by the capture cascade;
                // stamp these endpoints in the same transaction (#57, §D.1).
                for (i, &cid) in enlarged_constituent_ids.iter().enumerate() {
                    let c_parent_id = &constituent_parent_ids[i];
                    let (c_wing, c_room) = node_names.get(c_parent_id).cloned().unwrap_or_default();
                    let mut tunnel = Tunnel::new(
                        format!("_consolidated_from:{}:{}", vague_v2.id, cid),
                        vague_wing.clone(),
                        vague_room.clone(),
                        c_wing,
                        c_room,
                        "_consolidated_from".to_string(),
                        added_by.to_string(),
                        now,
                    );
                    tunnel.kind = TunnelKind::References;
                    tunnel.source_drawer_id = Some(vague_v2.id.clone());
                    tunnel.target_drawer_id = Some(cid.to_string());
                    // Both endpoint drawers are held: `stamped_tunnel` stamps
                    // the highest of their tiers (§D.1, sensitivity ceiling #57).
                    let tunnel = stamped_tunnel(&*row_store, &tunnel)?;
                    row_store
                        .insert(T_TUNNELS, tunnel_values(&tunnel))
                        .map_err(LocusKitError::Storage)?;
                }

                // Step 4: read and OR bit 21 in the same source transaction,
                // preserving peer-set bits (LOCUSKIT_SPEC § operationalBitmap bit 31: everAccepted).
                self.mark_represented_by_vague_in(txn, enlarged_constituent_ids)?;
                Ok(drawer)
            })();
            match fold_result {
                Ok(drawer) => {
                    captured = Some(drawer);
                    Ok(())
                }
                Err(error) => {
                    // Keep the original error outside StorageResult so it is
                    // returned unchanged after the whole fold-in rolls back.
                    failure = Some(error);
                    Err(persistence_kit::error::StorageError::TransactionConflict {
                        detail: "fold-in failed".to_string(),
                    })
                }
            }
        });
        if let Some(error) = failure {
            return Err(error);
        }
        result.map_err(LocusKitError::Storage)?;
        let drawer = captured.ok_or_else(|| LocusKitError::DatabaseUnavailable(
            "fold-in transaction completed without a drawer".to_string(),
        ))?;
        // Report the committed capture before coverage, as on ordinary capture.
        // Coverage failure does not roll the source writes back.
        crate::telemetry::emit_drawer_capture(
            &tel_start,
            crate::telemetry::epoch_ms_to_secs(now),
            &self.estate_uuid,
        );
        self.or_in_coverage(std::slice::from_ref(&drawer), now)?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests;
#[cfg(test)]
mod identity_inheritance_tests;
#[cfg(test)]
mod source_mutation_session_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
use test_support::*;
#[cfg(test)]
mod gated_write_race_tests;
