import Testing
import MootDaemonProvider
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

struct SetNonBlockingCase: Sendable, CustomTestStringConvertible {
    let startsNonBlocking: Bool
    let enabled: Bool
    let expectsNonBlocking: Bool

    var testDescription: String {
        "starts \(startsNonBlocking ? "non-blocking" : "blocking"), set \(enabled)"
    }
}

@Suite("setNonBlocking")
struct SetNonBlockingTests {

    @Test("toggles O_NONBLOCK on a pipe and keeps O_APPEND", arguments: [
        SetNonBlockingCase(startsNonBlocking: false, enabled: true, expectsNonBlocking: true),
        SetNonBlockingCase(startsNonBlocking: true, enabled: false, expectsNonBlocking: false),
    ])
    func togglesOnPipe(_ row: SetNonBlockingCase) throws {
        var ends: [Int32] = [-1, -1]
        try #require(pipe(&ends) == 0)
        defer { ends.forEach { close($0) } }
        let fd = ends[1]
        let start = O_APPEND | (row.startsNonBlocking ? O_NONBLOCK : 0)
        try #require(fcntl(fd, F_SETFL, start) == 0)

        #expect(setNonBlocking(fd, row.enabled))

        let flags = fcntl(fd, F_GETFL, 0)
        #expect((flags & O_NONBLOCK != 0) == row.expectsNonBlocking)
        #expect(flags & O_APPEND != 0)
    }

    @Test("returns false for an invalid descriptor")
    func invalidDescriptor() {
        #expect(!setNonBlocking(-1, true))
        #expect(!setNonBlocking(-1, false))
    }
}
