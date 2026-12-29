import Foundation
import PersistenceKit

extension DerivationStore {
    public func stage(_ result: DerivationResult) async throws {
        guard try result.validatesIdentity() else { throw DerivationStoreError.invalid("result identity") }
        let envelope = try DerivationIdentity.canonicalData(result)
        let values: [String: TypedValue] = [
            "id": .text(result.resultID), "result_digest": .text(result.resultDigest),
            "work_key_digest": .text(try result.workKey.digest()), "source_id": .text(result.workKey.sourceRevision.sourceID),
            "task_id": .text(result.workKey.taskID), "quality_profile_id": .text(result.qualityProfileID),
            "outcome": .text(result.outcome.rawValue), "created_at": .int(result.createdAt), "envelope": .blob(envelope)
        ]
        try await storage.transaction(isolation: .serializable) { transaction in
            let rows = transaction.rowStore
            if let existing = try await Self.row(table: "derivation_results", id: result.resultID, in: rows) {
                guard Self.blob(existing, "envelope") == envelope else { throw DerivationStoreError.collision(result.resultID) }
                return
            }
            _ = try await rows.insert(table: "derivation_results", values: values)
        }
    }

    public func stagePart(_ part: DerivationResultPart) async throws {
        guard part.partIndex >= 0, !part.artifactID.isEmpty, UUID(uuidString: part.resultID) != nil,
              part.digest == DerivationIdentity.rawDigest(part.bytes) else {
            throw DerivationStoreError.invalid("result part identity")
        }
        let id = try Self.partID(part)
        let values: [String: TypedValue] = ["id": .text(id), "result_id": .text(part.resultID),
            "artifact_id": .text(part.artifactID), "part_index": .int(Int64(part.partIndex)),
            "digest": .text(part.digest), "payload": .blob(part.bytes)]
        try await storage.transaction(isolation: .serializable) { transaction in
            let rows = transaction.rowStore
            if let existing = try await Self.row(table: "derivation_result_parts", id: id, in: rows) {
                guard Self.text(existing, "digest") == part.digest, Self.blob(existing, "payload") == part.bytes else {
                    throw DerivationStoreError.collision(id)
                }
                return
            }
            _ = try await rows.insert(table: "derivation_result_parts", values: values)
        }
    }
}
