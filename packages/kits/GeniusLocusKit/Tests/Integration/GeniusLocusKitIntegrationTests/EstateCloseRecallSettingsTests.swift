// Rust twin: rust/tests/estate_close_completeness/recall_settings.rs.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private func provisionedEstate(on kit: GeniusLocusKit) async throws -> EstateHandle {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let params = EstateProvisionParams(
        estateName: "CloseRecallSettings", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
    return try await kit.provision(
        newDatabase: try await newEstateDatabase(storage), storage: storage,
        owner: OwnerCredentials(ownerIdentifier: "close-recall-settings-tests"), params: params, now: testSupportEstateInstant)
}

@Suite("Estate close recall settings")
struct EstateCloseRecallSettingsTests {
    @Test
    func closeClearsTheRecallSettingsSlotItHolds() async throws {
        let kit = GeniusLocusKit()
        let a = try await provisionedEstate(on: kit)
        let b = try await provisionedEstate(on: kit)
        try await kit.installRecallSettings(for: a)

        try await kit.close(b)
        #expect(try await kit.persistedRecallSettings() == .unset)

        try await kit.close(a)
        #expect(try await kit.persistedRecallSettings() == nil)
        await #expect(throws: RecallSettingsError.notPersisted) {
            try await kit.setRecallEffort(.high, now: Date(timeIntervalSince1970: 1_790_000_000))
        }
        await #expect(throws: RecallSettingsError.notPersisted) {
            try await kit.setCandidatePick(.legacy, now: Date(timeIntervalSince1970: 1_790_000_000))
        }
    }

    @Test
    func closeResetsTheRecallSettingsInForceItInstalled() async throws {
        let kit = GeniusLocusKit()
        let a = try await provisionedEstate(on: kit)
        try await kit.installRecallSettings(for: a)
        _ = try await kit.setRecallEffort(.ultra, now: Date(timeIntervalSince1970: 1_790_000_000))
        _ = try await kit.setCandidatePick(.legacy, now: Date(timeIntervalSince1970: 1_790_000_000))

        try await kit.close(a)
        _ = try await provisionedEstate(on: kit)

        #expect(await kit.recallSettings == .unset)
        #expect(await kit.recallSettings.effectiveEffort == .low)
        #expect(await kit.recallSettings.effectivePick == .score)
    }

    @Test
    func closingAHandleNotOpenAnswersEstateNotOpen() async throws {
        let kit = GeniusLocusKit()
        let a = try await provisionedEstate(on: kit)
        let b = try await provisionedEstate(on: kit)
        try await kit.installRecallSettings(for: a)

        try await kit.close(b)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: b.estateUUID)) {
            try await kit.close(b)
        }
        #expect(try await kit.persistedRecallSettings() == .unset)
    }
}
