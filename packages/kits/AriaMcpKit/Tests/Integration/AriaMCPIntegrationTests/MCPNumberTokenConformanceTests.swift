// Integration test: the HTTP transport half of the shared vector
// `Tests/Conformance/mcp_number_tokens_v1.json` (rule 11). It binds a loopback
// HTTPServer on an in-memory estate and exchanges bytes over the socket. The
// server echoes a double JSON-RPC id through its own reply writer, which must
// write the vector's token. The vector's other checks, and the stdio twin, are
// in the unit target (Tests/AriaMCPTests/MCPNumberTokenConformanceTests.swift).

import Foundation
import Testing
import LoopbackHTTP
import AriaMCPTestSupport
@testable import AriaMCP
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("MCP reply number tokens, shared vector", .serialized)
struct MCPNumberTokenConformanceTests {
    @Test func theHTTPServerWritesADoubleAsTheVectorToken() async throws {
        let dispatcher = try await MCPNumberTokenFixture.makeDispatcher()
        let server = HTTPServer(dispatcher: dispatcher, port: 0)
        let (listenFD, port) = try server.bind()
        defer { close(listenFD) }
        for (id, wire) in MCPNumberTokenFixture.doubleIDs {
            let body = Data(MCPNumberTokenFixture.ping(id).utf8)
            let fd = socket(AF_INET, SOCK_STREAM, 0)
            #expect(fd >= 0)
            defer { close(fd) }
            var addr = sockaddr_in()
            addr.sin_family = sa_family_t(AF_INET)
            addr.sin_port = port.bigEndian
            addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
            let connected = withUnsafePointer(to: &addr) { p in
                p.withMemoryRebound(to: sockaddr.self, capacity: 1) { connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
            }
            #expect(connected == 0)
            var request = Data("POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: \(body.count)\r\n\r\n".utf8)
            request.append(body)
            #expect(POSIXSocket.sendAll(fd, request))
            // One connection: accept it and serve it on this task, then read to EOF.
            let cfd = try #require(POSIXSocket.acceptOne(listenFD))
            await HTTPServer.serve(cfd, dispatcher: dispatcher, maxBodyBytes: 4 * 1024 * 1024, topologyReader: nil,
                                   sseGate: globalSSEConcurrencyGate)
            var reply = Data()
            while let chunk = POSIXSocket.recv(fd, max: 65536), !chunk.isEmpty { reply.append(chunk) }
            let text = String(decoding: reply, as: UTF8.self)
            #expect(MCPNumberTokenFixture.carriesID(text, wire), "\(id): \(text)")
        }
    }
}
