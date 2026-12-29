import Testing
import SubstrateTypes
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

/// A revoke writes its effect before it reads the grant (GENIUSLOCUSKIT_SPEC
/// § grant revocation order). `revokeGrant` checks the id exists with a SQL
/// count, drops the scope key, writes `revoked_at` (only where it is NULL, so
/// the first revocation instant stands), and only then reads the grant for the
/// audit entry's custody token. A grant with a column that does not decode is
/// therefore still revoked, and its audit entry names the grant id with the
/// custody token `unreadable`. A second revoke keeps the first instant and
/// writes no second audit entry. Rust twin: `coordinator::tests::revoke_grant_tests::revoke_first_*`.
@Suite("Grant revoke writes before it reads")
struct GrantRevokeFirstTests {

    private let issuedAt = Date(timeIntervalSince1970: 1_780_272_000)

    private func idPredicate(_ id: UUID) -> StoragePredicate {
        .eq(Column(table: "grants", name: "id"), .text(id.uuidString))
    }

    /// Open one estate over storage the test keeps, and issue one mediated
    /// (mode 1) grant so the vault holds a scope key for it.
    private func issueOne() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage, Grant) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-revoke-first")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, federate: true, now: fixedReferenceTime)
        let result = try await kit.issueGrant(handle, GrantOptions(
            granteeEstateID: UUID(), scope: .wholeEstate,
            custodyMode: .mediated, lifetime: .permanent), now: issuedAt)
        return (kit, handle, storage, result.grant)
    }

    private func rawRow(_ storage: InMemoryStorage, _ id: UUID) async throws -> StorageRow {
        let rows = try await storage.rowStore.query(table: "grants", where: idPredicate(id))
        return try #require(rows.first)
    }

    @Test func aGrantWithAnUnreadableScopeIsRevokedAndStaysRevokedAfterRepair() async throws {
        let (kit, handle, storage, grant) = try await issueOne()
        let store = try #require(await kit.grantStore(for: handle))
        #expect(await kit.scopeVault(for: handle)?.holdsScopeKey(for: grant.id) == true)

        // Make the scope column unreadable: the stored text is not JSON.
        let goodScope = try #require(try await rawRow(storage, grant.id)["scope_json"])
        _ = try await storage.rowStore.update(
            table: "grants", values: ["scope_json": .text("not json")], where: idPredicate(grant.id))
        await #expect(throws: (any Error).self) { _ = try await store.get(id: grant.id) }

        let revokedAt = issuedAt.addingTimeInterval(1)
        try await kit.revokeGrant(handle, grantID: grant.id, now: revokedAt)

        // revoked_at is written, the scope key is gone.
        let row = try await rawRow(storage, grant.id)
        #expect(row["revoked_at"] == .timestamp(revokedAt))
        #expect(await kit.scopeVault(for: handle)?.holdsScopeKey(for: grant.id) == false)

        // The audit entry names the grant and says its details were unreadable.
        let log = try await kit.auditLog(for: handle)
        let revoked = log.orderedEntries.filter { $0.verb == .grantRevoked }
        #expect(revoked.count == 1)
        #expect(revoked.first?.rowID == grant.id)
        #expect(revoked.first?.fieldPath == GeniusLocusKit.unreadableGrantCustodyToken)

        // Repair the column: the grant reads again, revoked, and is not active.
        _ = try await storage.rowStore.update(
            table: "grants", values: ["scope_json": goodScope], where: idPredicate(grant.id))
        let repaired = try #require(try await store.get(id: grant.id))
        #expect(repaired.revokedAt == revokedAt)
        #expect(try await store.active().contains { $0.id == grant.id } == false)
    }

    @Test func revokingAMissingIdThrowsGrantNotFoundAndWritesNothing() async throws {
        let (kit, handle, _, _) = try await issueOne()
        let missing = UUID()
        await #expect(throws: GrantError.self) {
            try await kit.revokeGrant(handle, grantID: missing, now: issuedAt)
        }
        do {
            try await kit.revokeGrant(handle, grantID: missing, now: issuedAt)
        } catch GrantError.grantNotFound(let id) {
            #expect(id == missing)
        }
        let log = try await kit.auditLog(for: handle)
        #expect(log.orderedEntries.filter { $0.verb == .grantRevoked }.isEmpty)
    }

    @Test func revokingTwiceKeepsTheFirstRevokedAt() async throws {
        let (kit, handle, storage, grant) = try await issueOne()
        let first = issuedAt.addingTimeInterval(1)
        let second = issuedAt.addingTimeInterval(60)
        try await kit.revokeGrant(handle, grantID: grant.id, now: first)
        try await kit.revokeGrant(handle, grantID: grant.id, now: second)
        #expect(try await rawRow(storage, grant.id)["revoked_at"] == .timestamp(first))
        let store = try #require(await kit.grantStore(for: handle))
        #expect(try await store.get(id: grant.id)?.revokedAt == first)
        // The store reports it wrote nothing for a revoked or absent grant.
        #expect(try await store.revoke(id: grant.id, at: second) == false)
        #expect(try await store.revoke(id: UUID(), at: second) == false)
        // One revocation, one audit entry: the second call records nothing.
        let log = try await kit.auditLog(for: handle)
        #expect(log.orderedEntries.filter { $0.verb == .grantRevoked }.count == 1)
    }

    /// Two revokes of one grant in flight together write one audit entry. The
    /// estate's storage holds every `grants` count, once read, until both
    /// revokes have read theirs, so the two calls take each count step
    /// together: their existence checks, and any check of the pending row
    /// taken before the write. Deciding from such a check, both would see the
    /// row pending and both audit. The revoke decides from its conditional
    /// update's own affected-row count, so only one call audits.
    @Test func twoConcurrentRevokesOfOneGrantWriteOneAuditEntry() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-revoke-race")
        let inner = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: inner, owner: owner, now: fixedReferenceTime)
        let rendezvous = CountRendezvous(parties: 2)
        let handle = try await kit.open(
            storage: RendezvousCountStorage(inner: inner, rendezvous: rendezvous), owner: owner, federate: true,
            now: fixedReferenceTime)
        let grant = try await kit.issueGrant(handle, GrantOptions(
            granteeEstateID: UUID(), scope: .wholeEstate,
            custodyMode: .mediated, lifetime: .permanent), now: issuedAt).grant
        await rendezvous.arm()
        let first = issuedAt.addingTimeInterval(1)
        let second = issuedAt.addingTimeInterval(2)
        async let a: Void = kit.revokeGrant(handle, grantID: grant.id, now: first)
        async let b: Void = kit.revokeGrant(handle, grantID: grant.id, now: second)
        _ = try await (a, b)
        let log = try await kit.auditLog(for: handle)
        #expect(log.orderedEntries.filter { $0.verb == .grantRevoked }.count == 1)
        let stored = try await rawRow(inner, grant.id)["revoked_at"]
        #expect(stored == .timestamp(first) || stored == .timestamp(second))
    }

    /// The race made certain: every `grants` count, once read, waits until two
    /// have been read, so two revokes that decided from a count taken before the
    /// write would both see the row pending and both report a write. The
    /// revoke decides from its update's own count, takes no count, and only
    /// one call reports a write.
    @Test func twoRevokesThatBothSeeThePendingRowReportOneWrite() async throws {
        let (_, _, storage, grant) = try await issueOne()
        let rendezvous = CountRendezvous(parties: 2)
        let store = try await GrantStore(storage: RendezvousCountStorage(inner: storage, rendezvous: rendezvous))
        await rendezvous.arm()
        async let a = store.revoke(id: grant.id, at: issuedAt.addingTimeInterval(1))
        async let b = store.revoke(id: grant.id, at: issuedAt.addingTimeInterval(2))
        let wrote = try await [a, b]
        #expect(wrote.filter { $0 }.count == 1, "wrote \(wrote)")
    }

    /// Two store revokes in flight together report one write between them.
    @Test func twoConcurrentStoreRevokesReportOneWrite() async throws {
        let (kit, handle, _, grant) = try await issueOne()
        let store = try #require(await kit.grantStore(for: handle))
        async let a = store.revoke(id: grant.id, at: issuedAt.addingTimeInterval(1))
        async let b = store.revoke(id: grant.id, at: issuedAt.addingTimeInterval(2))
        let wrote = try await [a, b]
        #expect(wrote.filter { $0 }.count == 1, "wrote \(wrote)")
    }
}

/// Once armed, holds each caller of `arrive()` until `parties` callers have
/// arrived, then releases that group and starts the next one, so successive
/// steps of the racing calls each meet. A waiter is released after five
/// seconds whatever happens, so a call that never arrives cannot hang a test.
/// Before `arm()` every arrival passes straight through (fixture setup).
private actor CountRendezvous {
    private let parties: Int
    private var armed = false
    private var arrived = 0
    private var generation = 0
    private var waiting: [Int: [CheckedContinuation<Void, Never>]] = [:]

    init(parties: Int) { self.parties = parties }

    func arm() { armed = true }

    func arrive() async {
        guard armed else { return }
        arrived += 1
        let mine = generation
        if arrived % parties == 0 {
            generation += 1
            release(mine)
            return
        }
        Task { [weak self] in
            try? await Task.sleep(for: .seconds(5))
            await self?.release(mine)
        }
        await withCheckedContinuation { waiting[mine, default: []].append($0) }
    }

    private func release(_ group: Int) {
        let resumed = waiting.removeValue(forKey: group) ?? []
        resumed.forEach { $0.resume() }
    }
}

/// A row store whose `grants` counts read and then wait at the rendezvous
/// before they return; every other call forwards at once.
private struct RendezvousCountRowStore: RowStore {
    let inner: any RowStore
    let rendezvous: CountRendezvous

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        // Read first, then wait: both callers hold their count before either
        // can go on to write.
        let n = try await inner.count(table: table, where: predicate)
        if table == "grants" { await rendezvous.arrive() }
        return n
    }
}

/// The estate's storage with its row store behind `RendezvousCountRowStore`.
/// `GrantStore` counts and writes through `rowStore`, outside any block, so
/// a block's row store is the inner one, undecorated.
private final class RendezvousCountStorage: Storage {
    // A final class, not a struct: SynapseKit's shared VectorStore is keyed on the
    // Storage instance, so a decorator that reaches
    // CorpusKit or SynapseKit must have reference identity.
    let inner: any Storage
    let rendezvous: CountRendezvous

    init(inner: any Storage, rendezvous: CountRendezvous) {
        self.inner = inner
        self.rendezvous = rendezvous
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { RendezvousCountRowStore(inner: inner.rowStore, rendezvous: rendezvous) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
