// CloudKitExpungeFenceTests.swift
//
// The CloudKit expunge fence (S-259). A fence is a durable (table, row key) entry in
// `_ck_outbound_fence`, written by `OutboundFenceStore.fenceEntries` in the caller's transaction.
// Once a key is fenced, no outbound enqueue path appends it: the observer and both
// `OutboxStore.append` overloads check the fence in the same transaction as the append, and
// `remintAll` does not reinsert a fenced entry. A push re-checks the fence after authorization, as
// its last step before the CloudKit save, drops fenced records from the batch (denied tombstones
// included) and deletes their queued rows. A fence read or delete error fails the push or the append.
//
// Observer barrier. The storage observer runs on its own task, and `disable()` cancels and awaits
// it, so a capture it has started finishes before `disable()` returns, once its outbound
// authorizer returns. `ExpungeFenceProbe`
// announces each completed transaction that read the fence, and `settle` waits for one
// completion per observed row. Counting transactions rather than reads prevents a store's second
// check of the same key from satisfying another row's barrier.
//
// Federation twins: `ExpungeFenceTests`, with the same names. CloudKit-only gates: a drop of active
// and parked entries, and a remint that does not reinsert a fenced entry.
//
// One suite, so the file runs past 300 lines: its tests share the file-private `makeStorage`, which
// cannot become internal without colliding with 8 same-signature file-private copies in this target.
// The probe, its state, the authorizer, the schema, the setup helpers and the checks (`settle` among
// them) are in the ExpungeFence*.swift files beside it.

import Testing
import Foundation
import CloudKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

/// InMemory storage with the `items` and `other` tables and the CloudKit side schema.
private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    try await storage.open(schema: fixtureSchema)
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

// MARK: - Suite

@Suite("CloudKit expunge fence: a fenced key is never enqueued, never pushed, and survives restart")
struct CloudKitExpungeFenceTests {

    // MARK: Erasure before the notification is handled

    @Test func expunge_fence_delayed_insert_is_never_queued_or_sent() async throws {
        let base = try await makeStorage()
        let cloud = CloudZoneFake()
        let holder = ExpungeFenceAuthorizer(holdFirst: true)
        let probe = ExpungeFenceProbe(base: base)
        let engine = try await startEngine(probe, cloud: cloud, manifest: manifest(authorizer: holder))
        let key = UUID()

        try await writeItem(base, id: key, title: "delayed")
        await holder.waitForCall()                       // the observer holds the insert before its enqueue
        _ = try await expunge(base, keys: [key])         // the erasure commits while that insert is held
        holder.release()
        try await settle(probe, afterFenceReads: 1)      // the observer's check and transaction have ended

        #expect(try await fencedKeys(base).contains(key))
        #expect(try await queuedKeys(base).isEmpty, "the held insert is not appended after the erasure")
        #expect(try await engine.push().pushed == 0)
        let names = await recordNames(cloud)
        #expect(names.isEmpty, "the held insert is never sent")
        try await engine.disable()
    }

    @Test(arguments: [true, false])
    func expunge_fence_built_batch_is_filtered_after_authorization(permitted: Bool) async throws {
        let base = try await makeStorage()
        let key = UUID()
        try await OutboxStore.append(entry: queuedEntry(key: key), to: base)
        let cloud = CloudZoneFake()
        let holder = ExpungeFenceAuthorizer(permits: permitted, holdFirst: true)
        let engine = try await startEngine(base, cloud: cloud, manifest: manifest(authorizer: holder))

        let push = Task { try await engine.push() }
        await holder.waitForCall()                       // the batch is built; its entry is in authorization
        _ = try await expunge(base, keys: [key])         // the erasure commits after the batch was built
        holder.release()
        let receipt = try await push.value

        #expect(receipt.pushed == 0)
        let names = await recordNames(cloud)
        #expect(names.isEmpty, "the built batch is filtered before its handoff, permitted or denied")
        #expect(try await queuedKeys(base).isEmpty)
        try await engine.disable()
    }

    // MARK: Local writes to a fenced key

    @Test func expunge_fence_scrub_update_is_not_queued() async throws {
        let base = try await makeStorage()
        let erased = UUID(), kept = UUID()
        try await writeItem(base, id: erased, title: "before-erasure")
        #expect(try await fence(base, keys: [erased]) == 1)

        let probe = ExpungeFenceProbe(base: base)
        let engine = try await startEngine(probe, cloud: CloudZoneFake(), manifest: manifest())
        try await writeItem(base, id: kept, title: "control")       // an unfenced insert queues
        try await writeItem(base, id: erased, title: "scrubbed")     // the fenced key's local update must not
        try await settle(probe, afterFenceReads: 2)
        try await engine.disable()

        #expect(try await queuedKeys(base) == [kept])
        #expect(try await rowTitle(base, id: erased) == "scrubbed", "the local scrub still writes the row")
    }

    @Test func expunge_fence_field_lww_does_not_requeue_or_restamp() async throws {
        let base = try await makeStorage()
        let erased = UUID(), kept = UUID()
        try await writeItem(base, id: erased, title: "before-erasure")
        #expect(try await fence(base, keys: [erased]) == 1)

        let probe = ExpungeFenceProbe(base: base)
        let engine = try await startEngine(probe, cloud: CloudZoneFake(),
                                           manifest: manifest(policy: .fieldLevelLWW))
        try await writeItem(base, id: kept, title: "control")
        try await writeItem(base, id: erased, title: "scrubbed")
        try await settle(probe, afterFenceReads: 2)
        try await engine.disable()

        #expect(try await queuedKeys(base) == [kept])
        #expect(try await sideRowCount(base, table: CKSideSchema.syncMetaColsTable, key: kept) > 0,
                "the control write stamps its column HLCs")
        #expect(try await sideRowCount(base, table: CKSideSchema.syncMetaColsTable, key: erased) == 0,
                "the fenced key's column HLCs are not restamped")
        #expect(try await sideRowCount(base, table: CKSideSchema.syncMetaTable, key: erased) == 0,
                "the fenced key's row HLC is not restamped")
    }

    // MARK: Restart and re-add

    @Test func expunge_fence_survives_storage_reopen() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("expunge-fence-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let estateID = UUID()
        let erased = UUID(), kept = UUID()

        let first = try await openSQLite(url, estateID: estateID)
        try await writeItem(first, id: erased, title: "before-erasure")
        #expect(try await fence(first, keys: [erased]) == 1)
        await first.close()

        let second = try await openSQLite(url, estateID: estateID)
        #expect(try await fencedKeys(second) == [erased], "the fence is durable across the reopen")
        let probe = ExpungeFenceProbe(base: second)
        let engine = try await startEngine(probe, cloud: CloudZoneFake(), manifest: manifest())
        try await writeItem(second, id: erased, title: "scrubbed")
        try await writeItem(second, id: kept, title: "control")
        try await settle(probe, afterFenceReads: 2)
        try await engine.disable()

        #expect(try await queuedKeys(second) == [kept], "the fenced key is not queued after the reopen")
        await second.close()
    }

    @Test func expunge_fence_readd_with_new_key_syncs() async throws {
        let base = try await makeStorage()
        let peerBase = try await makeStorage()
        let cloud = CloudZoneFake()
        let erased = UUID(), fresh = UUID()
        #expect(try await fence(base, keys: [erased]) == 1)

        let probe = ExpungeFenceProbe(base: base)
        let sender = try await startEngine(probe, cloud: cloud, manifest: manifest())
        try await writeItem(base, id: erased, title: "erased")
        try await writeItem(base, id: fresh, title: "readded")
        try await settle(probe, afterFenceReads: 2)

        #expect(try await sender.push().pushed == 1)
        let sent = await recordNames(cloud)
        #expect(sent == [fresh.uuidString], "only the new key is sent")
        let peer = try await startEngine(peerBase, cloud: cloud, manifest: manifest())
        _ = try await peer.pull()
        #expect(try await rowTitle(peerBase, id: fresh) == "readded", "a new key syncs after the fence")
        #expect(try await rowTitle(peerBase, id: erased) == nil, "the fenced key does not reach the peer")
        try await peer.disable()
        try await sender.disable()
    }

    // MARK: Read and delete errors

    @Test func expunge_fence_read_error_fails_push() async throws {
        let base = try await makeStorage()
        let key = UUID()
        try await OutboxStore.append(entry: queuedEntry(key: key), to: base)
        let cloud = CloudZoneFake()
        let probe = ExpungeFenceProbe(base: base, refusing: [
            .init(table: fenceTable, op: .query),
            .init(table: fenceTable, op: .count),
        ])
        let engine = try await startEngine(probe, cloud: cloud, manifest: manifest())

        do {
            _ = try await engine.push()
            Issue.record("push was expected to fail on the fence read")
        } catch let error as SyncError {
            #expect(isTransportFailure(error), "a fence read failure is a transport failure, got \(error)")
        }
        let names = await recordNames(cloud)
        #expect(names.isEmpty, "nothing is handed to the transport")
        #expect(try await queuedKeys(base) == [key], "the entry stays queued")
        try await engine.disable()
    }

    @Test func expunge_fence_delete_error_fails_push() async throws {
        let base = try await makeStorage()
        let key = UUID()
        try await OutboxStore.append(entry: queuedEntry(key: key), to: base)
        #expect(try await fence(base, keys: [key]) == 1)
        let cloud = CloudZoneFake()
        let probe = ExpungeFenceProbe(base: base, refusing: [
            .init(table: outboxTable, op: .delete),
            .init(table: outboxTable, op: .deleteSync),
        ])
        let engine = try await startEngine(probe, cloud: cloud, manifest: manifest())

        do {
            _ = try await engine.push()
            Issue.record("push was expected to fail on the fenced row's delete")
        } catch let error as SyncError {
            #expect(isTransportFailure(error), "a delete failure is a transport failure, got \(error)")
        }
        let names = await recordNames(cloud)
        #expect(names.isEmpty, "nothing is handed to the transport")
        #expect(try await queuedKeys(base) == [key], "the fenced row stays queued when its delete fails")
        try await engine.disable()
    }

    @Test(arguments: [false, true])
    func expunge_fence_read_error_aborts_append(viaTransaction: Bool) async throws {
        let base = try await makeStorage()
        let probe = ExpungeFenceProbe(base: base, refusing: [
            .init(table: fenceTable, op: .query),
            .init(table: fenceTable, op: .count),
        ])
        let entry = try queuedEntry(key: UUID())
        do {
            try await appendEntry(entry, to: probe, viaTransaction: viaTransaction)
            Issue.record("the append was expected to throw the fence read's refusal")
        } catch {
            #expect(ExpungeFenceProbe.isProbeRefusal(error), "expected the probe's refusal, got \(error)")
        }
        #expect(try await queuedKeys(base).isEmpty, "the append commits nothing")
    }

    // MARK: Fence write contract

    @Test func expunge_fence_empty_keys_touch_no_storage() async throws {
        let base = try await makeStorage()
        let probe = ExpungeFenceProbe(base: base)
        let fenced = try await probe.transaction(isolation: .serializable) { txn in
            try await OutboundFenceStore.fenceEntries(tableName: "items", rowKeys: [], in: txn, sideTable: fenceTable)
        }
        #expect(fenced == 0)
        #expect(probe.log.calls.isEmpty, "an empty key list reaches no row operation: \(probe.log.calls)")
        #expect(try await fencedKeys(base).isEmpty)
    }

    @Test func expunge_fence_matches_either_uuid_spelling() async throws {
        let base = try await makeStorage()
        let k1 = UUID(), k2 = UUID(), k3 = UUID()
        #expect(try await fence(base, keys: [k1]) == 1)
        #expect(try await fence(base, keys: [k1]) == 0, "a key already fenced is not newly fenced")
        // A row already stored in the uppercase spelling (Swift's form) counts as fenced.
        _ = try await base.rowStore.insertSync(table: fenceTable, values: [
            "table_name": .text("items"),
            "row_key": .text(k2.uuidString),
        ])
        #expect(try await fence(base, keys: [k2]) == 0)
        #expect(try await fence(base, keys: [k3, k3]) == 1, "a duplicate logical key is counted once")

        for key in [k1, k2, k3] {
            for spelling in [key.uuidString, key.uuidString.lowercased()] {
                try await appendEntry(try queuedEntry(key: key, spelling: spelling), to: base, viaTransaction: false)
            }
        }
        #expect(try await queuedKeys(base).isEmpty, "both spellings of a fenced key are refused")
    }

    @Test func expunge_fence_more_than_900_keys_are_chunked() async throws {
        let base = try await makeStorage()
        let probe = ExpungeFenceProbe(base: base)
        // 450 keys bind 2 × 450 spellings + 1 table name = 901 values, past the 900
        // ceiling. A statement takes (900 - 1) / 2 = 449 keys (OutboundFenceStore
        // keysPerChunk), so 450 is the smallest input that needs a second statement.
        let keyCount = 450
        let keys = (0..<keyCount).map { _ in UUID() }
        #expect(try await fence(probe, keys: keys) == keyCount)
        let statements = probe.state.observations.filter { $0.call.table == fenceTable }
        let reads = statements.filter { $0.call.op == .query || $0.call.op == .count }
        #expect(reads.count > 1, "this input must cross a statement boundary")
        #expect(statements.filter { $0.call.op == .insertSync }.count == keyCount)
        for statement in statements {
            #expect(statement.bindings.contains(.text("items")), "table_name counts towards the binding ceiling")
            #expect(statement.bindings.count <= 900, "fence statements bind at most 900 TOTAL, not 901")
        }
        for read in reads { #expect(read.bindings.count - 1 <= 899) }
        #expect(try await base.rowStore.count(table: fenceTable, where: nil) == keyCount)
        #expect(try await fence(base, keys: keys) == 0, "a second pass finds every key already fenced")
        try await appendEntry(try queuedEntry(key: keys[keyCount - 1]), to: base, viaTransaction: false)
        #expect(try await queuedKeys(base).isEmpty, "a key from the last chunk is refused")
    }

    @Test func expunge_fence_rollback_restores_fence_and_outbox() async throws {
        let base = try await makeStorage()
        let key = UUID()
        let original = try queuedEntry(key: key, title: "original")
        try await OutboxStore.append(entry: original, to: base)
        do {
            try await base.transaction(isolation: .serializable) { txn in
                _ = try await OutboundFenceStore.fenceEntries(
                    tableName: "items", rowKeys: [key], in: txn, sideTable: fenceTable)
                _ = try await OutboxStore.deleteEntries(tableName: "items", rowKeys: [key], in: txn)
                throw ExpungeFenceRollback()
            }
            Issue.record("the transaction was expected to roll back")
        } catch is ExpungeFenceRollback {}

        #expect(try await fencedKeys(base).isEmpty, "the fence rolls back with its transaction")
        #expect(try await OutboxStore.readBatch(from: base).map(\.id) == [original.id],
                "the dropped entry is restored")
        // The key is not fenced: a newer write replaces the restored entry.
        let newer = try queuedEntry(key: key, time: 2_000, title: "newer")
        try await OutboxStore.append(entry: newer, to: base)
        #expect(try await OutboxStore.readBatch(from: base).map(\.id) == [newer.id])
    }

    // MARK: Enqueue transaction

    @Test func expunge_fence_check_shares_append_transaction() async throws {
        let base = try await makeStorage()
        let key = UUID()
        // Holds the observer's outbox insert, which runs after its fence check inside its enqueue transaction.
        let probe = ExpungeFenceProbe(base: base, holding: [
            .init(table: outboxTable, op: .insert),
            .init(table: outboxTable, op: .insertSync),
        ])
        let engine = try await startEngine(probe, cloud: CloudZoneFake(), manifest: manifest(policy: .fieldLevelLWW))
        try await writeItem(base, id: key, title: "racing")
        await probe.waitUntilHeld()                      // the enqueue transaction is open at its append
        let erasure = Task { try await expunge(base, keys: [key]) }
        probe.releaseHold()
        let outcome = try await erasure.value
        try await engine.disable()

        try expectAppendTransaction(probe.state.observations, metadataTables: [
            CKSideSchema.syncMetaTable, CKSideSchema.syncMetaColsTable,
        ])
        #expect(outcome.dropped == 1, "the erasure runs after the enqueue commits, so it drops that entry")
        #expect(try await queuedKeys(base).isEmpty)
        #expect(try await fencedKeys(base) == [key])
    }

    @Test(arguments: [false, true])
    func expunge_fence_direct_append_cannot_bypass(viaTransaction: Bool) async throws {
        let base = try await makeStorage()
        let key = UUID()
        #expect(try await fence(base, keys: [key]) == 1)
        let probe = ExpungeFenceProbe(base: base)
        try await appendEntry(try queuedEntry(key: key), to: probe, viaTransaction: viaTransaction)
        #expect(try await queuedKeys(base).isEmpty, "a fenced key is appended by neither overload")
        #expect(try await OutboxStore.readBatch(from: base).isEmpty)
        let blocked = probe.state.observations.filter { $0.call.table == fenceTable }
        try #require(!blocked.isEmpty)
        for read in blocked {
            #expect(read.transactionID != nil)
            if case .serializable? = read.isolation {} else { Issue.record("blocked append must check in a serializable transaction") }
        }
        let mark = probe.state.observations.count
        let control = UUID()
        try await appendEntry(try queuedEntry(key: control), to: probe, viaTransaction: viaTransaction)
        try expectAppendTransaction(Array(probe.state.observations.dropFirst(mark)))
        #expect(try await queuedKeys(base) == [control])
    }

    // MARK: Push

    @Test func expunge_fence_mixed_batch_preserves_survivors() async throws {
        let base = try await makeStorage()
        let fenced = UUID(), first = UUID(), second = UUID()
        try await OutboxStore.append(entry: queuedEntry(key: fenced, time: 1_000), to: base)
        try await OutboxStore.append(entry: queuedEntry(key: first, time: 1_001), to: base)
        try await OutboxStore.append(entry: queuedEntry(key: second, time: 1_002), to: base)
        // Fence only: the queued row stays, so the push has to filter it and delete it.
        #expect(try await fence(base, keys: [fenced]) == 1)

        let cloud = CloudZoneFake()
        let sender = try await startEngine(base, cloud: cloud, manifest: manifest())
        let receipt = try await sender.push()

        #expect(receipt.pushed == 2)
        let names = await recordNames(cloud)
        #expect(names == [first.uuidString, second.uuidString], "the survivors are sent, the fenced record is not")
        #expect(try await queuedKeys(base).isEmpty, "the fenced row is deleted and the survivors are confirmed")
        try await sender.disable()
    }

    @Test func expunge_fence_all_filtered_completes_once() async throws {
        let base = try await makeStorage()
        let key = UUID()
        try await OutboxStore.append(entry: queuedEntry(key: key), to: base)
        #expect(try await fence(base, keys: [key]) == 1)

        let cloud = CloudZoneFake()
        let engine = try await startEngine(base, cloud: cloud, manifest: manifest())
        let events = await engine.subscribeAttached()
        let receipt = try await engine.push()

        #expect(receipt.pushed == 0 && receipt.pulled == 0 && receipt.conflicts == 0)
        let names = await recordNames(cloud)
        #expect(names.isEmpty, "a batch filtered to nothing sends no record")
        #expect(try await queuedKeys(base).isEmpty)
        try await engine.disable()
        var completed: [SyncReceipt] = []
        for await event in events {
            if case .pushCompleted(let value) = event { completed.append(value) }
        }
        #expect(completed.count == 1, "a push whose batch is filtered to nothing completes exactly once")
    }

    @Test func expunge_fence_is_scoped_by_table() async throws {
        let base = try await makeStorage()
        let key = UUID()
        // Legacy record IDs collide across tables. Put the fenced record last,
        // with a higher HLC, so sending it cannot be hidden by the surviving save.
        try await OutboxStore.append(entry: queuedEntry(table: "items", key: key, time: 2_000), to: base)
        try await OutboxStore.append(entry: queuedEntry(table: "other", key: key, time: 1_000), to: base)
        #expect(try await fence(base, table: "items", keys: [key]) == 1)

        let cloud = CloudZoneFake()
        let sender = try await startEngine(base, cloud: cloud, manifest: manifest(tables: ["items", "other"]))
        #expect(try await sender.push().pushed == 1)

        let types = await recordTypes(cloud)
        #expect(types.map { $0.hasSuffix("_other") } == [true], "only the unfenced table's record is sent")
        #expect(try await queuedKeys(base).isEmpty)
        try await sender.disable()
    }

    @Test func expunge_fence_before_commit_send_is_permitted() async throws {
        let base = try await makeStorage()
        let key = UUID()
        try await OutboxStore.append(entry: queuedEntry(key: key), to: base)
        let cloud = CloudZoneFake()
        let sender = try await startEngine(base, cloud: cloud, manifest: manifest())
        #expect(try await sender.push().pushed == 1)                 // the final read precedes the erasure
        let sentBeforeErasure = await recordNames(cloud)
        #expect(sentBeforeErasure == [key.uuidString])

        let erasure = try await expunge(base, keys: [key])
        #expect(erasure.fenced == 1)
        let sentAfterErasure = await recordNames(cloud)
        #expect(sentAfterErasure == [key.uuidString], "a send made before the commit is not recalled")
        #expect(try await queuedKeys(base).isEmpty)
        try await sender.disable()
    }

    @Test(arguments: [0, 1])
    func expunge_fence_mixed_batch_failure_preserves_survivors(acceptedSurvivors: Int) async throws {
        let base = try await makeStorage()
        let erased = UUID(), keptA = UUID(), keptB = UUID()
        let erasedEntry = try queuedEntry(key: erased, time: 1_000)
        let survivors = [try queuedEntry(key: keptA, time: 1_001), try queuedEntry(key: keptB, time: 1_002)]
        for entry in [erasedEntry] + survivors { try await OutboxStore.append(entry: entry, to: base) }
        #expect(try await fence(base, keys: [erased]) == 1)
        let cloud = CloudZoneFake()
        let faults = FaultInjector()
        let failedCount = 2 - acceptedSurvivors
        await faults.enqueue(.partialBatchFailure(count: failedCount), for: .modifyRecords)
        await cloud.setFaults(faults)
        let engine = try await startEngine(base, cloud: cloud, manifest: manifest())

        #expect(try await engine.push().pushed == acceptedSurvivors)
        #expect(await cloud.dataModifyCallCount == 1)
        let retained = try await OutboxStore.readBatch(from: base)
        #expect(retained.map(\.id) == survivors.prefix(failedCount).map(\.id))
        #expect(retained.allSatisfy { $0.retryCount == 1 })
        #expect(!retained.contains { $0.id == erasedEntry.id }, "the fence purge is independent of transport failure")
        let sent = await recordNames(cloud)
        #expect(!sent.contains(erased.uuidString))
        #expect(sent == Set([keptA, keptB].suffix(acceptedSurvivors).map(\.uuidString)))
        #expect(try await engine.push().pushed == failedCount)
        #expect(try await queuedKeys(base).isEmpty)
        try await engine.disable()
    }

    @Test func expunge_fence_ensure_refuses_older_store_unchanged() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: directory.appendingPathComponent("store.sqlite"), busyTimeout: 5.0)
        ))
        try await storage.open(schema: fixtureSchema)
        let current = CKSideSchema.declaration
        let beforeFence = SchemaDeclaration(
            kitID: current.kitID,
            version: 10,
            tables: current.tables.filter { $0.name != fenceTable }
        )
        try await storage.migrate(to: beforeFence)
        let entry = try queuedEntry(key: UUID(), title: "pre-upgrade")
        _ = try await storage.rowStore.insert(table: outboxTable, values: [
            "id": .uuid(entry.id),
            "table_name": .text(entry.tableName),
            "row_key": .text(entry.rowKey),
            "event": .text(entry.event.rawValue),
            "values": .blob(try #require(entry.valuesData)),
            "hlc_wire": .blob(entry.hlcWireBytes),
            "enqueued_at": .text(entry.enqueuedAt),
        ])

        await #expect(throws: StorageError.frozenSchemaRequiresMigration(
            kitID: "ConvergenceKit", storedVersion: 10, declaredVersion: 11
        )) {
            try await CKSideSchema.ensure(storage: storage)
        }
        #expect(try await storage.currentSchemaVersion(for: "ConvergenceKit") == 10)
        #expect(try await !storage.tableExists("_ck_outbound_fence"))
        #expect(try await OutboxStore.readBatch(from: storage).map(\.id) == [entry.id])
        await storage.close()
    }

    // MARK: CloudKit-only gates

    @Test func expunge_fence_drops_active_and_parked_cloudkit_entries() async throws {
        let base = try await makeStorage()
        let active = UUID(), parked = UUID(), kept = UUID()
        let parkedEntry = try queuedEntry(key: parked, time: 1_001)
        try await OutboxStore.append(entry: queuedEntry(key: active, time: 1_000), to: base)
        try await OutboxStore.append(entry: parkedEntry, to: base)
        try await OutboxStore.park(id: parkedEntry.id, from: base)
        try await OutboxStore.append(entry: queuedEntry(key: kept, time: 1_002), to: base)
        #expect(try await OutboxStore.parkedEntries(from: base).count == 1, "precondition: one entry is parked")

        let erasure = try await expunge(base, keys: [active, parked])

        #expect(erasure.dropped == 2, "the erasure drops the active entry and the parked entry")
        #expect(try await OutboxStore.parkedEntries(from: base).isEmpty)
        #expect(try await queuedKeys(base) == [kept], "an unrelated key keeps its entry")
    }

    @Test func expunge_fence_remint_does_not_reinsert() async throws {
        let base = try await makeStorage()
        let fenced = UUID(), control = UUID()
        try await OutboxStore.append(entry: queuedEntry(key: fenced, time: 1_000), to: base)
        try await OutboxStore.append(entry: queuedEntry(key: control, time: 1_001), to: base)
        // Fence only: the queued row stays, so a remint that reinserted it would show.
        #expect(try await fence(base, keys: [fenced]) == 1)

        try await OutboxStore.remintAll(from: base, newNodeID: 7, nowMillis: 10_000)

        let entries = try await OutboxStore.readBatch(from: base)
        #expect(entries.map(\.rowKey) == [control.uuidString], "remint does not reinsert the fenced entry")
        #expect(entries.map { remintNodeID(ofWireBytes: $0.hlcWireBytes) } == [7],
                "the surviving entry is reminted under the new node ID")
    }
}
