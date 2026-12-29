// DerivationSyncStorageForwardingTests.swift
//
// `DerivationSyncStorage` forwards the `Storage` members whose protocol default
// would otherwise answer for its base: `openExisting(schema:)`, `tableExists(_:)`,
// `schemaLedgerVersion(for:)`, `hasNoTables()`, `auditTableExists()`, `withBulkWrites`,
// `withBulkWrites(options:)`, `withDeferredCheckpoints(walPages:)`, `withIndicesDropped(_:_:)`,
// `checkpointWAL(mode:)` and `encryptionPending`.
// Without the forward the default refuses a read-only open, a table-existence probe,
// a schema-ledger read, a no-tables fact and an audit-table probe with `featureGated`,
// runs a bracket's body without the base's checkpoint policy, drops a bracket's
// `BulkWriteOptions`, runs an index window's body with the base's indices kept and the
// base never reached, answers `.noWAL` for a checkpoint and false for encryption pending
// (PersistenceKit ruling R-40). Related inbound-wrapper forwarding
// coverage lives in LocusKit's `StorageWrapperForwardingTests`. Swift has no shard merge on
// `Storage` (`mergeShard` is on `SQLiteStorage`) and the wrapper does not
// conform to `StorageMaintenance`, so neither is forwarded.
//
// The `hasNoTables()` tests inject the fact's outcome into `RecordingStorage` (a
// `true`, a `false`, or a typed `backendError` sentinel) rather than reading a real
// catalog. They prove the wrapper passes the base's answer and error through
// unchanged and calls the base exactly once; they do not prove any backend's
// table-presence answer, which PersistenceKit's own tests own.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// The bracket and checkpoint forwards are here; the schema probes are in
// DerivationSyncStorageForwardingTests+SchemaProbes.swift, the hasNoTables() tests in
// DerivationSyncStorageForwardingTests+HasNoTables.swift, and `RecordingStorage` in the Support file.

@Suite("DerivationSyncStorage forwards the Storage members whose default would answer for the base")
struct DerivationSyncStorageForwardingTests {

    let schema = SchemaDeclaration(kitID: "derivation-sync-storage-forwarding", version: 1, tables: [
        TableDeclaration(name: "items", columns: [ColumnDeclaration(name: "id", type: .text, nullable: false)],
                         primaryKey: ["id"])])

    @Test("checkpointWAL forwards its mode and result", arguments: [WalCheckpointMode.passive, .truncate])
    func checkpointWALForwardsModeAndResult(mode: WalCheckpointMode) async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        let result = try await wrapper.checkpointWAL(mode: mode)
        #expect(result == WalCheckpointResult(busy: true, log: 7, checkpointed: 3))
        #expect(base.calls == ["checkpointWAL \(mode)"])
    }

    @Test("both checkpoint brackets reach the base, once each")
    func bothCheckpointBracketsReachTheBase() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await base.open(schema: schema)
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        let bulk = try await wrapper.withBulkWrites { 1 }
        let deferred = try await wrapper.withDeferredCheckpoints(walPages: 4096) { 2 }
        #expect(bulk == 1 && deferred == 2, "each body ran and returned its value")
        #expect(base.calls == ["withBulkWrites", "withDeferredCheckpoints 4096"],
                "both brackets reached the base")
    }

    /// The options reach the base's overload; the protocol default would drop them
    /// and run the plain bracket, which the base records as `withBulkWrites`.
    @Test("withBulkWrites(options:) reaches the base with its options")
    func bulkWritesOptionsReachTheBase() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await base.open(schema: schema)
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        let value = try await wrapper.withBulkWrites(options: .relaxedDurability) { 3 }
        #expect(value == 3, "the body ran and returned its value")
        #expect(base.calls == ["withBulkWrites options relaxesDurability=true"],
                "the opt-in reached the base's overload")
    }

    /// The names reach the base's window; the protocol default would run the body
    /// with the base never called, so the base would record nothing.
    @Test("withIndicesDropped reaches the base with its names")
    func indicesDroppedReachesTheBase() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        let value = try await wrapper.withIndicesDropped(["idx_a", "idx_b"]) { 5 }
        #expect(value == 5, "the body ran and returned its value")
        #expect(base.calls == ["withIndicesDropped idx_a,idx_b"], "the names reached the base")
    }

    /// The base answers a fixed `true`; the protocol default throws `featureGated`.
    @Test("auditTableExists is the base's answer, not the protocol default")
    func auditTableExistsIsTheBasesAnswer() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let wrapper: any Storage = DerivationSyncStorage(wrapping: base, sourceAccess: { _, _ in true })
        #expect(try await wrapper.auditTableExists(), "the wrapper returns the base's true")
        #expect(base.calls == ["auditTableExists"], "the probe reached the base")
    }

}
