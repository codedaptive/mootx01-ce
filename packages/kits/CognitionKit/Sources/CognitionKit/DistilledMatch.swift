import Foundation
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

/// One hit from distilled recall: an ORIGINAL drawer (exact-search
/// geometry), hydrated with its inline distilled representation.
public struct DistilledMatch: Sendable, Equatable, Codable {
    /// Source drawer UUID from the estate. `moot_memory_get` on this id returns the full body.
    public let id: String
    /// The payload compressed at read time from the original row content.
    public let text: String
    /// Per-hit token estimate for context budgeting. Always present.
    public let tokenCount: Int64
    /// Estimator over the record's full `content`: the original-body cost
    /// the ARIA surface sums over the rows it emits. Never summed here.
    public let originalTokenCount: Int64
    /// The exact-search fusion score that ranked this hit.
    public let score: Double
    /// Room node id of the source drawer. Callers resolve display names through
    /// the node tree, as `moot_memory_search` does.
    public let parentNodeId: String
    /// The GLK span hit of the recall hit this row came from. `nil` where the
    /// row has no recall hit, the hit was withheld (no drawer), or the hit
    /// had none.
    public let spanHit: SpanRerankHit?

    public init(
        id: String,
        text: String,
        tokenCount: Int64,
        originalTokenCount: Int64,
        score: Double,
        parentNodeId: String,
        spanHit: SpanRerankHit? = nil
    ) {
        self.id = id
        self.text = text
        self.tokenCount = tokenCount
        self.originalTokenCount = originalTokenCount
        self.score = score
        self.parentNodeId = parentNodeId
        self.spanHit = spanHit
    }
}
