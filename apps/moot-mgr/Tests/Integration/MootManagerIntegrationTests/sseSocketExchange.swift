// sseSocketExchange.swift
//
// The blocking socket exchange behind readSSEFrame (SSETestClient.swift). It runs on
// the reader's dedicated GCD queue, never on Swift's cooperative pool.

import Dispatch
import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Polls a nonblocking descriptor, recomputing the same budget after EINTR.
private func sseWait(_ fd: Int32, events: Int16, deadline: UInt64) throws {
    while true {
        let now = DispatchTime.now().uptimeNanoseconds
        guard now < deadline else { throw SSERawReadError.deadlineExceeded(deadline: deadline, thrownAt: now) }
        let left = deadline - now
        // Round up without adding to the potentially large nanosecond count.
        let milliseconds = left / 1_000_000 + (left % 1_000_000 == 0 ? 0 : 1)
        var item = pollfd(fd: fd, events: events, revents: 0)
        let ready = poll(&item, 1, Int32(min(milliseconds, UInt64(Int32.max))))
        if ready > 0 {
            guard item.revents & Int16(POLLNVAL) == 0 else { throw SSERawReadError.socketFailed }
            return // HUP/ERR are consumed by the following socket operation.
        }
        if ready == 0 { continue }
        if errno != EINTR { throw SSERawReadError.socketFailed }
    }
}

/// Executes and probes the actual socket worker, never the async caller's context.
func sseSocketExchange(port: UInt16, deadline: UInt64) throws -> SSERawReadResult {
    let context: SSERawReadExecutionContext =
        DispatchQueue.getSpecific(key: sseReaderQueueKey) != nil ? .dispatchWorker : .other
    let fd = socket(AF_INET, SOCK_STREAM, 0)
    guard fd >= 0 else { throw SSERawReadError.socketFailed }
    defer { close(fd) }
    let flags = fcntl(fd, F_GETFL, 0)
    guard flags >= 0, fcntl(fd, F_SETFL, flags | O_NONBLOCK) == 0 else {
        throw SSERawReadError.socketFailed
    }
    #if !canImport(Glibc)
    var noSignal: Int32 = 1
    guard setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &noSignal, socklen_t(MemoryLayout<Int32>.size)) == 0 else {
        throw SSERawReadError.socketFailed
    }
    #endif
    let now = DispatchTime.now().uptimeNanoseconds
    guard now < deadline else { throw SSERawReadError.deadlineExceeded(deadline: deadline, thrownAt: now) }
    var address = sockaddr_in()
    address.sin_family = sa_family_t(AF_INET)
    address.sin_port = port.bigEndian
    address.sin_addr.s_addr = UInt32(0x7F00_0001).bigEndian
    let connected = withUnsafePointer(to: &address) { pointer in
        pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
        }
    }
    if connected != 0 {
        guard errno == EINPROGRESS || errno == EINTR else { throw SSERawReadError.connectFailed }
        try sseWait(fd, events: Int16(POLLOUT), deadline: deadline)
        var error: Int32 = 0
        var length = socklen_t(MemoryLayout<Int32>.size)
        guard getsockopt(fd, SOL_SOCKET, SO_ERROR, &error, &length) == 0, error == 0 else {
            throw SSERawReadError.connectFailed
        }
    }
    let request = Array("GET /api/events?stream=1 HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: text/event-stream\r\n\r\n".utf8)
    try request.withUnsafeBytes { raw in
        guard let base = raw.baseAddress else { throw SSERawReadError.socketFailed }
        var offset = 0
        while offset < raw.count {
            try sseWait(fd, events: Int16(POLLOUT), deadline: deadline)
            let n = send(fd, base + offset, raw.count - offset, sseFixtureSendFlags)
            if n < 0 && (errno == EINTR || errno == EAGAIN || errno == EWOULDBLOCK) { continue }
            guard n > 0 else { throw SSERawReadError.socketFailed }
            offset += n
        }
    }
    var received = Data()
    var scratch = [UInt8](repeating: 0, count: 4096)
    let headEnd = Data("\r\n\r\n".utf8)
    while true {
        try sseWait(fd, events: Int16(POLLIN), deadline: deadline)
        let n = read(fd, &scratch, scratch.count)
        if n < 0 && (errno == EINTR || errno == EAGAIN || errno == EWOULDBLOCK) { continue }
        guard n >= 0 else { throw SSERawReadError.socketFailed }
        guard n > 0 else { throw SSERawReadError.peerClosedBeforeFrame }
        guard received.count <= 65_536 - n else { throw SSERawReadError.socketFailed }
        received.append(contentsOf: scratch.prefix(n))
        guard let head = received.range(of: headEnd) else { continue }
        let body = received[head.upperBound...]
        // Parse bytes, not per-read strings: UTF-8 scalars and delimiters may split.
        let endings = [Data("\n\n".utf8), Data("\r\n\r\n".utf8)]
        let frames = endings.compactMap { body.range(of: $0) }
        guard let frame = frames.min(by: { $0.lowerBound < $1.lowerBound }) else { continue }
        let payload = body[..<frame.lowerBound]
        // This test reader targets the host's data-first stream, not a general
        // EventSource client: a comment/heartbeat first is a fixture mismatch.
        guard payload.starts(with: Data("data:".utf8)) || payload.range(of: Data("\ndata:".utf8)) != nil else {
            throw SSERawReadError.socketFailed
        }
        let now = DispatchTime.now().uptimeNanoseconds
        guard now < deadline else { throw SSERawReadError.deadlineExceeded(deadline: deadline, thrownAt: now) }
        guard let text = String(data: received[..<frame.upperBound], encoding: .utf8) else {
            throw SSERawReadError.socketFailed
        }
        return SSERawReadResult(text: text, executionContext: context)
    }
}

#if canImport(Glibc)
/// A peer that closed must produce EPIPE, not a SIGPIPE that ends the test process.
private let sseFixtureSendFlags = Int32(MSG_NOSIGNAL)
#else
/// Darwin has no per-call flag, so SO_NOSIGPIPE is set on the reader descriptor.
private let sseFixtureSendFlags: Int32 = 0
#endif
