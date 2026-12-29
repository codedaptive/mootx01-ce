// EncryptingDirGuardTests+UnguardedEntries.swift
//
// Entries at the encrypting names the guard does not refuse: a regular stale copy at
// `<estate>.encrypting` is cleared and the migration succeeds (T7), a directory at
// `<estate>.encrypting-wal` or `-shm` is refused by the export's destination check and kept (T8),
// and a symbolic link to a directory at `<estate>.encrypting` is unlinked, not refused (the extra
// vector). Integration group; the suite is described in EncryptingDirGuardTests.swift.

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation
import Testing

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

extension EncryptingDirGuardTests {
    /// T7. A regular stale file at `<estate>.encrypting`, the copy an interrupted run leaves. The
    /// guard does not refuse a file, so `migrate` clears it, exports a fresh copy, swaps it in and
    /// succeeds. The stale bytes do not reach the canonical path. The aside holds the plaintext
    /// original, and no `.encrypting` entry is left behind.
    @Test("T7: a regular stale copy at <estate>.encrypting is cleared and the migration succeeds")
    func t07RegularStaleCopyIsClearedAndMigrationSucceeds() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        try staleBytes.write(to: copy)
        let aside = dir.appendingPathComponent("estate.sqlite.pre-encryption")

        let result = try Migrator.migrate(
            estateURL: estate, key: testKey, daemon: Migrator.DaemonControl.none,
            trash: Migrator.retainOriginal)

        #expect(result.counts.drawers == 3, "the fresh copy did not carry the three drawers")
        #expect(result.swap.trashedOriginalURL == nil)
        #expect(result.swap.untrashedOriginalPath == aside.path)
        #expect(result.swap.siblings.isEmpty)
        #expect(Migrator.detectEstateFileState(at: estate) == .ciphertext)
        #expect(Migrator.detectEstateFileState(at: aside) == .plaintext)
        #expect(try Data(contentsOf: estate) != staleBytes, "the stale copy reached the canonical path")
        #expect(!entryExists(copy.path), "an .encrypting entry was left behind after the swap")
    }

    /// T8. A directory at `<estate>.encrypting-wal` or `<estate>.encrypting-shm`. The guard does
    /// not cover these names. `removeDatabase` leaves the directory, so the export's destination
    /// check sees the entry and refuses with "the destination already exists". The directory and
    /// its file are intact, the estate bytes are unchanged, the folder listing is the same, and
    /// nothing is created at `<estate>.encrypting`.
    @Test(
        "T8: a directory at <estate>.encrypting-wal or -shm refuses the export and is kept",
        arguments: ["-wal", "-shm"])
    func t08DirectoryAtStagingSiblingRefusesExportAndIsKept(suffix: String) throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        try plantDirectory(at: dir.appendingPathComponent("estate.sqlite.encrypting" + suffix, isDirectory: true))
        let listingBefore = try listing(of: dir)
        let estateBefore = try Data(contentsOf: estate)

        let error = #expect(throws: MigrationError.self) {
            _ = try Migrator.migrate(
                estateURL: estate, key: testKey, daemon: Migrator.DaemonControl.none,
                trash: Migrator.retainOriginal)
        }
        #expect(
            error == MigrationError.sqlite(step: "attach", detail: "the destination already exists"),
            "thrown: \(String(describing: error))")
        #expect(
            directoryIsIntact(dir.appendingPathComponent("estate.sqlite.encrypting" + suffix).path),
            "the directory at the \(suffix) name or its inner file changed")
        #expect(!entryExists(copy.path), "the refused export created \(copy.path)")
        #expect(try listing(of: dir) == listingBefore, "the estate's folder listing changed")
        #expect(try Data(contentsOf: estate) == estateBefore, "the estate's bytes changed")
    }

    /// Extra vector, beyond the numbered contract vectors. The contract's guard paragraph says a
    /// symbolic link to a directory is not a directory for the guard, and that it is unlinked as
    /// before. So a link
    /// at `<estate>.encrypting` pointing at a real directory must not be refused. `migrate`
    /// unlinks the link, exports, swaps and succeeds. The directory the link pointed at keeps its
    /// file, because the removal does not follow the link.
    @Test("Extra: a symbolic link to a directory at <estate>.encrypting is unlinked, not refused")
    func symlinkToDirectoryAtEncryptingIsUnlinkedNotRefused() throws {
        let dir = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent(estateName)
        try makePlaintextEstate(at: estate)
        try plantDirectory(at: dir.appendingPathComponent("elsewhere", isDirectory: true))
        let target = dir.appendingPathComponent("elsewhere", isDirectory: true)
        let copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        try #require(symlink(target.path, copy.path) == 0, "symlink(2) must succeed")
        let aside = dir.appendingPathComponent("estate.sqlite.pre-encryption")

        let result = try Migrator.migrate(
            estateURL: estate, key: testKey, daemon: Migrator.DaemonControl.none,
            trash: Migrator.retainOriginal)

        #expect(result.swap.untrashedOriginalPath == aside.path)
        #expect(Migrator.detectEstateFileState(at: estate) == .ciphertext)
        #expect(directoryIsIntact(target.path), "the directory the link pointed at changed")
        #expect(!entryExists(copy.path), "an .encrypting entry was left behind after the swap")
    }
}
