import Foundation
import GeniusLocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// Precedence recipe output: the ranked antecedents for a target field-value
/// coordinate, plus the count of audit entries read.
public struct PrecedenceOutput: Sendable, Equatable {
    /// Antecedents sorted by co-occurrence count descending.
    public let antecedents: [AntecedentRank]
    /// Count of audit entries read from the estate for the window.
    public let entryCount: Int

    public init(antecedents: [AntecedentRank], entryCount: Int) {
        self.antecedents = antecedents
        self.entryCount = entryCount
    }
}
