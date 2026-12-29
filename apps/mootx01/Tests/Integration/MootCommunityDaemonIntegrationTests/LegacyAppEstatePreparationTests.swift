// LegacyAppEstatePreparationTests.swift
//
// The resident daemon refuses a pending pre-catalog app estate read-only, before any
// posture, key or storage step.
// Every path is isolated in a per-test temporary container; these
// tests never inspect or modify an installed MOOT estate or the Keychain.

import Foundation
import GeniusLocusKit
import Mootx01TestSupport
import ServingLib
import Testing
@testable import MootCommunityDaemon

@Test("U3-M1: a pending legacy app estate is refused read-only with its database URL", arguments: [false, true])
func pendingLegacyEstateRefusesWithoutMutation(canonicalPresent: Bool) async throws {
    let scratch = try MigrationScratch(kind: .registered)
    defer { scratch.remove() }
    let legacyBytes = Data("legacy sentinel".utf8)
    let walBytes = Data("legacy wal".utf8)
    let canonicalBytes = Data("canonical sentinel".utf8)
    let legacyWAL = URL(filePath: scratch.legacyDatabase.path + "-wal")
    try FileManager.default.createDirectory(at: scratch.legacyDirectory, withIntermediateDirectories: true)
    try legacyBytes.write(to: scratch.legacyDatabase)
    try walBytes.write(to: legacyWAL)
    if canonicalPresent {
        try FileManager.default.createDirectory(at: scratch.record.directory, withIntermediateDirectories: true)
        try canonicalBytes.write(to: scratch.record.databaseURL)
    }

    let error = await #expect(throws: CommunityAppEstatePending.self) {
        try await makeHost(scratch: scratch).openEstate()
    }

    #expect(error?.legacyDatabaseURL == scratch.legacyDatabase)
    #expect(try Data(contentsOf: scratch.legacyDatabase) == legacyBytes)
    #expect(try Data(contentsOf: legacyWAL) == walBytes)
    if canonicalPresent {
        #expect(try Data(contentsOf: scratch.record.databaseURL) == canonicalBytes)
    } else {
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.path))
    }
}

@Test("U3-M2: estate_create answers migrationRequired, not corrupt, while a legacy app estate is pending")
func createReportsUpgradeRequiredForPendingLegacyEstate() async throws {
    let scratch = try MigrationScratch(kind: .registered)
    defer { scratch.remove() }
    try FileManager.default.createDirectory(at: scratch.legacyDirectory, withIntermediateDirectories: true)
    try Data("legacy sentinel".utf8).write(to: scratch.legacyDatabase)
    let coordinator = CommunityEstateLifecycleCoordinator(
        host: makeHost(scratch: scratch), layoutURL: scratch.root)

    let state = try #require(extractSC(await coordinator.create(name: "Home Estate")))

    #expect(state["state"] == .string("migrationRequired"))
    guard case let .object(plan)? = state["plan"] else {
        Issue.record("Missing migration plan")
        return
    }
    #expect(plan["expectedEffect"] == .string(
        "The app's estate is not in the catalog yet; run `mootx01 upgrade` to adopt it. The estate is unchanged."))
    #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.path))
}
