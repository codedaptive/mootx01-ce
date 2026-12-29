// ShadowMutationRegistry.swift
//
// One model's `vector_generations` row as the shadow participants read and
// write it inside the boundary's transaction.

import PersistenceKit

struct ShadowMutationRegistry {
    var serving: Int64 = 0
    var shadow: Int64?
    var state: String?

    static func read(_ model: String, from rows: any RowStore) async throws -> Self {
        let found = try await rows.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(model)),
            orderBy: [], limit: 1, offset: nil)
        var registry = Self()
        if case let .int(g)? = found.first?["serving_generation"] { registry.serving = g }
        if case let .int(g)? = found.first?["shadow_generation"] { registry.shadow = g }
        if case let .text(s)? = found.first?["shadow_state"] { registry.state = s }
        return registry
    }

    func write(_ model: String, into rows: any RowStore) async throws {
        _ = try await rows.upsert(table: "vector_generations", values: [
            "model_id": .text(model), "serving_generation": .int(serving),
            "shadow_generation": shadow.map(TypedValue.int) ?? .null,
            "shadow_state": state.map(TypedValue.text) ?? .null
        ], conflictColumns: ["model_id"])
    }
}
