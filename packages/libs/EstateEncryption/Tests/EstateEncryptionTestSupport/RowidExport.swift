import EstateEncryption
import Foundation
import SQLCipher
import Testing

private typealias Migrator = EstateEncryptionMigrator

/// A plaintext source built from `setup`, exported through the shipped
/// `EstateEncryptionMigrator.exportEncryptedCopy`. Both files live in one temporary directory,
/// which `discard()` removes.
public struct RowidExport {
    public let directory: URL
    public let source: URL
    public let copy: URL

    /// Builds the source from `setup`, then exports it. A throw from either step
    /// removes the directory first, so a failed setup or export leaves nothing
    /// behind.
    public static func make(setup: [String]) throws -> RowidExport {
        let fixture = try makeSource(setup: setup)
        do {
            try Migrator.exportEncryptedCopy(from: fixture.source, to: fixture.copy, key: rowidTestKey)
        } catch {
            fixture.discard()
            throw error
        }
        return fixture
    }

    /// Builds the source from `setup` and stops there, so a test can run the
    /// export itself and inspect the destination. Each setup statement goes
    /// through `EstateEncryptionMigrator.exec`, so a broken fixture fails the test with SQLite's
    /// message. A throw from the setup removes the directory first. Otherwise the
    /// caller calls `discard()`.
    public static func makeSource(setup: [String]) throws -> RowidExport {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("ee-rowid-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let fixture = RowidExport(
            directory: directory,
            source: directory.appendingPathComponent("source.sqlite"),
            copy: directory.appendingPathComponent("copy.sqlite"))
        do {
            try fixture.buildSource(setup)
        } catch {
            fixture.discard()
            throw error
        }
        return fixture
    }

    /// Runs `setup` against a new plaintext database at `source`. The connection
    /// closes before the export opens the file, so the export sees only what
    /// the setup committed.
    private func buildSource(_ setup: [String]) throws {
        let db = try Migrator.openRaw(path: source.path)
        defer { sqlite3_close_v2(db) }
        for statement in setup {
            try Migrator.exec(db, sql: statement, step: "setup")
        }
    }

    /// Removes the directory with the source and the copy.
    public func discard() {
        try? FileManager.default.removeItem(at: directory)
    }

    /// The rows of `sql` read from the plaintext source.
    public func sourceRows(_ sql: String) throws -> [[RowidCell]] {
        let db = try Migrator.openRaw(path: source.path)
        defer { sqlite3_close_v2(db) }
        return try rowidRows(db, sql)
    }

    /// The rows of `sql` read from the encrypted copy. The copy is opened with
    /// the shipped `openRaw(path:keyHex:)`, so the read goes through the same
    /// keying path a consumer uses.
    public func copyRows(_ sql: String) throws -> [[RowidCell]] {
        let db = try Migrator.openRaw(path: copy.path, keyHex: Migrator.keyHex(rowidTestKey))
        defer { sqlite3_close_v2(db) }
        return try rowidRows(db, sql)
    }

    /// Runs the export on this fixture and returns the `sqlite` error it throws,
    /// as its step and detail. The export removes the copy when it fails, and a
    /// test checks that. A success, or an error of another kind, is recorded as an
    /// issue and returns nil.
    public func exportSQLiteFailure() -> (step: String, detail: String)? {
        do {
            try Migrator.exportEncryptedCopy(from: source, to: copy, key: rowidTestKey)
        } catch let Migrator.MigrationError.sqlite(step, detail) {
            return (step, detail)
        } catch {
            Issue.record("the export must throw a sqlite error, got \(error)")
            return nil
        }
        Issue.record("the export must fail for this source, but it succeeded")
        return nil
    }
}
