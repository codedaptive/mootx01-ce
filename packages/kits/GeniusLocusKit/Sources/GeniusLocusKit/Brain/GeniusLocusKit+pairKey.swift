
import Foundation
import LocusKit
import SynapseKit
import SubstrateML

public extension GeniusLocusKit {
    /// Canonical unordered pair key — lexicographically smaller ID first.
    internal static func pairKey(_ a: String, _ b: String) -> String {
        a < b ? "\(a)||\(b)" : "\(b)||\(a)"
    }
}
