import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.sensitivityLabel, the frontmatter label for each sensitivity tier.
extension DrawerMapping {

    // MARK: - Sensitivity frontmatter labels

    /// Frontmatter label for each sensitivity tier: the lowercase case names.
    /// The labels are an on-disk contract; changing one breaks round-trips with existing vaults.
    static func sensitivityLabel(_ s: AdjectiveSensitivity) -> String {
        switch s {
        case .normal: return "normal"
        case .elevated: return "elevated"
        case .restricted: return "restricted"
        case .secret: return "secret"
        }
    }
}
