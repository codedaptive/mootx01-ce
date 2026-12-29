import Foundation
import AriaMCPWire

/// The final v2 MCP projection.  Typed operation services provide `data` and
/// compact text directly; this boundary never reparses a legacy runner result.
public enum AriaV2Envelope {
    public static let surfaceVersion = "v2"
    public static let compactTextScalarLimit = 512

    /// Caps by Unicode scalar values, rather than UTF-8 bytes or grapheme
    /// clusters, as frozen by the v2 contract.
    public static func compactText(_ text: String) -> String {
        guard text.unicodeScalars.count > compactTextScalarLimit else { return text }
        let scalars = text.unicodeScalars.prefix(compactTextScalarLimit)
        let bytes = scalars.flatMap { Array($0.utf8) }
        return String(decoding: bytes, as: UTF8.self)
    }

    /// Scalars of leading context kept before the matched passage in
    /// `matchingExcerpt`, so the reader sees the sentence the match sits in.
    public static let excerptLeadScalars = 128
}
