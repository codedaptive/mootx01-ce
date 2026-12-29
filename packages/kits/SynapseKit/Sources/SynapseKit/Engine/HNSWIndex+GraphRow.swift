import Foundation

extension HNSWIndex {
    /// One serialisable row for the `hnsw_graph` SQLite table.
    ///
    /// One `GraphRow` per (node, layer) combination. `nodeIdx` is the dense
    /// array index; `nodeID` is the item_id. `neighboursBlob` is a packed
    /// little-endian Int32 array of neighbour node_idx values — matching the
    /// column definition in VectorStore.schemaDeclaration. `generation`
    /// ties each row to a specific shadow-swap generation so VectorStore can
    /// filter to the serving generation on load and reclaim retired rows.
    public struct GraphRow: Sendable {
        public let nodeIdx:        Int32
        public let nodeID:         String
        public let layer:          Int
        public let neighboursBlob: Data   // packed LE Int32 array
        /// Shadow-swap generation tag for this row. Matches the generation
        /// of the HNSWIndex instance that produced it.
        public let generation:     Int64

        /// Decode `neighboursBlob` back to an [Int32] array.
        ///
        /// The BLOB is UNTRUSTED persisted input: the
        /// decoded count is capped at `hnswM0` — the maximum fan-out any
        /// layer can legitimately persist — so a crafted oversized BLOB
        /// cannot drive the allocation size. The BLOB must be a whole number
        /// of Int32s; trailing bytes beyond the last whole 4-byte word are
        /// ignored (guarded by the `/4` integer division).
        public func decodeNeighbours() -> [Int32] {
            guard !neighboursBlob.isEmpty else { return [] }
            return neighboursBlob.withUnsafeBytes { ptr in
                let count = min(ptr.count / 4, hnswM0)
                var result = [Int32](repeating: 0, count: count)
                for i in 0..<count {
                    var v: Int32 = 0
                    withUnsafeMutableBytes(of: &v) { dst in
                        dst.copyMemory(from:
                            UnsafeRawBufferPointer(rebasing: ptr[(i*4)..<(i*4+4)]))
                    }
                    result[i] = v
                }
                return result
            }
        }
    }
}
