// VectorStore+AddVectors.swift
// Binary vector writes.

import EngramLib
import Foundation
import IntellectusLib

extension VectorStore {

    // MARK: - Write

    /// Upsert a binary (Engram) vector.
    ///
    /// Inserts or replaces the row at (itemID, vectorIndex=0, modelID).
    /// For the common single-vector case; multi-vector callers use
    /// addPayload(itemID:vectorIndex:payload:modelID:modelVersion:filedAt:).
    ///
    /// Keeps the resident hot-path array in sync with the table write.
    ///
    /// Telemetry: emits `synapsekit.index.insert_latency_ms` when enabled.
    public func addVector(
        itemID: String,
        engram: Engram,
        modelID: String,
        modelVersion: String,
        filedAt: Date
    ) async throws {
        let payload = VectorPayload(engram: engram)
        try await addPayload(
            itemID: itemID,
            vectorIndex: 0,
            payload: payload,
            modelID: modelID,
            modelVersion: modelVersion,
            filedAt: filedAt
        )
    }

    /// Upsert a batch of binary (Engram) vectors in one call.
    ///
    /// Writes the same `vectors` rows, at the same keys, as calling
    /// `addVector` once per element (vectorIndex 0, upsert on
    /// (itemID, vectorIndex, modelID, generation)); the resident array and
    /// both indexes are updated once for the whole batch instead of once per
    /// element, so the per-write fixed costs (index coherence check, live-key
    /// lookup, resident-array append, index snapshot swap) are paid once.
    /// Within a batch a repeated itemID keeps the LAST engram, as the
    /// sequential calls would.
    ///
    /// Shadow-generation rows land in the table only, exactly as `addPayload`.
    /// A batch with a serving row drops `modelID`'s float lane, with its
    /// membership bump, so no float an engram replaced keeps serving the key
    /// (SPEC B-13h change of kind).
    /// Telemetry: emits `synapsekit.index.batch_insert_latency_ms` when enabled.
    ///
    /// - Parameters:
    ///   - items: (itemID, engram) pairs. Empty is a no-op.
    ///   - modelID: the embedding model id shared by every element.
    ///   - modelVersion: the model version shared by every element.
    ///   - filedAt: the filing time shared by every element.
    public func addVectors(
        _ items: [(itemID: String, engram: Engram)],
        modelID: String,
        modelVersion: String,
        filedAt: Date
    ) async throws {
        guard !items.isEmpty else { return }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        localWritesInFlight += 1
        var mirrored = false
        defer { _finishLocalWrite(mirrored: mirrored) }
        let startTime = Date().timeIntervalSince1970

        var resident: [(key: VectorRecordKey, bytes: [UInt8])] = []
        resident.reserveCapacity(items.count)
        for item in items {
            let payload = VectorPayload(engram: item.engram)
            let isShadow = try await _upsertVectorRow(
                itemID: item.itemID, vectorIndex: 0, payload: payload,
                modelID: modelID, modelVersion: modelVersion, filedAt: filedAt)
            // Shadow rows are table-only; resident structures serve the
            // serving generation.
            if isShadow { continue }
            resident.append((
                key: VectorRecordKey(
                    itemID: item.itemID, vectorIndex: 0,
                    modelID: modelID, modelVersion: modelVersion),
                bytes: payload.bytes))
        }
        if !resident.isEmpty {
            let mirrorRevision = residentRevision.value
            try await _ensureIndexBuilt()
            await _acquirePublicationTurn()
            defer { _releasePublicationTurn() }
            _drainParkedReceipts()
            if residentRevision.value == mirrorRevision {
                try await _mirrorBinaryWriteBehind(resident)
                // A binary replacement removes the model's old float lane.
                floatIndices.removeValue(forKey: modelID)
                _invalidateHNSWLane(for: modelID)
            }
            _drainParkedReceipts()
            if residentRevision.value != mirrorRevision {
                _markPublicationOwed()
                try await _recoverResidentState()
            }
        }

        let endTime = Date().timeIntervalSince1970
        Intellectus.report(.metric(
            name: "synapsekit.index.batch_insert_latency_ms",
            value: (endTime - startTime) * 1000.0,
            tags: ["kit": "SynapseKit", "batch_size": "\(items.count)"],
            ts: endTime
        ))
        mirrored = true
    }
}
