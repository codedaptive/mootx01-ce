import Foundation

extension PalacePayloadEnvelope {
    // MARK: - Decode

    /// One decoded drawer: the verbatim body with the envelope stripped, plus
    /// the recovered payload (nil when the content carried no envelope, e.g.
    /// a drawer written by something other than this pump).
    public struct Decoded: Sendable, Equatable {
        /// The note prose with the fenced envelope removed and trailing
        /// envelope-separator whitespace trimmed.
        public let body: String
        /// The recovered unmappable-field record, or nil when no envelope was
        /// present in the content.
        public let payload: PalaceEnvelopePayload?
    }

    /// Split stored drawer content back into its body and its recovered
    /// payload. The inverse of ``encode(body:payload:)``:
    /// `decode(encode(body, p)).body == body` and `.payload == p`.
    ///
    /// Content with no open marker decodes as `Decoded(body: content,
    /// payload: nil)` — a foreign drawer is read as plain prose, never an
    /// error.
    ///
    /// - Throws: ``DecodeError`` when an envelope is present but its version
    ///   is unsupported, it is unterminated, or its JSON is malformed.
    public static func decode(content: String) throws -> Decoded {
        guard let openRange = content.range(of: openMarkerPrefix) else {
            return Decoded(body: content, payload: nil)
        }
        // Parse the version digits immediately after the prefix up to the
        // newline that ends the open-marker line.
        let afterPrefix = content[openRange.upperBound...]
        guard let lineEnd = afterPrefix.firstIndex(of: "\n") else {
            throw DecodeError.unterminated
        }
        let versionToken = afterPrefix[afterPrefix.startIndex..<lineEnd]
            .trimmingCharacters(in: .whitespaces)
        guard let version = Int(versionToken) else {
            throw DecodeError.malformedJSON("envelope version token '\(versionToken)' is not an integer")
        }
        guard version == formatVersion else {
            throw DecodeError.unsupportedVersion(version)
        }
        // The JSON runs from just after the open-marker line to just before
        // the close marker.
        let jsonStart = afterPrefix.index(after: lineEnd)
        guard let closeRange = content.range(of: closeMarker, range: jsonStart..<content.endIndex) else {
            throw DecodeError.unterminated
        }
        let jsonSlice = content[jsonStart..<closeRange.lowerBound]
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let payload: PalaceEnvelopePayload
        do {
            payload = try JSONDecoder().decode(
                PalaceEnvelopePayload.self,
                from: Data(jsonSlice.utf8))
        } catch {
            throw DecodeError.malformedJSON(String(describing: error))
        }
        // Body is everything before the open marker, trimmed of the blank
        // separator line(s) encode inserted.
        let body = String(content[content.startIndex..<openRange.lowerBound])
            .trimmingCharacters(in: .whitespacesAndNewlines)
        return Decoded(body: body, payload: payload)
    }
}
