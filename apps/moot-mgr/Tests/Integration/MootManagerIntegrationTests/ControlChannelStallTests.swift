// ControlChannelStallTests.swift
//
// The control channel's delayed and stalled clients, over a real UDS.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Delayed and stalled clients

@Suite("ControlChannel — delayed and stalled clients")
struct ControlChannelStallTests {

    // Contract under test: the channel gives a client 2 s from the start of the read
    // to send a full request line. A client that has not done so is dropped with no reply,
    // and the next client is served. The stalled-client test uses a 30 s receive
    // timeout, longer than the channel's own deadline; the delayed-write test sets none (0).

    // No client clock decides this test (R-329 item 2). The client has no receive
    // deadline: it reads until the channel closes the connection, which the channel
    // does after every request it serves. The 250 ms delay is measured from the
    // channel's accept, the earliest point its 2 s read window can open, and the
    // delayed write runs on its own thread rather than the cooperative pool. The
    // read can hang if the channel never closes; the test declares a .timeLimit.
    @Test("a request written after a 250 ms delay is still answered", .timeLimit(.minutes(1)))
    func delayedWriteOverUDSIsAnswered() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        // A started manager, so the verb is a real monitoring write that answers ok.
        let manager = MootManager(config: ManagerConfig(storeURL: integrationTempStoreURL(tag: "moot-mgr-uds")))
        try await manager.start()
        let api = HTTPReadAPI(manager: manager, port: 0, controlToken: controlChannelTestToken,
                              startInstant: Date(timeIntervalSince1970: 1000))
        let channel = ControlChannel(api: api, socketPath: path)
        let accepted = BoundedEvent()
        // The accept thread takes its copy of the hook at start, so install it first.
        await channel.setAcceptedConnectionHook { _ in accepted.fire() }
        try await channel.start()
        defer { Task { await channel.stop() } }

        // A zero receive timeout disables SO_RCVTIMEO: the read ends at the channel's close.
        let fd = rawUDSConnect(socketPath: path, receiveTimeoutSeconds: 0)
        #expect(fd >= 0)
        let wasAccepted = await accepted.wait(upTo: 30)
        #expect(wasAccepted, "the channel did not accept the client connection")
        // The 2 s window opens no earlier than the accept, so a write 250 ms after it is
        // in time unless the writer thread stalls for 1.75 s.
        // The test resumes only when the writer thread has finished with `fd`, so the
        // descriptor is never closed, or reused, while the writer still holds it. The
        // reply waits in the socket buffer until the read below.
        await withCheckedContinuation { (written: CheckedContinuation<Void, Never>) in
            let writer = Thread {
                usleep(250_000)
                rawUDSWrite(fd, "/api/control/monitoring/on\n")
                written.resume()
            }
            writer.start()
        }
        let reply = await rawUDSReadToEOF(fd)
        close(fd)

        #expect(reply.text.contains("\"ok\":true"))
        await channel.stop()
    }

    @Test("a stalled client is dropped and the next client is still served")
    func stalledClientIsDroppedAndNextIsServed() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)

        // Client A connects, sends a partial line with no newline, then stalls.
        // A non-empty partial buffer is the point of the vector: when the 2 s
        // deadline fires the channel must drop those bytes, not dispatch them as a
        // command. A client that sent nothing would pass under either behaviour.
        // This is the same vector as the Rust `stalled_client_is_dropped_and_next_is_served`.
        // A generous client watchdog leaves the channel's 2 s deadline to end the
        // request; it is not an assertion about how quickly the test is scheduled.
        let fdA = rawUDSConnect(socketPath: path, receiveTimeoutSeconds: 30)
        #expect(fdA >= 0)
        rawUDSWrite(fdA, "/api/control/monitoring/on")
        // Nothing observable marks the point where A's connection and partial line
        // have reached the channel. This short settle keeps A ahead of B. Without
        // it, B could be served first, and the test would not be exercising a held
        // channel.
        try await Task.sleep(for: .milliseconds(100))

        // Client B connects and writes a complete, valid request line.
        let fdB = rawUDSConnect(socketPath: path, receiveTimeoutSeconds: 30)
        #expect(fdB >= 0)
        rawUDSWrite(fdB, "/api/control/monitoring/on\n")

        // Both reads run at once, so the wait is the longer of the two, not their sum.
        async let readA = rawUDSReadToEOF(fdA)
        async let readB = rawUDSReadToEOF(fdB)
        let replyA = await readA
        let replyB = await readB

        // B must be answered with ok:true.
        #expect(replyB.text.contains("\"ok\":true"))
        // A must be dropped with no reply: EOF (0) and no bytes. Reply bytes here
        // mean the channel dispatched A's partial line on timeout. A -1, with
        // EAGAIN in lastErrno, means the channel never let go of A and this
        // client's 30 s watchdog fired.
        #expect(replyA.bytes.isEmpty)
        #expect(replyA.lastReturn == 0)

        // Close both client fds before stopping the host. Request reads run on GCD
        // workers, leaving the channel's actor available to stop().
        close(fdA)
        close(fdB)
        await host.stop()
    }
}
