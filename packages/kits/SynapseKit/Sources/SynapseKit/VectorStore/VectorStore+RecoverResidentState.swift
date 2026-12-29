// VectorStore+RecoverResidentState.swift
// Recovering resident state from a committed snapshot.

import EngramLib
import PersistenceKit

extension VectorStore {

    struct CommittedResidentSnapshot: Sendable {
        let registry: [StorageRow]
        let records: [(key: VectorRecordKey, bytes: [UInt8])]
        let generations: GenerationStamp
        let binaryRows: [RowKey: MirroredVectorChange]
        let binaryPositions: Set<VKLogicalPos>

        init(registry: [StorageRow], vectors: [StorageRow]) {
            self.registry = registry
            var generations: GenerationStamp = [:]
            for row in registry {
                if case let .text(model)? = row["model_id"],
                   case let .int(generation)? = row["serving_generation"] {
                    generations[model] = generation
                }
            }
            self.generations = generations
            var binaryRows: [RowKey: MirroredVectorChange] = [:]
            var binaryPositions: Set<VKLogicalPos> = []
            for row in vectors {
                guard case let .uuid(key)? = row["id"], let vector = VectorStore.storedVector(from: row),
                      vector.generation == (generations[vector.modelID] ?? 0) else { continue }
                binaryRows[key] = MirroredVectorChange(key: key, values: row.values)
                binaryPositions.insert(VKLogicalPos(itemID: vector.itemID, vectorIndex: vector.vectorIndex, modelID: vector.modelID))
            }
            self.binaryRows = binaryRows
            self.binaryPositions = binaryPositions
            records = vectors.compactMap { row in
                guard let vector = VectorStore.storedVector(from: row),
                      vector.generation == (generations[vector.modelID] ?? 0) else { return nil }
                return (VectorRecordKey(itemID: vector.itemID, vectorIndex: vector.vectorIndex,
                    modelID: vector.modelID, modelVersion: vector.modelVersion), vector.engram.wireBytes)
            }.sorted { $0.key < $1.key }
        }
    }

    /// The turn excludes resident mirrors, not durable writes or notification
    /// receipt. In particular, caller staging never needs this turn while a
    /// recovery waits on PK's transaction gate.
    func _recoverResidentState(allowSidecar: Bool = false) async throws {
        try await _observeCommittedChangesWithAddresses()
        while true {
            let revision = residentRevision.value
            let queued = committedChanges.count
            let pended = notifiedFloatPositions.count
            // Positions whose committed rows recovery applies to the float
            // lanes: every queued write and every pended float notification.
            let floatPositions = committedChanges.prefix(queued).compactMap { change in
                change.event == .delete ? nil : change.values.flatMap(Self._vectorPosition(of:))?.position
            } + notifiedFloatPositions
            let committed = try await storage.transaction(isolation: .serializable) { [residentRevision] txn -> (snapshot: CommittedResidentSnapshot, positions: [StorageRow], floatRows: [ServingRowUpdate])? in
                let registry = try await txn.rowStore.query(
                    table: "vector_generations", where: nil, orderBy: [], limit: nil, offset: nil)
                guard residentRevision.value == revision else { return nil }
                let vectors = try await txn.rowStore.query(
                    table: "vectors", where: .eq(Column(table: "vectors", name: "kind"), .int(0)),
                    orderBy: [], limit: nil, offset: nil)
                guard residentRevision.value == revision else { return nil }
                // Each full recovery inventories every kind's address in this
                // committed transaction, after observer registration. A row deleted
                // between registration and the
                // inventory is in neither address source (its delete has no values),
                // so an unresolved delete retains the conservative drop-all.
                let positions = allowSidecar ? [] : try await txn.rowStore.query(
                    table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil,
                    columns: ["id", "item_id", "vector_index", "model_id", "generation"])
                guard residentRevision.value == revision else { return nil }
                let floatRows = try await Self._committedServingRows(at: floatPositions, in: txn.rowStore)
                guard residentRevision.value == revision else { return nil }
                return (CommittedResidentSnapshot(registry: registry, vectors: vectors), positions, floatRows)
            }
            guard residentRevision.value == revision, let committed else { continue }
            for row in committed.positions {
                if case let .uuid(key)? = row["id"] { _rememberCommitPosition(key, values: row.values) }
            }
            let snapshot = committed.snapshot
            let changes = _servingChanges(by: committedChanges.prefix(queued), generations: snapshot.generations)
            if indexBuilt, queued > 0, pended == 0, !publicationOwed, !deferredIndexDirty,
               changes?.deleted.isEmpty == true, changes?.written.isEmpty == true,
               snapshot.generations.allSatisfy({ $0.value == (servingGenerations[$0.key] ?? 0) }),
               servingGenerations.allSatisfy({ $0.value == (snapshot.generations[$0.key] ?? 0) }) {
                _installGenerationSelection(snapshot.registry)
                _acknowledgeCommittedChanges(through: queued)
                return
            }
            guard let candidate = try await _buildResidentCandidate(snapshot, revision: revision, allowSidecar: allowSidecar) else { continue }
            // Test-only pause after the candidate is built, before adoption, with the
            // caller holding the publication turn. A rebuilt candidate's sidecar is
            // already written (always without allowSidecar, with it only when stale);
            // a memory-only store has none.
            if let recoveryCandidateAdoptionHold { await recoveryCandidateAdoptionHold() }
            guard residentRevision.value == revision else { continue }
            let oldWrites = await arrayStore?.sidecarWriteCount ?? 0
            guard residentRevision.value == revision else { continue }

            // No suspension from the last validation through the complete swap.
            // Candidate actors were never visible to a query or a writer.
            _adoptBinaryCandidate(candidate, registry: snapshot.registry, oldWrites: oldWrites)
            deferredLiveKeys = nil
            deferredPendingRecords = []
            deferredReplacedKeys = []
            deferredIndexDirty = false
            incrementalPublicationCount = 0
            indexBuilt = true
            if !allowSidecar || publicationOwed || !committedChanges.isEmpty {
                _invalidateRecoveredFloatLanes(changes?.deleted, generations: snapshot.generations)
            }
            installedSnapshotRevision = revision
            installedBinaryRows = snapshot.binaryRows
            installedBinaryPositions = snapshot.binaryPositions
            publicationOwed = false
            publicationError = nil
            // Models whose queued changes only wrote rows kept their lanes;
            // they take the committed row at each written serving position and
            // at each pended float notification (SPEC B-3f, B-13h).
            if let changes {
                let applied = changes.written.union(notifiedFloatPositions.prefix(pended))
                try await _applyServingFloatRows(committed.floatRows.filter { applied.contains($0.position) })
            }
            notifiedFloatPositions.removeFirst(pended)
            _acknowledgeCommittedChanges(through: queued)
            return
        }
    }
}
