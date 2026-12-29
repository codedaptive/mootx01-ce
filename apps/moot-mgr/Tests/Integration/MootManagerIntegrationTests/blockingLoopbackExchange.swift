// blockingLoopbackExchange.swift
//
// The blocking socket exchange behind `loopbackHTTP` (LoopbackHTTPTestClient.swift),
// run on a GCD worker so it never blocks the cooperative pool.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private enum LoopbackHTTPError: Error { case socketCreate, connect, socketOption }

/// Synchronous connect → write → read-to-EOF → parse. Runs on a GCD worker.
func blockingLoopbackExchange(port: UInt16, request: [UInt8]) throws -> LoopbackHTTPResponse {
    var addr = sockaddr_in()
    addr.sin_family = sa_family_t(AF_INET)
    addr.sin_port = port.bigEndian
    addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian  // 127.0.0.1

    // Connect with bounded retry. `makeStartedHost` can return the port a moment
    // before the accept loop is listening; a single connect() would then race
    // and fail with ECONNREFUSED. ~3s ceiling (300 × 10ms).
    var fd: Int32 = -1
    for _ in 0..<300 {
        let s = socket(AF_INET, SOCK_STREAM, 0)
        guard s >= 0 else { throw LoopbackHTTPError.socketCreate }
        let ok = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(s, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        if ok == 0 { fd = s; break }
        close(s)
        usleep(10_000)  // 10ms between attempts
    }
    guard fd >= 0 else { throw LoopbackHTTPError.connect }
    defer { close(fd) }

    // Generous receive timeout (90s): a backstop against a server that never
    // closes, NOT a tight per-request bound. The macos-26 CI runner can take
    // ~60s to deliver the first byte, so a shorter timeout would fire before the
    // response arrives. The bound still stops a truly stuck read. Locally the
    // response is immediate, so this never delays a real run.
    var tv = timeval(tv_sec: 90, tv_usec: 0)
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

    // A shed connection can be closed by the server before the request is
    // written; see `loopbackClientDisableSIGPIPE` for why this is per socket.
    guard loopbackClientDisableSIGPIPE(fd) else { throw LoopbackHTTPError.socketOption }

    // A failed write (EPIPE on a shed connection) is not an error here: the
    // read below still returns whatever the server sent before closing, such
    // as the 503 the cap test asserts on.
    _ = request.withUnsafeBytes { loopbackClientWriteAll(fd, $0) }

    var acc = [UInt8]()
    var buf = [UInt8](repeating: 0, count: 8192)
    while true {
        let n = read(fd, &buf, buf.count)
        if n <= 0 { break }  // EOF (server closed) or recv timeout
        acc.append(contentsOf: buf[0..<n])
    }

    return parseLoopbackResponse(acc)
}

/// Parse a raw HTTP/1.1 response into status line, headers, and body.
private func parseLoopbackResponse(_ bytes: [UInt8]) -> LoopbackHTTPResponse {
    // Split headers from body at the first CRLFCRLF.
    let sep: [UInt8] = [13, 10, 13, 10]
    var headerEnd = -1
    if bytes.count >= 4 {
        for i in 0...(bytes.count - 4) where Array(bytes[i..<i + 4]) == sep {
            headerEnd = i
            break
        }
    }
    let headBytes = headerEnd >= 0 ? Array(bytes[0..<headerEnd]) : bytes
    let bodyBytes = headerEnd >= 0 ? Array(bytes[(headerEnd + 4)...]) : []
    let headStr = String(bytes: headBytes, encoding: .utf8) ?? ""
    let lines = headStr.components(separatedBy: "\r\n")

    // Status line: "HTTP/1.1 200 OK" → 200.
    var status = -1
    if let first = lines.first {
        let parts = first.split(separator: " ")
        if parts.count >= 2 { status = Int(parts[1]) ?? -1 }
    }

    // Header lines: "Key: Value" → headers[key.lowercased()] = value.
    var headers: [String: String] = [:]
    for line in lines.dropFirst() {
        guard let colon = line.firstIndex(of: ":") else { continue }
        let key = line[..<colon].trimmingCharacters(in: .whitespaces).lowercased()
        let val = line[line.index(after: colon)...].trimmingCharacters(in: .whitespaces)
        headers[key] = val
    }

    let body = String(bytes: bodyBytes, encoding: .utf8) ?? ""
    return LoopbackHTTPResponse(status: status, headers: headers, body: body)
}
