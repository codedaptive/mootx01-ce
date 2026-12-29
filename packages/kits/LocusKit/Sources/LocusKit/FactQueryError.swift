import Foundation

public enum FactQueryError: Error, Sendable, Equatable {
    case invalidQuery(String)
    case invalidCursor
    case cursorExpired
    /// A `kg_fact_canonical_values` row holding snake_case payload keys is
    /// converted by `mootx01 upgrade`. The message is fixed text: it carries no
    /// stored value, since fact ids can come from a synced peer.
    case canonicalPayloadNeedsUpgrade(String)

    /// The error thrown for a canonical row that still holds snake_case keys.
    public static let unconvertedCanonicalPayload = FactQueryError.canonicalPayloadNeedsUpgrade(
        "a canonical fact value is stored in the retired Rust payload format; run `mootx01 upgrade` to convert it")
}
