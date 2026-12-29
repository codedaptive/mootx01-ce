// CaptureChoices.swift
// Response model for moot_community_capture_choices (CORE-04).

/// The response for `moot_community_capture_choices`.
///
/// Destinations are enumerated from the CURRENT canonical estate state —
/// every non-tombstoned room across all wings. Sensitivities are the four
/// contract-defined levels. The defaultPolicy carries the private-leaning
/// default: restricted sensitivity, no export, no LAN, first destination
/// (alphabetical by id) as the target.
public struct CaptureChoices: Sendable, Equatable, Codable {
    public let destinations: [CaptureDestination]
    public let sensitivities: [CaptureSensitivity]
    public let defaultPolicy: CaptureDefaultPolicy

    public init(
        destinations: [CaptureDestination],
        sensitivities: [CaptureSensitivity],
        defaultPolicy: CaptureDefaultPolicy
    ) {
        self.destinations = destinations
        self.sensitivities = sensitivities
        self.defaultPolicy = defaultPolicy
    }
}
