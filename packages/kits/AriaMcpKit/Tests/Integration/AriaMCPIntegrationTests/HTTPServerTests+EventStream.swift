// HTTPServerTests: the GET /api/events server-sent event stream.

import Testing
import Foundation
import LoopbackHTTP
import ServingLib
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPServerTests {

    // MARK: - SSE event-stream tests

    /// GET /api/events with Accept: text/event-stream opens the SSE channel.
    ///
    /// The test verifies the full shape: the response head bytes arrive, the
    /// Content-Type is `text/event-stream`, the connection is `keep-alive`, and
    /// the `: heartbeat` comment line arrives within the read timeout (10 s).
    @Test func sseStreamSendsHeadAndHeartbeat() throws {
        // Build a real loopback socketpair-equivalent: bind port 0, connect the
        // client, then accept the server side.
        let listenFD = try {
            let (fd, _) = try POSIXSocket.listenLoopbackTCP(port: 0)
            return fd
        }()
        defer { close(listenFD) }

        var bound = sockaddr_in()
        var len = socklen_t(MemoryLayout<sockaddr_in>.size)
        withUnsafeMutablePointer(to: &bound) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                _ = getsockname(listenFD, sa, &len)
            }
        }
        let port = UInt16(bigEndian: bound.sin_port)

        // Client connects before accept (TCP three-way handshake completes via backlog).
        let clientFD = socket(AF_INET, SOCK_STREAM, 0)
        guard clientFD >= 0 else { throw SocketError.syscall("socket", errno) }
        defer { close(clientFD) }

        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = port.bigEndian
        addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
        let connected = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(clientFD, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        #expect(connected == 0)

        guard let serverFD = POSIXSocket.acceptOne(listenFD) else {
            Issue.record("accept failed")
            return
        }
        defer { close(serverFD) }

        // Drive the SSE stream in a detached task with a 50 ms heartbeat
        // interval so the test receives the first ping quickly.
        let sseTask = Task.detached {
            await driveSSEHeartbeat(
                sink: SSEStreamEventSink(stream: SSEStream(fd: serverFD)),
                sleeper: TaskServingSleeper(),
                interval: .milliseconds(50)
            )
        }
        defer { sseTask.cancel() }

        // Set a receive timeout on the client so the read does not block forever.
        // The loop below exits as soon as the heartbeat arrives, so a generous
        // bound costs nothing on success and keeps a loaded machine from reading
        // an empty response before the server task has been scheduled.
        var tv = timeval(tv_sec: 10, tv_usec: 0)
        setsockopt(clientFD, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

        // Read until we see the heartbeat comment line or the timeout fires.
        var received = Data()
        var buf = [UInt8](repeating: 0, count: 4096)
        while received.count < 4096 {
            let n = buf.withUnsafeMutableBytes { ptr in
                read(clientFD, ptr.baseAddress!, 4096)
            }
            if n <= 0 { break }
            received.append(contentsOf: buf[0..<n])
            // Stop as soon as we have both the response head and the first ping.
            let text = String(data: received, encoding: .utf8) ?? ""
            if text.contains(": heartbeat") { break }
        }

        let responseText = try #require(String(data: received, encoding: .utf8))

        // Verify response head.
        #expect(responseText.contains("HTTP/1.1 200"), "SSE response must be 200")
        #expect(responseText.contains("text/event-stream"),
                "SSE response must carry Content-Type: text/event-stream")
        #expect(responseText.contains("keep-alive"),
                "SSE response must carry Connection: keep-alive")
        // Verify heartbeat arrived (the live stream is working, not dead-advertised).
        #expect(responseText.contains(": heartbeat"),
                "SSE stream must send heartbeat comment line")
    }

    /// GET /api/events WITHOUT Accept: text/event-stream falls through to the
    /// normal GET router and returns 404 (path not in the snapshot route set).
    ///
    /// This guards against accidentally treating every /api/events GET as SSE;
    /// only clients that explicitly signal event-stream acceptance get the stream.
    @Test func httpSSEEventStreamWithoutAcceptHeaderReturns404() async throws {
        let dispatcher = try await makeDispatcher()
        let (port, stop) = try startServing(dispatcher)
        defer { stop() }

        // Plain GET without the text/event-stream Accept header.
        // The SSE branch is skipped; the default GET router sees /api/events
        // as an unknown path and returns 404.
        let result = try #require(httpRequest(port: port, method: "GET", body: "", path: "/api/events"))
        #expect(result.status == 404)
    }
}
