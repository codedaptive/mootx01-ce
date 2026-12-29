// VectorStore+FloatIndexAdmission.swift
// Float-index admission projection, charge release and eviction.

import OSLog
import PersistenceKit

extension VectorStore {

    // MARK: - Residency management

    // MARK: Admission projection constants
    //
    // Both constants are fixed, so admission makes
    // the same decision for the same (recordCount, stride) inputs.
    //
    // OVERHEAD (2000 bytes/record): a fixed per-record allowance for the parallel
    // VectorRecordKey array that sits beside the packed float payload in
    // FloatBruteForceIndex. No measurement of it is recorded in code or the SPEC.
    //
    // GRAPH_ALLOW (stride + OVERHEAD + 256 bytes/record): at or above hnswThreshold
    // VectorStore holds an HNSWIndex IN ADDITION to FloatBruteForceIndex, so each
    // record is charged stride + OVERHEAD + GRAPH_ALLOW. Per record that is
    // 2 * stride + 2 * OVERHEAD + 256. The stride is charged twice: once for the
    // exact FloatBruteForceIndex row, and once for the HNSW graph's own flat copy
    // of the vector. HNSWIndex keeps every vector in one flat `vectors` array
    // (HNSWIndex.swift:96). Its Node struct holds no vector, only the item and
    // model ids, the vector hash, the neighbour lists and a tombstone flag. OVERHEAD
    // is doubled by the same two terms. The 256 bytes is a fixed allowance for the
    // neighbour lists and per-node bookkeeping (up to 2M=32 Int32 at layer 0 with
    // hnswM=16, hnswM.swift:12 and hnswM0.swift:2), with no measurement recorded for it in code
    // or the SPEC. Ignoring the graph would under-project by ~2× exactly where
    // estates are largest.
    private static let floatIndexOverheadPerRecord: Int = 2000

    /// Project the heap footprint in bytes for one per-model FloatBruteForceIndex
    /// (plus HNSWIndex above the threshold) given `recordCount` and `stride`.
    ///
    /// The formula uses the fixed overhead constant, so admission decisions are
    /// deterministic for the same inputs. See the constant block above for
    /// the full derivation.
    ///
    /// - Parameters:
    ///   - recordCount: number of float32 rows for the model in the serving generation.
    ///   - stride: bytes per vector payload (dim × 4 for float32).
    /// - Returns: projected byte cost of holding this model's float-lane index in heap.
    func _projectFloatIndexBytes(recordCount: Int, stride: Int) -> Int {
        let overhead = Self.floatIndexOverheadPerRecord
        // At or above the HNSW threshold the graph lives alongside the brute-force
        // index, and each record is charged stride + overhead + GRAPH_ALLOW, so the
        // stride is counted twice. GRAPH_ALLOW = stride + overhead + 256 (neighbour
        // lists and per-node bookkeeping). See constant block.
        if recordCount >= Int(hnswThreshold) {
            let graphAllow = stride + overhead + 256
            return recordCount * (stride + overhead + graphAllow)
        }
        return recordCount * (stride + overhead)
    }

    /// Credit back to `residentMemoryLedger` the charge of every model that
    /// holds one but has neither a cached float index nor a build in flight.
    ///
    /// Runs from the `floatIndices` observer, so every removal site, in every
    /// file, releases the dropped model's charge as it drops the index, and
    /// from the end of each build. Charges are released one key at a time, so
    /// a model is never credited twice: its footprint entry goes with it.
    func _releaseDroppedFloatIndexCharges() {
        guard !floatIndexFootprints.isEmpty else { return }
        let dropped = floatIndexFootprints.keys.filter {
            floatIndices[$0] == nil && floatIndexBuildsInFlight[$0] == nil
        }
        for modelID in dropped {
            floatIndexFootprints.removeValue(forKey: modelID)
            residentMemoryLedger.release(owner: residentLedgerOwner, key: modelID)
        }
    }

    /// Evict all per-model float-lane indexes from the in-process heap.
    ///
    /// Clears `floatIndices`, `hnswIndices`, and `liveFloatCounts`, and credits
    /// the evicted indexes' charges back to `residentMemoryLedger`. After
    /// eviction the next `findNearestFloat` or `findFarthestFloat` call lazily
    /// rebuilds from the `vectors` table when `residencyHint == .ramResident`,
    /// or uses the table scan directly when `residencyHint == .diskBacked`.
    ///
    /// Called automatically on Apple platforms under critical memory pressure
    /// (registered in `init`). Callers that manage their own pressure budget
    /// may call this directly.
    public func evictFloatIndices() {
        floatIndices.removeAll(keepingCapacity: false)
        // HNSW graph and live-count tracking are derivative of the float lane;
        // evict them together so the next findNearestFloat sees a clean state.
        hnswIndices.removeAll(keepingCapacity: false)
        liveFloatCounts.removeAll(keepingCapacity: false)
        log.info("VectorStore: float-lane indexes (BruteForce + HNSW) evicted under memory pressure")
    }
}
