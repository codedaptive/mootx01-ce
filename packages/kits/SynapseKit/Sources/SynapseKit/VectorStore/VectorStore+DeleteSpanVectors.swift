// VectorStore+DeleteSpanVectors.swift
// Deleting one item's encoder span rows.

import PersistenceKit

extension VectorStore {

    // MARK: - Delete

    /// Remove every span row of `(itemID, modelID)` across all generations.
    /// Used when a drawer is expunged; a content edit goes through
    /// `writeSpanVectors` instead, which replaces rather than deletes.
    public func deleteSpanVectors(itemID: String, modelID: String) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        _ = try await storage.rowStore.delete(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
                .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                .eq(Column(table: "vectors", name: "kind"), .int(Int64(VectorKind.int8.rawValue))),
            ])
        )
        residentRevision.bump()
    }
}
