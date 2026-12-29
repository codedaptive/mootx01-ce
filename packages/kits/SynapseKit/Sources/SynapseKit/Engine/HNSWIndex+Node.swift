import Foundation

extension HNSWIndex {
    // MARK: - Node storage

    /// One node in the HNSW graph.
    ///
    /// The node's float vector and norm live in the index's flat `vectors` /
    /// `norms` arrays at the node's index, not on the node, so distance calls
    /// read one contiguous buffer. `neighbours[l]` = list of node indices at
    /// layer l.
    struct Node: Sendable {
        /// item_id from the originating VectorRecordKey.
        let itemID: String
        /// model_id from the originating VectorRecordKey.
        let modelID: String
        /// FNV-1a 64 over the vector's IEEE-754 LE float32 bytes (the
        /// VectorPayload.bytes format) — the content-derived tie key shared
        /// with every k-NN engine (SPEC B-13b). Computed once at node
        /// construction; used by the neighbour-truncation cuts in `insert`
        /// and by the content-stable bulk rebuild order in `compact`.
        /// Placeholder tombstones (empty bytes) carry the hash of the empty
        /// sequence — never compared, because tombstones are skipped.
        let vecHash: UInt64
        /// `neighbours[l]` = array of node indices (Int32) at layer l.
        /// Layer 0 (the densest) has up to M0 connections; layers ≥1 have up to M.
        var neighbours: [[Int32]]
        /// True once tombstoned. Excluded from search; compacted out on next compact().
        var tombstoned: Bool = false
    }
}
