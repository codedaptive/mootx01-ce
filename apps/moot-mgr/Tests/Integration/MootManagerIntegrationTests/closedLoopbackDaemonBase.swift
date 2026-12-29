// closedLoopbackDaemonBase.swift
//
// The closed-port daemon base that the loopback suites pass to
// `ResidentHostConfig.daemonBase` when they expect no daemon.

import Testing
import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// A closed, OS-assigned loopback endpoint for tests that expect no daemon.
/// Bind without listening, read the assigned port, then close before returning;
/// proxy failures stay local instead of consulting the environment or live daemon.
func closedLoopbackDaemonBase() throws -> String {
    let fd = socket(AF_INET, SOCK_STREAM, 0)
    try #require(fd >= 0, "create daemon-isolation socket")
    defer { close(fd) }
    var address = sockaddr_in()
    address.sin_family = sa_family_t(AF_INET)
    address.sin_port = 0
    address.sin_addr.s_addr = inet_addr("127.0.0.1")
    let bound = withUnsafePointer(to: &address) { pointer in
        pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            bind(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
        }
    }
    try #require(bound == 0, "bind daemon-isolation socket")
    var length = socklen_t(MemoryLayout<sockaddr_in>.size)
    let named = withUnsafeMutablePointer(to: &address) { pointer in
        pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            getsockname(fd, $0, &length)
        }
    }
    try #require(named == 0, "read daemon-isolation port")
    return "http://127.0.0.1:\(UInt16(bigEndian: address.sin_port))"
}
