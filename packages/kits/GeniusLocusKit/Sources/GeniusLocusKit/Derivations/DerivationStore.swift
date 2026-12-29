import Foundation
import FactExtractionKit
import PersistenceKit

public actor DerivationStore {
    /// Version 2 adds `derivation_results.quality_rank`: the rank this
    /// device's own acceptance gave the result (`commit` writes it for an
    /// accepted or a retained result; NULL for a row this device never
    /// ranked). It is policy-local, so the sync declaration excludes it
    /// (`DerivationTransferTables`): a peer's rank never arrives, and this
    /// device's never leaves. An existing estate gains the column through
    /// the 1.15 → 1.16 format capsule (`mootx01 upgrade`); the v1 → v2 step
    /// is idempotent.
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "GeniusLocusKitDerivations", version: 2, tables: [
            TableDeclaration(name: "derivation_results", columns: [
                .text("id"), .text("result_digest"), .text("work_key_digest"), .text("source_id"),
                .text("task_id"), .text("quality_profile_id"), .text("outcome"), .int("created_at"), .blob("envelope"),
                .int("quality_rank", nullable: true)
            ], primaryKey: ["id"]),
            TableDeclaration(name: "derivation_result_parts", columns: [
                .text("id"), .text("result_id"), .text("artifact_id"), .int("part_index"), .text("digest"), .blob("payload")
            ], primaryKey: ["id"], uniqueConstraints: [["result_id", "artifact_id", "part_index"]]),
            // This is local acceptance state, never a producer-selected or synced pointer.
            TableDeclaration(name: "derivation_acceptance", columns: [
                .text("id"), .text("work_key_digest"), .text("result_id"), .text("result_digest"),
                .text("source_revision_digest"), .int("quality_rank"), .text("outcome")
            ], primaryKey: ["id"], uniqueConstraints: [["work_key_digest"]])
        ], indices: [
            IndexDeclaration(name: "idx_derivation_results_source", table: "derivation_results", columns: ["source_id", "task_id"]),
            IndexDeclaration(name: "idx_derivation_results_work", table: "derivation_results", columns: ["work_key_digest"]),
            IndexDeclaration(name: "idx_derivation_parts_result", table: "derivation_result_parts", columns: ["result_id", "artifact_id"])
        ], migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "derivation_results", column: .int("quality_rank", nullable: true))
            ])
        ])
    let storage: any Storage
    /// Test seam: runs before every discard and fails it by throwing. Nil in
    /// the product.
    var discardFault: (@Sendable (String) throws -> Void)?
    public init(storage: any Storage) { self.storage = storage }

    /// Installs the discard test seam (`discardFault`).
    func setDiscardFault(_ fault: (@Sendable (String) throws -> Void)?) { discardFault = fault }

    static func partialFactRank(_ result: DerivationResult, bytes: Data) throws -> (Int, Int, String) {
        guard let payload = try JSONSerialization.jsonObject(with: bytes) as? [String: Any],
              let facts = payload["facts"] as? [Any] else { throw DerivationStoreError.invalid("invalid accepted partial facts") }
        let covered = result.coverage.coveredRangesByShape.values.reduce(0) { sum, ranges in
            var end = 0, total = 0
            for range in ranges.sorted(by: { $0.start == $1.start ? $0.end < $1.end : $0.start < $1.start }) {
                total += max(0, range.end - max(range.start, end)); end = max(end, range.end)
            }
            return sum + total
        }
        return (facts.count, covered, result.resultDigest)
    }

    static func sourceDisposition(_ result: DerivationResult, _ source: DerivationSourceSnapshot) -> DerivationDisposition? {
        guard source.eligible, source.authorized else { return .refused }
        guard source.revision == result.workKey.sourceRevision,
              source.revision.contentDigest == DerivationIdentity.contentDigest(source.text) else { return .stale }
        return nil
    }

    /// The stored result `id` read through `rows` (a transaction's row store
    /// included); nil when no row has that id. Internal so the qualification
    /// proof reads receipts inside the publisher's guarded transaction.
    static func readResult(id: String, in rows: any RowStore) async throws -> DerivationResult? {
        guard let row = try await row(table: "derivation_results", id: id, in: rows) else { return nil }
        guard let bytes = blob(row, "envelope") else { throw DerivationStoreError.invalid("missing result envelope") }
        let result = try ReceivedJSON.decode(DerivationResult.self, from: bytes)
        guard try result.validatesIdentity(), result.resultID == id, text(row, "result_digest") == result.resultDigest else {
            throw DerivationStoreError.invalid("stored result identity mismatch")
        }
        return result
    }
    static func row(table: String, id: String, in rows: any RowStore) async throws -> StorageRow? {
        try await rows.query(table: table, where: equals(table, "id", id), orderBy: [], limit: 1, offset: nil).first
    }
    static func equals(_ table: String, _ column: String, _ value: String) -> StoragePredicate {
        .eq(Column(table: table, name: column), .text(value))
    }
    static func text(_ row: StorageRow, _ key: String) -> String? { if case let .text(value)? = row[key] { value } else { nil } }
    static func integer(_ row: StorageRow, _ key: String) -> Int64? { if case let .int(value)? = row[key] { value } else { nil } }
    static func blob(_ row: StorageRow, _ key: String) -> Data? { if case let .blob(value)? = row[key] { value } else { nil } }
    static func acceptanceID(_ workDigest: String) throws -> String {
        try DerivationIdentity.resultID(digest: DerivationIdentity.digest(namespace: "moot.derivation-acceptance.v1", canonicalData: Data(workDigest.utf8)))
    }
    static func partID(_ part: DerivationResultPart) throws -> String {
        struct Identity: Encodable { let resultId: String; let artifactId: String; let partIndex: Int }
        let bytes = try DerivationIdentity.canonicalData(Identity(resultId: part.resultID, artifactId: part.artifactID, partIndex: part.partIndex))
        return try DerivationIdentity.resultID(digest: DerivationIdentity.digest(namespace: "moot.derivation-part.v1", canonicalData: bytes))
    }
}
