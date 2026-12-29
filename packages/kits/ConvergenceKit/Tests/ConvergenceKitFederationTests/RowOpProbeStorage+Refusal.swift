// RowOpProbeStorage.Refusal: the error case a refused operation throws.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension RowOpProbeStorage {
    enum Refusal: String, Sendable, CaseIterable {
        case invalidQuery, constraintViolation, featureGated

        var error: StorageError {
            switch self {
            case .invalidQuery: return .invalidQuery(detail: RowOpProbeStorage.refusalDetail)
            case .constraintViolation: return .constraintViolation(detail: RowOpProbeStorage.refusalDetail)
            case .featureGated: return .featureGated(feature: RowOpProbeStorage.refusalDetail)
            }
        }
    }
}
