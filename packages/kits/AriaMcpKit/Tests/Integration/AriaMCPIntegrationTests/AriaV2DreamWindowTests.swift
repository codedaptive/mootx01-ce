import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitSQLite
@testable import AriaMCP

/// Forwards to the production reader and records the targets of the recall
/// traces the daemon was given.
private struct RecordingReader: DreamingSubstrateReader {
    let inner: EstateDreamingReader
    let log: TargetLog

    func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] {
        let traces = try await inner.recentRecallTraces(since: since, now: now)
        await log.append(traces.map(\.target))
        return traces
    }
    func drainDreamingWindow() async throws -> [[String]] { try await inner.drainDreamingWindow() }
    func existingTunnels() async throws -> [Tunnel] { try await inner.existingTunnels() }
    func dreamedActiveTunnels() async throws -> [Tunnel] { try await inner.dreamedActiveTunnels() }
}

private actor TargetLog {
    private(set) var targets: [String] = []
    func append(_ more: [String]) { targets.append(contentsOf: more) }
}

@Suite("moot_dream reward window", .scratchDirectory)
struct AriaV2DreamWindowTests {

    @Test("the dream cycle reads [now - tick interval, now] at the full millisecond",
          arguments: [nil, DreamingPolicy(tickIntervalMs: 120_000)] as [DreamingPolicy?])
    func alphaReadsTheDaemonWindow(seed: DreamingPolicy?) async throws {
        let policy = seed ?? .default
        let nowMs = 1_791_220_950_700
        let lower = nowMs - policy.tickIntervalMs
        let now = Date(timeIntervalSince1970: Double(nowMs) / 1_000)
        let dir = ScratchDirectory.active
            .appendingPathComponent("aria_v2_dream_window_\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dream-window-test")
        let url = dir.appendingPathComponent("estate.sqlite")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        ))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let traces: [(String, String, Int)] = [
            ("t-before", "drawer-before", lower - 1_000),
            ("t-edge-early", "drawer-edge-early", lower - 500),
            ("t-edge", "drawer-edge", lower),
            ("t-mid", "drawer-mid", lower + policy.tickIntervalMs / 2),
            ("t-now-early", "drawer-now-early", nowMs - 500),
            ("t-now", "drawer-now", nowMs),
            ("t-after", "drawer-after", nowMs + 200),
        ]
        try await estate.insertRecallTraces(traces.map { id, target, at in
            RecallTraceItem(id: id, target: target, recalledAt: Date(timeIntervalSince1970: Double(at) / 1_000))
        }, now: now)

        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)

        let log = TargetLog()
        let daemon = NeuronKit.dreamingDaemon(
            reader: RecordingReader(inner: EstateDreamingReader(handle: handle, kit: kit), log: log),
            sink: EstateDreamingSink(handle: handle, kit: kit),
            policyStore: InMemoryDreamingPolicyStore(seed))
        try await daemon.loadPersistedPolicy()
        _ = try await daemon.triggerDreamingCycle(
            now: now, sessionID: "0f1e2d3c-4b5a-4697-8877-665544332211")

        #expect(await log.targets.sorted() == ["drawer-edge", "drawer-mid", "drawer-now", "drawer-now-early"])
    }
}
