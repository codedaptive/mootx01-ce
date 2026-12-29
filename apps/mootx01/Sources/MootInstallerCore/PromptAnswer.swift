import Foundation

public enum PromptAnswer: Equatable, Sendable {
    case yes, no, all

    public init(yesNo line: String) {
        switch line.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "y", "yes": self = .yes
        default: self = .no
        }
    }

    public init(sweep line: String) {
        if line.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() == "all" {
            self = .all
        } else {
            self = PromptAnswer(yesNo: line)
        }
    }
}
