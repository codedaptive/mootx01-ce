import Foundation

public struct CommunityCaptureChoices: Sendable, Equatable {
    public let destinations: [CommunityCaptureDestination]
    public let sensitivities: [CommunityCaptureSensitivity]
    public let defaultPolicy: CommunityCapturePolicy

    public init(
        destinations: [CommunityCaptureDestination],
        sensitivities: [CommunityCaptureSensitivity],
        defaultPolicy: CommunityCapturePolicy
    ) {
        self.destinations = destinations
        self.sensitivities = sensitivities
        self.defaultPolicy = defaultPolicy
    }
}
