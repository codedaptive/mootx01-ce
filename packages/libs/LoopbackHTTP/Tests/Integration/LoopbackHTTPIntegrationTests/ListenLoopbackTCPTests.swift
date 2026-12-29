// ListenLoopbackTCPTests.swift
//
// SPEC §4, I-1: listenLoopbackTCP binds to 127.0.0.1 and accepts loopback clients.
// Integration: binds a real TCP listener on 127.0.0.1 and connects a client to it.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("Loopback TCP listener")
struct ListenLoopbackTCPTests {
    @Test("port zero binds 127.0.0.1 at the returned port and accepts a client")
    func bindsLoopbackAddressAndAccepts() throws {
        let (listenFD, port) = try POSIXSocket.listenLoopbackTCP(port: 0)
        defer { close(listenFD) }
        #expect(port != 0)
        var bound = sockaddr_in()
        var length = socklen_t(MemoryLayout<sockaddr_in>.size)
        let nameResult = withUnsafeMutablePointer(to: &bound) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                getsockname(listenFD, sa, &length)
            }
        }
        try #require(nameResult == 0)
        #expect(bound.sin_addr.s_addr == UInt32(0x7F00_0001).bigEndian)
        #expect(UInt16(bigEndian: bound.sin_port) == port)

        let client = socket(AF_INET, SOCK_STREAM, 0)
        try #require(client >= 0)
        defer { close(client) }
        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = port.bigEndian
        addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
        let result = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(client, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        try #require(result == 0)
        let accepted = try #require(POSIXSocket.acceptOne(listenFD))
        defer { close(accepted) }
    }
}
