import Foundation

// MARK: - ReviewOutcomePresentation

/// Human-language display strings for daemon action outcomes and completion
/// failures (census com.review.outcome.banner, com.review.completion.failure).
///
/// CONTRACT-04's conflict/refused/failed cases carry the daemon's own reason
/// string, which in practice is a machine slug (census contract deficiency
/// CD-1). The primary banner line is therefore a human sentence derived from
/// the outcome CASE — which the contract does guarantee. A reason
/// CommunityDaemonReason recognizes adds its human explanation below that
/// sentence; the daemon's reason itself is preserved verbatim on a labeled,
/// selectable detail line rather than interpolated into either sentence.
enum ReviewOutcomePresentation {
    /// The primary human sentence for a daemon action outcome.
    static func message(for outcome: ReviewActionOutcome) -> String {
        switch outcome {
        case .applied:
            String(localized: "Action applied")
        case .alreadyApplied:
            String(localized: "Already applied")
        case .partiallyApplied(let keptMemoryIDs, _) where keptMemoryIDs.isEmpty:
            // No record was kept, so this sentence does not say one was; the explanation gives the count.
            String(localized: "review.outcome.partially.applied.skipped")
        case .partiallyApplied:
            String(localized: "review.outcome.partially.applied")
        case .conflict:
            String(localized: "review.outcome.conflict")
        case .staleSession:
            String(localized: "Session is stale — please reconnect")
        case .refused:
            String(localized: "review.outcome.refused")
        case .failed:
            String(localized: "review.outcome.failed")
        }
    }

    /// The daemon's own reason, labeled as technical detail. `nil` for the
    /// outcomes that carry no reason string.
    static func detail(for outcome: ReviewActionOutcome) -> String? {
        switch outcome {
        case .applied, .alreadyApplied, .partiallyApplied, .staleSession:
            nil
        case .conflict(let reason), .refused(let reason), .failed(let reason):
            String(localized: "review.outcome.detail \(reason)")
        }
    }

    /// The completion-failure banner's human body. Its title stays
    /// "review.completion.failed.title", owned by CompletionFailureBanner.
    static var completionFailureBody: String {
        String(localized: "review.completion.failed.message")
    }

    /// The daemon's completion-failure reason, labeled as technical detail.
    static func completionFailureDetail(reason: String) -> String {
        String(localized: "review.outcome.detail \(reason)")
    }
}
