// NeuronKit+WeightedSignal.swift
//
// One weighted term of a `NeuronKit.ReductionComposition` (ReductionComposition.swift).

import Foundation

extension NeuronKit {
    /// One weighted term in a composition: a signal and its non-negative weight.
    /// A weight of 0 disables the term; the catalogue uses 1.0 for single-signal
    /// compositions and tuned weights for the weighted-all composition.
    public struct WeightedSignal: Sendable, Equatable, Codable {
        /// The signal component to evaluate.
        public let signal: ReductionSignal
        /// The non-negative weight applied to this signal's [0, 1] score.
        public let weight: Double

        /// Build a weighted term. `weight` defaults to 1.0 (the single-signal case).
        public init(_ signal: ReductionSignal, weight: Double = 1.0) {
            self.signal = signal
            self.weight = weight
        }
    }
}
