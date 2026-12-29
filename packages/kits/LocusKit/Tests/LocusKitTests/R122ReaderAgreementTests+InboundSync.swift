import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// Inbound sync holds a fact as retired unless its raw is cluster A, part of R122ReaderAgreementTests.
extension R122ReaderAgreementTests {

    // MARK: - Inbound sync holds a fact as retired unless its raw is cluster A

    @Test("state raw r: an inbound kg-fact row ends with bit 14 set iff r is not 0-3, whatever bit 14 arrived with",
          arguments: R122ReaderAgreementTests.liveRaws)
    func inboundFactBitFollowsTheRetiredReading(_ raw: Int64) async throws {
        let rows = TestStorage.sqlite(TestStorage.tempURL()).rowStore
        let flag = KGFact.factVectorsIndexedFlag
        for incoming in [Int64(0), flag] {
            let values: [String: TypedValue] = [
                "operationalBitmap": .bitmap(incoming),
                "adjectiveBitmap": .bitmap(raw),
            ]
            let applied = try await InboundDeviceLocalBits.apply(table: "kg_facts", values, rows: rows)
            let bits: Int64
            switch applied["operationalBitmap"] {
            case .bitmap(let value)?, .int(let value)?: bits = value
            default: bits = -1
            }
            let expected: Int64 = Self.isCurrentlyBelieved(raw) ? 0 : flag
            #expect(bits & flag == expected,
                    "state raw \(raw), incoming bit 14 \(incoming & flag != 0): bit 14 after apply is \(bits & flag != 0), expected \(expected != 0)")
        }
    }

    @Test("state raw r: a kg-fact row applied through the sync seam lands with bit 14 set iff r is not 0-3, whatever bit 14 it carried",
          arguments: R122ReaderAgreementTests.liveRaws)
    func syncedFactBitFollowsTheRetiredReading(_ raw: Int64) async throws {
        // The sender: a filed fact at the raw under test; its stored row is the
        // record a peer sends.
        let senderStorage = TestStorage.sqlite(TestStorage.tempURL())
        let sender = try await DrawerStore(storage: senderStorage, now: filedAt)
        let id = "r122-l5-synced-\(raw)"
        try await fileFact(sender, storage: senderStorage, id: id, raw: raw)
        var record = try #require(try await senderStorage.rowStore.query(
            table: "kg_facts", where: .eq(Column(table: "kg_facts", name: "id"), .text(id)),
            orderBy: [], limit: 1, offset: nil).first).values
        // `g_state_cluster` is a generated column, derived on write, so a synced
        // record never carries it.
        record["g_state_cluster"] = nil
        let flag = KGFact.factVectorsIndexedFlag
        let sentBits: Int64
        switch record["operationalBitmap"] {
        case .bitmap(let value)?, .int(let value)?: sentBits = value
        default: sentBits = 0
        }

        // The receiver: the row arrives through `SensitivityFilteredStorage`, the
        // seam the sync engine applies through, on both of its write paths. The
        // sender's bit 14 must not decide, so each path is sent both values.
        // Each send carries its own id, so each lands as a new row on one
        // receiver, as it would on a fresh one.
        let receiverStorage = TestStorage.sqlite(TestStorage.tempURL())
        _ = try await DrawerStore(storage: receiverStorage, now: filedAt)
        let seam = SensitivityFilteredStorage(wrapping: receiverStorage, now: TestInstant.clock)
        for path in ["insertSync", "upsertSync"] {
            for incoming in [sentBits & ~flag, sentBits | flag] {
                let sentID = "\(id)-\(path)-\(incoming & flag != 0 ? "set" : "clear")"
                var sent = record
                sent["id"] = .text(sentID)
                sent["operationalBitmap"] = .bitmap(incoming)
                if path == "insertSync" {
                    _ = try await seam.rowStore.insertSync(table: "kg_facts", values: sent)
                } else {
                    _ = try await seam.rowStore.upsertSync(table: "kg_facts", values: sent, conflictColumns: ["id"])
                }
                let landed = try #require(try await receiverStorage.rowStore.query(
                    table: "kg_facts", where: .eq(Column(table: "kg_facts", name: "id"), .text(sentID)),
                    orderBy: [], limit: 1, offset: nil).first)
                let bits: Int64
                switch landed["operationalBitmap"] {
                case .bitmap(let value)?, .int(let value)?: bits = value
                default: bits = -1
                }
                let expected: Int64 = Self.isCurrentlyBelieved(raw) ? 0 : flag
                #expect(bits & flag == expected,
                        "state raw \(raw), \(path), incoming bit 14 \(incoming & flag != 0): bit 14 landed \(bits & flag != 0), expected \(expected != 0)")
            }
        }
    }
}
