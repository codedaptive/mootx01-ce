import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension FactFinderPackage {
    /// One seed member: its directory name (the member's id in the package)
    /// and its manifest.
    public struct Seed: Sendable {
        public let name: String
        public let directory: URL
        public let gliclass: GliclassMemberManifest?
        public let arctic: ArcticMemberManifest?
    }
}
