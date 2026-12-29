// reindex_marker_job.rs: the reindex marker job's priority and payload.

/// Priority for the reindex marker job. Outranks routine encode work (50)
/// so recall quality is restored promptly after a migration, without
/// starving active ingest.
///
/// Per REINDEX_REQUIRED_MIGRATION_DESIGN §3.3, recall is degraded until the rebuild completes,
/// so the marker outranks routine encode work (50) without starving ingest of memories the
/// user is writing. Reindex is set at 80.
pub(super) const REINDEX_JOB_PRIORITY: i64 = 80;

/// JSON payload for the reindex marker job. Opaque to QueueKit; the drain side interprets it.
/// A full reindex across all providers is requested. Per-slot scope (REINDEX_REQUIRED_MIGRATION_DESIGN
/// §5.2) is not part of this payload.
pub(super) fn reindex_job_payload() -> Vec<u8> {
    br#"{"kind":"full_reindex"}"#.to_vec()
}
