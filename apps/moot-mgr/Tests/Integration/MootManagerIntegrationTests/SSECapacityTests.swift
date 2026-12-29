import Dispatch
import Foundation
import Testing
import ObserverSink
@testable import MootManager

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private enum SSECapacityFixtureError: Error {
    case socket, connect, write, read
}

private func openSSEHead(port: UInt16) async throws -> (Int32, String) {
    try await withCheckedThrowingContinuation { continuation in
        DispatchQueue.global(qos: .userInitiated).async {
            let result = Result { () throws -> (Int32, String) in
                let fd = socket(AF_INET, SOCK_STREAM, 0)
                guard fd >= 0 else { throw SSECapacityFixtureError.socket }
                do {
                    guard loopbackClientDisableSIGPIPE(fd) else { throw SSECapacityFixtureError.socket }
                    var timeout = timeval(tv_sec: 10, tv_usec: 0)
                    guard setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout,
                                     socklen_t(MemoryLayout<timeval>.size)) == 0 else {
                        throw SSECapacityFixtureError.socket
                    }
                    var address = sockaddr_in()
                    address.sin_family = sa_family_t(AF_INET)
                    address.sin_port = port.bigEndian
                    address.sin_addr.s_addr = inet_addr("127.0.0.1")
                    let connected = withUnsafePointer(to: &address) { pointer in
                        pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                            connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
                        }
                    }
                    guard connected == 0 else { throw SSECapacityFixtureError.connect }
                    let request = Array("GET /api/events?stream=1 HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: text/event-stream\r\n\r\n".utf8)
                    guard request.withUnsafeBytes({ loopbackClientWriteAll(fd, $0) }) == 0 else {
                        throw SSECapacityFixtureError.write
                    }
                    var bytes: [UInt8] = []
                    var byte: UInt8 = 0
                    while !bytes.suffix(4).elementsEqual([13, 10, 13, 10]) {
                        guard bytes.count < 65_536, read(fd, &byte, 1) == 1 else {
                            throw SSECapacityFixtureError.read
                        }
                        bytes.append(byte)
                    }
                    return (fd, String(decoding: bytes, as: UTF8.self))
                } catch {
                    close(fd)
                    throw error
                }
            }
            continuation.resume(with: result)
        }
    }
}

@Suite struct SSECapacityTests {
    @Test func sseNinthStreamIs503() async throws {
        let fixture = try TopologyRouteHost()
        let host = try await fixture.start()
        defer { Task { await host.stop() } }
        let port = await host.boundHTTPPort()
        var holders: [Int32] = []
        defer { for fd in holders { close(fd) } }
        for _ in 0..<8 {
            let (fd, head) = try await openSSEHead(port: port)
            holders.append(fd)
            #expect(head.hasPrefix("HTTP/1.1 200 OK\r\n"))
            #expect(head.lowercased().contains("content-type: text/event-stream"))
        }
        let ninth = try await loopbackHTTP(port: port, path: "/api/events?stream=1")
        #expect(ninth.status == 503)
        let error = try #require(JSONSerialization.jsonObject(with: Data(ninth.body.utf8)) as? [String: String])
        #expect(error == ["error": "sse_capacity_exceeded"])

        let closed = holders.removeLast()
        var reset = linger(l_onoff: 1, l_linger: 0)
        try #require(setsockopt(closed, SOL_SOCKET, SO_LINGER, &reset, socklen_t(MemoryLayout<linger>.size)) == 0)
        close(closed)
        let store = try await host.managerHandle().statsStore()
        try await store.insertEvent(kind: "capture", nounType: 0, rowID: "row-1",
                                    estate: "estate-1", ts: 4_102_444_800, dropboxID: "dropbox-1")
        let deadline = ContinuousClock.now + .seconds(10)
        var admitted = false
        while ContinuousClock.now < deadline {
            let (fd, head) = try await openSSEHead(port: port)
            if head.hasPrefix("HTTP/1.1 200 OK\r\n") {
                admitted = head.lowercased().contains("content-type: text/event-stream")
                close(fd)
                break
            }
            close(fd)
            try #require(head.hasPrefix("HTTP/1.1 503 "))
            await Task.yield()
        }
        #expect(admitted)
    }
}
