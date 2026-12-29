import PersistenceKit

extension DerivationStore {
    /// Whether the acceptance pointer for `workKeyDigest` names a result row
    /// that is gone: a discard or retraction whose delete arrived by sync.
    public func acceptanceIsDangling(workKeyDigest: String) async throws -> Bool {
        guard let pointer = try await Self.row(table: "derivation_acceptance", id: Self.acceptanceID(workKeyDigest),
                                                in: storage.rowStore),
              let resultID = Self.text(pointer, "result_id") else { return false }
        return try await Self.row(table: "derivation_results", id: resultID, in: storage.rowStore) == nil
    }
}
