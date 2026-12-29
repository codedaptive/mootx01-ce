import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension FactFinderPackage {
    /// One finder variant: its router id, model kind and seed members; its
    /// probability is the mean of its seeds' calibrated probabilities.
    public struct Variant: Sendable {
        public let id: String
        public let kind: FactFinderMember
        public let seeds: [Seed]
    }
}
