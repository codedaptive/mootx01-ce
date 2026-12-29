// SnapshotRegistryOps+RegistryOrder.swift
//
// The snapshot registry's one total order.
//
// The packed `hlc` column is not HLC order: `HLC.packed` keeps only the
// low 40 bits of physical time (present-day milliseconds overflow it) and
// puts the node byte on top, so comparing packed values can rank a later
// stamp first. The registry therefore orders on the full-precision
// `physical_time`, `logical_count` and `node_id` columns. The Rust port
// (`registry_order.rs`) uses the same order.

import Foundation
import SubstrateTypes

extension SnapshotRegistryOps {

    /// The registry's one total order: full HLC ascending (physical,
    /// logical, node), then `snapshot_id` to break HLC ties.
    static let registryOrder: [OrderClause] = [
        "physical_time", "logical_count", "node_id", "snapshot_id",
    ].map {
        OrderClause(column: Column(table: SnapshotTables.registry, name: $0), direction: .ascending)
    }
}
