// POSIXSocket+ListenLoopbackTCP.swift
//
// The loopback-pinned TCP listener.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension POSIXSocket {

    /// Bind a TCP listening socket to 127.0.0.1:port and start listening.
    ///
    /// SECURITY: the bind address is hard-pinned to `INADDR_LOOPBACK`
    /// (127.0.0.1) — never `INADDR_ANY` / 0.0.0.0. The kernel therefore accepts
    /// connections only on the loopback interface (see LOOPBACKHTTP_SPEC §4).
    ///
    /// - Parameter port: Requested port; 0 lets the OS assign one.
    /// - Returns: `(fd, boundPort)` — the listening descriptor and the actual port.
    /// - Throws: `SocketError` on any syscall failure.
    public static func listenLoopbackTCP(port: UInt16) throws -> (fd: Int32, port: UInt16) {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw SocketError.syscall("socket", errno) }

        var one: Int32 = 1
        setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &one, socklen_t(MemoryLayout<Int32>.size))

        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = port.bigEndian
        // 127.0.0.1 in network byte order. Loopback only — never INADDR_ANY.
        addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian

        let bindResult = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                bind(fd, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        guard bindResult == 0 else {
            let e = errno; close(fd); throw SocketError.syscall("bind", e)
        }
        guard listen(fd, 16) == 0 else {
            let e = errno; close(fd); throw SocketError.syscall("listen", e)
        }

        // Read back the actual port (relevant when port 0 was requested).
        var bound = sockaddr_in()
        var len = socklen_t(MemoryLayout<sockaddr_in>.size)
        _ = withUnsafeMutablePointer(to: &bound) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                getsockname(fd, sa, &len)
            }
        }
        let actualPort = UInt16(bigEndian: bound.sin_port)
        return (fd, actualPort)
    }
}
