import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - node bundles (bundle-algebra count-vector aggregates)

    /// Per-node count-vector bundles for the bundle algebra and erasure. The node is the
    /// wing/room grouping: a room-level row (room non-empty) bundles
    /// the drawers in that room, and a wing-level row (room == "") is
    /// the merge of its rooms. `bundleKind` is "A" for the active
    /// centroid and "B" for the departed accumulator. `counts` holds
    /// the 256 per-bit counts as little-endian UInt32 (1024 bytes) and
    /// `n` the member count. Not append-only: Bundle A rows are
    /// rewritten on each recompute and Bundle B rows on each departure.
    static let nodeBundlesTable = TableDeclaration(
        name: "node_bundles",
        columns: [
            .text("wing"),
            .text("room"),         // "" for the wing-level roll-up
            .text("bundleKind"),   // "A" active centroid, "B" departed accumulator
            .int("n"),
            .blob("counts"),       // 256 UInt32 little-endian = 1024 bytes
            .timestamp("updatedAt")
        ],
        primaryKey: ["wing", "room", "bundleKind"]
    )
}
