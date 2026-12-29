import Foundation
import PersistenceKit

extension VectorRepresentationClaims {
    /// Record that `consumer` produces or consumes `key`. Idempotent
    /// (upsert on the full primary key); re-claiming refreshes `claimed_at`.
    public func registerClaim(
        consumer: String, key: VectorRepresentationKey, now: Date
    ) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _registerClaim(consumer: consumer, key: key, now: now, into: storage.rowStore)
    }

    /// Register a representation claim in this Storage's shadow mutation session.
    public func registerClaim(
        consumer: String, key: VectorRepresentationKey, now: Date, into rows: any RowStore
    ) async throws {
        let rows = try _claimSessionRows(rows)
        defer { rows.session.exit() }
        try await _registerClaim(consumer: consumer, key: key, now: now, into: rows.underlying)
    }

    private func _registerClaim(
        consumer: String, key: VectorRepresentationKey, now: Date, into rows: any RowStore
    ) async throws {
        _ = try await rows.upsert(
            table: "vector_rep_claims",
            values: [
                "model_id": .text(key.modelID),
                "model_version": .text(key.modelVersion),
                "vector_index": .int(Int64(key.vectorIndex)),
                "consumer": .text(consumer),
                "claimed_at": .timestamp(now)
            ],
            conflictColumns: ["model_id", "model_version", "vector_index", "consumer"]
        )
    }

    /// Release `consumer`'s claim on `key`. No-op when not claimed.
    public func releaseClaim(consumer: String, key: VectorRepresentationKey) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _releaseClaim(consumer: consumer, key: key, into: storage.rowStore)
    }

    /// Release a representation claim in this Storage's shadow mutation session.
    public func releaseClaim(consumer: String, key: VectorRepresentationKey, into rows: any RowStore) async throws {
        let rows = try _claimSessionRows(rows)
        defer { rows.session.exit() }
        try await _releaseClaim(consumer: consumer, key: key, into: rows.underlying)
    }

    private func _claimSessionRows(_ rows: any RowStore) throws -> ShadowMutationRows {
        guard let rows = rows as? ShadowMutationRows else {
            throw SynapseKitError.invalidPayload("rows do not belong to a shadow mutation session")
        }
        try rows.session.enter(participant: true)
        guard let shadowAdmission, shadowAdmission === rows.session.controller else {
            rows.session.exit()
            try rows.session.refuseParticipant("claims and session rows belong to different Storage identities")
        }
        return rows
    }

    private func _releaseClaim(consumer: String, key: VectorRepresentationKey, into rows: any RowStore) async throws {
        _ = try await rows.delete(
            table: "vector_rep_claims",
            where: .and([
                .eq(Column(table: "vector_rep_claims", name: "model_id"), .text(key.modelID)),
                .eq(Column(table: "vector_rep_claims", name: "model_version"), .text(key.modelVersion)),
                .eq(Column(table: "vector_rep_claims", name: "vector_index"), .int(Int64(key.vectorIndex))),
                .eq(Column(table: "vector_rep_claims", name: "consumer"), .text(consumer))
            ])
        )
    }
}
