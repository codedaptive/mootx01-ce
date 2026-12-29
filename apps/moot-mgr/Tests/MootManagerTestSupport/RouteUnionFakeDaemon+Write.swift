// RouteUnionFakeDaemon+Write.swift
//
// How RouteUnionFakeDaemon writes a canned response: status line, headers and body,
// or the R-190 trickle schedule.

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

#if canImport(Glibc)
/// Linux has no SO_NOSIGPIPE, so each send carries MSG_NOSIGNAL instead.
private let fakeDaemonSendFlags = Int32(MSG_NOSIGNAL)
#else
/// Darwin sets SO_NOSIGPIPE on each accepted socket instead, so send needs no flags.
private let fakeDaemonSendFlags: Int32 = 0
#endif

extension RouteUnionFakeDaemon {
    /// Write the status line, headers, and body. Write errors are ignored on purpose:
    /// a proxy that refuses the response may close early, and the test asserts on the
    /// proxy's answer, not on this side of the socket.
    func writeResponse(_ response: RouteUnionDaemonResponse, to fd: Int32) {
        if let trickle = response.trickle {
            writeTrickle(trickle, to: fd)
            return
        }
        var head = "HTTP/1.1 \(response.status) \(Self.reasonPhrase(response.status))\r\n"
        switch response.framing {
        case .contentLength:
            head += "Content-Length: \(response.body.count)\r\n"
        case .closeDelimited:
            break
        }
        head += "Connection: close\r\n"
        for (name, value) in response.headers.sorted(by: { $0.key < $1.key }) {
            head += "\(name): \(value)\r\n"
        }
        head += "\r\n"
        Array(head.utf8).withUnsafeBytes { Self.writeAll($0, to: fd) }
        response.body.withUnsafeBytes { Self.writeAll($0, to: fd) }
    }

    /// R-190 wire schedule shared with Rust. Peer closure is expected on refusal.
    private func writeTrickle(_ trickle: RouteUnionTrickle, to fd: Int32) {
        func sendText(_ text: String) -> Bool {
            Array(text.utf8).withUnsafeBytes { Self.writeAll($0, to: fd) }
        }
        let initial = trickle == .headers
            ? "HTTP/1.1 200 OK\r\n"
            : "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n"
        guard sendText(initial) else { return }
        for index in 0..<12 {
            Thread.sleep(forTimeInterval: 0.4)
            guard currentLifecycle() == .running else { return }
            let chunk = trickle == .headers
                ? "X-Trickle: \(index)\r\n"
                : String(UnicodeScalar(97 + index)!)
            guard sendText(chunk) else { return }
        }
        if trickle == .headers {
            _ = sendText("Connection: close\r\n\r\nok")
        }
    }

    /// Send every byte, looping over short writes. Stops quietly on error or peer close.
    @discardableResult
    private static func writeAll(_ bytes: UnsafeRawBufferPointer, to fd: Int32) -> Bool {
        guard var ptr = bytes.baseAddress else { return true }
        var remaining = bytes.count
        while remaining > 0 {
            let n = send(fd, ptr, remaining, fakeDaemonSendFlags)
            if n < 0 && errno == EINTR { continue }
            if n <= 0 { return false }
            ptr = ptr.advanced(by: n)
            remaining -= n
        }
        return true
    }

    private static func reasonPhrase(_ status: Int) -> String {
        switch status {
        case 200: "OK"
        case 302: "Found"
        case 404: "Not Found"
        case 500: "Internal Server Error"
        default: "Status"
        }
    }
}
