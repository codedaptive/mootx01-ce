// EstateFileStateTests.swift
//
// detectEstateFileState: what the file at an estate path is, read from its
// first 16 bytes. Default lane: the classifier is unfenced.
//
// This file holds the basic classifications, the FIFO and /dev/null opens, and the open flags.
// The `.empty` rules (zero-length files, siblings, link counts) are in
// EstateFileStateTests+EmptyFile.swift; links and lstat failures in
// EstateFileStateTests+LinksAndLstatFailures.swift.

import Foundation
import Testing
@testable import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator

@Suite("Estate file state")
struct EstateFileStateTests {
    /// A fresh scratch directory; the caller removes it.
    func scratch() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("ee-filestate-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    @Test func absentPlaintextAndCiphertextAreClassified() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        #expect(Migrator.detectEstateFileState(at: dir.appendingPathComponent("nope.sqlite")) == .absent)
        // A directory at the estate path is not a database.
        #expect(Migrator.detectEstateFileState(at: dir) == .absent)
        // Classification reads only the 16-byte header, so the magic plus
        // padding stands in for a plaintext database.
        let plain = dir.appendingPathComponent("plain.sqlite")
        try (Data(Migrator.plaintextSQLiteMagic) + Data(count: 84)).write(to: plain)
        #expect(Migrator.detectEstateFileState(at: plain) == .plaintext)
        let garbage = dir.appendingPathComponent("garbage.sqlite")
        try Data(repeating: 0xAA, count: 64).write(to: garbage)
        #expect(Migrator.detectEstateFileState(at: garbage) == .ciphertext)
    }

    /// R-38: zero bytes is `.empty`; 1 to 15 bytes stay `.ciphertext` (C-2).
    /// R-46: `.empty` is decided on the path itself, so a link to an empty
    /// file is `.ciphertext`.
    @Test func aZeroLengthFileIsEmptyAndAShortFileIsCiphertext() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let empty = dir.appendingPathComponent("empty.sqlite")
        try Data().write(to: empty)
        #expect(Migrator.detectEstateFileState(at: empty) == .empty)
        for count in [1, 15] {
            let short = dir.appendingPathComponent("short-\(count).sqlite")
            try Data(repeating: 0, count: count).write(to: short)
            #expect(Migrator.detectEstateFileState(at: short) == .ciphertext, "\(count) bytes")
        }
        let link = dir.appendingPathComponent("link-to-empty.sqlite")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: empty)
        #expect(Migrator.detectEstateFileState(at: link) == .ciphertext)
    }

    /// Regression scenario (R-46): a link to `/dev/null` reads zero bytes and
    /// is still `.ciphertext`. More than one check guards it: `lstat` says the
    /// path is a link, not a regular file; `fstat` says the opened file is a
    /// device; and the two name different files. The link-to-FIFO test below
    /// gates the `O_NONBLOCK` open.
    @Test func aLinkToDevNullIsCiphertext() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let link = dir.appendingPathComponent("link-to-null.sqlite")
        try FileManager.default.createSymbolicLink(
            at: link, withDestinationURL: URL(fileURLWithPath: "/dev/null"))
        #expect(Migrator.detectEstateFileState(at: link) == .ciphertext)
    }

    /// C-4 / I-3: an entry that is neither a regular file nor a link (here a
    /// FIFO) is `.ciphertext`, and detection returns. The test does not show
    /// where that is decided. Removing the `lstat` refusal leaves the result
    /// `.ciphertext`, because the `O_NONBLOCK` open of a FIFO returns at once
    /// and the `fstat` gate then refuses it, so this test passes either way.
    /// Whether the entry was opened is not checked: an `O_NONBLOCK` open that is
    /// closed again leaves nothing to observe afterwards (a writer-side
    /// `O_WRONLY | O_NONBLOCK` open failing with ENXIO shows only that no reader
    /// remains), so the name claims the outcome and the return, nothing more.
    /// Opening a FIFO for reading blocks until a writer appears, so the call
    /// runs on a thread: if it has not returned in 5 s the test opens the write
    /// end to release it, then fails, rather than hanging the suite.
    @Test func aFifoIsCiphertextAndDetectionReturns() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let fifo = dir.appendingPathComponent("fifo.sqlite")
        try #require(mkfifo(fifo.path, 0o600) == 0, "mkfifo must succeed")
        let done = DispatchSemaphore(value: 0)
        nonisolated(unsafe) var state: Migrator.EstateFileState?
        Thread.detachNewThread {
            state = Migrator.detectEstateFileState(at: fifo)
            done.signal()
        }
        if done.wait(timeout: .now() + 5) == .timedOut {
            // Release the blocked open, then fail.
            let writer = open(fifo.path, O_WRONLY | O_NONBLOCK)
            if writer >= 0 { close(writer) }
            _ = done.wait(timeout: .now() + 5)
            Issue.record("detection blocked opening a FIFO")
            return
        }
        #expect(state == .ciphertext)
    }

    /// The header open follows links and uses `O_NONBLOCK`, so a link to a FIFO
    /// with no writer returns from the open instead of blocking; this is the
    /// gate for that flag, and dropping it fails this test on the 5 s watchdog.
    /// The FIFO test above never opens the entry it names, so it cannot catch a
    /// regression here. Same 5 s watchdog as that test.
    @Test func aLinkToAFifoIsClassifiedWithoutBlocking() throws {
        let dir = try scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let fifo = dir.appendingPathComponent("fifo.sqlite")
        try #require(mkfifo(fifo.path, 0o600) == 0, "mkfifo must succeed")
        let linkToFifo = dir.appendingPathComponent("link-to-fifo.sqlite")
        try FileManager.default.createSymbolicLink(at: linkToFifo, withDestinationURL: fifo)
        let done = DispatchSemaphore(value: 0)
        nonisolated(unsafe) var state: Migrator.EstateFileState?
        Thread.detachNewThread {
            state = Migrator.detectEstateFileState(at: linkToFifo)
            done.signal()
        }
        if done.wait(timeout: .now() + 5) == .timedOut {
            // Release the blocked open, then fail.
            let writer = open(fifo.path, O_WRONLY | O_NONBLOCK)
            if writer >= 0 { close(writer) }
            _ = done.wait(timeout: .now() + 5)
            Issue.record("detection blocked opening a link to a FIFO")
            return
        }
        #expect(state == .ciphertext)
    }

    /// The header open and the key-file read take their flags from named
    /// constants, and both carry `O_CLOEXEC`. A descriptor without it would
    /// be inherited by any child process spawned while the estate is open.
    @Test func theHeaderAndKeyFileOpensAreCloseOnExec() {
        #expect((Migrator.estateHeaderOpenFlags & O_CLOEXEC) != 0)
        #expect((Migrator.keyFileOpenFlags & O_CLOEXEC) != 0)
    }

    /// R-67: the classification open carries `O_NOCTTY`, so opening an estate
    /// path cannot make a terminal the process's controlling terminal. It is
    /// the classification open only; the key-file read is not named by R-67.
    @Test func theHeaderOpenCarriesNoCtty() {
        #expect((Migrator.estateHeaderOpenFlags & O_NOCTTY) != 0)
    }
}
