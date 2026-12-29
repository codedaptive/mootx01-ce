// HTTPReadOutcome.swift
//
// What reading one request from a socket came to: `HTTPRequest.readOutcome` returns it.
// `HTTPRequest.parseHead` returns it too, for a head already read: only `.request` or
// `.refused`.

/// The outcome of reading one HTTP/1.1 request from a socket.
public enum HTTPReadOutcome: Sendable {
    /// A well-formed request. Its body may be truncated (see `HTTPRequest.isBodyTruncated`).
    case request(HTTPRequest)
    /// A complete head that is malformed: not UTF-8, a CR or LF outside a CR LF pair, a
    /// request line with fewer than two parts, a bad header line, or an invalid or
    /// differing repeated Content-Length. The consumer answers `status` and closes.
    case refused(status: Int)
    /// No head to answer: a socket error, an EOF before the header terminator, or a head
    /// over the header cap. The consumer closes without answering.
    case closed
}
