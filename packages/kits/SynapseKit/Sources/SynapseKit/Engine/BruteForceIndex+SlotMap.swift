import Foundation

extension BruteForceIndex {
    /// The per-item live-slot map, built from the array on first use (and
    /// again when the followed store has changed the array since it was built).
    func ensureSlotMap() -> [String: [Int]] {
        if let cell = followed, cell.generation != slotMapGeneration {
            liveSlotsByItem = nil
        }
        if let liveSlotsByItem { return liveSlotsByItem }
        let generation = followed?.generation ?? 0
        let arr = currentArray()
        var built: [String: [Int]] = [:]
        for idx in 0..<Int(arr.count) where !arr.isTombstoned(idx) {
            built[arr.keys[idx].itemID, default: []].append(idx)
        }
        liveSlotsByItem = built
        slotMapGeneration = generation
        slotMapBuildCount += 1
        return built
    }

    /// The live slots holding exactly `key`, via the per-item slot map.
    func liveSlots(of key: VectorRecordKey) -> [Int] {
        let slots = ensureSlotMap()[key.itemID, default: []]
        let arr = currentArray()
        return slots.filter { arr.keys[$0] == key }
    }

    /// Drop `slots` from the item's entry, removing the entry when empty.
    func forgetSlots(_ slots: [Int], itemID: String) {
        guard var entry = liveSlotsByItem?[itemID] else { return }
        entry.removeAll { slots.contains($0) }
        liveSlotsByItem?[itemID] = entry.isEmpty ? nil : entry
    }

    /// The full keys of every live slot whose `itemID` is `itemID`.
    ///
    /// Resolves a `(itemID, vectorIndex, modelID)` position to the
    /// `VectorRecordKey`s (which carry `modelVersion`) stored under it
    /// without copying or scanning the array. The caller filters the
    /// returned keys on `vectorIndex` / `modelID`.
    public func liveKeys(forItemID itemID: String) -> [VectorRecordKey] {
        let slots = ensureSlotMap()[itemID, default: []]
        let arr = currentArray()
        return slots.map { arr.keys[$0] }
    }

    /// How many times the per-item slot map was built (test instrumentation).
    public func slotMapBuildCountForTesting() -> Int { slotMapBuildCount }
}
