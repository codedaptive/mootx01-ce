import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

/// An ordinary second open must preserve a live connection's main-file lock.
/// The probe is a child because POSIX file locks are owned by the process.
@Suite("SQLite ordinary open lock", .persistenceScratchDirectory)
struct SQLiteOrdinaryOpenLockIntegrationTests {
    @Test(.enabled(if: FileManager.default.isExecutableFile(atPath: "/usr/bin/sqlite3"),
                   "Not exercised: /usr/bin/sqlite3 is absent (PersistenceKit SPEC lock-gate policy)"))
    func secondOrdinaryOpenKeepsTheLiveConnectionsLock() async throws {
        let url = PersistenceScratchDirectory.url("ordinary-open-lock.sqlite")
        let configuration = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 0))
        let schema = SchemaDeclaration(
            kitID: "OrdinaryOpenLock", version: 1,
            tables: [TableDeclaration(name: "lock_probe", columns: [.text("id")], primaryKey: ["id"])])

        let initial = try SQLiteStorage(configuration: configuration)
        try await initial.open(schema: schema)
        await initial.close()
        let header = try Data(contentsOf: url)
        try #require(header.count >= 16)
        try #require(header.prefix(16) == Data("SQLite format 3\0".utf8))

        let storageA = try SQLiteStorage(configuration: configuration)
        do {
            try await storageA.transaction(isolation: .serializable) { _ in
                let before = try exclusiveProbe(url)
                #expect(before.status != 0 && before.error.contains("database is locked"),
                        "The child must see A's lock before the second open: \(before)")

                let storageB = try SQLiteStorage(configuration: configuration)
                let after = try exclusiveProbe(url)
                #expect(after.status != 0 && after.error.contains("database is locked"),
                        "The second ordinary open must not release A's lock: \(after)")
                await storageB.close()
            }
            await storageA.close()
        } catch {
            await storageA.close()
            throw error
        }

        let released = try exclusiveProbe(url)
        #expect(released.status == 0 && released.output == "exclusive\n42\n" && released.error.isEmpty,
                "The child must acquire the lock after A is closed: \(released)")
    }
}

private struct SQLiteExclusiveProbeResult {
    let status: Int32
    let output: String
    let error: String
}

private func exclusiveProbe(_ url: URL) throws -> SQLiteExclusiveProbeResult {
    let child = Process()
    let output = Pipe()
    let errors = Pipe()
    child.executableURL = URL(fileURLWithPath: "/usr/bin/sqlite3")
    child.arguments = ["-cmd", ".timeout 0", url.path,
                       "PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE; SELECT 42;"]
    child.standardOutput = output
    child.standardError = errors
    try child.run()
    child.waitUntilExit()
    return SQLiteExclusiveProbeResult(
        status: child.terminationStatus,
        output: String(decoding: output.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self),
        error: String(decoding: errors.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self))
}
