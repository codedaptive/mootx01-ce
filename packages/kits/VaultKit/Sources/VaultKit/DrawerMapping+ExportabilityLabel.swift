import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.exportabilityLabel, the frontmatter label for each exportability adjective.
extension DrawerMapping {

    /// Frontmatter label for a drawer's exportability adjective. Inverse
    /// of `exportability(fromLabel:)`.
    static func exportabilityLabel(_ e: AdjectiveExportability) -> String {
        switch e {
        case .private_: return "private"
        case .public_: return "public"
        }
    }
}
