import Foundation

// MARK: - Review blocked-state presentation
//
// Display strings for Review Center mode statuses. A daemon
// reason code is never the visible or VoiceOver language: it becomes a human
// sentence, and the exact code stays as a labeled technical detail (census
// R-C14, R-C15). Blocked sessions: ReviewSessionBlockedPresentation.swift.

/// Display strings for one review mode's dashboard status.
enum ReviewModeStatusPresentation {
    /// The status line under the mode name, also its accessibility value.
    static func label(for status: ReviewModeStatus) -> String {
        switch status {
        case .available:             String(localized: "Available")
        case .due:                   String(localized: "Due now")
        case .inProgress:            String(localized: "In progress")
        case .completed:             String(localized: "Completed")
        // The daemon's reason code becomes a human sentence (R-C14).
        case .blocked(let reason):   CommunityDaemonReason(code: reason).explanation
        }
    }

    /// For a blocked mode, the daemon's exact reason code as a labeled detail
    /// shown under the human sentence (R-C14); `nil` for every other status.
    static func blockedDetail(for status: ReviewModeStatus) -> String? {
        guard case .blocked(let reason) = status else { return nil }
        return CommunityDaemonReason(code: reason).technicalDetail
    }
}
