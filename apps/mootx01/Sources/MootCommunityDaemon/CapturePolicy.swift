// CapturePolicy.swift
// The effective policy of a captured record (CORE-04).

// exportEligible maps onto AdjectiveExportability:
//   true  → AdjectiveExportability.public_  (raw 32)
//   false → AdjectiveExportability.private_ (raw 0)
//
// lanEligible has no LocusKit bitmap equivalent; it is persisted in the
// capture ledger (capture-ledger.json) alongside the recordID so the
// effective policy is reconstructable on retry.

/// The resolved effective policy for a capture record.
/// Returned as part of `CaptureOutcome.applied`.
public struct CapturePolicy: Sendable, Equatable, Codable {
    public let destination: CaptureDestination
    public let sensitivity: CaptureSensitivity
    public let exportEligible: Bool
    public let lanEligible: Bool

    public init(
        destination: CaptureDestination,
        sensitivity: CaptureSensitivity,
        exportEligible: Bool,
        lanEligible: Bool
    ) {
        self.destination = destination
        self.sensitivity = sensitivity
        self.exportEligible = exportEligible
        self.lanEligible = lanEligible
    }
}
