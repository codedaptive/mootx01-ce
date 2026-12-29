// CloudKitTestSupportPublicTests.swift
//
// Proves the ConvergenceKitCloudKitTestSupport product is usable from outside the kit with
// plain imports, as CorpusKit's product integration tests use it: two caller-owned storages
// with a caller schema and manifest, one shared CloudZoneFake, and a scripted FaultInjector.
// The fixture detaches each engine's automatic outbox drain right after setUp, so a test
// decides when a push runs. This file deliberately has no @testable import.

import Testing
import Foundation
import ConvergenceKit
import ConvergenceKitCloudKit
import ConvergenceKitCloudKitTestSupport
import PersistenceKit
import PersistenceKitInMemory

@Suite("CloudKitTestSupport public surface: two estates over caller-owned storage")
struct CloudKitTestSupportPublicTests {

    // Deliberately not the fixture's default kit ("TestKit"), table ("items") or zone.
    private static let kitID = "ProbeKit"
    private static let table = "probe_notes"
    private static let zoneName = "CVK-PROBE-ZONE"

    private static let manifest = SyncManifest(
        kitID: kitID,
        schemaVersion: 1,
        zoneIdentifier: zoneName,
        tables: [
            SyncedTable(
                name: table,
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )
        ]
    )

    @Test("a row written on one caller-owned estate arrives on the other through the shared cloud")
    func customFixtureConvergesRowFromAToB() async throws {
        try await Self.withFixture(cloud: CloudZoneFake()) { estates in
            let fixture = estates.fixture
            let id = UUID()
            try await fixture.writeA(table: Self.table, row: [
                "id": .uuid(id),
                "body": .text("hello"),
            ])

            let pushed = try await fixture.engineA.push()
            let pulled = try await fixture.engineB.pull()

            #expect(pushed.pushed == 1)
            #expect(pulled.pulled == 1)
            #expect(pulled.conflicts == 0)
            let row = try await fixture.queryB(table: Self.table, id: id)
            #expect(row?["body"] == .text("hello"))
        }
    }

    @Test("an injected pull fault fails one pull, is consumed, and the retry delivers the row")
    func injectedPullFaultIsConsumedAndRecovers() async throws {
        let cloud = CloudZoneFake()
        try await Self.withFixture(cloud: cloud) { estates in
            let fixture = estates.fixture
            let id = UUID()
            try await fixture.writeA(table: Self.table, row: [
                "id": .uuid(id),
                "body": .text("faulted"),
            ])
            _ = try await fixture.engineA.push()

            let injector = FaultInjector()
            await injector.enqueue(.networkError(detail: "scripted timeout"), for: .fetchZoneChanges)
            await cloud.setFaults(injector)
            #expect(await injector.isEmpty == false, "the scripted fault is queued before the pull")

            let failure = try #require(await Self.pullError(fixture.engineB))
            #expect(Self.isTransportFailure(failure))
            #expect(await injector.isEmpty, "the one scripted fault is consumed by the faulted pull")
            #expect(try await fixture.queryB(table: Self.table, id: id) == nil,
                    "the faulted pull applies nothing")

            let retried = try await fixture.engineB.pull()
            #expect(retried.pulled == 1)
            #expect(try await fixture.queryB(table: Self.table, id: id)?["body"] == .text("faulted"))
        }
    }

    @Test("runConvergence reports the push on A and delivers the row to B")
    func runConvergenceReportsEstateCounts() async throws {
        try await Self.withFixture(cloud: CloudZoneFake()) { estates in
            let fixture = estates.fixture
            let id = UUID()
            try await fixture.writeA(table: Self.table, row: [
                "id": .uuid(id),
                "body": .text("report"),
            ])

            let report = try await fixture.runConvergence(rounds: 1)

            #expect(report.pushedA == 1)
            #expect(report.pushedB == 0)
            #expect(report.totalPushed == 1)
            #expect(try await fixture.queryB(table: Self.table, id: id)?["body"] == .text("report"))
        }
    }

    @Test("after detach, an automatic push cannot consume an armed fault; only the explicit push does")
    func detachedFixtureLeavesArmedFaultForExplicitPush() async throws {
        let cloud = CloudZoneFake()
        try await Self.withFixture(cloud: cloud) { estates in
            let fixture = estates.fixture
            await fixture.detachAutomaticPush()

            let id = UUID()
            let injector = FaultInjector()
            await injector.enqueue(.partialBatchFailure(count: 1), for: .modifyRecords)
            await cloud.setFaults(injector)

            try await fixture.writeA(table: Self.table, row: [
                "id": .uuid(id),
                "body": .text("pending"),
            ])
            #expect(await injector.isEmpty == false,
                    "no push ran after the write, so the armed fault is still queued")
            #expect(try await OutboxStore.readBatch(from: estates.storageA).count == 1,
                    "the write is queued once")

            let failed = try await fixture.engineA.push()
            #expect(failed.pushed == 0, "the per-record failure confirms nothing")
            #expect(await injector.isEmpty, "the explicit push consumed the one armed fault")
            #expect(try await OutboxStore.readBatch(from: estates.storageA).count == 1,
                    "the failed entry stays queued")
            #expect(try await fixture.queryB(table: Self.table, id: id) == nil,
                    "the failed record never reached the cloud")

            let retried = try await fixture.engineA.push()
            #expect(retried.pushed == 1, "the retry push delivers the queued entry")
            let pulled = try await fixture.engineB.pull()
            #expect(pulled.pulled == 1)
            #expect(try await fixture.queryB(table: Self.table, id: id)?["body"] == .text("pending"))
        }
    }

    // MARK: - Helpers

    /// The fixture under test and the storage handles a test reads directly.
    private struct Estates {
        let fixture: TwoEstateFixture
        let storageA: any Storage
    }

    /// A caller-owned in-memory estate whose schema declares only the probe table.
    private static func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: kitID,
            version: 1,
            tables: [
                TableDeclaration(
                    name: table,
                    columns: [
                        .uuid("id"),
                        ColumnDeclaration(name: "body", type: .text, nullable: true),
                    ],
                    primaryKey: ["id"]
                ),
            ],
            indices: [],
            migrations: []
        ))
        return storage
    }

    /// Builds two estates over `cloud` with the probe manifest and detaches the drain.
    /// After setup succeeds, runs `body` and attempts engine cleanup on return or error;
    /// cleanup errors are suppressed when propagating an earlier error.
    private static func withFixture<T>(
        cloud: CloudZoneFake,
        _ body: (Estates) async throws -> T
    ) async throws -> T {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let fixture = TwoEstateFixture(
            storageA: storageA,
            storageB: storageB,
            cloud: cloud,
            manifestA: manifest,
            manifestB: manifest
        )
        try await fixture.setUp()
        await fixture.detachAutomaticPush()
        do {
            let result = try await body(Estates(fixture: fixture, storageA: storageA))
            try await disable(fixture)
            return result
        } catch {
            try? await disable(fixture)
            throw error
        }
    }

    private static func disable(_ fixture: TwoEstateFixture) async throws {
        try await fixture.engineA.disable()
        try await fixture.engineB.disable()
    }

    /// The `SyncError` that `engine.pull()` throws, or nil when the pull succeeds.
    private static func pullError(_ engine: CloudKitSyncEngine) async -> SyncError? {
        do {
            _ = try await engine.pull()
            return nil
        } catch {
            return error as? SyncError
        }
    }

    /// Whether `error` is `SyncError.transportFailure`, whatever its detail.
    private static func isTransportFailure(_ error: SyncError) -> Bool {
        if case .transportFailure = error { return true }
        return false
    }
}
