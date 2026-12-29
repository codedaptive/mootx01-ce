import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("EndOfDayTournament")
struct EndOfDayTournamentTests {

    @Test(arguments: [false, true])
    func nonCurrentStampTournamentWritesNoRating(locusOnly: Bool) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "tournament-stamp-test")
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let estate = try await kit.estate(for: handle)
        let winner = UUID().uuidString
        let loser = UUID().uuidString
        try await estate.insertRecallTraces([
            RecallTraceItem(target: winner, recalledAt: now.addingTimeInterval(-3600)),
            RecallTraceItem(target: loser, recalledAt: now.addingTimeInterval(-3599)),
        ], now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_8, now: now)
        if locusOnly {
            try await kit.wireSubstores(for: handle, kind: .locusOnly, backingStorage: storage, now: now)
        }
        let ledgerBefore = try await storage.currentSchemaVersion(for: RecallRating.schema.kitID)
        let rowsBefore = try await storage.rowStore.count(table: "recall_ratings", where: nil)
        await #expect(throws: EstateFormatError.migrationRequired(
            current: .v1_19, cause: .formatStamp(stored: .v1_8, required: .v1_19))) {
            try await kit.endOfDayTournament(handle, now: now)
        }
        #expect(try await estate.recallRatings(ids: [winner, loser]).isEmpty)
        #expect(try await storage.currentSchemaVersion(for: RecallRating.schema.kitID) == ledgerBefore)
        #expect(try await storage.rowStore.count(table: "recall_ratings", where: nil) == rowsBefore)
    }

    @Test("frozen estate skips tournament without writing ratings")
    func frozenEstateSkipsTournamentWithoutWritingRatings() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "tournament-test-owner")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let seed = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let estate = try await kit.estate(for: seed)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let winner = UUID().uuidString
        let loser = UUID().uuidString
        try await estate.insertRecallTraces([
            RecallTraceItem(target: winner, recalledAt: now.addingTimeInterval(-3600)),
            RecallTraceItem(target: loser, recalledAt: now.addingTimeInterval(-3599)),
        ], now: now)
        try await kit.close(seed)
        let frozen = try await kit.open(storage: storage, owner: owner, frozen: true, now: now)
        let frozenEstate = try await kit.estate(for: frozen)
        let report = try await kit.endOfDayTournament(frozen, now: now)
        #expect(report == TournamentReport(contests: 0, ratedDrawers: 0))
        #expect(try await frozenEstate.recallRatings(ids: [winner, loser]).isEmpty)
    }

    @Test("two traces in one minute yield one contest and two rating rows")
    func oneContestTwoRatings() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "tournament-test-owner")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let estate = try await kit.estate(for: handle)

        // Fixed clock: both traces sit inside the same minute, one second apart.
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        try await EstateFormatStore(storage: storage).stamp(.current, now: now)
        let recalledAt = now.addingTimeInterval(-3600)
        let winner = UUID().uuidString
        let loser = UUID().uuidString
        try await estate.insertRecallTraces([
            RecallTraceItem(target: winner, recalledAt: recalledAt),
            RecallTraceItem(target: loser, recalledAt: recalledAt.addingTimeInterval(1)),
        ], now: now)

        let report = try await kit.endOfDayTournament(handle, now: now)
        #expect(report.contests == 1)
        #expect(report.ratedDrawers == 2)

        let ratings = try await estate.recallRatings(ids: [winner, loser])
        #expect(ratings.count == 2)
        #expect(ratings[winner]?.contests == 1)
        #expect(ratings[loser]?.contests == 1)
    }
}
