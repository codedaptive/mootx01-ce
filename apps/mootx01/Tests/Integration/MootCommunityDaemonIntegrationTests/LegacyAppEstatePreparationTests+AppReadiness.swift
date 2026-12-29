// LegacyAppEstatePreparationTests+AppReadiness.swift
//
// End-to-end coverage for the resident daemon's pre-open migration gate: the app's
// migration readiness gates canonical creation and the helper open.
// Every path and key is isolated in a per-test temporary container; these
// tests never inspect or modify an installed MOOT estate or the Keychain.

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import MootCommunityDaemon

@Test("U3-M9: an already-enabled helper refuses missing canonical creation until app readiness")
func missingAppReadinessRefusesCanonicalCreation() async throws {
    let scratch = try MigrationScratch()
    defer { scratch.remove() }
    let readiness = LegacyAppEstateReadiness(
        configurationDirectory: scratch.configurationDirectory
    )
    let host = makeHost(scratch: scratch, readiness: readiness)

    await #expect(throws: LegacyAppEstateReadiness.Error.self) {
        try await host.openEstate()
    }

    #expect(!readiness.isReady())
    #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
}

@Test("U3-M10: a published readiness marker permits the helper to create the missing canonical estate")
func publishedReadinessPermitsCanonicalCreation() async throws {
    let scratch = try MigrationScratch()
    defer { scratch.remove() }
    let readiness = LegacyAppEstateReadiness(
        configurationDirectory: scratch.configurationDirectory
    )
    try readiness.markReady()
    let host = makeHost(scratch: scratch, readiness: readiness)

    _ = try await host.openEstate()

    #expect(FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
    try await host.closeEstate()
}

@Test("U3-M11: an existing canonical estate opens without an upgrade readiness marker")
func existingCanonicalDoesNotRequireAppReadiness() async throws {
    let scratch = try MigrationScratch()
    defer { scratch.remove() }
    let seeded = try await seedLegacyEstate(at: scratch.record.databaseURL)
    let readiness = LegacyAppEstateReadiness(
        configurationDirectory: scratch.configurationDirectory
    )
    let host = makeHost(scratch: scratch, readiness: readiness)

    let proof = try await host.openEstate()
    let handle = try await host.handle()
    let drawers = try await host.kit.allDrawers(in: handle)

    #expect(!readiness.isReady())
    #expect(proof.estateIdentifier == seeded.estateID)
    #expect(drawers.contains { $0.id == seeded.drawerID })
    try await host.closeEstate()
}
