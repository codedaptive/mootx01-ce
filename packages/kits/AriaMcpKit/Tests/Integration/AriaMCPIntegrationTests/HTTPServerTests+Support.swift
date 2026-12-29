// HTTPServerTests harness: in-memory estates, dispatchers, a loopback accept thread
// and the raw HTTP clients the suite's test files share.

import AriaMCPTestSupport
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import LoopbackHTTP
@testable import AriaMCP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

extension HTTPServerTests {

    // MARK: - Harness

    /// Build a fresh in-memory estate (mirrors ServerTests).
    func makeKitAndHandle() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-http-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        return (kit, handle)
    }

    func makeProvisionedKitAndHandle() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-http-provisioned-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let params = EstateProvisionParams(
            estateName: "HTTP Test Estate", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner, params: params, embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        return (kit, handle)
    }

    /// Build a dispatcher wired to a fresh in-memory estate.
    func makeDispatcher() async throws -> ARIA_MCPDispatcher {
        let (kit, handle) = try await makeKitAndHandle()
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        return ARIA_MCPDispatcher(info: info, tooling: tooling)
    }

    /// Build a dispatcher and retain the same GLK handle for seeding.
    func makeDispatcherWithEstate() async throws -> (
        dispatcher: ARIA_MCPDispatcher,
        kit: GeniusLocusKit,
        handle: EstateHandle
    ) {
        let (kit, handle) = try await makeKitAndHandle()
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        return (ARIA_MCPDispatcher(info: info, tooling: tooling), kit, handle)
    }

    /// Bind an HTTPServer on an OS-assigned port and serve connections on a
    /// dedicated accept thread. Calls `HTTPServer.serve` directly, bypassing the
    /// two-phase `ConcurrencyGate.tryEnqueue()` accept-thread path in `run()`.
    /// Returns the bound port and a stop closure; closing the listener unblocks
    /// accept so the thread exits.
    ///
    /// `topologyReader`: optional closure forwarded to `HTTPServer.serve`. Pass a
    /// pre-built payload closure for tests that exercise GET /api/graph with a live
    /// snapshot; omit (nil) for tests that expect `structurePending: true`.
    func startServing(
        _ dispatcher: ARIA_MCPDispatcher,
        topologyReader: (@Sendable (String?) async -> Data?)? = nil
    ) throws -> (port: UInt16, stop: () -> Void) {
        let server = HTTPServer(dispatcher: dispatcher, port: 0, topologyReader: topologyReader)
        let (listenFD, port) = try server.bind()
        let reader = topologyReader
        let thread = Thread {
            while let cfd = POSIXSocket.acceptOne(listenFD) {
                Task { await HTTPServer.serve(cfd, dispatcher: dispatcher, maxBodyBytes: 4 * 1024 * 1024, topologyReader: reader, sseGate: globalSSEConcurrencyGate) }
            }
        }
        thread.name = "aria-mcp.http.test.accept"
        thread.start()
        return (port, { close(listenFD) })
    }

    /// Open a raw socket connection to 127.0.0.1:port, send a raw HTTP request
    /// string, and read up to `maxBytes` bytes (for SSE streams that do NOT send
    /// Connection: close and are read with a deadline). Returns nil on connect failure.
    ///
    /// The read is bounded using SO_RCVTIMEO so the call returns when either
    /// `maxBytes` are received OR the idle timeout fires — whichever comes first.
    /// This lets SSE tests verify the stream head and an initial heartbeat without
    /// waiting forever. Two deadlines apply: the first byte may take up to
    /// `firstByteTimeoutMs` (a loaded machine can take far longer than 200 ms to
    /// schedule the server's accept and handler; with the short deadline from the
    /// start those runs read an empty response and failed), and once data has
    /// arrived the connection is judged idle after `timeoutMs` without more bytes.
    func rawSocketRequest(
        port: UInt16,
        rawRequest: String,
        timeoutMs: Int = 200,
        firstByteTimeoutMs: Int = 10_000,
        maxBytes: Int = 4096
    ) -> Data? {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { return nil }
        defer { close(fd) }

        // Set receive timeout so the call returns even when the stream is open.
        // The first read gets the long deadline; it is shortened to the idle
        // timeout once bytes have arrived (see the read loop).
        var tv = timeval(tv_sec: firstByteTimeoutMs / 1000,
                         tv_usec: Int32((firstByteTimeoutMs % 1000) * 1000))
        setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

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

        let req = Data(rawRequest.utf8)
        guard POSIXSocket.sendAll(fd, req) else { return nil }

        var buf = [UInt8](repeating: 0, count: maxBytes)
        var total = 0
        while total < maxBytes {
            let n = buf.withUnsafeMutableBytes { ptr in
                read(fd, ptr.baseAddress! + total, maxBytes - total)
            }
            if n <= 0 { break }   // EOF, error, or timeout
            if total == 0 {
                // First bytes are in: from here a quiet connection is an open
                // stream, so judge it idle after the short timeout.
                var idle = timeval(tv_sec: timeoutMs / 1000,
                                   tv_usec: Int32((timeoutMs % 1000) * 1000))
                setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &idle, socklen_t(MemoryLayout<timeval>.size))
            }
            total += n
        }
        return Data(buf[0..<total])
    }

    /// Open a client connection to 127.0.0.1:port, send one HTTP request, and read
    /// the full response (the server sends `Connection: close`, so read to EOF).
    ///
    /// - Parameters:
    ///   - path: The request path (default "/"). Use explicit path for GET endpoint tests.
    func httpRequest(port: UInt16, method: String, body: String, path: String = "/", origin: String? = nil) -> (status: Int, body: Data)? {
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
        let parts = firstLine.split(separator: " ")
        let status = parts.count >= 2 ? (Int(parts[1]) ?? 0) : 0
        return (status, Data(resp[sep.upperBound...]))
    }
}
