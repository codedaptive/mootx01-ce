import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

// The payload belongs to GLK. QueueKit only persists opaque bytes with CAS;
// LocusKit alone owns facts and the guarded source/recipe publication transaction.
struct FactExtractionProgress: Codable, Sendable {
    var version = 1
    var sourceID: String
    var sourceDigest: String
    var recipeID: String
    var contentKind: Int
    var outcome: FactExtractionOutcome = .pending
    var nextStart = 0
    var nextStartUTF8Byte = 0
    var maximumCharacters: Int
    var readyToPublish = false
    var partialPasses: Int? = nil
    var factsFiledAt: Int64? = nil
    var candidates: [GroundedFactCandidate] = []
    var typed: TypedFactProgress? = nil
    var rejectedCandidates = 0
    var attempts = 0
    var malformedAttempts = 0
    var coordinationFirstOwedAt: Int64? = nil
    var nextAttemptAt: Double = 0
    var leaseUntil: Double = 0
    var leaseToken = ""
    var reason = ""
    /// Consecutive publications refused because the source changed during
    /// inference (`FactPublicationRefusal.reason`); drives the refusal
    /// backoff. Nil when the source has not been refused since its last
    /// successful publication (and in checkpoints written before the field).
    var sourceChangeRefusals: Int? = nil
    /// The source's adjective bitmap outside the state field, and its
    /// provenance bitmap, when this inference began with no output held.
    /// Inference that spans runs restarts if a later run reads other values,
    /// or if output is held with no pin.
    var sourceAccess: Int64? = nil
    var sourceProvenance: Int64? = nil

    /// What a restart at byte zero keeps besides the lease, which every
    /// restart keeps so it never takes another worker's lease.
    enum RestartScope: Sendable {
        /// New work: other content, recipe, content kind or extraction mode,
        /// or a completed source run again. The partial-pass bound, backoff,
        /// first-owed time and refusal count belong to the work they were
        /// earned on (the partial-pass bound holds until the source or recipe
        /// changes), so they start over.
        case newWork
        /// The same work started again (an access change, a refusal, a
        /// qualification or template-library change, a filtered-negative
        /// re-run): the partial-pass bound, backoff, first-owed time and
        /// refusal count carry over.
        case sameWork
    }

    /// The one way the duty restarts inference at byte zero for `drawer`.
    mutating func restart(_ scope: RestartScope, drawer: Drawer, digest: String, recipeID: String,
                          maximumCharacters: Int, typed: Bool) {
        let kept = self
        self = FactExtractionProgress(sourceID: drawer.id, sourceDigest: digest, recipeID: recipeID,
            contentKind: drawer.contentKind.rawValue, maximumCharacters: maximumCharacters)
        if typed { self.typed = TypedFactProgress() }
        leaseUntil = kept.leaseUntil; leaseToken = kept.leaseToken
        if scope == .sameWork {
            partialPasses = kept.partialPasses; nextAttemptAt = kept.nextAttemptAt
            coordinationFirstOwedAt = kept.coordinationFirstOwedAt; sourceChangeRefusals = kept.sourceChangeRefusals
        }
    }

    /// True while the checkpoint holds inference output that a later run
    /// could publish: a cursor past byte zero, staged facts, or candidates or
    /// coverage kept across a typed partial-pass retry (which rewinds the
    /// cursor but keeps them).
    var holdsInferenceOutput: Bool {
        nextStart > 0 || readyToPublish || !candidates.isEmpty
            || typed.map { !$0.candidates.isEmpty || !$0.coveredRanges.isEmpty
                || !($0.partialRangesByShape ?? [:]).isEmpty } ?? false
    }
}
