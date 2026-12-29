import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension FactFinderPackage {
    /// One seed member in pass order, with the finder and variant it serves.
    public struct Member: Sendable {
        public let finder: Finder
        public let variant: Variant
        public let seed: Seed
    }
}
