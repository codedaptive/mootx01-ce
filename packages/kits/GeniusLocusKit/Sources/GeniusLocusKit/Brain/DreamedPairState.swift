import Foundation
import LocusKit

/// The pair's tunnel of interest, chosen in this order: a declared tunnel
/// (it blocks every write), a dreamed tunnel that is not retired (the pair is
/// already linked), then a retired dreamed tunnel (the revival target).
enum DreamedPairState {
    case declared(String)
    case dreamedLive(String)
    case dreamedRetired(String)
    case unlinked

    /// True for the states that lead to a write, which the bound counts.
    var isWritable: Bool {
        switch self {
        case .dreamedRetired, .unlinked: return true
        case .declared, .dreamedLive: return false
        }
    }
}
