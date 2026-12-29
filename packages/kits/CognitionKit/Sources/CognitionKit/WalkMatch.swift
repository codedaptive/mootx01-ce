import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// One walk-recall match: the id/room/content/score and span hit PreciseMatch
/// carries, plus the stage that surfaced it.
public struct WalkMatch: Sendable, Equatable, Codable {
    /// The drawer's stable row id.
    public let id: String
    /// The room's display name (resolved from the drawer's parent node), in
    /// both stages. `""` when the node is unknown or the parent node id is
    /// missing.
    public let room: String
    /// The drawer's content.
    public let content: String
    /// The score from the stage that surfaced this match, in [0, 1].
    public let score: Double
    /// The escalation stage that produced this result.
    public let stage: WalkStage
    /// The GLK span hit of the recall hit this row came from. `nil` where the
    /// row has no recall hit, the hit was withheld (no drawer), or the hit
    /// had none.
    public let spanHit: SpanRerankHit?

    public init(id: String, room: String, content: String,
                score: Double, stage: WalkStage, spanHit: SpanRerankHit? = nil) {
        self.id = id
        self.room = room
        self.content = content
        self.score = score
        self.stage = stage
        self.spanHit = spanHit
    }
}
