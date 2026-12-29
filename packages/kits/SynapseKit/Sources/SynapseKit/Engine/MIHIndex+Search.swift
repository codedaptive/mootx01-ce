import Foundation
import EngramLib

extension MIHIndex {
    // MARK: - DenseIndex — search

    /// k-nearest binary vectors by Hamming distance (exact, sub-linear).
    ///
    /// Returns up to k DenseHit values sorted `(rawDistance ASC,
    /// vecHash ASC, key ASC)`, key being the full VectorRecordKey. Result is
    /// EXACT — identical to BruteForceIndex.
    ///
    /// - Parameters:
    ///   - probe: must be `.binary` kind, exactly 32 bytes.
    ///   - metric: must be `.binary(.hamming)`.
    ///   - k: maximum result count.
    ///   - filter: optional modelID/modelVersion pre-filter.
    ///
    /// - Throws: `SynapseKitError.invalidPayload` for invalid inputs.
    public func search(
        probe:  VectorPayload,
        metric: DenseMetric,
        k:      Int,
        filter: MetadataFilter?
    ) async throws -> [DenseHit] {
        guard probe.kind == .binary else {
            throw SynapseKitError.invalidPayload(
                "MIHIndex.search: probe.kind must be .binary, got \(probe.kind)")
        }
        guard probe.bytes.count == 32 else {
            throw SynapseKitError.invalidPayload(
                "MIHIndex.search: binary probe must be exactly 32 bytes, got \(probe.bytes.count)")
        }
        guard case .binary(.hamming) = metric else {
            throw SynapseKitError.invalidPayload(
                "MIHIndex.search: only .binary(.hamming) is supported; got \(metric)")
        }
        guard k > 0 else { return [] }
        guard liveCount > 0 else { return [] }

        let probeEngram: Engram
        do {
            probeEngram = try probe.asEngram()
        } catch {
            throw SynapseKitError.invalidPayload(
                "MIHIndex.search: could not decode probe as Engram — \(error)")
        }

        return knn(probe: probeEngram, k: k, filter: filter)
    }

    // MARK: - Brute-scan fallback (O(n) over live slots)

    /// Full O(n) scan over the live slots.
    ///
    /// Called when the enumeration-budget guard fires. Iterates every
    /// stored code, applies the optional filter, distances via EngramLib
    /// (I-7), offers to the same BoundedMaxHeap. Output is provably
    /// identical to BruteForceIndex.search because it uses the same
    /// codes, the same distances, and the same heap.
    func bruteScan(
        probe:  Engram,
        k:      Int,
        filter: MetadataFilter?
    ) -> [DenseHit] {
        var heap = BoundedMaxHeap(capacity: k, population: liveCount)
        for (recordKey, slot) in slotOf {
            if let f = filter, !f.accepts(recordKey) { continue }
            let dist = EngramLib.distance(probe, slotCodes[Int(slot)])
            heap.offer(dist: dist, vecHash: slotHashes[Int(slot)], key: recordKey)
        }
        // Sort ascending (dist ASC, vecHash ASC, key ASC) — oracle order
        // (SPEC B-6, full VectorRecordKey for same-itemID disambiguation).
        return heap.sortedAscending().map { (dist, _, key) in
            DenseHit(key: key, hammingDistance: dist)
        }
    }
}
