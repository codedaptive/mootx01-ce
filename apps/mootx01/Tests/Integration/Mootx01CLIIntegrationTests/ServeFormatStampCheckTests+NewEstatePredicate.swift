// ServeFormatStampCheckTests+NewEstatePredicate.swift
//
// ServeFormatStampCheckTests: the new-estate test of a stdio serve against the file-state
// predicate (S1 a to e).
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension ServeFormatStampCheckTests {

    // MARK: stdio serve, the new-estate test against the file-state predicate (S1)
    //
    // The old predicate was `FileManager.default.fileExists` on the database path. The new
    // one is `ServeCommand.isNewEstate`, which classifies the file with
    // `EstateOpenPosture.fileState`: lstat first, so a symbolic link is judged as a link and
    // a directory at the path is `.absent`; a zero-length regular file is `.empty`. The four
    // inputs below are the ones where `fileExists` and the classifier give different answers
    // for the same path. Each test records what serve does today.
    //
    // Each input is a transient estate (`--db <dir>`), so no Keychain is touched. Each runs
    // through `serve --db`, the stdio serve. For the inputs that refuse, the expected line is
    // built from the error the same library call throws, because the text carries the path;
    // the directory case (b) spells its line out.

    // S1 (a): a zero-length database file. `fileExists` says the estate exists, so the old
    // predicate checks its stamp and refuses. The classifier says `.empty`, a new estate:
    // serve creates it and stamps it current. The stdio serve then reads standard input to
    // its end, so standard input is at end-of-file for this one run.
    // slow: end-to-end product validation (live estate, FDC build)
    @Test("S1 a zero-length database file is a new estate: serve creates it, stamps it current and exits 0 once standard input ends")
    func zeroLengthDatabaseIsANewEstate() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("zero-length", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let record = EstateRecord(name: "zero-length", directory: directory, kind: .transient)
        try Data().write(to: record.databaseURL)
        let namesBefore = try FormatStampFixture.names(in: directory)

        let run = try await FormatStampFixture.withSubjectRiderOff {
            try await FormatStampFixture.withStandardInputAtEnd {
                try await MultiEstateMountCLI.run(["serve", "--db", directory.path], in: scratch)
            }
        }

        #expect(!run.timedOut, "the run did not finish")
        #expect(run.exit == 0, "a zero-length estate is created, so the serve exits 0 at end of standard input")
        let lines = run.stderr.components(separatedBy: "\n")
        #expect(lines.contains("first-run: creating estate 'zero-length' at \(record.databaseURL.path)"),
                "the first-run line names the estate; stderr was: \(run.stderr)")
        #expect(lines.contains("mootx01 serve exiting (stdin closed)"),
                "the stdio serve ends when standard input ends; stderr was: \(run.stderr)")
        #expect(!run.stderr.contains("cannot open SQLite estate"),
                "a new estate is not stamp-checked, so no stamp refusal prints")
        let stamp = try await FormatStampFixture.formatStamp(of: record)
        #expect(stamp == .current, "the created estate is stamped at the current format")
        // The files the first run leaves beside the database: estate.json and queue.sqlite.
        // SQLite sidecars may or may not remain, because the serve does not close its storage.
        let created = try FormatStampFixture.names(in: directory).subtracting(namesBefore)
        let persistent = created.filter { !($0.hasSuffix("-wal") || $0.hasSuffix("-shm")) }.sorted()
        #expect(persistent == [EstateCatalogNames.manifest, EstateCatalogNames.queue].sorted(),
                "the first run leaves estate.json and queue.sqlite beside the database; created: \(created.sorted())")
    }

    // S1 (b): a directory at the database path. The file-state classifier says `.absent`, a
    // new estate, so serve mints its new-database token first, and GeniusLocusKit's
    // `EstateDatabaseClassifier.sqliteFile(at:)` refuses a directory there, before the SQLite
    // open, any stamp check or any create runs.
    @Test("S1 a directory at the database path is refused by the new-database classifier, and nothing is created")
    func directoryAtDatabasePathIsRefusedByTheClassifier() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("directory-at-path", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let record = EstateRecord(name: "directory-at-path", directory: directory, kind: .transient)
        try FileManager.default.createDirectory(at: record.databaseURL, withIntermediateDirectories: true)
        let namesBefore = try FormatStampFixture.names(in: directory)

        let run = try await MultiEstateMountCLI.run(["serve", "--db", directory.path], in: scratch)

        #expect(!run.timedOut, "the run did not finish")
        #expect(run.exit == 1, "a directory at the database path is refused, exit 1")
        // GeniusLocusKit's classifier refusal (`EstateFormatError.storage`), written out here.
        FormatStampExpect.refused(run, line:
            "mootx01 serve fatal: estate format storage failure: the database path \(record.databaseURL.path) is a directory, not a database file")
        #expect(!run.stderr.contains("SQLite open failed"),
                "the classifier refuses before the SQLite open, so no open line prints")
        #expect(!run.stderr.contains("cannot open SQLite estate"),
                "the classifier refuses before the stamp check, so no stamp line prints")
        var isDirectory: ObjCBool = false
        let exists = FileManager.default.fileExists(atPath: record.databaseURL.path, isDirectory: &isDirectory)
        #expect(exists && isDirectory.boolValue, "the directory at the database path is still a directory")
        #expect(try FormatStampFixture.names(in: directory) == namesBefore,
                "a refused serve leaves the estate directory's names as they were")
    }

    // S1 (c): a dangling symbolic link at the database path. `fileExists` follows the link
    // to a missing target and says the estate is absent. The classifier judges the link
    // itself. The catalog's file check refuses the link before the posture or the open runs,
    // so the target is never created.
    @Test("S1 a dangling symbolic link at the database path is refused by the catalog's file check, and its target is never created")
    func danglingSymlinkIsRefusedBeforeAnyTargetIsCreated() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("dangling-link", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let record = EstateRecord(name: "dangling-link", directory: directory, kind: .transient)
        let target = directory.appendingPathComponent("missing-target.sqlite")
        try FileManager.default.createSymbolicLink(
            atPath: record.databaseURL.path, withDestinationPath: target.path)
        let namesBefore = try FormatStampFixture.names(in: directory)
        let expected = FormatStampText.fatalLine(try FormatStampFixture.thrownError {
            try EstateCatalog.verifyFilesStayInside(record)
        })

        let run = try await MultiEstateMountCLI.run(["serve", "--db", directory.path], in: scratch)

        FormatStampExpect.refused(run, line: expected)
        #expect(!FileManager.default.fileExists(atPath: target.path),
                "the link's target must not be created by a refused serve")
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: record.databaseURL.path) == target.path,
                "the symbolic link is left as it was")
        #expect(try FormatStampFixture.names(in: directory) == namesBefore,
                "a refused serve leaves the estate directory's names as they were")
    }

    // S1 (d): a database path under a regular file. `fileExists` says the path is absent,
    // a new estate. The classifier gets ENOTDIR from lstat and calls it ciphertext, an
    // existing estate. The posture resolves before any open and refuses the input. The
    // refusal text says the estate is encrypted and its key cannot be loaded, although no
    // file can be at this path: the classifier reads an unreadable path as ciphertext.
    @Test("S1 a database path under a regular file is refused by the posture, and the file is left as it was")
    func pathUnderARegularFileIsRefusedByThePosture() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let blocker = scratch.estates.appendingPathComponent("regular-file", isDirectory: false)
        let blockerBytes = Data("a regular file, not a directory\n".utf8)
        try blockerBytes.write(to: blocker)
        let directory = blocker.appendingPathComponent("est", isDirectory: true)
        let record = EstateRecord(name: "est", directory: directory, kind: .transient)
        let expected = FormatStampText.postureLine(try FormatStampFixture.thrownError {
            _ = try ServeCommand.resolveAtRestPosture(for: record)
        })

        let run = try await MultiEstateMountCLI.run(["serve", "--db", directory.path], in: scratch)

        FormatStampExpect.refused(run, text: expected)
        #expect(!run.stderr.contains("SQLite open failed"),
                "the posture refuses before the SQLite open; stderr was: \(run.stderr)")
        #expect(try Data(contentsOf: blocker) == blockerBytes, "the regular file is left as it was")
        #expect(!FileManager.default.fileExists(atPath: directory.path),
                "nothing is created under the regular file")
    }

    // S1 (e): a zero-length database file with a non-empty `-wal`. The classifier reads the
    // sibling `-wal` with bytes and calls the file ciphertext, so it is an existing estate.
    // The posture for a transient estate refuses ciphertext before the SQLite open, so the
    // PersistenceKit keyless guard is not reached. Both files are left as they were.
    @Test("S1 a zero-length database with a non-empty -wal is refused by the posture before any SQLite open, and both files are left as they were")
    func zeroLengthDatabaseWithWALIsRefusedByThePosture() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("zero-with-wal", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let record = EstateRecord(name: "zero-with-wal", directory: directory, kind: .transient)
        try Data().write(to: record.databaseURL)
        let walURL = URL(fileURLWithPath: record.databaseURL.path + "-wal")
        let walBytes = Data(repeating: 0x5A, count: 64)
        try walBytes.write(to: walURL)
        let namesBefore = try FormatStampFixture.names(in: directory)
        let expected = FormatStampText.postureLine(try FormatStampFixture.thrownError {
            _ = try ServeCommand.resolveAtRestPosture(for: record)
        })

        let run = try await MultiEstateMountCLI.run(["serve", "--db", directory.path], in: scratch)

        FormatStampExpect.refused(run, text: expected)
        #expect(!run.stderr.contains("cannot open SQLite estate"),
                "the posture refuses first, so no stamp line prints")
        #expect(try Data(contentsOf: record.databaseURL).isEmpty, "the zero-length database is left zero-length")
        #expect(try Data(contentsOf: walURL) == walBytes, "the -wal is left as it was")
        #expect(try FormatStampFixture.names(in: directory) == namesBefore,
                "a refused serve leaves the estate directory's names as they were")
    }
}

#endif
