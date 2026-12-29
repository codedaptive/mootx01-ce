import Foundation
import QueueKit

extension CorpusContentEngine {
    /// Run one queued provider reconciliation, or return false when none is pending.
    /// A failure releases the claim so another pass can resume committed work.
    public func runProviderTrainDuty(now: Date) async throws -> Bool {
        let queue = try await contentQueue(forTraining: true)
        guard let claim = try await queue.drain(stream: CorpusProviderTrainDuty.stream, limit: 1).first else {
            return false
        }
        do {
            try await trainAndAttestProviders(now: now)
            try await queue.reply(to: claim.job.id, status: .done, artifacts: [])
            return true
        } catch {
            try await queue.release(claim.job.id, session: claim.sessionID)
            throw error
        }
    }

    private func trainAndAttestProviders(now: Date) async throws {
        try await registerClaims(now: now)
#if CORPUSKIT_STANDALONE_PASSAGES
        // Passage coverage is published by reindex, not whole-record backfill.
        if case .tokenWindows = configuration.indexUnit {
            try await reindex(now: now)
            return
        }
#endif
        // Keep the same serving generation through the last coverage commit
        // and attestation, even if a reindex is waiting to publish another.
        await acquireReindexPass()
        defer { releaseReindexPass() }
        _ = try await trainSlots(now: now, force: false, budget: nil, boundedIDs: nil, stagesBasis: false)
        try await backfillProviderCoverage(now: now)
        try await providerConfigurationStore.markCurrent(providerGenerationToken(), now: now)
    }
}
