extension HNSWIndex {
    /// True when the graph holds a live node for `itemID` whose stored float32
    /// vector equals `vector` bit for bit.
    ///
    /// Compares bit patterns, not values, so 0.0 and -0.0 differ and a NaN
    /// equals itself. False for an absent or tombstoned item, for a vector of
    /// another length, and for a node with no usable vector
    /// (`hnswNoVectorNorm`), whose stored floats are placeholder zeros.
    func holdsLiveVector(itemID: String, vector: [Float]) -> Bool {
        // nodeIndex keeps pointing at a node after its tombstone, so the
        // tombstone flag is checked as well.
        guard let nodeID = nodeIndex[itemID] else { return false }
        let idx = Int(nodeID)
        guard !nodes[idx].tombstoned, norms[idx] != hnswNoVectorNorm, vector.count == dim else {
            return false
        }
        return vectors[(idx * dim)..<((idx + 1) * dim)]
            .elementsEqual(vector) { $0.bitPattern == $1.bitPattern }
    }
}
