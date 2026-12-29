// CorpusKitError.swift

import Foundation
import QueueKit

public enum CorpusKitError: Error, Sendable, Equatable {
    case encodingFailure(String)
    case decodingFailure(String)
    case tokenizerUnavailable(String)
    case modelUnavailable(String)
    case embeddingFailed(String)
    case storeUnavailable(String)
    case migrationRequired(stored: Int, required: Int)
    /// The encode drain made no observable progress within the wait window.
    /// Work may still be busy; this does not mean the store is unavailable.
    /// Engine progress is process-local, neither persisted nor shared with
    /// another process's drainer.
    case drainTimeout(pending: Int, inFlight: Int)
    /// The selected embedding model cannot be reconstructed from a trained
    /// basis because it is not a `TrainableEmbeddingBasis` conformer — the
    /// deterministic provider and the stateless Apple NL providers have no
    /// trained basis to restore. Thrown by
    /// `EmbeddingModel.reconstruct(from:)` for those cases rather than
    /// crashing or silently returning a wrong provider.
    case notTrainable(String)
    /// An attached-mode Corpus was asked to do something only standalone
    /// mode permits — mutate canonical content through CorpusKit, or
    /// configure passage indexing. Attached mode stores only rebuildable
    /// derived state and indexes whole Drawers; the violation is rejected
    /// BEFORE anything is written.
    case attachedModeViolation(String)
    /// A (mode, index-unit) or store configuration is structurally invalid
    /// — e.g. a non-positive passage token budget.
    case invalidConfiguration(String)
    /// A queued job's (revision, digest) no longer matches the CURRENT
    /// canonical record — the job is stale and is rejected WITHOUT
    /// advancing the index checkpoint (identity and indexing contract).
    case staleRevision(String)
    /// An HLC stamp has no representable successor. Raised by the chunk clock
    /// (the generator is at its top, or the packed carry needs physical time
    /// past `Int64.max`) or the queue clock;
    /// R-295's `HLCError.counterExhausted` maps to it.
    /// Permanent for the chunk clock (seeded from the stored rows: a queued write
    /// that meets it in the drain is replied blocked once, never retried) and the
    /// queue clock (one generator per Storage instance; thrown to the caller before
    /// anything is queued). The reindex latch passes it up; its fresh generator's first send cannot raise it.
    case counterExhausted
    /// An operational guard: the shared ingest-accounting authority is not
    /// established, has changed, or cannot represent another accounting step.
    /// This is not the chunk clock's permanent counter refusal.
    case ingestAccountingMaintenanceRequired
    case retrainingSkipped(RetrainingSkipReason)

    /// True when retrying the same work cannot succeed, so a queued job that met
    /// this error is replied blocked at once and recorded instead of retried.
    /// Only `counterExhausted` is permanent: every other error is either busy
    /// (retried later) or reported by the attempt that raised it.
    var isPermanentRefusal: Bool {
        if case .counterExhausted = self { return true }
        return false
    }

    /// Translate a queue drain timeout at the CorpusKit boundary, preserving
    /// its frontier depths and returning every other error unchanged.
    static func drainAwait(_ error: any Error) -> any Error {
        if case QueueError.drainTimeout(let pending, let inFlight) = error {
            return CorpusKitError.drainTimeout(pending: pending, inFlight: inFlight)
        }
        return error
    }
}
