import Foundation
import EngramLib

extension MIHIndex {
    // MARK: - DenseIndex — add

    /// Add one binary vector record to the MIH index.
    ///
    /// Upsert semantics: if a record with the same full VectorRecordKey already
    /// exists, it is replaced. Posting lists maintain sorted-ascending order
    /// after the operation (§1.2 invariant preserved).
    ///
    /// Two records that share the same itemID but differ in vectorIndex or
    /// modelID are treated as DISTINCT entries (the VectorStore UNIQUE
    /// constraint is (item_id, vector_index, model_id, generation)).
    ///
    /// - Throws: `SynapseKitError.invalidPayload` for non-binary or
    ///   wrong-size payloads.
    public func add(key: VectorRecordKey, vector: VectorPayload) async throws {
        guard vector.kind == .binary else {
            throw SynapseKitError.invalidPayload(
                "MIHIndex.add: vector.kind must be .binary, got \(vector.kind)")
        }
        guard vector.bytes.count == 32 else {
            throw SynapseKitError.invalidPayload(
                "MIHIndex.add: binary vector must be 32 bytes, got \(vector.bytes.count)")
        }
        let engram = try vector.asEngram()
        // Upsert: remove existing entry for this exact key (if any).
        // The lookup is by FULL VectorRecordKey so only this specific
        // (itemID, vectorIndex, modelID, modelVersion) tuple is replaced —
        // sibling vectors sharing the same itemID are unaffected.
        if let existing = slotOf[key] {
            retireSlot(existing)
        }
        appendRecord(key: key, engram: engram)
    }

    // MARK: - DenseIndex — remove

    /// Remove the record identified by `key` from the index.
    ///
    /// No-op if `key` is absent. After removal the record is excluded from
    /// all future searches. Only the exact (itemID, vectorIndex, modelID,
    /// modelVersion) match is removed; sibling vectors sharing the same
    /// itemID but differing in vectorIndex or modelID are unaffected.
    public func remove(key: VectorRecordKey) async throws {
        guard let slot = slotOf[key] else { return }
        retireSlot(slot)
    }

    // MARK: - Table helpers

    /// Give `key` the next slot, record its code and content hash, and
    /// post the slot under every band.
    func appendRecord(key: VectorRecordKey, engram: Engram) {
        let slot = Int32(slotKeys.count)
        slotKeys.append(key)
        slotCodes.append(engram)
        slotHashes.append(fnv1a64(engram.wireBytes))
        slotOf[key] = slot
        liveCount += 1
        for t in 0..<Int(m) {
            let sub = extractBand(from: engram, bandIndex: UInt32(t))
            tables[t].insert(key: sub, slot: slot)
        }
    }

    /// Drop `slot` from every band and from the live map. Its arrays keep
    /// their entry so slots stay dense; no posting names it, so no search
    /// reaches it.
    func retireSlot(_ slot: Int32) {
        let engram = slotCodes[Int(slot)]
        for t in 0..<Int(m) {
            let sub = extractBand(from: engram, bandIndex: UInt32(t))
            tables[t].remove(key: sub, slot: slot)
        }
        slotOf.removeValue(forKey: slotKeys[Int(slot)])
        liveCount -= 1
    }
}
