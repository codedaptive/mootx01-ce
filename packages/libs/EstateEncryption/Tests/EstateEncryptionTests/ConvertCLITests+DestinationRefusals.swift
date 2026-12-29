// ConvertCLITests+DestinationRefusals.swift
//
// The convert mode's destination refusals: a destination that names the source by any spelling,
// an existing file, and a case variant of an absent source sibling, each exiting 1 with the
// export's refusal; and a count that fails after a good export, which removes the destination.
// The binary runs as a child process, as in ConvertCLITests.swift.

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// The export's refusal for a destination that names the source database.
private let sameFileLine = "estate encryption attach failed: the destination is the source database\n"

/// The export's refusal for a destination where anything already sits.
private let existsLine = "estate encryption attach failed: the destination already exists\n"

/// A plaintext estate in WAL mode at `dir/source.sqlite`, checkpointed and closed so SQLite has
/// removed its `-wal` and `-shm`. Any that remain are removed here, so the source's sibling names
/// are free when the test starts.
private func walSourceWithoutSiblings(in dir: URL) throws -> URL {
    let path = dir.appendingPathComponent("source.sqlite")
    try writePlaintext(
        at: path,
        sql: "PRAGMA journal_mode = WAL;"
            + "CREATE TABLE drawers (id TEXT PRIMARY KEY);"
            + "INSERT INTO drawers VALUES ('a'), ('b'), ('c');"
            + "PRAGMA wal_checkpoint(TRUNCATE);")
    for suffix in ["-wal", "-shm"] {
        let sibling = URL(fileURLWithPath: path.path + suffix)
        if entryExists(sibling.path) {
            try FileManager.default.removeItem(at: sibling)
        }
    }
    try #require(
        Migrator.detectEstateFileState(at: path) == .plaintext,
        "the WAL source fixture must classify as plaintext")
    return path
}

/// A plaintext estate at `dir/source.sqlite` holding drawers, kg_facts and tunnels, and no
/// `recall_trace`. `gatedTablesSQL` pairs each count with the table at the same position, so three
/// counts create the first three tables and leave `recall_trace` out. The export copies this estate
/// without error, and the CLI's headline count of `recall_trace` is the read that fails.
private func plaintextSourceWithoutRecallTrace(in dir: URL) throws -> URL {
    let path = dir.appendingPathComponent("source.sqlite")
    try writePlaintext(at: path, sql: gatedTablesSQL(rows: [3, 1, 4]))
    try #require(
        Migrator.detectEstateFileState(at: path) == .plaintext,
        "the source fixture without recall_trace must classify as plaintext")
    return path
}

/// True when the temp volume is case-insensitive: a file made as `probe` is found as `PROBE`. The
/// probe directory is removed before this returns. A probe that cannot write returns true, so the
/// test runs and reports the real write error instead of being skipped without a reason.
private func tempVolumeIsCaseInsensitive() -> Bool {
    let dir = FileManager.default.temporaryDirectory.appendingPathComponent(
        "estate-convert-cli-probe-\(UUID().uuidString)", isDirectory: true)
    guard (try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)) != nil
    else { return true }
    defer { try? FileManager.default.removeItem(at: dir) }
    let probe = dir.appendingPathComponent("probe")
    guard (try? Data("x".utf8).write(to: probe)) != nil else { return true }
    return entryExists(dir.appendingPathComponent("PROBE").path)
}

/// Breaches of a destination the export refuses: exit 1, the given stderr line exactly, empty
/// stdout, and no leak of the key on either stream.
private func exportRefusalBreaches(
    _ label: String,
    _ run: ConvertRun,
    expectedStderr: String,
    keyHex: String
) -> [String] {
    outcomeBreaches(label, run, exit: failureExit, stdout: "", stderr: expectedStderr)
        + keyLeakBreaches(label, run, keyHex: keyHex)
}

extension ConvertCLITests {

    // MARK: - Destination refusals (convert mode)

    /// A destination that is the source. `convert S S <valid key>` exits 1 with the same-file
    /// refusal and prints nothing on stdout. The source keeps its bytes and still classifies as
    /// plaintext. The key is valid, so the exit status is the export's, not the key refusal's.
    @Test func aDestinationThatIsTheSourceExits1AndLeavesTheSourcePlaintext() throws {
        try withScratch("destination-is-source") { dir in
            let source = try plaintextSource(in: dir)
            let before = try #require(bytes(at: source))

            let run = try runConvert([raw(source.path), raw(source.path), raw(validKeyHex)])

            var breaches = exportRefusalBreaches(
                "same file", run, expectedStderr: sameFileLine, keyHex: validKeyHex)
            breaches += sourceKeptBreaches(source, before: before)
            expectNoBreaches(breaches)
        }
    }

    /// A destination that is an existing text file. `convert S D <valid key>` with `D` a text file
    /// exits 1 with the already-exists refusal, prints nothing on stdout, and leaves `D`
    /// byte-identical. The file is not the export's to remove.
    @Test func anExistingTextFileDestinationExits1AndIsLeftIntact() throws {
        try withScratch("destination-text-file") { dir in
            let source = try plaintextSource(in: dir)
            let dest = dir.appendingPathComponent("notes.sqlite")
            let note = Data("these are notes, not an estate\n".utf8)
            try note.write(to: dest)

            let run = try runConvert([raw(source.path), raw(dest.path), raw(validKeyHex)])

            var breaches = exportRefusalBreaches(
                "existing text file", run, expectedStderr: existsLine, keyHex: validKeyHex)
            if bytes(at: dest) != note {
                breaches.append("destination bytes changed, or the destination is unreadable")
            }
            expectNoBreaches(breaches)
        }
    }

    /// A destination that is the source's `-wal` sibling. `convert S S-wal <valid key>` exits 1 with
    /// the same-file refusal and prints nothing on stdout. The source keeps its bytes and still
    /// classifies as plaintext, and no file is created at the sibling path.
    @Test func aWALDestinationNamingTheSourceExits1AndLeavesTheSourcePlaintext() throws {
        try withScratch("destination-is-source-wal") { dir in
            let source = try plaintextSource(in: dir)
            let before = try #require(bytes(at: source))
            let dest = URL(fileURLWithPath: source.path + "-wal")

            let run = try runConvert([raw(source.path), raw(dest.path), raw(validKeyHex)])

            var breaches = exportRefusalBreaches(
                "source's -wal", run, expectedStderr: sameFileLine, keyHex: validKeyHex)
            breaches += sourceKeptBreaches(source, before: before)
            if entryExists(dest.path) {
                breaches.append("a file was created at the source's -wal path")
            }
            expectNoBreaches(breaches)
        }
    }

    /// A working-directory-relative spelling of the source. The child runs with the scratch
    /// directory as its working directory and receives `./source.sqlite` as both the source and the
    /// destination, so the destination names the source by a relative spelling. The source keeps its
    /// bytes and still classifies as plaintext.
    @Test func aRelativeSpellingOfTheSourceExits1AndLeavesTheSourcePlaintext() throws {
        try withScratch("relative-spelling") { dir in
            let source = try plaintextSource(in: dir)
            let before = try #require(bytes(at: source))
            let relative = raw("./" + source.lastPathComponent)

            let run = try runConvert(
                [relative, relative, raw(validKeyHex)], workingDirectory: dir)

            var breaches = exportRefusalBreaches(
                "relative spelling", run, expectedStderr: sameFileLine, keyHex: validKeyHex)
            breaches += sourceKeptBreaches(source, before: before)
            expectNoBreaches(breaches)
        }
    }

    /// A case variant of an absent source sibling, on a case-insensitive volume. The source is a
    /// checkpointed WAL-mode estate with no `-wal` or `-shm`. `convert S S-WAL <key>` and
    /// `convert S s-shm <key>` name those siblings in another case: the same file for SQLite on such
    /// a volume, a different string for every check that compares spellings. Each exits 1 with the
    /// same-file refusal, the source keeps its bytes, and no file is left at the source's `-wal` or
    /// `-shm` (looked up in either case).
    ///
    /// On a case-sensitive volume the two spellings name different files and there is nothing to
    /// refuse, so the trait skips the test and says why.
    @Test(.enabled(
        if: tempVolumeIsCaseInsensitive(),
        "the temp volume is case-sensitive: the case-variant guard is not exercised"))
    func aCaseVariantOfAnAbsentSourceSiblingExits1AndLeavesNoFile() throws {
        try withScratch("case-variant-sibling") { dir in
            let source = try walSourceWithoutSiblings(in: dir)
            let before = try #require(bytes(at: source))
            let sourceWAL = URL(fileURLWithPath: source.path + "-wal")
            let sourceSHM = URL(fileURLWithPath: source.path + "-shm")
            var breaches: [String] = []

            for (label, destName) in [("S-WAL", "source.sqlite-WAL"), ("s-shm", "SOURCE.sqlite-shm")] {
                let dest = dir.appendingPathComponent(destName)
                let run = try runConvert([raw(source.path), raw(dest.path), raw(validKeyHex)])
                breaches += exportRefusalBreaches(
                    label, run, expectedStderr: sameFileLine, keyHex: validKeyHex)
                for leftover in [dest, sourceWAL, sourceSHM] where entryExists(leftover.path) {
                    breaches.append("\(label): a file is left at \(leftover.path)")
                    try? FileManager.default.removeItem(at: leftover)
                }
            }
            breaches += sourceKeptBreaches(source, before: before)
            expectNoBreaches(breaches)
        }
    }

    // MARK: - Failure after the export (convert mode)

    /// A count that fails after a good export. The source has no `recall_trace`, so the export
    /// succeeds and the CLI's headline count of that table fails. The run exits 1 with the library's
    /// description of the failure and prints nothing on stdout. The key is not echoed. The
    /// destination the export created is removed with its siblings, so no ciphertext is left where
    /// a retry could adopt it. The source keeps its bytes.
    ///
    /// The expected stderr comes from an in-process twin: the same export and the same count, on a
    /// second destination. The error's text names no path, so the two texts can be compared as
    /// they are.
    @Test func aFailedCountAfterExportExits1AndRemovesTheDestination() throws {
        try withScratch("count-fails-after-export") { dir in
            let source = try plaintextSourceWithoutRecallTrace(in: dir)
            let before = try #require(bytes(at: source))
            let dest = dir.appendingPathComponent("dest.sqlite")
            let twin = dir.appendingPathComponent("twin.sqlite")
            try Migrator.exportEncryptedCopy(from: source, to: twin, key: validKey)
            let expected = try libraryFailureLine(atPath: twin.path, keyHex: validKeyHex)

            let run = try runConvert([raw(source.path), raw(dest.path), raw(validKeyHex)])

            var breaches = exportRefusalBreaches(
                "count fails after export", run, expectedStderr: expected, keyHex: validKeyHex)
            for suffix in ["", "-wal", "-shm", "-journal"] where entryExists(dest.path + suffix) {
                breaches.append("a failed run left \(dest.path + suffix)")
            }
            breaches += sourceKeptBreaches(source, before: before)
            expectNoBreaches(breaches)
        }
    }
}
