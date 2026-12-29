import Testing
import Foundation
@testable import MootInstallerCore

extension AgentPickerTests {
    struct PromptNeededRow: Sendable {
        let purpose: AgentPicker.Purpose
        let preChecked: Set<String>
        let yes: Bool
        let interactive: Bool
        let needed: Bool
    }

    @Test("promptNeeded prompts only when interactive, without --yes, and not an uninstall with nothing wired", arguments: [
        PromptNeededRow(purpose: .install, preChecked: [], yes: false, interactive: true, needed: true),
        PromptNeededRow(purpose: .install, preChecked: ["cursor"], yes: true, interactive: true, needed: false),
        PromptNeededRow(purpose: .install, preChecked: ["cursor"], yes: false, interactive: false, needed: false),
        PromptNeededRow(purpose: .uninstall, preChecked: [], yes: false, interactive: true, needed: false),
        PromptNeededRow(purpose: .uninstall, preChecked: ["cursor"], yes: false, interactive: true, needed: true),
        PromptNeededRow(purpose: .uninstall, preChecked: ["cursor"], yes: true, interactive: true, needed: false),
        PromptNeededRow(purpose: .uninstall, preChecked: ["cursor"], yes: false, interactive: false, needed: false),
    ])
    func promptNeeded(row: PromptNeededRow) {
        #expect(AgentPicker.promptNeeded(
            purpose: row.purpose, preChecked: row.preChecked, yes: row.yes, interactive: row.interactive
        ) == row.needed)
    }

    struct PromptRow: Sendable, CustomStringConvertible {
        let name: String
        let tag: String
        let lines: [String]
        let picked: [String]
        let marks: [String]
        var description: String { name }
    }

    @Test("promptUser reads toggles and confirms", arguments: [
        PromptRow(name: "empty line keeps the preselection", tag: " (detected)", lines: [""], picked: ["claude-code", "continue"], marks: ["x x"]),
        PromptRow(name: "1 toggles row 1 off", tag: " (detected)", lines: ["1", ""], picked: ["continue"], marks: ["x x", "  x"]),
        PromptRow(name: "a selects all", tag: " (detected)", lines: ["a", ""], picked: ["claude-code", "cline", "continue"], marks: ["x x", "xxx"]),
        PromptRow(name: "EOF confirms the preselection", tag: " (detected)", lines: [], picked: ["claude-code", "continue"], marks: ["x x"]),
        PromptRow(name: "wired tag labels the preselected rows", tag: " (wired)", lines: [""], picked: ["claude-code", "continue"], marks: ["x x"]),
        PromptRow(name: "wired 1 toggles row 1 off", tag: " (wired)", lines: ["1", ""], picked: ["continue"], marks: ["x x", "  x"]),
        PromptRow(name: "wired a selects all", tag: " (wired)", lines: ["a", ""], picked: ["claude-code", "cline", "continue"], marks: ["x x", "xxx"]),
        PromptRow(name: "wired EOF confirms the preselection", tag: " (wired)", lines: [], picked: ["claude-code", "continue"], marks: ["x x"]),
        PromptRow(name: "U+FFFD is a word and never ends the prompt", tag: " (detected)", lines: ["\u{FFFD}"], picked: ["claude-code", "continue"], marks: ["x x", "x x"]),
    ])
    func promptUserReadsTogglesAndConfirms(row: PromptRow) {
        let clients = ["claude-code", "cline", "continue"].compactMap { id in MCPClients.supported.first { $0.id == id } }
        var lines = row.lines.makeIterator()
        var output = ""
        let picked = AgentPicker.promptUser(
            all: clients, preChecked: ["claude-code", "continue"], tag: row.tag,
            readLine: { lines.next() }, write: { output += $0 }
        )
        #expect(picked.map(\.id) == row.picked)
        #expect(output == row.marks.map { Self.pickerFrame(tag: row.tag, marks: $0) }.joined())
    }
}
