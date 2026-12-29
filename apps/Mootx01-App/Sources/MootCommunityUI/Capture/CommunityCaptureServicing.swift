import Foundation

public protocol CommunityCaptureServicing: Actor, Sendable {
    func choices() async -> Result<CommunityCaptureChoices, CommunityCaptureServiceError>
    func capture(_ request: CommunityCaptureRequest) async -> CommunityCaptureOutcome
}
