// EncryptingDirGuardTests+SwapNameGuard.swift
//
// The guard at the swap names: a directory at `<estate>.pre-encryption`, `-wal` or `-shm` is
// refused and kept (T9), the first directory among the five guard names is the one named (T10),
// and a symbolic link to a directory at a swap name is not refused (T11). Integration group;
// the suite is described in EncryptingDirGuardTests.swift.

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation
import Testing

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

extension EncryptingDirGuardTests {
    /// T9. A plaintext estate with no `-wal` or `-shm` sibling, and a real directory at
    /// `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm`.
    /// `migrate` refuses with `encryptingPathIsDirectory` naming that directory, and the refusal
    /// text is the pinned line. The directory is intact, the estate's bytes and folder listing are
    /// unchanged, nothing is created at `<estate>.encrypting`, and the daemon is never queried.
    /// The daemon is built as running, so a guard that sat after the daemon check would call
    /// `stop` and fail here.
    @Test(
        "T9: a directory at <estate>.pre-encryption, -wal or -shm refuses and is kept",
        arguments: swapNameSuffixes)
    func t09DirectoryAtSwapNameRefusesAndIsKept(suffix: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let swapName = dir.appendingPathComponent(estateName + suffix)
        try plantDirectory(at: dir.appendingPathComponent(swapName.lastPathComponent, isDirectory: true))
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        let listingBefore = try listing(of: dir)
        let estateBefore = try Data(contentsOf: estate)
        let daemon = DaemonRecorder(running: true)

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.migrate(
                estateURL: estate, key: testKey, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
        let refusal = try #require(error, "migrate did not refuse the directory at \(swapName.lastPathComponent)")
        guard case let .encryptingPathIsDirectory(path) = refusal else {
            Issue.record("expected encryptingPathIsDirectory, got \(refusal)")
            return
        }
        #expect(path == swapName.path, "the refusal named \(path)")
        #expect(
            refusal.description == pinnedRefusal(for: path),
            "the message from migrate is not the pinned line: \(refusal.description)")
        #expect(directoryIsIntact(swapName.path), "the directory at \(suffix) or its inner file changed")
        #expect(try Data(contentsOf: estate) == estateBefore, "the estate's bytes changed")
        #expect(try listing(of: dir) == listingBefore, "the estate's folder listing changed")
        #expect(!entryExists(copy.path), "the refused migrate created \(copy.path)")
        #expect(daemon.recordedCalls.isEmpty, "the daemon was queried or stopped: \(daemon.recordedCalls)")
    }

    /// The directories T10 plants, and the name the guard must give. The guard checks the five
    /// names in order, so the first planted one in that order is the one it names.
    enum FirstDirectoryCase: CaseIterable, Sendable {
        case allFiveNames
        case encryptingJournalAndPreEncryption
        case preEncryptionAndShm
        case preEncryptionWalAndShm

        /// The suffixes of the directories to plant, each on the estate name.
        var plantedSuffixes: [String] {
            switch self {
            case .allFiveNames:
                return [
                    ".encrypting", ".encrypting-journal", ".pre-encryption",
                    ".pre-encryption-wal", ".pre-encryption-shm",
                ]
            case .encryptingJournalAndPreEncryption:
                return [".encrypting-journal", ".pre-encryption"]
            case .preEncryptionAndShm:
                return [".pre-encryption", ".pre-encryption-shm"]
            case .preEncryptionWalAndShm:
                return [".pre-encryption-wal", ".pre-encryption-shm"]
            }
        }

        /// The suffix of the name the refusal must give.
        var namedSuffix: String {
            switch self {
            case .allFiveNames:
                return ".encrypting"
            case .encryptingJournalAndPreEncryption:
                return ".encrypting-journal"
            case .preEncryptionAndShm:
                return ".pre-encryption"
            case .preEncryptionWalAndShm:
                return ".pre-encryption-wal"
            }
        }
    }

    /// T10. Real directories at the planted names of `kind`. `migrate` names the first of the five
    /// names, in the guard's order, that holds a directory. Every planted directory is intact, the
    /// estate's bytes and folder listing are unchanged, and the daemon is never queried.
    @Test(
        "T10: the first directory among the five guard names is the one named",
        arguments: FirstDirectoryCase.allCases)
    func t10FirstDirectoryAmongTheFiveNamesIsNamed(case kind: FirstDirectoryCase) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let planted = kind.plantedSuffixes.map { dir.appendingPathComponent(estateName + $0) }
        for url in planted {
            try plantDirectory(at: dir.appendingPathComponent(url.lastPathComponent, isDirectory: true))
        }
        let named = dir.appendingPathComponent(estateName + kind.namedSuffix)
        let listingBefore = try listing(of: dir)
        let estateBefore = try Data(contentsOf: estate)
        let daemon = DaemonRecorder(running: true)

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.migrate(
                estateURL: estate, key: testKey, daemon: daemon.control, trash: Migrator.retainOriginal)
        }
        let refusal = try #require(error, "migrate did not refuse the planted directories")
        guard case let .encryptingPathIsDirectory(path) = refusal else {
            Issue.record("expected encryptingPathIsDirectory, got \(refusal)")
            return
        }
        #expect(path == named.path, "the refusal named \(path) rather than \(named.path)")
        for url in planted {
            #expect(
                directoryIsIntact(url.path),
                "the directory at \(url.lastPathComponent) or its inner file changed")
        }
        #expect(try Data(contentsOf: estate) == estateBefore, "the estate's bytes changed")
        #expect(try listing(of: dir) == listingBefore, "the estate's folder listing changed")
        #expect(daemon.recordedCalls.isEmpty, "the daemon was queried or stopped: \(daemon.recordedCalls)")
    }

    /// T11. A symbolic link at `<estate><suffix>` for each swap name, pointing at a real directory
    /// outside the estate's folder that holds a known file. The guard reads with lstat, so a link is
    /// not a directory to it: `migrate` does not refuse, and the swap unlinks the link where it
    /// needs the name. The directory the link pointed at keeps its file.
    @Test(
        "T11: a symbolic link to a directory at a swap name is not refused",
        arguments: swapNameSuffixes)
    func t11SymlinkToDirectoryAtSwapNameIsNotRefused(suffix: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let outside = try makeOutsideTarget()
        defer { try? FileManager.default.removeItem(at: outside.root) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let link = dir.appendingPathComponent(estateName + suffix)
        try #require(symlink(outside.target.path, link.path) == 0, "symlink(2) must succeed")

        _ = try Migrator.migrate(
            estateURL: estate, key: testKey, daemon: Migrator.DaemonControl.none,
            trash: Migrator.retainOriginal)

        #expect(
            directoryIsIntact(outside.target.path),
            "the directory the link at \(suffix) pointed at, or its file, changed")
    }
}
