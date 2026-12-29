// VectorStore+ResidentMirror.swift
// Mirroring committed rows and retiring binary positions.

extension VectorStore {

    /// Mirror the committed serving row at `(itemID, vectorIndex, modelID)`
    /// into the resident lanes, holding the write-mirror turn from the row
    /// read to the last lane mutation (SPEC B-13h).
    ///
    /// The row is read back from the table rather than taken from the write
    /// that committed it: two writes to one key can commit A then B and
    /// reach their mirrors B then A, and each mirror then applies the row
    /// the table holds when its turn starts. The last turn starts after the
    /// last commit, so the lanes end on B (mirror order).
    ///
    /// The float half is `_applyServingFloatRows`: a float32 row reaches the
    /// model's exact float index and resident HNSW graph under the lane
    /// generation check, and any other row, or none, drops the model's float
    /// lane. A binary row is mirrored into the resident array and both
    /// indexes; any other row, or none, retires the position's binary slots,
    /// so no engram the key held keeps serving it (change of kind).
    func _mirrorCommittedRow(itemID: String, vectorIndex: UInt32, modelID: String) async throws {
        try await _ensureIndexBuilt()
        if deferredIndexDirty { try await publishResidentIndex() }
        await _acquireWriteMirrorTurn()
        defer { _releaseWriteMirrorTurn() }
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        let row = try await _servingRow(itemID: itemID, vectorIndex: vectorIndex, modelID: modelID)

        try await _applyServingFloatRows([(
            position: VKLogicalPos(itemID: itemID, vectorIndex: vectorIndex, modelID: modelID), row: row)])

        if let row, row.payload.kind == .binary {
            let key = VectorRecordKey(
                itemID: itemID,
                vectorIndex: vectorIndex,
                modelID: modelID,
                modelVersion: row.modelVersion
            )
            try await _mirrorBinaryWriteBehind([(key: key, bytes: row.payload.bytes)])
        } else {
            try await _retireBinaryPositionsLocked(
                [VKLogicalPos(itemID: itemID, vectorIndex: vectorIndex, modelID: modelID)])
        }
    }

    /// Retire every live binary slot at each logical position in
    /// `positions`: the change-of-kind half of a write whose committed row
    /// at the position is no longer binary (SPEC B-13h). The slots leave the
    /// resident array and both indexes, the positions leave the live-key
    /// map, and the live binary count drops by the slots retired.
    ///
    /// A deferred burst whose pending records may hold one of the positions
    /// is published first, as before a delete, so no pending slot survives
    /// to be appended at publish; as with a delete, that publish ends the
    /// burst. Nothing to do while the binary index is not built: the build
    /// reads the table, as the delete paths rely on.
    func _retireBinaryPositions(_ positions: [VKLogicalPos]) async throws {
        guard indexBuilt, !positions.isEmpty else { return }
        // The live-key map covers every live and pending slot while it is
        // held, so a position absent from it has nothing pending.
        let pending = deferredIndexDirty && positions.contains { pos in
            guard let deferredLiveKeys else { return true }
            return !(deferredLiveKeys[pos]?.isEmpty ?? true)
        }
        if pending { try await publishResidentIndex() }
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        try await _retireBinaryPositionsLocked(positions)
    }

    func _retireBinaryPositionsLocked(_ positions: [VKLogicalPos]) async throws {
        guard indexBuilt, !positions.isEmpty else { return }
        var removed: UInt32 = 0
        for pos in positions {
            removed += try await _tombstoneResident(itemID: pos.itemID) {
                $0.vectorIndex == pos.vectorIndex && $0.modelID == pos.modelID
            }
            deferredLiveKeys?[pos] = nil
        }
        if removed > 0 {
            liveBinaryCount = liveBinaryCount > removed ? liveBinaryCount - removed : 0
            _selectIndex()
        }
    }
}
