// HTTPRequest+ParseHeadThrowing.swift
//
// Parsing one HTTP/1.1 request head, already read, into an `HTTPRequest`, or throwing the
// `HTTPHeadRefusal` that names why it is refused.

import Foundation

extension HTTPRequest {

    /// Parse a request head: the bytes through the CRLF CRLF that ends it. `head` may be
    /// any `Data`, a slice with a non-zero `startIndex` included.
    ///
    /// The request line splits at each SP scalar (empty pieces dropped) and its target at
    /// the first '?' scalar; the header lines go through `parseHeaders`. Returns the request
    /// with `body` empty and `contentLength` the declared Content-Length (0 when absent).
    /// The body is not read: a returned request with `contentLength > 0` has
    /// `isBodyTruncated` true, and the caller attaches the body it reads.
    ///
    /// Throws the first refusal, checked in this order: `.missingTerminator` when `head`
    /// does not end in CR LF CR LF; `.notUTF8`; the reason `bareLineBreak(in:partial:)`
    /// gives for the complete head; `.shortRequestLine` when the request line has fewer
    /// than two parts; then the reason `parseHeaders` throws for the first refused header
    /// line.
    public static func parseHeadThrowing(_ head: Data) throws(HTTPHeadRefusal) -> HTTPRequest {
        guard head.suffix(4).elementsEqual("\r\n\r\n".utf8) else { throw .missingTerminator }
        guard let headerText = String(data: head, encoding: .utf8) else { throw .notUTF8 }
        if let refusal = bareLineBreak(in: head, partial: false) { throw refusal }
        // Every LF now ends a CR LF pair, so each piece before the final LF is one line
        // followed by its CR.
        let lines = headerText.unicodeScalars.split(separator: "\n", omittingEmptySubsequences: false)
            .dropLast().map { Substring($0.dropLast()) }
        let parts = lines[0].unicodeScalars.split(separator: " ")
        guard parts.count >= 2 else { throw .shortRequestLine }
        let target = parts[1]
        let (path, query): (String, String) = {
            if let q = target.firstIndex(of: "?") {
                return (String(target[..<q]), String(target[target.index(after: q)...]))
            }
            return (String(target), "")
        }()

        let (headers, contentLength) = try parseHeaders(lines.dropFirst())

        return HTTPRequest(
            method: String(parts[0]),
            path: path,
            query: query,
            headers: headers,
            body: Data(),
            contentLength: contentLength
        )
    }
}
