import Foundation

public enum HarnessMemoryUninstall {
    public struct Failure: Error, CustomStringConvertible {
        public let path: String
        public let reason: String
        public let settingsRestored: Bool
        public let hookRemoved: Bool

        public init(path: String, reason: String, settingsRestored: Bool, hookRemoved: Bool) {
            self.path = path
            self.reason = reason
            self.settingsRestored = settingsRestored
            self.hookRemoved = hookRemoved
        }

        public var description: String { "\(path): \(reason)" }
    }

    @discardableResult
    public static func remove(homeDirectory: URL, afterStep: (Step) -> Void = { _ in }) throws -> Bool {
        let settingsURL = MootPaths.globalClaudeSettingsURL(homeDirectory: homeDirectory)
        let hookURL = HarnessMemoryPaths.hookScriptURL(homeDirectory: homeDirectory)
        let claudeURL = HarnessMemoryPaths.globalCLAUDEMDURL(homeDirectory: homeDirectory)
        let settingsRestored = try step(settingsURL, settingsRestored: false, hookRemoved: false) {
            try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: homeDirectory)
        }
        afterStep(.settings)
        let hookRemoved = try step(hookURL, settingsRestored: settingsRestored, hookRemoved: false) {
            try HarnessMemoryHook.remove(at: hookURL)
        }
        afterStep(.hook)
        try step(claudeURL, settingsRestored: settingsRestored, hookRemoved: hookRemoved) {
            try HarnessMemoryCLAUDE.disable(at: claudeURL)
            return true
        }
        afterStep(.claudeMD)
        return hookRemoved
    }

    @discardableResult
    private static func step(
        _ url: URL, settingsRestored: Bool, hookRemoved: Bool, _ body: () throws -> Bool
    ) throws -> Bool {
        do {
            return try body()
        } catch {
            throw Failure(
                path: url.path, reason: error.localizedDescription,
                settingsRestored: settingsRestored, hookRemoved: hookRemoved
            )
        }
    }
}
