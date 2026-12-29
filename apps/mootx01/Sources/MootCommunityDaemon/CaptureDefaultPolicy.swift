// CaptureDefaultPolicy.swift
// The default capture policy offered by capture_choices (CORE-04).

/// The default policy applied when the caller does not override.
/// Carries only destinationID (not the full destination record) to keep the
/// choices response compact; the full destination is in the destinations array.
public struct CaptureDefaultPolicy: Sendable, Equatable, Codable {
    public let destinationID: String
    public let sensitivity: CaptureSensitivity
    public let exportEligible: Bool
    public let lanEligible: Bool

    public init(
        destinationID: String,
        sensitivity: CaptureSensitivity,
        exportEligible: Bool,
        lanEligible: Bool
    ) {
        self.destinationID = destinationID
        self.sensitivity = sensitivity
        self.exportEligible = exportEligible
        self.lanEligible = lanEligible
    }
}
