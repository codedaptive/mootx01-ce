//! GLK estate-format 1.6 → 1.7 migration capsule.
//!
//! The whole-record dense float lane is not in the default build
//! (GENIUSLOCUSKIT_SPEC 3.6.0). A populated estate may still carry the rows
//! that lane read: one `vectors` row of kind 1 (a float32 payload at
//! vector_index 1) per indexed unit and model, and the `hnsw_graph` rows of
//! the float lane's approximate index. The default product reads neither, and
//! the corpus-kit claim on vector_index 1 would keep the rows alive through
//! `reconcile_configured_providers`. The capsule vacuums them rather than
//! leaving them for a later reclaim.
//!
//! What the capsule does (SYNAPSEKIT_SPEC `reclaim_whole_record_float_rows`;
//! GENIUSLOCUSKIT_SPEC I-26):
//!   1. Delete every `vectors` row of kind 1 and every `hnsw_graph` row, then
//!      rebuild the resident binary index and the `.vec` sidecar from the
//!      surviving rows so the sidecar's live count and generation match the
//!      serving table. Kind 0 (binary fingerprints) and kind 2 (Arctic spans)
//!      are never touched.
//!   2. Release the corpus-kit consumer's representation claims on
//!      vector_index 1 so the engine's reconcile, whose default-build lane
//!      list is `[0]`, finds its claims equal to its desires and re-creates
//!      nothing.
//!   3. Stamp the estate format V1_7.
//!
//! The audition check runs in every build. An
//! audition estate whose manifest names a whole-record provider (an
//! `embedding_provider` value that is present, non-empty and not the span
//! encoder) keeps its rows: the capsule stamps V1_7 without deleting
//! anything, so the format still records that the vacuum decision was taken
//! once. Every other estate is vacuumed under either build.
//!
//! Placement in the chain: LAST. The 1.5 → 1.6 capsule stamps V1_6 before
//! this one runs, so a crash mid-chain never leaves an estate stamped V1_7
//! with an older capsule's work undone. `run_migration_chain` calls
//! `run_whole_record_float_vacuum_migration` after the 1.5 → 1.6 stamp and
//! before `wire_substores`, which is where the engine would otherwise
//! reconcile its claims over the rows.
//!
//! Idempotent: a vacuumed estate deletes nothing, releases nothing and
//! rewrites an identical sidecar; the stamp is a no-op at V1_7. A new
//! estate is stamped current by provision or `create_current_layout` without
//! running the capsule, and is born without the rows.
mod whole_record_float_vacuum_migration_error;
mod whole_record_float_vacuum_migration_ext;
mod whole_record_float_vacuum_migration_report;

pub use whole_record_float_vacuum_migration_error::WholeRecordFloatVacuumMigrationError;
pub use whole_record_float_vacuum_migration_ext::WholeRecordFloatVacuumMigrationExt;
pub use whole_record_float_vacuum_migration_report::WholeRecordFloatVacuumMigrationReport;
