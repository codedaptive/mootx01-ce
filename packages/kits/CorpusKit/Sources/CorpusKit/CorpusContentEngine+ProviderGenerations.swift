// CorpusContentEngine+ProviderGenerations.swift
// Coverage counts, provider generations and the configuration fingerprint.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// Coverage count for one held slot's model under its CURRENT basis
    /// digest — the verification-gate read.
    public func coveredCount(modelID: String) async throws -> Int? {
        guard let slot = slots.first(where: { $0.provider.modelID == modelID })
        else { return nil }
        return try await coverageStore.coveredCount(
            modelID: modelID, basisDigest: slot.basisDigest)
    }

    /// Every held slot's (modelID, basisDigest) in slot order — the
    /// provider-generation surface the migration records and verifies.
    public func providerGenerations() -> [(modelID: String, basisDigest: String)] {
        slots.map { ($0.provider.modelID, $0.basisDigest) }
    }

    /// The selected-signal reader may serve only rows durably covered by the
    /// captured current basis. A published provider alone does not establish
    /// that lazy vector backfill has completed. The reader rechecks this digest
    /// after its storage awaits before it returns any evidence.
    package func currentProviderCoverage(modelID: String) async throws
        -> (basisDigest: String, contentIDs: Set<CorpusContentID>)? {
        guard let slot = slots.first(where: { $0.provider.modelID == modelID }) else { return nil }
        let digest = slot.basisDigest
        let contentIDs: Set<CorpusContentID> = digest.isEmpty ? [] : try await coverageStore.coveredContentIDs(
            modelID: modelID, basisDigest: digest)
        return (digest, contentIDs)
    }

    /// The ensemble/configuration fingerprint: mode, index version, and
    /// every slot's identity+trainability in slot order. A migrated
    /// estate records this; wiring a DIFFERENT configuration over a
    /// completed record is detected as an upgrade, never trusted as
    /// complete. Deliberately excludes basis digests (retraining the same
    /// configuration is not a configuration change).
    public nonisolated static func configurationFingerprint(
        mode: CorpusOperatingMode, models: [EmbeddingModel]
    ) -> String {
        let parts = models.map { model -> String in
            let provider = model.makeProvider()
            return "\(provider.modelID)@\(provider.modelVersion)\(model.isTrainable ? ":T" : "")"
        }
        return "iv\(Self.indexVersion)|\(mode == .attached ? "attached" : "standalone")|"
            + parts.joined(separator: "|")
    }

    /// This engine's own configuration fingerprint.
    public func configurationFingerprint() -> String {
        let parts = slots.map { slot -> String in
            "\(slot.provider.modelID)@\(slot.provider.modelVersion)\(slot.freshBasisBlob != nil ? ":T" : "")"
        }
        return "iv\(Self.indexVersion)|\(configuration.mode == .attached ? "attached" : "standalone")|"
            + parts.joined(separator: "|")
    }
}
