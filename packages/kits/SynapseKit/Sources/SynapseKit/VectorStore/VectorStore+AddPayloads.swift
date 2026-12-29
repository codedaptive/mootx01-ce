// VectorStore+AddPayloads.swift
// Batched typed-payload writes.
// Over 150 lines: one function (addPayloads, 362 lines with its doc comment);
// splitting it would change logic.

import Foundation
import IntellectusLib
import PersistenceKit

extension VectorStore {

    /// Bulk-upsert N typed payloads in one call — the import/migration path.
    ///
    /// This is the amortised counterpart to `addPayload` for import,
    /// migration, and any caller that has many vectors ready at once
    /// It bounds the cost of large ingests:
    ///
    ///   • Each row is upserted to the `vectors` table (the durable source
    ///     of truth — O(N) table writes, unavoidable and not the disease).
    ///   • For the binary lane: prior slots for replaced keys are tombstoned
    ///     in ONE pass, all new slots are appended in ONE pass, the sidecar
    ///     is written ONCE (via appendBatch), and both indexes are rebuilt
    ///     ONCE from the final array — not per row. So a batch of N binary
    ///     vectors costs O(1) sidecar writes and O(1) index builds, versus
    ///     the per-row path's O(N) of each.
    ///   • Every serving float32 row reaches its model's resident exact float
    ///     index and HNSW graph as a single write does, under every residency
    ///     hint (SPEC B-3b, B-13h): a replaced vector supersedes its old entry
    ///     and node, a grown graph is marked dirty for `flush()`, and a model
    ///     with neither resident builds or loads them on its next float query.
    ///     The row applied at a position is its last input's, or, when another
    ///     write overlapped the batch, the row the table holds after the
    ///     commit (mirror order). Each model with a serving float row moves
    ///     its HNSW membership epoch right after the upserts (install guard).
    ///   • Change of kind (SPEC B-13h): the kind the batch leaves at a
    ///     logical position is its last input's kind. A position left holding
    ///     a non-binary row has its resident binary slots retired, and a
    ///     position left holding a non-float row drops its model's float lane,
    ///     so nothing of a replaced kind keeps serving the key.
    ///
    /// The memory-only (no-sidecar) path builds the combined array once and
    /// calls `build` once, so it is bounded too — no per-row array clone.
    ///
    /// Ordering: rows are upserted in the order supplied. The sidecar path
    /// appends the batch's final binary records after existing slots, grouped
    /// by UTF-8 model ID and stable within each model, adding at most one run
    /// per model to the run table (SPEC B-6a). The memory-only path groups the
    /// combined surviving slots and final binary records by UTF-8 model ID,
    /// preserving their relative order within each model. Both indexes are
    /// rebuilt from the final array. Search output is identical to inserting
    /// the same rows one-by-one: the (distance ASC, vecHash ASC, key ASC) total
    /// order is applied at query time, not insert time.
    ///
    /// The resident batching and ordering above apply when `rowStore` is nil.
    /// With ordinary caller-supplied rows, this call writes rows only: resident
    /// installation follows the outermost commit's notifications. With this
    /// store's shadow mutation session rows, the session gate runs first and
    /// accounting and publication debt are applied only after its PK commit.
    /// Neither route changes a resident lane at staging.
    ///
    /// - Parameters:
    ///   - batch: the payloads to upsert. Empty is a no-op.
    ///   - rowStore: where the table rows are written. Pass a transaction
    ///     block's `txn.rowStore` when the batch is part of a caller's block,
    ///     so the rows are in that transaction on every backend
    ///     (PERSISTENCEKIT_SPEC B-2a). nil = this store's own row store.
    /// - Throws: `SynapseKitError.nonFiniteVector` when any payload carries a
    ///   NaN or infinite float (SPEC B-13g); nothing in the batch is written.
    public func addPayloads(_ batch: [VectorPayloadInput], into rowStore: (any RowStore)? = nil) async throws {
        if let rows = rowStore as? ShadowMutationRows, rows.owner === self {
            try await _addSessionPayloads(batch, into: rows)
            return
        }
        guard !batch.isEmpty else { return }
        // Finite floats only (SPEC B-13g): every input is checked before the
        // first row is written, so one bad vector refuses the whole batch.
        for input in batch {
            try input.payload.requireFinite("addPayloads(\(input.itemID), \(input.vectorIndex))")
        }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        if rowStore != nil {
            try await _observeCommittedChangesWithAddresses()
        } else {
            localWritesInFlight += 1
        }
        var mirrored = false
        defer { if rowStore == nil { _finishLocalWrite(mirrored: mirrored) } }
        let rows = rowStore ?? storage.rowStore

        let startTime = Date().timeIntervalSince1970

        // 1. Upsert every row to the table (durable source of truth).
        // Partition batch into shadow writes (for models with an active 'building'
        // shadow) and serving writes (all others). Shadow writes land in the table
        // only — they must NOT enter the resident array or float indices. Serving
        // writes follow the existing path unchanged.
        let revisionBefore = residentRevision.value
        var servingInputs: [(input: VectorPayloadInput, generation: Int64)] = []
        for input in batch {
            let (writeGen, isShadow) = try await _writeGeneration(for: input.modelID, into: rowStore)
            let rowID = UUID()
            if isShadow {
                _noteOrdinaryShadowEpoch(for: input.modelID, generation: writeGen)
                if rowStore == nil {
                    shadowPayloadBytes[input.modelID, default: 0] += Int64(input.payload.bytes.count)
                } else {
                    pendingShadowPayloadBytes[input.modelID, default: [:]][rowID] = Int64(input.payload.bytes.count)
                }
            } else {
                servingInputs.append((input: input, generation: writeGen))
                // Staged rows install from their commit notifications (SPEC
                // B-3f); a rollback delivers none and leaves no debt. Only an
                // open deferred-index window, whose worker installs nothing
                // until its publish, owes the model's publication.
                if rowStore != nil, deferredIndexActive { _markPublicationOwed(for: [input.modelID]) }
            }
            let values: [String: TypedValue] = [
                "id":           .uuid(rowID),
                "item_id":      .text(input.itemID),
                "vector_index": .int(Int64(input.vectorIndex)),
                "model_id":     .text(input.modelID),
                "model_version":.text(input.modelVersion),
                "kind":         .int(Int64(input.payload.kind.rawValue)),
                "dim":          .int(Int64(input.payload.dim)),
                "payload":      .blob(Data(input.payload.bytes)),
                "scale":        input.payload.scale.map { TypedValue.float(Double($0)) } ?? TypedValue.null,
                "filed_at":     .timestamp(input.filedAt),
                // Shadow-swap generation tag.
                "generation":   .int(writeGen)
            ]
            let written = try await rows.upsert(
                table: "vectors",
                values: values,
                conflictColumns: ["item_id", "vector_index", "model_id", "generation"]
            )
            residentRevision.bump()
            if rowStore == nil, commitObservation != nil {
                locallyMirroredChanges[MirroredVectorChange(key: written.key, values: values), default: 0] += 1
                _drainParkedReceipts()
            }
        }

        // The caller's outer transaction owns these rows. No staging payload,
        // key map, array slot or float lane is mirrored before its notification.
        guard rowStore == nil else { return }
        // Each upsert above moved the revision once. Any other move since
        // `revisionBefore` is a write, notification, publish or recovery that
        // overlapped this batch.
        let mirrorRevision = revisionBefore &+ UInt64(batch.count)
        // The serving rows are committed: each model left holding a float row
        // records the change to its serving float rows before any suspension,
        // so a rebuild, load or exact float-index build that read the table
        // before these commits abandons its install (SPEC B-13h install guard).
        // A lane installed before this point receives the rows from the apply
        // below.
        let floatUpdates = Self._lastServingRows(servingInputs)
        _bumpHNSWMembership(forFloatRowsIn: floatUpdates)
        try await _runWriteMirrorInterleave(at: .committed)

        // The batch_size tag counts every input the caller passed, shadow rows
        // included (SPEC § 8), so the count is taken before `batch` is narrowed
        // to the serving rows below.
        let batchSize = batch.count

        // Shadow writes are table-only; skip all resident-structure updates for them.
        let batch = servingInputs.map(\.input)

        // 2. Mirror the binary rows into the resident array + both indexes
        //    in one amortised pass (serving writes only).
        //
        //    The table keeps the last input at each logical position, so the
        //    kind the batch leaves at a position is its last input's kind. A
        //    binary record is mirrored only where that kind is binary; every
        //    other position the batch wrote has its resident binary slots
        //    retired, so no engram the batch replaced with another kind keeps
        //    serving it (SPEC B-13h change of kind).
        var finalKinds: [VKLogicalPos: VectorKind] = [:]
        var retiredPositions: [VKLogicalPos] = []
        for input in batch {
            let pos = VKLogicalPos(itemID: input.itemID, vectorIndex: input.vectorIndex, modelID: input.modelID)
            if finalKinds.updateValue(input.payload.kind, forKey: pos) == nil {
                retiredPositions.append(pos)
            }
        }
        retiredPositions.removeAll { finalKinds[$0] == .binary }
        // Match the table's last upsert at each position before either resident
        // path appends; validation and telemetry still use every original input.
        let binaryRecords = Self.dedupLastWins(batch.compactMap { input in
            guard input.payload.kind == .binary,
                  finalKinds[VKLogicalPos(
                      itemID: input.itemID, vectorIndex: input.vectorIndex, modelID: input.modelID)] == .binary
            else { return nil }
            let key = VectorRecordKey(
                itemID: input.itemID,
                vectorIndex: input.vectorIndex,
                modelID: input.modelID,
                modelVersion: input.modelVersion
            )
            return (key: key, bytes: input.payload.bytes)
        })

        if !binaryRecords.isEmpty { try await _ensureIndexBuilt() }
        if !retiredPositions.isEmpty, deferredIndexDirty { try await publishResidentIndex() }
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        // Float lane (SPEC B-3b, B-13h): each serving position's row reaches
        // its model's resident exact float index and HNSW graph, and a
        // position left holding a non-float row drops its model's lane. When
        // nothing but this batch wrote since its first upsert, each position's
        // last input is the row the table holds, and every later write applies
        // its own committed row after this turn. Otherwise the committed rows
        // are read back and applied (mirror order).
        _drainParkedReceipts()
        let contended = residentRevision.value != mirrorRevision || localWritesInFlight != 1
        try await _applyServingFloatRows(
            contended ? try await _readCommittedServingRows(at: floatUpdates.map(\.position)) : floatUpdates)
        // The binary half below mirrors the inputs, so an overlapping write
        // rebuilds the binary lanes from committed rows instead. The float
        // lanes already hold committed rows, so the recovery owes them nothing.
        _drainParkedReceipts()
        if residentRevision.value != mirrorRevision {
            _markPublicationOwed(for: [])
            try await _recoverResidentState()
            mirrored = true
            return
        }
        if !binaryRecords.isEmpty {
            let batchKeys = binaryRecords.map(\.key)

            if deferredIndexActive {
                // Deferred path (bulk write): DEFER the index rebuild to
                // publishResidentIndex(). Replacement detection uses the
                // incrementally-maintained live-key set, so the whole window stays
                // O(batch) per call rather than O(N) (no per-call snapshot scan).
                var live = deferredLiveKeys ?? [:]
                var seenInBatch = Set<VKLogicalPos>()
                var newKeyCount: UInt32 = 0
                var replacedKeys = Set<VectorRecordKey>()
                for k in batchKeys {
                    let pos = VKLogicalPos(
                        itemID: k.itemID,
                        vectorIndex: k.vectorIndex,
                        modelID: k.modelID
                    )
                    if let existing = live[pos] {
                        // The durable UNIQUE key excludes modelVersion, so every
                        // full key already resident at this logical position is
                        // superseded — including an old model version.
                        replacedKeys.formUnion(existing)
                    } else if !seenInBatch.contains(pos) {
                        newKeyCount += 1
                    }
                    seenInBatch.insert(pos)
                    live[pos] = [k]
                }
                if let store = arrayStore {
                    // Sidecar present: stage into the resident array store now,
                    // in place and without a sidecar write; the window's one
                    // write happens at publish (`flush`).
                    await store.tombstoneDeferred(keys: replacedKeys)
                    try await store.appendBatchDeferred(records: binaryRecords)
                }
                // Retain the compact delta in both sidecar and memory-only
                // modes. Small publications apply it directly to the resident
                // indexes; large publications materialize the final snapshot.
                deferredPendingRecords.append(contentsOf: binaryRecords)
                deferredReplacedKeys.formUnion(replacedKeys)
                deferredLiveKeys = live
                liveBinaryCount += newKeyCount
                deferredIndexDirty = true
                // Back-pressure (memory-only path): if the buffer has grown past
                // the cap, flush it now to prevent unbounded RAM growth.
                // The intermediate flush merges all accumulated records into the
                // resident index in one pass, clears the buffer, reseeds
                // deferredLiveKeys from the new snapshot, and recomputes
                // liveBinaryCount — while keeping deferredIndexActive = true
                // so the burst continues uninterrupted for the caller.
                // This bounds peak RAM to roughly deferredPendingLimit × record
                // size regardless of how many addPayloads calls are made within
                // one deferred window.
                if arrayStore == nil && deferredPendingRecords.count > deferredPendingLimit {
                    await _flushDeferredPending()
                }
                // Indexes intentionally NOT rebuilt and _selectIndex NOT called
                // here: publishResidentIndex() (or the next intermediate flush)
                // does both once.
            } else {
                // Immediate path (default — single captures and every direct
                // caller): rebuild both indexes once from the final snapshot.
                //
                // Determine which keys in the batch replace a live slot (so the
                // live count only grows by the number of genuinely new logical
                // positions). Match by (itemID, vectorIndex, modelID), NOT by
                // full VectorRecordKey, so a changed modelVersion is still
                // recognised as a replacement.
                let preSnap = await bruteForceIndex.currentSnapshot()

                // Build a map from logical position to all live full keys at
                // that position (may include stale modelVersion slots).
                var liveByPos: [VKLogicalPos: Set<VectorRecordKey>] = [:]
                for i in 0..<Int(preSnap.count) where !preSnap.isTombstoned(i) {
                    let k = preSnap.keys[i]
                    let pos = VKLogicalPos(itemID: k.itemID, vectorIndex: k.vectorIndex, modelID: k.modelID)
                    liveByPos[pos, default: []].insert(k)
                }

                // Count genuinely new logical positions.
                var seenPosInBatch = Set<VKLogicalPos>()
                var newKeyCount: UInt32 = 0
                for k in batchKeys {
                    let pos = VKLogicalPos(itemID: k.itemID, vectorIndex: k.vectorIndex, modelID: k.modelID)
                    let isNew = liveByPos[pos] == nil && !seenPosInBatch.contains(pos)
                    if isNew { newKeyCount += 1 }
                    seenPosInBatch.insert(pos)
                }

                // Collect ALL live keys that the batch covers (including stale
                // modelVersion slots that exact-key intersection would miss).
                let batchPositions = Set(batchKeys.map {
                    VKLogicalPos(itemID: $0.itemID, vectorIndex: $0.vectorIndex, modelID: $0.modelID)
                })
                var allStaleKeys = Set<VectorRecordKey>()
                for pos in batchPositions {
                    if let stale = liveByPos[pos] { allStaleKeys.formUnion(stale) }
                }

                if let store = arrayStore {
                    // Tombstone every replaced full key in one pass (including
                    // stale modelVersion slots), append the whole batch in one
                    // pass, write the sidecar once.
                    await store.tombstoneDeferred(keys: allStaleKeys)
                    try await store.appendBatch(records: binaryRecords)
                    // Rebuild both indexes ONCE from the final snapshot.
                    let snap = await store.snapshot()
                    await bruteForceIndex.build(from: snap)
                    await mihIndex.build(from: snap)
                } else {
                    // Memory-only: merge batch into snapshot. mergeBatchIntoSnapshot
                    // drops the slots the batch replaces by logical position
                    // (covering stale modelVersion slots) and lays the result
                    // out by model; both indexes build from it once.
                    let merged = Self.mergeBatchIntoSnapshot(
                        snapshot: preSnap,
                        records: binaryRecords
                    )
                    await bruteForceIndex.build(from: merged)
                    await mihIndex.build(from: merged)
                }

                liveBinaryCount += newKeyCount
                deferredLiveKeys = nil
                _selectIndex()
            }
        }

        // Change of kind, binary half: retire the resident binary slots of
        // every position the batch left holding another kind.
        try await _retireBinaryPositionsLocked(retiredPositions)

        // A write that overlapped the binary half rebuilds the binary lanes
        // from committed rows; the float lanes hold committed rows already.
        _drainParkedReceipts()
        if residentRevision.value != mirrorRevision {
            _markPublicationOwed(for: [])
            try await _recoverResidentState()
        }

        let endTime = Date().timeIntervalSince1970
        Intellectus.report(.metric(
            name: "synapsekit.index.batch_insert_latency_ms",
            value: (endTime - startTime) * 1000.0,
            tags: ["kit": "SynapseKit", "batch_size": "\(batchSize)"],
            ts: endTime
        ))
        mirrored = true
    }
}
