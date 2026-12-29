// Validation tests (S-481 item 2): each compares a measured time with a bound, so
// it measures rather than checks an outcome (S-470 item 1), and runs in the
// validation group.
//
// rawReaderDeadlineDoesNotRenewPerReceive measures how long the armed raw reader
// (HTTPServer.readRawRequest) takes to give up on a peer that sends one byte every
// 20 ms and never finishes its head, against an 80 ms timeout. Threshold: 300 ms.
// Source: 300 ms sits between the test's 80 ms absolute deadline and what a reader
// that renewed its timeout on each receive would take; the writer sends for about
// 400 ms, so a renewing reader runs past the bound.
//
// rawReaderCancellationUnblocksDeterministically measures how long cancelling the
// off-pool raw reader takes to unblock its recv. Threshold: 1 s. Source: a fifth of
// the test's 5 s reader timeout, so a cancellation that works and one that only
// waits for the timeout fall on opposite sides of it.

import Testing
import Foundation
import MootProductIdentity
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("HTTP transport — first-party authenticated lane", .serialized, .scratchDirectory)
struct FirstPartyHTTPLaneTests {

    @Test("The armed raw reader uses one absolute deadline across slow bytes")
    func rawReaderDeadlineDoesNotRenewPerReceive() {
        var pair: [Int32] = [-1, -1]
        #expect(socketpair(AF_UNIX, SOCK_STREAM, 0, &pair) == 0)
        defer {
            close(pair[0])
            close(pair[1])
        }
        let writerFD = pair[0]
        // The writer outlives the reader. Wait for it before the descriptors
        // close (this defer runs first), so it never writes to a closed or
        // reused descriptor.
        let writerDone = DispatchSemaphore(value: 0)
        defer { writerDone.wait() }
        let writer = Thread {
            // Twenty head bytes with no CR or LF, one every 20 ms: about 400 ms
            // of traffic, past the 300 ms bound, so a reader that renewed its
            // 80 ms timeout on each receive would still be reading at the bound.
            for byte in Data("POST /slow-head-test".utf8) {
                Thread.sleep(forTimeInterval: 0.02)
                var value = byte
                _ = write(writerFD, &value, 1)
            }
            writerDone.signal()
        }
        writer.start()

        let start = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)
        let result = HTTPServer.readRawRequest(
            fd: pair[1], maxBodyBytes: 4 * 1024 * 1024, timeoutNanoseconds: 80_000_000
        )
        let elapsed = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW) - start
        #expect(result == nil)
        #expect(elapsed < 300_000_000,
                "periodic bytes must not renew the 80 ms absolute deadline")
    }

    @Test("Cancelling the off-pool raw reader shuts down its registered fd")
    func rawReaderCancellationUnblocksDeterministically() async throws {
        var pair: [Int32] = [-1, -1]
        try #require(socketpair(AF_UNIX, SOCK_STREAM, 0, &pair) == 0)
        let peerFD = pair[0]
        let readerFD = pair[1]
        defer {
            close(peerFD)
            close(readerFD)
        }
        let registration = RawReadRegistration()
        let task = Task {
            await HTTPServer.readRawRequestOffPool(
                fd: readerFD,
                maxBodyBytes: 4 * 1024 * 1024,
                timeoutNanoseconds: 5_000_000_000,
                afterRegistration: { registration.mark() }
            )
        }
        // Two seconds: the dedicated thread is scheduled promptly regardless of
        // GCD pool saturation. Measured under a saturated global pool,
        // registration arrives well under 40 ms.
        let waitDeadline = DispatchTime.now().uptimeNanoseconds + 2_000_000_000
        while !registration.value, DispatchTime.now().uptimeNanoseconds < waitDeadline {
            try await Task.sleep(nanoseconds: 5_000_000)
        }
        try #require(registration.value, "raw reader never registered its descriptor")

        // The read must run on the dedicated thread, not the shared GCD pool.
        // A regression to DispatchQueue.global gives a pool-worker name, not this
        // one, so the assertion fails deterministically without needing saturation.
        #expect(registration.threadName == MootProductIdentity.Queues.ariaHTTPRawRead,
                "raw read must run on the dedicated thread, not the shared GCD pool")

        let started = DispatchTime.now().uptimeNanoseconds
        task.cancel()
        let result = await task.value
        let elapsed = DispatchTime.now().uptimeNanoseconds - started
        #expect(result == nil)
        // One second is well below the five-second reader timeout. The dedicated
        // thread is scheduled promptly; measured under a saturated global
        // pool the elapsed shutdown time was well under 40 ms.
        #expect(elapsed < 1_000_000_000,
                "cancellation must unblock recv, not wait for the five-second deadline")

        // The peer observes shutdown even though the test remains the sole
        // closer. This distinguishes handler-driven interruption from a short
        // timeout or a worker that never entered recv.
        var byte: UInt8 = 0
        #expect(read(peerFD, &byte, 1) == 0)
    }
}

/// Lock-protected registration observation for the cancellation regression.
///
/// `mark()` is called from the `afterRegistration` closure, which runs on
/// the dedicated read thread; it captures the thread name at that moment so
/// the test can assert the read is not running on the shared GCD pool.
private final class RawReadRegistration: @unchecked Sendable {
    private let lock = NSLock()
    private var registered = false
    private var capturedThreadName: String? = nil

    var value: Bool {
        lock.lock(); defer { lock.unlock() }
        return registered
    }

    /// Name of the thread on which the read was registered, or nil before
    /// registration.
    var threadName: String? {
        lock.lock(); defer { lock.unlock() }
        return capturedThreadName
    }

    func mark() {
        lock.lock()
        registered = true
        capturedThreadName = Thread.current.name
        lock.unlock()
    }
}
