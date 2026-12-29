import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import SQLCipher
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#elseif os(Windows)
import ucrt
#endif
enum Replacement: String, CaseIterable { case renameOver, deleteAndRecreate }
enum BState: String, CaseIterable { case bHeld, bClosed }
enum Outcome: CustomStringConvertible {
    case green, refused, partial(moved: [Int], before: [FileState?])
    static let names = ["P", "P-wal", "P-shm", "Q", "Q-wal", "Q-shm"]
    var description: String {
        switch self {
        case .green: return "green"
        case .refused: return "refused"
        case .partial(let moved, _):
            let unmoved = Self.names.indices.filter { !moved.contains($0) }
            return "partial moved: \(moved.map { Self.names[$0] }.joined(separator: ",")); unmoved: \(unmoved.map { Self.names[$0] }.joined(separator: ","))"
        }
    }
}
struct FileState: Equatable { let size: Int64; let device, inode: Int64? }
func fileSize(_ path: String) throws -> Int64 {
    let size = try FileManager.default.attributesOfItem(atPath: path)[.size] as? NSNumber
    return try #require(size?.int64Value)
}
func replaceFile(_ source: String, _ destination: String) throws {
    if rename(source, destination) != 0 { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
}

final class RawDatabase {
    private(set) var handle: OpaquePointer?
    init(_ path: String) throws {
        let rc = try SQLiteOpen.sqliteOpenV2(path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        try #require(rc == SQLITE_OK)
        try #require(handle != nil)
    }
    func exec(_ sql: String) throws { try #require(sqlite3_exec(handle, sql, nil, nil, nil) == SQLITE_OK) }
    func scalar(_ sql: String) throws -> String { try rawScalar(handle, sql) }
    func close() throws { try #require(sqlite3_close(handle) == SQLITE_OK); handle = nil }
}
func rawScalar(_ handle: OpaquePointer?, _ sql: String) throws -> String {
    var statement: OpaquePointer?
    try #require(sqlite3_prepare_v2(handle, sql, -1, &statement, nil) == SQLITE_OK)
    defer { sqlite3_finalize(statement) }
    try #require(sqlite3_step(statement) == SQLITE_ROW)
    return String(cString: try #require(sqlite3_column_text(statement, 0)))
}

struct ReplacementFixture {
    let p: String
    let q: String
    init(_ directory: URL, buildRaw: Bool = true) throws {
        p = directory.appendingPathComponent("a.sqlite").path
        q = directory.appendingPathComponent("b.sqlite").path
        guard buildRaw else { return }
        let builder = try RawDatabase(q)
        try builder.exec("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE b_rows(id TEXT PRIMARY KEY); INSERT INTO b_rows VALUES ('b-one'),('b-two'),('b-three');")
        #expect(try builder.scalar("SELECT group_concat(id, ',') FROM (SELECT id FROM b_rows ORDER BY id)") == "b-one,b-three,b-two")
        #expect(try fileSize(q + "-wal") > 32)
        try #require(persistencekit_sqlite_set_no_ckpt_on_close(builder.handle, 1) == SQLITE_OK)
        try builder.close()
        #expect(try fileSize(q + "-wal") > 32)
    }
    var paths: [String] { [p, p + "-wal", p + "-shm", q, q + "-wal", q + "-shm"] }
    func replace(_ method: Replacement) throws -> Outcome {
        let before = try snapshot()
        let suffixes = ["", "-wal", "-shm"]
        let steps = method == .renameOver ? suffixes.map { (q + $0, p + $0) } :
            suffixes.map { (p + $0, "") } + suffixes.map { (q + $0, p + $0) }
        var moved = [Bool](repeating: false, count: 6)
        for (index, step) in steps.enumerated() {
            if index > 0 && step.0 != q && !FileManager.default.fileExists(atPath: step.0) { continue }
            do {
                if step.1.isEmpty {
                    if remove(step.0) != 0 { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
                    moved[index] = true
                } else {
                    try replaceFile(step.0, step.1)
                    moved[index % 3] = true; moved[index % 3 + 3] = true
                }
            } catch {
                let after = try snapshot()
                #if os(Windows)
                let ns = error as NSError
                let underlying = (ns.userInfo[NSUnderlyingErrorKey] as? NSError) ?? ns
                if underlying.domain == NSPOSIXErrorDomain && [Int(EACCES), Int(EPERM), Int(EBUSY)].contains(underlying.code) {
                    if index == 0 {
                        for index in paths.indices { #expect(after[index] == before[index]) }
                        return .refused
                    }
                    let changed = paths.indices.filter { moved[$0] }
                    return .partial(moved: changed, before: changed.map { after[$0] })
                }
                #endif
                throw StorageError.backendError(underlying: "replacement step \(index + 1) \(step): \(error); paths and state: \(Array(zip(paths, after)))")
            }
        }
        return .green
    }
    func held(_ state: BState) throws -> RawDatabase? {
        guard state == .bHeld else { return nil }
        let db = try RawDatabase(p)
        #expect(try db.scalar("SELECT group_concat(id, ',') FROM (SELECT id FROM b_rows ORDER BY id)") == "b-one,b-three,b-two")
        return db
    }
    func beforeClose() throws -> Int64 {
        let size = try fileSize(p + "-wal")
        #expect(size > 32)
        return size
    }
    func verifyAfterClose(_ size: Int64, held: RawDatabase?) throws {
        #expect(FileManager.default.fileExists(atPath: p + "-wal"))
        #expect(try fileSize(p + "-wal") == size)
        #expect(FileManager.default.fileExists(atPath: p + "-shm"))
        let reader = try RawDatabase(p)
        try verify(reader)
        try reader.close()
        try held?.close()
        let after = try RawDatabase(p)
        try verify(after)
        try after.close()
    }
    func verify(_ db: RawDatabase) throws {
        #expect(try db.scalar("SELECT group_concat(id, ',') FROM (SELECT id FROM b_rows ORDER BY id)") == "b-one,b-three,b-two")
        #expect(try db.scalar("PRAGMA integrity_check") == "ok")
        #expect(try db.scalar("SELECT count(*) FROM sqlite_master WHERE name IN ('a_items','a_rows')") == "0")
    }
}
func admitEmpty(_ path: String) async throws -> SQLiteStorage {
    try Data().write(to: URL(fileURLWithPath: path), options: .withoutOverwriting)
    let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: URL(fileURLWithPath: path), busyTimeout: 5))
    let storage = try #require(try SQLiteStorage.admit(configuration: config))
    try await storage.activate()
    return storage
}
func writeA(_ storage: SQLiteStorage) async throws {
    try await storage.open(schema: SchemaDeclaration(kitID: "CloseA", version: 1,
        tables: [TableDeclaration(name: "a_items", columns: [.text("id")], primaryKey: ["id"])]))
    for id in ["a-one", "a-two"] { _ = try await storage.rowStore.insert(table: "a_items", values: ["id": .text(id)]) }
    #expect(try await storage.rowStore.count(table: "a_items", where: nil) == 2)
}
