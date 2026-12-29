// VectorStore+ShadowMutationEffects.swift
// Shadow mutation session payloads and the post-commit application of their effects.

import Foundation
import PersistenceKit

extension VectorStore {

    // MARK: - Shadow mutation payloads and commit effects

    func _addSessionPayloads(_ batch: [VectorPayloadInput], into rows: ShadowMutationRows) async throws {
        try rows.session.enter(participant: true)
        defer { rows.session.exit() }
        for input in batch {
            try input.payload.requireFinite("addPayloads(\(input.itemID), \(input.vectorIndex))")
        }
        for input in batch {
            let registry = try await ShadowMutationRegistry.read(input.modelID, from: rows.underlying)
            let building = registry.state == "building" ? registry.shadow : nil
            let generation = building ?? registry.serving
            let epoch = building.map { rows.session.epoch(for: input.modelID, generation: $0) }
            let rowID = UUID()
            _ = try await rows.underlying.upsert(table: "vectors", values: [
                "id": .uuid(rowID), "item_id": .text(input.itemID),
                "vector_index": .int(Int64(input.vectorIndex)), "model_id": .text(input.modelID),
                "model_version": .text(input.modelVersion), "kind": .int(Int64(input.payload.kind.rawValue)),
                "dim": .int(Int64(input.payload.dim)), "payload": .blob(Data(input.payload.bytes)),
                "scale": input.payload.scale.map { .float(Double($0)) } ?? .null,
                "filed_at": .timestamp(input.filedAt), "generation": .int(generation)
            ], conflictColumns: ["item_id", "vector_index", "model_id", "generation"])
            // Fresh ids have no ordinary pending-credit entry; receipt cannot
            // count this payload before these effects, or count it twice.
            rows.session.record(.payload(model: input.modelID, generation: generation, rowID: rowID,
                                         bytes: Int64(input.payload.bytes.count), epoch: epoch))
        }
    }

    func _noteOrdinaryShadowEpoch(for model: String, generation: Int64) {
        // Ordinary credit retains its staging/receipt semantics. Remember only
        // its identity so a later session inheriting this build keeps that total.
        guard shadowEpochs[model] == nil else { return }
        shadowEpochs[model] = ShadowMutationEpoch(generation: generation, identity: shadowAdmission?.nextEpoch() ?? 0)
    }

    func _applyShadowMutationEffects(_ effects: [ShadowMutationEffect]) {
        var inherited: [UInt64: UInt64] = [:]
        for effect in effects {
            switch effect {
            case .begin(let model, let epoch):
                shadowEpochs[model] = epoch
                shadowPayloadBytes[model] = 0
                pendingShadowPayloadBytes[model] = [:]
                shadowGenerations[model] = epoch.generation
                shadowStates[model] = "building"
            case .inherit(let model, let epoch):
                if shadowEpochs[model]?.generation != epoch.generation {
                    shadowEpochs[model] = epoch
                    shadowPayloadBytes[model] = 0
                    pendingShadowPayloadBytes[model] = [:]
                }
                inherited[epoch.identity] = shadowEpochs[model]?.identity
            case .payload(let model, _, _, let bytes, let epoch):
                if let epoch {
                    if shadowEpochs[model]?.identity == (inherited[epoch] ?? epoch) {
                        shadowPayloadBytes[model, default: 0] += bytes
                    }
                } else {
                    _markPublicationOwed(for: [model])
                    residentRevision.bump()
                }
            case .publish(let model, let generation):
                servingGenerations[model] = generation
                shadowGenerations.removeValue(forKey: model)
                shadowStates[model] = "pending-reclaim"
                floatIndices.removeValue(forKey: model)
                _bumpHNSWMembership(for: model)
                hnswIndices.removeValue(forKey: model)
                _markPublicationOwed(for: [model])
                indexBuilt = false
            case .abandon(let model):
                shadowEpochs.removeValue(forKey: model)
                shadowGenerations.removeValue(forKey: model)
                shadowStates.removeValue(forKey: model)
                shadowPayloadBytes.removeValue(forKey: model)
                pendingShadowPayloadBytes.removeValue(forKey: model)
            case .clear: break
            }
        }
    }
}
