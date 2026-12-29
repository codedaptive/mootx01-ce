import Foundation
import OSLog
import QueueKit

extension BM25RebuildDuty {
    func runPass() async -> Duration {
        if await DrainClaimGate.refuses(gate) || Task.isCancelled { return DrainClaimGate.retryPause }
        if await DrainClaimGate.refusesClaim(gate, at: .bm25Rebuild) { return DrainClaimGate.retryPause }
        do {
            guard let claim = try await queue.drain(stream: bm25RebuildStream, limit: 1).first else {
                return DrainClaimGate.retryPause
            }
            do {
                return try await rebuild(claim.job.id, session: claim.sessionID)
            } catch {
                Self.log.error("Rebuild failed: \(error)")
                try await queue.release(claim.job.id, session: claim.sessionID)
            }
        } catch {
            Self.log.error("Rebuild queue failed: \(error)")
        }
        return DrainClaimGate.retryPause
    }

    private func rebuild(_ id: JobID, session: SessionID) async throws -> Duration {
        let outcome = try await store.runRebuildDuty { [gate] in
            await gate?.mayClaim() ?? true
        }
        switch outcome {
        case .swapped, .notNeeded, .replayFailed:
            try await queue.reply(to: id, status: .done, artifacts: [])
            try await purgeDone()
            if await needsAnotherPass(outcome, on: store) { await sendIfNeeded() }
            if outcome == .replayFailed { return bm25RebuildBackOff }
        case .gaveWay:
            try await queue.release(id, session: session)
            Self.log.info("BM25 rebuild gave way")
        case .refused, .busy:
            try await queue.release(id, session: session)
            return bm25RebuildBackOff
        }
        return .zero
    }

    private func needsAnotherPass(_ outcome: BM25RebuildOutcome, on store: isolated InvertedIndexStore) -> Bool {
        outcome == .replayFailed || store.dropPending || store.resident?.passesRebuildBound == true
    }
}
