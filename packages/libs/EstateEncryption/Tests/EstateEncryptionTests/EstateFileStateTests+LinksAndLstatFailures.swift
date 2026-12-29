// EstateFileStateTests+LinksAndLstatFailures.swift
//
// detectEstateFileState on links and failed lstats: dangling links, links to a directory, a FIFO
// or a plaintext database, and an `lstat` that fails with EACCES or ENOTDIR. Default lane. The
// suite is in EstateFileStateTests.swift.

import Foundation
import Testing
@testable import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator

extension EstateFileStateTests {
    /// A dangling link has nothing to read, so it is `.ciphertext`. It is not
    /// `.absent`: a caller that saw `.absent` would create an estate at the
    /// link's path, and the write would land at the link's missing target.
    @Test func aDanglingLinkIsCiphertext() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let dangling = dir.appendingPathComponent("dangling.sqlite")
        try FileManager.default.createSymbolicLink(
            at: dangling, withDestinationURL: dir.appendingPathComponent("missing-target.sqlite"))
        #expect(Migrator.detectEstateFileState(at: dangling) == .ciphertext)
    }

    /// A link to a directory is `.ciphertext`, and a real directory at the
    /// path is `.absent`. The real directory is the control: the two differ
    /// only in whether the path is a link.
    @Test func aLinkToADirectoryIsCiphertextAndADirectoryIsAbsent() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let target = dir.appendingPathComponent("estate-dir", isDirectory: true)
        try FileManager.default.createDirectory(at: target, withIntermediateDirectories: false)
        #expect(Migrator.detectEstateFileState(at: target) == .absent, "positive control: a real directory")
        let linkToDir = dir.appendingPathComponent("link-to-dir.sqlite")
        try FileManager.default.createSymbolicLink(at: linkToDir, withDestinationURL: target)
        #expect(Migrator.detectEstateFileState(at: linkToDir) == .ciphertext)
    }

    /// C-2 / I-3: an `lstat` failure other than not-found is `.ciphertext`. Here
    /// the failure is EACCES: the parent directory has mode 0o000, so the entry
    /// cannot be searched and is not known to be absent. The file is a readable
    /// plaintext database before the chmod (positive control), so the verdict
    /// comes from the failed `lstat` alone. The directory is restored before the
    /// scratch cleanup, pass or fail. The test is enabled only for a process whose
    /// effective uid is not 0: root bypasses directory permissions, so the entry
    /// stays visible, EACCES cannot occur, and the test is skipped with that reason.
    @Test(.enabled(
        if: geteuid() != 0,
        "root bypasses directory permissions (euid 0), so EACCES cannot occur"))
    func aFileBehindAnUnsearchableDirectoryIsCiphertextNotAbsent() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let locked = dir.appendingPathComponent("locked", isDirectory: true)
        try FileManager.default.createDirectory(at: locked, withIntermediateDirectories: false)
        let estate = locked.appendingPathComponent("estate.sqlite")
        try (Data(Migrator.plaintextSQLiteMagic) + Data(count: 84)).write(to: estate)
        #expect(Migrator.detectEstateFileState(at: estate) == .plaintext, "positive control: readable")

        try #require(chmod(locked.path, 0o000) == 0, "chmod must succeed")
        // Declared after the scratch cleanup, so it runs before it.
        defer { _ = chmod(locked.path, 0o755) }

        #expect(Migrator.detectEstateFileState(at: estate) == .ciphertext)
    }

    /// C-2 / I-3: an `lstat` failure other than not-found is `.ciphertext`. Here
    /// the failure is ENOTDIR: a component of the path is a regular file, so the
    /// path is not known to be missing. The control path has a missing directory
    /// in the same position, which fails with ENOENT and stays `.absent`.
    @Test func aPathUnderARegularFileIsCiphertextNotAbsent() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let afile = dir.appendingPathComponent("afile")
        try Data([0x41]).write(to: afile)
        #expect(
            Migrator.detectEstateFileState(at: afile.appendingPathComponent("estate.db")) == .ciphertext,
            "ENOTDIR: afile is a regular file"
        )
        #expect(
            Migrator.detectEstateFileState(at: dir.appendingPathComponent("missing-dir/estate.db")) == .absent,
            "control: ENOENT"
        )
    }

    /// A link to a FIFO that is held open for writing and already holds the
    /// 16-byte magic is `.ciphertext`, and detection does not read it. The
    /// link is followed for the open, but a FIFO is not a regular file, so the
    /// header is never taken from it. The writer stays open, so the open for
    /// reading cannot block.
    @Test func aLinkToAFifoHoldingTheMagicIsCiphertextAndIsNotRead() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let fifo = dir.appendingPathComponent("fifo.sqlite")
        try #require(mkfifo(fifo.path, 0o600) == 0, "mkfifo must succeed")
        let linkToFifo = dir.appendingPathComponent("link-to-fifo-with-magic.sqlite")
        try FileManager.default.createSymbolicLink(at: linkToFifo, withDestinationURL: fifo)
        let writer = open(fifo.path, O_RDWR)
        try #require(writer >= 0, "open for writing must succeed")
        defer { close(writer) }
        let magic = Data(Migrator.plaintextSQLiteMagic)
        let written = magic.withUnsafeBytes { write(writer, $0.baseAddress, magic.count) }
        try #require(written == magic.count, "the magic must be written into the FIFO")

        #expect(Migrator.detectEstateFileState(at: linkToFifo) == .ciphertext)

        // A second, non-blocking reader gets the 16 bytes only if detection
        // left them in the pipe.
        let reader = open(fifo.path, O_RDONLY | O_NONBLOCK)
        try #require(reader >= 0, "open for reading must succeed")
        defer { close(reader) }
        var buffer = [UInt8](repeating: 0, count: magic.count)
        let received = buffer.withUnsafeMutableBytes { read(reader, $0.baseAddress, magic.count) }
        #expect(received == magic.count, "detection read the FIFO: \(received) bytes left")
    }

    /// A link to a regular plaintext database is still followed for reading,
    /// so it is `.plaintext`. A link is never `.empty`: `isEmptyRegularFile`
    /// needs the `lstat` record to be a regular file. A dangling link, a link to
    /// a non-regular file and a link to an empty file are all `.ciphertext`.
    @Test func aLinkToAPlaintextDatabaseIsPlaintext() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let plain = dir.appendingPathComponent("plain.sqlite")
        try (Data(Migrator.plaintextSQLiteMagic) + Data(count: 84)).write(to: plain)
        let linkToPlain = dir.appendingPathComponent("link-to-plain.sqlite")
        try FileManager.default.createSymbolicLink(at: linkToPlain, withDestinationURL: plain)
        #expect(Migrator.detectEstateFileState(at: linkToPlain) == .plaintext)
    }
}
