// FirstPartyLaneSeparationTests: serve(withFD:) and run() keep the listen fd open until
// the accept thread exits.

import Testing
import Foundation
import ServingLib
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension FirstPartyLaneSeparationTests {

    // MARK: Listen fd lifetime

    private final class ListenFDGate: @unchecked Sendable {
        let atGate = DispatchSemaphore(value: 0)
        let release = DispatchSemaphore(value: 0)
        let stopIssued = DispatchSemaphore(value: 0)
        private let lock = NSLock()
        private var recordedFD: Int32?
        private var recordedPort: UInt16?
        private var stillOurs = false

        static func port(of fd: Int32) -> UInt16? {
            var address = sockaddr_in()
            var length = socklen_t(MemoryLayout<sockaddr_in>.size)
            let result = withUnsafeMutablePointer(to: &address) { pointer in
                pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) { socketAddress in
                    getsockname(fd, socketAddress, &length)
                }
            }
            guard result == 0, address.sin_family == sa_family_t(AF_INET) else { return nil }
            return UInt16(bigEndian: address.sin_port)
        }

        func beforeAccept(_ fd: Int32) {
            let first = lock.withLock {
                guard recordedFD == nil else { return false }
                recordedFD = fd
                recordedPort = Self.port(of: fd)
                return true
            }
            guard first else { return }
            atGate.signal()
            release.wait()
            lock.withLock {
                if let recordedPort {
                    stillOurs = Self.port(of: fd) == recordedPort
                }
            }
        }

        var observation: (fd: Int32?, port: UInt16?, stillOurs: Bool) {
            lock.withLock { (recordedFD, recordedPort, stillOurs) }
        }

        func wait(_ semaphore: DispatchSemaphore) async {
            await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
                DispatchQueue.global().async {
                    semaphore.wait()
                    continuation.resume()
                }
            }
        }
    }

    @Test func serveWithFDKeepsListenFDOpenUntilAcceptThreadExits() async throws {
        let gate = ListenFDGate()
        var server = HTTPServer(
            dispatcher: try await makeDispatcher(), port: 0,
            concurrencyGate: ConcurrencyGate(maxConcurrent: 4, maxQueued: 8),
            sseConcurrencyGate: ConcurrencyGate(maxConcurrent: 2, maxQueued: 0)
        )
        server.acceptLoopProbe = AcceptLoopProbe(
            beforeAccept: { gate.beforeAccept($0) },
            stopIssued: { gate.stopIssued.signal() }
        )
        let (fd, boundPort) = try server.bind()
        let configuredServer = server
        let task = Task.detached { await configuredServer.serve(withFD: fd) }
        await gate.wait(gate.atGate)
        task.cancel()
        await gate.wait(gate.stopIssued)
        gate.release.signal()
        await task.value

        let observation = gate.observation
        #expect(observation.fd == fd)
        let port = try #require(observation.port, "listener must be AF_INET at the first hook")
        #expect(port == boundPort)
        #expect(observation.stillOurs, "listen fd must still name our listener when the accept loop resumes")
        #expect(ListenFDGate.port(of: fd) != port, "F6: listener must be closed before serve returns")
    }

    @Test func runKeepsListenFDOpenUntilAcceptThreadExits() async throws {
        let gate = ListenFDGate()
        var server = HTTPServer(
            dispatcher: try await makeDispatcher(), port: 0,
            concurrencyGate: ConcurrencyGate(maxConcurrent: 4, maxQueued: 8),
            sseConcurrencyGate: ConcurrencyGate(maxConcurrent: 2, maxQueued: 0)
        )
        server.acceptLoopProbe = AcceptLoopProbe(
            beforeAccept: { gate.beforeAccept($0) },
            stopIssued: { gate.stopIssued.signal() }
        )
        let configuredServer = server
        let task = Task.detached { try await configuredServer.run() }
        await gate.wait(gate.atGate)
        task.cancel()
        await gate.wait(gate.stopIssued)
        gate.release.signal()
        try await task.value

        let observation = gate.observation
        let fd = try #require(observation.fd, "the first accept hook must record the listener fd")
        let port = try #require(observation.port, "listener must be AF_INET at the first hook")
        #expect(observation.stillOurs, "listen fd must still name our listener when the accept loop resumes")
        #expect(ListenFDGate.port(of: fd) != port, "F6: listener must be closed before run returns")
    }
}
