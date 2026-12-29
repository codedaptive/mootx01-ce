import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.disciplineViolationReason, the reason of a typed capture refusal.
extension DrawerMapping {

    /// Return a typed capture refusal's reason without interpreting error text.
    static func disciplineViolationReason(_ error: any Error) -> String? {
        guard case let .disciplineViolation(_, _, _, reason)? = error as? VerbError else {
            return nil
        }
        return reason
    }
}
