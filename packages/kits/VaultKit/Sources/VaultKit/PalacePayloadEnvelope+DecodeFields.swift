import Foundation

extension PalacePayloadEnvelope {
    /// One decoded four-noun envelope: the body with the envelope stripped
    /// and surrounding whitespace trimmed, plus the recovered field map
    /// (empty when the content carried no envelope).
    public struct DecodedFields: Sendable, Equatable {
        /// The native text with the fenced envelope removed and surrounding
        /// whitespace trimmed.
        public let body: String
        /// The recovered per-noun envelope-field map (empty when no envelope
        /// was present).
        public let fields: [String: PalaceJSONValue]
    }

    /// Split a stored four-noun string back into its body and recovered field
    /// map. The inverse of ``encodeFields(body:fields:)``. Content with no open
    /// marker decodes as `DecodedFields(body: content, fields: [:])` — a
    /// foreign value is read as plain text, never an error.
    ///
    /// - Throws: ``DecodeError`` when an envelope is present but its version is
    ///   unsupported, it is unterminated, or its JSON is malformed.
    public static func decodeFields(content: String) throws -> DecodedFields {
        guard let openRange = content.range(of: openMarkerPrefix) else {
            return DecodedFields(body: content, fields: [:])
        }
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
        let jsonStart = afterPrefix.index(after: lineEnd)
        guard let closeRange = content.range(of: closeMarker, range: jsonStart..<content.endIndex) else {
            throw DecodeError.unterminated
        }
        let jsonSlice = content[jsonStart..<closeRange.lowerBound]
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let fields: [String: PalaceJSONValue]
        do {
            fields = try JSONDecoder().decode(
                [String: PalaceJSONValue].self,
                from: Data(jsonSlice.utf8))
        } catch {
            throw DecodeError.malformedJSON(String(describing: error))
        }
        let body = String(content[content.startIndex..<openRange.lowerBound])
            .trimmingCharacters(in: .whitespacesAndNewlines)
        return DecodedFields(body: body, fields: fields)
    }
}
