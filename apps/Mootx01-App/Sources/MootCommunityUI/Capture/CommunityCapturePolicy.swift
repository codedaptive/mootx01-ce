import Foundation

public struct CommunityCapturePolicy: Sendable, Equatable {
    public let destination: CommunityCaptureDestination
    public let sensitivity: CommunityCaptureSensitivity
    public let exportEligible: Bool
    public let lanEligible: Bool

    public init(
        destination: CommunityCaptureDestination,
        sensitivity: CommunityCaptureSensitivity,
        exportEligible: Bool,
        lanEligible: Bool
    ) {
        self.destination = destination
        self.sensitivity = sensitivity
        self.exportEligible = exportEligible
        self.lanEligible = lanEligible
    }
}
