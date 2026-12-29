// gateExchange.swift
//
// The raw-socket exchange behind the request-gate vectors: it writes exactly the
// bytes a vector names, half-closes, and reads the reply to EOF.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Raw socket helper

private enum GateSocketError: Error { case socketCreate, connect }

/// Write `request` to the listener, half-close, and read the reply to EOF.
///
/// The blocking socket calls run on a GCD worker, not the cooperative pool. This
/// follows LoopbackHTTPTestClient: blocking the pool under parallel test execution
/// starves the server's own tasks.
func gateExchange(port: UInt16, request: [UInt8]) async throws -> GateReply {
    try await withCheckedThrowingContinuation { (cont: CheckedContinuation<GateReply, Error>) in
        DispatchQueue.global(qos: .userInitiated).async {
            do {
                cont.resume(returning: try blockingGateExchange(port: port, request: request))
            } catch {
                cont.resume(throwing: error)
            }
        }
    }
}

/// Synchronous connect, write, half-close, read-to-EOF, parse. Runs on a GCD worker.
private func blockingGateExchange(port: UInt16, request: [UInt8]) throws -> GateReply {
    var addr = sockaddr_in()
    addr.sin_family = sa_family_t(AF_INET)
    addr.sin_port = port.bigEndian
    addr.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian  // 127.0.0.1

    // Bounded connect retry, as in LoopbackHTTPTestClient. The port can be reported
    // a moment before the accept loop is listening, so one connect() may race it.
    var fd: Int32 = -1
    for _ in 0..<300 {
        let s = socket(AF_INET, SOCK_STREAM, 0)
        guard s >= 0 else { throw GateSocketError.socketCreate }
        let ok = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(s, sa, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        if ok == 0 { fd = s; break }
        close(s)
        usleep(10_000)  // 10 ms between attempts
    }
    guard fd >= 0 else { throw GateSocketError.connect }
    defer { close(fd) }

    #if canImport(Darwin)
    // A write into a socket the server has already closed raises SIGPIPE, which
    // would terminate the whole test process. With SO_NOSIGPIPE the write fails
    // with EPIPE instead, and the reply read still returns what the server sent.
    var noSigPipe: Int32 = 1
    setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe, socklen_t(MemoryLayout<Int32>.size))
    #endif

    // Generous receive timeout, as a backstop only. A real reply is immediate.
    var tv = timeval(tv_sec: 90, tv_usec: 0)
    setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size))

    // Headers and body go out in one sequence of writes, so the server sees the
    // whole declared request as early as the kernel allows.
    request.withUnsafeBytes { raw in
        guard var ptr = raw.baseAddress else { return }
        var remaining = raw.count
        while remaining > 0 {
            let n = write(fd, ptr, remaining)
            if n <= 0 { break }
            ptr = ptr.advanced(by: n)
            remaining -= n
        }
    }
    // Half-close the write side. A short-body vector then reaches the server as
    // EOF, so the body read ends and the truncation is reported, not timed out.
    shutdown(fd, SHUT_WR)

    var acc = [UInt8]()
    var buf = [UInt8](repeating: 0, count: 8192)
    var readErrno: Int32 = 0
    while true {
        let n = read(fd, &buf, buf.count)
        if n > 0 {
            acc.append(contentsOf: buf[0..<n])
            continue
        }
        if n < 0 { readErrno = errno }
        break  // 0 = clean EOF; < 0 = reset or receive timeout, keep what arrived
    }
    return parseGateReply(acc, readErrno: readErrno)
}

/// Split a raw reply into status, header block, and body at the first CRLFCRLF.
private func parseGateReply(_ bytes: [UInt8], readErrno: Int32) -> GateReply {
    var headerEnd = -1
    if bytes.count >= 4 {
        for i in 0...(bytes.count - 4)
        where bytes[i] == 13 && bytes[i + 1] == 10 && bytes[i + 2] == 13 && bytes[i + 3] == 10 {
            headerEnd = i
            break
        }
    }
    let headBytes = headerEnd >= 0 ? Array(bytes[0..<headerEnd]) : bytes
    let bodyBytes = headerEnd >= 0 ? Array(bytes[(headerEnd + 4)...]) : []
    let headText = String(bytes: headBytes, encoding: .utf8) ?? ""
    let lines = headText.components(separatedBy: "\r\n")

    // Status line: "HTTP/1.1 421 Misdirected Request" gives 421.
    var status = -1
    if let statusLine = lines.first {
        let parts = statusLine.split(separator: " ")
        if parts.count >= 2, let code = Int(parts[1]) { status = code }
    }
    let headerBlock = lines.dropFirst().joined(separator: "\r\n")
    return GateReply(
        status: status,
        headerBlock: headerBlock,
        body: String(bytes: bodyBytes, encoding: .utf8) ?? "",
        readErrno: readErrno
    )
}
