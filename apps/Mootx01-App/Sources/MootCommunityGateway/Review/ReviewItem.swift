import Foundation

// MARK: - ReviewItem

/// One reviewable thing: a rising room, a load-bearing memory, a contradiction,
/// a journal entry. Deliberately flat — the view layer decides presentation.
public struct ReviewItem: Codable, Sendable, Equatable, Identifiable {
    /// Stable within a report: `<tool name>:<subject id or ordinal>`. Stable
    /// ACROSS reports only when `subjectID` is present — ordinal-keyed ids
    /// shift when the underlying ranking shifts, which is correct for a ranked
    /// list and is why SwiftUI keys off this rather than array position.
    public let id: String
    /// Localization key for the item's label, or a substrate identifier when the
    /// label IS estate data (a drawer id, a fact subject). See `detail` for the
    /// human-readable payload.
    public let title: String
    /// Verbatim or lightly-formatted substrate content. Estate data, not UI copy.
    public let detail: String
    /// The estate row this item points at (drawer / tunnel / fact id) when the
    /// surface names one, so consumers can deep-link. `nil` for aggregate items
    /// such as a drift score, which describe a distribution rather than a row.
    public let subjectID: String?
    /// The surface's own ranking number (momentum, centrality, divergence) when
    /// it emits one. Never computed here — parsed, or `nil`.
    public let magnitude: Double?
    /// The fact's `event_time` or the journal entry's `written_at`, decoded from
    /// its structured data row. `nil` for aggregate or unresolved lens items and
    /// recall items: recall sections use the tool's own ordering rather than
    /// clipping results to the review window.
    public let occurredAt: Date?
    /// Settled vs awaiting review.
    public let status: ReviewItemStatus
    /// Mandatory — there is no initializer that omits it.
    public let provenance: ReviewProvenance

    public init(
        id: String,
        title: String,
        detail: String,
        subjectID: String? = nil,
        magnitude: Double? = nil,
        occurredAt: Date? = nil,
        status: ReviewItemStatus = .recorded,
        provenance: ReviewProvenance
    ) {
        self.id = id
        self.title = title
        self.detail = detail
        self.subjectID = subjectID
        self.magnitude = magnitude
        self.occurredAt = occurredAt
        self.status = status
        self.provenance = provenance
    }

    /// Compose the conventional item id. Ordinal is used only when the surface
    /// gives no row identifier.
    public static func makeID(surface: ReviewSurface, subjectID: String?, ordinal: Int) -> String {
        "\(surface.rawValue):\(subjectID ?? String(ordinal))"
    }
}
