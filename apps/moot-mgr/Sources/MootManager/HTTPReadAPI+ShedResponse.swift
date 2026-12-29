// HTTPReadAPI+ShedResponse.swift
//
// The 503 written on the accept thread when the connection cap is reached.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPReadAPI {
    // MARK: - Shed response

    /// Write an HTTP 503 Service Unavailable response to `fd` and close it.
    /// Called on the accept thread when the connection cap is reached, before
    /// any request parsing or auth check runs. The `shutdown(.send)` after writing
    /// ensures a FIN is sent so the client sees a clean EOF and can parse the body.
    static func sendShedResponse(fd: Int32) {
        let body = Data(#"{"error":"service_unavailable","retry_after":1}"#.utf8)
        let head = "HTTP/1.1 503 Service Unavailable\r\n" +
            "Content-Type: application/json\r\n" +
            "Retry-After: 1\r\n" +
            "Content-Length: \(body.count)\r\n" +
            "Connection: close\r\n\r\n"
        let headData = Data(head.utf8)
        headData.withUnsafeBytes { _ = Darwin.write(fd, $0.baseAddress!, $0.count) }
        body.withUnsafeBytes { _ = Darwin.write(fd, $0.baseAddress!, $0.count) }
        // Graceful shutdown: send FIN so the client can read the response body
        // before the connection closes.
        Darwin.shutdown(fd, SHUT_WR)
    }
}
