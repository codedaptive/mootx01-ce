import CorpusKit
import CorpusKitWholeRecordDense
import Foundation
import LocusKit
import PersistenceKit
import SynapseKit

extension GeniusLocusKit {
    /// Discover the stored-signal capabilities without loading or
    /// querying a model. Availability here describes a registered, published
    /// producer; a particular query can still report missing rows or vocabulary.
    public func signalCapabilities(_ handle: EstateHandle) async throws -> [SignalCapability] {
        try requireMounted(handle, verb: "signalCapabilities")
        _ = try estate(for: handle)
        let generations = await corpusKits[handle]?.providerGenerations() ?? []
        var capabilities = RIRepresentation.allCases.compactMap { profile -> SignalCapability? in
            let generation = generations.first { $0.modelID == profile.modelID }?.basisDigest
            // The established default remains discoverable when absent. Optional
            // profiles appear only when explicitly registered; this never loads one.
            guard profile == .fp32_2048 || generation != nil else { return nil }
            let available = generation.map { !$0.isEmpty } ?? false
            return SignalCapability(kind: .dense,
                                    model: profile == .fp32_2048 ? "ri" : profile.modelID,
                                    resolvedModelID: profile.modelID,
                                    supportedScopes: ["estate"], resultKind: "sources",
                                    availability: available ? "available" : "missing",
                                    reason: available ? nil : "no_published_provider")
        }
        if let corpus = corpusKits[handle] {
            let resources = await corpus.scopedLSAResources()
            let rows = try await resources.storage.rowStore.query(table: "vector_generations",
                where: nil, orderBy: [], limit: nil, offset: nil)
            let modelIDs = rows.compactMap { row -> String? in
                guard case .text(let model)? = row["model_id"], model.hasPrefix("lsa-v1/"),
                      case .int(let epoch)? = row["serving_generation"], epoch > 0 else { return nil }
                return model
            }.sorted()
            let topicIDs = rows.compactMap { row -> String? in
                guard case .text(let model)? = row["model_id"], model.hasPrefix("nmf-v1/"),
                      case .int(let epoch)? = row["serving_generation"], epoch > 0 else { return nil }
                return model
            }.sorted()
            capabilities += topicIDs.map { model in
                SignalCapability(kind: .topic, model: "nmf", resolvedModelID: model,
                    supportedScopes: ["room"], resultKind: "containers", availability: "available")
            }
            capabilities += modelIDs.map { model in
                SignalCapability(kind: .dense, model: "lsa", resolvedModelID: model,
                    supportedScopes: ["wing", "estate"], resultKind: "sources", availability: "available")
            }
        }
        if let source = spanRerankSources[handle] {
            capabilities.append(SignalCapability(kind: .dense, model: "arctic",
                resolvedModelID: source.encoder.modelID, supportedScopes: ["estate"],
                resultKind: "sources", availability: "available"))
            capabilities.append(SignalCapability(kind: .centroid, model: "arctic",
                resolvedModelID: source.encoder.modelID, supportedScopes: ["estate"],
                resultKind: "containers", availability: "available"))
        }
        return capabilities
    }
}
