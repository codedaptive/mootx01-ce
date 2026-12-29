// HTTPRequest+ReadOutcome.swift
//
// Reading and parsing one HTTP/1.1 request from a socket, as an `HTTPReadOutcome`.

import Foundation

extension HTTPRequest {

    /// Read and parse one request from socket `fd`.
    ///
    /// Reads until the header terminator (CRLF CRLF), then reads the body when
    /// Content-Length declares one, up to min(Content-Length, maxBodyBytes) bytes. A body
    /// over the cap, or cut short by EOF, is returned truncated: `body` holds the bytes
    /// read and `isBodyTruncated` is true.
    ///
    /// Returns `.closed` on a socket error, an EOF before the terminator, or a header
    /// block over `maxHeaderBytes`: the read stops without draining the head, so the
    /// consumer closes without an answer. Returns `.refused(status: 400)` on a head that
    /// is not UTF-8 or is malformed: a CR or LF that is not part of a CR LF pair (only
    /// CRLF ends a line), a request line with fewer than two parts, a header line that
    /// starts with SP or HTAB (obs-fold, RFC 9112 §5.2), a field name that is not a token
    /// (1*tchar, RFC 9110 §5.6.2), an invalid Content-Length, or a Content-Length that
    /// differs from an earlier one (see `parseHead`). The head is split and searched
    /// by Unicode scalar, so a combining mark after SP, '?' or ':' does not hide the
    /// separator. Header names fold ASCII A-Z to a-z.
    ///
    /// - Parameters:
    ///   - fd: The connected socket descriptor.
    ///   - maxHeaderBytes: Cap on the header block, CRLFCRLF terminator included. A
    ///     longer block is `.closed`. Body bytes that arrive in the same read as the
    ///     terminator are not header bytes and do not count. Per-listener
    ///     (LOOPBACKHTTP_SPEC §7): a dashboard control listener wants a small cap; an MCP
    ///     `tools/call` listener wants a large one.
    ///   - maxBodyBytes: Cap on the body, in bytes. A body longer than this is returned
    ///     truncated to this many bytes, not refused. A consumer replies 413 when
    ///     `isBodyTruncated` is true, whether the cap or EOF cut the body.
    public static func readOutcome(
        fd: Int32,
        maxHeaderBytes: Int = 64 * 1024,
        maxBodyBytes: Int = 64 * 1024
    ) -> HTTPReadOutcome {
        var buffer = Data()
        while true {
            if let range = buffer.range(of: Data("\r\n\r\n".utf8)) {
                // The cap bounds the header block, so measure up to the end of the
                // terminator. Bytes past it belong to the body, even when this read
                // delivered them alongside the headers.
                guard range.upperBound - buffer.startIndex <= maxHeaderBytes else { return .closed }
                return parse(buffer: buffer, headerEnd: range.upperBound, fd: fd, maxBodyBytes: maxBodyBytes)
            }
            // No terminator yet, so every buffered byte is header. Past the cap, the
            // block cannot fit, and the read stops without reading further.
            if buffer.count > maxHeaderBytes { return .closed }
            guard let chunk = POSIXSocket.recv(fd, max: 16 * 1024), !chunk.isEmpty else {
                return .closed
            }
            buffer.append(chunk)
        }
    }

    /// Parse the buffered header block with `parseHead`, then read the body if
    /// Content-Length declares one. Any outcome of `parseHead` other than `.request` is
    /// returned as it is.
    private static func parse(buffer: Data, headerEnd: Data.Index, fd: Int32, maxBodyBytes: Int) -> HTTPReadOutcome {
        let outcome = parseHead(buffer[buffer.startIndex..<headerEnd])
        guard case .request(let head) = outcome else { return outcome }

        // Body: read up to Content-Length bytes, capped at maxBodyBytes (bytes
        // already buffered after the header terminator count); EOF can end it early.
        // `contentLength` keeps the declared value even when the body is capped or cut
        // short, so `HTTPRequest.isBodyTruncated` can report the mismatch.
        var body = Data()
        if head.contentLength > 0 {
            body = Data(buffer[headerEnd...])
            let want = min(head.contentLength, maxBodyBytes)
            while body.count < want {
                guard let chunk = POSIXSocket.recv(fd, max: 16 * 1024), !chunk.isEmpty else { break }
                body.append(chunk)
            }
            if body.count > want { body = body.prefix(want) }
        }

        return .request(HTTPRequest(
            method: head.method,
            path: head.path,
            query: head.query,
            headers: head.headers,
            body: body,
            contentLength: head.contentLength
        ))
    }
}
