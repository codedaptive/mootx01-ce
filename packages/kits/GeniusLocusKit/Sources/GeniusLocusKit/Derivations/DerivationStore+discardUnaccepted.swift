import PersistenceKit

extension DerivationStore {
    /// Removes a staged result and its parts when nothing accepted or filed
    /// it: no acceptance pointer names it and no fact carries it. Fact
    /// publication calls it after every attempt, so a declined, refused,
    /// failed, stale or out-selected publication leaves no staged result; a
    /// result some acceptance or fact names is kept. Results and parts are
    /// sync-transferred, so the delete reaches peers too; a peer whose
    /// acceptance pointed at the result restores its best surviving result
    /// (`GeniusLocusKit.restoreBestSurvivor`), and `commit` treats a pointer
    /// left with no survivor as empty. Returns whether it removed the result.
    @discardableResult
    public func discardUnaccepted(resultID: String) async throws -> Bool {
        try discardFault?(resultID)
        return try await storage.transaction(isolation: .serializable) { transaction in
            let rows = transaction.rowStore
            guard try await rows.count(table: "derivation_acceptance",
                    where: Self.equals("derivation_acceptance", "result_id", resultID)) == 0,
                  try await rows.count(table: "kg_facts",
                    where: Self.equals("kg_facts", "derivation_result_id", resultID)) == 0 else { return false }
            _ = try await rows.delete(table: "derivation_result_parts",
                where: Self.equals("derivation_result_parts", "result_id", resultID))
            return try await rows.delete(table: "derivation_results",
                where: Self.equals("derivation_results", "id", resultID)) > 0
        }
    }
}
