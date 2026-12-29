import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import VaultKit

// Over 150 lines: one suite for phases 5 and 6 of the import pipeline; three tests use the fixture seed file, two write their own.

// The windowed bulk write (phase 5) and the relationship pass (phase 6).
@Suite("JsonImportBridge import pipeline (write + relationships)")
struct JsonImportWriteTests: JsonImportSeedFileSuite {

    static let estateOwner = "jsonimportbridge-tests"
    static let seedFilePrefix = "jsonimport-test-"

    /// Each test's one instant for its imports and recalls; after openEstate's
    /// open instant and at or after every capture a test files.
    private static let now = Date(timeIntervalSince1970: 1_790_000_000)

    @Test("fixture seed lands with exact drawer/fact/tunnel counts")
    func fixtureRoundTrip() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        let report = try await bridge.importSeed(
            at: Self.fixtureSeedURL, into: handle, now: Self.now)

        #expect(report.seedName == "fixture-valid-seed")
        #expect(report.drawersWritten == 3)
        #expect(report.factsWritten == 2)
        #expect(report.tunnelsCreated == 2)

        // Drawers landed with explicit event times (not `now`).
        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, limit: 100),
            now: Self.now)
        #expect(drawers.count == 3)
        let r1 = try #require(drawers.first {
            $0.lineageID == DrawerMapping.lineageID(forStableSourceKey: "r0001")
        })
        #expect(r1.eventTime == ISO8601DateFormatter().date(from: "2026-01-03T09:00:00Z"))

        // Facts landed anchored to their records' drawers.
        let facts = try await kit.recallKGFacts(handle)
        #expect(facts.count == 2)
        let thursday = try #require(facts.first { $0.object == "Thursday" })
        #expect(thursday.sourceDrawerID == r1.id)
        #expect(thursday.subject == "planning meeting")

        // Tunnels landed with drawer endpoints and the generated default
        // label for the unlabeled one. The unlabeled tunnel's source is
        // r0002, which omits `wing` and therefore lands in the estate
        // DEFAULT wing — resolve it rather than assuming a name.
        let r2 = try #require(drawers.first {
            $0.lineageID == DrawerMapping.lineageID(forStableSourceKey: "r0002")
        })
        let r2Names = try await kit.resolveNodeNames(handle, parentNodeIds: [r2.parentNodeId])
        let defaultWingName = try #require(r2Names[r2.parentNodeId]?.wing)

        let benchmarkTunnels = try await kit.recallTunnels(handle, wing: "Benchmark")
        #expect(benchmarkTunnels.contains { $0.kind == .supersedes && $0.label == "reschedule chain" })
        let defaultWingTunnels = try await kit.recallTunnels(handle, wing: defaultWingName)
        #expect(defaultWingTunnels.contains {
            $0.kind == .references
                && $0.label == "\(defaultWingName)/supersession/chains -> Benchmark/supersession/chains"
        })
    }

    @Test("a seed spanning two write windows commits both windows")
    func twoWindowWrite() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        // 5 records at an internal window size of 2 → 3 windows (2+2+1).
        let records = (1...5).map {
            #"{"id": "w\#($0)", "content": "window record \#($0)", "event_time": "2026-01-01T00:00:0\#($0)Z", "room": "rm"}"#
        }.joined(separator: ",")
        let url = try tempSeedFile(
            #"{"format_version": 1, "name": "two-window", "records": [\#(records)]}"#)
        defer { try? FileManager.default.removeItem(at: url) }

        let report = try await bridge.importSeed(
            at: url, into: handle, defaultWing: nil, now: Self.now,
            progress: nil, mode: .foreground, windowSize: 2)

        #expect(report.drawersWritten == 5)
        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 100),
            now: Self.now)
        #expect(drawers.count == 5)
    }

    @Test("default wing routes records that omit wing")
    func defaultWingApplied() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        _ = try await bridge.importSeed(
            at: Self.fixtureSeedURL, into: handle,
            defaultWing: "SeedWing", now: Self.now)

        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 100),
            now: Self.now)
        let r2 = try #require(drawers.first {
            $0.lineageID == DrawerMapping.lineageID(forStableSourceKey: "r0002")
        })
        let names = try await kit.resolveNodeNames(handle, parentNodeIds: [r2.parentNodeId])
        #expect(names[r2.parentNodeId]?.wing == "SeedWing")
    }

    @Test("lineage collision performs ZERO writes — never a partial estate")
    func zeroWritesOnCollision() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        // Occupy r0002's lineage before the import.
        _ = try await kit.capture(handle, CaptureFrame(
            content: "occupies r0002",
            channel: .importedFile,
            room: "rm",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "test",
            embeddingModelID: "no-embedding",
            lineageID: DrawerMapping.lineageID(forStableSourceKey: "r0002")), now: Date(timeIntervalSince1970: 1_790_000_000))

        do {
            _ = try await bridge.importSeed(
                at: Self.fixtureSeedURL, into: handle, now: Self.now)
            Issue.record("expected lineage-collision error")
        } catch let VaultKitError.adapterError(message) {
            #expect(message.contains("\"r0002\""), "got: \(message)")
        }

        // ZERO writes: only the pre-existing drawer, no facts, no tunnels.
        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 100),
            now: Self.now)
        #expect(drawers.count == 1)
        let facts = try await kit.recallKGFacts(handle)
        #expect(facts.isEmpty)
        let tunnels = try await kit.recallTunnels(handle, wing: "Benchmark")
        #expect(tunnels.isEmpty)
    }

    @Test("an invalid seed file performs ZERO writes")
    func zeroWritesOnInvalidFile() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        // Valid JSON, invalid schema (dangling tunnel endpoint) — the
        // validator must reject BEFORE any estate work.
        let url = try tempSeedFile("""
            {"format_version": 1, "name": "bad", "records": [
              {"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}],
             "tunnels": [{"from": "r1", "to": "r999", "kind": "references"}]}
            """)
        defer { try? FileManager.default.removeItem(at: url) }

        do {
            _ = try await bridge.importSeed(at: url, into: handle, now: Self.now)
            Issue.record("expected validation error")
        } catch let VaultKitError.seedFileInvalid(message) {
            #expect(message.contains("\"r999\""), "got: \(message)")
        }

        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 100),
            now: Self.now)
        #expect(drawers.isEmpty)
    }
}
