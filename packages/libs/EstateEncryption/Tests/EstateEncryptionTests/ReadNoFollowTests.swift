// ReadNoFollowTests.swift
//
// readNoFollow (K-2): the open itself refuses a link, does not wait on a FIFO, and
// stops at a byte limit.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]ReadNoFollowTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

@Suite("readNoFollow: the open itself refuses a link (K-2)")
struct ReadNoFollowTests {
    /// A link at the key path is refused BY THE OPEN (ELOOP), not read
    /// through. This is the window between the caller's `lstat` and the open:
    /// the load's own classification never reaches `readNoFollow` with a
    /// link, so the function is driven directly.
    @Test func refusesALinkAtOpen() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        let target = scratch.root.appendingPathComponent("real-key")
        try Data(repeating: 7, count: 32).write(to: target)
        try FileManager.default.createSymbolicLink(at: scratch.keyURL, withDestinationURL: target)

        do {
            _ = try Migrator.readNoFollow(scratch.keyURL)
            Issue.record("a link must not be read through")
        } catch let error as POSIXError {
            #expect(error.code == .ELOOP)
        }
        let attributes = try FileManager.default.attributesOfItem(atPath: scratch.keyURL.path)
        #expect(attributes[.type] as? FileAttributeType == .typeSymbolicLink)
        #expect(try Data(contentsOf: target) == Data(repeating: 7, count: 32))
    }

    /// A FIFO swapped in at the key path fails the read at once with the
    /// fixed text; the open does not wait for a writer.
    @Test func doesNotBlockOnAFifo() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try #require(mkfifo(scratch.keyURL.path, 0o600) == 0, "mkfifo must succeed")

        let done = DispatchSemaphore(value: 0)
        let url = scratch.keyURL
        nonisolated(unsafe) var detail: String?
        Thread.detachNewThread {
            do { _ = try Migrator.readNoFollow(url) } catch { detail = Migrator.osErrorText(error) }
            done.signal()
        }
        try #require(done.wait(timeout: .now() + 5) == .success, "readNoFollow blocked on a FIFO")
        #expect(detail == "the entry changed while it was opened; links are not followed")
    }

    /// A limit stops the read after that many bytes, so the manifest check
    /// never holds more than its cap plus one byte of a file that grew.
    @Test func readsAtMostTheLimit() throws {
        let scratch = try CustodyScratch()
        defer { scratch.cleanUp() }
        try Data(repeating: 0x41, count: 100).write(to: scratch.keyURL)
        #expect(try Migrator.readNoFollow(scratch.keyURL, atMost: 11).count == 11)
        #expect(try Migrator.readNoFollow(scratch.keyURL).count == 100)
    }
}

#endif
