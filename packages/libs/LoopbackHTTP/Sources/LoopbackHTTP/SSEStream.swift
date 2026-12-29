// SSEStream.swift
//
// The Server-Sent-Events stream primitive.
//
// SSE is a consumer-driven `SSEStream`: this type owns the `text/event-stream`
// framing, and the consumer owns the stream source and the connection lifetime.

import Foundation

/// A Server-Sent-Events stream over a connected socket fd. This type owns the SSE
/// wire framing: the `text/event-stream` response head (`writeHead()`), `data:`
/// events (`send(_:)`), and `:` comment blocks (`sendComment(_:)`). A payload is
/// split into lines on CRLF, LF or CR (CRLF counts as one break), and each line
/// becomes its own field. The CONSUMER owns everything else: the stream's source,
/// its cadence, its lifetime, and closing the fd when done.
public struct SSEStream: Sendable {
    public let fd: Int32

    public init(fd: Int32) {
        self.fd = fd
    }

    /// Write the SSE response head. Call once, before any frame. Returns false if
    /// the peer is already gone (the caller should close and stop).
    @discardableResult
    public func writeHead() -> Bool {
        POSIXSocket.sendAll(fd, Self.responseHead)
    }

    /// Send one SSE event carrying `payload`: one `data:` line per line of `payload`,
    /// then a blank line that ends the event. Returns false if the write failed (peer
    /// hung up); the caller should stop the stream.
    @discardableResult
    public func send(_ payload: String) -> Bool {
        writeLines(payload, prefix: "data: ")
    }

    /// Send one SSE comment block: one `: ` line per line of `text`, then a blank line
    /// that ends the block. Clients do not dispatch comment lines as events. Returns
    /// false if the write failed (peer hung up); the caller should stop the stream.
    @discardableResult
    public func sendComment(_ text: String) -> Bool {
        writeLines(text, prefix: ": ")
    }

    /// Frame `text` as one `prefix` line per segment, then a blank line, and write the
    /// block to the socket.
    private func writeLines(_ text: String, prefix: String) -> Bool {
        var block = ""
        for line in Self.splitLines(text) {
            block += prefix + line + "\n"
        }
        block += "\n"
        return POSIXSocket.sendAll(fd, Data(block.utf8))
    }

    /// Split `text` on CRLF, LF and CR. CRLF is one break. Other Unicode separators
    /// (U+2028 among them) are not breaks, so `Character.isNewline` is not used here.
    /// The scan runs on UTF-8 bytes: 0x0A and 0x0D never occur inside a multi-byte
    /// sequence, so every segment is valid UTF-8. Empty segments are kept, so a
    /// trailing break yields a final empty segment.
    private static func splitLines(_ text: String) -> [String] {
        let bytes = Array(text.utf8)
        var lines: [String] = []
        var start = 0
        var i = 0
        while i < bytes.count {
            let b = bytes[i]
            guard b == 0x0A || b == 0x0D else {
                i += 1
                continue
            }
            lines.append(String(decoding: bytes[start..<i], as: UTF8.self))
            // A CR immediately followed by LF is one break, so both bytes are consumed.
            if b == 0x0D, i + 1 < bytes.count, bytes[i + 1] == 0x0A { i += 1 }
            i += 1
            start = i
        }
        lines.append(String(decoding: bytes[start...], as: UTF8.self))
        return lines
    }

    /// The fixed SSE response head, written once by `writeHead()`.
    static let responseHead = Data(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n".utf8
    )
}
