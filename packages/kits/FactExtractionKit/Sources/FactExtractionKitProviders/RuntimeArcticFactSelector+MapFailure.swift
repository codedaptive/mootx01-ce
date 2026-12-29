import FactExtractionKit
import ModelRuntimeKit

extension RuntimeArcticFactSelector {
    static func mapFailure(_ failure: RuntimeFailure) -> any Error {
        switch failure {
        case .requestLimitExceeded:
            FactExtractionError.needsSubdivision("Arctic selector: requestLimitExceeded")
        case .resourceDenied, .unavailableBackend, .unsupportedPackage, .assetMismatch:
            FactExtractionError.unavailable("Arctic selector: \(MootAIProtocol.runtimeFailureName(failure))")
        case .deadlineExceeded:
            FactExtractionError.timedOut("Arctic selector: deadlineExceeded")
        case .malformedOutput:
            FactExtractionError.malformedResponse("Arctic selector: malformedOutput")
        case .reservedMarker:
            FactExtractionError.invalidRequest("Arctic selector: reservedMarker")
        case .cancelled, .inferenceFailed:
            failure
        }
    }
}
