// FederationExpungeFenceObserverReadErrorTests.swift
//
// A refused fence read in the Federation observer aborts the capture and is reported in the real
// OSLog store. The probe types (RowOpProbeStorage, ExpungeFenceAuthorizer) live in their own files;
// the fixtures stay private because the CloudKit suite uses the same names.

import Testing
import Foundation
import OSLog
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Fixtures

private let fenceTable = FederationSyncEngine.outboundFenceTable
private let outboxTable = FederationSyncEngine.outboxTable

/// The `items` application table; `makeStorage` adds the Federation side schema.
private let fixtureSchema = SchemaDeclaration(
    kitID: "TestKit",
    version: 1,
    tables: [
        TableDeclaration(
            name: "items",
            columns: [.uuid("id"), .text("note"), .bitmap("flags")],
            primaryKey: ["id"]
        )
    ]
)

/// Holds every envelope handed to it in its recipient's inbox. Drain delivers the envelopes, so a
/// peer can pull what the sender pushed.
private final class ExpungeFenceRelay: Relay, @unchecked Sendable {
    private let lock = NSLock()
    private var inbox: [Data: [SignedEnvelope]] = [:]

    func send(to recipient: Data, message: SignedEnvelope) throws {
        lock.lock()
        defer { lock.unlock() }
        inbox[recipient, default: []].append(message)
    }

    func drain(for recipient: Data) -> [SignedEnvelope] {
        lock.lock()
        defer { lock.unlock() }
        let messages = inbox[recipient] ?? []
        inbox[recipient] = []
        return messages
    }
}

/// InMemory storage with the `items` table and the Federation side schema.
private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await storage.open(schema: fixtureSchema)
    try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
    return storage
}

/// A manifest over `items` with `policy` and an outbound authorizer.
private func manifest(policy: ConflictPolicy, authorizer: any OutboundSyncAuthorizing) -> SyncManifest {
    var built = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: "zone-test",
        tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy)]
    )
    built.outboundAuthorizer = authorizer
    return built
}

/// Upserts one `items` row through `storage`.
private func writeItem(_ storage: any Storage, id: UUID, note: String) async throws {
    _ = try await storage.rowStore.upsert(
        table: "items",
        values: ["id": .uuid(id), "note": .text(note), "flags": .bitmap(0)],
        conflictColumns: ["id"]
    )
}

/// The note of the `items` row `id`, or nil when there is no row.
private func rowNote(_ storage: any Storage, id: UUID) async throws -> String? {
    let rows = try await storage.rowStore.query(
        table: "items",
        where: .eq(Column(table: "items", name: "id"), .uuid(id))
    )
    guard case .text(let note) = rows.first?["note"] ?? .null else { return nil }
    return note
}

/// The row keys of every queued outbox entry.
private func queuedKeys(_ storage: any Storage) async throws -> Set<UUID> {
    let entries = try await FedOutboxStore.readBatch(from: storage, table: outboxTable)
    return Set(entries.compactMap { UUID(uuidString: $0.rowKey) })
}

/// The number of rows in side table `table` whose `primary_key` is `key`.
private func sideRows(_ storage: any Storage, table: String, key: UUID) async throws -> Int {
    let rows = try await storage.rowStore.query(table: table, where: nil)
    return rows.filter { row in
        guard case .text(let primaryKey) = row["primary_key"] else { return false }
        return UUID(uuidString: primaryKey) == key
    }.count
}

// MARK: - Suite

@Suite("Federation expunge fence: a refused observer fence read aborts the capture and is logged")
struct FederationExpungeFenceObserverReadErrorTests {

    // slow: current-process OSLog store enumeration from the saved position is polled until the log entry is visible.
    @Test func expunge_fence_observer_read_error_aborts_capture() async throws {
        let logs = try OSLogStore(scope: .currentProcessIdentifier)
        let position = logs.position(timeIntervalSinceEnd: 0)
        let category = "ConvergenceKitFederation.Engine"
        let canary = "expunge-fence-observer-refusal-" + UUID().uuidString
        Logger(subsystem: "com.mootx01.kit", category: category).notice("\(canary, privacy: .public)")
        let storage = try await makeStorage()
        let probe = RowOpProbeStorage(base: storage, refusing: [
            .init(table: fenceTable, op: .query), .init(table: fenceTable, op: .count),
        ])
        let observed = ExpungeFenceAuthorizer()
        let engine = FederationSyncEngine(relay: ExpungeFenceRelay())
        try await engine.enable(manifest: manifest(policy: .fieldLevelLWW, authorizer: observed), storage: probe)
        let key = UUID()
        try await writeItem(storage, id: key, note: "source-committed")
        await observed.waitForCall()
        // One FIFO observer consumes items. Reaching the second authorization
        // proves the first capture, including its refusal catch/log, has returned.
        try await writeItem(storage, id: UUID(), note: "processing-barrier")
        await observed.waitForCall()
        try await engine.disable()

        #expect(try await rowNote(storage, id: key) == "source-committed")
        #expect(try await queuedKeys(storage).isEmpty)
        let reads = probe.log.observations.filter { $0.call.table == fenceTable }
        #expect(reads.count == 2, "both committed source notifications reached a refused fence read")
        for read in reads {
            let transactionID = try #require(read.transactionID)
            if case .serializable? = read.isolation {} else { Issue.record("observer fence must be serializable") }
            #expect(probe.log.completions.contains { $0.transactionID == transactionID && $0.rolledBack })
        }
        let protectedTables: Set<String> = [outboxTable, FederationStateActor.fedSyncMetaTable,
                                           FederationStateActor.fedSyncMetaColsTable]
        #expect(!probe.log.observations.contains {
            protectedTables.contains($0.call.table) && ![.query, .count].contains($0.call.op)
        }, "the refusal must precede every outbox, row-HLC and column-HLC write attempt")
        #expect(try await sideRows(storage, table: FederationStateActor.fedSyncMetaTable, key: key) == 0)
        #expect(try await sideRows(storage, table: FederationStateActor.fedSyncMetaColsTable, key: key) == 0)

        func reported() throws -> Bool {
            var sawCanary = false
            for entry in try logs.getEntries(at: position) {
                guard let log = entry as? OSLogEntryLog, log.subsystem == "com.mootx01.kit",
                      log.category == category else { continue }
                if log.composedMessage == canary { sawCanary = true }
                if sawCanary, log.composedMessage.contains("federation recordOutbound: outbox append failed for") {
                    return true
                }
            }
            return false
        }
        // The deadline only bounds failure; avoid repeatedly enumerating the store without a pause.
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        var sawFailure = try reported()
        while !sawFailure, ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(200))
            sawFailure = try reported()
        }
        #expect(sawFailure, "the existing observer error boundary must positively report the failure")
    }
}
