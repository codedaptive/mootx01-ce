import Foundation
import GeniusLocusKit
import LocusKit

/// One scoped-recall match: the drawer, its room display name (`""` when the
/// parent node is unknown) and body (for the same row
/// projection `moot_memory_search` uses), the fused score the question
/// search produced, and how the drawer entered the scope: `"hit"` (a cue
/// search hit), `"fact"` (the source of a seed fact, a fact the cue reached
/// by fact vector or by BM25), `"fact-match"` (a memory that states a seed
/// fact, by span vector) or `"tunnel"` (linked to a hit or a fact source).
/// A drawer reached by more than one route carries the first, in that order.
public struct ScopedMatch: Sendable, Equatable, Codable {
    public let id: String
    public let room: String
    public let content: String
    public let score: Double
    public let source: String
    /// The GLK span hit of the recall hit this row came from. `nil` where the
    /// row has no recall hit, the hit was withheld (no drawer), or the hit
    /// had none.
    public let spanHit: SpanRerankHit?

    public init(id: String, room: String, content: String, score: Double, source: String,
                spanHit: SpanRerankHit? = nil) {
        self.id = id
        self.room = room
        self.content = content
        self.score = score
        self.source = source
        self.spanHit = spanHit
    }
}
