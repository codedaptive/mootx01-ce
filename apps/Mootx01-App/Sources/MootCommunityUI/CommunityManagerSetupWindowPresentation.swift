import Foundation
import MootCommunityGateway

/// Human text for the Engine pane's moot-mgr setup section.
enum CommunityManagerSetupWindowPresentation {
    static var sectionTitle: String {
        String(localized: "manager.setup.section", defaultValue: "moot-mgr setup")
    }

    static var explanation: String {
        String(
            localized: "manager.setup.explanation",
            defaultValue: "Open a one-time setup window to set or reset moot-mgr's password. Type the code shown here into moot-mgr when it first connects."
        )
    }

    static var actionTitle: String {
        String(localized: "manager.setup.action", defaultValue: "Open Setup Window")
    }

    static var opening: String {
        String(localized: "manager.setup.opening", defaultValue: "Opening a setup window…")
    }

    static var codeLabel: String {
        String(localized: "manager.setup.code.label", defaultValue: "Setup code")
    }

    static var codeInstructions: String {
        String(
            localized: "manager.setup.code.instructions",
            defaultValue: "Type this code into moot-mgr. It works once and expires soon."
        )
    }

    static var refused: String {
        String(localized: "manager.setup.refused", defaultValue: "The daemon declined to open a setup window.")
    }

    static var unavailable: String {
        String(
            localized: "manager.setup.unavailable",
            defaultValue: "The daemon could not be reached, so no setup code was received. Make sure the daemon is running, then try again."
        )
    }

    static var dismiss: String {
        String(localized: "manager.setup.dismiss", defaultValue: "Done")
    }

    /// The status line for an outcome that shows no code; nil when the window
    /// opened, because the code itself is shown instead. The daemon's refusal
    /// or error code is never shown.
    static func statusText(_ outcome: ManagerSetupWindowOutcome) -> String? {
        switch outcome {
        case .opened:
            nil
        case .refused:
            refused
        case .daemonUnavailable:
            unavailable
        }
    }
}
