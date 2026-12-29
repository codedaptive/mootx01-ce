@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditChronologyRepairTests {
    @Test(arguments: AuditRepairFixtures.TimestampVector.all)
    func push1_timestamps_reach_fixed_point(_ vector: AuditRepairFixtures.TimestampVector) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildPushEstate(at: url, split: AuditRepairFixtures.splitColumnNames, hasReason: true, rows: [],
                                 packedIndexes: [], chronoIndexes: true, ledger: AuditRepairFixtures.timestampLedger)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let now = ISO8601.date(epochMilliseconds: vector.nowMilliseconds)
        #expect(ISO8601.string(from: now) == vector.stamp,
                "\(vector.nowMilliseconds) ms must format as \(vector.stamp); got \(ISO8601.string(from: now))")
        let first = await AuditRepairFixtures.repairOutcome(storage, now: now)
        #expect((try? first.get()) != nil, "the ledger repair must succeed; got \(first)")

        let zeroInteger = try AuditRepairFixtures.ledgerValue(connection, "zero_integer")
        #expect(zeroInteger == "text:\(vector.stamp)",
                "INTEGER 0 must take the supplied instant exactly; got \(zeroInteger)")
        let epochText = try AuditRepairFixtures.ledgerValue(connection, "epoch_text")
        #expect(epochText == "text:\(vector.stamp)",
                "the epoch TEXT must take the supplied instant exactly; got \(epochText)")

        let positive = try AuditRepairFixtures.ledgerValue(connection, "positive_ms")
        #expect(positive == "text:2023-11-14T22:13:20.123Z", "positive epoch-ms must normalize exactly; got \(positive)")
        let negative = try AuditRepairFixtures.ledgerValue(connection, "negative_ms")
        #expect(negative == "text:1969-12-31T23:59:59.999Z", "-1 ms must normalize exactly; got \(negative)")
        let negativeLarge = try AuditRepairFixtures.ledgerValue(connection, "negative_1001_ms")
        #expect(negativeLarge == "text:1969-12-31T23:59:58.999Z", "-1001 ms must normalize exactly; got \(negativeLarge)")
        let kept = try AuditRepairFixtures.ledgerValue(connection, "text_kept")
        #expect(kept == "text:2026-01-01T00:00:00.000Z", "non-sentinel TEXT must stay as it was; got \(kept)")

        let ledgerBetween = try AuditRepairFixtures.ledgerLines(connection)
        let betweenProbe = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        let bytesBetween = AuditRepairFixtures.fileBytes(url)
        let second = await AuditRepairFixtures.repairOutcome(storage, now: ISO8601.date(epochMilliseconds: 1_700_000_001_124))
        #expect((try? second.get()) != nil, "the repeated repair must succeed; got \(second)")
        let afterProbe = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(afterProbe == betweenProbe,
                "a second repair must perform no UPDATE or DDL; \(betweenProbe) became \(afterProbe)")
        #expect(AuditRepairFixtures.fileBytes(url) == bytesBetween, "a second repair must not write the estate file")
        #expect(try AuditRepairFixtures.ledgerLines(connection) == ledgerBetween,
                "a second repair with a different instant must keep the first stamp and leave the ledger unchanged")

        observer.close()
        await storage.close()
    }
}
