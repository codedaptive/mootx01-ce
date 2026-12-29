// ManifestDefaultTests.swift
//
// HLCWireRepresentation group (d): manifest default. SyncManifest(…) without
// the hlcWireRepresentation parameter → .legacyPacked (backward-compat contract).

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes

// MARK: - Suite (d): Manifest default

@Suite("(d) Manifest default — SyncManifest.hlcWireRepresentation defaults to .legacyPacked")
struct ManifestDefaultTests {

    /// Explicit .legacyPacked is stored as .legacyPacked.
    @Test("SyncManifest with explicit .legacyPacked stores .legacyPacked")
    func explicitLegacyPacked() {
        let manifest = SyncManifest(
            kitID: "mykit",
            schemaVersion: 1,
            zoneIdentifier: "MyZone",
            tables: [],
            hlcWireRepresentation: .legacyPacked
        )
        #expect(manifest.hlcWireRepresentation == .legacyPacked)
    }

    /// Explicit .fullWidthV2 is stored as .fullWidthV2.
    @Test("SyncManifest with explicit .fullWidthV2 stores .fullWidthV2")
    func explicitFullWidthV2() {
        let manifest = SyncManifest(
            kitID: "mykit",
            schemaVersion: 1,
            zoneIdentifier: "MyZone",
            tables: [],
            hlcWireRepresentation: .fullWidthV2
        )
        #expect(manifest.hlcWireRepresentation == .fullWidthV2)
    }

    /// A schemaVersion bump alone does not change the representation: callers at
    /// schemaVersion 2 or 3 keep .legacyPacked unless they opt in.
    @Test("schemaVersion 2 and 3 without explicit opt-in still default to .legacyPacked")
    func schemaVersion2And3DefaultToLegacyPacked() {
        for version in [1, 2, 3] {
            let manifest = SyncManifest(
                kitID: "testkit",
                schemaVersion: version,
                zoneIdentifier: "TestZone",
                tables: []
            )
            #expect(manifest.hlcWireRepresentation == .legacyPacked, "schemaVersion bump must not silently change representation")
        }
    }
}
