// VectorStore+ShadowGenerationQueries.swift
// Read-only shadow-generation state.

import PersistenceKit

extension VectorStore {

    /// Measured peak shadow payload bytes for the most recent (or current)
    /// shadow build for `modelID`. Returns 0 if no shadow has been started.
    /// Cumulative payload bytes, including replacements, on this handle only.
    /// Ordinary caller-transaction writes count on commit-notification receipt;
    /// shadow mutation session writes count in commit effects. Rollback and replay
    /// add nothing. Recovery and publish retain the count; a new begin resets it
    /// and abandoning a building shadow clears it. A session inheriting a building
    /// generation not counted on this handle starts that generation's count at zero.
    public func peakShadowStorageBytes(for modelID: String) -> Int64 {
        shadowPayloadBytes[modelID] ?? 0
    }

    /// The generation of the HNSW graph instance that last answered a float
    /// nearest-neighbour query for `modelID`. Returns nil if no float query has
    /// been served since this VectorStore was opened.
    ///
    /// Tests read this after publish + query to assert the swap promoted the
    /// graph to the new serving generation before the query was answered.
    public func lastServedGraphGeneration(for modelID: String) -> Int64? {
        lastServedGraphGen[modelID]
    }

    /// Every model whose registry row records a 'building' shadow, mapped to
    /// that shadow generation. Read from the `vector_generations` table, not
    /// from the in-memory caches, so a build begun by a process that has since
    /// stopped is listed after a reopen.
    ///
    /// A building shadow stays active until `publishShadowGeneration` or
    /// `abandonShadowGeneration` ends it; `reclaimSupersededGenerations` never
    /// deletes it. The re-embed job that owns a build (CorpusKit's
    /// CorpusContentEngine reindex and the CorpusKitProviders LSA and topic
    /// providers) is responsible for calling this on start and for resuming
    /// each unfinished build (writes keep routing into the shadow, and publish
    /// promotes it) or abandoning it. No owner calls it today. Until one does,
    /// a building shadow left by a stopped process stays active and writes for
    /// that model route into it; the owner's next `beginShadowGeneration` ends
    /// it by deleting those rows, and the re-embed restores the content.
    ///
    /// - Returns: Map from modelID to its building shadow generation; empty when
    ///   no shadow is building.
    public func buildingShadowGenerations() async throws -> [String: Int64] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let rows = try await storage.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "shadow_state"), .text("building")),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        var building: [String: Int64] = [:]
        for row in rows {
            if case let .text(modelID) = row["model_id"] ?? .null,
               case let .int(sg) = row["shadow_generation"] ?? .null {
                building[modelID] = sg
            }
        }
        return building
    }
}
