//! registry_order: the snapshot registry's one total order.
//!
//! The packed `hlc` column is not HLC order: `HLC::packed` keeps only the
//! low 40 bits of physical time (present-day milliseconds overflow it) and
//! puts the node byte on top, so comparing packed values can rank a later
//! stamp first. The registry therefore orders on the full-precision
//! `physical_time`, `logical_count` and `node_id` columns. The Swift port
//! (`SnapshotRegistryOps+RegistryOrder.swift`) uses the same order.

use super::SNAPSHOT_REGISTRY_TABLE;
use crate::predicate::OrderClause;
use crate::types::Column;

/// The registry's one total order: full HLC ascending (physical, logical,
/// node), then `snapshot_id` to break HLC ties.
pub(crate) fn registry_order() -> Vec<OrderClause> {
    ["physical_time", "logical_count", "node_id", "snapshot_id"]
        .into_iter()
        .map(|name| OrderClause::ascending(Column::new(SNAPSHOT_REGISTRY_TABLE, name)))
        .collect()
}
