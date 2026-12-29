// ResidentPortProbe.swift
//
// TCP liveness of the resident port, shared by `status` and `install`.

import Foundation

/// One TCP liveness probe for the resident port, shared by `status` and
/// `install`. Answering proves only that something accepted a connection —
/// never identity or readiness (port liveness never elects).
public enum ResidentPortProbe {
    public static func isListening(port: Int, timeoutMs: Int = 400) -> Bool {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { return false }
        defer { close(fd) }
        var tv = timeval(tv_sec: 0, tv_usec: Int32(timeoutMs * 1000))
        setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))
        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = in_port_t(port).bigEndian
        inet_pton(AF_INET, "127.0.0.1", &addr.sin_addr)
        let rc = withUnsafePointer(to: &addr) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        return rc == 0
    }

    /// Wait up to `deadlineMs` for the port to answer, polling every 250 ms.
    /// Returns true as soon as it answers; false when the deadline passes.
    public static func waitUntilListening(port: Int, deadlineMs: Int) -> Bool {
        var waited = 0
        while waited <= deadlineMs {
            if isListening(port: port) { return true }
            usleep(250_000)
            waited += 250
        }
        return false
    }
}
