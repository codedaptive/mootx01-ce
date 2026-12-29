// ListenUnixTests.swift
//
// SPEC §4: listenUnix rejects a path that does not fit sun_path with SocketError.pathTooLong.
// It opens a socket, then closes it before bind, so no socket file is created.
// V6.1 lives in Tests/Integration/LoopbackHTTPIntegrationTests/ListenUnixTests.swift.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("V6 listenUnix: oversized path rejection")
struct ListenUnixTests {

    @Test("SPEC §4 rejects a Unix socket path exceeding sun_path")
    func rejectsOversizedUnixPath() {
        let path = "/tmp/lbh-\(UUID().uuidString)-" + String(repeating: "x", count: 200)
        #expect(path.utf8.count >= 200)
        #expect(throws: SocketError.pathTooLong) {
            let fd = try POSIXSocket.listenUnix(path: path)
            close(fd)
        }
    }
}
