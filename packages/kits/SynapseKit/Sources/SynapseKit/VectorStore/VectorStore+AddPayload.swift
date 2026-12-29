// VectorStore+AddPayload.swift
// Single typed-payload writes.

import Foundation
import IntellectusLib

extension VectorStore {

    /// Upsert a typed payload (binary, float32, or int8).
    ///
    /// This is the general write path. `addVector` is a convenience
    /// wrapper for the binary/Engram case; `writeSpanVectors` is the
    /// atomic per-item path for encoder span rows (int8).
    ///
    /// For binary payloads: writes the row to the `vectors` table AND
    /// mirrors the vector into the resident array AND updates the active
    /// DenseIndex incrementally. If the write pushes `liveBinaryCount`
    /// across the MIH threshold, the store promotes from BruteForceIndex to
    /// MIHIndex; an upsert that replaces an existing slot leaves the count
    /// unchanged. A float32 payload is written to the table, mirrored into
    /// that model's float index when the index is built, and inserted into
    /// that model's resident HNSW graph whether or not the float index is
    /// built (SPEC § 5, B-13h: graph membership follows every write); other
    /// non-binary payloads are not mirrored into either lane.
    ///
    /// The mirror applies the serving row the table holds at the position
    /// once the write has committed, read back under the write-mirror turn,
    /// not the payload this call carried: when two writes to one key commit
    /// A then B, the resident lanes serve B whichever mirror runs last (SPEC
    /// B-13h mirror order). A write that changes the kind at the position
    /// leaves nothing of the old kind serving it: a non-float row drops the
    /// model's float index and HNSW graph with a membership bump, and a
    /// non-binary row retires the position's resident binary slots (SPEC
    /// B-13h change of kind).
    ///
    /// Sidecar persistence is WRITE-BEHIND: the in-memory resident
    /// array is updated immediately but the `.vec` sidecar is marked dirty,
    /// not rewritten, on each call. Call `flush()` at a quiesce point to
    /// persist. Crash safety is preserved because the `vectors` table is the
    /// durable source — a stale sidecar is rebuilt from the table on the next
    /// open. For importing many vectors at once, prefer `addPayloads(_:)`,
    /// which bounds both sidecar writes and index builds to O(batches).
    ///
    /// Int8 payloads (the ratified symmetric per-vector quantisation,
    /// SYNAPSEKIT_SPEC §I-4a) are table-only: they never enter the resident
    /// Hamming array, a float index or an HNSW graph.
    ///
    /// Telemetry: emits `synapsekit.index.insert_latency_ms` when enabled.
    ///
    /// - Throws: `SynapseKitError.nonFiniteVector` when the payload carries a
    ///   NaN or infinite float (SPEC B-13g), before any row is written.
    public func addPayload(
        itemID: String,
        vectorIndex: UInt32,
        payload: VectorPayload,
        modelID: String,
        modelVersion: String,
        filedAt: Date
    ) async throws {
        // Finite floats only (SPEC B-13g): refuse before any row is written.
        try payload.requireFinite("addPayload(\(itemID), \(vectorIndex))")
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        localWritesInFlight += 1
        var mirrored = false
        defer { _finishLocalWrite(mirrored: mirrored) }
        let startTime = Date().timeIntervalSince1970

        let isShadowWrite = try await _upsertVectorRow(
            itemID: itemID, vectorIndex: vectorIndex, payload: payload,
            modelID: modelID, modelVersion: modelVersion, filedAt: filedAt)

        // Shadow writes: table-only. Resident structures serve the current
        // serving generation and must not be contaminated by shadow rows.
        guard !isShadowWrite else {
            let endTime = Date().timeIntervalSince1970
            Intellectus.report(.metric(
                name: "synapsekit.index.insert_latency_ms",
                value: (endTime - startTime) * 1000.0,
                tags: ["kit": "SynapseKit", "shadow": "true"],
                ts: endTime
            ))
            mirrored = true
            return
        }
        // The row is committed: a float write records the change to the
        // model's serving float rows before any suspension, so a rebuild, load
        // or exact float-index build that read the table before this commit
        // abandons its install (SPEC B-13h install guard). A graph installed
        // before this point receives the row through the mirror.
        if payload.kind == .float32 { _bumpHNSWMembership(for: modelID) }
        try await _runWriteMirrorInterleave(at: .committed)

        // Mirror the committed row into the resident lanes. The mirror reads
        // the row back under the write-mirror turn rather than taking
        // `payload`, so two writes to this key whose mirrors run out of commit
        // order both leave the row the table holds (SPEC B-13h mirror order),
        // and a write that changed the kind at the key retires the old kind's
        // resident entry (change of kind).
        try await _mirrorCommittedRow(itemID: itemID, vectorIndex: vectorIndex, modelID: modelID)

        let endTime = Date().timeIntervalSince1970
        Intellectus.report(.metric(
            name: "synapsekit.index.insert_latency_ms",
            value: (endTime - startTime) * 1000.0,
            tags: ["kit": "SynapseKit", "model_id": modelID],
            ts: endTime
        ))
        mirrored = true
    }
}
