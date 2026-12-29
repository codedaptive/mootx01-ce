// ListenAnyTCPTests.swift
//
// Contract V5.1: listenAnyTCP(port:bindAddress:) binds 127.0.0.1 on an OS-assigned
// port; the test connects a client and accepts it with acceptOne. This test is in the
// integration group because it uses a real TCP listener. Port 0 lets the OS choose
// the port, avoiding a fixed-port collision between parallel runs. V5.2 is a unit test in
// Tests/LoopbackHTTPTests/ListenAnyTCPBadAddressTests.swift.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("V5 listenAnyTCP: loopback bind and accept")
struct ListenAnyTCPTests {

    @Test("V5.1 binds 127.0.0.1 on an OS-assigned port and accepts a client there")
    func bindsLoopbackAndAccepts() throws {
        let (listenFD, port) = try POSIXSocket.listenAnyTCP(port: 0, bindAddress: "127.0.0.1")
        defer { close(listenFD) }
        #expect(port != 0, "port 0 must be replaced by the bound port")

        let client = socket(AF_INET, SOCK_STREAM, 0)
        try #require(client >= 0)
        defer { close(client) }
        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = port.bigEndian
        addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
        let connectResult = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(client, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        // acceptOne blocks while no connection is pending. Calling it only after a
        // successful connect means the accept cannot hang, even if the bind is wrong.
        try #require(connectResult == 0, "a client must reach 127.0.0.1:\(port)")

        let accepted = try #require(POSIXSocket.acceptOne(listenFD))
        defer { close(accepted) }
    }
}
