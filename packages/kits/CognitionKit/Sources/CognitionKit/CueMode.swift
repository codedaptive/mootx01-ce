import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateTypes

/// Which facet of the anchor to match on — the three recalls one cue
/// affords.
public enum CueMode: Sendable, Equatable, Codable {
    /// Structurally alike but conceptually different — "feels like this".
    case feelsLike
    /// Same concept, different structure — "about this".
    case aboutThis
    /// Same period, different concept — "from then".
    case fromThen

    /// (matchBlocks, differBlocks) for this cue.
    var blocks: (match: Set<FingerprintBlock>, differ: Set<FingerprintBlock>) {
        switch self {
        case .feelsLike: return ([.structure], [.concept])
        case .aboutThis: return ([.concept], [.structure])
        case .fromThen: return ([.temporal], [.concept])
        }
    }
}
