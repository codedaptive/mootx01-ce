// VectorStore+ShadowParticipants.swift
// The shadow participants that run inside `withShadowMutationTransaction`.

import PersistenceKit

extension VectorStore {

    /// Allocate unpaired shadow generations through this boundary's rows. Cache
    /// routing and byte epochs change only after the transaction commits.
    @discardableResult
    public func beginShadowGeneration(modelIDs: [String], into rows: any RowStore) async throws -> [String: Int64] {
        let rows = try _sessionRows(rows)
        defer { rows.session.exit() }
        var result: [String: Int64] = [:]
        for model in modelIDs {
            var registry = try await ShadowMutationRegistry.read(model, from: rows.underlying)
            if registry.state == "building", let stale = registry.shadow, stale != registry.serving {
                _ = try await Self._deleteShadowRows(model, generation: stale, from: rows.underlying)
            }
            let generation = max(registry.serving, registry.shadow ?? registry.serving) + 1
            registry.shadow = generation
            registry.state = "building"
            try await registry.write(model, into: rows.underlying)
            rows.session.record(.begin(model, ShadowMutationEpoch(
                generation: generation, identity: rows.session.controller.nextEpoch())))
            result[model] = generation
        }
        return result
    }

    /// Flip building registry rows and delete retired graph rows in the caller's
    /// transaction. Resident publication and graph rebuild are post-commit duties.
    public func publishShadowRegistry(modelIDs: [String], into rows: any RowStore) async throws {
        let rows = try _sessionRows(rows)
        defer { rows.session.exit() }
        for model in modelIDs {
            var registry = try await ShadowMutationRegistry.read(model, from: rows.underlying)
            guard registry.state == "building", let generation = registry.shadow else { continue }
            registry.serving = generation
            registry.shadow = nil
            registry.state = "pending-reclaim"
            try await registry.write(model, into: rows.underlying)
            _ = try await rows.underlying.delete(table: "hnsw_graph", where: .and([
                .eq(Column(table: "hnsw_graph", name: "model_id"), .text(model)),
                .not(.eq(Column(table: "hnsw_graph", name: "generation"), .int(generation)))
            ]))
            rows.session.record(.publish(model, generation))
        }
    }

    /// Delete only the expected building generation, never serving rows. The
    /// registry and cumulative bytes remain unchanged; stale ownership refuses.
    @discardableResult
    public func clearOwnedShadowGeneration(
        modelID: String, expectedGeneration: Int64, into rows: any RowStore
    ) async throws -> Int {
        let rows = try _sessionRows(rows)
        defer { rows.session.exit() }
        let registry = try await ShadowMutationRegistry.read(modelID, from: rows.underlying)
        guard registry.state == "building", registry.shadow == expectedGeneration,
              expectedGeneration != registry.serving else {
            throw SynapseKitError.invalidPayload("expected generation is not the owned building shadow")
        }
        let deleted = try await Self._deleteShadowRows(modelID, generation: expectedGeneration, from: rows.underlying)
        rows.session.record(.clear(modelID))
        return deleted
    }

    /// Abandon building shadows through the session's rows, retaining their
    /// allocated numbers and retiring local byte accounting only on commit.
    @discardableResult
    public func abandonShadowGeneration(modelIDs: [String], into rows: any RowStore) async throws -> [String: Int] {
        let rows = try _sessionRows(rows)
        defer { rows.session.exit() }
        var result: [String: Int] = [:]
        for model in modelIDs {
            var registry = try await ShadowMutationRegistry.read(model, from: rows.underlying)
            guard registry.state == "building", let generation = registry.shadow,
                  generation != registry.serving else { continue }
            let deleted = try await Self._deleteShadowRows(model, generation: generation, from: rows.underlying)
            registry.state = "abandoned"
            try await registry.write(model, into: rows.underlying)
            rows.session.record(.abandon(model))
            if deleted > 0 { result[model] = deleted }
        }
        return result
    }

    private static func _deleteShadowRows(_ model: String, generation: Int64, from rows: any RowStore) async throws -> Int {
        let deleted = try await rows.delete(table: "vectors", where: .and([
            .eq(Column(table: "vectors", name: "model_id"), .text(model)),
            .eq(Column(table: "vectors", name: "generation"), .int(generation))
        ]))
        _ = try await rows.delete(table: "hnsw_graph", where: .and([
            .eq(Column(table: "hnsw_graph", name: "model_id"), .text(model)),
            .eq(Column(table: "hnsw_graph", name: "generation"), .int(generation))
        ]))
        return deleted
    }
}
