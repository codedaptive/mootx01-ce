// DutyLimits.swift — duty batch limits, the fact source lease, and the
// consolidation render bound (GENIUSLOCUSKIT_SPEC § DUTY_LIFECYCLE).
// The host supplies them from the settings module; the kit never reads a
// file. Absent, the defaults in
// `init` apply. The span-encode batch is not here: it is an estate manifest
// value (`provisionedEncoderBatch`).

import ContextDistillLib
import Foundation
import MootProductIdentity

/// Host-supplied duty and rendering limits for one estate.
public struct DutyLimits: Sendable, Equatable {
    /// Sources per fact-extraction batch.
    public var factExtractionBatch: Int
    /// Rows per subject-backfill sweep.
    public var subjectBackfillBatch: Int
    /// Per-source in-flight fence while a model call runs, in seconds. It must
    /// exceed the extractor's request timeout, otherwise a slow call can be
    /// claimed twice.
    public var factSourceLeaseSeconds: Int
    /// Containers scored per anomaly-sweep batch (ADR-026: a chest is at
    /// most 500 drawers; a first scoring is at most 250 000 pairs, every
    /// later write is linear).
    public var anomalySweepChests: Int
    /// Rooms re-binned per chest-rebin batch (a re-bin is one sort and one
    /// transaction).
    public var chestRebinBatch: Int
    /// Reference-expansion bounds for this estate's consolidation and defrag renderings.
    public var referenceExpansionLimits: ReferenceExpansionLimits

    /// Creates host-supplied limits. Without host installation, the render
    /// defaults equal the settings module's `context_distill.reference_expansion_*`
    /// fallbacks (8 MiB and 64-fold), just as the duty batch defaults do.
    public init(factExtractionBatch: Int = 16,
                subjectBackfillBatch: Int = 32,
                factSourceLeaseSeconds: Int = 120,
                anomalySweepChests: Int = 8,
                chestRebinBatch: Int = 1,
                referenceExpansionLimits: ReferenceExpansionLimits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)) {
        self.factExtractionBatch = max(1, factExtractionBatch)
        self.subjectBackfillBatch = max(1, subjectBackfillBatch)
        self.factSourceLeaseSeconds = max(1, factSourceLeaseSeconds)
        self.anomalySweepChests = max(1, anomalySweepChests)
        self.chestRebinBatch = max(1, chestRebinBatch)
        self.referenceExpansionLimits = referenceExpansionLimits
    }

    /// Copies the product settings module's `duties` and `context_distill` limits.
    public init(settings: MootProductIdentity.Settings) {
        self.init(factExtractionBatch: settings.dutyFactExtractionBatch,
                  subjectBackfillBatch: settings.dutySubjectBackfillBatch,
                  factSourceLeaseSeconds: settings.dutyFactSourceLeaseSeconds,
                  anomalySweepChests: settings.dutyAnomalySweepChests,
                  chestRebinBatch: settings.dutyChestRebinBatch,
                  referenceExpansionLimits: ReferenceExpansionLimits(settings: settings))
    }
}
