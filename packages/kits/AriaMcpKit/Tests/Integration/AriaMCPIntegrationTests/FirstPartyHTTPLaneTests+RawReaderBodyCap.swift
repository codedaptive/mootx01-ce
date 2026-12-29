// FirstPartyHTTPLaneTests: the raw reader caps an unauthenticated handshake body.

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

extension FirstPartyHTTPLaneTests {

    // MARK: Raw reader body cap

    @Test("The raw reader caps an unauthenticated handshake body at 8 KiB")
    func handshakeBodyIsBoundedAtTheSocketRead() throws {
        var pair: [Int32] = [-1, -1]
        #expect(socketpair(AF_UNIX, SOCK_STREAM, 0, &pair) == 0)
        defer {
            close(pair[0])
            close(pair[1])
        }
        let declared = FirstPartyAuthProtocol.handshakeMaxBodyBytes + 1
        let head = "POST \(ServingProfile.mootx01.challengePath) HTTP/1.1\r\n"
            + "Content-Type: application/json\r\nContent-Length: \(declared)\r\n\r\n"
        var request = Data(head.utf8)
        request.append(Data(repeating: 0x41, count: declared))
        // Some Darwin socketpair configurations have a send buffer below this
        // request size. Send concurrently so the test exercises the reader's
        // cap instead of deadlocking before the reader starts.
        let writerFD = pair[0]
        let requestBytes = request
        let writer = Thread { _ = POSIXSocket.sendAll(writerFD, requestBytes) }
        writer.start()

        let raw = try #require(HTTPServer.readRawRequest(
            fd: pair[1], maxBodyBytes: 4 * 1024 * 1024
        ))
        let terminator = try #require(raw.range(of: Data("\r\n\r\n".utf8)))
        #expect(raw[terminator.upperBound...].count == FirstPartyAuthProtocol.handshakeMaxBodyBytes)
        // The partial body cannot accidentally pass the later strict grammar.
        #expect(StrictHTTPParser.parse(raw, maxBodyBytes: 4 * 1024 * 1024) == nil)
    }
}
