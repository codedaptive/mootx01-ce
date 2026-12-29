import Foundation

extension AgentPicker {
    static func fallbackPrompt(all: [MCPClient], preChecked: Set<String>, selected: Set<String>, tag: String) -> String {
        let rows = all.enumerated().map { index, client in
            let number = String(index + 1)
            let padded = String(repeating: " ", count: max(0, 2 - number.count)) + number
            let mark = selected.contains(client.id) ? "[x]" : "[ ]"
            let detected = preChecked.contains(client.id) ? tag : ""
            return "  \(padded). \(mark) \(client.displayName)\(detected)\n"
        }.joined()
        return "Select agents to configure (numbers toggle, 'a' all, enter confirms):\n" + rows + "> "
    }
}
