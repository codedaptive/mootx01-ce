import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

@testable import CorpusKit

/// The inbound wrapper forwards the base's table-presence answer before and after opening a ledger.
@Test func inboundStorageForwardsHasNoTables() async throws {
    let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)

    func answer() async -> Result<Bool, any Error> {
        do { return .success(try await wrapper.hasNoTables()) } catch { return .failure(error) }
    }

    #expect(try await base.hasNoTables() == true)
    let fresh = await answer()
    #expect((try? fresh.get()) == true, "expected .success(true), got \(fresh)")

    try await base.open(schema: SchemaDeclaration(
        kitID: "tx", version: 1, tables: [], indices: [], migrations: []))
    #expect(try await base.hasNoTables() == false)
    let opened = await answer()
    #expect((try? opened.get()) == false, "expected .success(false), got \(opened)")
}

@Test func inboundStorageForwardsCountGrouped() async throws {
    let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    try await base.open(schema: SchemaDeclaration(kitID: "sample", version: 1, tables: [
        TableDeclaration(name: "items", columns: [ColumnDeclaration(name: "label", type: .text)],
                         primaryKey: ["label"])
    ]))
    for label in ["A", "a", "b"] {
        _ = try await base.rowStore.insert(table: "items", values: ["label": .text(label)])
    }
    let groups = try await wrapper.rowStore.countGrouped(
        table: "items", groupBy: .asciiLowercased("label"),
        where: .neq(Column(table: "items", name: "label"), .text("b")))
    #expect(groups == [RowGroupCount(key: "a", count: 2)])
}

@Test(arguments: [BulkWriteOptions.durable, BulkWriteOptions.relaxedDurability])
func inboundStorageForwardsBulkWriteOptions(_ options: BulkWriteOptions) async throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    let result = try await wrapper.withBulkWrites(options: options) { 42 }
    let recorded = base.recordedOptions
    #expect(recorded == [options])
    #expect(result == 42)
}

@Test func inboundStorageForwardsIndicesDropped() async throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    let result = try await wrapper.withIndicesDropped(["idx_b", "idx_a"]) { 7 }
    #expect(result == 7)
    #expect(base.recordedIndexNames == [["idx_b", "idx_a"]])
}

@Test func inboundStorageForwardsEncryptionPending() {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    #expect(wrapper.encryptionPending == true)
    #expect(base.recordedCalls == ["encryptionPending"])
}

@Test func inboundStorageForwardsOpenExisting() async throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    try await wrapper.openExisting(schema: SchemaDeclaration(kitID: "sample", version: 7, tables: []))
    #expect(base.recordedCalls == ["openExisting:sample:7:0"])
}

@Test func inboundStorageForwardsTableExists() async throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    #expect(try await wrapper.tableExists("items") == true)
    #expect(base.recordedCalls == ["tableExists:items"])
}

@Test func inboundStorageForwardsSchemaLedgerVersion() async throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    #expect(try await wrapper.schemaLedgerVersion(for: "sample") == .version(17))
    #expect(base.recordedCalls == ["schemaLedgerVersion:sample"])
}

@Test func inboundStorageForwardsBulkWrites() async throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    #expect(try await wrapper.withBulkWrites { 42 } == 42)
    #expect(base.recordedCalls == ["withBulkWrites"])
}

@Test func inboundStorageForwardsDeferredCheckpoints() async throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    #expect(try await wrapper.withDeferredCheckpoints(walPages: 1234) { 42 } == 42)
    #expect(base.recordedCalls == ["withDeferredCheckpoints:1234"])
}

@Test(arguments: [
    (WalCheckpointMode.passive, .success(WalCheckpointResult(busy: true, log: 11, checkpointed: 7)),
     "checkpointWAL:passive"),
    (.truncate, .success(WalCheckpointResult(busy: true, log: 11, checkpointed: 7)), "checkpointWAL:truncate"),
    (.truncate, .failure(.backendError(underlying: "sentinel checkpoint")), "checkpointWAL:truncate"),
] as [(WalCheckpointMode, Result<WalCheckpointResult, StorageError>, String)])
func inboundStorageForwardsCheckpointWAL(
    _ mode: WalCheckpointMode, _ answer: Result<WalCheckpointResult, StorageError>, _ expectedCall: String
) async throws {
    let base = ForwardRecordingStorage(checkpointAnswer: answer)
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    switch answer {
    case .success(let expected):
        #expect(try await wrapper.checkpointWAL(mode: mode) == expected)
    case .failure(let expected):
        await #expect(throws: expected) {
            try await wrapper.checkpointWAL(mode: mode)
        }
    }
    #expect(base.recordedCalls == [expectedCall])
}

@Test func inboundStorageForwardsCaptureInventorySnapshot() async throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    await #expect(throws: InventorySnapshotError.rowLimitExceeded(table: "sentinel", limit: 7)) {
        try await wrapper.captureInventorySnapshot(
            limits: InventorySnapshotLimits(maxRowsPerTable: 12, maxSerializedBytes: 345))
    }
    #expect(base.recordedCalls == ["captureInventorySnapshot:12:345"])
}

@Test func inboundStorageForwardsDatasetStore() throws {
    let base = ForwardRecordingStorage()
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    _ = try wrapper.datasetStore
    #expect(base.recordedCalls == ["datasetStore"])
}

@Test(arguments: [true, false])
func inboundStorageForwardsAuditTableExists(_ answer: Bool) async throws {
    let base = ForwardRecordingStorage(auditTableExists: answer)
    let wrapper = CorpusKitSync.inboundStorage(wrapping: base)
    #expect(try await wrapper.auditTableExists() == answer)
    #expect(base.recordedAuditCalls == 1)
}
