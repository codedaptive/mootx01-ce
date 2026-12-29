import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - nodes

    /// Container nodes for the estate's containment tree: estate (depth 0), wing
    /// (depth 1), room (depth 2), chest (depth 3, `NodeStore.chestDepth`). Drawers
    /// reference their parent container via `parent_node_id` on the drawers table:
    /// a room, or a chest under a room. The `merkle_root` column stores a 32-byte
    /// BLOB populated by the Merkle rollup (Estate+MerkleRollup.swift); capture paths defer the rollup rather than
    /// computing it inline on every write.
    ///
    /// HLC columns (`created_hlc`, `tombstoned_hlc`) are tagged with
    /// ColumnRole so PersistenceKit's as-of filter operates over nodes
    /// identically to drawers.
    static let nodesTable = TableDeclaration(
        name: "nodes",
        columns: [
            .text("id"),
            .text("parent_id", nullable: true),
            .text("display_name"),
            .text("lookup_name"),
            .int("depth"),
            .int("lifecycle"),
            .createdHlc("created_hlc"),
            .tombstonedHlc("tombstoned_hlc"),
            .timestamp("tombstoned_at", nullable: true),
            .blob("merkle_root", nullable: true),
            .timestamp("created_at"),
            .timestamp("updated_at"),
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"]
    )
}
