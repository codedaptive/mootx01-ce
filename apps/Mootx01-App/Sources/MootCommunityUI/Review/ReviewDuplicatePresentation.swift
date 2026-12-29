import Foundation

// MARK: - ReviewDuplicatePresentation

/// Display strings for one duplicate group's involved records (census
/// com.review.session.dup.records).
///
/// CONTRACT-04 carries only record UUIDs for a duplicate group — no subjects
/// or titles (census contract deficiency CD-3). The truthful presentation is
/// therefore a human count as the primary description, with the full record
/// identifiers demoted to an explicitly labeled, selectable secondary line.
/// Identifiers are never truncated: a truncated identifier can be neither
/// verified nor copied, so it would disguise information rather than carry it.
enum ReviewDuplicatePresentation {
    /// Primary human description: how many records the daemon grouped.
    static func involvedSummary(_ ids: [UUID]) -> String {
        String(localized: "review.duplicates.count \(ids.count)")
    }

    /// Labeled, selectable list of the full record identifiers.
    static func recordIDLine(_ ids: [UUID]) -> String {
        let list = ids.map { $0.uuidString }.joined(separator: ", ")
        return String(localized: "review.duplicates.record.ids \(list)")
    }

    /// VoiceOver label for the identifier line — states what the line holds
    /// without reading every character of every UUID aloud.
    static func recordIDsAccessibilityLabel(count: Int) -> String {
        String(localized: "review.duplicates.record.ids.a11y \(count)")
    }
}
