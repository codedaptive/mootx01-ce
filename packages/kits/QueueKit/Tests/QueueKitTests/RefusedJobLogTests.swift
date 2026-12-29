// RefusedJobLogTests.swift
//
// QUEUEKIT_SPEC B-6 (R-68): a Filesystem drain logs a refused file's
// retirement or failed move, naming the file, never its content. ENOENT is
// silent only when the source is gone (another drainer already retired it).
// A PersistenceKit drain names the refused row's job id, and reports when
// the retire matched no row. Lines are read through `RefusedJobLog.tap`,
// bound for the draining task.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKitSharedTestSupport
@testable import QueueKit

@Suite("Refused job log (QUEUEKIT_SPEC B-6)")
final class RefusedJobLogTests {
    let root: URL

    init() throws {
        root = try makeQueueRoot()
    }

    deinit { try? FileManager.default.removeItem(at: root) }

    final class Lines: @unchecked Sendable {
        private let lock = NSLock()
        private var items: [String] = []
        func append(_ s: String) { lock.lock(); items.append(s); lock.unlock() }
        var all: [String] { lock.lock(); defer { lock.unlock() }; return items }
    }

    /// Writes a good job and a refused one whose content carries a marker; the
    /// refused one's file name is returned. File names start with the HLC, so
    /// the physical times set which file the drain reaches first; by default
    /// the good job sorts first.
    private func seed(_ fs: FilesystemBackend, goodPhys: Int64 = 1, poisonPhys: Int64 = 2)
        async throws -> String {
        try await fs.write(namedJob(stream: "s", id: "good", physical: goodPhys, payload: "ok"))
        try await fs.write(namedJob(stream: "s", id: "bad", physical: poisonPhys, payload: "ok"))
        let newDir = root.appendingPathComponent("new")
        let name = try #require(try FileManager.default.contentsOfDirectory(atPath: newDir.path)
            .first { $0.contains("bad") })
        try Data(#"{"secret-content-marker":"#.utf8).write(to: newDir.appendingPathComponent(name))
        return name
    }

    @Test func aNotRetiredLineNamesTheErrno() {
        #expect(RefusedJobLog.line(notRetired: "0001-s-x", errno: 13)
            == "refused job file not retired: move to done/ failed (errno 13) for 0001-s-x")
        #expect(RefusedJobLog.line(notRetired: "0001-s-x", errno: EEXIST)
            == "refused job file not retired: done/ already holds 0001-s-x")
        #expect(RefusedJobLog.line(notRetired: "a\nb", errno: 13)
            == "refused job file not retired: move to done/ failed (errno 13) for a\\u{a}b")
        #expect(RefusedJobLog.line(notRetired: "a\nb", errno: EEXIST)
            == "refused job file not retired: done/ already holds a\\u{a}b")
    }

    @Test func allStreamsDrainLogsOneLineNamingTheRetiredFile() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let name = try await seed(fs)
        let lines = Lines()
        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(limit: 100_000)
        }
        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(lines.all == ["retired refused job file to done/: \(name)"])
        #expect(!lines.all.joined().contains("secret"))
        let again = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(limit: 100_000)
        }
        #expect(again.isEmpty)
        #expect(lines.all.count == 1)
    }

    @Test func streamDrainLogsOneLineNamingTheRetiredFile() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let name = try await seed(fs)
        let lines = Lines()
        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(stream: StreamID(rawValue: "s"), limit: 100_000)
        }
        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(lines.all == ["retired refused job file to done/: \(name)"])
        #expect(!lines.all.joined().contains("secret"))
    }

    @Test func allStreamsDrainLogsOneLineForRefusedFileCollision() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        // The poison sorts first, so returning the good job proves the drain
        // continues past the collision.
        let name = try await seed(fs, goodPhys: 2, poisonPhys: 1)
        let poisonBytes = try Data(contentsOf: root.appendingPathComponent("new/\(name)"))
        let donePath = root.appendingPathComponent("done/\(name)")
        let occupantBytes = Data("occupied-done-file".utf8)
        try occupantBytes.write(to: donePath)
        let lines = Lines()

        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(limit: 2)
        }

        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(try Data(contentsOf: root.appendingPathComponent("cur/\(name)")) == poisonBytes)
        #expect(try Data(contentsOf: donePath) == occupantBytes)
        #expect(lines.all == ["refused job file not retired: done/ already holds \(name)"])
    }

    @Test func streamDrainLogsOneLineForRefusedFileCollision() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        // The poison sorts first, so returning the good job proves the drain
        // continues past the collision.
        let name = try await seed(fs, goodPhys: 2, poisonPhys: 1)
        let poisonPath = root.appendingPathComponent("new/\(name)")
        let poisonBytes = try Data(contentsOf: poisonPath)
        let donePath = root.appendingPathComponent("done/\(name)")
        let occupantBytes = Data("occupied-done-file".utf8)
        try occupantBytes.write(to: donePath)
        let lines = Lines()

        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(stream: StreamID(rawValue: "s"), limit: 2)
        }

        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(try Data(contentsOf: poisonPath) == poisonBytes)
        #expect(try Data(contentsOf: donePath) == occupantBytes)
        #expect(lines.all == ["refused job file not retired: done/ already holds \(name)"])
    }

    @Test(.enabled(if: geteuid() != 0, "root bypasses the 0o555 done/ permissions"))
    func allStreamsDrainLogsOneLineWhenRefusedFileMoveFails() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        // The refused file sorts first: returning the good job proves the
        // retirement failure neither aborts the drain nor consumes its limit.
        let name = try await seed(fs, goodPhys: 2, poisonPhys: 1)
        let poisonBytes = try Data(contentsOf: root.appendingPathComponent("new/\(name)"))
        let doneDir = root.appendingPathComponent("done")
        defer {
            try? FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: doneDir.path)
        }
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o555], ofItemAtPath: doneDir.path)
        let lines = Lines()

        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(limit: 1)
        }

        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(try Data(contentsOf: root.appendingPathComponent("cur/\(name)")) == poisonBytes)
        #expect(lines.all == ["refused job file not retired: move to done/ failed (errno \(EACCES)) for \(name)"])
    }

    @Test(.enabled(if: geteuid() != 0, "root bypasses the 0o555 done/ permissions"))
    func streamDrainLogsOneLineWhenRefusedFileMoveFails() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        // The refused file sorts first, before the one deliverable job.
        let name = try await seed(fs, goodPhys: 2, poisonPhys: 1)
        let poisonPath = root.appendingPathComponent("new/\(name)")
        let poisonBytes = try Data(contentsOf: poisonPath)
        let doneDir = root.appendingPathComponent("done")
        defer {
            try? FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: doneDir.path)
        }
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o555], ofItemAtPath: doneDir.path)
        let lines = Lines()

        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(stream: StreamID(rawValue: "s"), limit: 1)
        }

        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(try Data(contentsOf: poisonPath) == poisonBytes)
        #expect(lines.all == ["refused job file not retired: move to done/ failed (errno \(EACCES)) for \(name)"])
    }

    @Test func allStreamsDrainLogsOneLineWhenDoneDirectoryIsMissing() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        // The refused file sorts first, so returning the good job also proves
        // a missing done/ neither aborts the drain nor consumes its limit.
        let name = try await seed(fs, goodPhys: 2, poisonPhys: 1)
        let poisonBytes = try Data(contentsOf: root.appendingPathComponent("new/\(name)"))
        try FileManager.default.removeItem(at: root.appendingPathComponent("done"))
        let lines = Lines()

        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(limit: 1)
        }

        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(try Data(contentsOf: root.appendingPathComponent("cur/\(name)")) == poisonBytes)
        #expect(lines.all == ["refused job file not retired: move to done/ failed (errno \(ENOENT)) for \(name)"])
    }

    @Test func streamDrainLogsOneLineWhenDoneDirectoryIsMissing() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        // The refused file sorts first, before the one deliverable job.
        let name = try await seed(fs, goodPhys: 2, poisonPhys: 1)
        let poisonPath = root.appendingPathComponent("new/\(name)")
        let poisonBytes = try Data(contentsOf: poisonPath)
        try FileManager.default.removeItem(at: root.appendingPathComponent("done"))
        let lines = Lines()

        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await fs.drainAvailable(stream: StreamID(rawValue: "s"), limit: 1)
        }

        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(try Data(contentsOf: poisonPath) == poisonBytes)
        #expect(lines.all == ["refused job file not retired: move to done/ failed (errno \(ENOENT)) for \(name)"])
    }

    @Test func allStreamsDrainIsSilentWhenRefusedFileMoveFindsNoEntry() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let name = try await seed(fs, goodPhys: 2, poisonPhys: 1)
        let poisonPath = root.appendingPathComponent("cur/\(name)")
        let doneDir = root.appendingPathComponent("done")
        // A competing drainer takes the source just before retirement. The
        // move's real ENOENT is silent only because that source is gone.
        let lines = Lines()

        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await FilesystemBackend.$beforeRefusedFileMove.withValue({ sourcePath in
                #expect(sourcePath == poisonPath.path)
                #expect(unlink(sourcePath) == 0)
            }) {
                try await fs.drainAvailable(limit: 1)
            }
        }

        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(!FileManager.default.fileExists(atPath: poisonPath.path))
        #expect(FileManager.default.fileExists(atPath: doneDir.path))
        #expect(!FileManager.default.fileExists(atPath: doneDir.appendingPathComponent(name).path))
        #expect(lines.all.isEmpty)
    }

    @Test func streamDrainIsSilentWhenRefusedFileMoveFindsNoEntry() async throws {
        let fs = try FilesystemBackend(root: root, hlcGenerator: HLCGenerator(nodeID: 1))
        let name = try await seed(fs, goodPhys: 2, poisonPhys: 1)
        let poisonPath = root.appendingPathComponent("new/\(name)")
        let doneDir = root.appendingPathComponent("done")
        // The hook takes the source while done/ stays available: ENOENT is
        // silent only for the source-gone competing-drainer case.
        let lines = Lines()

        let drained = try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await FilesystemBackend.$beforeRefusedFileMove.withValue({ sourcePath in
                #expect(sourcePath == poisonPath.path)
                #expect(unlink(sourcePath) == 0)
            }) {
                try await fs.drainAvailable(stream: StreamID(rawValue: "s"), limit: 1)
            }
        }

        #expect(drained.map(\.job.id.rawValue) == ["good"])
        #expect(!FileManager.default.fileExists(atPath: poisonPath.path))
        #expect(FileManager.default.fileExists(atPath: doneDir.path))
        #expect(!FileManager.default.fileExists(atPath: doneDir.appendingPathComponent(name).path))
        #expect(lines.all.isEmpty)
    }

    /// A name outside the characters QueueKit writes cannot forge a line.
    @Test func aForeignNameIsEscaped() {
        #expect(RefusedJobLog.escapedName("0001-s-ab_c.d") == "0001-s-ab_c.d")
        #expect(RefusedJobLog.escapedName("a\nretired x") == "a\\u{a}retired\\u{20}x")
        #expect(RefusedJobLog.escapedName("é") == "\\u{e9}")
    }
}

// MARK: - PersistenceKit drain (QUEUEKIT_SPEC B-6, R-68)

@Suite("Refused row log (QUEUEKIT_SPEC B-6, R-68)")
struct RefusedRowLogTests {

    private func makeStorage() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: storage)
        return storage
    }

    /// Writes a readable job and an unreadable one through `backend`; when
    /// `storedID` is given, the unreadable row's stored id is rewritten to it,
    /// around the backend. Returns the id the unreadable row holds.
    private func seed(
        _ backend: PersistenceKitBackend, _ storage: InMemoryStorage, storedID: String? = nil
    ) async throws -> String {
        let good = UnreadableExtensionsScenario.job(1), bad = UnreadableExtensionsScenario.job(2)
        try await backend.write(good)
        try await backend.write(bad)
        try await UnreadableExtensionsScenario.corruptExtensions(of: bad.id, in: storage)
        guard let storedID else { return bad.id.rawValue }
        let n = try await storage.rowStore.update(
            table: queueKitTableName, values: ["id": .text(storedID)],
            where: UnreadableExtensionsScenario.idPredicate(bad.id))
        #expect(n == 1, "the fixture rewrites one id")
        return storedID
    }

    private func drain(_ backend: PersistenceKitBackend, into lines: RefusedJobLogTests.Lines) async throws -> [String] {
        try await RefusedJobLog.$tap.withValue({ lines.append($0) }) {
            try await backend.drainAvailable(limit: 100_000)
        }.map(\.job.id.rawValue)
    }

    /// A refused row the drain retires writes one line naming its job id,
    /// never the stored text.
    @Test func aRetiredRefusedRowLogsOneLineNamingTheJob() async throws {
        let storage = try await makeStorage()
        let backend = PersistenceKitBackend(storage: storage)
        let id = try await seed(backend, storage)
        let lines = RefusedJobLogTests.Lines()
        #expect(try await drain(backend, into: lines) == ["job-1"])
        #expect(lines.all == [
            "drain refused job \(id): stored row does not decode (decodingFailed); retired as done/blocked"])
        #expect(!lines.all.joined().contains("not json"))
        #expect(try await drain(backend, into: lines).isEmpty)
        #expect(lines.all.count == 1, "a retired row is not refused again")
    }

    /// A retire whose guarded update matched no row writes a report instead
    /// of the retired line.
    @Test func aRetireThatMatchesNoRowLogsAReport() async throws {
        let inner = try await makeStorage()
        let backend = PersistenceKitBackend(storage: RetireMissStorage(inner: inner))
        let id = try await seed(PersistenceKitBackend(storage: inner), inner)
        let lines = RefusedJobLogTests.Lines()
        #expect(try await drain(backend, into: lines) == ["job-1"])
        #expect(lines.all == [
            "drain refused job \(id): stored row does not decode (decodingFailed); the retire matched no row, so it stays in cur"])
    }

    /// A stored id outside the characters QueueKit writes cannot forge a line.
    @Test func aCraftedStoredIDIsEscaped() async throws {
        let storage = try await makeStorage()
        let backend = PersistenceKitBackend(storage: storage)
        _ = try await seed(backend, storage, storedID: "job-2\ndrain refused job x")
        let lines = RefusedJobLogTests.Lines()
        #expect(try await drain(backend, into: lines) == ["job-1"])
        #expect(lines.all == [
            "drain refused job job-2\\u{a}drain\\u{20}refused\\u{20}job\\u{20}x: stored row does not decode (decodingFailed); retired as done/blocked"])
    }
}

/// Forwarding row store whose retire update (the one that sets
/// `signal_status = "blocked"`) matches no row: it writes nothing and returns
/// 0. Every other call goes to the inner store.
struct RetireMissRowStore: RowStore {
    let inner: any RowStore

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        if values["signal_status"] == .text(ObservationStatus.blocked.rawValue) { return 0 }
        return try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}

/// A real transaction of the inner storage, seen through `RetireMissRowStore`.
struct RetireMissTransaction: StorageTransaction {
    let inner: any StorageTransaction
    var rowStore: any RowStore { RetireMissRowStore(inner: inner.rowStore) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
}

/// Forwarding storage whose transactions miss the drain's retire update.
struct RetireMissStorage: Storage {
    let inner: InMemoryStorage

    var configuration: EstateConfiguration { inner.configuration }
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
        try await inner.transaction(isolation: isolation) { txn in
            try await block(RetireMissTransaction(inner: txn))
        }
    }
}
