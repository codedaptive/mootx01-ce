// AriaV2ReindexResumeTests.swift
//
// `moot_reindex` on a resumed estate (rows complete, encode short):
//   - a wing whose lexicon is already current is not rebuilt, so a reindex over
//     an estate whose lexicons are all current builds none;
//   - the estate-wide encode-missing sweep is started by the reindex itself,
//     before the derived-signal rebuild, and leaves nothing missing.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 reindex on a resumed estate", .scratchDirectory)
struct AriaV2ReindexResumeTests {
    private let now = Date(timeIntervalSince1970: 1_788_912_000)

    private func seed(wings: Int, perWing: Int) throws -> URL {
        var records: [String] = []
        for wing in 0..<wings {
            for record in 0..<perWing {
                records.append("""
                {"id":"w\(wing)-r\(record)","content":"resume wing \(wing) note \(record) about the harbour ferry timetable and tide \(record % 5)",
                "event_time":"2026-01-01T00:00:00Z","room":"notes","wing":"resume-\(wing)"}
                """)
            }
        }
        let url = scratchURL("resume", "json")
        try Data("{\"format_version\":1,\"name\":\"resume\",\"records\":[\(records.joined(separator: ","))]}".utf8).write(to: url)
        return url
    }

    private func maintenance(_ result: JSONValue) throws -> [String: JSONValue] {
        #expect(result.objectValue?["isError"] != .bool(true))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        return try #require(data["maintenance"]?.objectValue)
    }

    @Test("a reindex over current lexicons builds none and starts the encode sweep, which leaves nothing missing")
    func reindexSkipsCurrentLexiconsAndSweepsEncode() async throws {
        let dir = ScratchDirectory.active.appendingPathComponent("resume-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let estateURL = dir.appendingPathComponent("estate.sqlite3")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: estateURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: estateURL, busyTimeout: 5.0)))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "aria-v2-reindex-resume"),
            params: EstateProvisionParams(estateName: "reindex resume", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                                          frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: now)
        defer { Task { try? await kit.close(handle) } }
        let mobility = AriaV2DataMobility(authority: AriaV2GeniusLocusDataMobilityAuthority(
            kit: kit, handle: handle, selectedEstateID: handle.estateUUID, now: now, serverIdentity: "test-server"))

        let wings = 3
        let url = try seed(wings: wings, perWing: 4)
        defer { try? FileManager.default.removeItem(at: url) }
        let imported = try maintenance(try await mobility.execute(
            tool: "moot_json_import", arguments: .object(["path": .string(url.path)])))
        #expect(imported["lexicon_wing_count"]?.integerValue == Int64(wings), "the import tail built every wing's lexicon")

        let reindexed = try maintenance(try await mobility.execute(tool: "moot_reindex", arguments: .object([:])))
        #expect(reindexed["lexicon_wing_count"]?.integerValue == 0, "current lexicons are not rebuilt")
        #expect(reindexed["completed"] == .bool(true))
        #expect((reindexed["owed_signals"]?.arrayValue ?? []).isEmpty)
        // Wing LSA is off (GeniusLocusKit.wingLSAEnabled): the reindex builds
        // none and the receipt says the lane is disabled.
        #expect(reindexed["rebuilt_wing_count"]?.integerValue == 0, "no wing LSA is built")
        #expect(reindexed["lsa_lane"] == .string("disabled"))
        // The dense lane is wing LSA alone: nothing to build, completed, disabled.
        let dense = try maintenance(try await mobility.execute(
            tool: "moot_reindex", arguments: .object(["lanes": .string("dense")])))
        #expect(dense["lanes"] == nil, "the explicitly selected lane is not echoed")
        #expect(dense["scope"] == .string("estate"))
        #expect(dense["completed"] == .bool(true))
        #expect(dense["touched_wing_count"]?.integerValue == 0, "the dense lane touches no wing while LSA is off")
        #expect(dense["rebuilt_wing_count"]?.integerValue == 0)
        #expect(dense["lsa_lane"] == .string("disabled"))

        // The sweep the reindex started runs on its own task; wait for the
        // process-wide guard to free, then nothing may be left to encode.
        var idle = false
        for _ in 0..<600 {
            if await ToolDispatcher.startReindex(kit: kit, handle: handle, now: now) == .running { idle = true; break }
            try await Task.sleep(for: .milliseconds(100))
        }
        #expect(idle, "the reindex's encode sweep ended")
    }
}
