// UpgradeAbsentEstateTests+FloorFacts.swift
//
// The floor-mark twin's fixture facts, their seeding and their stored-state
// reader, used by UpgradeAbsentEstateTests+FloorMark.swift.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeAbsentEstateTests {
    /// The fixture facts of the floor-mark twin, by role.
    struct FloorFacts {
        static let emptySource = "00000000-0000-4000-8000-0000000f1001"
        static let absentSource = "00000000-0000-4000-8000-0000000f1002"
        static let alreadyMarked = "00000000-0000-4000-8000-0000000f1003"
        static let currentFloor = "00000000-0000-4000-8000-0000000f1004"
        /// A source drawer ID no drawer holds.
        static let missingDrawer = "00000000-0000-4000-8000-00000000dead"
        static let all = [emptySource, absentSource, alreadyMarked, currentFloor]

        /// The access fields of an adjective bitmap: sensitivity (bits 6-11), exportability
        /// (bits 12-17) and trust (bits 18-23). State is bits 0-5.
        static let accessFields: Int64 = (1 << 24) - (1 << 6)
        /// The held access of the source-less facts: elevated sensitivity (raw 16), private
        /// exportability (raw 0), derived trust (raw 4), active state (raw 0). The Rust twin's
        /// `HELD_ACCESS`.
        static let heldAccess: Int64 = (16 << 6) | (4 << 18)
        /// The stored whole floor those facts carry, as access fields: elevated sensitivity,
        /// private exportability, canonical trust (raw 3). It differs from the held access, so
        /// a floor re-derived or copied from the access would show. The Rust twin's `STORED_FLOOR`.
        static let storedFloor: Int64 = (16 << 6) | (3 << 18)

        /// The operational bitmap of a recorded floor: bit 17 set, and the floor's access
        /// fields at bits 18-35 (the adjective's bits 6-23 shifted by 12).
        static func recordedFloor(_ access: Int64) -> Int64 {
            KGFact.accessFloorRecordedMask | ((access & accessFields) << 12)
        }

        /// The floor's access fields as stored in an operational bitmap, shifted back to the
        /// adjective's bits 6-23.
        static func floorAccess(_ operational: Int64) -> Int64 {
            (operational >> 12) & accessFields
        }
    }

    /// One fixture fact as stored: its adjective and operational bitmaps and the count of
    /// re-grade audit events on its row.
    struct FactState: Equatable {
        let adjective: Int64
        let operational: Int64
        let regradeEvents: Int
    }

    /// The re-grade's audit verb: LocusKit's `FactSourceRegrade.verb`, which is internal to LocusKit.
    private static let regradeVerb = "regradeFromSource"

    /// File the twin's facts into the provisioned plaintext estate at `record`, through LocusKit,
    /// then write each fact's operational bitmap raw, as an estate an earlier build wrote holds it.
    /// The vectors are the Rust twin's (`seed_floor_fixture` in `rust/tests/upgrade_real_entry.rs`):
    /// - empty source and absent source: active at `heldAccess`, with a floor recorded whole
    ///   (bit 17) holding `storedFloor`, which differs from the held access, and bit 36 clear, so
    ///   the re-grade marks it without a source;
    /// - already marked: the same floor with bit 36 set, which the re-grade never writes again;
    /// - current floor: filed at its present source's access with that access recorded as a
    ///   per-field floor, so the re-grade has no work on it.
    static func seedFloorFacts(_ record: EstateRecord) async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
        do {
            let estate = try await LocusKit.Estate.open(storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "upgrade-absent"),
                identityKeyStore: InMemoryEstateIdentityKeyStore(), now: testNow)
            let source = try await estate.capture(CaptureFrame(content: "Jacke works at Kohler.", channel: .typed,
                room: "fixtures", latticeAnchor: LocusKit.LatticeAnchor(udcCode: "004"), addedBy: "fixture",
                embeddingModelID: "fixture-model"), now: Date(timeIntervalSince1970: 1_790_000_000))
            // The source drawer's access, its state bits 0-5 cleared (active is raw 0).
            let sourceAccess = try #require(try await estate.getDrawers(ids: [source.id]).first).adjectiveBitmap & ~63
            let wholeFloor = FloorFacts.recordedFloor(FloorFacts.storedFloor)
            let facts: [(id: String, source: String, adjective: Int64, operational: Int64)] = [
                (FloorFacts.emptySource, "", FloorFacts.heldAccess, wholeFloor),
                (FloorFacts.absentSource, FloorFacts.missingDrawer, FloorFacts.heldAccess, wholeFloor),
                (FloorFacts.alreadyMarked, "", FloorFacts.heldAccess, wholeFloor | KGFact.accessFloorPerFieldMask),
                (FloorFacts.currentFloor, source.id, sourceAccess,
                 FloorFacts.recordedFloor(sourceAccess) | KGFact.accessFloorPerFieldMask),
            ]
            let store = try await DrawerStore(storage: storage, now: testNow)
            for fact in facts {
                try await store.addKGFact(KGFact(id: fact.id, subject: "Jacke", predicate: "fixture \(fact.id.suffix(4))",
                    object: "Kohler", sourceDrawerID: fact.source, adjectiveBitmap: fact.adjective,
                    filedAt: Date(timeIntervalSince1970: 1_790_000_000)))
                _ = try await storage.rowStore.update(table: "kg_facts",
                    values: ["adjectiveBitmap": .bitmap(fact.adjective), "operationalBitmap": .bitmap(fact.operational)],
                    where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)))
            }
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// Each twin fact's stored state, read from a fresh connection to the estate at `record`.
    static func floorFactStates(_ record: EstateRecord) async throws -> [String: FactState] {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: record.databaseURL, busyTimeout: 5.0)))
        var states: [String: FactState] = [:]
        do {
            try await LocusKitSchema.openCurrent(storage)
            for id in FloorFacts.all {
                let row = try await storage.rowStore.query(table: "kg_facts",
                    where: .eq(Column(table: "kg_facts", name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil).first
                func bits(_ column: String) -> Int64 {
                    switch row?[column] { case .int(let value)?, .bitmap(let value)?: return value; default: return -1 }
                }
                let events = try await storage.auditLog.eventsForRow(RowKeyDerivation.deterministicRowKey(from: id))
                    .filter { $0.verb == Self.regradeVerb }
                states[id] = FactState(adjective: bits("adjectiveBitmap"), operational: bits("operationalBitmap"),
                                       regradeEvents: events.count)
                // The mark branch names itself in its event reason; no other branch writes these facts.
                if let reason = events.first?.reason, id == FloorFacts.emptySource || id == FloorFacts.absentSource {
                    #expect(reason.contains("without a source"), "\(id) was written by another branch: \(reason)")
                }
            }
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
        return states
    }
}
#endif
