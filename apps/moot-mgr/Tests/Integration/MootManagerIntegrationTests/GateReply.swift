// GateReply.swift
//
// One reply read off the raw socket by gateExchange (gateExchange.swift).

import Foundation

/// One reply read off the raw socket.
struct GateReply: Sendable {
    /// Status code from the status line. -1 when no status line arrived.
    let status: Int
    /// Header lines as received, CRLF-joined, status line excluded.
    let headerBlock: String
    /// Body bytes as UTF-8 text.
    let body: String
    /// errno of the read that ended the reply. 0 is a clean EOF. ECONNRESET means
    /// the server closed with request bytes unread. EAGAIN means SO_RCVTIMEO fired.
    let readErrno: Int32

    /// True when the reply carries a header named `name` (case-insensitive).
    func hasHeader(_ name: String) -> Bool {
        let prefix = name.lowercased() + ":"
        return headerBlock.components(separatedBy: "\r\n")
            .contains { $0.lowercased().hasPrefix(prefix) }
    }
}
