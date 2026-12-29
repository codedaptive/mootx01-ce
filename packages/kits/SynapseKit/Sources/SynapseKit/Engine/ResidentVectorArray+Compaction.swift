import Foundation

extension ResidentVectorArray {
    /// A copy holding only the live slots, grouped by model: slots ordered by
    /// `(modelID, key)`, so each model is one run and the output does not
    /// depend on the order the slots were appended in. The tombstone bitmap of
    /// the copy is clear. Model IDs order by their UTF-8 bytes, the order the
    /// Rust port uses, so both ports write the same sidecar bytes.
    public func compacted() -> ResidentVectorArray {
        var live: [Int] = []
        live.reserveCapacity(Int(count))
        for slot in 0..<Int(count) where !isTombstoned(slot) { live.append(slot) }
        live.sort { a, b in
            let ma = keys[a].modelID
            let mb = keys[b].modelID
            if modelIDPrecedes(ma, mb) { return true }
            if modelIDPrecedes(mb, ma) { return false }
            if keys[a] != keys[b] { return keys[a] < keys[b] }
            // Equal keys: keep slot order, so the sort is deterministic.
            return a < b
        }
        let width = Int(stride)
        let base = storage.startIndex
        var packed = Data()
        packed.reserveCapacity(live.count * width)
        var packedKeys: [VectorRecordKey] = []
        packedKeys.reserveCapacity(live.count)
        for slot in live {
            let start = base + slot * width
            packed.append(storage[start..<(start + width)])
            packedKeys.append(keys[slot])
        }
        return ResidentVectorArray(
            kind: kind,
            stride: stride,
            count: UInt32(live.count),
            storage: packed,
            keys: packedKeys,
            modelPartitions: Self.buildPartitions(keys: packedKeys),
            tombstones: [UInt64](repeating: 0, count: (live.count + 63) / 64)
        )
    }
}
