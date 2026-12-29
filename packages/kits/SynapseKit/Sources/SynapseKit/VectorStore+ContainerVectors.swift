import Foundation
import PersistenceKit

extension VectorStore {
    public static func containerModelID(spanModelID: String, spanGeneration: Int64,
                                        revision: String) -> String {
        "\(spanModelID):container:g\(spanGeneration):\(revision)"
    }

    /// Persists one centroid under its node id as the one-element case of
    /// `writeContainerVectors`. A write refused for a span generation change
    /// (`.generationChanged`) writes no row; resident bookkeeping can throw
    /// after the row commits. The model
    /// namespace pins the span serving generation and prevents an old centroid
    /// from matching a newly published span encoder generation.
    public func upsertContainerVector(nodeID: String, spanModelID: String,
                                      spanGeneration: Int64, revision: String, modelVersion: String,
                                      coefficients: [Float], now: Date) async throws {
        guard !coefficients.isEmpty else { throw ContainerVectorError.invalidVector }
        try VectorPayload.requireFinite(coefficients, "upsertContainerVector(\(nodeID))")
        try await writeContainerVectors([.upsert(nodeID: nodeID, spanModelID: spanModelID,
            spanGeneration: spanGeneration, revision: revision, modelVersion: modelVersion,
            coefficients: coefficients)], now: now)
    }

    /// Apply a batch of container-vector writes in ONE storage transaction,
    /// so a caller that publishes many containers at once (the centroid fold
    /// of one span-encode batch) pays one commit and one WAL autocheckpoint
    /// check instead of one per container. The writes apply in order.
    /// `upsertContainerVector` is the one-element upsert case of this batch;
    /// each delete has the effect of `deleteContainerVector`. The resident
    /// bookkeeping of the deletes, and of the upserts' change of kind (SPEC
    /// B-13h), runs after the commit and can throw after the rows are
    /// committed. A failure inside the
    /// transaction rolls every row back. The final serving-generation check
    /// runs inside the transaction, against the registry row read through the
    /// transaction's own handle rather than this store's cache, so a
    /// `.generationChanged` thrown there rolls every row back too.
    ///
    /// - Throws: `ContainerVectorError.invalidVector` for an empty upsert,
    ///   `SynapseKitError.nonFiniteVector` for an upsert holding a NaN or
    ///   infinite coefficient (SPEC B-13g), and `.generationChanged` when an
    ///   upsert's span generation is not (or stops being) the serving one;
    ///   in every case no row is written. Storage errors propagate.
    public func writeContainerVectors(_ writes: [ContainerVectorWrite], now: Date) async throws {
        guard !writes.isEmpty else { return }
        // Every (span model, generation) the upserts publish under, checked
        // against the serving generation before the transaction and again
        // inside it, after the writes.
        var published: Set<[String]> = []
        for write in writes {
            guard case .upsert(let nodeID, let spanModelID, let spanGeneration, _, _, let coefficients) = write else { continue }
            guard !coefficients.isEmpty else { throw ContainerVectorError.invalidVector }
            try VectorPayload.requireFinite(coefficients, "writeContainerVectors(\(nodeID))")
            published.insert([spanModelID, String(spanGeneration)])
        }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        for pair in published where try await String(_servingGeneration(for: pair[0])) != pair[1] {
            throw ContainerVectorError.generationChanged
        }
        let deletes = writes.compactMap { write -> (String, String)? in
            guard case .delete(let nodeID, let spanModelID, let spanGeneration, let revision) = write else { return nil }
            return (nodeID, Self.containerModelID(spanModelID: spanModelID, spanGeneration: spanGeneration, revision: revision))
        }
        // The batch's deletes take no delete credit: record row addresses before
        // the transaction. An upsert's notification carries its own values.
        if !deletes.isEmpty { try await _recordCommitAddressesIfObserving() }
        // As `deleteVector`: publish an in-flight deferred burst first so the
        // resident index holds every appended vector before anything is tombstoned.
        if !deletes.isEmpty { try await _publishDeferredIfDirty() }
        // One transaction block: another task's write waits for it to end
        // instead of joining it, and every write goes through the block's own
        // handle, so the block is atomic on every backend (PERSISTENCEKIT_SPEC B-2a).
        //
        // The block returns the serving positions its upserts wrote: a
        // container row replaces any binary or float row at its key, so those
        // positions leave the resident lanes after the commit (SPEC B-13h
        // change of kind).
        let upserted = try await storage.transaction { [published, residentRevision] txn -> [VKLogicalPos] in
            var upserted: [VKLogicalPos] = []
            for write in writes {
                switch write {
                case .upsert(let nodeID, let spanModelID, let spanGeneration, let revision, let modelVersion, let coefficients):
                    let raw = VectorPayload(floats: coefficients)
                    let modelID = Self.containerModelID(spanModelID: spanModelID, spanGeneration: spanGeneration, revision: revision)
                    let isShadow = try await self._upsertVectorRow(itemID: nodeID, vectorIndex: 0,
                        payload: VectorPayload(kind: .container, dim: raw.dim, bytes: raw.bytes),
                        modelID: modelID, modelVersion: modelVersion, filedAt: now, into: txn.rowStore)
                    if !isShadow { upserted.append(VKLogicalPos(itemID: nodeID, vectorIndex: 0, modelID: modelID)) }
                case .delete(let nodeID, let spanModelID, let spanGeneration, let revision):
                    _ = try await txn.rowStore.delete(table: "vectors", where: Self._rowPredicate(itemID: nodeID, vectorIndex: 0,
                        modelID: Self.containerModelID(spanModelID: spanModelID, spanGeneration: spanGeneration, revision: revision)))
                    residentRevision.bump()
                }
            }
            // A publish that retired a span generation after the check above
            // (in this process or another) is visible here: the registry row
            // is read through the block's handle, not this store's cache, and
            // a refusal rolls back every write the block made.
            for pair in published
            where try await String(Self._registryServingGeneration(for: pair[0], in: txn.rowStore)) != pair[1] {
                throw ContainerVectorError.generationChanged
            }
            return upserted
        }
        residentRevision.bump()
        for (nodeID, modelID) in deletes { try await _forgetResident(itemID: nodeID, vectorIndex: 0, modelID: modelID) }
        try await _retireBinaryPositions(upserted)
        for modelID in Set(upserted.map(\.modelID)) {
            floatIndices.removeValue(forKey: modelID)
            _invalidateHNSWLane(for: modelID)
        }
    }

    public func deleteContainerVector(nodeID: String, spanModelID: String,
                                      spanGeneration: Int64, revision: String) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await deleteVector(itemID: nodeID, modelID: Self.containerModelID(
            spanModelID: spanModelID, spanGeneration: spanGeneration, revision: revision))
    }
}
