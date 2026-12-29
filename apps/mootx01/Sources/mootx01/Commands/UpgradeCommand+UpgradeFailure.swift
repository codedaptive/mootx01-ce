import Foundation

extension UpgradeCommand {
    // Error existentials are not Equatable; callers downcast the retained cause.
    enum UpgradeFailure: Error, CustomStringConvertible {
        case estateStep(EstateStep, cause: EstateStepCause)

        var description: String {
            switch self {
            case let .estateStep(step, cause):
                let detail: String
                switch cause {
                case .thrown(let error): detail = String(describing: error)
                case .refused(let refusal): detail = refusal.rendered
                }
                switch cause {
                case .refused(.unsupportedSchema), .refused(.notAnEstate), .refused(.estateNeedsUpgrade),
                     .refused(.flatLayoutKeyConflict), .refused(.postureRefused):
                    return "upgrade estate step \(step.rawValue) failed: \(detail)"
                default: break
                }
                return "upgrade estate step \(step.rawValue) failed: \(detail). Run `mootx01 upgrade` to retry."
            }
        }
    }
}
