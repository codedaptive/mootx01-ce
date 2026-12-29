import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import QueueKitSharedTestSupport

@Suite("Identifier length limit (QUEUEKIT_SPEC § 6)")
final class IdentifierLengthLimitTests: IdentifierLengthFixtures {

    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit {
        try? FileManager.default.removeItem(at: root)
    }

    @Test func centroidCheckpointJobIDIsAcceptedOnEveryBackend() async throws {
        let stream = "p05-container-centroids"
        let first = "lane:" + String(repeating: "0123456789abcdef", count: 4)
        let second = "lane:" + String(repeating: "fedcba9876543210", count: 4)
        #expect(first.utf8.count == 69)

        let fs = try makeFilesystemBackend(root: root.appendingPathComponent("maildir"))
        try await fs.write(job(stream: stream, id: first, at: Self.widestHLC))
        #expect(try await fs.writeBatch([job(stream: stream, id: second, at: Self.widestHLC)]) == 1)
        let fsDrained = try await fs.drainAvailable(stream: StreamID(rawValue: stream), limit: 10)
        #expect(Set(fsDrained.map(\.job.id.rawValue)) == [first, second])
        #expect(try await fs.pendingCount() == 0)

        let pk = try await makeInMemoryPersistenceKitBackend()
        try await pk.write(job(stream: stream, id: first))
        #expect(try await pk.writeBatch([job(stream: stream, id: second)]) == 1)
        let pkDrained = try await pk.drainAvailable(stream: StreamID(rawValue: stream), limit: 10)
        #expect(Set(pkDrained.map(\.job.id.rawValue)) == [first, second])
    }

    @Test func filesystemWriteRefusesStreamOverLimit() async throws {
        let fs = try makeFilesystemBackend(root: root.appendingPathComponent("maildir"))
        do {
            try await fs.write(job(stream: overLimitStream))
            Issue.record("an over-limit stream was accepted")
        } catch { #expect(isInvalidIdentifier(error)) }
        #expect(try await fs.pendingCount() == 0)
    }

    @Test func filesystemWriteCountsUTF8Bytes() async throws {
        let fs = try makeFilesystemBackend(root: root.appendingPathComponent("maildir"))
        let wide = String(repeating: "\u{00E9}", count: 88)
        do {
            try await fs.write(job(stream: wide, id: "jj"))
            Issue.record("a 178-byte stream and job id were accepted")
        } catch { #expect(isInvalidIdentifier(error)) }
        #expect(try await fs.pendingCount() == 0)
    }

    @Test func filesystemWriteRefusesJobIDOverLimit() async throws {
        let fs = try makeFilesystemBackend(root: root.appendingPathComponent("maildir"))
        do {
            try await fs.write(job(stream: "encode", id: overLimitJobID))
            Issue.record("an over-limit job id was accepted")
        } catch { #expect(isInvalidIdentifier(error)) }
        #expect(try await fs.pendingCount() == 0)
    }

    @Test func filesystemWriteBatchRefusesBeforeAnyFile() async throws {
        let fs = try makeFilesystemBackend(root: root.appendingPathComponent("maildir"))
        do {
            _ = try await fs.writeBatch([job(stream: "encode"), job(stream: overLimitStream)])
            Issue.record("a batch holding an over-limit stream was accepted")
        } catch { #expect(isInvalidIdentifier(error)) }
        #expect(try await fs.pendingCount() == 0)
    }

    @Test func filesystemRefusesOneByteOverTheBound() async throws {
        let fs = try makeFilesystemBackend(root: root.appendingPathComponent("maildir"))
        let over = job(stream: String(repeating: "s", count: 89),
                       id: String(repeating: "a", count: 89), at: Self.widestHLC)
        do {
            try await fs.write(over)
            Issue.record("S + J = 178 was accepted by write")
        } catch { #expect(isInvalidIdentifier(error)) }
        do {
            _ = try await fs.writeBatch([over])
            Issue.record("S + J = 178 was accepted by writeBatch")
        } catch { #expect(isInvalidIdentifier(error)) }
        #expect(try await fs.pendingCount() == 0)
    }

    @Test func filesystemAtTheBoundWritesAndDrains() async throws {
        let fs = try makeFilesystemBackend(root: root.appendingPathComponent("maildir"))
        let stream = String(repeating: "s", count: 89)
        let first = job(stream: stream, id: String(repeating: "a", count: 88), at: Self.widestHLC)
        let second = job(stream: stream, id: String(repeating: "b", count: 88), at: Self.widestHLC)
        #expect(stream.utf8.count + first.id.rawValue.utf8.count == Self.combined)
        try await fs.write(first)
        #expect(try await fs.writeBatch([second]) == 1)
        let all = try await fs.drainAvailable(limit: 1)
        #expect(all.map(\.job.id) == [first.id])
        let scoped = try await fs.drainAvailable(stream: StreamID(rawValue: stream), limit: 10)
        #expect(scoped.map(\.job.id) == [second.id])
        #expect(try await fs.pendingCount() == 0)
    }

    @Test func drainLeaseRefusesOverLimitStreamWithAnError() async throws {
        let store = try await sqliteConfiguredCheckpoints()
        do {
            _ = try store.acquireDrainLease(stream: StreamID(rawValue: overLimitStream))
            Issue.record("acquireDrainLease did not refuse an over-limit stream")
        } catch { #expect(isInvalidIdentifier(error)) }
        do {
            _ = try store.acquireDrainLease(stream: StreamID(rawValue: "a/b"))
            Issue.record("acquireDrainLease did not refuse a path separator")
        } catch { #expect(isInvalidIdentifier(error)) }
    }

    @Test(arguments: [
        (String(repeating: "s", count: QueueIdentifier.maxStreamIDUTF8Bytes),
         String(repeating: "s", count: 176) + ".drain.lease"),
        (String(repeating: "\u{00E9}", count: 88),
         String(repeating: "_", count: 88) + ".drain.lease"),
    ])
    func drainLeaseAcquiresAStreamAtTheLimit(stream: String, expectedLeaseName: String) async throws {
        let store = try await sqliteConfiguredCheckpoints()
        let lease = try store.acquireDrainLease(stream: StreamID(rawValue: stream))
        #expect(lease != nil)
        try withExtendedLifetime(lease) {
            let leaseNames = try FileManager.default.contentsOfDirectory(atPath: root.path)
                .filter { $0.hasSuffix(".drain.lease") }
                .sorted()
            #expect(leaseNames == [expectedLeaseName])
        }
    }

    private func sqliteConfiguredCheckpoints() async throws -> QueueCheckpointStore {
        let inner = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let storage = SQLiteConfiguredStorage(
            inner: inner,
            configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: root.appendingPathComponent("queue.sqlite"))))
        try await PersistenceKitBackend.openSchema(on: storage)
        return try QueueCheckpointStore(queue: QueueKit(backend: PersistenceKitBackend(storage: storage)))
    }
}

private struct SQLiteConfiguredStorage: Storage {
    let inner: InMemoryStorage
    let configuration: EstateConfiguration

    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func close() async { await inner.close() }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
}
