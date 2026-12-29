// ListenAnyTCPBadAddressTests.swift
//
// Contract V5.2: listenAnyTCP rejects an unparseable bind address with
// SocketError.syscall("inet_pton", EINVAL). It is a unit test: listenAnyTCP opens a
// socket, then fails at inet_pton and closes it before any bind (POSIXSocket+ListenAnyTCP.swift:35-45),
// so nothing is bound, connected or given a peer. V5.1 is in the integration group
// (Tests/Integration/LoopbackHTTPIntegrationTests/ListenAnyTCPTests.swift).

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("V5 listenAnyTCP: address validation")
struct ListenAnyTCPBadAddressTests {

    @Test("V5.2 an unparseable bind address throws SocketError.syscall(inet_pton, EINVAL)")
    func rejectsUnparseableAddress() {
        #expect(throws: SocketError.syscall("inet_pton", EINVAL)) {
            _ = try POSIXSocket.listenAnyTCP(port: 0, bindAddress: "not-an-address")
        }
    }
}
