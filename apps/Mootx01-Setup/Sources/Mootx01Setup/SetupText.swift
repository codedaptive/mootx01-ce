import Foundation

/// Display text of the setup views, resolved from localized resources with English defaults.
enum SetupText: CaseIterable, Sendable {
    /// The setup window's heading.
    case headerTitle
    /// The setup window's introductory sentence.
    case headerSubtitle
    /// The progress label while discovering clients.
    case detectingProgress
    /// The integration depth picker's heading and accessibility label.
    case selectingIntegration
    /// The server-only integration choice.
    case depthServer
    /// The skill integration choice.
    case depthSkills
    /// The full-plugin integration choice.
    case depthPlugin
    /// The explanation of server-only integration.
    case hintServer
    /// The explanation of skill integration.
    case hintSkills
    /// The explanation of full-plugin integration.
    case hintPlugin
    /// The footer shown when no clients are detected.
    case noneDetected
    /// The action that exits without connecting clients.
    case skip
    /// The action that connects selected clients.
    case connect
    /// The progress label while connecting clients.
    case installingProgress
    /// The completion screen's heading.
    case completeTitle
    /// The completion screen's restart instruction.
    case completeRestart
    /// The action that closes the completion screen.
    case done
    /// The error screen's heading.
    case errorTitle
    /// The action that closes the error screen.
    case close
    /// The badge for a detected client.
    case badgeInstalled
    /// The badge for a client that was not detected.
    case badgeNotFound
    /// The badge for an existing client connection.
    case badgeConnected

    /// The Localizable.strings key this case resolves.
    var key: String {
        switch self {
        case .headerTitle: "setup.header.title"
        case .headerSubtitle: "setup.header.subtitle"
        case .detectingProgress: "setup.detecting.progress"
        case .selectingIntegration: "setup.selecting.integration"
        case .depthServer: "setup.selecting.depth.server"
        case .depthSkills: "setup.selecting.depth.skills"
        case .depthPlugin: "setup.selecting.depth.plugin"
        case .hintServer: "setup.selecting.hint.server"
        case .hintSkills: "setup.selecting.hint.skills"
        case .hintPlugin: "setup.selecting.hint.plugin"
        case .noneDetected: "setup.selecting.noneDetected"
        case .skip: "setup.selecting.skip"
        case .connect: "setup.selecting.connect"
        case .installingProgress: "setup.installing.progress"
        case .completeTitle: "setup.complete.title"
        case .completeRestart: "setup.complete.restart"
        case .done: "setup.complete.done"
        case .errorTitle: "setup.error.title"
        case .close: "setup.error.close"
        case .badgeInstalled: "setup.client.installed"
        case .badgeNotFound: "setup.client.notFound"
        case .badgeConnected: "setup.client.connected"
        }
    }
}
