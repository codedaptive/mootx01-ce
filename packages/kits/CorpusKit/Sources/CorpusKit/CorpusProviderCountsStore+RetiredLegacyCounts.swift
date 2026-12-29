// CorpusProviderCountsStore+RetiredLegacyCounts.swift
// The explicit retired-counts upgrade entries: inspect, and delete in one transaction.

import PersistenceKit
import Synchronization

extension CorpusProviderCountsStore {
    /// Inspect raw counts without writes; ownership never comes from runtime decoding.
    public func inspectRetiredLegacyCounts() async throws -> CorpusCountsUpgradeReport {
        try await RetiredCountsUpgrade.scan(storage.rowStore, deleting: false)
    }

    /// Reclassify inside one serializable transaction and delete only unreferenced owned rows.
    public func deleteRetiredLegacyCounts() async throws -> CorpusCountsUpgradeReport {
        // Diagnostic context only: inspection results never authorize a deletion.
        // A transaction can fail after its body returns, so keep the keys until commit.
        let transactionKeys = Mutex("all generations")
        do {
            return try await storage.transaction(isolation: .serializable) { transaction in
                let report = try await RetiredCountsUpgrade.scan(transaction.rowStore, deleting: true)
                transactionKeys.withLock { keys in
                    keys = report.observations.map { "\($0.modelID)@\($0.modelVersion)" }.joined(separator: ", ")
                }
                return report
            }
        } catch {
            throw RetiredCountsUpgrade.failure(
                phase: "transaction begin/commit", key: transactionKeys.withLock { $0 }, error: error)
        }
    }
}
