// ExportDestinationTests+CreateAndWrite.swift
//
// A destination that cannot be created or checked is refused; a fresh destination exports a
// copy that opens with the key; a path with a space and a percent escape is written at its
// decoded path. Default lane.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// The refusal for a destination whose path cannot be checked.
private func couldNotBeCheckedRefusal() -> Migrator.MigrationError {
    .sqlite(step: "attach", detail: "the destination could not be checked")
}

/// The refusal for a destination the exclusive create could not make.
private func couldNotBeCreatedRefusal() -> Migrator.MigrationError {
    .sqlite(step: "attach", detail: "the destination could not be created")
}

/// The first column of the first row that `sql` returns, or nil when the statement
/// fails or returns no row. Every call passes a fixed literal.
private func scalarInt(_ db: OpaquePointer, _ sql: String) -> Int64? {
    var stmt: OpaquePointer?
    guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else { return nil }
    defer { sqlite3_finalize(stmt) }
    guard sqlite3_step(stmt) == SQLITE_ROW else { return nil }
    return sqlite3_column_int64(stmt, 0)
}

/// The ways the V12 destination URL can be built. Each one names the same literal
/// file, `copy with space %41.sqlite`, and differs only in how Foundation stores
/// the path.
enum DestinationSpelling: String, CaseIterable, Sendable {
    /// `URL(fileURLWithPath:)` over the literal path.
    case fileURLWithPath
    /// `appendingPathComponent` with the literal name.
    case appendingPathComponent
    /// `URL(string:)` over a percent-encoded string, so the file name is decoded
    /// from `%2541` back to `%41` and from `%20` to a space.
    case percentEncodedString
    /// `URL(string:)` over a string whose directory part is `sub%2F`. For this URL
    /// `path` keeps the escape as text (`sub%2Fcopy...`), while
    /// `path(percentEncoded: false)` decodes it to a slash (`sub/copy...`). The file
    /// belongs in `sub`, which the test creates first.
    case encodedSlashInDirectory
}

/// The destination URL for `spelling`, naming `name` in the folder the spelling
/// implies: `dir`, or `dir/sub` for `encodedSlashInDirectory`, which creates `sub`.
private func spelledDestination(
    _ spelling: DestinationSpelling, in dir: URL, name: String
) throws -> URL {
    switch spelling {
    case .fileURLWithPath:
        return URL(fileURLWithPath: dir.path + "/" + name)
    case .appendingPathComponent:
        return dir.appendingPathComponent(name)
    case .percentEncodedString:
        let encoded = try #require(
            name.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed))
        return try #require(URL(string: "file://" + dir.path + "/" + encoded))
    case .encodedSlashInDirectory:
        // The decoded path names `dir/sub/<name>`, so `sub` must exist before the
        // export can create the file there.
        try FileManager.default.createDirectory(
            at: dir.appendingPathComponent("sub", isDirectory: true),
            withIntermediateDirectories: false)
        let encoded = try #require(
            name.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed))
        return try #require(URL(string: "file://" + dir.path + "/sub%2F" + encoded))
    }
}

extension ExportDestinationTests {

    /// A destination inside a directory the process cannot write is refused as not
    /// created. The existence check finds nothing there, and the exclusive create
    /// then fails with a permission error. The directory is made writable again in
    /// the teardown.
    ///
    /// The test is enabled only for a process whose effective uid is not 0. A
    /// process that runs as root ignores the directory's mode, so the create
    /// succeeds, and the test is skipped with that stated reason.
    @Test(.enabled(
        if: geteuid() != 0,
        "root ignores the directory's mode (euid 0), so the create succeeds and nothing is refused"))
    func aDestinationInAReadOnlyDirectoryIsRefusedAsNotCreated() throws {
        let dir = try destinationScratchDirectory()
        let locked = dir.appendingPathComponent("locked", isDirectory: true)
        try FileManager.default.createDirectory(at: locked, withIntermediateDirectories: false)
        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: locked.path)
            try? FileManager.default.removeItem(at: dir)
        }
        let source = try plaintextSource(in: dir)
        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: locked.path)
        let destination = locked.appendingPathComponent("export.sqlite")
        let lockedEntriesBefore = try directoryEntries(locked)

        let thrown = thrownByExport(from: source, to: destination, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == couldNotBeCreatedRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        let lockedEntriesAfter = try directoryEntries(locked)
        #expect(
            lockedEntriesAfter == lockedEntriesBefore,
            "the refused export created an entry in the read-only directory: \(lockedEntriesAfter)")
    }

    /// A destination whose parent is a regular file cannot be checked. The check
    /// fails with `ENOTDIR`, which is not "no such file", so the export refuses with
    /// the could-not-be-checked refusal and does not treat the path as free. The
    /// regular file is kept byte-identical.
    @Test func aDestinationUnderARegularFileIsRefusedAsNotChecked() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let notes = dir.appendingPathComponent("notes")
        try Data("not a directory\n".utf8).write(to: notes)
        let notesBytes = bytes(at: notes)
        let destination = notes.appendingPathComponent("export.sqlite")

        let thrown = thrownByExport(from: source, to: destination, key: destinationTestKey)
        #expect(
            thrown as? Migrator.MigrationError == couldNotBeCheckedRefusal(),
            "thrown: \(describeThrown(thrown, ifNone: noExportError))")
        #expect(bytes(at: notes) == notesBytes, "the refused export changed the regular file")
    }

    /// A fresh destination exports a ciphertext copy. It opens with the key and holds
    /// the source's rows: the count is 3 and the sum is 6.
    @Test func aFreshDestinationExportsACopyThatOpensWithTheSameRows() throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let destination = dir.appendingPathComponent("encrypted.sqlite")

        try Migrator.exportEncryptedCopy(from: source, to: destination, key: destinationTestKey)

        #expect(
            Migrator.detectEstateFileState(at: destination) == .ciphertext,
            "the export did not produce a ciphertext estate")
        let db = try Migrator.openRaw(
            path: destination.path, keyHex: Migrator.keyHex(destinationTestKey))
        defer { sqlite3_close_v2(db) }
        #expect(scalarInt(db, "SELECT count(*) FROM t;") == 3, "the copy does not hold 3 rows")
        #expect(scalarInt(db, "SELECT sum(v) FROM t;") == 6, "the copy's values do not sum to 6")
    }

    /// A destination whose path holds a space and a literal `%41` is written at the
    /// decoded path, the one `path(percentEncoded: false)` returns. The folder then
    /// holds exactly that one file, and nothing lands at any other spelling of the
    /// name: not at the `path` spelling either, which differs from the decoded path
    /// for the encoded-slash spelling. Each way of building the URL is run.
    ///
    /// Before the export, the test checks that the decoded path is the literal
    /// name. Its failure message shows `path` as well, so a mismatch between the
    /// two is visible.
    @Test(arguments: DestinationSpelling.allCases)
    func aDestinationPathWithASpaceAndAPercentEscapeIsWrittenAtItsDecodedPath(
        spelling: DestinationSpelling
    ) throws {
        let dir = try destinationScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let name = "copy with space %41.sqlite"
        let destination = try spelledDestination(spelling, in: dir, name: name)
        let folder =
            spelling == .encodedSlashInDirectory
            ? dir.appendingPathComponent("sub", isDirectory: true) : dir
        let literal = folder.path + "/" + name
        let decoded = destination.path(percentEncoded: false)
        let plain = destination.path
        let encoded = destination.path(percentEncoded: true)
        #expect(
            decoded == literal,
            "test premise (\(spelling.rawValue)): path(percentEncoded: false) is \(decoded), not \(literal); path is \(plain); path(percentEncoded: true) is \(encoded)")

        try Migrator.exportEncryptedCopy(from: source, to: destination, key: destinationTestKey)

        let entries = try directoryEntries(dir)
        let expectedEntries =
            spelling == .encodedSlashInDirectory
            ? ["source.sqlite", "sub"] : ["source.sqlite", name]
        #expect(
            entries == expectedEntries.sorted(),
            "\(spelling.rawValue): the directory holds \(entries); path is \(plain), path(percentEncoded: true) is \(encoded)")
        if spelling == .encodedSlashInDirectory {
            let subEntries = try directoryEntries(folder)
            #expect(
                subEntries == [name],
                "\(spelling.rawValue): the sub folder holds \(subEntries), not exactly \(name)")
        }
        #expect(
            entryExists(decoded),
            "\(spelling.rawValue): nothing was written at the decoded path \(decoded)")
        #expect(
            Migrator.detectEstateFileState(at: URL(fileURLWithPath: decoded)) == .ciphertext,
            "\(spelling.rawValue): the file at the decoded path is not a ciphertext estate")
    }
}
