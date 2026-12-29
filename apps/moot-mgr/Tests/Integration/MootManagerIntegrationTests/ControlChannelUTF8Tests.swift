// ControlChannelUTF8Tests.swift
//
// Non-UTF-8 request lines over a real UDS.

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

// MARK: - Non-UTF-8 request lines

@Suite("ControlChannel — non-UTF-8 request lines")
struct ControlChannelUTF8Tests {

    // Contract under test: the request line is decoded as strict UTF-8 before any
    // verb runs. A line that does not decode is dropped with no reply, and the
    // connection closes, whether the line ends in a newline or at EOF. Each vector
    // puts 0xFF in the body of monitoring/off. That verb ignores its body, so a
    // lossy decode that ran it would turn monitoring off, and the state check
    // would catch it.
    // These tests carry no wall-clock bound. In the full package run the host's
    // handling of a request starts seconds late, not only the client's read: the
    // server's close was measured 7.6 s after the write, past the 2 s control read
    // deadline itself, so elapsed time cannot show what ended the request. That the
    // decode, not the deadline, drops the line is proven deterministically in the
    // Rust port by the `control_channel` unit test `deadline_drops_a_non_utf8_line`.
    // The Swift `ControlChannel.readLine` is private, so this suite has no seam
    // for the same proof.
    // Twins: the Rust `non_utf8_request_line_is_dropped_without_running_its_verb`
    // and `non_utf8_request_at_eof_is_dropped_without_running_its_verb`.

    /// The client receive timeout, a backstop that turns a hung host into a
    /// failure instead of a hang. It is not a timing check, so it sits far above
    /// the delays measured in the full package run: the server's close 7.6 s after
    /// the write, and a client read that started 12.6 s late.
    private static let receiveBackstopSeconds = 30

    /// A newline-terminated request with a 0xFF byte in its body gets no reply and runs no verb.
    @Test("a non-UTF-8 request line is dropped with no reply and its verb does not run")
    func nonUTF8RequestLineIsDroppedWithoutRunningItsVerb() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        let manager = host.managerHandle()

        // StatsStore seeds monitoring=ON on a fresh open, so monitoring/off would change state.
        #expect(try await manager.isMonitoring() == true)

        // The path, a tab, the invalid byte 0xFF, then the newline terminator.
        let request: [UInt8] = Array("/api/control/monitoring/off\t".utf8) + [0xFF, 0x0A]
        let fd = rawUDSConnect(socketPath: path, receiveTimeoutSeconds: Self.receiveBackstopSeconds)
        #expect(fd >= 0)
        rawUDSWrite(fd, request)
        let reply = await rawUDSReadToEOF(fd)
        close(fd)

        // No reply bytes, and EOF (0). A -1 with EAGAIN means this client's backstop timeout fired.
        #expect(reply.bytes.isEmpty)
        #expect(reply.lastReturn == 0)
        // The verb did not run: monitoring is still ON.
        #expect(try await manager.isMonitoring() == true)

        // A valid follow-up on a new connection is answered, and its verb takes effect.
        let fdFollowUp = rawUDSConnect(socketPath: path, receiveTimeoutSeconds: Self.receiveBackstopSeconds)
        #expect(fdFollowUp >= 0)
        rawUDSWrite(fdFollowUp, "/api/control/monitoring/off\n")
        let followUp = await rawUDSReadToEOF(fdFollowUp)
        close(fdFollowUp)
        #expect(followUp.text.contains("\"ok\":true"))
        #expect(try await manager.isMonitoring() == false)

        await host.stop()
    }

    /// An oversized unterminated line is dropped before its verb runs (MOOT_MGR_SPEC lines 1252–1253).
    @Test func overCapRequestLineIsDroppedWithoutRunningItsVerb() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        let manager = host.managerHandle()
        #expect(try await manager.isMonitoring() == true)
        let fd = rawUDSConnect(socketPath: path, receiveTimeoutSeconds: Self.receiveBackstopSeconds)
        try #require(fd >= 0)
        let request = Array("/api/control/monitoring/off\t".utf8) + [UInt8](repeating: 97, count: 65_537)
        rawUDSWrite(fd, request)
        let reply = await rawUDSReadToEOF(fd)
        close(fd)
        #expect(reply.bytes.isEmpty)
        #expect(reply.lastReturn == 0 || reply.lastErrno == ECONNRESET)
        #expect(try await manager.isMonitoring() == true)
        await host.stop()
    }

    /// The same vector with no newline: the client half-closes, so the server reads EOF mid-line.
    @Test("a non-UTF-8 request at EOF is dropped with no reply and its verb does not run")
    func nonUTF8RequestAtEOFIsDroppedWithoutRunningItsVerb() async throws {
        let path = integrationTempSocketPath(tag: "mmc")
        let host = try await controlChannelMakeStartedHost(socketPath: path)
        let manager = host.managerHandle()

        // StatsStore seeds monitoring=ON on a fresh open, so monitoring/off would change state.
        #expect(try await manager.isMonitoring() == true)

        // The path, a tab, then the invalid byte 0xFF. No newline.
        let request: [UInt8] = Array("/api/control/monitoring/off\t".utf8) + [0xFF]
        let fd = rawUDSConnect(socketPath: path, receiveTimeoutSeconds: Self.receiveBackstopSeconds)
        #expect(fd >= 0)
        rawUDSWrite(fd, request)
        // Half-close the write side, so the server reads EOF while the line is still open.
        let halfClosed = shutdown(fd, SHUT_WR)
        #expect(halfClosed == 0)
        let reply = await rawUDSReadToEOF(fd)
        close(fd)

        // No reply bytes, and EOF (0). A -1 with EAGAIN means this client's backstop timeout fired.
        #expect(reply.bytes.isEmpty)
        #expect(reply.lastReturn == 0)
        // The verb did not run: monitoring is still ON.
        #expect(try await manager.isMonitoring() == true)

        // A valid follow-up on a new connection is answered, and its verb takes effect.
        let fdFollowUp = rawUDSConnect(socketPath: path, receiveTimeoutSeconds: Self.receiveBackstopSeconds)
        #expect(fdFollowUp >= 0)
        rawUDSWrite(fdFollowUp, "/api/control/monitoring/off\n")
        let followUp = await rawUDSReadToEOF(fdFollowUp)
        close(fdFollowUp)
        #expect(followUp.text.contains("\"ok\":true"))
        #expect(try await manager.isMonitoring() == false)

        await host.stop()
    }
}
