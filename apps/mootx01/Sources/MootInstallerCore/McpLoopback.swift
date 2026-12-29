// McpLoopback.swift
//
// One-shot MCP-over-stdio: loopback daemon liveness probing. Overview: McpOneShot.swift.

import Foundation

/// Loopback daemon liveness probing, shared by `query` and `botlink`
/// (one probe implementation, two command-layer callers).
public enum McpLoopback {

    /// TCP probe: is the daemon listening on `port`? The 250 ms timeout is
    /// long enough for a live local listener, short enough that a one-shot
    /// invocation with the daemon down falls through to the serve subprocess
    /// without a noticeable stall.
    ///
    /// - Parameter port: the loopback port to probe. Out-of-range values
    ///   return `false` rather than trapping — see below.
    /// - Returns: `true` when a TCP connection completes within 250 ms.
    public static func daemonAlive(port: Int) -> Bool {
        // Range check BEFORE the UInt16 narrowing below. `UInt16(port)` is an
        // unguarded narrowing that traps for anything outside 0…65535.
        // `validateLoopbackHTTP` rejects bad `--http` ports with a clean exit 64;
        // this check is defense in depth and also covers the resolved default
        // port path, which never passes through that guard (a corrupt port file
        // would otherwise reach the same trap).
        // No listener can exist on port 0, so false is the honest answer.
        guard port >= 1, port <= 65535 else { return false }

        let sock = socket(AF_INET, SOCK_STREAM, 0)
        guard sock >= 0 else { return false }
        defer { close(sock) }

        // Non-blocking connect with poll for 250 ms.
        let flags = fcntl(sock, F_GETFL, 0)
        _ = fcntl(sock, F_SETFL, flags | O_NONBLOCK)

        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = UInt16(port).bigEndian
        addr.sin_addr.s_addr = 0x0100007F // 127.0.0.1 as little-endian host-byte-order (0x7F000001 in big-endian/network order)

        let connectResult = withUnsafePointer(to: &addr) { ptr in
            ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                connect(sock, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }

        if connectResult == 0 { return true }
        guard errno == EINPROGRESS else { return false }

        var pfd = pollfd(fd: sock, events: Int16(POLLOUT), revents: 0)
        let ready = poll(&pfd, 1, 250) // 250 ms
        guard ready > 0 else { return false }

        // Confirm the connection completed without error.
        var sockErr: Int32 = 0
        var len = socklen_t(MemoryLayout<Int32>.size)
        getsockopt(sock, SOL_SOCKET, SO_ERROR, &sockErr, &len)
        return sockErr == 0
    }
}
