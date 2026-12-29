import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// One connected-recall match. `content` is hydrated for every returned
/// match (anchor hits carry bodies from the scored recall; walk-only hits
/// are late-hydrated), so the ARIA surface can render the same
/// `id  [room]  preview` lines `moot_memory_search` emits.
public struct ConnectedMatch: Sendable, Equatable {
    public let id: String
    /// The room's display name (resolved from the drawer's parent node),
    /// `""` when the node is unknown. Anchor and walk-only rows resolve it
    /// the same way.
    public let room: String
    public let content: String
    /// Which lane(s) surfaced this match: "anchor", "walk", or "both".
    /// Provenance for diagnosis. A healthy multi-hop answer typically
    /// arrives via "walk".
    public let source: String
    /// The GLK span hit of the recall hit this row came from. `nil` where the
    /// row has no recall hit, the hit was withheld (no drawer), or the hit
    /// had none.
    public let spanHit: SpanRerankHit?

    public init(id: String, room: String, content: String, source: String,
                spanHit: SpanRerankHit? = nil) {
        self.id = id
        self.room = room
        self.content = content
        self.source = source
        self.spanHit = spanHit
    }
}
