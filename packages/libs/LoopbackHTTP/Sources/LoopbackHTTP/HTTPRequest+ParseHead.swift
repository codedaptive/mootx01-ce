// HTTPRequest+ParseHead.swift
//
// Parsing one HTTP/1.1 request head, already read, as an `HTTPReadOutcome`.

import Foundation

extension HTTPRequest {

    /// Parse a request head with `parseHeadThrowing`, giving every refusal as
    /// `.refused(status: 400)`. `readOutcome` parses each head it reads within
    /// `maxHeaderBytes` with this same function.
    ///
    /// Returns `.request` with the parsed request, or `.refused(status: 400)` for any
    /// `HTTPHeadRefusal`: no CR LF CR LF terminator, not UTF-8, a bare CR or LF, a short
    /// request line, obs-fold, a field name that is not a token, or an invalid or
    /// differing Content-Length. It never returns `.closed`.
    public static func parseHead(_ head: Data) -> HTTPReadOutcome {
        do {
            return .request(try parseHeadThrowing(head))
        } catch {
            return .refused(status: 400)
        }
    }
}
