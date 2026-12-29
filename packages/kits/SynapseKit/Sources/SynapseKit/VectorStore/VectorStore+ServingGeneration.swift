// VectorStore+ServingGeneration.swift
// Serving and shadow generation reads and the serving predicate.

import PersistenceKit

extension VectorStore {

    // MARK: - Shadow-swap helpers

    /// Return the serving generation for `modelID`, loading from the
    /// vector_generations table if not cached. Returns 0 for models that
    /// have no registry row (never swapped — all rows are serving gen 0).
    public func servingGeneration(for modelID: String) async throws -> Int64 {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        return try await _servingGeneration(for: modelID)
    }

    /// The serving generation the `vector_generations` row for `modelID`
    /// records, read through `rows` with no cache involved: 0 when the model
    /// has no registry row. A transaction block passes its own handle so the
    /// read joins the block.
    static func _registryServingGeneration(for modelID: String, in rows: any RowStore) async throws -> Int64 {
        let found = try await rows.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        if let row = found.first, case let .int(g) = row["serving_generation"] ?? .null { return g }
        return 0
    }

    /// True when a registry read that started at `epoch` saw only committed
    /// state: no flip transaction was open at any point during the read. Only
    /// such a read may fill a cache.
    func _registryReadIsCommitted(since epoch: UInt64) -> Bool {
        registryFlipsOpen == 0 && registryFlipEpoch == epoch
    }

    func _servingGeneration(for modelID: String) async throws -> Int64 {
        if let cached = servingGenerations[modelID] { return cached }
        let epoch = registryFlipEpoch
        let rows = try await storage.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        let gen: Int64
        if let row = rows.first, case let .int(g) = row["serving_generation"] ?? .null {
            gen = g
        } else {
            gen = 0
        }
        if _registryReadIsCommitted(since: epoch) { servingGenerations[modelID] = gen }
        return gen
    }

    /// Return the active shadow generation for `modelID` if one is in flight,
    /// otherwise nil. Loads from the registry table if not cached.
    func _shadowGeneration(for modelID: String) async throws -> Int64? {
        if let cached = shadowGenerations[modelID] { return cached }
        let epoch = registryFlipEpoch
        let rows = try await storage.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first,
              case let .int(sg) = row["shadow_generation"] ?? .null,
              case let .text(state) = row["shadow_state"] ?? .null,
              state == "building" else {
            shadowGenerations.removeValue(forKey: modelID)
            return nil
        }
        if _registryReadIsCommitted(since: epoch) {
            shadowGenerations[modelID] = sg
            shadowStates[modelID] = state
        }
        return sg
    }

    /// Build a generation predicate for a table-wide query that reads from
    /// multiple model_ids (e.g. recentItemIDs and findByKeyword).
    ///
    /// Returns a predicate that accepts ONLY serving-generation rows for each
    /// known model, plus generation = 0 for any model_id not in the registry
    /// (default for pre-migration rows and never-swapped models).
    ///
    /// Loads serving generations for all registered models from the registry.
    func _servingGenPredicate() async throws -> StoragePredicate {
        let epoch = registryFlipEpoch
        let regRows = try await storage.rowStore.query(
            table: "vector_generations",
            where: .isTrue,
            orderBy: [],
            limit: nil,
            offset: nil
        )
        let generations = CommittedResidentSnapshot(registry: regRows, vectors: []).generations
        if _registryReadIsCommitted(since: epoch) {
            for (model, generation) in generations { servingGenerations[model] = generation }
        }
        return Self._servingPredicate(generations)
    }

    static func _servingPredicate(_ generations: GenerationStamp) -> StoragePredicate {
        guard !generations.isEmpty else {
            return .eq(Column(table: "vectors", name: "generation"), .int(0))
        }
        var clauses: [StoragePredicate] = [.and([
            .not(.in(Column(table: "vectors", name: "model_id"), generations.keys.sorted().map { .text($0) })),
            .eq(Column(table: "vectors", name: "generation"), .int(0))
        ])]
        for (model, generation) in generations.sorted(by: { $0.key < $1.key }) {
            clauses.append(.and([
                .eq(Column(table: "vectors", name: "model_id"), .text(model)),
                .eq(Column(table: "vectors", name: "generation"), .int(generation))
            ]))
        }
        return .or(clauses)
    }
}
