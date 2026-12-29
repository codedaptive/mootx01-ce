import Foundation

public enum HarnessMemoryDisableGate {
    public enum Decision: Equatable, Sendable { case notEnabled, cancelled, proceed }

    public static let notEnabledLine = "Harness Memory Mode is not currently enabled \u{2014} nothing to disable."
    public static let question = "Disable Harness Memory Mode and restore auto-memory? [y/N] "
    public static let cancelledLine = "Cancelled \u{2014} no changes made."

    public static func decide(
        readSettings: () throws -> [String: Any], homeDirectory: URL, yes: Bool,
        readLine: () -> String? = { Swift.readLine() },
        write: (String) -> Void = { print($0, terminator: ""); fflush(stdout) }
    ) throws -> Decision {
        let settings = try readSettings()
        let commandPath = HarnessMemorySettings.hookCommandPath(homeDirectory: homeDirectory)
        guard HarnessMemorySettings.hasHookEntry(in: settings, commandPath: commandPath) else {
            write(notEnabledLine + "\n")
            return .notEnabled
        }
        if yes { return .proceed }
        write(question)
        guard PromptAnswer(yesNo: readLine() ?? "") == .yes else {
            write(cancelledLine + "\n")
            return .cancelled
        }
        return .proceed
    }
}
