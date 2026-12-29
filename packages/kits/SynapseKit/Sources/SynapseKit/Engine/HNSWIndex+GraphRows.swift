import Foundation

extension HNSWIndex {
    // MARK: - Persistence API

    /// True when the graph contains at least one node (entry point is set).
    ///
    /// Used by VectorStore to decide whether `hnsw_graph` rows should be written
    /// or loaded. An empty graph has no rows to persist.
    public var hasGraph: Bool { entryPoint != nil }

    /// Serialise the current graph to rows for the `hnsw_graph` table.
    ///
    /// Returns one `GraphRow` per (node, layer) combination for every
    /// non-tombstoned node in the graph. Tombstoned nodes are excluded so
    /// the persisted graph contains only live topology; the next BETA
    /// compaction rebuilds a clean graph without tombstones.
    ///
    /// Neighbours are packed as little-endian Int32 BLOBs matching the
    /// `hnsw_graph.neighbours` column format. Call after `insert`, `compact`,
    /// or `rebuildHNSWIndex` to persist the current graph state. VectorStore
    /// owns the SQLite write; this method only produces the row payloads.
    public func graphRows() -> [GraphRow] {
        var rows: [GraphRow] = []
        for (nodeIdx, node) in nodes.enumerated() {
            // Skip tombstoned nodes — they are invisible to search and
            // should not appear in the persisted graph. The next BETA
            // compaction rebuilds a clean graph without tombstones.
            guard !node.tombstoned else { continue }
            for (layer, neighbours) in node.neighbours.enumerated() {
                var blob = Data(capacity: neighbours.count * 4)
                for n in neighbours {
                    // Pack as 4 LE bytes (little-endian Int32).
                    blob.append(UInt8( n        & 0xFF))
                    blob.append(UInt8((n >>  8) & 0xFF))
                    blob.append(UInt8((n >> 16) & 0xFF))
                    blob.append(UInt8((n >> 24) & 0xFF))
                }
                rows.append(GraphRow(
                    nodeIdx:        Int32(nodeIdx),
                    nodeID:         node.itemID,
                    layer:          layer,
                    neighboursBlob: blob,
                    generation:     _generation
                ))
            }
        }
        return rows
    }
}
