import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// One precise-recall match: the drawer's id, room, content, the precision
/// score it was ranked by, its event time, and the span hit of the recall hit
/// it came from. The fields follow the row shape `moot_memory_search`
/// serializes.
public struct PreciseMatch: Sendable, Equatable, Codable {
    /// The drawer's stable row id.
    public let id: String
    /// The room's display name (resolved from the drawer's parent node),
    /// echoed for the tool surface's `[room]` rendering. `""` when the node
    /// is unknown or the hit carried no drawer.
    public let room: String
    /// The drawer's content (the recipe returns it so the tool surface can
    /// serialize without a second fetch).
    public let content: String
    /// The precision score this drawer was ranked by, in `[0, 1]`.
    public let score: Double
    /// When the memory's event happened (the drawer's `eventTime`), so every
    /// list handed to the AI carries the time it can pick by. `nil` only when
    /// the hit carried no drawer (a withheld row); never substituted.
    public let eventTime: Date?
    /// The GLK span hit of the recall hit this row came from. `nil` where the
    /// row has no recall hit, the hit was withheld (no drawer), or the hit
    /// had none.
    public let spanHit: SpanRerankHit?
    public init(id: String, room: String, content: String, score: Double, eventTime: Date?,
                spanHit: SpanRerankHit? = nil) {
        self.id = id
        self.room = room
        self.content = content
        self.score = score
        self.eventTime = eventTime
        self.spanHit = spanHit
    }
}
