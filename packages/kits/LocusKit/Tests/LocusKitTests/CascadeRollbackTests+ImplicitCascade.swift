import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension CascadeRollbackTests {
    @Test("cascade_implicit_pending_rolls_back", arguments: ["InMemory", "SQLite"])
    func cascade_implicit_pending_rolls_back(_ backend: String) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: OwnerCredentials(ownerIdentifier: "cascade-owner"),
                                             now: TestInstant.now)
        let lineage = UUID()
        let old = try await estate.capture(frame("pending predecessor", lineage: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await setState(.pending, drawer: old, storage: base)
        try await assertRollback(estate, storage: base, backend: backend,
                                 expected: .supersedeRefused(from: State.pending.rawValue,
                                                             reason: "illegal state transition: pending --supersede-->")) {
            _ = try await estate.capture(frame("refused successor", lineage: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        }
    }

    // Inject the same storage fault as the Rust twin; each port uses its own
    // storage-error mapping: Swift propagates StorageError, Rust maps to DatabaseUnavailable.
    @Test("cascade_refused_flip_rolls_back", arguments: ["InMemory", "SQLite"])
    func cascade_refused_flip_rolls_back(_ backend: String) async throws {
        let base = storage(backend)
        let failing = CascadeRefusingStorage(inner: base)
        let estate = try await Estate.create(storage: failing, owner: OwnerCredentials(ownerIdentifier: "cascade-owner"),
                                             now: TestInstant.now)
        let lineage = UUID()
        _ = try await estate.capture(frame("active predecessor", lineage: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await assertRollback(estate, storage: base, backend: backend,
                                 expected: .backendUnavailable(reason: "injected predecessor supersede audit refusal")) {
            _ = try await estate.capture(frame("refused flip successor", lineage: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        }
    }

    @Test("capture_batch_implicit_pending_rolls_back", arguments: ["InMemory", "SQLite"])
    func capture_batch_implicit_pending_rolls_back(_ backend: String) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: OwnerCredentials(ownerIdentifier: "cascade-owner"),
                                             now: TestInstant.now)
        let old = try await estate.capture(frame("batch pending", lineage: UUID()), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await setState(.pending, drawer: old, storage: base)
        try await assertRollback(estate, storage: base, backend: backend,
                                 expected: .supersedeRefused(from: State.pending.rawValue,
                                                             reason: "illegal state transition: pending --supersede-->")) {
            _ = try await estate.captureBatch([frame("earlier item"), frame("pending successor", lineage: old.lineageID)], now: Date(timeIntervalSince1970: 1_700_000_000))
        }
    }
    @Test("capture_implicit_accepted_remains_skipped", arguments: ["InMemory", "SQLite"])
    func capture_implicit_accepted_remains_skipped(_ backend: String) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: OwnerCredentials(ownerIdentifier: "cascade-owner"),
                                             now: TestInstant.now)
        let old = try await estate.capture(frame("accepted predecessor", lineage: UUID()), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await setState(.accepted, drawer: old, storage: base)
        let before = try #require(try await estate._peekDrawer(id: old.id))
        let events = try await estate.auditEventsForRow(try #require(UUID(uuidString: old.id))).map(\.eventID)
        let successor = try await estate.capture(frame("independent accepted-lineage capture", lineage: old.lineageID), now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(successor.lineageID == old.lineageID)
        #expect(try await estate._peekDrawer(id: old.id) == before)
        #expect(try await estate.allTunnels().isEmpty)
        #expect(try await estate.auditEventsForRow(try #require(UUID(uuidString: old.id))).map(\.eventID) == events)
    }

    /// Control: a direct `mutateState` to superseded is not a capture cascade. Its
    /// refused pending drawer stays `invalidContent` with the full gate text, so the
    /// cascade's `disciplineViolation` must not reach this path.
    @Test("direct_mutate_pending_supersede_stays_invalid_content", arguments: ["InMemory", "SQLite"])
    func direct_mutate_pending_supersede_stays_invalid_content(_ backend: String) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: OwnerCredentials(ownerIdentifier: "cascade-owner"),
                                             now: TestInstant.now)
        let old = try await estate.capture(frame("direct pending drawer", lineage: UUID()), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await setState(.pending, drawer: old, storage: base)
        try await assertRollback(estate, storage: base, backend: backend,
                                 expected: .invalidContent(
                                    reason: "state mutation rejected by gate: illegal state transition: pending --supersede-->")) {
            try await estate.store.mutateState(drawerId: old.id, to: .superseded, via: .supersede,
                                               changedBy: "cascade-actor",
                                               now: Date(timeIntervalSince1970: 1_700_000_300))
        }
    }
}

/// Refuses only the predecessor's sealed supersede event, after capture and tunnel writes.
private struct CascadeRefusingAuditLog: AuditLog {
    let inner: any AuditLog
    func append(_ event: AuditEvent) async throws {
        if event.verb == "supersede" { throw StorageError.backendUnavailable(reason: "injected predecessor supersede audit refusal") }
        try await inner.append(event)
    }
    func appendBatch(_ events: [AuditEvent]) async throws {
        if events.contains(where: { $0.verb == "supersede" }) {
            throw StorageError.backendUnavailable(reason: "injected predecessor supersede audit refusal")
        }
        try await inner.appendBatch(events)
    }
    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] {
        try await inner.iterate(after: after, rowID: rowID, limit: limit)
    }
    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] { try await inner.eventsForRow(rowID) }
    func count() async throws -> Int { try await inner.count() }
}
private struct CascadeRefusingTransaction: StorageTransaction {
    let inner: any StorageTransaction
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { CascadeRefusingAuditLog(inner: inner.auditLog) }
}
private struct CascadeRefusingStorage: Storage {
    let inner: any Storage
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { CascadeRefusingAuditLog(inner: inner.auditLog) }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation) { transaction in
            try await block(CascadeRefusingTransaction(inner: transaction))
        }
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await inner.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
}
