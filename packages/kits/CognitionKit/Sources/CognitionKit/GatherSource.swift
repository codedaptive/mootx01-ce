import Foundation
import GeniusLocusKit
import LocusKit

/// One gather source. Codable as `{"search":{"door":…,"query":…,"limit":…}}`
/// (`query` omitted when nil) or
/// `{"chain":{"anchorIDs":[…],"kinds":[raw…],"direction":"incoming","depth":…}}`.
public enum GatherSource: Sendable, Equatable, Codable {
    /// An existing recall door, run as one GLK recall (`unionBest`,
    /// `matrixAware`) with `door` as the request's door name, `query` (the
    /// configuration's query when nil) as its text, and `limit` hits. Its hit
    /// ids are taken as a set; their rank is not kept.
    case search(door: String, query: String?, limit: Int)
    /// The ids `chainWalk` reaches from `anchorIDs` along active tunnels of
    /// `kinds` in `direction`, to `depth` steps (anchors excluded).
    case chain(anchorIDs: [String], kinds: Set<TunnelKind>, direction: TunnelReadDirection, depth: Int)
}
