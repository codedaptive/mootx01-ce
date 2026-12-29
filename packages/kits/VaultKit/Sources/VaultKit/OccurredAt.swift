import Foundation

// OccurredAt, the ISO8601 instant a note's content occurred in the world.
// MARK: - OccurredAt

/// An ISO8601 instant marking when a note's content *occurred* or was
/// authored in the world — distinct from substrate capture time.
///
/// Serialized as the ISO8601 string itself (not a `Date`) so the JSON
/// boundary is language-neutral. The string format is the substrate's
/// canonical timestamp text, `YYYY-MM-DDTHH:MM:SS.fffZ` (PersistenceKit
/// `ISO8601`), so the same instant round-trips through the substrate's
/// date columns. `OccurredAt` formats with `ISO8601DateFormatter`, which
/// prints that text for instants from 1582-10-15 on. There is no substrate-level
/// origin-date field; `OccurredAt` rides note frontmatter only.
public struct OccurredAt: Codable, Sendable, Equatable {

    /// The instant as an ISO8601 string in LocusKit's canonical format.
    public var iso8601: String

    public init(iso8601: String) {
        self.iso8601 = iso8601
    }

    /// Construct from a `Date`, formatting with LocusKit's canonical
    /// ISO8601 representation so substrate and vault agree byte-for-byte.
    public init(date: Date) {
        self.iso8601 = OccurredAt.makeFormatter().string(from: date)
    }

    /// Parse back to a `Date`, or nil when the stored string is not a
    /// valid ISO8601 instant in the canonical format.
    public var date: Date? {
        OccurredAt.makeFormatter().date(from: iso8601)
    }

    /// Build LocusKit's canonical ISO8601 formatter. Returned fresh per
    /// call rather than cached in a `static let`, because
    /// `ISO8601DateFormatter` is not `Sendable`; a per-call instance keeps
    /// `OccurredAt` concurrency-safe under Swift 6 strict concurrency with
    /// no shared mutable global state. Options are internet date-time with
    /// fractional seconds, the shape PersistenceKit's `ISO8601` writes and
    /// reads, so a `Date` formatted here (from 1582-10-15 on) is parsed
    /// identically by the substrate and vice versa.
    static func makeFormatter() -> ISO8601DateFormatter {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        return f
    }
}
