import Foundation

public enum HarnessMemoryEnableGate {
    public enum Decision: Equatable, Sendable { case cancelled, proceed }

    public static let question = "Proceed? [y/N] "
    public static let cancelledLine = "Cancelled \u{2014} no changes made."

    public static func decide(
        readSettings: () throws -> [String: Any], summary: String, yes: Bool,
        readLine: () -> String? = { Swift.readLine() },
        write: (String) -> Void = { print($0, terminator: ""); fflush(stdout) }
    ) throws -> Decision {
        _ = try readSettings()
        write(summary)
        if yes { return .proceed }
        write(question)
        guard PromptAnswer(yesNo: readLine() ?? "") == .yes else {
            write(cancelledLine + "\n")
            return .cancelled
        }
        return .proceed
    }
}
