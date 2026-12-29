// Over 150 lines: the one test and the four private helper types (refusal state and three storage decorators) only it uses stay in one file.

import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension EstateIdentityCustodyTests {

    // MARK: - 3. A manifest write that fails after the key store write

    /// The federating open stores the minted key, then the manifest write of the
    /// public key is refused. The open fails. The manifest has no public key, and
    /// the key store holds the key. The next federating open adopts that key,
    /// signing works, and the manifest public key matches it.
    @Test("a manifest write that fails after the key store write leaves no dead public key")
    func manifestWriteFailureAfterKeyStoreLeavesNoDeadPublicKey() async throws {
        let storage = makeStorage()
        let keyStore = InMemoryEstateIdentityKeyStore()

        let created = try await Estate.create(storage: storage, owner: testOwner, now: TestInstant.now)
        let estateID = await created.estateUUID

        // Armed after create: only the identity step's public-key write is refused.
        let refusal = PublicKeyWriteRefusal()
        let failingStorage = PublicKeyRefusingStorage(inner: storage, refusal: refusal)
        refusal.arm()
        let failure = await thrownError {
            try await Estate.open(
                storage: failingStorage,
                owner: testOwner,
                identityKeyStore: keyStore,
                federate: true,
                now: TestInstant.now
            )
        }
        #expect(
            failure is PublicKeyWriteRefusal.Refused,
            "the federating open must fail with the injected manifest-write refusal, unwrapped"
        )
        #expect(
            refusal.refusalCount == 1,
            "the failure must come from the refused public-key manifest write, not elsewhere"
        )

        // No public key reached the manifest.
        let unopened = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: false,
            now: TestInstant.now
        )
        let manifestAfterFailure = try await unopened.manifest.ed25519PublicKey
        #expect(
            manifestAfterFailure == nil,
            "a failed open must leave no dead public key in the manifest"
        )

        // The key store kept the key the failed open stored.
        let orphan = try #require(keyStore._storedPrivateKey(forEstateID: estateID))
        #expect(orphan.count == 32, "the orphan key must be a 32-byte Ed25519 seed")

        // The next federating open adopts the orphan.
        let reopened = try await Estate.open(
            storage: storage,
            owner: testOwner,
            identityKeyStore: keyStore,
            federate: true,
            now: TestInstant.now
        )
        defer { Task { try? await reopened.close() } }
        let signing = try await reopened.signingKey()
        #expect(
            signing.rawRepresentation == orphan,
            "the next federating open must adopt the orphan key"
        )
        let manifestPublic = try await reopened.manifest.ed25519PublicKey
        #expect(
            manifestPublic == signing.publicKey.rawRepresentation,
            "the manifest public key must match the adopted key"
        )

        let payload = Data("db-create-cleanup-parity-2 adoption".utf8)
        let signature = try signing.signature(for: payload)
        let manifestBytes = try #require(manifestPublic)
        let verifier = try Curve25519.Signing.PublicKey(rawRepresentation: manifestBytes)
        #expect(
            verifier.isValidSignature(signature, for: payload),
            "a signature from the adopted key must verify against the manifest public key"
        )
    }
}

// MARK: - Failure-injection support

/// Refuses the identity step's `ed25519_public_key` manifest write while armed,
/// and counts each refusal. Armed after create so that only the federating open's
/// public-key write is refused.
private final class PublicKeyWriteRefusal: @unchecked Sendable {

    /// The injected refusal. The open surfaces it unchanged.
    struct Refused: Error {}

    /// `NSLock` serialises the flags; the state is never held across a suspension point.
    private let lock = NSLock()
    private var armed = false
    private var refused = 0

    func arm() {
        lock.withLock { armed = true }
    }

    var refusalCount: Int {
        lock.withLock { refused }
    }

    /// Throws `Refused` when armed and the write is the manifest's public-key row.
    func guardWrite(table: String, values: [String: TypedValue]) throws {
        let isPublicKeyRow = table == "manifest"
            && values["key"] == TypedValue.text(ManifestKey.ed25519PublicKey.rawValue)
        let refuse = lock.withLock { () -> Bool in
            guard armed, isPublicKeyRow else { return false }
            refused += 1
            return true
        }
        if refuse { throw Refused() }
    }
}

/// `RowStore` decorator. Every call forwards to `inner`; the refused manifest
/// write is intercepted first.
private struct PublicKeyRefusingRowStore: RowStore {
    let inner: any RowStore
    let refusal: PublicKeyWriteRefusal

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }

    func upsert(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        try refusal.guardWrite(table: table, values: values)
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    func update(
        table: String,
        values: [String: TypedValue],
        where predicate: StoragePredicate
    ) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }

    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?
    ) async throws -> [StorageRow] {
        try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }

    func querySkipCorrupt(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        try await inner.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy,
            limit: limit, offset: offset, columns: columns)
    }

    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        try await inner.query(
            table: table, where: predicate, orderBy: orderBy,
            limit: limit, offset: offset, columns: columns)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        try refusal.guardWrite(table: table, values: values)
        return try await inner.upsertSync(
            table: table, values: values, conflictColumns: conflictColumns)
    }

    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.deleteSync(table: table, where: predicate)
    }
}

/// `StorageTransaction` decorator: its row store refuses the same write.
private struct PublicKeyRefusingTransaction: StorageTransaction {
    let inner: any StorageTransaction
    let refusal: PublicKeyWriteRefusal

    var rowStore: any RowStore {
        PublicKeyRefusingRowStore(inner: inner.rowStore, refusal: refusal)
    }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
}

/// `Storage` decorator over a real backend. Its row store and transactional row
/// store route writes through `PublicKeyWriteRefusal`. Everything else forwards.
private struct PublicKeyRefusingStorage: Storage {
    let inner: any Storage
    let refusal: PublicKeyWriteRefusal

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore {
        PublicKeyRefusingRowStore(inner: inner.rowStore, refusal: refusal)
    }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws {
        try await inner.open(schema: schema)
    }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async {
        await inner.close()
    }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { transaction in
            try await block(PublicKeyRefusingTransaction(inner: transaction, refusal: refusal))
        }
    }
    func currentSchemaVersion() async throws -> Int {
        try await inner.currentSchemaVersion()
    }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws {
        try await inner.migrate(to: schema)
    }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await inner.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
}
