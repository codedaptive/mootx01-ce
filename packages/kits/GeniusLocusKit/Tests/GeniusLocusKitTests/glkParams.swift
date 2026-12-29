// glkParams.swift
// Standard `.glk` provision params for the encoder activation, embedding-provider
// consumption and provision lifecycle suites.

import LocusKit
import GeniusLocusKit

/// Build the standard `.glk` provision params.
/// `estateName` is parameterised so a test can give each estate a distinct manifest label.
func glkParams(estateName: String = "TestGLK") -> EstateProvisionParams {
    // lifetime: .ephemeral prevents SQLite-backed estates from writing an
    // Ed25519 identity key to the real Keychain during test runs.
    EstateProvisionParams(
        estateName: estateName,
        kind: .glk,
        zoomWindowLow: 1,
        zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork",
        syncMode: .none,
        lifetime: .ephemeral)
}
