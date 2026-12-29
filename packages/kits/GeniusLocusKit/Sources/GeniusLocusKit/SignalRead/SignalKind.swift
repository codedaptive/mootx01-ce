import Foundation
import LocusKit

/// A stored signal selects its candidate producer before any recall computation.
public enum SignalKind: String, Codable, Sendable {
    case dense, centroid, topic, lexicon
}
