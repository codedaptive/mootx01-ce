import Foundation

public actor UnavailableCommunityCaptureService: CommunityCaptureServicing {
    public init() {}
    public func choices() async -> Result<CommunityCaptureChoices, CommunityCaptureServiceError> {
        .failure(.unavailable)
    }
    public func capture(_ request: CommunityCaptureRequest) async -> CommunityCaptureOutcome {
        .failed(reason: "daemon-unavailable")
    }
}
