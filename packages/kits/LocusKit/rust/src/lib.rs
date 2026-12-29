// lib.rs is the crate index (mod lines and pub use re-exports); it stays over 150 lines for that reason.
//! locus-kit — LocusKit Rust port. Spatial memory for one estate.
//!
//! This crate wraps the temporal knowledge-graph layer with the spatial primitives
//! MemPalace exposes: drawers (verbatim content), wings and rooms
//! (metadata-only taxonomy), tunnels (typed cross-references), and diary
//! entries. LocusKit composes on top of GeniusLocusKit; it does not inherit.
//!
//! ## Crate layout (current)
//!
//! Leaf types:
//!
//! - `estate_types` — RowID, OwnerCredentials, LatticeAnchor, EstateError
//! - `error` — LocusKitError
//! - `audit_types` — BitmapColumn, AuditActor, AuditRow, BitmapState
//! - `provenance` — SourceType, Channel, CaptureChannel, Confirmation, Confidence, Sensitivity, EnrichmentStatus (cookbook §2.5 v0.6)
//! - `summaries` — WingSummary, RoomSummary
//! - `adjectives` — State, Trust, AdjectiveSensitivity, AdjectiveExportability
//! - `recall_trace_item` — RecallTraceItem
//!
//! Schema and estate spine:
//!
//! - `schema` — LocusKitSchema declaration over persistence-kit primitives
//! - `manifest` — ManifestKey enum + ManifestValues snapshot struct
//! - `manifest_rows` — manifest rows read and removed over a bare `Storage` (the upgrade fold)
//! - `drawer_store` — DrawerStore trait, the contract every backend conforms to
//! - `estate` — Estate handle (open / create / close + manifest + estate_uuid)
//!
//! Drawer types, validators, and the pruning aggregate store:
//!
//! - `drawer` — Drawer struct + provenance accessors
//! - `drawer_operational` — CaptureChannel, ContentKind, DrawerFeatureFlags
//!   bitset constants + Drawer accessors
//! - `drawer_fingerprint` — EstateFingerprintFamilies and drawer fingerprint
//!   derivation via the substrate-types SimHash machinery
//! - `drawer_state_validator` — thin adapter to substrate_lib::row_state per M1
//!   per spec § 6.2
//! - `forbidden_combination_validator` — I-3 enforcement (secret + exportable)
//! - `container_fingerprint_store` — ContainerFingerprint OR-reduction and
//!   the maintenance / rebuild API over the `container_fingerprints` table
//!
//! Tunnels, KG facts, diary entries, and the bundle algebra:
//!
//! - `tunnel` — Tunnel struct
//! - `tunnel_operational` — TunnelKind, TunnelDirection, TunnelLifecycle,
//!   TunnelOriginClass, TunnelStrength enums + Tunnel accessors
//! - `kg_fact` — KGFact struct + trust accessor
//! - `kg_fact_operational` — KGExtractorClass, KGAssertionKind,
//!   KGSpecificity, KGConfidenceBand enums + KGFact accessors
//! - `diary_entry` — DiaryEntry struct
//! - `diary_operational` — DiaryEventClass, DiarySeverity, DiaryActorClass,
//!   DiaryBatchMembership enums + DiaryEntry accessors
//! - `node_bundle_store` — Per-node count-vector store over persistence-kit
//!   `Storage`, with `BundleKind` and 1024-byte LE-u32 wire encoding
//! - `bundle_materializer` — Materializes Bundle A from an active drawer
//!   slice via `EstateFingerprintFamilies` + a `SubstrateKernel`
//!
//! DrawerStore concrete impls, the bitmap query engine, and the
//! supporting frame / filter types:
//!
//! - `drawer_store` — extended `DrawerStore` trait with the verb-surface
//!   methods (drawer CRUD, supersession cascade, mutation paths,
//!   tunnel / kg-fact / diary CRUD, recall trace, audit reads, summary)
//! - `drawer_store_inmemory` — `DrawerStoreCore` (storage-agnostic verb-logic
//!   core, pub(crate)) + `InMemoryDrawerStore` (public newtype over the
//!   in-memory backend, test fixture, no persistence across process restarts)
//! - `drawer_store_sqlite` — `SqliteDrawerStore` (public newtype over
//!   `DrawerStoreCore` backed by persistence-kit `SqliteStorage`;
//!   WAL-mode, durable across restarts)
//! - `drawer_store_postgres` — `PostgresDrawerStore` (public newtype over
//!   `DrawerStoreCore` backed by persistence-kit `PostgresStorage`;
//!   pooled, durable across restarts, lazy connection)
//! - `bitmap_ops` — § 7.7 single-row packed-field helpers (and-mask,
//!   threshold-compare, shift-extract)
//! - `filter` — `Filter` enum + `StateCluster`, `HydrationLevel`,
//!   `Ordering`, `RecallFrame`
//! - `bitmap_evaluator` — `BitmapEvaluator::evaluate(...)` four-tier
//!   pipeline (default insertion → bitmap → structured → content → sort)
//!   with historical XOR-fold reconstruction (§ 6.8) and container
//!   pruning (§ 7.9.4 step 1)
//!
//! ## Composition surface
//!
//! - `frames` — `CaptureFrame`, `MutationKind`, `LearnFrame` verb input
//!   frames
//! - `recall_stream` — synchronous paged cursor (`RecallStream`,
//!   `RecallPage`) over the evaluator's output
//! - `estate_verbs` — Estate verb surface: `capture`, `recall`,
//!   `withdraw`, `mutate`, `expunge`, `reanchor`, and `learn`
//!   (`learn` derives a `LearnedReference` from a `SourceCatalogEntry` and
//!   persists it; see estate_verbs/learn.rs § 7.8.2)
//! - `estate_rebin_room` — `Estate::rebin_room`, the room re-bin into
//!   chests (ADR-026, spec § 12)
//! - `estate_audit` — audit / history methods (`audit_trail`,
//!   `bitmap_state`)
//!
//! The vector runner (`tests/lp0_vectors.rs`) exercises the full
//! port end-to-end against the canonical conformance vectors.
//!
//! Three concrete `DrawerStore` implementations ship: `InMemoryDrawerStore`
//! (ephemeral/test fixture), `SqliteDrawerStore` (WAL-mode SQLite, durable),
//! and `PostgresDrawerStore` (pooled PostgreSQL, durable). All three are thin
//! newtypes over `DrawerStoreCore` (the shared verb-logic core), each wrapping
//! the appropriate persistence-kit backend.

pub mod adjectives;
pub mod association;
pub mod association_operational;
pub mod dataset_handle;
pub(crate) mod declared_state_raws;
pub mod default_wings;
/// The integration tests' scratch-directory guard, shared with the unit tests.
#[cfg(test)]
#[path = "../tests/scratch.rs"]
pub(crate) mod test_scratch;
#[cfg(test)]
mod association_tests;
#[cfg(test)]
mod capture_tunnel_tests;
#[cfg(test)]
mod container_fingerprint_coverage_tests;
#[cfg(test)]
mod two_clock_ingest_tests;
#[cfg(test)]
mod capture_into_wing_tests;

pub mod audit_types;
pub mod bitmap_evaluator;
pub mod bitmap_ops;
pub mod bundle_materializer;
mod carry_out;
mod clock_refusal;
#[cfg(test)]
mod clock_refusal_tests;
pub mod container_fingerprint_store;
pub mod diary_entry;
pub mod diary_operational;
mod draw_audit_stamp;
pub mod drawer;
pub mod drawer_fingerprint;
pub mod drawer_id_mint;
pub mod id_binding;
pub mod drawer_operational;
pub mod drawer_state_validator;
pub mod drawer_store;
pub mod drawer_store_inmemory;
// The span-encoder registry over `encoder_models` (schema v19).
pub mod encoder_model_store;
mod encoder_model_row_accessors;
pub mod fact_extractor_model_store;
mod fact_extractor_model_row_accessors;
mod registry_active_bit;
pub mod drawer_store_postgres;
pub mod drawer_store_sqlite;
pub mod error;
pub mod estate;
pub mod estate_audit;
mod estate_clock;
mod estate_stamp;
#[doc(hidden)]
pub use estate_stamp::estate_stamp;
pub mod estate_identity_key_store;
pub mod estate_types;
pub use ed25519_dalek::SigningKey;
pub use estate::IdentityPosture;
pub use estate_identity_key_store::{
    EstateIdentityKeyStore, FileEstateIdentityKeyStore, InMemoryEstateIdentityKeyStore,
};
pub use estate_types::IdentityKeyUnavailableReason;
pub mod estate_verbs;
mod estate_rebin_room;
mod estate_count_node_rows;
mod estate_count_tombstoned_node_rows;
pub mod status_counts;
pub mod filter;
pub mod merkle_rollup;
pub mod fingerprint256_adapters;
pub mod forbidden_combination_validator;
pub mod frames;
pub mod fact_derivation_acceptance_source;
mod fact_derivation_acceptance_pointer;
mod fact_derivation_acceptance_pointer_new;
mod estate_fact_derivation_acceptance_source;
pub mod fact_derivation_binding;
pub mod fact_extraction_source;
pub use fact_derivation_binding::FactDerivationBinding;
pub mod kg_fact;
pub mod kg_fact_search_projection_backfill;
pub mod kg_fact_operational;
pub mod inventory_snapshot_decode;
pub mod learned_reference;
#[cfg(test)]
mod learned_reference_tests;
pub mod manifest;
pub mod manifest_rows;
pub mod node_bundle_store;
pub mod proposal;
pub mod proposal_operational;
#[cfg(test)]
mod proposal_tests;
pub mod provenance;
#[cfg(test)]
mod reanchor_tests;
pub mod recall_rating;
pub mod recall_stream;
pub mod recall_trace_item;
mod record_erasure;
pub mod schema;
pub mod source_catalog_entry;
pub mod subject_register;
pub mod summaries;
pub mod telemetry;
pub mod node;
pub mod node_store;
mod node_store_stamped_chest;
mod stamp;
pub mod tunnel;
pub mod tunnel_operational;
pub mod tunnel_review_ledger;
pub mod vocabulary;
// The vault-import rule (LOCUSKIT_SPEC § operationalBitmap bit 30, The
// vault-import rule): the one predicate for "captured by vault import", read by vault-kit's upgrade step, the Jev gate and the inbound seam.
pub mod vault_import_rule;

pub mod fact_query;

pub mod fact_enumeration;

mod canonical_payload_json;

mod fact_canonical_deletion;

pub mod source_mutation;
pub mod inbound_sync;
/// The inbound sensitivity ceiling over the inbound seam (LOCUSKIT_SPEC
/// § INBOUND_DEVICE_LOCAL_BITS, Where the seam sits).
pub mod sensitivity_filtered_storage;
/// The source re-grade cascade (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE).
pub mod fact_source_regrade;
mod regrade_refusal;
/// The upgrade repair of undeclared access values (LOCUSKIT_SPEC
/// § FACT_SOURCE_REGRADE, Upgrade).
pub mod access_field_repair;
/// The upgrade pass that rewrites every stale drawer fingerprint once (LOCUSKIT_SPEC
/// § FACT_SOURCE_REGRADE, Upgrade).
pub mod drawer_fingerprint_refresh;

#[cfg(test)]
mod ladder_end_tests;

#[cfg(test)]
mod cascade_rollback_tests;
#[cfg(test)]
mod fold_in_parity_tests;
#[cfg(test)]
mod estate_identity_tests;
