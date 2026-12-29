// corpusOnlyParams.swift
// Corpus-only provision params shared by the provision and lifecycle suites;
// design notes are in EstateProvisionLifecycleTests.swift.

import GeniusLocusKit

/// Params for corpus-only kind.
func corpusOnlyParams(name: String = "TestCorpusOnly") -> EstateProvisionParams {
    EstateProvisionParams(
        estateName: name,
        kind: .corpusOnly,
        zoomWindowLow: 2,
        zoomWindowHigh: 8,
        frameworkProfile: "CorpusTest",
        syncMode: .none,
        lifetime: .ephemeral
    )
}
