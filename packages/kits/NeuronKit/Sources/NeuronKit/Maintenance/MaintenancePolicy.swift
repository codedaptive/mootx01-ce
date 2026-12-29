// MaintenancePolicy.swift
//
// The maintenance daemon's health-scan parameters (NEURONKIT_SPEC
// § 5 B-4a) plus the manifest persistence seam.
//
// The discovery / health parameters are stored in the estate
// manifest (NEURONKIT_SPEC § 10.1) and configured at registration
// time. Policy persistence flows through the `MaintenancePolicyStore` seam:
// the daemon loads and saves through this protocol, and
// `EstateManifestMaintenancePolicyStore` binds it to the estate manifest.
// Tests inject an in-memory store and assert the round-trip.

import Foundation

/// The maintenance daemon's health-scan parameters.
///
/// Its fields (NEURONKIT_SPEC § 5 B-4a names the checks and thresholds;
/// the default values are this type's own): how often the daemon ticks,
/// how often it re-verifies the audit chain, the decay / tombstone age windows, and the drift
/// threshold that gates byReference-drift proposals.
///
/// Codable is synthesized, so a persisted manifest that carries keys this
/// struct no longer declares (for example a retired threshold) decodes
/// cleanly: unknown keys are ignored, never an error.
public struct MaintenancePolicy: Sendable, Equatable, Codable {

    /// Tick cadence in milliseconds. Default 300_000 (5 minutes).
    /// The daemon fires a maintenance cycle once this
    /// interval has elapsed since the last tick. The first pump always
    /// fires (no prior tick).
    public var tickIntervalMs: Int

    /// How often the audit chain is re-verified, in milliseconds.
    /// Default 300_000 (5 minutes). The audit-check cadence is
    /// NEURONKIT_SPEC § 9 C-4. A host may also trigger a check on an event it
    /// observes (for example an audit-write count);
    /// the timer cadence is what the daemon itself owns. Verifying the
    /// full chain on every tick would be wasteful, so audit checking
    /// has its own (possibly slower) interval tracked independently of
    /// the scan tick.
    public var auditCheckIntervalMs: Int

    /// Age past which an active drawer is a decay candidate, in
    /// seconds. Default 2_592_000 (30 days). A drawer whose age
    /// relative to `now` exceeds this window is proposed as a
    /// decay/mutate candidate (the human confirms the actual decay;
    /// the daemon never mutates).
    public var decayWindowSeconds: Double

    /// Grace period past which a tombstoned (withdrawn) drawer is an
    /// expunge candidate, in seconds. Default 604_800 (7 days).
    /// A drawer tombstoned longer ago than this grace window is
    /// proposed for expunge confirmation.
    public var tombstoneGraceSeconds: Double

    /// LearnedReference source-drift threshold (fraction). Default 0.25:
    /// when a learned reference's source content has drifted by
    /// at least this fraction, the reference may no longer be valid and
    /// a byReference-drift proposal is emitted for confirmation.
    public var byReferenceDriftThreshold: Float

    /// Designated initializer. Parameter defaults are the defaults named above.
    public init(
        tickIntervalMs: Int = 300_000,
        auditCheckIntervalMs: Int = 300_000,
        decayWindowSeconds: Double = 2_592_000,
        tombstoneGraceSeconds: Double = 604_800,
        byReferenceDriftThreshold: Float = 0.25
    ) {
        self.tickIntervalMs = tickIntervalMs
        self.auditCheckIntervalMs = auditCheckIntervalMs
        self.decayWindowSeconds = decayWindowSeconds
        self.tombstoneGraceSeconds = tombstoneGraceSeconds
        self.byReferenceDriftThreshold = byReferenceDriftThreshold
    }

    /// Default policy (300_000 / 300_000 / 30d / 7d / 0.25).
    public static let `default` = MaintenancePolicy()
}
