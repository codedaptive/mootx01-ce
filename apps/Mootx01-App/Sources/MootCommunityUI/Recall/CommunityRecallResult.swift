import Foundation

/// One recalled record, decoded from a `moot_memory_search`
/// structuredContent row.
struct CommunityRecallResult: Equatable, Identifiable, Sendable {
    /// The drawer identifier — technical; required by the wire contract but
    /// never rendered as the record's primary name.
    let id: String
    /// The drawer subject, when the record carries one.
    let subject: String?
    /// The drawer's first sentence; the wire omits it when it duplicates the
    /// subject.
    let firstSentence: String?
    /// The drawer body (restricted rows carry the server's redaction marker
    /// verbatim — presenting it unchanged is the truthful rendering).
    let content: String?
    /// The room the record lives in, when the row names one.
    let room: String?
    /// The row's `eventTime` instant; nil when absent or unparseable — an
    /// unreadable date is absent, never guessed.
    let recordedAt: Date?

    /// The record's primary human name: subject, then first sentence, then an
    /// honest absence marker. Never the identifier.
    var displayTitle: String {
        subject ?? firstSentence ?? String(localized: "recall.result.no.subject")
    }
}
