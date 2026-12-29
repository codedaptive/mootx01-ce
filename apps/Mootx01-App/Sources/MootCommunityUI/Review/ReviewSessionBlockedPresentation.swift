import Foundation

/// Display strings for a review session the daemon blocked: a human sentence,
/// the exact code as a labeled detail, and a VoiceOver label built from the
/// sentence (R-C15).
struct ReviewSessionBlockedPresentation {
    let explanation: String
    let technicalDetail: String
    let accessibilityLabel: String

    init(reason: String) {
        let presented = CommunityDaemonReason(code: reason)
        explanation = presented.explanation
        technicalDetail = presented.technicalDetail
        accessibilityLabel = String(localized: "Session blocked: \(presented.explanation)")
    }
}
