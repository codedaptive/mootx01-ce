// RouteUnionFakeDaemon+Serve.swift
//
// RouteUnionFakeDaemon's accept loop and per-connection serving: read the request
// head, record its path, write the canned response.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension RouteUnionFakeDaemon {
    func acceptLoop() {
        while currentLifecycle() == .running {
            var pending = pollfd(fd: listenFD, events: Int16(POLLIN), revents: 0)
            guard poll(&pending, 1, 100) > 0 else { continue }
            let conn = accept(listenFD, nil, nil)
            guard conn >= 0 else { continue }
            let shouldServe = lock.withLock {
                guard lifecycle == .running else { return false }
                connections.insert(conn)
                return true
            }
            guard shouldServe else { close(conn); break }
            workers.enter()
            let thread = Thread {
                defer { self.workers.leave() }
                self.serve(conn)
            }
            // Serving workers participate in the same stop() join as the listener.
            thread.qualityOfService = .userInitiated
            thread.start()
        }
        close(listenFD)
    }

    /// Serve one connection: read the request head, log its path, write the response.
    private func serve(_ fd: Int32) {
        defer {
            lock.withLock {
                connections.remove(fd)
                close(fd)
            }
        }
        #if canImport(Darwin)
        // Darwin has no MSG_NOSIGNAL. With SO_NOSIGPIPE set, a write to a closed peer
        // returns EPIPE. Without it, the write raises SIGPIPE and ends the test process.
        // That matters here: the proxy may close mid-body once it refuses a 10 MiB
        // response.
        var on: Int32 = 1
        _ = setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &on, socklen_t(MemoryLayout<Int32>.size))
        #endif
        // A client that connects and sends nothing must not pin this thread forever.
        var timeout = timeval(tv_sec: 10, tv_usec: 0)
        _ = setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size))

        let parts = readRequestLine(fd).split(separator: " ")
        let path = parts.count >= 2 ? String(parts[1]) : ""
        lock.withLock { paths.append(path) }
        writeResponse(routes[path] ?? RouteUnionDaemonResponse(status: 404), to: fd)
    }

    /// Read until the blank line that ends the request head, EOF, a read error, or a
    /// 64 KiB cap, and return the request line.
    private func readRequestLine(_ fd: Int32) -> String {
        var head = [UInt8]()
        var chunk = [UInt8](repeating: 0, count: 4096)
        while head.count < 65_536 && !Self.containsHeadEnd(head) {
            let size = chunk.count
            let n = read(fd, &chunk, size)
            if n <= 0 { break }
            head.append(contentsOf: chunk[0..<n])
        }
        return String(decoding: head, as: UTF8.self)
            .components(separatedBy: "\r\n")
            .first ?? ""
    }

    private static func containsHeadEnd(_ bytes: [UInt8]) -> Bool {
        guard bytes.count >= 4 else { return false }
        for i in 0...(bytes.count - 4)
        where bytes[i] == 13 && bytes[i + 1] == 10 && bytes[i + 2] == 13 && bytes[i + 3] == 10 {
            return true
        }
        return false
    }
}
