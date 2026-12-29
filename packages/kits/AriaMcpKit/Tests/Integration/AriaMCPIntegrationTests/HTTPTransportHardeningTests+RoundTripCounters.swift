// HTTP transport hardening: one real loopback round trip advances the RPC and latency counters.

import Testing
import Foundation
import LoopbackHTTP
import AriaMCPTestSupport
import Synchronization
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPTransportHardeningTests {
    // MARK: - Raw HTTP client

    /// Send one HTTP request to 127.0.0.1:port, read and parse the response.
    /// Returns (status, responseBody). Returns nil on connect/send failure.
    private func httpRoundTrip(
        port: UInt16,
        method: String,
        path: String = "/",
        body: String = "",
        origin: String? = nil
    ) -> (status: Int, body: Data)? {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { return nil }
        defer { close(fd) }

        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = port.bigEndian
        addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
        let connected = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(fd, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        guard connected == 0 else { return nil }

        let bodyData = Data(body.utf8)
        let originLine = origin.map { "Origin: \($0)\r\n" } ?? ""
        let head = "\(method) \(path) HTTP/1.1\r\nHost: 127.0.0.1\r\n\(originLine)Content-Type: application/json\r\nContent-Length: \(bodyData.count)\r\n\r\n"
        var out = Data(head.utf8)
        out.append(bodyData)
        guard POSIXSocket.sendAll(fd, out) else { return nil }

        var resp = Data()
        while let chunk = POSIXSocket.recv(fd, max: 65536), !chunk.isEmpty {
            resp.append(chunk)
        }
        guard let sep = resp.range(of: Data("\r\n\r\n".utf8)) else { return nil }
        let headText = String(data: resp[resp.startIndex..<sep.lowerBound], encoding: .utf8) ?? ""
        let firstLine = headText.split(separator: "\r\n").first.map(String.init) ?? ""
        let statusStr = firstLine.split(separator: " ")
        let status = statusStr.count >= 2 ? (Int(statusStr[1]) ?? 0) : 0
        return (status, Data(resp[sep.upperBound...]))
    }

    // MARK: - Counter integration: single round-trip

    /// A single successful request increments globalRPCCounter and
    /// globalLatencyNsTotal. The counters are read after `served` reports that
    /// `HTTPServer.serve` returned (its defers ran). The inflight counter is not asserted.
    @Test("HTTP counters: single round-trip increments RPC and latency", .timeLimit(.minutes(1)))
    func httpCountersIncrementOnRoundTrip() async throws {
        let dispatcher = try await MCPNumberTokenFixture.makeDispatcher()
        // Use the process-wide gate so the test exercises the production path.
        // Other suites share this gate in parallel, so its state is not predictable;
        // the assertions below do not depend on it.
        let (port, stop, served) = try startServing(dispatcher, gate: globalConcurrencyGate)
        defer { stop() }

        let rpcBefore = globalRPCCounter.load(ordering: .relaxed)
        let latBefore = globalLatencyNsTotal.load(ordering: .relaxed)

        let reqBody = #"{"jsonrpc":"2.0","id":42,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#
        let result = try #require(httpRoundTrip(port: port, method: "POST", body: reqBody))
        #expect(result.status == 200)

        // serve records latency in a defer that runs after the reply is sent and
        // the socket closed, so the response can arrive before the counter is
        // written. serve's end is when both counters are written; this test
        // makes exactly one connection, so the first element of `served` marks it.
        for await _ in served { break }

        #expect(globalRPCCounter.load(ordering: .relaxed) > rpcBefore, "RPC counter must have incremented")
        #expect(globalLatencyNsTotal.load(ordering: .relaxed) > latBefore, "latency total must have advanced")
    }
}
