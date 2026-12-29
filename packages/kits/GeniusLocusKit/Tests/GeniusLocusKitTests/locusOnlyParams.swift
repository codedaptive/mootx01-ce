// locusOnlyParams.swift
// Locus-only provision params shared by the provision and lifecycle suites;
// design notes are in EstateProvisionLifecycleTests.swift.

import GeniusLocusKit

/// Params for locus-only kind.
func locusOnlyParams(name: String = "TestLocusOnly") -> EstateProvisionParams {
    EstateProvisionParams(
        estateName: name,
        kind: .locusOnly,
        zoomWindowLow: 0,
        zoomWindowHigh: 5,
        frameworkProfile: "MinimalProfile",
        syncMode: .none,
        lifetime: .ephemeral
    )
}
