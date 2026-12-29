// VectorStore+FloatLaneProbes.swift
// Float-lane residency probes for tests.

extension VectorStore {

    /// Live slots of the resident float index of `modelID` at the logical
    /// position (itemID, vectorIndex), or nil when no float index is resident.
    /// Internal test probe: the mirror keeps it at most 1.
    func floatIndexLiveSlotCount(itemID: String, vectorIndex: UInt32, modelID: String) async -> Int? {
        guard let index = floatIndices[modelID] else { return nil }
        return await index.liveSlotCount(itemID: itemID, vectorIndex: vectorIndex, modelID: modelID)
    }

    /// The live float count the store holds for `modelID`, or nil when it
    /// holds none. Internal test probe.
    func liveFloatCount(for modelID: String) -> UInt32? {
        liveFloatCounts[modelID]
    }

    /// Node counts of the HNSW graph resident for `modelID`, or nil when
    /// none is resident. Internal test probe: two graphs over the same live
    /// rows answer the same queries, so a test tells them apart by size.
    func hnswResidentNodeCounts(for modelID: String) async -> (total: Int, live: Int)? {
        guard let graph = hnswIndices[modelID] else { return nil }
        return (total: await graph.totalCount, live: await graph.liveCount)
    }

    /// True when an HNSW graph is resident in memory for `modelID`.
    ///
    /// Internal (not private) as the positive residency probe for the HNSW
    /// persistence tests: build-count instruments prove no REBUILD happened, but both the
    /// loaded-graph path and the exact-scan fallback leave it at zero — only
    /// this probe distinguishes "served from the loaded graph" from "fallback
    /// quietly covered it".
    func hnswIndexResident(for modelID: String) -> Bool {
        hnswIndices[modelID] != nil
    }

    /// True when a float-lane FloatBruteForceIndex is resident in memory for `modelID`.
    ///
    /// Internal (not private) as the positive residency probe for admission tests:
    /// a refusal leaves this false; an admitted build sets it true.
    func floatIndexResident(for modelID: String) -> Bool {
        floatIndices[modelID] != nil
    }
}
