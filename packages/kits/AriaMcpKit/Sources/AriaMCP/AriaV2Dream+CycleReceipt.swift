import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit

extension AriaV2Dream {
    /// One dreamed tunnel endpoint pair on the `moot_dream` wire. The source
    /// is NeuronKit's canonical smaller endpoint.
    public struct DreamedTunnelPair: Sendable, Equatable {
        public let sourceDrawerID: String
        public let targetDrawerID: String

        public init(sourceDrawerID: String, targetDrawerID: String) {
            self.sourceDrawerID = sourceDrawerID
            self.targetDrawerID = targetDrawerID
        }

        public init(_ pair: DreamTunnelPair) {
            self.init(sourceDrawerID: pair.sourceDrawerID, targetDrawerID: pair.targetDrawerID)
        }
    }

    public struct CycleReceipt: Sendable, Equatable {
        public let candidatesConsidered: Int
        /// Always empty for the v2 dream, whose REM-ALPHA cycle files no
        /// proposals; kept so the field's required status holds.
        public let proposalsEmitted: [String]
        public let suppressedDuplicates: Int
        public let belowThreshold: Int
        public let contradictionsProposed: Int
        public let contradictionCandidatesBorderline: Int
        public let subjectsBackfilled: Int?
        public let associationsWritten: Int?
        public let associationsNonUniqueProbes: Int?
        /// The pairs REM-ALPHA sent to the dream sink, in report order.
        public let dreamedTunnelPairs: [DreamedTunnelPair]

        public init(
            candidatesConsidered: Int,
            proposalsEmitted: [String],
            suppressedDuplicates: Int,
            belowThreshold: Int,
            contradictionsProposed: Int,
            contradictionCandidatesBorderline: Int,
            subjectsBackfilled: Int? = nil,
            associationsWritten: Int? = nil,
            associationsNonUniqueProbes: Int? = nil,
            dreamedTunnelPairs: [DreamedTunnelPair] = []
        ) {
            self.candidatesConsidered = candidatesConsidered
            self.proposalsEmitted = proposalsEmitted
            self.suppressedDuplicates = suppressedDuplicates
            self.belowThreshold = belowThreshold
            self.contradictionsProposed = contradictionsProposed
            self.contradictionCandidatesBorderline = contradictionCandidatesBorderline
            self.subjectsBackfilled = subjectsBackfilled
            self.associationsWritten = associationsWritten
            self.associationsNonUniqueProbes = associationsNonUniqueProbes
            self.dreamedTunnelPairs = dreamedTunnelPairs
        }

        /// Lowers a NeuronKit cycle report into the wire receipt: each
        /// proposal becomes its target id, each dreamed pair keeps its report
        /// order, and the report's counts pass through. The contradiction,
        /// subject and association figures come from the passes that run
        /// after the cycle, not from the report.
        static func receipt(
            from report: some DreamCycleReportFields,
            contradictionsProposed: Int,
            contradictionCandidatesBorderline: Int,
            subjectsBackfilled: Int?,
            associationsWritten: Int?,
            associationsNonUniqueProbes: Int?
        ) -> CycleReceipt {
            CycleReceipt(
                candidatesConsidered: report.candidatesConsidered,
                proposalsEmitted: report.proposalsEmitted.map(\.target),
                suppressedDuplicates: report.suppressedDuplicates,
                belowThreshold: report.belowThreshold,
                contradictionsProposed: contradictionsProposed,
                contradictionCandidatesBorderline: contradictionCandidatesBorderline,
                subjectsBackfilled: subjectsBackfilled,
                associationsWritten: associationsWritten,
                associationsNonUniqueProbes: associationsNonUniqueProbes,
                dreamedTunnelPairs: report.dreamedTunnelPairs.map(DreamedTunnelPair.init))
        }
    }
}
