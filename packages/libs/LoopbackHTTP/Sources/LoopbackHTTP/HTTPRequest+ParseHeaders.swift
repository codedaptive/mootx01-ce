// HTTPRequest+ParseHeaders.swift
//
// The header-line rules: field names, values, obs-fold and Content-Length framing.

extension HTTPRequest {
    /// Parse the header lines up to the first empty one, by Unicode scalar. Each line
    /// splits at its first ':' scalar. A field name must be a token (1*tchar, RFC 9110
    /// §5.6.2), which refuses an empty name and SP or HTAB before the colon; a name holds
    /// only ASCII tchar, so folding A-Z to a-z is its whole case fold. Values are trimmed
    /// of SP and HTAB scalars; the last value of a name wins. Each content-length value
    /// goes through `ContentLength.parse`; repeats are accepted when their parsed lengths
    /// are equal ("5" and "005"). `contentLength` is the parsed length, 0 when absent.
    ///
    /// Throws, for the first refused line: `.obsFold` when a line starts with SP or HTAB
    /// (RFC 9112 §5.2), colon or not; `.invalidFieldName` when a field name is not a
    /// token; `.invalidContentLength` when a content-length is invalid;
    /// `.differingContentLength` when a content-length differs from an earlier one (RFC
    /// 9112 §6.3: differing lengths leave the message framing ambiguous). Any other line
    /// without a colon is skipped.
    static func parseHeaders(
        _ lines: ArraySlice<Substring>
    ) throws(HTTPHeadRefusal) -> (headers: [String: String], contentLength: Int) {
        var headers: [String: String] = [:]
        var contentLength: Int?
        for line in lines {
            if line.isEmpty { break }
            let scalars = line.unicodeScalars
            if let first = scalars.first, headerOWS.contains(first) { throw .obsFold }
            guard let colon = scalars.firstIndex(of: ":") else { continue }
            let rawName = scalars[..<colon]
            guard isFieldNameToken(rawName) else { throw .invalidFieldName }
            var value = scalars[scalars.index(after: colon)...].drop { headerOWS.contains($0) }
            while let end = value.last, headerOWS.contains(end) { value.removeLast() }
            let name = String(String.UnicodeScalarView(rawName.map(asciiLowercased)))
            if name == "content-length" {
                guard case .length(let length) = ContentLength.parse(String(value)) else {
                    throw .invalidContentLength
                }
                guard contentLength == nil || contentLength == length else { throw .differingContentLength }
                contentLength = length
            }
            headers[name] = String(value)
        }
        return (headers, contentLength ?? 0)
    }
}
