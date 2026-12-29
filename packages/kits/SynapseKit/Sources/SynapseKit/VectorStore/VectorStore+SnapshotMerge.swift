// VectorStore+SnapshotMerge.swift
// Merging a write batch into a resident snapshot.

import Foundation

extension VectorStore {

    /// Keep only the last occurrence at each durable logical position.
    /// `modelVersion` is deliberately excluded: several revisions in one
    /// immediate batch or deferred burst must retain only the final version at one
    /// `(itemID, vectorIndex, modelID)` position: the table's UNIQUE key
    /// `(item_id, vector_index, model_id, generation)` holds one row per
    /// position within a generation and does not include modelVersion.
    static func dedupLastWins(
        _ records: [(key: VectorRecordKey, bytes: [UInt8])]
    ) -> [(key: VectorRecordKey, bytes: [UInt8])] {
        guard !records.isEmpty else { return records }
        var lastIndex: [VKLogicalPos: Int] = [:]
        lastIndex.reserveCapacity(records.count)
        for (i, r) in records.enumerated() {
            lastIndex[VKLogicalPos(
                itemID: r.key.itemID,
                vectorIndex: r.key.vectorIndex,
                modelID: r.key.modelID
            )] = i
        }
        var out: [(key: VectorRecordKey, bytes: [UInt8])] = []
        out.reserveCapacity(lastIndex.count)
        for (i, r) in records.enumerated() {
            let pos = VKLogicalPos(
                itemID: r.key.itemID,
                vectorIndex: r.key.vectorIndex,
                modelID: r.key.modelID
            )
            if lastIndex[pos] == i { out.append(r) }
        }
        return out
    }

    /// Merge a batch of (key, bytes) records into a snapshot in one pass.
    ///
    /// Used by the memory-only write paths: `addPayloads`, the deferred
    /// publish and its back-pressure flush. The result holds the snapshot's
    /// live slots the batch does not replace, then every record of the batch
    /// in batch order, laid out grouped by model: stable by model ID in UTF-8
    /// byte order (`modelMajorOrder`), the layout the Rust port's index build
    /// gives the same records. Each model is one run however the batches
    /// interleave their models, the tombstone bitmap is clear, and the
    /// indexes build from the result once — no per-row clone.
    static func mergeBatchIntoSnapshot(
        snapshot: ResidentVectorArray,
        records: [(key: VectorRecordKey, bytes: [UInt8])]
    ) -> ResidentVectorArray {
        // Drop any live slot whose logical position (itemID, vectorIndex,
        // modelID) matches a record in the batch, including stale modelVersion
        // slots. Matching by full VectorRecordKey would miss stale modelVersion
        // slots and leave ghost copies in the resident array.
        let replacedPositions = Set(records.map {
            VKLogicalPos(itemID: $0.key.itemID, vectorIndex: $0.key.vectorIndex, modelID: $0.key.modelID)
        })

        // Where a surviving slot's bytes come from.
        enum Source {
            case slot(Int)
            case record(Int)
        }
        var survivors: [(key: VectorRecordKey, source: Source)] = []
        survivors.reserveCapacity(Int(snapshot.count) + records.count)
        for slot in 0..<Int(snapshot.count) where !snapshot.isTombstoned(slot) {
            let k = snapshot.keys[slot]
            let pos = VKLogicalPos(itemID: k.itemID, vectorIndex: k.vectorIndex, modelID: k.modelID)
            if !replacedPositions.contains(pos) { survivors.append((k, .slot(slot))) }
        }
        for (i, r) in records.enumerated() { survivors.append((r.key, .record(i))) }

        let width = Int(snapshot.stride)
        let base = snapshot.storage.startIndex
        var newStorage = Data()
        newStorage.reserveCapacity(survivors.count * width)
        var newKeys: [VectorRecordKey] = []
        newKeys.reserveCapacity(survivors.count)
        for i in modelMajorOrder(survivors, modelID: { $0.key.modelID }) {
            switch survivors[i].source {
            case .slot(let slot):
                let start = base + slot * width
                newStorage.append(snapshot.storage[start..<(start + width)])
            case .record(let r):
                newStorage.append(contentsOf: records[r].bytes)
            }
            newKeys.append(survivors[i].key)
        }

        return ResidentVectorArray(
            kind: snapshot.kind,
            stride: snapshot.stride,
            count: UInt32(newKeys.count),
            storage: newStorage,
            keys: newKeys,
            modelPartitions: ResidentVectorArray.buildPartitions(keys: newKeys),
            tombstones: [UInt64](repeating: 0, count: (newKeys.count + 63) / 64)
        )
    }
}
