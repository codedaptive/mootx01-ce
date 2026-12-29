import AriaMCPWire
import Foundation

// MARK: - Candidate Row Data (S1 / S2 typed intermediate)

/// The typed intermediate for one memory row on any S1 or S2 surface.
/// Tools produce these; the composer renders them. No rendered text is
/// accepted as input; the composer is the sole rendering path.
///
/// Surface extensions (connected/distilled/vague/federated/lens) are
/// optional fields. Set only the extensions relevant to the surface.
///
/// Row format (ARIA_MCP_SPEC §8.3):
///   S1 (6 cols): uuid · subject · bestSpan · sscFacts · eventTime · score
///   S2 (5 cols): uuid · subject · bestSpan · sscFacts · eventTime
public struct CandidateRowData: Sendable {
    // MARK: Core columns (S1 six / S2 five columns)

    /// The drawer UUID (column 1 of every memory row).
    public let id: String

    /// The drawer subject, ≤120 chars by capture contract (column 2).
    /// Absent subject renders '-'.
    public let subject: String?

    /// The row's body text. When `spanText` is nil or normalizes to empty,
    /// the renderers show its first sentence capped at 120 grapheme clusters
    /// (`ResultComposer.truncateFirstSentence`) as column 3. Absent renders
    /// '-'.
    public let bestSpan: String?

    /// SSC facts raw string read from the ssc_facts column.
    /// Format: "kind: X" | "kind: X, entity: Y" | "kind: X, entities: Y1; Y2".
    /// Column 4. Absent renders '-'.
    public let sscFacts: String?

    /// Event time in ISO-8601 form with trailing Z (column 5).
    public let eventTime: String

    /// Final relevance score to four decimal places (column 6, S1 only).
    /// Nil on S2 surfaces.
    public let score: Double?

    // MARK: Optional room (structured output only)

    /// Room name for the structured row's `room` field. Not rendered in text.
    public let room: String?

    // MARK: Surface extensions (structured output only)

    /// Connected recall: "anchor" | "walk" | "both" (§11.10 extensions).
    public let retrievalSource: String?

    /// Distilled recall: the distillate text (present = distilled representation).
    public let distilled: String?

    /// Distilled recall: always "distilled" — inline rendering via ContextDistillLib.
    public let representation: String?

    /// Vague recall: "summary" | "original".
    public let tier: String?

    /// Federated search: the estate UUID string.
    public let estateID: String?

    /// Memory get full depth: verbatim content.
    public let content: String?

    /// Lens concepts / associations: full extent array (structured only).
    public let extents: [String]?

    /// Lens associations: exemplar drawer-UUID array (structured only).
    public let exemplars: [String]?

    /// The span row's text from GeniusLocusKit's span accessor
    /// (`AriaV2SpanText.rowText`). When set and non-empty after
    /// `ResultComposer.normalizeValue`, its normalized whole is column 3
    /// instead of the first sentence of `bestSpan`.
    public let spanText: String?

    public init(
        id: String,
        subject: String? = nil,
        bestSpan: String? = nil,
        sscFacts: String? = nil,
        eventTime: String,
        score: Double? = nil,
        room: String? = nil,
        retrievalSource: String? = nil,
        distilled: String? = nil,
        representation: String? = nil,
        tier: String? = nil,
        estateID: String? = nil,
        content: String? = nil,
        extents: [String]? = nil,
        exemplars: [String]? = nil,
        spanText: String? = nil
    ) {
        self.id = id
        self.subject = subject
        self.bestSpan = bestSpan
        self.sscFacts = sscFacts
        self.eventTime = eventTime
        self.score = score
        self.room = room
        self.retrievalSource = retrievalSource
        self.distilled = distilled
        self.representation = representation
        self.tier = tier
        self.estateID = estateID
        self.content = content
        self.extents = extents
        self.exemplars = exemplars
        self.spanText = spanText
    }
}
