// HTTP transport hardening: SSE streams hold the SSE gate, not the normal request gate.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import LoopbackHTTP
import Synchronization
import ServingLib
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPTransportHardeningTests {
    // MARK: - SSE gate isolation

    /// Open a raw TCP connection to 127.0.0.1:port. Returns the open file
    /// descriptor on success or -1 on failure. Caller owns the fd and must close it.
    private func rawConnect(port: UInt16) -> Int32 {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { return -1 }
        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = port.bigEndian
        addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
        let ok = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(fd, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        guard ok == 0 else { close(fd); return -1 }
        return fd
    }

    /// Verifies that concurrent SSE connections do NOT consume slots from the
    /// normal request/response gate. The test opens N SSE streams
    /// that block holding their connections open, then verifies a normal POST
    /// is still served without waiting for the SSE streams to close.
    ///
    /// Setup: normal gate maxConcurrent=1 (deliberately tight so any slot
    /// leak is fatal); SSE gate maxConcurrent=4 (enough for the SSE clients).
    /// If the SSE streams were consuming normal gate slots, the POST would stall
    /// because the one normal slot would be held by an SSE client.
    @Test("CAND-025: SSE streams do not consume normal concurrency gate slots")
    func sseStreamsDoNotConsumeNormalGateSlots() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "hardening-sse-isolation")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle)
        )

        // Tight normal gate: only 1 concurrent normal request.
        // If SSE were stealing this slot, the POST below would block.
        let normalGate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 4)
        // Generous SSE gate: 4 concurrent SSE streams — room for our test clients.
        let sseTestGate = ConcurrencyGate(maxConcurrent: 4, maxQueued: 0)

        let (port, stop, _) = try startServing(dispatcher, gate: normalGate, sseGate: sseTestGate)
        defer { stop() }

        // Connect 3 SSE clients and leave them open (holding SSE gate slots).
        var sseFDs: [Int32] = []
        for _ in 0..<3 {
            let fd = rawConnect(port: port)
            guard fd >= 0 else {
                Issue.record("Failed to connect SSE client")
                return
            }
            let req = "GET /api/events HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\n\r\n"
            _ = POSIXSocket.sendAll(fd, Data(req.utf8))
            // Read just enough to confirm the SSE head arrived (server is live).
            var tv = timeval(tv_sec: 2, tv_usec: 0)
            setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))
            _ = POSIXSocket.recv(fd, max: 256)
            sseFDs.append(fd)
        }
        defer { sseFDs.forEach { close($0) } }

        // Now issue a normal POST while the 3 SSE connections are still open.
        // SSE holds the sseGate, not the normalGate, so the one
        // normalGate slot is available and the POST completes immediately.
        // If SSE consumed normalGate slots, the first SSE client would hold the
        // slot and this POST would stall until an SSE client disconnects.
        let postFD = rawConnect(port: port)
        guard postFD >= 0 else {
            Issue.record("Failed to connect for POST")
            return
        }
        defer { close(postFD) }

        let frame = #"{"jsonrpc":"2.0","id":99,"method":"ping"}"#
        let body = Data(frame.utf8)
        let http = "POST /mcp/v1/message HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: \(body.count)\r\nOrigin: http://127.0.0.1\r\n\r\n"
        _ = POSIXSocket.sendAll(postFD, Data(http.utf8))
        _ = POSIXSocket.sendAll(postFD, body)

        // POST must receive a response within 3 seconds (not blocked by SSE clients).
        var postTv = timeval(tv_sec: 3, tv_usec: 0)
        setsockopt(postFD, SOL_SOCKET, SO_RCVTIMEO, &postTv, socklen_t(MemoryLayout<timeval>.size))
        var postResp = Data()
        while let chunk = POSIXSocket.recv(postFD, max: 65536), !chunk.isEmpty {
            postResp.append(chunk)
        }
        let respText = String(data: postResp, encoding: .utf8) ?? ""
        let firstLine = respText.split(separator: "\r\n").first.map(String.init) ?? ""
        let parts = firstLine.split(separator: " ")
        let status = parts.count >= 2 ? (Int(parts[1]) ?? 0) : 0
        #expect(status == 200, "POST must complete with 200 while SSE streams are open; got \(status)")
        #expect(respText.contains("\"result\""), "POST response must contain JSON-RPC result; got: \(respText.prefix(300))")
    }
}
