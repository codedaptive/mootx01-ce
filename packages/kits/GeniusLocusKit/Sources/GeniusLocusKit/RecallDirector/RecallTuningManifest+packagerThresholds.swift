// RecallTuningManifest+packagerThresholds.swift
//
// Part of the optimizer-owned recall-tuning envelope; RecallTuningManifest.swift's
// header lists the knobs.

import Foundation

extension RecallTuningManifest {
    /// Extract the packager thresholds into a `PackagerThresholds` value for
    /// direct use by `GLKResultsPackager`. Callers request `RecallTuningManifest`
    /// and project to `PackagerThresholds` here rather than spelling out every
    /// threshold individually.
    public var packagerThresholds: PackagerThresholds {
        PackagerThresholds(
            t1: packagerT1,
            t2: packagerT2,
            t1Prime: packagerT1Prime,
            t3Prime: packagerT3Prime,
            c: packagerC,
            kMin: packagerKMin,
            kMax: packagerKMax
        )
    }
}
