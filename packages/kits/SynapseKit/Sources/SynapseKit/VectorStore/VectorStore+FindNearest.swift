// VectorStore+FindNearest.swift
// Binary nearest-neighbour search.

import EngramLib
import Foundation
import IntellectusLib

extension VectorStore {

    // MARK: - Search

    /// k-nearest-neighbours by Hamming distance, using the resident
    /// packed array — no per-query SQLite fetch.
    ///
    /// Dispatches through the DenseIndex seam. Below `mihThreshold` live
    /// binary vectors the active index is BruteForceIndex (O(N)
    /// kernel scan). At/above the threshold the active
    /// index is MIHIndex (sub-linear EXACT). Both indexes return
    /// IDENTICAL results — the MIHIndex conformance gate proves this.
    ///
    /// On the first call, _ensureIndexBuilt() populates the resident array
    /// from the .vec sidecar (one mmap load) or from a single full-table
    /// read (amortised: paid once per process lifetime). Subsequent calls
    /// scan the in-memory packed array — O(N × stride) bytes walked for
    /// brute-force, or sub-linear for MIH, not O(N) SQLite row fetches.
    ///
    /// All Hamming arithmetic routes through the active DenseIndex →
    /// EngramLib → SubstrateKernel (I-7 absolute).
    ///
    /// Returns up to `limit` matches sorted by (distance ASC, vecHash ASC,
    /// key ASC), where the key is the full `VectorRecordKey` (itemID first) —
    /// the universal tie-break rule (SPEC B-6; vecHash is the FNV-1a content
    /// hash, stable across estate provisionings).
    ///
    /// Telemetry: emits `synapsekit.search.latency_ms` and
    /// `synapsekit.search.result_count` when monitoring is enabled.
    public func findNearest(
        probe: Engram,
        modelID: String,
        limit: Int,
        metric: DenseMetric = .binary(.hamming)
    ) async throws -> [VectorMatch] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let startTime = Date().timeIntervalSince1970

        // Populate the resident index on first call (amortised, not per-query).
        try await _ensureIndexBuilt()

        guard limit > 0 else { return [] }

        // Convert probe Engram to the typed payload the binary engine expects.
        let probePayload = VectorPayload(engram: probe)

        // Restrict the scan to this model's slots via MetadataFilter.
        // BruteForceIndex resolves this to the model's runs in the resident
        // array's run table (SPEC B-6a) and walks only those slots — not the
        // full array.
        // MIHIndex applies the same filter per-candidate during band probing.
        let filter = MetadataFilter(modelID: modelID)

        // Delegate all Hamming arithmetic to the active DenseIndex (I-7).
        // hotIndex is either bruteForceIndex or mihIndex — both implement the
        // DenseIndex seam and produce identical results (conformance gate).
        // Jaccard always routes to the brute-force engine: MIH's
        // band structure is Hamming-specific and cannot serve Jaccard order.
        // Hamming keeps the hot index (brute force or MIH, conformance-gated).
        let servingIndex: any DenseIndex
        if case .binary(.jaccard) = metric {
            servingIndex = bruteForceIndex
        } else {
            servingIndex = hotIndex
        }
        let stamp = binaryPairGenerations
        let hits = try await servingIndex.search(
            probe: probePayload,
            metric: metric,
            k: limit,
            filter: filter
        )

        // Both indexes apply the (distance ASC, vecHash ASC, key ASC)
        // sort per the oracle contract (SPEC B-6).
        // Map DenseHit → VectorMatch without re-sorting.
        // Bind tags to the pair that answered, even if a flip or another pair
        // install moved the registry while search awaited. The model filter
        // makes one lookup sufficient for both Hamming and Jaccard hits.
        let servingGen = stamp[modelID] ?? 0
        let result: [VectorMatch] = hits.map { hit in
            // Jaccard: rawDistance holds the Float distance in
            // order-preserving form, decoded by jaccardDistance.
            // VectorMatch.distance must stay a MONOTONE ordering key — map
            // the [0,1] jaccard distance onto the 0…256 integer scale
            // (matching Hamming's range so shared consumers keep working)
            // and carry the exact similarity in `score`.
            if let jd = hit.jaccardDistance {
                return VectorMatch(
                    itemID: hit.key.itemID,
                    distance: Int((jd * 256.0).rounded()),
                    modelID: hit.key.modelID,
                    generation: servingGen,
                    score: 1.0 - jd
                )
            }
            // Hamming: rawDistance is the popcount itself (0…256); this
            // binary search serves no float metric, so nothing to decode.
            return VectorMatch(
                itemID: hit.key.itemID,
                distance: Int(hit.rawDistance),
                modelID: hit.key.modelID,
                generation: servingGen
            )
        }

        let endTime = Date().timeIntervalSince1970
        let resultCount = result.count
        Intellectus.report(.metric(
            name: "synapsekit.search.latency_ms",
            value: (endTime - startTime) * 1000.0,
            tags: ["kit": "SynapseKit", "model_id": modelID],
            ts: endTime
        ))
        Intellectus.report(.metric(
            name: "synapsekit.search.result_count",
            value: Double(resultCount),
            tags: ["kit": "SynapseKit", "model_id": modelID],
            ts: endTime
        ))

        return result
    }
}
