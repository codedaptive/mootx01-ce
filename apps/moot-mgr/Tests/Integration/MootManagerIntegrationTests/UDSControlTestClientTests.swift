import Foundation
import Testing

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite struct UDSControlTestClientTests {
    @Test("udsRoundTrip returns a reply the server sent and shut down before the client's half-close",
          .timeLimit(.minutes(1)))
    func replyBufferedBeforeClientHalfClose() async throws {
        let path = "/tmp/mmc-\(UUID().uuidString.prefix(8)).sock"
        let listener = socket(AF_UNIX, SOCK_STREAM, 0)
        try #require(listener >= 0)
        defer {
            close(listener)
            unlink(path)
        }
        var address = sockaddr_un()
        address.sun_family = sa_family_t(AF_UNIX)
        let capacity = MemoryLayout.size(ofValue: address.sun_path)
        _ = path.withCString { source in
            withUnsafeMutablePointer(to: &address.sun_path) { destination in
                destination.withMemoryRebound(to: CChar.self, capacity: capacity) {
                    strncpy($0, source, capacity - 1)
                }
            }
        }
        let bound = withUnsafePointer(to: &address) { pointer in
            pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                bind(listener, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
            }
        }
        try #require(bound == 0)
        try #require(listen(listener, 1) == 0)

        let reply = #"{"ok":true}"# + "\n"
        let server = Task {
            await withCheckedContinuation { (continuation: CheckedContinuation<Bool, Never>) in
                DispatchQueue.global(qos: .userInitiated).async {
                    let connection = accept(listener, nil, nil)
                    guard connection >= 0 else { continuation.resume(returning: false); return }
                    defer { close(connection) }
                    var timeout = timeval(tv_sec: 10, tv_usec: 0)
                    guard setsockopt(connection, SOL_SOCKET, SO_RCVTIMEO, &timeout,
                                     socklen_t(MemoryLayout<timeval>.size)) == 0 else {
                        continuation.resume(returning: false); return
                    }
                    let sent = reply.utf8CString.withUnsafeBytes { bytes in
                        write(connection, bytes.baseAddress, bytes.count - 1)
                    }
                    guard sent == reply.utf8.count, shutdown(connection, SHUT_WR) == 0 else {
                        continuation.resume(returning: false); return
                    }
                    var buffer = [UInt8](repeating: 0, count: 4096)
                    while true {
                        let count = read(connection, &buffer, buffer.count)
                        if count < 0 && errno == EINTR { continue }
                        if count <= 0 { continuation.resume(returning: count == 0); return }
                    }
                }
            }
        }
        // The request exceeds the socket send buffer, so its write cannot finish
        // until the server has sent the reply, shut down, and begun reading.
        let result = await udsRoundTrip(socketPath: path, request: String(repeating: "x", count: 1_048_576),
                                        halfCloseWrite: true)
        #expect(await server.value, "server did not send its reply and read the request to EOF")
        #expect(result == reply)
    }
}
