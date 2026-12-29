import PersistenceKit

extension VectorStore {

    /// Whether `modelID` has at least one usable vector at its serving
    /// generation.
    ///
    /// Only rows at the model's serving generation count: a building shadow's
    /// rows and superseded rows do not. A row that fails to decode, in its key
    /// or its payload, does not count either. Rows are read in pages, in `id`
    /// order, up to the first usable one; the answer is never cached.
    ///
    /// - Parameter modelID: the model to look for.
    /// - Returns: true when a serving row of the model decodes.
    /// - Throws: the shadow-busy refusal every ordinary read gives while a
    ///   shadow mutation session holds the store; a storage error from a read,
    ///   unchanged.
    public func hasServingVectors(modelID: String) async throws -> Bool {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let servingGen = try await _servingGeneration(for: modelID)
        let pageRows = 256
        var offset = 0
        while true {
            let page = try await storage.rowStore.query(
                table: "vectors",
                where: .and([
                    .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                    .eq(Column(table: "vectors", name: "generation"), .int(servingGen)),
                ]),
                orderBy: [OrderClause(column: Column(table: "vectors", name: "id"), direction: .ascending)],
                limit: pageRows,
                offset: offset
            )
            if page.contains(where: {
                Self.decodableExactKey(from: $0) != nil && Self.decodePayload(from: $0) != nil
            }) { return true }
            guard page.count == pageRows else { return false }
            offset += pageRows
        }
    }
}
