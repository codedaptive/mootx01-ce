import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension FactFinderPackage {
    /// One finder: its labels, their prompt texts, its variants and its router.
    public struct Finder: Sendable {
        /// `factoid` or `fact`, the shape of every template it names.
        public let name: String
        /// Canonical (sorted) order; the GLiClass prompt uses this order.
        public let labels: [String]
        public let labelTexts: [String: String]
        /// In the router config's order.
        public let variants: [Variant]
        public let router: FactRouterGroup
        /// The GLiClass prompt labels in canonical order; the id is the template.
        public var gliclassLabels: [RuntimeLabel] { labels.map { RuntimeLabel(id: $0, text: labelTexts[$0]!) } }
    }
}
