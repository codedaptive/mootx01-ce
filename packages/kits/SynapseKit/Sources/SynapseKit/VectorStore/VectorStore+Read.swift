// VectorStore+Read.swift
// Point reads of stored vectors and payloads.

import EngramLib
import PersistenceKit

extension VectorStore {

    // MARK: - Read (binary convenience path)

    /// Fetch the Engram stored under (itemID, modelID) at vectorIndex 0 at
    /// the model's serving generation, or nil if no row exists there.
    public func getVector(
        itemID: String,
        modelID: String
    ) async throws -> Engram? {
        guard let payload = try await getPayload(
            itemID: itemID,
            vectorIndex: 0,
            modelID: modelID
        ) else { return nil }
        return try payload.asEngram()
    }

    /// Fetch the VectorPayload stored under (itemID, vectorIndex, modelID)
    /// at the model's serving generation, or nil if no row exists there.
    public func getPayload(
        itemID: String,
        vectorIndex: UInt32,
        modelID: String
    ) async throws -> VectorPayload? {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        // Filter to serving generation so shadow rows are never surfaced.
        let servingGen = try await _servingGeneration(for: modelID)
        let predicate = StoragePredicate.and([
            .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
            .eq(Column(table: "vectors", name: "vector_index"), .int(Int64(vectorIndex))),
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
            .eq(Column(table: "vectors", name: "generation"), .int(servingGen))
        ])
        let rows = try await storage.rowStore.query(
            table: "vectors",
            where: predicate,
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first else { return nil }
        return Self.decodePayload(from: row)
    }

    /// Upper bound on ids per `IN (...)` clause of `vectors(forItemIDs:)`.
    /// The row store builds an `IN` list as one expression per id and SQLite
    /// caps expression-tree depth at 1000; 900 leaves headroom for the
    /// surrounding predicate. The same bound the span reader uses
    /// (`spanQueryIDChunk`), so a recall pool of up to 900 ids is one
    /// statement.
    static let payloadQueryIDChunk = 900
}
