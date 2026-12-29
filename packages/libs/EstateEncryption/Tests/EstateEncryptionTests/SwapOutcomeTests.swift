// SwapOutcomeTests.swift
//
// What the swap reports about the plaintext original and its `-wal`/`-shm`
// siblings. `swapInEncryptedCopyReporting` returns one answer per file: the
// trash seam either kept the file where it was (reported at the path it was
// sidelined to) or moved it (reported at the graveyard URL it returned), or it
// threw (reported at the path it was sidelined to). A fourth kind of seam
// answers with another URL but moves nothing; the swap then checks the disk and
// reports the file at the path it was sidelined to. The test seams here produce
// all four answers on purpose.
//
// T5 runs `migrate` end to end on a real plaintext estate and checks the
// `SwapOutcome` it returns.
//
// T1 to T5 are here. T7 to T10, the seam answers that move nothing and the lstat failure, are
// in SwapOutcomeTests+UnmovedAnswers.swift. SwapFixture, SeamRefused and makeScratchDirectory
// come from the EstateEncryptionTestSupport target.
//
// Default lane: unfenced. Every test works in a fresh temporary directory and
// removes it on exit, pass or fail.

import Foundation
import SQLCipher
import EstateEncryption
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// A folder named `graveyard` inside `dir`, created empty.
private func makeGraveyard(in dir: URL) throws -> URL {
    let graveyard = dir.appendingPathComponent("graveyard", isDirectory: true)
    try FileManager.default.createDirectory(at: graveyard, withIntermediateDirectories: true)
    return graveyard
}

/// A trash seam that moves each item it accepts into `graveyard`, under the
/// item's own name, and returns the new URL. An item for which `refuses` is
/// true is not moved: the seam throws for it.
private func movingSeam(
    into graveyard: URL,
    refuses: @escaping @Sendable (URL) -> Bool
) -> Migrator.TrashItem {
    return { url in
        if refuses(url) { throw SeamRefused() }
        let destination = graveyard.appendingPathComponent(url.lastPathComponent)
        try FileManager.default.moveItem(at: url, to: destination)
        return destination
    }
}

@Suite("Swap outcome reporting")
struct SwapOutcomeTests {
    /// T1. A retaining seam keeps the original and both siblings where the swap
    /// put them. Nothing is trashed, so each file is reported at its sidelined
    /// path, and the swap's file work is visible on disk.
    @Test func retainingSeamReportsAsideAndSiblingsUntrashed() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try SwapFixture(in: dir, siblings: ["-wal", "-shm"])

        let files = try Migrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: Migrator.retainOriginal)

        #expect(files == Migrator.SwapFiles(
            trashedOriginalURL: nil,
            untrashedOriginalPath: fixture.aside.path,
            siblings: [
                Migrator.SiblingOutcome(
                    suffix: "-wal", trashedURL: nil, untrashedPath: fixture.sidelined("-wal")),
                Migrator.SiblingOutcome(
                    suffix: "-shm", trashedURL: nil, untrashedPath: fixture.sidelined("-shm")),
            ]))
        // The canonical path now holds the encrypted copy, the plaintext
        // original sits at the aside path, and both siblings are still there.
        #expect(try Data(contentsOf: fixture.original) == SwapFixture.copyBytes)
        #expect(try Data(contentsOf: fixture.aside) == SwapFixture.originalBytes)
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-wal")))
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-shm")))
    }

    /// T2. The seam refuses the aside original and moves every other item into
    /// the graveyard. The original stays beside the estate, reported at its
    /// aside path. Both siblings are reported at graveyard paths, and their
    /// sidelined paths no longer exist.
    @Test func throwingAsideSeamSendsBothSiblingsToTheGraveyard() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try SwapFixture(in: dir, siblings: ["-wal", "-shm"])
        let graveyard = try makeGraveyard(in: dir)
        let asidePath = fixture.aside.path

        let files = try Migrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: movingSeam(into: graveyard, refuses: { $0.path == asidePath }))

        #expect(files.trashedOriginalURL == nil)
        #expect(files.untrashedOriginalPath == fixture.aside.path)
        #expect(FileManager.default.fileExists(atPath: fixture.aside.path))
        #expect(files.siblings.map(\.suffix) == ["-wal", "-shm"])
        for sibling in files.siblings {
            #expect(sibling.untrashedPath == nil)
            let trashed = try #require(sibling.trashedURL)
            #expect(trashed.path.hasPrefix(graveyard.path + "/"), "trashed to \(trashed.path)")
            #expect(FileManager.default.fileExists(atPath: trashed.path))
        }
        #expect(!FileManager.default.fileExists(atPath: fixture.sidelined("-wal")))
        #expect(!FileManager.default.fileExists(atPath: fixture.sidelined("-shm")))
    }

    /// T3. The seam moves the aside original into the graveyard and refuses both
    /// siblings. The original is reported at a graveyard path. Each sibling is
    /// reported at its sidelined path, and the file is still there.
    @Test func throwingSiblingSeamLeavesSidelinedSiblingsInPlace() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try SwapFixture(in: dir, siblings: ["-wal", "-shm"])
        let graveyard = try makeGraveyard(in: dir)
        let asidePath = fixture.aside.path

        // Every item the swap hands the seam is either the aside original or a
        // sidelined sibling, and only the aside original is accepted.
        let files = try Migrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: movingSeam(into: graveyard, refuses: { $0.path != asidePath }))

        #expect(files.untrashedOriginalPath == nil)
        let trashed = try #require(files.trashedOriginalURL)
        #expect(trashed.path.hasPrefix(graveyard.path + "/"), "trashed to \(trashed.path)")
        #expect(FileManager.default.fileExists(atPath: trashed.path))
        #expect(files.siblings == [
            Migrator.SiblingOutcome(
                suffix: "-wal", trashedURL: nil, untrashedPath: fixture.sidelined("-wal")),
            Migrator.SiblingOutcome(
                suffix: "-shm", trashedURL: nil, untrashedPath: fixture.sidelined("-shm")),
        ])
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-wal")))
        #expect(FileManager.default.fileExists(atPath: fixture.sidelined("-shm")))
    }

    /// T4. A moving seam and no siblings on disk. The original goes to the
    /// graveyard, and the outcome lists no siblings because the swap moved
    /// none aside.
    @Test func movingSeamWithNoSiblingsReportsOnlyTheGraveyardOriginal() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let fixture = try SwapFixture(in: dir, siblings: [])
        let graveyard = try makeGraveyard(in: dir)

        let files = try Migrator.swapInEncryptedCopyReporting(
            original: fixture.original,
            encryptedCopy: fixture.encryptedCopy,
            trash: movingSeam(into: graveyard, refuses: { _ in false }))

        #expect(files.untrashedOriginalPath == nil)
        let trashed = try #require(files.trashedOriginalURL)
        #expect(trashed.path.hasPrefix(graveyard.path + "/"), "trashed to \(trashed.path)")
        #expect(FileManager.default.fileExists(atPath: trashed.path))
        #expect(!FileManager.default.fileExists(atPath: fixture.aside.path))
        #expect(files.siblings == [])
    }

    /// T5. `migrate` on a real plaintext estate with a retaining seam. The
    /// export checkpoints the WAL and the estate has no sibling files, so the
    /// outcome reports the retained original at its aside path and lists no
    /// siblings. The daemon is `none`, so it is neither running nor restarted.
    @Test func migrateWithRetainingSeamReportsAsideAndNoSiblings() throws {
        let dir = try makeScratchDirectory(prefix: "ee-swapoutcome")
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = dir.appendingPathComponent("estate.sqlite")
        try makePlaintextEstate(at: estate)
        #expect(Migrator.detectEstateFileState(at: estate) == .plaintext)
        let aside = dir.appendingPathComponent("estate.sqlite.pre-encryption")

        let result = try Migrator.migrate(
            estateURL: estate,
            key: Data(repeating: 0x42, count: 32),
            daemon: Migrator.DaemonControl.none,
            trash: Migrator.retainOriginal)

        #expect(result.swap == Migrator.SwapOutcome(
            daemonWasRunning: false,
            daemonRestarted: false,
            trashedOriginalURL: nil,
            untrashedOriginalPath: aside.path,
            siblings: []))
        // The swap happened: the canonical path now holds the ciphertext copy.
        #expect(Migrator.detectEstateFileState(at: estate) == .ciphertext)
    }
}
