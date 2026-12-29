// LearnedReferenceObservation.swift
//
// The byReference scan input `MaintenanceSubstrateReader` (MaintenanceSeams.swift) returns.

import Foundation
import GeniusLocusKit

// MARK: - Scan-input observation value types

/// One learned-reference observation, the input to the byReference
/// validity scan (NEURONKIT_SPEC § 5 B-4a, by-reference drift). A learned
/// reference (a `LearnedReference` source per architecture spec § 10
/// row 7) points at a source drawer; over time that source's content
/// can drift away from what the reference was learned against. The
/// adapter maps the reference's `driftSeverity` operational-bitmap value
/// (none → 0.0, minor → 0.25, major → 0.50, critical → 1.0) to
/// `sourceDriftFraction`; the daemon proposes once it crosses the threshold.
///
/// Value type. Carries the reference drawer's RowID (the
/// proposal target) and the precomputed drift fraction; the daemon does
/// not recompute drift, it only thresholds and proposes.
public struct LearnedReferenceObservation: Sendable, Equatable {

    /// The reference drawer's RowID. Used as the proposal target so the
    /// human can locate the reference whose source has drifted.
    public let referenceRowID: RowID

    /// Fraction in `[0, 1]` of the reference's source content that has
    /// drifted from what the reference was learned against. Compared to
    /// `MaintenancePolicy.byReferenceDriftThreshold`.
    public let sourceDriftFraction: Float

    public init(referenceRowID: RowID, sourceDriftFraction: Float) {
        self.referenceRowID = referenceRowID
        self.sourceDriftFraction = sourceDriftFraction
    }
}
