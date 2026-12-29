import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// The odd-ones-out: drawer ids whose cohesion with the recalled set is
/// anomalously low, plus how many drawers were considered.
public struct ContradictionOutput: Sendable, Equatable {
    public let outliers: [String]
    public let considered: Int
    public init(outliers: [String], considered: Int) {
        self.outliers = outliers
        self.considered = considered
    }
}
