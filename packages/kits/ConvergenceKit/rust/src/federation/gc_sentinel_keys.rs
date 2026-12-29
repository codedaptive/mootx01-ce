/// Sentinel `table_name` value in `_fed_sync_meta` for the GC state row.
///
/// The leading underscore marks it as an internal sentinel key, set apart from
/// the bare identifiers callers choose for application tables.
pub(super) const GC_SENTINEL_TABLE_NAME: &str = "_gc_state";

/// Sentinel `primary_key` value in `_fed_sync_meta` for the GC state row.
///
/// Together with `GC_SENTINEL_TABLE_NAME`, this uniquely identifies the GC
/// sentinel row. Its `sync_hlc_wire` column holds the last-GC wall-clock ms as
/// the physical time of a synthetic HLC (node_id 0), not a sync event
/// timestamp; see `read_gc_sentinel_ms`.
pub(super) const GC_SENTINEL_PRIMARY_KEY: &str = "_tombstone_sweep";
