// StorageWrapperForwardingTests.swift
// One suite, one behaviour (the inbound wrappers forward Storage members to their base), 188 lines: stays whole under the small-files rule (tests under 300).
//
// `InboundSyncStorage` and `SensitivityFilteredStorage` forward the `Storage`
// members whose protocol default would otherwise answer for the base:
// `openExisting(schema:)`, `tableExists(_:)`, `schemaLedgerVersion(for:)`,
// `withBulkWrites(_:)`, `withBulkWrites(options:_:)`,
// `withDeferredCheckpoints(walPages:)`, `checkpointWAL(mode:)`, `withIndicesDropped`,
// `encryptionPending`, `hasNoTables()` and `auditTableExists()`.
// Without the forward, the default refuses a read-only open, a table probe and a
// ledger probe with `featureGated`, ignores bulk-write options, runs a bracket's
// body without the base's checkpoint policy or index-drop window, and answers false
// for encryption pending (PersistenceKit ruling R-40), so an estate whose file is
// still plaintext beside a configured key, or a key at the install key path, would not report that encryption is
// pending. Without the `hasNoTables()` forward, the default throws `featureGated`
// in place of the base's database fact (S-243/S-252), so the fact is unreadable
// through the wrapper; the base's `true`, `false` or structured `StorageError`
// must pass through unchanged. Without the `auditTableExists()` forward, the
// default throws `featureGated` in place of the base's audit-table fact. Without
// the `checkpointWAL(mode:)` forward, the default answers `WalCheckpointResult.noWAL`
// in place of the base's checkpoint row.
// `Storage` has no shard merge (`mergeShard` lives on `SQLiteStorage`),
// so none is forwarded.
//
// The `RecordingStorage` double is in StorageWrapperForwardingTests+Fixtures.swift;
// the hasNoTables() tests are in StorageWrapperForwardingTests+HasNoTables.swift.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

@Suite("Inbound wrappers forward the Storage members whose default would answer for the base", .scratchDirectory)
struct StorageWrapperForwardingTests {

    private let schema = SchemaDeclaration(kitID: "storage-wrapper-forwarding", version: 1, tables: [
        TableDeclaration(name: "items", columns: [ColumnDeclaration(name: "id", type: .text, nullable: false)],
                         primaryKey: ["id"])])

    @Test("each wrapper hands openExisting, tableExists, checkpoint and index-drop brackets to its base, once each",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"])
    func everyForwardedCallReachesTheBase(wrapperName: String) async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await base.open(schema: schema)
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        // The outcomes are ignored; the recorded calls below are what is checked.
        _ = try? await wrapper.openExisting(schema: schema)
        _ = try? await wrapper.tableExists("items")
        let bulk = try await wrapper.withBulkWrites { 1 }
        let deferred = try await wrapper.withDeferredCheckpoints(walPages: 4096) { 2 }
        let dropped = try await wrapper.withIndicesDropped(["idx_a", "idx_b"]) { 3 }
        #expect(bulk == 1 && deferred == 2 && dropped == 3, "\(wrapperName): each body ran and returned its value")
        #expect(base.calls == ["openExisting", "tableExists items", "withBulkWrites", "withDeferredCheckpoints 4096",
                              "withIndicesDropped idx_a,idx_b"],
                "\(wrapperName): every call reached the base")
    }

    @Test("InboundSyncStorage hands the bulk-write options to its base")
    func inbound_bulk_write_options_reach_the_base() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let wrapper: any Storage = InboundSyncStorage(wrapping: base, now: TestInstant.clock)
        let value = try await wrapper.withBulkWrites(options: .relaxedDurability) { 7 }
        #expect(value == 7)
        #expect(base.calls == ["withBulkWrites relaxesDurability=true"])
    }

    @Test("SensitivityFilteredStorage hands the bulk-write options to its base")
    func sensitivity_bulk_write_options_reach_the_base() async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let wrapper: any Storage = SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        let value = try await wrapper.withBulkWrites(options: .relaxedDurability) { 7 }
        #expect(value == 7)
        #expect(base.calls == ["withBulkWrites relaxesDurability=true"])
    }

    /// Without the forward the protocol default throws `featureGated`, and
    /// R-7's ledger probe through a stacked wrapper could not see the table.
    @Test("each wrapper over a real storage answers tableExists true for an opened table and false for an absent one",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"])
    func tableExistsIsTheBasesAnswer(wrapperName: String) async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: schema)
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        #expect(try await wrapper.tableExists("items"), "\(wrapperName): the opened table exists")
        #expect(try await !wrapper.tableExists("absent"), "\(wrapperName): an absent table does not")
    }

    /// Without the forward the protocol default throws `featureGated`, so a
    /// caller holding the seam could not tell an absent ledger from a ledger
    /// with no row for the kit.
    @Test("each wrapper over a real storage answers schemaLedgerVersion with the base's ledger: absent before open, the kit's version after",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"])
    func schemaLedgerVersionIsTheBasesAnswer(wrapperName: String) async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        #expect(try await wrapper.schemaLedgerVersion(for: "k") == .absent,
                "\(wrapperName): a never-opened base has no ledger")
        try await base.open(schema: schema)
        #expect(try await wrapper.schemaLedgerVersion(for: schema.kitID) == .version(schema.version),
                "\(wrapperName): the opened kit's row records its version")
        #expect(try await wrapper.schemaLedgerVersion(for: "k") == .version(0),
                "\(wrapperName): a kit with no row reads 0 once the ledger exists")
    }

    // Two argument lists make Swift Testing run every pair: both wrappers against
    // a base that reports pending and a base that does not.
    @Test("each wrapper reports the base's encryptionPending, not the protocol default",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"],
          [true, false])
    func encryptionPendingIsTheBasesAnswer(wrapperName: String, basePending: Bool) async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            encryptionPending: basePending)
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        #expect(wrapper.encryptionPending == basePending,
                "\(wrapperName): reports \(basePending) when the base reports \(basePending)")
    }

    @Test("each wrapper hands the checkpoint mode to its base and returns the base's answer, not the protocol default",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"], [WalCheckpointMode.passive, .truncate])
    func checkpointWALForwardsTheModeAndTheBasesAnswer(wrapperName: String, mode: WalCheckpointMode) async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        #expect(try await wrapper.checkpointWAL(mode: mode) == WalCheckpointResult(busy: true, log: 7, checkpointed: 5),
                "\(wrapperName): the base's checkpoint row is the answer")
        #expect(base.calls == (mode == .passive ? ["checkpointWAL passive"] : ["checkpointWAL truncate"]),
                "\(wrapperName): the mode reached the base once")
    }

    private enum BodyError: Error { case refused }

    @Test("each wrapper forwards the index-drop window and its body's error",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"])
    func withIndicesDroppedForwardsBody(wrapperName: String) async throws {
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        let answer: Result<Int, BodyError>
        do {
            answer = .success(try await wrapper.withIndicesDropped(["idx_a", "idx_b"]) { throw BodyError.refused })
        } catch let error as BodyError {
            answer = .failure(error)
        }
        #expect(answer == .failure(.refused))
        #expect(base.calls == ["withIndicesDropped idx_a,idx_b"])
    }

    @Test("each wrapper forwards the audit table fact or catalog error",
          arguments: ["InboundSyncStorage", "SensitivityFilteredStorage"], [false, true])
    func auditTableExistsIsTheBasesAnswer(wrapperName: String, shouldThrow: Bool) async throws {
        let outcome: Result<Bool, StorageError> = shouldThrow
            ? .failure(.backendError(underlying: "audit_table_exists: catalog read refused"))
            : .success(true)
        let base = RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            auditTableExistsOutcome: outcome)
        let wrapper: any Storage = wrapperName == "InboundSyncStorage"
            ? InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            : SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        let answer: Result<Bool, StorageError>
        do {
            answer = .success(try await wrapper.auditTableExists())
        } catch let error as StorageError {
            answer = .failure(error)
        }
        #expect(answer == outcome)
        #expect(base.calls == ["auditTableExists"])
    }

    let catalogError = StorageError.backendError(underlying: "has_no_tables: catalog read refused")
}
