import Foundation

extension FloatBruteForceIndex {
    // MARK: - Scan + rank (shared by nearest and farthest)

    /// Linear scan: compute the float distance for every live, filter-passing
    /// slot. Shared verbatim by `search` (nearest) and `searchFarthest` so the
    /// distance arithmetic for the requested metric is identical for both
    /// directions; only the subsequent ordering differs.
    ///
    /// `vecHash` is an FNV-1a hash of the raw float vector bytes. Same content
    /// → same embedding → same bytes → same hash, making it a content-derived
    /// tiebreak that is stable across estate imports (UUIDs are not).
    func scan(
        probe: VectorPayload,
        metric: FloatMetric,
        arr: ResidentVectorArray,
        filter: MetadataFilter?
    ) throws -> [(distance: Float, key: VectorRecordKey, vecHash: UInt64)] {
        let probeFloats = try probe.asFloats()
        let dim = Int(probe.dim)

        // Collect scored candidates into one pre-sized array. Each row's
        // bytes are decoded into a fresh [Float] by floatSlice, so the hot
        // loop allocates once per row.
        var scored: [(distance: Float, key: VectorRecordKey, vecHash: UInt64)] = []
        scored.reserveCapacity(Int(arr.count))

        // Bounds the whole scan ONCE, so the hot loop below can use the
        // unchecked slot accessor without walking off the end of `storage`.
        //
        // Why this is here and not per row: `vector_bytesUnchecked` has no
        // bounds check, and the loop's own guards cover tombstones and the
        // KEYS array — not the storage buffer. When an array's header
        // (`count`, `stride`) claims more bytes than `storage` holds, every
        // slot past the real end slices out of range and Swift traps.
        //
        // One comparison per scan instead of one per row: the fast path stays
        // fast, and the safety is structural rather than a rule the next
        // caller has to remember.
        let requiredBytes = Int(arr.count) * Int(arr.stride)
        guard requiredBytes <= arr.storage.count else {
            throw SynapseKitError.invalidPayload(
                "resident float array header claims \(arr.count) slots x "
                + "\(arr.stride) bytes = \(requiredBytes), but storage holds "
                + "\(arr.storage.count) bytes — refusing to scan out of range")
        }

        for i in 0..<Int(arr.count) {
            guard !arr.isTombstoned(i) else { continue }
            guard let key = arr.keys.indices.contains(i) ? Optional(arr.keys[i]) : nil else { continue }
            if let f = filter, !f.accepts(key) { continue }

            let slotBytes = arr.vector_bytesUnchecked(at: i, stride: Int(arr.stride))
            let slotFloats = floatSlice(from: slotBytes, count: dim)

            let dist = floatDistance(probe: probeFloats, candidate: slotFloats, metric: metric)
            // FNV-1a over the raw float bytes: content-derived, stable across imports.
            let hash = fnv1a64(slotBytes)
            scored.append((distance: dist, key: key, vecHash: hash))
        }
        return scored
    }

    /// Order the scored candidates and take the top `k`.
    ///
    /// `.nearest`  — distance ASCENDING (smallest distance first).
    /// `.farthest` — distance DESCENDING (largest distance first).
    ///
    /// Tie-break (equal distance, both directions): vecHash ascending (FNV-1a
    /// of the raw vector bytes — content-derived and stable across estate imports),
    /// then the full key ascending as a final determinism backstop.
    func rank(
        _ scored: [(distance: Float, key: VectorRecordKey, vecHash: UInt64)],
        k: Int,
        metric: DenseMetric,
        direction: SearchDirection
    ) -> [DenseHit] {
        var ordered = scored
        ordered.sort { lhs, rhs in
            if lhs.distance != rhs.distance {
                switch direction {
                case .nearest:  return lhs.distance < rhs.distance
                case .farthest: return lhs.distance > rhs.distance
                }
            }
            // Content-derived tiebreak: vecHash first. Equal hashes (identical
            // bytes, or a 64-bit collision) fall back to the full key ascending.
            if lhs.vecHash != rhs.vecHash { return lhs.vecHash < rhs.vecHash }
            return lhs.key < rhs.key
        }

        // Take top k and convert to DenseHit. The float initialiser stores
        // the distance losslessly in order-preserving form, so rawDistance
        // keeps negative and near-tied distances in the order sorted above;
        // DenseHit.floatDistance decodes it.
        let topK = ordered.prefix(max(0, k))
        return topK.map { entry in
            DenseHit(key: entry.key, floatDistance: entry.distance, metric: metric)
        }
    }
}

/// Decode a byte slice into a [Float] array, interpreting each 4-byte
/// group as an IEEE-754 little-endian float32.
///
/// The byte layout is the one `VectorPayload(floats:)` writes.
/// No copy beyond the allocation of the Float array.
private func floatSlice(from bytes: Data, count: Int) -> [Float] {
    var result = [Float]()
    result.reserveCapacity(count)
    var idx = bytes.startIndex
    for _ in 0..<count {
        let b0 = bytes[idx]; idx = bytes.index(after: idx)
        let b1 = bytes[idx]; idx = bytes.index(after: idx)
        let b2 = bytes[idx]; idx = bytes.index(after: idx)
        let b3 = bytes[idx]; idx = bytes.index(after: idx)
        let bits = UInt32(b0) | (UInt32(b1) << 8) | (UInt32(b2) << 16) | (UInt32(b3) << 24)
        result.append(Float(bitPattern: bits))
    }
    return result
}
