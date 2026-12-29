import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import ModelRuntimeKit

@Suite struct RuntimeArcticFactSelectorMapFailureTests {
    @Test(arguments: [
        (RuntimeFailure.requestLimitExceeded, FactExtractionError.needsSubdivision("Arctic selector: requestLimitExceeded") as any Error),
        (.resourceDenied, FactExtractionError.unavailable("Arctic selector: resourceDenied") as any Error),
        (.unavailableBackend, FactExtractionError.unavailable("Arctic selector: unavailableBackend") as any Error),
        (.unsupportedPackage, FactExtractionError.unavailable("Arctic selector: unsupportedPackage") as any Error),
        (.assetMismatch, FactExtractionError.unavailable("Arctic selector: assetMismatch") as any Error),
        (.cancelled, RuntimeFailure.cancelled as any Error),
        (.deadlineExceeded, FactExtractionError.timedOut("Arctic selector: deadlineExceeded") as any Error),
        (.inferenceFailed, RuntimeFailure.inferenceFailed as any Error),
        (.malformedOutput, FactExtractionError.malformedResponse("Arctic selector: malformedOutput") as any Error),
        (.reservedMarker, FactExtractionError.invalidRequest("Arctic selector: reservedMarker") as any Error),
    ])
    func mapFailure(failure: RuntimeFailure, expected: any Error) throws {
        let actual = RuntimeArcticFactSelector.mapFailure(failure)
        if let expected = expected as? FactExtractionError {
            #expect((actual as? FactExtractionError) == expected)
        } else {
            let expected = try #require(expected as? RuntimeFailure)
            #expect((actual as? RuntimeFailure) == expected)
        }
    }
}
