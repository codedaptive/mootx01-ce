// CorpusContentEngine+ReconcileProviders.swift
// Reconciles the configured providers with the estate on open.
import Foundation
import PersistenceKit
import SynapseKit

extension CorpusContentEngine {
    /// Release retired providers and queue any change. This never writes the provider
    /// attestation: the provider-train duty writes it when its work commits, as reindex does.
    public func reconcileConfiguredProviders(now: Date) async throws {
        // I-25 is independent of provider changes: a foreign consumer may
        // release a tombstone's last claim without changing our generation.
        try await releaseRetainedSharedRows()
        let existing = Set(try await claims.claims(consumer: Self.claimsConsumer))
        let desired = try await desiredClaims(existing: existing)
        let token = providerGenerationToken()
        if try await providerConfigurationStore.generationToken() == token, existing == desired {
            return
        }
        try await deleteRetiredProviders(releasing: existing.subtracting(desired))
        try await CorpusProviderTrainDuty(queue: contentQueue(forTraining: true)).enqueue(token: token, now: now)
    }

    private func releaseRetiredClaims(_ stale: Set<VectorRepresentationKey>) async throws -> Set<String> {
        var retiredProviders: Set<String> = []
        for key in stale.sorted() {
            if key.modelID == "lsa-v1" || ["lsa-v1/", "ppmi-v1/", "nmf-v1/"].contains(where: { key.modelID.hasPrefix($0) }) { continue }
            let otherClaimants = try await claims.claimants(key: key)
                .filter { $0 != Self.claimsConsumer }
            try await claims.releaseClaim(consumer: Self.claimsConsumer, key: key)
            if otherClaimants.isEmpty {
                let exact: Set<VectorExactKey>
                do {
                    exact = try await vectorStore.vectorKeys(
                        modelID: key.modelID, vectorIndex: key.vectorIndex,
                        modelVersion: key.modelVersion, in: storage.rowStore)
                } catch let error as SynapseKitError {
                    throw StorageError.backendUnavailable(reason: "\(error)")
                }
                try await vectorStore.deleteVectors(keys: exact.sorted())
            }
            retiredProviders.insert("\(key.modelID)\u{1F}\(key.modelVersion)")
        }

        return retiredProviders
    }

    private func deleteRetiredProviders(releasing stale: Set<VectorRepresentationKey>) async throws {
        var retiredProviders = try await releaseRetiredClaims(stale)
        // Also find generations left without claims by an interrupted cleanup.
        let desiredProviders = Set(slots.map {
            "\($0.provider.modelID)\u{1F}\($0.provider.modelVersion)"
        })
        for table in ["corpus_provider_basis", "corpus_provider_counts"] {
            let persisted = try await storage.rowStore.query(
                table: table, where: .isTrue, orderBy: [], limit: nil, offset: nil,
                columns: ["model_id", "model_version"])
            for row in persisted {
                guard case let .text(modelID)? = row["model_id"],
                      case let .text(modelVersion)? = row["model_version"] else { continue }
                if modelID == "lsa-v1" || ["lsa-v1/", "ppmi-v1/", "nmf-v1/"].contains(where: { modelID.hasPrefix($0) }) { continue }
                let encoded = "\(modelID)\u{1F}\(modelVersion)"
                if !desiredProviders.contains(encoded) { retiredProviders.insert(encoded) }
            }
        }

        let desiredModelIDs = Set(slots.map { $0.provider.modelID })
        for encoded in retiredProviders {
            let parts = encoded.split(separator: "\u{1F}", maxSplits: 1).map(String.init)
            guard parts.count == 2 else { continue }
            let modelID = parts[0]
            let modelVersion = parts[1]
            for table in ["corpus_provider_basis_meta", "corpus_provider_basis",
                          "corpus_provider_counts", "corpus_provider_count_references"] {
                _ = try await storage.rowStore.delete(table: table, where: .and([
                    .eq(Column(table: table, name: "model_id"), .text(modelID)),
                    .eq(Column(table: table, name: "model_version"), .text(modelVersion))
                ]))
            }
            if !desiredModelIDs.contains(modelID) {
                _ = try await storage.rowStore.delete(
                    table: "corpus_provider_coverage",
                    where: .eq(
                        Column(table: "corpus_provider_coverage", name: "model_id"),
                        .text(modelID)))
            }
        }
    }

    func providerGenerationToken() -> String {
        configurationFingerprint() + "|" + slots.map {
            "\($0.provider.modelID)@\($0.provider.modelVersion)=\($0.basisDigest)"
        }.joined(separator: "|")
    }
}
