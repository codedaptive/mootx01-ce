import Foundation

// MARK: - ReviewSkippedCountPresentation
//
// The review session's line for records outside the caller's unlock (R-363).
// It shows a count only, never the hidden records: the daemon counts them and
// does not list them. Plural forms come from CommunityApp's Localizable.stringsdict.

/// Display text for a session's skipped-record count; nil when there is none.
struct ReviewSkippedCountPresentation: Equatable {
    let text: String
    let accessibilityLabel: String

    init?(skippedCount: Int) {
        guard skippedCount > 0 else { return nil }
        text = String(localized: "review.skipped.count \(skippedCount)")
        accessibilityLabel = String(localized: "review.skipped.count.a11y \(skippedCount)")
    }
}
