// EstatePreferenceTableTests+Timestamps.swift
// EstatePreferenceTableTests: the updated_at stamp and Jev audit HLC at the codec's edge instants (suite declared in EstatePreferenceTableTests.swift).

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// The codec's edge instants (PERSISTENCEKIT_SPEC I-3): epoch milliseconds, the
/// whole-second text each prints, and the millisecond a Jev audit HLC carries
/// for it. The last instant is past the write clamp, so it prints the clamp's
/// last second and its HLC is the clamp's last millisecond. All three are
/// literals: none is computed by the codec under test.
private let codecEdgeVectors: [(epochMilliseconds: Int64, text: String, hlcMilliseconds: Int64)] = [
    (-12_219_292_801_000, "1582-10-14T23:59:59Z", -12_219_292_801_000),
    (-62_135_596_800_000, "0001-01-01T00:00:00Z", -62_135_596_800_000),
    (253_402_300_799_000, "9999-12-31T23:59:59Z", 253_402_300_799_000),
    (253_402_300_800_000, "9999-12-31T23:59:59Z", 253_402_300_799_999),
]

/// The `updated_at` text of the row under `key`, read back raw; nil when the row is absent.
private func updatedAtText(_ key: String, in storage: any Storage) async throws -> String? {
    let rows = try await storage.rowStore.query(table: EstatePreferenceTable.tableName,
        where: .eq(Column(table: EstatePreferenceTable.tableName, name: "key"), .text(key)))
    guard case .text(let value)? = rows.first?.values["updated_at"] else { return nil }
    return value
}

extension EstatePreferenceTableTests {
    /// Rust twin: `estate_preference_table_tests::updated_at_uses_the_codec_whole_second_at_edge_instants`.
    /// Cites K-279 and PERSISTENCEKIT_SPEC I-3.
    @Test("a generic write stamps updated_at with the codec's whole-second text at each edge instant")
    func updatedAtUsesTheCodecWholeSecondAtEdgeInstants() async throws {
        for vector in codecEdgeVectors {
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let table = EstatePreferenceTable(storage: storage)
            try await table.set(.recallEffort, to: "high", now: ISO8601.date(epochMilliseconds: vector.epochMilliseconds))
            let stamp = try await updatedAtText(EstatePreferenceRow.recallEffort.rawValue, in: storage)
            #expect(stamp == vector.text, "\(vector.epochMilliseconds) ms")
        }
    }

    /// Pins the Jev write's stamp and its audit HLC: both come from one guarded
    /// millisecond, so the HLC `physicalTime` of the last event is the clamped
    /// millisecond the stamp is cut from, and it is read as a literal.
    /// Rust twin: `estate_preference_table_tests::jev_updated_at_uses_the_codec_whole_second_at_edge_instants`.
    /// Cites K-279 and PERSISTENCEKIT_SPEC I-3.
    @Test("a Jev write stamps updated_at and its audit HLC from the codec at each edge instant")
    func jevUpdatedAtUsesTheCodecWholeSecondAtEdgeInstants() async throws {
        for vector in codecEdgeVectors {
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let table = EstatePreferenceTable(storage: storage)
            _ = try await table.setJevJudge(judge: "on", key: nil, clearKey: false, allowPlaintextKey: false,
                                            now: ISO8601.date(epochMilliseconds: vector.epochMilliseconds))
            let stamp = try await updatedAtText(EstatePreferenceRow.jevJudgeSwitch.rawValue, in: storage)
            #expect(stamp == vector.text, "\(vector.epochMilliseconds) ms")
            let events = try await auditEvents(storage)
            let event = try #require(events.last)
            #expect(event.hlc.physicalTime == vector.hlcMilliseconds, "\(vector.epochMilliseconds) ms")
        }
    }

    /// Swift-only: there is no Rust twin. The Rust port takes an `i64` millisecond
    /// and has no `Date`, so a NaN, infinite or fractional `Date` cannot reach its
    /// write path. Cites K-279: the stamp and the audit HLC take the codec's
    /// guarded millisecond (NaN to the epoch, infinities to the clamp, the nearest
    /// millisecond otherwise), and this pins both on a Jev write.
    @Test("a Jev write takes its stamp and audit HLC from the guarded codec for NaN, infinite and fractional Dates")
    func jevGuardedMillisecondForNonFiniteAndFractionalDates() async throws {
        let vectors: [(now: Date, text: String, hlcMilliseconds: Int64, label: String)] = [
            (Date(timeIntervalSinceReferenceDate: .nan), "1970-01-01T00:00:00Z", 0, "NaN"),
            (Date(timeIntervalSinceReferenceDate: .infinity), "9999-12-31T23:59:59Z", 253_402_300_799_999, "+infinity"),
            (Date(timeIntervalSinceReferenceDate: -.infinity), "0001-01-01T00:00:00Z", -62_135_596_800_000, "-infinity"),
            (Date(timeIntervalSince1970: 1.0006), "1970-01-01T00:00:01Z", 1001, "1.0006 s rounds up to 1001 ms"),
            (Date(timeIntervalSince1970: 1.0004), "1970-01-01T00:00:01Z", 1000, "1.0004 s rounds down to 1000 ms"),
        ]
        for vector in vectors {
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let table = EstatePreferenceTable(storage: storage)
            _ = try await table.setJevJudge(judge: "on", key: nil, clearKey: false, allowPlaintextKey: false, now: vector.now)
            let stamp = try await updatedAtText(EstatePreferenceRow.jevJudgeSwitch.rawValue, in: storage)
            #expect(stamp == vector.text, "\(vector.label): updated_at")
            let events = try await auditEvents(storage)
            let event = try #require(events.last)
            #expect(event.hlc.physicalTime == vector.hlcMilliseconds, "\(vector.label): audit HLC physicalTime")
        }
    }
}
