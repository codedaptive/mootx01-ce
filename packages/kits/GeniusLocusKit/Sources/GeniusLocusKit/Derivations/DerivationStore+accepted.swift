import PersistenceKit

extension DerivationStore {
    public func result(id: String) async throws -> DerivationResult? {
        try await Self.readResult(id: id, in: storage.rowStore)
    }

    public func accepted(workKey: WorkKey) async throws -> DerivationResult? {
        try await acceptedWithQualityRank(workKey: workKey)?.result
    }

    /// The result this device's acceptance pointer names for `workKey`, with
    /// the pointer's `quality_rank`: the rank this device accepted it at,
    /// device-local and never synced. Nil when no pointer exists or the result
    /// it names is gone; throws `invalid` when the pointer does not match the
    /// result it names (as `accepted`). A pointer with no readable rank reads
    /// as rank 0.
    public func acceptedWithQualityRank(workKey: WorkKey) async throws -> (result: DerivationResult, qualityRank: Int64)? {
        let workDigest = try workKey.digest()
        guard let pointer = try await Self.row(table: "derivation_acceptance", id: Self.acceptanceID(workDigest), in: storage.rowStore),
              let resultID = Self.text(pointer, "result_id"),
              let result = try await result(id: resultID) else { return nil }
        guard result.workKey == workKey, Self.text(pointer, "result_digest") == result.resultDigest,
              Self.text(pointer, "source_revision_digest") == (try workKey.sourceRevision.digest()) else {
            throw DerivationStoreError.invalid("accepted pointer mismatch")
        }
        return (result, Self.integer(pointer, "quality_rank") ?? 0)
    }
}
