import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

/// Joins the ordinary SQLiteStorage constructor to a real second-process SQLite lock.
/// The release delay creates contention; no elapsed time is an acceptance criterion.
@Suite("SQLite new-open busy timeout", .persistenceScratchDirectory)
struct SQLiteNewOpenBusyTimeoutIntegrationTests {
    @Test(.enabled(if: FileManager.default.isExecutableFile(atPath: "/usr/bin/sqlite3"),
                   "Not exercised: /usr/bin/sqlite3 is absent (PersistenceKit SPEC lock-gate policy)"))
    func ordinaryNewOpenSucceedsAfterExternalWriteLockRelease() async throws {
        let url = PersistenceScratchDirectory.url("new-estate.sqlite")
        #expect(!FileManager.default.fileExists(atPath: url.path))
        let holder = try FreshSQLiteLockHolder(
            database: url, ready: PersistenceScratchDirectory.url("lock-held.txt"))
        // The shell creates only a plaintext header, not a PersistenceKit schema.
        // A zero-length file under a writer can fail closed in key classification,
        // before SQLite setup. This header keeps the ordinary new-connection path
        // under test; it never substitutes init(existingFileAt:) or admission.
        #expect(try Data(contentsOf: url).prefix(16) == Data("SQLite format 3\0".utf8))
        let estateID = UUID()
        func configuration(_ timeout: TimeInterval) -> EstateConfiguration {
            EstateConfiguration(estateID: estateID, backend: .sqlite(url: url, busyTimeout: timeout))
        }

        // Positive lock witness: without a busy handler this same ordinary open fails.
        do {
            let unexpected = try SQLiteStorage(configuration: configuration(0))
            await unexpected.close()
            Issue.record("The zero-timeout control opened through the external exclusive lock")
        } catch let error as StorageError {
            guard case .backendError(let message) = error else { throw error }
            #expect(message.contains("database is locked") || message.contains("database table is locked"),
                    "Expected SQLite lock refusal: \(message)")
        }
        #expect(try Data(contentsOf: url).prefix(16) == Data("SQLite format 3\0".utf8))

        let release = holder.releaseAfterHalfSecond()
        let opened = Result { try SQLiteStorage(configuration: configuration(5)) }
        // Join the release even if the constructor failed: no child outlives the fixture.
        try await release.value
        try holder.requireSuccessfulExit()
        let storage = try opened.get()
        do {
            #expect(storage.admittedFileState == nil, "This must remain the ordinary constructor")
            let table = TableDeclaration(
                name: "after_release", columns: [.text("id"), .int("value")], primaryKey: ["id"])
            try await storage.open(schema: SchemaDeclaration(kitID: "BusyOpenProbe", version: 1, tables: [table]))
            _ = try await storage.rowStore.insert(
                table: "after_release", values: ["id": .text("ready"), "value": .int(7)])
            let rows = try await storage.rowStore.query(table: "after_release", where: nil)
            #expect(rows.count == 1)
            #expect(rows.first?["id"] == .text("ready"))
            #expect(rows.first?["value"] == .int(7))
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
    }
}

private struct SQLiteLockFixtureFailure: Error {
    let message: String
}

/// A separate process is essential: ordinary-open classification closes a descriptor,
/// which would release a same-process connection's POSIX lock (SPEC ordinary lock rule).
private final class FreshSQLiteLockHolder {
    private let child = Process()
    private let commands = Pipe()
    private let errors = Pipe()

    init(database: URL, ready: URL) throws {
        child.executableURL = URL(fileURLWithPath: "/usr/bin/sqlite3")
        child.arguments = [database.path]
        child.standardInput = commands
        child.standardOutput = FileHandle.nullDevice
        child.standardError = errors
        try child.run()
        do {
            let outputPath = ready.path.replacingOccurrences(of: "\\", with: "\\\\")
                .replacingOccurrences(of: "\"", with: "\\\"")
            let script = ".bail on\n.timeout 0\nPRAGMA journal_mode=DELETE;\nPRAGMA user_version=7;\nBEGIN EXCLUSIVE;\n.output \"\(outputPath)\"\n.print held\n.output stdout\n"
            try commands.fileHandleForWriting.write(contentsOf: Data(script.utf8))
            let deadline = ContinuousClock.now.advanced(by: .seconds(30))
            while ContinuousClock.now < deadline {
                if FileManager.default.fileExists(atPath: ready.path),
                   try Data(contentsOf: ready) == Data("held\n".utf8) { return }
                if !child.isRunning {
                    throw SQLiteLockFixtureFailure(message: "sqlite3 exited before lock readiness: \(child.terminationStatus)")
                }
                // Startup watchdog only, not an outcome duration or speed requirement.
                Thread.sleep(forTimeInterval: 0.01)
            }
            throw SQLiteLockFixtureFailure(message: "sqlite3 did not acknowledge its exclusive lock")
        } catch {
            stopIfRunning()
            throw error
        }
    }

    func releaseAfterHalfSecond() -> Task<Void, Error> {
        let writer = commands.fileHandleForWriting
        return Task.detached {
            try await Task.sleep(for: .milliseconds(500))
            try writer.write(contentsOf: Data("COMMIT;\n.quit\n".utf8))
            try writer.close()
        }
    }

    func requireSuccessfulExit() throws {
        child.waitUntilExit()
        guard child.terminationReason == .exit, child.terminationStatus == 0 else {
            let detail = String(decoding: errors.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
            throw SQLiteLockFixtureFailure(message: "sqlite3 lock holder failed: \(detail)")
        }
    }

    private func stopIfRunning() {
        if child.isRunning {
            child.terminate()
            child.waitUntilExit()
        }
    }

    deinit { stopIfRunning() }
}
