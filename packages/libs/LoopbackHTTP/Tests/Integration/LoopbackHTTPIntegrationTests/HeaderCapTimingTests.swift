import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("C1 header cap timing: over-cap without terminator")
struct HeaderCapTimingTests {

    @Test("V1.5 more than maxHeaderBytes with no terminator is rejected without reading further")
    func overCapWithoutTerminatorRejectedWithoutReadingFurther() {
        let pair = SocketPair()
        defer { close(pair.a); close(pair.b) }
        let prefix = "GET /no-terminator HTTP/1.1\r\nX-Pad: "
        let partial = prefix + String(repeating: "p", count: 65 - prefix.utf8.count)
        #expect(partial.utf8.count == 65, "fixture must be exactly 65 bytes")
        _ = POSIXSocket.sendAll(pair.a, Data(partial.utf8))

        var timeout = timeval(tv_sec: 3, tv_usec: 0)
        let rc = setsockopt(pair.b, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size))
        #expect(rc == 0, "SO_RCVTIMEO must be set so a wrong read cannot hang the suite")

        let clock = ContinuousClock()
        let start = clock.now
        let req = HTTPRequest.read(fd: pair.b, maxHeaderBytes: 64)
        let elapsed = clock.now - start

        #expect(req == nil, "a header block over maxHeaderBytes with no terminator must be rejected")
        #expect(elapsed < .seconds(1), "the rejection must not wait for more bytes (took \(elapsed))")
    }
}
