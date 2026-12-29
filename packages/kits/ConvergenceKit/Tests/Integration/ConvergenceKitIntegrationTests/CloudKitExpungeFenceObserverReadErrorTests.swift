// CloudKitExpungeFenceObserverReadErrorTests.swift
//
// A refused fence read in the CloudKit storage observer aborts the capture and is reported through
// the real current-process OSLogStore. The probe types (ExpungeFenceProbe, ExpungeFenceAuthorizer)
// live in their own files; the fixtures stay private because the Federation suite uses the same names.

import Testing
import Foundation
import OSLog
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

// MARK: - Fixtures

private let fenceTable = CKSideSchema.outboundFenceTable
private let outboxTable = CKSideSchema.outboxTable

/// One application table, `items`, with an id and a title, for the Storage schema under test.
private let fixtureSchema = SchemaDeclaration(
    kitID: "TestKit",
    version: 1,
    tables: [
        TableDeclaration(
            name: "items",
            columns: [.uuid("id"), .text("title")],
            primaryKey: ["id"]
        )
    ]
)

/// InMemory storage with the `items` table and the CloudKit side schema.
private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await storage.open(schema: fixtureSchema)
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

/// A CloudKit engine over `storage` and `cloud`, enabled with `manifest`. Its background drain is
/// detached, so every push in a test is explicit.
private func startEngine(_ storage: any Storage, cloud: CloudZoneFake, manifest: SyncManifest) async throws -> CloudKitSyncEngine {
    let engine = CloudKitSyncEngine(containerIdentifier: nil)
    await engine.stateActor.setTestDatabase(cloud)
    try await engine.enable(manifest: manifest, storage: storage)
    await engine.stateActor.detachDrainDebouncer()
    return engine
}

/// A manifest over `items` in the fixture zone, with an outbound authorizer.
private func manifest(
    policy: ConflictPolicy,
    authorizer: any OutboundSyncAuthorizing
) -> SyncManifest {
    var built = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: TwoEstateFixture.manifest.zoneIdentifier,
        tables: [
            SyncedTable(name: "items", direction: .bidirectional, primaryKeyColumn: "id", conflictPolicy: policy)
        ]
    )
    built.outboundAuthorizer = authorizer
    return built
}

/// Upserts one row of `items` through `storage`.
private func writeItem(_ storage: any Storage, id: UUID, title: String) async throws {
    _ = try await storage.rowStore.upsert(
        table: "items",
        values: ["id": .uuid(id), "title": .text(title)],
        conflictColumns: ["id"]
    )
}

/// The title of the `items` row `id`, or nil when there is no row. The id is tried as text, which a
/// pulled row stores, and then as a UUID.
private func rowTitle(_ storage: any Storage, id: UUID) async throws -> String? {
    let byText = try await storage.rowStore.query(
        table: "items", where: .eq(Column(table: "items", name: "id"), .text(id.uuidString)))
    let row: StorageRow?
    if let first = byText.first {
        row = first
    } else {
        row = try await storage.rowStore.query(
            table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(id))).first
    }
    guard case .text(let title) = row?["title"] ?? .null else { return nil }
    return title
}

/// The row keys of every queued outbox entry, parked entries excluded.
private func queuedKeys(_ storage: any Storage) async throws -> Set<UUID> {
    Set(try await OutboxStore.readBatch(from: storage, limit: 100_000).compactMap { UUID(uuidString: $0.rowKey) })
}

/// The number of rows in side table `table` whose `primary_key` is `key`.
private func sideRowCount(_ storage: any Storage, table: String, key: UUID) async throws -> Int {
    let rows = try await storage.rowStore.query(table: table, where: nil)
    return rows.filter { row in
        switch row["primary_key"] {
        case .text(let text)?: return UUID(uuidString: text) == key
        case .uuid(let id)?: return id == key
        default: return false
        }
    }.count
}

@Suite("CloudKit expunge fence: a refused observer fence read aborts the capture and is logged")
struct CloudKitExpungeFenceObserverReadErrorTests {

    // slow: current-process OSLog enumeration reads the log store from the saved position to find the refusal.
    @Test func expunge_fence_observer_read_error_aborts_capture() async throws {
        let logs = try OSLogStore(scope: .currentProcessIdentifier)
        let position = logs.position(timeIntervalSinceEnd: 0)
        let category = "ConvergenceKitCloudKit.Engine"
        let canary = "expunge-fence-observer-refusal-" + UUID().uuidString
        Logger(subsystem: "com.mootx01.kit", category: category).notice("\(canary, privacy: .public)")
        let base = try await makeStorage()
        let probe = ExpungeFenceProbe(base: base, refusing: [
            .init(table: fenceTable, op: .query), .init(table: fenceTable, op: .count),
        ])
        let observed = ExpungeFenceAuthorizer()
        let engine = try await startEngine(probe, cloud: CloudZoneFake(),
            manifest: manifest(policy: .fieldLevelLWW, authorizer: observed))
        let key = UUID()
        try await writeItem(base, id: key, title: "source-committed")
        await observed.waitForCall()
        // A second notification's authorization is a FIFO processing barrier:
        // the first recordOutbound has already returned through its catch/log.
        try await writeItem(base, id: UUID(), title: "processing-barrier")
        await observed.waitForCall()
        try await engine.disable()
        #expect(try await rowTitle(base, id: key) == "source-committed")
        #expect(try await queuedKeys(base).isEmpty)
        let reads = probe.state.observations.filter {
            $0.call.table == fenceTable && ($0.bindings.contains(.text(key.uuidString))
                || $0.bindings.contains(.text(key.uuidString.lowercased())))
        }
        try #require(reads.count == 1, "the committed source notification reached a refused fence read")
        let transactionID = try #require(reads[0].transactionID)
        if case .serializable? = reads[0].isolation {} else { Issue.record("observer fence must be serializable") }
        #expect(probe.state.completions.contains { $0.transactionID == transactionID && $0.rolledBack })
        let protectedTables: Set<String> = [outboxTable, CKSideSchema.syncMetaTable, CKSideSchema.syncMetaColsTable]
        #expect(!probe.state.observations.contains {
            protectedTables.contains($0.call.table) && ![.query, .count].contains($0.call.op)
        }, "the refusal precedes every outbox, row-HLC and column-HLC write attempt")
        #expect(try await sideRowCount(base, table: CKSideSchema.syncMetaTable, key: key) == 0)
        #expect(try await sideRowCount(base, table: CKSideSchema.syncMetaColsTable, key: key) == 0)
        func reported() throws -> Bool {
            var sawCanary = false
            for entry in try logs.getEntries(at: position) {
                guard let log = entry as? OSLogEntryLog, log.subsystem == "com.mootx01.kit",
                      log.category == category else { continue }
                if log.composedMessage == canary { sawCanary = true }
                if sawCanary, log.composedMessage.contains("outbox append failed for") { return true }
            }
            return false
        }
        // Each enumeration reads the current-process store from the position saved before
        // the canary was logged, and holds a thread, so the checks are 100 ms apart.
        // The deadline only bounds a failure.
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        var sawFailure = try reported()
        while !sawFailure, ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(100))
            sawFailure = try reported()
        }
        #expect(sawFailure, "the existing observer error boundary must positively report the failure")
    }
}
