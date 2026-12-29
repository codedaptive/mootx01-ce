// UpgradeStillUnencryptedSiblingTests.swift
//
// The `Also STILL UNENCRYPTED` lines `mootx01 upgrade` prints after the
// encryption swap, one per `-wal` / `-shm` sibling the swap sidelined. The
// renderer is `UpgradeCommand.stillUnencryptedSiblingLines`, and the upgrade
// prints each line it returns after the original's own message.
//
// The swap is file work only, so these tests run the real reporting swap,
// `EstateEncryptionMigrator.swapInEncryptedCopyReporting`, on plain files in a
// temporary directory. The retaining seam keeps every file where the swap put
// it. A moving seam sends each file to a graveyard, so a trashed sibling is
// reported at its trashed location.

#if os(macOS)
import EstateEncryption
import Foundation
import Testing
@testable import mootx01

@Suite("Upgrade: still-unencrypted sibling lines")
struct UpgradeStillUnencryptedSiblingTests {

    /// A plaintext original, an encrypted copy, and one plaintext sibling per
    /// suffix beside the original. Plain files stand in for the databases: the
    /// swap only moves and renames bytes.
    private struct Fixture {
        static let originalBytes = Data("plaintext original".utf8)
        static let copyBytes = Data("encrypted copy".utf8)

        let original: URL
        let encryptedCopy: URL
        private let dir: URL

        init(in dir: URL, siblings suffixes: [String]) throws {
            self.dir = dir
            original = dir.appendingPathComponent("estate.sqlite")
            encryptedCopy = dir.appendingPathComponent("estate.sqlite.encrypting")
            try Self.originalBytes.write(to: original)
            try Self.copyBytes.write(to: encryptedCopy)
            for suffix in suffixes {
                try Data("sibling \(suffix)".utf8)
                    .write(to: dir.appendingPathComponent("estate.sqlite" + suffix))
            }
        }

        /// The path the swap sets the sibling with `suffix` aside to: the
        /// estate's name with `.pre-encryption` and the suffix appended.
        func sidelined(_ suffix: String) -> String {
            dir.appendingPathComponent("estate.sqlite.pre-encryption" + suffix).path
        }
    }

    private func scratchDirectory() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("upgrade-sibling-lines-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    @Test("A kept -wal and -shm each print one line, -wal first")
    func keptWalAndShmEachPrintALineInOrder() throws {
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try Fixture(in: dir, siblings: ["-wal", "-shm"])

        let files = try EstateEncryptionMigrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: EstateEncryptionMigrator.retainOriginal)

        #expect(UpgradeCommand.stillUnencryptedSiblingLines(files.siblings) == [
            "    Also STILL UNENCRYPTED: \(fixture.sidelined("-wal"))",
            "    Also STILL UNENCRYPTED: \(fixture.sidelined("-shm"))",
        ])
        // Each named path is a live plaintext file, so the line points at
        // something the user can actually delete.
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-wal")))
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-shm")))
    }

    @Test("With no sibling beside the original, no line prints")
    func noSiblingsPrintNoLines() throws {
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try Fixture(in: dir, siblings: [])

        let files = try EstateEncryptionMigrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: EstateEncryptionMigrator.retainOriginal)

        #expect(UpgradeCommand.stillUnencryptedSiblingLines(files.siblings).isEmpty)
    }

    @Test("A sibling the seam trashed prints its trashed location")
    func trashedSiblingPrintsItsTrashedLocation() throws {
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try Fixture(in: dir, siblings: ["-wal"])
        let graveyard = dir.appendingPathComponent("graveyard", isDirectory: true)
        try FileManager.default.createDirectory(at: graveyard, withIntermediateDirectories: true)

        // Every item the swap offers the seam is moved into the graveyard, so
        // the sidelined -wal is reported trashed, not untrashed.
        let files = try EstateEncryptionMigrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: { url in
                let destination = graveyard.appendingPathComponent(url.lastPathComponent)
                try FileManager.default.moveItem(at: url, to: destination)
                return destination
            })

        let trashedWal = graveyard.appendingPathComponent("estate.sqlite.pre-encryption-wal").path
        #expect(UpgradeCommand.stillUnencryptedSiblingLines(files.siblings) == [
            "    Also STILL UNENCRYPTED: \(trashedWal)",
        ])
    }
}
#endif
