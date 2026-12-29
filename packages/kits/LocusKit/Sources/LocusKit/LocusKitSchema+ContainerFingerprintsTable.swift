import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - container fingerprints (recall-pruning OR-reductions)

    /// Per-container bitmap aggregates used by two independent pruning
    /// mechanisms (spec § 11.5).
    ///
    /// **OR columns** (`adjectiveOR`, `operationalOR`, `provenanceOR`)
    /// hold the bitwise OR of every active drawer's bitmaps in that
    /// container. The OR is an over-approximation (a sound upper bound):
    /// a capture ORs the new row's bits in incrementally; bit-clearing
    /// mutations leave the row a harmless over-approximation until the next rebuild,
    /// which runs at estate open, tightens it. Recall filter ordering (§ 7.9.4 step 1)
    /// uses these to prune containers that cannot hold a match.
    ///
    /// **AND column** (`operationalAND`) holds the bitwise AND of every
    /// active drawer's `operationalBitmap`. The AND is an
    /// under-approximation (a sound lower bound): a false-absent bit
    /// merely prevents a prune (safe); a false-present bit would
    /// incorrectly skip a container with eligible work (UNSAFE). The
    /// default is -1 (AND-identity, all bits set) so an empty container
    /// does not falsely satisfy an AND-check. The distillation sweep
    /// uses `(operationalAND & (1<<19)) != 0` to skip rooms whose every
    /// drawer carries bit 19 (`hasCurrentRepresentation`). `rebuildAll`
    /// at estate open recomputes the AND from scratch to raise any stale
    /// under-approximation. Not append-only.
    static let containerFingerprintsTable = TableDeclaration(
        name: "container_fingerprints",
        columns: [
            .text("wing"),
            .text("room"),            // "" for the wing-level roll-up
            .bitmap("adjectiveOR"),
            .bitmap("operationalOR"),
            .bitmap("provenanceOR"),
            .timestamp("updatedAt"),
            // AND-aggregate: under-approximation (lower bound). Default
            // -1 = AND-identity (all bits set) so fresh/empty rows do
            // not falsely suppress skipping. See the v11 comment in LocusKitSchema+schema.swift.
            // Column order is kept identical to the Rust port's schema.rs, since the
            // layout signature depends on it.
            .bitmap("operationalAND", default: Int64(-1))
        ],
        primaryKey: ["wing", "room"]
    )
}
