import Foundation
import PersistenceKit

extension VectorRepresentationClaims {
    /// Release every claim held by `consumer` (index teardown).
    public func releaseAllClaims(consumer: String) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        _ = try await storage.rowStore.delete(
            table: "vector_rep_claims",
            where: .eq(Column(table: "vector_rep_claims", name: "consumer"), .text(consumer))
        )
    }

    /// The consumers currently claiming `key`, sorted.
    public func claimants(key: VectorRepresentationKey) async throws -> [String] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let rows = try await storage.rowStore.query(
            table: "vector_rep_claims",
            where: .and([
                .eq(Column(table: "vector_rep_claims", name: "model_id"), .text(key.modelID)),
                .eq(Column(table: "vector_rep_claims", name: "model_version"), .text(key.modelVersion)),
                .eq(Column(table: "vector_rep_claims", name: "vector_index"), .int(Int64(key.vectorIndex)))
            ]),
            orderBy: [], limit: nil, offset: nil)
        return rows.compactMap { row in
            if case let .text(consumer)? = row["consumer"] { return consumer }
            return nil
        }.sorted()
    }

    /// Every representation key `consumer` currently claims, sorted. A row
    /// whose `vector_index` is missing, not an integer, or outside
    /// 0...4294967295 names no representation key and is skipped.
    public func claims(consumer: String) async throws -> [VectorRepresentationKey] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let rows = try await storage.rowStore.query(
            table: "vector_rep_claims",
            where: .eq(Column(table: "vector_rep_claims", name: "consumer"), .text(consumer)),
            orderBy: [], limit: nil, offset: nil)
        return rows.compactMap { row -> VectorRepresentationKey? in
            guard case let .text(modelID)? = row["model_id"],
                  case let .text(modelVersion)? = row["model_version"],
                  case let .int(vectorIndex)? = row["vector_index"],
                  vectorIndex >= 0, vectorIndex <= Int64(UInt32.max) else { return nil }
            return VectorRepresentationKey(
                modelID: modelID, modelVersion: modelVersion, vectorIndex: Int(vectorIndex))
        }.sorted()
    }

    /// True when `consumer` is the SOLE claimant of `key` — the precondition
    /// for deleting the representation's rows rather than merely releasing
    /// the claim. False when unclaimed (deleting unclaimed state is a
    /// caller decision, not an ownership proof).
    public func isExclusive(consumer: String, key: VectorRepresentationKey) async throws -> Bool {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        return try await claimants(key: key) == [consumer]
    }

    /// True when no consumer claims `key` — the release-side precondition
    /// for physically deleting a shared representation's remaining rows.
    public func isUnclaimed(key: VectorRepresentationKey) async throws -> Bool {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        return try await claimants(key: key).isEmpty
    }
}
