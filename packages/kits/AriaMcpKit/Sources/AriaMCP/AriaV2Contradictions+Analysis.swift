import Foundation
import AriaMCPWire
import GeniusLocusKit
import LocusKit

/// The analysis values: the authorized context, retained candidate metadata,
/// and the results of retaining and resolving an analysis reference.
extension AriaV2Contradictions {
    /// Caller/estate/revision values are supplied by selected-surface policy;
    /// this core does not infer authorization from a caller-supplied reference.
    public struct AnalysisContext: Sendable, Equatable {
        public let estateID: UUID
        public let callerBinding: String
        public let authorizationRevision: String

        public init(estateID: UUID, callerBinding: String, authorizationRevision: String) {
            self.estateID = estateID
            self.callerBinding = callerBinding
            self.authorizationRevision = authorizationRevision
        }
    }

    /// Metadata only: never persist source text or snippets in temporary state.
    public struct Candidate: Sendable, Equatable {
        public let candidateID: String
        public let tier: Int
        public let pairKey: String
        public let sourceMemoryID: String
        public let targetMemoryID: String
        public let ruleOrCue: String?
        public let evidenceID: String?
        public let proposal: SelectedConflictProposal

        public init(candidateID: String, tier: Int, pairKey: String,
                    sourceMemoryID: String, targetMemoryID: String,
                    ruleOrCue: String?, evidenceID: String?,
                    proposal: SelectedConflictProposal) {
            self.candidateID = candidateID
            self.tier = tier
            self.pairKey = pairKey
            self.sourceMemoryID = sourceMemoryID
            self.targetMemoryID = targetMemoryID
            self.ruleOrCue = ruleOrCue
            self.evidenceID = evidenceID
            self.proposal = proposal
        }
    }

    public struct HuntResult: Sendable, Equatable {
        public let analysisReference: String
        public let expiresAt: Date
        public let candidates: [Candidate]
    }

    public enum HuntRetention: Sendable, Equatable {
        case result(HuntResult)
        case refusal(AriaV2OperationalRefusal)
    }

    public struct SelectedProposal: Sendable, Equatable {
        public let analysisReference: String
        /// Authoritative expiry retained by the hunt that issued this analysis reference.
        public let expiresAt: Date
        public let context: AnalysisContext
        public let candidates: [Candidate]
    }

    public enum ReferenceResolution: Sendable, Equatable {
        case selected(SelectedProposal)
        case refusal(AriaV2OperationalRefusal)
    }
}
