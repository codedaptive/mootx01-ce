// EncryptingDirGuardTests.swift
//
// The encrypting-path directory guard, contract vectors T1 to T11, the swap vectors W1 to W3,
// the three no-sibling and directory-sibling swap tests of R-243 item 4, plus one extra test for
// the contract's rule that a symbolic link to a directory is not a directory for the guard. The
// Rust port uses the same vector numbers, and the snake_case of the same words for the R-243 tests.
//
// Three behaviours are under test.
//
// The guard. `migrate(estateURL:key:daemon:trash:)` checks, with lstat, after the engine check
// and before anything else, five names in order: `<estate>.encrypting`, `<estate>.encrypting-journal`,
// `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` and `<estate>.pre-encryption-shm`.
// The first that is a real directory is refused with `MigrationError.encryptingPathIsDirectory(path:)`,
// which names it. The refusal comes before the stale-copy removal and before the daemon is
// queried, so nothing is removed, created or renamed, the estate's bytes and its folder listing
// are unchanged, and the recording daemon sees no call. A directory at `<estate>.encrypting-wal`
// or `-shm` is not a guard case: the removal leaves it in place, and the export's destination
// check refuses it with the existing "the destination already exists" refusal.
//
// The removal. `removeDatabase(at:)` removes the path and its `-wal`, `-shm` and `-journal`
// siblings, best effort, and only an entry that lstat says is not a directory. A directory at
// any of the four names stays where it is with its contents. A symbolic link is unlinked and
// never followed.
//
// The swap. `swapInEncryptedCopyReporting(original:encryptedCopy:trash:)` sidelines the `-wal`
// and `-shm` siblings and hard-links the original to `<estate>.pre-encryption`. For each of
// `-wal` then `-shm`, its step 1 looks at the sidelined name `<estate>.pre-encryption<suffix>`
// first, with lstat, and only then probes the estate's own sibling, so the order holds whether or
// not the estate has that sibling (R-243). A directory at the sidelined name is refused with the
// cause `could not clear <sidelined>: it is a directory`, so nothing is removed or moved there.
// A regular file or a symbolic link at the sidelined name is unlinked, and a link is never
// followed. A sibling that exists is then moved to the sidelined name, whatever its type: a
// directory at the estate's own `-wal` or `-shm` is moved, handed to the trash seam and reported,
// never deleted. A directory at `<estate>.pre-encryption` makes the hard link fail. Either way a
// failed swap unwinds, with the original at the canonical path and every directory kept.
//
// Every test here builds real scratch files or a real SQLite estate, so the file is in the
// integration group (rule 11). T4's fixed-path check of the refusal text touches no file and is a
// unit test, in Tests/EstateEncryptionTests/EncryptingDirGuardTests.swift. Run through make:
//
//   make test-one DIR=packages/libs/EstateEncryption GROUP=integration
//
// Every test works in a fresh temporary directory and removes it on exit, pass or fail.
//
// The suite is one type split by behaviour. This file holds T1 to T4, the guard's refusal.
// EncryptingDirGuardTests+RemoveDatabase.swift holds T5a, T5b and T6;
// +UnguardedEntries.swift T7, T8 and the extra vector; +SwapNameGuard.swift T9 to T11;
// +ReportingSwap.swift W1 to W3; +NoSiblingSwap.swift the R-243 tests. The fixtures more
// than one of them use are in IntegrationSupport.swift.

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation
import Testing

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// The bytes of a regular file planted at a name that `removeDatabase` clears (the `-wal` sibling
/// in T1, the `.encrypting` copy in T2). The guard must refuse before that removal runs, so the
/// file must still hold these bytes after the refusal. A file that is gone shows that the removal
/// ran first.
private let sideFileBytes = Data("regular file beside a directory that must survive".utf8)

@Suite("Encrypting path directory guard (contract T1 to T11, W1 to W3)")
struct EncryptingDirGuardTests {

    /// T1. A directory at `<estate>.encrypting` holding a file `inner`. `migrate` refuses with
    /// `encryptingPathIsDirectory` naming that directory. The directory and `inner` are intact,
    /// the estate's folder lists the same entries, the estate's bytes are unchanged, and the
    /// daemon is never queried or stopped. The daemon is built as running, so a guard that sat
    /// after the daemon check would call `stop` and fail here.
    ///
    /// A regular file with `sideFileBytes` is also planted at `<estate>.encrypting-wal`. The
    /// removal clears that name, so the file survives only if the guard refuses before the
    /// removal runs. A guard moved below `removeDatabase` would still refuse, but the listing
    /// and the file's bytes would show the removal happened first.
    @Test("T1: a directory at <estate>.encrypting refuses and is left in place")
    func t01DirectoryAtEncryptingRefusesAndIsKept() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        try plantDirectory(at: dir.appendingPathComponent(copy.lastPathComponent, isDirectory: true))
        let sideFile = dir.appendingPathComponent("estate.sqlite.encrypting-wal")
        try sideFileBytes.write(to: sideFile)
        let listingBefore = try listing(of: dir)
        let estateBefore = try Data(contentsOf: estate)
        let daemon = DaemonRecorder(running: true)

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.migrate(
                estateURL: estate, key: testKey, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
        guard case let .encryptingPathIsDirectory(path) = error else {
            Issue.record("expected encryptingPathIsDirectory, got \(String(describing: error))")
            return
        }
        #expect(path == copy.path, "the refusal named \(path)")
        #expect(directoryIsIntact(copy.path), "the directory or its inner file changed")
        #expect(
            regularFileHoldsBytes(sideFile.path, sideFileBytes),
            "the regular file at <estate>.encrypting-wal was removed or changed before the refusal")
        #expect(try listing(of: dir) == listingBefore, "the estate's folder listing changed")
        #expect(try Data(contentsOf: estate) == estateBefore, "the estate's bytes changed")
        #expect(daemon.recordedCalls.isEmpty, "the daemon was queried or stopped: \(daemon.recordedCalls)")
    }

    /// T2. The same as T1, with the directory at `<estate>.encrypting-journal`. The guard checks
    /// `<estate>.encrypting` first, finds a regular file there, and passes it over (it is a stale
    /// copy, not a directory). It then reaches the journal name and refuses with that one.
    ///
    /// The regular file at `<estate>.encrypting` holds `sideFileBytes`. `removeDatabase` clears
    /// that name, so the file survives only if the guard refuses before the removal runs. A guard
    /// moved below `removeDatabase` would still refuse, but the file would be gone.
    @Test("T2: a directory at <estate>.encrypting-journal refuses and is left in place")
    func t02DirectoryAtEncryptingJournalRefusesAndIsKept() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let journal = dir.appendingPathComponent("estate.sqlite.encrypting-journal")
        try plantDirectory(at: dir.appendingPathComponent(journal.lastPathComponent, isDirectory: true))
        let copyFile = dir.appendingPathComponent("estate.sqlite.encrypting")
        try sideFileBytes.write(to: copyFile)
        let listingBefore = try listing(of: dir)
        let estateBefore = try Data(contentsOf: estate)
        let daemon = DaemonRecorder(running: true)

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.migrate(
                estateURL: estate, key: testKey, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
        guard case let .encryptingPathIsDirectory(path) = error else {
            Issue.record("expected encryptingPathIsDirectory, got \(String(describing: error))")
            return
        }
        #expect(path == journal.path, "the refusal named \(path)")
        #expect(directoryIsIntact(journal.path), "the directory or its inner file changed")
        #expect(
            regularFileHoldsBytes(copyFile.path, sideFileBytes),
            "the regular file at <estate>.encrypting was removed or changed before the refusal")
        #expect(try listing(of: dir) == listingBefore, "the estate's folder listing changed")
        #expect(try Data(contentsOf: estate) == estateBefore, "the estate's bytes changed")
        #expect(daemon.recordedCalls.isEmpty, "the daemon was queried or stopped: \(daemon.recordedCalls)")
    }

    /// T3. Directories at both `<estate>.encrypting` and `<estate>.encrypting-journal`. The guard
    /// checks the copy name first, so the refusal names `<estate>.encrypting`. Both directories
    /// are intact and the daemon is not queried.
    @Test("T3: directories at both names refuse, naming <estate>.encrypting")
    func t03DirectoriesAtBothNamesNameTheCopyPath() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        let journal = dir.appendingPathComponent("estate.sqlite.encrypting-journal")
        try plantDirectory(at: dir.appendingPathComponent(copy.lastPathComponent, isDirectory: true))
        try plantDirectory(at: dir.appendingPathComponent(journal.lastPathComponent, isDirectory: true))
        let daemon = DaemonRecorder(running: true)

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.migrate(
                estateURL: estate, key: testKey, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
        guard case let .encryptingPathIsDirectory(path) = error else {
            Issue.record("expected encryptingPathIsDirectory, got \(String(describing: error))")
            return
        }
        #expect(path == copy.path, "the refusal named \(path) rather than the copy path")
        #expect(directoryIsIntact(copy.path), "the directory at the copy path changed")
        #expect(directoryIsIntact(journal.path), "the directory at the journal path changed")
        #expect(daemon.recordedCalls.isEmpty, "the daemon was queried or stopped: \(daemon.recordedCalls)")
    }

    /// T4, migrate half. The refusal `migrate` actually returns for a directory at
    /// `<estate>.encrypting` is the pinned text. The check against the error built from a fixed
    /// path is the unit test `t04RefusalMessageIsPinnedVerbatim`.
    @Test("T4: migrate returns the pinned refusal")
    func t04MigrateReturnsThePinnedRefusal() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        try plantDirectory(at: dir.appendingPathComponent(copy.lastPathComponent, isDirectory: true))

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.migrate(
                estateURL: estate, key: testKey, daemon: Migrator.DaemonControl.none,
                trash: Migrator.retainOriginal)
        }
        let refusal = try #require(error)
        #expect(
            refusal.description == pinnedRefusal(for: copy.path),
            "the message from migrate is not the pinned line: \(refusal.description)")
    }
}
