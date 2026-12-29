// Validation test: it measures the longest time any one SQLite transaction
// stays open during a two-part JSON import of 2,001 rows per part over 17
// wings, and compares it with `holdBound`. It also checks that every row lands
// and that the lexicons of wings past the tail build limit are deferred.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import AriaMCP
@testable import PersistenceKitSQLite
@testable import VaultKit

// Fixed so the estate's provisioning instant does not depend on the wall clock.
private let estateOpenInstant = Date(timeIntervalSince1970: 1_700_000_000)

@Suite("ARIA v2 import hold bound", .scratchDirectory)
struct AriaV2ImportHoldBoundTests {
    /// The threshold: 10 s per import write transaction, the validation bound
    /// for VAULTKIT_SPEC B-10's "a few seconds" (S-474). Each import write
    /// transaction carries at most one 2,000-row window
    /// (`ImportPolicy.bulkWindow`), which holds about 2-3.6 s in a debug build
    /// (VaultKit ImportPolicy.swift:22-25); 10 s is about three times that.
    ///
    /// Every outermost transaction the import opens is timed, not only the
    /// windows.
    static let holdBound: Duration = .seconds(10)

    private final class Holds: @unchecked Sendable {
        private let lock = NSLock()
        private var longestHeld: Duration = .zero
        private var count = 0
        func record(_ held: Duration) {
            lock.withLock { longestHeld = max(longestHeld, held); count += 1 }
        }
        var longest: Duration { lock.withLock { longestHeld } }
        var transactions: Int { lock.withLock { count } }
    }

    private func part(_ index: Int, wings: Int, recordCount: Int) throws -> URL {
        var records: [String] = []
        for record in 0..<recordCount {
            let wing = record % wings
            records.append("""
                {"id":"p\(index)-w\(wing)-r\(record)","content":"part \(index) wing \(wing) note \(record) about the harbour ferry timetable",\
                "event_time":"2026-01-01T00:00:00Z","room":"notes","wing":"person-\(wing)"}
                """)
        }
        let url = scratchURL("hold-bound", "json")
        try Data("{\"format_version\":1,\"name\":\"part-\(index)\",\"records\":[\(records.joined(separator: ","))]}".utf8).write(to: url)
        return url
    }

    // Two real SQLite imports must each exceed the fixed 2,000-row window
    // and 16-wing tail limit; neither production threshold has a test override.
    @Test("a multi-part import over many wings lands whole, holds no transaction past the bound, and defers past-limit lexicons")
    func multiPartImportOverManyWings() async throws {
        let dir = ScratchDirectory.active.appendingPathComponent("hold-bound-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent("estate.sqlite3")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let holds = Holds()
        await storage.setTransactionObserver { _, held in holds.record(held) }
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: OwnerCredentials(ownerIdentifier: "aria-v2-hold-bound"),
            params: EstateProvisionParams(estateName: "hold bound", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                                          frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: estateOpenInstant)
        defer { Task { try? await kit.close(handle) } }
        let before = try await kit.allDrawers(in: handle).count
        let mobility = AriaV2DataMobility(authority: AriaV2GeniusLocusDataMobilityAuthority(
            kit: kit, handle: handle, selectedEstateID: handle.estateUUID,
            now: Date(timeIntervalSince1970: 1_788_912_000), serverIdentity: "test-server"))

        // Exactly one row beyond the transaction window and one wing beyond
        // the tail build limit still cross both boundaries. Two parts touch the
        // same wings, so the second import must maintain them again.
        let parts = 2
        let wings = GeniusLocusKit.importTailLexiconBuildLimit + 1
        let recordsPerPart = ImportPolicy.bulkWindow + 1
        for index in 0..<parts {
            let seed = try part(index, wings: wings, recordCount: recordsPerPart)
            defer { try? FileManager.default.removeItem(at: seed) }
            let result = try await mobility.execute(tool: "moot_json_import", arguments: .object(["path": .string(seed.path)]))
            #expect(result.objectValue?["isError"] != .bool(true), "part \(index) is not refused")
            let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
            #expect(data["drawers_written"] == .integer(Int64(recordsPerPart)))
            let maintenance = try #require(data["maintenance"]?.objectValue)
            let built = Int(maintenance["lexicon_wing_count"]?.integerValue ?? -1)
            #expect(built == GeniusLocusKit.importTailLexiconBuildLimit, "the tail builds only its bounded share")
            let deferred = (maintenance["owed_signals"]?.arrayValue ?? []).filter {
                $0.objectValue?["lane"] == .string("lexicon") && $0.objectValue?["reason"] == .string("deferredToDrain")
            }
            #expect(deferred.count == wings - built, "every other touched wing is owed to the drain")
        }
        #expect(try await kit.allDrawers(in: handle).count - before == parts * recordsPerPart, "every row is stored")
        #expect(holds.transactions > 0)
        #expect(holds.longest < Self.holdBound, "the longest transaction was open \(holds.longest), bound \(Self.holdBound)")
    }

}
