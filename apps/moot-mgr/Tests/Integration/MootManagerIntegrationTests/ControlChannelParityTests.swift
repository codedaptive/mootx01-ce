// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// ControlChannelParityTests.swift
//
// The shipped HTTP listener's handling of a request head that is not valid UTF-8.
//
// The listener reads the head (the request line and every header line) and decodes
// it strictly as UTF-8. A head that does not decode gets no response: the listener
// closes the socket and sends zero bytes. The vectors send such heads over a raw TCP
// socket and read to EOF.
//
// Each vector has a control: the same head with an ASCII byte in place of 0xFF. The
// control must get a reply. That shows the head's shape is accepted, so the empty
// reply to the 0xFF head is caused by that byte and by nothing else in the head.
//
// The raw socket is used because a request with invalid UTF-8 is not a request a
// client library will send. The blocking calls run on a GCD worker, not on Swift's
// cooperative pool, so the listener's own tasks are not starved.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Fixtures

/// Bearer token for the host. The listener rejects tokens shorter than 16 characters.
private let parityToken = "0123456789abcdef0123456789abcdef"

/// Seconds the raw socket waits for the listener's reply. A listener that answers, or
/// closes, returns at once. The deadline only matters for a listener that waits for
/// input it will never get, and that case fails.
private let parityReceiveDeadlineSeconds = 5

/// Start a ResidentHost on an OS-assigned port with a temp store.
private func parityStartHost() async throws -> ResidentHost {
    let storeURL = FileManager.default.temporaryDirectory
        .appendingPathComponent("moot-mgr-parity-\(UUID().uuidString)", isDirectory: true)
        .appendingPathComponent("stats.sqlite", isDirectory: false)
    let estates = FileManager.default.temporaryDirectory
        .appendingPathComponent("mm-par-estates-\(UUID().uuidString)", isDirectory: true)
    let cfg = ResidentHostConfig(
        manager: ManagerConfig(storeURL: storeURL, retentionWindow: 7200),
        httpPort: 0,                       // OS-assigned
        controlToken: parityToken,
        // UDS paths are limited to about 104 characters, so keep the name short.
        controlSocketPath: "/tmp/mm-par-\(UUID().uuidString.prefix(8)).sock",
        estatesDirectory: estates,
        estateKeyService: testEstateKeyService(for: estates),
        postureSource: .defaultEstate
    )
    let host = makeTestHost(config: cfg)
    try await startTestHost(host)
    return host
}

// MARK: - Request heads

/// A request whose path carries `byte` where a letter would sit. The rest of the head
/// is ASCII and valid, so `byte` alone decides whether the head decodes.
private func requestLineHead(port: UInt16, byte: UInt8) -> [UInt8] {
    Array("GET /api/".utf8)
        + [byte]
        + Array(" HTTP/1.1\r\nHost: 127.0.0.1:\(port)\r\nConnection: close\r\n\r\n".utf8)
}

/// A request whose header value carries `byte` between two ASCII letters. The request
/// line is valid, so `byte` alone decides whether the head decodes.
private func headerValueHead(port: UInt16, byte: UInt8) -> [UInt8] {
    Array("GET /api/server HTTP/1.1\r\nHost: 127.0.0.1:\(port)\r\nX-Probe: a".utf8)
        + [byte]
        + Array("b\r\nConnection: close\r\n\r\n".utf8)
}

// MARK: - Raw socket

/// What the raw socket saw for one request head.
private struct RawHeadOutcome: Sendable {
    /// Every byte the listener sent before it closed the socket.
    let bytes: [UInt8]
    /// True when every byte of the head was written without error.
    let wroteAll: Bool
    /// errno of the read that ended the exchange. 0 is a clean EOF. ECONNRESET is a
    /// reset by the peer. EAGAIN means the receive deadline fired first.
    let readErrno: Int32
}

private enum RawHeadError: Error { case socketCreate, connect }

/// Send `head` to the listener on 127.0.0.1:`port`, then read to EOF.
///
/// The head is not half-closed. A listener that can answer a complete head does so
/// without more input, and a listener that waits for more input fails through the
/// receive deadline.
private func rawHeadExchange(port: UInt16, head: [UInt8]) async throws -> RawHeadOutcome {
    try await withCheckedThrowingContinuation { (cont: CheckedContinuation<RawHeadOutcome, Error>) in
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                cont.resume(returning: try blockingRawHeadExchange(port: port, head: head))
            } catch {
                cont.resume(throwing: error)
            }
        }
    }
}

/// Synchronous connect, write, and read-to-EOF. Runs on a GCD worker.
///
/// One connect is enough. The listener is bound and listening before ResidentHost
/// reports the port, so the connect does not race it.
private func blockingRawHeadExchange(port: UInt16, head: [UInt8]) throws -> RawHeadOutcome {
    var addr = sockaddr_in()
    addr.sin_family = sa_family_t(AF_INET)
    addr.sin_port = port.bigEndian
    addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian  // 127.0.0.1

    let fd = socket(AF_INET, SOCK_STREAM, 0)
    guard fd >= 0 else { throw RawHeadError.socketCreate }
    defer { close(fd) }

    #if canImport(Darwin)
    // A write into a socket the listener has already closed raises SIGPIPE, which
    // would end the test process. With SO_NOSIGPIPE the write fails with EPIPE, and
    // the read below still reports what the listener sent.
    var noSigPipe: Int32 = 1
    setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe, socklen_t(MemoryLayout<Int32>.size))
    #endif

    var tv = timeval(tv_sec: parityReceiveDeadlineSeconds, tv_usec: 0)
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

    let connected = withUnsafePointer(to: &addr) { pointer in
        pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
            connect(fd, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
        }
    }
    guard connected == 0 else { throw RawHeadError.connect }

    var wroteAll = true
    head.withUnsafeBytes { raw in
        guard var pointer = raw.baseAddress else {
            wroteAll = false
            return
        }
        var remaining = raw.count
        while remaining > 0 {
            let n = write(fd, pointer, remaining)
            if n <= 0 {
                wroteAll = false
                return
            }
            pointer = pointer.advanced(by: n)
            remaining -= n
        }
    }

    var received = [UInt8]()
    var buffer = [UInt8](repeating: 0, count: 8192)
    var readErrno: Int32 = 0
    while true {
        let n = read(fd, &buffer, buffer.count)
        if n > 0 {
            received.append(contentsOf: buffer[0..<n])
            continue
        }
        if n < 0 { readErrno = errno }
        break  // 0 = clean EOF; < 0 = reset or receive deadline
    }
    return RawHeadOutcome(bytes: received, wroteAll: wroteAll, readErrno: readErrno)
}

// MARK: - Vectors

@Suite("ControlChannel — HTTP request head decoding")
struct ControlChannelParityTests {

    // Contract under test: a request head that is not valid UTF-8, whether the bad byte
    // is in the request line or in a header value, gets zero response bytes. The
    // listener closes the socket and keeps serving. The shipped Swift listener decodes
    // the head strictly, so this is a characterization of current behaviour.

    @Test("a request head with a non-UTF-8 byte in its request line gets no response, and the listener keeps serving",
          .timeLimit(.minutes(1)))
    func nonUTF8RequestHeadGetsNoResponseInTheRequestLine() async throws {
        let host = try await parityStartHost()
        let port = await host.boundHTTPPort()
        try await expectNonUTF8HeadGetsNoResponse(
            host: host, port: port, label: "request line",
            control: requestLineHead(port: port, byte: 0x78),
            malformed: requestLineHead(port: port, byte: 0xFF))
        await host.stop()
    }

    @Test("a request head with a non-UTF-8 byte in a header value gets no response, and the listener keeps serving",
          .timeLimit(.minutes(1)))
    func nonUTF8RequestHeadGetsNoResponseInAHeaderValue() async throws {
        let host = try await parityStartHost()
        let port = await host.boundHTTPPort()
        try await expectNonUTF8HeadGetsNoResponse(
            host: host, port: port, label: "header value",
            control: headerValueHead(port: port, byte: 0x78),
            malformed: headerValueHead(port: port, byte: 0xFF))
        await host.stop()
    }

    /// One vector of the suite. The ASCII control head gets a reply. The malformed head
    /// gets zero bytes and a clean close. The listener still serves `/api/server`, and
    /// monitoring keeps its seeded state across the malformed head. Then an ASCII control
    /// POST on a new connection is answered, and its verb takes effect.
    private func expectNonUTF8HeadGetsNoResponse(
        host: ResidentHost,
        port: UInt16,
        label: String,
        control: [UInt8],
        malformed: [UInt8]
    ) async throws {
        let manager = host.managerHandle()
        // StatsStore seeds monitoring ON, so a verb that changes it is visible.
        #expect(try await manager.isMonitoring() == true)

        // Control: the ASCII head gets a reply, so the head's shape is accepted.
        let controlOutcome = try await rawHeadExchange(port: port, head: control)
        #expect(controlOutcome.bytes.starts(with: Array("HTTP/1.1 ".utf8)),
                "\(label) control: no reply to the ASCII head, readErrno=\(controlOutcome.readErrno)")

        let malformedOutcome = try await rawHeadExchange(port: port, head: malformed)
        #expect(malformedOutcome.wroteAll, "\(label): the head was not fully written")
        #expect(malformedOutcome.bytes.isEmpty,
                "\(label): listener sent \(malformedOutcome.bytes.count) bytes for a non-UTF-8 head")
        // EOF is the clean close. A reset counts only after the head was written.
        // A receive deadline (EAGAIN) means the listener waited, and it fails.
        #expect(malformedOutcome.readErrno == 0
                    || (malformedOutcome.readErrno == ECONNRESET && malformedOutcome.wroteAll),
                "\(label): read ended with errno \(malformedOutcome.readErrno), not EOF")

        // Liveness: the listener still serves a valid request after the bad head.
        let live = try await loopbackHTTP(port: port, path: "/api/server")
        #expect(live.status == 200,
                "\(label): /api/server after the malformed head returned status \(live.status)")

        // Monitoring proof: the malformed head left the seeded state in place.
        #expect(try await manager.isMonitoring() == true,
                "\(label): monitoring changed across the malformed head")

        // ASCII next request on a new connection: a control POST with the bearer token and
        // a loopback Origin. It must be answered, and its verb must take effect.
        let next = try await loopbackHTTP(
            port: port, method: "POST", path: "/api/control/monitoring/off",
            headers: ["Authorization": "Bearer \(parityToken)",
                      "Origin": "http://127.0.0.1:\(port)"])
        #expect(next.status == 200,
                "\(label): the ASCII control POST after the malformed head returned status \(next.status)")
        #expect(try await manager.isMonitoring() == false,
                "\(label): the ASCII control POST after the malformed head did not take effect")
    }
}
