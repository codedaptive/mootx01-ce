import Foundation

extension FloatBruteForceIndex {
    /// Tombstone every live slot at the logical position (itemID, vectorIndex,
    /// modelID), whatever its modelVersion, and return how many were live.
    ///
    /// The `vectors` table keys a row by that position (plus generation), so an
    /// upsert replaces the row whatever modelVersion it carried before. A
    /// store mirroring an upsert into this index calls this first: it drops
    /// every slot the table row replaced, and a return of 0 tells the store the
    /// write added a new position rather than replacing one. One linear pass
    /// over the keys, the same cost as `remove(key:)`.
    func removePosition(itemID: String, vectorIndex: UInt32, modelID: String) -> Int {
        guard let arr = array else { return 0 }
        var newTombstones = arr.tombstones
        var removed = 0
        for (i, key) in arr.keys.enumerated()
        where key.itemID == itemID && key.vectorIndex == vectorIndex && key.modelID == modelID
            && !arr.isTombstoned(i) {
            let word = i / 64
            while newTombstones.count <= word { newTombstones.append(0) }
            newTombstones[word] |= (UInt64(1) << (i % 64))
            removed += 1
        }
        guard removed > 0 else { return 0 }
        array = ResidentVectorArray(
            kind: arr.kind,
            stride: arr.stride,
            count: arr.count,
            storage: arr.storage,
            keys: arr.keys,
            modelPartitions: arr.modelPartitions,
            tombstones: newTombstones
        )
        return removed
    }

    /// How many live (untombstoned) slots sit at the logical position
    /// (itemID, vectorIndex, modelID), whatever their modelVersion. The
    /// mirror keeps this at most 1. Internal test probe; one linear pass.
    func liveSlotCount(itemID: String, vectorIndex: UInt32, modelID: String) -> Int {
        guard let arr = array else { return 0 }
        var live = 0
        for (i, key) in arr.keys.enumerated()
        where key.itemID == itemID && key.vectorIndex == vectorIndex && key.modelID == modelID
            && !arr.isTombstoned(i) {
            live += 1
        }
        return live
    }
}
