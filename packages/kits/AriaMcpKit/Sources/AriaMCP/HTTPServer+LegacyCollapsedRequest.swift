// The public lane's request parser: LoopbackHTTP's `HTTPRequest.parseHead` over bytes
// already in hand, kept apart from `HTTPServer.swift`.

import Foundation
import LoopbackHTTP

extension HTTPServer {
    /// Parse raw bytes the way `LoopbackHTTP.HTTPRequest.read` parses a request, for
    /// the public lane.
    ///
    /// The public lane must behave the same whether or not a first-party
    /// authenticator is configured, so the head (the bytes through the first CRLF CRLF;
    /// nil when there is none) is read with `HTTPRequest.parseHead`, the same parse
    /// `HTTPRequest.read` and `readOutcome` use.
    /// It returns nil wherever `parseHead` refuses (LOOPBACKHTTP_SPEC §7, "Parsing rules"):
    ///
    /// - the head is not UTF-8;
    /// - a CR or LF stands outside a CR LF pair;
    /// - the request line has fewer than two SP-separated pieces;
    /// - a header line is an obs-fold (starts with SP or HTAB), or its name is empty or
    ///   not an RFC 9110 token (SP or HTAB before the colon included);
    /// - a `Content-Length` is not 1*DIGIT within Int, or differs from an earlier one
    ///   (equal repeats such as "5" and "005" pass).
    ///
    /// The body is kept only when the length is above 0, cut to the length and to
    /// `maxBodyBytes`; `contentLength` is the declared length, 0 when absent.
    ///
    /// It keeps the laxities `parseHead` has:
    ///
    /// - duplicate fields other than `Content-Length` collapse last-wins;
    /// - a header line without a colon is skipped;
    /// - a `Content-Length` above the cap truncates the body, it does not refuse;
    /// - `Transfer-Encoding` is ignored;
    /// - extra spaces in the request line are tolerated.
    ///
    /// Routing the public lane through `StrictHTTPParser` instead, which refuses all of
    /// those laxities but the first (it keeps repeated fields), would turn working
    /// third-party requests into 400s the moment the first-party lane was configured.
    static func legacyCollapsedRequest(_ raw: Data, maxBodyBytes: Int) -> HTTPRequest? {
        guard let headerEnd = raw.range(of: Data([0x0D, 0x0A, 0x0D, 0x0A])) else { return nil }
        switch HTTPRequest.parseHead(raw[raw.startIndex..<headerEnd.upperBound]) {
        case .request(let head):
            let body = head.contentLength > 0
                ? Data(raw[headerEnd.upperBound...].prefix(min(head.contentLength, maxBodyBytes)))
                : Data()
            return HTTPRequest(
                method: head.method, path: head.path, query: head.query, headers: head.headers,
                body: body, contentLength: head.contentLength
            )
        case .refused, .closed:
            return nil
        }
    }
}
