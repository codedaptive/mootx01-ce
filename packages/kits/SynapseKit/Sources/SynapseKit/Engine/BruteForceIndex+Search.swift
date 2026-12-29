// Over 150 lines: one function body (search, 140 lines); splitting it would change
// logic.

import Foundation
import MootProductIdentity
import EngramLib
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "SynapseKit")

extension BruteForceIndex {
    // MARK: - DenseIndex — search

    /// k-nearest binary vectors by Hamming distance (exact linear scan).
    ///
    /// Returns up to k DenseHit values sorted by `(rawDistance ASC, vecHash ASC, key ASC)`.
    /// The first tie-break is vecHash — the FNV-1a content hash of the
    /// payload bytes (SPEC B-6) — so tied candidates order the same
    /// way across estate provisionings. The final backstop is the full
    /// VectorRecordKey order (itemID, vectorIndex, modelID, modelVersion),
    /// a strict total order that also keeps two records sharing an itemID
    /// but differing in vectorIndex or modelID in deterministic order.
    ///
    /// - Parameters:
    ///   - probe: must be `.binary` kind with exactly 32 bytes.
    ///   - metric: must be `.binary(.hamming)`.
    ///   - k: maximum results; may return fewer if fewer live records
    ///     survive the filter.
    ///   - filter: optional model-partition pre-filter. A modelID
    ///     constraint uses the run table to restrict the scan to that
    ///     model's slots.
    ///
    /// - Throws: `SynapseKitError.invalidPayload` for incompatible probe
    ///   or metric.
    public func search(
        probe: VectorPayload,
        metric: DenseMetric,
        k: Int,
        filter: MetadataFilter?
    ) async throws -> [DenseHit] {
        // --- Input validation ---
        guard probe.kind == .binary else {
            throw SynapseKitError.invalidPayload(
                "BruteForceIndex.search: probe.kind must be .binary, got \(probe.kind)")
        }
        guard probe.bytes.count == 32 else {
            throw SynapseKitError.invalidPayload(
                "BruteForceIndex.search: binary probe must be exactly 32 bytes, got \(probe.bytes.count)")
        }
        guard case .binary = metric else {
            throw SynapseKitError.invalidPayload(
                "BruteForceIndex.search: only binary metrics are supported in Lane A; got \(metric)")
        }
        guard k > 0 else { return [] }

        // --- Convert probe bytes to Engram ---
        // VectorPayload.asEngram() reconstructs the Engram from the
        // canonical 4×UInt64 LE wire form. No Hamming math here.
        let probeEngram: Engram
        do {
            probeEngram = try probe.asEngram()
        } catch {
            throw SynapseKitError.invalidPayload(
                "BruteForceIndex.search: could not decode probe as Engram — \(error)")
        }

        // --- Determine scan ranges (the model's runs, or the whole array) ---
        // The run table lets us skip models we don't need. When a modelID
        // filter is present but the model is absent, return empty
        // immediately.
        // One value copy of the array serves the whole search, so an append
        // that lands mid-scan cannot change what this scan reads. It shadows
        // the stored `array` on purpose: the stored one is empty while the
        // index follows a store.
        let array = currentArray()
        let scanRanges = Self.scanRanges(in: array, for: filter)
        let scanSlots = scanRanges.reduce(0) { $0 + $1.count }
        guard scanSlots > 0 else { return [] }

        // --- Collect live Engrams and their keys from the scan range ---
        // `engrams` and `slotIndices` are parallel arrays: engrams[i] is
        // the Engram for slot slotIndices[i]. We pass engrams to EngramLib
        // and use slotIndices to map results back to VectorRecordKeys.
        var engrams: [Engram] = []
        var slotIndices: [Int] = []
        var slotHashes: [UInt64] = []
        engrams.reserveCapacity(scanSlots)
        slotIndices.reserveCapacity(scanSlots)

        for slotIdx in scanRanges.joined() {
            // Skip tombstoned slots.
            guard !array.isTombstoned(slotIdx) else { continue }
            // Apply per-slot metadata filter (modelVersion etc.)
            let key = array.keys[slotIdx]
            if let f = filter, !f.accepts(key) { continue }
            // Reconstruct Engram from packed slot bytes. Corrupted slots
            // are skipped with a diagnostic log — the scan must not abort
            // on a single bad row.
            guard let bytes = array.vectorBytes(at: slotIdx) else { continue }
            do {
                let slot = VectorPayload(kind: .binary, dim: 256, bytes: bytes)
                engrams.append(try slot.asEngram())
                slotIndices.append(slotIdx)
                // vecHash tie key (SPEC B-6): FNV-1a over the stored
                // payload bytes, computed once per accepted slot.
                slotHashes.append(fnv1a64(bytes))
            } catch {
                log.error("BruteForceIndex: skipping corrupted slot \(slotIdx): \(error)")
            }
        }

        guard !engrams.isEmpty else { return [] }

        // --- Delegate ALL Hamming computation to EngramLib (I-7) ---
        // EngramLib.distances routes to SubstrateKernel.hammingDistanceBatch,
        // which is four-way conformance-gated. We use the batch-distance
        // API (not findNearest) so we get ALL distances and can apply the
        // correct total order ourselves.
        //
        // We do NOT use EngramLib.findNearest here because it applies an
        // insertion-order tie-break (by array index), while the oracle
        // contract requires the (vecHash ASC, then key ASC) total order. Using only the
        // distances — the actual Hamming math — and sorting ourselves
        // is the correct division of labour: EngramLib provides the
        // kernel-gated distances, we provide the total order.
        // Metric dispatch: Hamming stays on the kernel-gated
        // batch-distance path; Jaccard composes the same conformance-gated
        // primitives via EngramLib.jaccardSimilarities. Both produce hits
        // in the metric's natural unit; the total order below is shared.
        var allHits: [(hit: DenseHit, vecHash: UInt64)]
        if case .binary(.jaccard) = metric {
            let sims = EngramLib.jaccardSimilarities(probe: probeEngram, candidates: engrams)
            allHits = (0..<engrams.count).map { i in
                (DenseHit(key: array.keys[slotIndices[i]], jaccardDistance: 1.0 - sims[i]),
                 slotHashes[i])
            }
        } else {
            let distances = EngramLib.distances(probe: probeEngram, candidates: engrams)
            allHits = (0..<engrams.count).map { i in
                (DenseHit(key: array.keys[slotIndices[i]], hammingDistance: distances[i]),
                 slotHashes[i])
            }
        }

        // --- Sort to enforce total order: (distance ASC, vecHash ASC, key ASC) ---
        // The primary order is distance ASC (SPEC B-6). The FIRST
        // tie-break is vecHash — the FNV-1a content hash of the payload
        // bytes — so tied candidates order the same way across independent
        // provisionings of the same content (item UUIDs differ per estate
        // build; content does not). The FINAL backstop is the full
        // VectorRecordKey comparison — (itemID, vectorIndex, modelID,
        // modelVersion) — a strict total order that also disambiguates two
        // records sharing an itemID but differing in vectorIndex or modelID
        // (the VectorStore UNIQUE constraint is (item_id, vector_index,
        // model_id, generation), so both records are valid and must each be
        // returned).
        // Sorting first guarantees that among candidates tied at the k-th
        // boundary distance, the ones with smaller (vecHash, key) are kept —
        // not the ones that happen to be first in the array.
        // Metric-safety note: this Int32 comparison is ALSO
        // correct for the Jaccard path, where rawDistance holds the Float
        // distance through DenseHit.encodeFloatDistance, whose integer
        // order is the float order for every sign.
        allHits.sort { lhs, rhs in
            if lhs.hit.rawDistance != rhs.hit.rawDistance {
                return lhs.hit.rawDistance < rhs.hit.rawDistance
            }
            if lhs.vecHash != rhs.vecHash { return lhs.vecHash < rhs.vecHash }
            return lhs.hit.key < rhs.hit.key
        }

        // Truncate to k after sorting.
        return allHits.prefix(k).map(\.hit)
    }
}
