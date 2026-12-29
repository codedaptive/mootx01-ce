import Foundation

extension ReviewOutcomePresentation {
    /// A human explanation under the primary sentence: the recognized
    /// reason's CommunityDaemonReason explanation, or the count of records
    /// outside the caller's unlock a partial resolution left unchanged
    /// (R-363). `nil` for an unrecognized reason, a zero count, and the
    /// outcomes that carry neither. Kept ids are never shown.
    static func explanation(for outcome: ReviewActionOutcome) -> String? {
        switch outcome {
        case .conflict(let code), .refused(let code), .failed(let code):
            let reason = CommunityDaemonReason(code: code)
            return reason.isRecognized ? reason.explanation : nil
        case .partiallyApplied(_, let skippedCount) where skippedCount > 0:
            return String(localized: "review.outcome.partially.skipped \(skippedCount)")
        case .applied, .alreadyApplied, .partiallyApplied, .staleSession:
            return nil
        }
    }
}
