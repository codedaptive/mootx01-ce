// UpgradeRefreshManifestKeyOrderTests+OutsidePopulation.swift
//
// The estate shapes the gate (e) test runs, outside the declaration repair's population.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    /// Gate (e). Estates outside the repair's population never reach the remover, whatever
    /// their manifest: a PostgreSQL record and a transient record with a v1.18 plaintext
    /// declaration, a registered record whose plaintext declaration is already 1.19 (the
    /// `install --no-encrypt` outcome), one declared encrypted, one with no manifest, and
    /// one with a legacy no-encrypt marker beside the stale declaration.
    enum OutsidePopulation: String, CaseIterable, Sendable {
        case postgresql, transient, stamp119, encryptedDeclaration, absentManifest, legacyMarker
    }
}
#endif
