// HTTPRequest+Read.swift
//
// Reading one HTTP/1.1 request from a socket as an optional request.

extension HTTPRequest {

    /// Read and parse one request from socket `fd`: `readOutcome(fd:maxHeaderBytes:maxBodyBytes:)`
    /// with its refusals and closes both collapsed to nil. The body rules, the truncation
    /// semantics and the parameters (`maxHeaderBytes`, `maxBodyBytes`) are as documented
    /// there.
    ///
    /// Returns nil on a socket error, an EOF before the header terminator, a header block
    /// over `maxHeaderBytes`, a head that is not UTF-8, a CR or LF outside a CR LF pair,
    /// a request line with fewer than two parts, an obs-fold header line, a field name
    /// that is not a token, an invalid Content-Length, or a Content-Length that differs
    /// from an earlier one. A consumer that answers a malformed head with 400 calls
    /// `readOutcome`, which tells `.refused(status: 400)` apart from `.closed`.
    public static func read(
        fd: Int32,
        maxHeaderBytes: Int = 64 * 1024,
        maxBodyBytes: Int = 64 * 1024
    ) -> HTTPRequest? {
        guard case .request(let request) = readOutcome(
            fd: fd, maxHeaderBytes: maxHeaderBytes, maxBodyBytes: maxBodyBytes
        ) else { return nil }
        return request
    }
}
