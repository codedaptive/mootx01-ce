/// Outcome counts from a completed vault import.
/// Field names are the `moot_vault_job` wire names.
/// The skip-count fields are surfaced in `moot_vault_job` results so an
/// idempotent re-import is observable.
#[derive(Debug, Clone)]
pub struct ImportJobResult {
    pub drawers_written: i64,
    pub drawers_updated: i64,
    pub items_skipped: i64,
    pub tunnels_created: i64,
    pub fdc_classified: i64,
    pub fdc_unclassified: i64,
    /// Drawers whose content was byte-identical and were skipped (idempotent re-import).
    pub drawers_skipped_unchanged: i64,
    /// Drawers whose lineage was tombstoned and were therefore skipped.
    pub drawers_skipped_tombstoned: i64,
}
