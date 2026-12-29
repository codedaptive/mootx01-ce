// StrictHTTPParser.swift
import Foundation
import LoopbackHTTP

/// A strict HTTP/1.1 request parser for the first-party lane.
///
/// Strict means: no obsolete line folding, no bare CR or LF as a line ending, no
/// non-ASCII in the start line or field names, exactly one SP between start-line
/// tokens, and a `Content-Length` that must be canonical decimal and must match
/// the body actually read. Anything it cannot represent exactly is refused
/// rather than normalized — on this lane an ambiguous request is a refused
/// request.
public enum StrictHTTPParser {

    /// Parse a complete request from `bytes`.
    ///
    /// - Parameters:
    ///   - bytes: The full request: start line, headers, CRLFCRLF, body.
    ///   - maxBodyBytes: Refuse a `Content-Length` above this.
    /// - Returns: The parsed request, or `nil` when the grammar is violated.
    public static func parse(_ bytes: Data, maxBodyBytes: Int) -> StrictHTTPRequest? {
        let terminator = Data([0x0D, 0x0A, 0x0D, 0x0A])
        guard let headerEnd = bytes.range(of: terminator) else { return nil }
        let headerBlock = bytes[bytes.startIndex..<headerEnd.lowerBound]
        let body = Data(bytes[headerEnd.upperBound...])

        // Field names and the start line must be ASCII. A non-ASCII byte here
        // has no legal meaning and is refused rather than decoded leniently.
        guard let headerText = String(data: headerBlock, encoding: .utf8),
              headerText.allSatisfy({ $0.isASCII }) else { return nil }

        // Split on CRLF only. A bare LF is not a line ending in HTTP/1.1, and
        // accepting one is how two parsers come to disagree about where a
        // header ends. After the split, any CR or LF remaining INSIDE a line
        // is by construction a bare one (every CRLF pair was consumed by the
        // split), so its presence anywhere — start line or header field —
        // refuses the whole request rather than letting a lenient downstream
        // parser see a line break this parser did not.
        let lines = headerText.components(separatedBy: "\r\n")
        guard lines.allSatisfy({ !$0.contains("\n") && !$0.contains("\r") }) else { return nil }
        guard let startLine = lines.first, !startLine.isEmpty else { return nil }

        // Exactly three tokens separated by exactly one space each.
        let startTokens = startLine.split(separator: " ", omittingEmptySubsequences: false)
        guard startTokens.count == 3 else { return nil }
        let method = String(startTokens[0])
        let target = String(startTokens[1])
        let version = String(startTokens[2])
        guard !method.isEmpty, !target.isEmpty else { return nil }
        guard version == "HTTP/1.1" || version == "HTTP/1.0" else { return nil }

        var fields: [StrictHeaderField] = []
        for line in lines.dropFirst() {
            if line.isEmpty { continue }
            // Obsolete line folding: a continuation line begins with SP or HTAB.
            // RFC 9110 removed it; accepting it lets a folded header mean two
            // different things to two parsers.
            guard let first = line.first, first != " ", first != "\t" else { return nil }
            guard let colon = line.firstIndex(of: ":") else { return nil }
            let rawName = String(line[line.startIndex..<colon])
            // No whitespace is permitted between the field name and the colon.
            guard HTTPRequest.isFieldNameToken(rawName.unicodeScalars) else { return nil }
            // Strip exactly the OWS the grammar allows, SP and HTAB
            // (`HTTPRequest.headerOWS`), and nothing else.
            let rawValue = String(line[line.index(after: colon)...])
            let value = rawValue.trimmingCharacters(in: HTTPRequest.headerOWS)
            fields.append(StrictHeaderField(name: rawName.lowercased(), value: value))
        }

        // Content-Length must be canonical, present at most once, and must
        // describe the body exactly. A mismatch is the classic smuggling
        // primitive, so it is refused rather than truncated or padded.
        let lengths = fields.filter { $0.name == "content-length" }
        if lengths.count > 1 { return nil }
        if let raw = lengths.first?.value {
            guard raw.allSatisfy({ $0.isASCII && $0.isNumber }), !raw.isEmpty else { return nil }
            if raw.count > 1 && raw.first == "0" { return nil }
            guard let declared = Int(raw), declared <= maxBodyBytes else { return nil }
            guard declared == body.count else { return nil }
        } else if !body.isEmpty {
            return nil
        }

        // Transfer-Encoding is not supported on this lane. Accepting it
        // alongside Content-Length is the other half of request smuggling.
        guard !fields.contains(where: { $0.name == "transfer-encoding" }) else { return nil }

        return StrictHTTPRequest(method: method, requestTarget: target, headers: fields, body: body)
    }
}
